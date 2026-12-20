# Записи 63001–64000

[По модулям](README.md) · [Предыдущий том](symbols-0063.md) · [Следующий том](symbols-0065.md)

<a id="sym-63001"></a>

## RewindDebugger::FPoseWatchesTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 249 · function

```
FName RewindDebugger::FPoseWatchesTrackCreator::GetNameInternal() const
```

AST · строки 249–252

```
251 Возвращает PoseWatchesName
```

<a id="sym-63002"></a>

## RewindDebugger::FPoseWatchesTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 254 · function

```
void RewindDebugger::FPoseWatchesTrackCreator::GetTrackTypesInternal(TArray<FRewindDebuggerTrackType> & Types) const
```

AST · строки 254–257

```
256 Вызывает Types.Add({PoseWatchesName, LOCTEXT("Pose Watches", "Pose Watches")})
```

<a id="sym-63003"></a>

## RewindDebugger::FPoseWatchesTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 259 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> RewindDebugger::FPoseWatchesTrackCreator::CreateTrackInternal(const FObjectId & InObjectId) const
```

AST · строки 259–262

```
261 Возвращает MakeShared<RewindDebugger::FPoseWatchesTrack>(InObjectId.GetMainId())
```

<a id="sym-63004"></a>

## RewindDebugger::FPoseWatchesTrack::FPoseWatchesTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 265 · function

```
RewindDebugger::FPoseWatchesTrack::FPoseWatchesTrack(uint64 InObjectId)
```

AST · строки 265–269

```
266 Инициализирует — : ObjectId(InObjectId)
268 Записывает в Icon значение UPoseWatchPoseElement::StaticGetIcon()
```

<a id="sym-63005"></a>

## RewindDebugger::FPoseWatchesTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 271 · function

```
bool RewindDebugger::FPoseWatchesTrack::UpdateInternal()
```

AST · строки 271–340

```
273 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
275 Объявляет — TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
276 Объявляет — double StartTime = TraceTimeRange.GetLowerBoundValue();
277 Объявляет — double EndTime = TraceTimeRange.GetUpperBoundValue();
279 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
280 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
282 Объявляет — bool bChanged = false;
284 Если (AnimationProvider)
286   Операция — struct FUniquePoseWatch { uint64 PoseWatchId; FColor Color; uint32 NameId; bool operator==(const FUniquePoseWatch& InOther) const { return PoseWatchId == InOther.PoseWatchId; } bool operator<(const FUniquePoseWatch& InOther) const { return PoseWatchId < InOther.PoseWatchId; } }
303   Объявляет — TArray<FUniquePoseWatch> UniquePoseWatches;
306   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
307   Вызывает AnimationProvider->ReadPoseWatchTimeline(ObjectId, [this, StartTime, EndTime, &UniquePoseWatches](const FAnimationProvider::PoseWatchTimeline& InPoseWatchTimeline) { InPoseWatchTimeline.EnumerateEvents(StartTime, EndTime, [this, &UniquePoseWatches](double InStartTime, double InEndTime, uint32 InDepth, const FPoseWatchMessage& InMessage) { UniquePoseWatches.AddUnique({ InMessage.PoseWatchId, FColor(InMessage.Color), InMessage.NameId }); return TraceServices::EEventEnumerate::Continue; }); })
317   Вызывает UniquePoseWatches.StableSort()
318   Объявляет — const int32 TrackCount = UniquePoseWatches.Num();
320   Если (Children.Num() != TrackCount)
321     Записывает в bChanged значение true
323   Вызывает Children.SetNum(UniquePoseWatches.Num())
324   Цикл — for(int i = 0; i < TrackCount; i++)
326     Если (!Children[i].IsValid() || !(Children[i].Get()->GetPoseWatchTrackId() == UniquePoseWatches[i].PoseWatchId))
328       Записывает в Children[i] значение MakeShared<FPoseWatchTrack>(ObjectId, UniquePoseWatches[i].PoseWatchId, UniquePoseWatches[i].Color, UniquePoseWatches[i].NameId)
329       Записывает в bChanged значение true
332     Если (Children[i]->Update())
334       Записывает в bChanged значение true
339 Возвращает bChanged
```

<a id="sym-63006"></a>

## RewindDebugger::FPoseWatchesTrack::UpdateInternal::FUniquePoseWatch::operator ==

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 292 · function

```
bool RewindDebugger::FPoseWatchesTrack::UpdateInternal::FUniquePoseWatch::operator ==(const FUniquePoseWatch & InOther) const
```

Результат определяет оператор == для левого операнда PoseWatchId и правого операнда InOther.PoseWatchId.

AST · строки 292–295

```
294 Возвращает PoseWatchId == InOther.PoseWatchId
```

<a id="sym-63007"></a>

## RewindDebugger::FPoseWatchesTrack::UpdateInternal::FUniquePoseWatch::operator <

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 297 · function

```
bool RewindDebugger::FPoseWatchesTrack::UpdateInternal::FUniquePoseWatch::operator <(const FUniquePoseWatch & InOther) const
```

Результат определяет оператор < для левого операнда PoseWatchId и правого операнда InOther.PoseWatchId.

AST · строки 297–300

```
299 Возвращает PoseWatchId < InOther.PoseWatchId
```

<a id="sym-63008"></a>

## RewindDebugger::FPoseWatchesTrack::UpdateInternal::__anon4d465ed30a02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 308 · function

```
RewindDebugger::FPoseWatchesTrack::UpdateInternal::__anon4d465ed30a02(const FAnimationProvider::PoseWatchTimeline& InPoseWatchTimeline)
```

Лямбда AST · строки 308–314

```
307 Захват лямбды — [this, StartTime, EndTime, &UniquePoseWatches]
309 Вызывает InPoseWatchTimeline.EnumerateEvents(StartTime, EndTime, [this, &UniquePoseWatches](double InStartTime, double InEndTime, uint32 InDepth, const FPoseWatchMessage& InMessage) { UniquePoseWatches.AddUnique({ InMessage.PoseWatchId, FColor(InMessage.Color), InMessage.NameId }); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-63009"></a>

## RewindDebugger::FPoseWatchesTrack::UpdateInternal::__anon4d465ed30a02::__anon4d465ed30b02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 310 · function

```
RewindDebugger::FPoseWatchesTrack::UpdateInternal::__anon4d465ed30a02::__anon4d465ed30b02(double InStartTime, double InEndTime, uint32 InDepth, const FPoseWatchMessage& InMessage)
```

Лямбда AST · строки 310–313

```
309 Захват лямбды — [this, &UniquePoseWatches]
311 Вызывает UniquePoseWatches.AddUnique({ InMessage.PoseWatchId, FColor(InMessage.Color), InMessage.NameId })
312 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-63010"></a>

## RewindDebugger::FPoseWatchesTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 342 · function

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FPoseWatchesTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 342–345

```
344 Возвращает MakeConstArrayView<TSharedPtr<FRewindDebuggerTrack>>(reinterpret_cast<const TSharedPtr<FRewindDebuggerTrack>*>(Children.GetData()), Children.Num())
```

<a id="sym-63011"></a>

## RewindDebugger::FPoseWatchesTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 347 · function

```
bool RewindDebugger::FPoseWatchesTrackCreator::HasDebugInfoInternal(const FObjectId & InObjectId) const
```

AST · строки 347–362

```
349 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPoseWatchesTrack::HasDebugInfoInternal)
350 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = IRewindDebugger::Instance()->GetAnalysisSession();
352 Объявляет — bool bHasData = false;
353 Если (const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName))
355   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
356   Вызывает AnimationProvider->ReadPoseWatchTimeline(InObjectId.GetMainId(), [&bHasData](const FAnimationProvider::PoseWatchTimeline& InTimeline) { bHasData = true; })
361 Возвращает bHasData
```

<a id="sym-63012"></a>

## RewindDebugger::FPoseWatchesTrackCreator::HasDebugInfoInternal::__anon4d465ed30c02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.cpp, строка 357 · function

```
RewindDebugger::FPoseWatchesTrackCreator::HasDebugInfoInternal::__anon4d465ed30c02(const FAnimationProvider::PoseWatchTimeline& InTimeline)
```

Лямбда AST · строки 357–359

```
356 Захват лямбды — [&bHasData]
358 Записывает в bHasData значение true
```

<a id="sym-63013"></a>

## RewindDebugger::FPoseWatchCurveTrack::FPoseWatchCurveTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 23 · prototype

```
RewindDebugger::FPoseWatchCurveTrack::FPoseWatchCurveTrack(uint64 InObjectId,uint32 InCurveId,uint64 InPoseWatchTrackId)
```

[Разбор связанной реализации](symbols-0063.md#sym-62981)

<a id="sym-63014"></a>

## RewindDebugger::FPoseWatchCurveTrack::GetPoseWatchTrackId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 25 · function

```
uint64 RewindDebugger::FPoseWatchCurveTrack::GetPoseWatchTrackId() const
```

AST · строки 25–25

```
25 Возвращает PostWatchTrackId
```

<a id="sym-63015"></a>

## RewindDebugger::FPoseWatchCurveTrack::UpdateCurvePointsInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 28 · prototype

```
void RewindDebugger::FPoseWatchCurveTrack::UpdateCurvePointsInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62982)

<a id="sym-63016"></a>

## RewindDebugger::FPoseWatchCurveTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 29 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FPoseWatchCurveTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62986)

<a id="sym-63017"></a>

## RewindDebugger::FPoseWatchCurveTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 30 · function

```
FName RewindDebugger::FPoseWatchCurveTrack::GetNameInternal() const
```

AST · строки 30–30

```
30 Возвращает "PoseWatchAnimationCurve"
```

<a id="sym-63018"></a>

## RewindDebugger::FPoseWatchTrack::FPoseWatchTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 38 · prototype

```
RewindDebugger::FPoseWatchTrack::FPoseWatchTrack(uint64 InObjectId,const uint64 TrackId,FColor InColor,uint32 InNameId)
```

[Разбор связанной реализации](symbols-0063.md#sym-62988)

<a id="sym-63019"></a>

## RewindDebugger::FPoseWatchTrack::GetPoseWatchTrackId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 39 · function

```
uint64 RewindDebugger::FPoseWatchTrack::GetPoseWatchTrackId() const
```

AST · строки 39–39

```
39 Возвращает PoseWatchTrackId
```

<a id="sym-63020"></a>

## RewindDebugger::FPoseWatchTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 42 · prototype

```
bool RewindDebugger::FPoseWatchTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62991)

<a id="sym-63021"></a>

## RewindDebugger::FPoseWatchTrack::GetTimelineViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 43 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FPoseWatchTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0063.md#sym-62996)

<a id="sym-63022"></a>

## RewindDebugger::FPoseWatchTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 45 · function

```
FSlateIcon RewindDebugger::FPoseWatchTrack::GetIconInternal()
```

AST · строки 45–45

```
45 Возвращает Icon
```

<a id="sym-63023"></a>

## RewindDebugger::FPoseWatchTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 46 · prototype

```
FText RewindDebugger::FPoseWatchTrack::GetDisplayNameInternal() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62989)

<a id="sym-63024"></a>

## RewindDebugger::FPoseWatchTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 47 · function

```
uint64 RewindDebugger::FPoseWatchTrack::GetObjectIdInternal() const
```

AST · строки 47–47

```
47 Возвращает ObjectId
```

<a id="sym-63025"></a>

## RewindDebugger::FPoseWatchTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 48 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FPoseWatchTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

[Разбор связанной реализации](symbols-0063.md#sym-62999)

<a id="sym-63026"></a>

## RewindDebugger::FPoseWatchTrack::GetSegmentData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 50 · prototype

```
TSharedPtr<SSegmentedTimelineView::FSegmentData> RewindDebugger::FPoseWatchTrack::GetSegmentData() const
```

[Разбор связанной реализации](symbols-0063.md#sym-62990)

<a id="sym-63027"></a>

## RewindDebugger::FPoseWatchesTrack::FPoseWatchesTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 69 · prototype

```
RewindDebugger::FPoseWatchesTrack::FPoseWatchesTrack(uint64 InObjectId)
```

[Разбор связанной реализации](symbols-0064.md#sym-63004)

<a id="sym-63028"></a>

## RewindDebugger::FPoseWatchesTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 72 · prototype

```
bool RewindDebugger::FPoseWatchesTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0064.md#sym-63005)

<a id="sym-63029"></a>

## RewindDebugger::FPoseWatchesTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 73 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FPoseWatchesTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63010)

<a id="sym-63030"></a>

## RewindDebugger::FPoseWatchesTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 75 · function

```
FName RewindDebugger::FPoseWatchesTrack::GetNameInternal() const
```

AST · строки 75–75

```
75 Возвращает "PoseWatches"
```

<a id="sym-63031"></a>

## RewindDebugger::FPoseWatchesTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 76 · function

```
FText RewindDebugger::FPoseWatchesTrack::GetDisplayNameInternal() const
```

Возвращает результат NSLOCTEXT с аргументами "RewindDebugger", "PoseWatchesTrackName", "Pose Watches". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает NSLOCTEXT("RewindDebugger", "PoseWatchesTrackName", "Pose Watches")
```

<a id="sym-63032"></a>

## RewindDebugger::FPoseWatchesTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 77 · function

```
uint64 RewindDebugger::FPoseWatchesTrack::GetObjectIdInternal() const
```

AST · строки 77–77

```
77 Возвращает ObjectId
```

<a id="sym-63033"></a>

## RewindDebugger::FPoseWatchesTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 78 · function

```
FSlateIcon RewindDebugger::FPoseWatchesTrack::GetIconInternal()
```

AST · строки 78–78

```
78 Возвращает Icon
```

<a id="sym-63034"></a>

## RewindDebugger::FPoseWatchesTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 90 · prototype

```
FName RewindDebugger::FPoseWatchesTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0063.md#sym-63000)

<a id="sym-63035"></a>

## RewindDebugger::FPoseWatchesTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 91 · prototype

```
FName RewindDebugger::FPoseWatchesTrackCreator::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63001)

<a id="sym-63036"></a>

## RewindDebugger::FPoseWatchesTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 92 · prototype

```
void RewindDebugger::FPoseWatchesTrackCreator::GetTrackTypesInternal(TArray<FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63002)

<a id="sym-63037"></a>

## RewindDebugger::FPoseWatchesTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 93 · prototype

```
TSharedPtr<FRewindDebuggerTrack> RewindDebugger::FPoseWatchesTrackCreator::CreateTrackInternal(const FObjectId & InObjectId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-63038"></a>

## RewindDebugger::FPoseWatchesTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PoseWatchTrack.h, строка 94 · prototype

```
bool RewindDebugger::FPoseWatchesTrackCreator::HasDebugInfoInternal(const FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63011)

<a id="sym-63039"></a>

## RewindDebugger::FPropertiesTrack::FPropertiesTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 28 · function

```
RewindDebugger::FPropertiesTrack::FPropertiesTrack(uint64 InObjectId)
```

AST · строки 28–31

```
28 Инициализирует — : ObjectId(InObjectId), bAreWatchedPropertiesDirty(false), TotalPropertyCountAtStart(0)
30 Записывает в Icon значение FSlateIconFinder::FindIconForClass(UObject::StaticClass())
```

<a id="sym-63040"></a>

## RewindDebugger::FPropertiesTrack::Initialize

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 33 · function

```
void RewindDebugger::FPropertiesTrack::Initialize()
```

AST с фрагментами · строки 33–47

```
35 Объявляет — FPropertyWatchManager * PropertyWatchManager = FPropertyWatchManager::Instance();
36 Вызывает check(PropertyWatchManager)
39 Вызывает PropertyWatchManager->OnPropertyWatched().AddSP(this, &FPropertiesTrack::OnPropertyWatched)
40 Вызывает PropertyWatchManager->OnPropertyUnwatched().AddSP(this, &FPropertiesTrack::OnPropertyUnwatched)
43 Перебор — for (const auto & WatchedProperty : PropertyWatchManager->GetWatchedProperties(ObjectId))
45   Вызывает AddTrackedProperty(WatchedProperty)
```

<a id="sym-63041"></a>

## RewindDebugger::FPropertiesTrack::GetTotalPropertyCountAtStart

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 49 · function

```
int64 RewindDebugger::FPropertiesTrack::GetTotalPropertyCountAtStart() const
```

AST · строки 49–52

```
51 Возвращает TotalPropertyCountAtStart
```

<a id="sym-63042"></a>

## RewindDebugger::FPropertiesTrack::AddTrackedProperty

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 54 · function

```
void RewindDebugger::FPropertiesTrack::AddTrackedProperty(uint32 InPropertyNameId)
```

AST с фрагментами · строки 54–131

```
57 Объявляет — const int32 PrevSize = ChildrenTracks.Num();
60 Если (InPropertyNameId && !ChildrenTracks.Contains(InPropertyNameId))
62   Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
63   Вызывает check(RewindDebugger)
64   Объявляет — const TraceServices::IAnalysisSession* Session = RewindDebugger->GetAnalysisSession();
67   Объявляет — const TRange<double> RecordingRange = RewindDebugger->GetCurrentTraceRange();
68   Объявляет — const double StartTime = RecordingRange.GetLowerBoundValue();
69   Объявляет — const double EndTime = RecordingRange.GetUpperBoundValue();
72   Объявляет — FObjectPropertyInfo FoundProperty;
73   Если (Session && FObjectPropertyHelpers::FindPropertyValueFromNameId(InPropertyNameId, ObjectId, *Session, StartTime, EndTime, FoundProperty))
75     Объявляет — FPropertyWatchManager * PropertyWatchManager = FPropertyWatchManager::Instance();
76     Фрагмент с неоднозначным синтаксисом — check(PropertyWatchManager) const
78     Объявляет — TSharedPtr<FPropertyTrack> * PrevPropertyTrack = &ChildrenTracks.Add(InPropertyNameId, FPropertyTrack::Create(ObjectId, MakeShared<FObjectPropertyInfo>(FoundProperty.Name, FoundProperty.Property), nullptr));
81     Объявляет — uint32 NextNameId = FoundProperty.Property.ParentNameId;
82     Объявляет — FObjectPropertyInfo FoundParentProperty {};
83     Цикл с условием — while (NextNameId)
86       Если (FObjectPropertyHelpers::FindPropertyValueFromNameId(NextNameId, ObjectId, *Session, StartTime, EndTime, FoundParentProperty))
88         Объявляет — const TSharedPtr<FPropertyTrack> * ParentPropertyTrack = ChildrenTracks.Find(NextNameId);
91         Если (!ParentPropertyTrack)
93           Записывает в ParentPropertyTrack значение &ChildrenTracks.Add(NextNameId, FPropertyTrack::Create(ObjectId, MakeShared<FObjectPropertyInfo>(FoundParentProperty.Name, FoundParentProperty.Property), nullptr))
97         Вызывает (*PrevPropertyTrack)->SetParent(*ParentPropertyTrack)
98         Вызывает (*ParentPropertyTrack)->AddUniqueChild(*PrevPropertyTrack)
99         Записывает в PrevPropertyTrack значение ParentPropertyTrack
102         Вызывает PropertyWatchManager->WatchProperty(ObjectId, NextNameId)
105         Записывает в NextNameId значение FoundParentProperty.Property.ParentNameId
107       Иначе
109         Вызывает UE_LOGF(LogRewindDebugger, Warning, "Failed to find parent property with named id {%d} while creating property watch track for {%ls}", FoundProperty.Property.ParentNameId, *FoundProperty.Name.ToString())
110         Выходит из ближайшего цикла или switch — break;
115     Записывает в bAreWatchedPropertiesDirty значение true
117   Иначе
119     Вызывает UE_LOGF(LogRewindDebugger, Warning, "Failed to find property with named id {%d} while creating its watch track.", FoundProperty.Property.NameId)
124 Если (PrevSize != ChildrenTracks.Num())
126   Вызывает ChildrenTracks.KeySort([](const uint32 A, const uint32 B) { return A < B; })
```

<a id="sym-63043"></a>

## RewindDebugger::FPropertiesTrack::AddTrackedProperty::__anon4ca5e6120102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 127 · function

```
RewindDebugger::FPropertiesTrack::AddTrackedProperty::__anon4ca5e6120102(const uint32 A, const uint32 B)
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — []
128 Возвращает A < B
```

<a id="sym-63044"></a>

## RewindDebugger::FPropertiesTrack::RemoveTrackedProperty

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 133 · function

```
void RewindDebugger::FPropertiesTrack::RemoveTrackedProperty(uint32 InPropertyNameId)
```

AST с фрагментами · строки 133–204

```
135 Если (InPropertyNameId)
137   Объявляет — FPropertyWatchManager * PropertyWatchManager = FPropertyWatchManager::Instance();
138   Фрагмент с неоднозначным синтаксисом — check(PropertyWatchManager) // Cache size before modification const
141   Объявляет — int32 PrevSize = ChildrenTracks.Num();
143   Если (const TSharedPtr<FPropertyTrack> * ToRemoveProperty = ChildrenTracks.Find(InPropertyNameId))
146     Объявляет — TArray<TConstArrayView<TSharedPtr<FPropertyTrack>>> Stack;
147     Вызывает Stack.Push((*ToRemoveProperty)->GetChildren())
151     Если (const uint32 ParentNameId = (*ToRemoveProperty)->GetObjectProperty()->Property.ParentNameId)
153       Объявляет — const TSharedPtr<FPropertyTrack> * ParentProperty = ChildrenTracks.Find(ParentNameId);
155       Если (ParentProperty)
157         Вызывает (*ParentProperty)->RemoveChild(*ToRemoveProperty)
159       Иначе
161         Вызывает UE_LOGF(LogRewindDebugger, Warning, "Unable to find watch track for parent property with id {%d}", ParentNameId)
165     Вызывает ChildrenTracks.Remove((*ToRemoveProperty)->GetObjectProperty()->Property.NameId)
168     Вызывает PropertyWatchManager->UnwatchProperty(ObjectId, InPropertyNameId)
172     Цикл с условием — while (!Stack.IsEmpty())
175       Объявляет — TConstArrayView<TSharedPtr<FPropertyTrack>> Parent = Stack.Top();
176       Вызывает Stack.Pop(EAllowShrinking::No)
179       Перебор — for (const TSharedPtr<FPropertyTrack> & Child : Parent)
182         Вызывает ChildrenTracks.Remove(Child->GetObjectProperty()->Property.NameId)
185         Вызывает PropertyWatchManager->UnwatchProperty(ObjectId, Child->GetObjectProperty()->Property.NameId)
188         Вызывает Stack.Push(Child->GetChildren())
192     Записывает в bAreWatchedPropertiesDirty значение true
196   Если (PrevSize != ChildrenTracks.Num())
198     Вызывает ChildrenTracks.KeySort([](const uint32 A, const uint32 B) { return A < B; })
```

<a id="sym-63045"></a>

## RewindDebugger::FPropertiesTrack::RemoveTrackedProperty::__anon4ca5e6120202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 199 · function

```
RewindDebugger::FPropertiesTrack::RemoveTrackedProperty::__anon4ca5e6120202(const uint32 A, const uint32 B)
```

Лямбда AST · строки 199–201

```
198 Захват лямбды — []
200 Возвращает A < B
```

<a id="sym-63046"></a>

## RewindDebugger::FPropertiesTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 206 · function

```
bool RewindDebugger::FPropertiesTrack::UpdateInternal()
```

AST · строки 206–222

```
208 Объявляет — bool bChanged = bAreWatchedPropertiesDirty;
209 Записывает в bAreWatchedPropertiesDirty значение false
212 Перебор — for (const TTuple<uint32, TSharedPtr<FPropertyTrack>> & PropertyWatch : ChildrenTracks)
215   Если (PropertyWatch.Value->GetObjectProperty()->Property.ParentId == INDEX_NONE)
217     Записывает в bChanged значение PropertyWatch.Value->Update() || bChanged
221 Возвращает bChanged
```

<a id="sym-63047"></a>

## RewindDebugger::FPropertiesTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 224 · function

```
TSharedPtr<SWidget> RewindDebugger::FPropertiesTrack::GetDetailsViewInternal()
```

AST · строки 224–232

```
227 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
228 Объявляет — TSharedRef<SObjectPropertiesView> Widget = SNew(SObjectPropertiesView, ObjectId, RewindDebugger->CurrentTraceTime(), *RewindDebugger->GetAnalysisSession()) .CurrentTime_Raw(RewindDebugger, &IRewindDebugger::CurrentTraceTime);
231 Возвращает Widget
```

<a id="sym-63048"></a>

## RewindDebugger::FPropertiesTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 234 · function

```
FSlateIcon RewindDebugger::FPropertiesTrack::GetIconInternal()
```

AST · строки 234–237

```
236 Возвращает Icon
```

<a id="sym-63049"></a>

## RewindDebugger::FPropertiesTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 239 · function

```
FName RewindDebugger::FPropertiesTrack::GetNameInternal() const
```

AST · строки 239–243

```
241 Объявляет — static FName Name = "PropertyWatch";
242 Возвращает Name
```

<a id="sym-63050"></a>

## RewindDebugger::FPropertiesTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 245 · function

```
FText RewindDebugger::FPropertiesTrack::GetDisplayNameInternal() const
```

AST · строки 245–249

```
247 Объявляет — static FText DisplayName = LOCTEXT("PropertyTrackName", "Properties");
248 Возвращает DisplayName
```

<a id="sym-63051"></a>

## RewindDebugger::FPropertiesTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 251 · function

```
uint64 RewindDebugger::FPropertiesTrack::GetObjectIdInternal() const
```

AST · строки 251–254

```
253 Возвращает ObjectId
```

<a id="sym-63052"></a>

## RewindDebugger::FPropertiesTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 256 · function

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FPropertiesTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 256–268

```
259 Перебор — for (const TTuple<uint32, TSharedPtr<FPropertyTrack>>& PropertyWatch : ChildrenTracks)
261   Если (!PropertyWatch.Value->GetObjectProperty()->Property.ParentNameId)
263     Вызывает OutTracks.Push(PropertyWatch.Value)
267 Возвращает {}
```

<a id="sym-63053"></a>

## RewindDebugger::FPropertiesTrack::OnPropertyWatched

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 270 · function

```
void RewindDebugger::FPropertiesTrack::OnPropertyWatched(uint64 InObjectId,uint32 InPropertyNameId)
```

AST · строки 270–276

```
272 Если (InObjectId == ObjectId)
274   Вызывает AddTrackedProperty(InPropertyNameId)
```

<a id="sym-63054"></a>

## RewindDebugger::FPropertiesTrack::OnPropertyUnwatched

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 278 · function

```
void RewindDebugger::FPropertiesTrack::OnPropertyUnwatched(uint64 InObjectId,uint32 InPropertyNameId)
```

AST · строки 278–284

```
280 Если (InObjectId == ObjectId)
282   Вызывает RemoveTrackedProperty(InPropertyNameId)
```

<a id="sym-63055"></a>

## RewindDebugger::FPropertiesTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 290 · function

```
FName RewindDebugger::FPropertiesTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 290–293

```
292 Возвращает UObject::StaticClass()->GetFName()
```

<a id="sym-63056"></a>

## RewindDebugger::FPropertiesTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 296 · function

```
FName RewindDebugger::FPropertiesTrackCreator::GetNameInternal() const
```

AST · строки 296–299

```
298 Возвращает PropertiesTrackCreatorName
```

<a id="sym-63057"></a>

## RewindDebugger::FPropertiesTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 301 · function

```
void RewindDebugger::FPropertiesTrackCreator::GetTrackTypesInternal(TArray<FRewindDebuggerTrackType> & Types) const
```

AST · строки 301–304

```
303 Вызывает Types.Add({PropertiesTrackCreatorName, LOCTEXT("Properties", "Properties")})
```

<a id="sym-63058"></a>

## RewindDebugger::FPropertiesTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 307 · function

```
TSharedPtr<FRewindDebuggerTrack> RewindDebugger::FPropertiesTrackCreator::CreateTrackInternal(const FObjectId & InObjectId) const
```

AST · строки 307–314

```
309 Объявляет — TSharedRef<FPropertiesTrack> NewTrack = MakeShared<FPropertiesTrack>(InObjectId.GetMainId());
311 Вызывает NewTrack->Initialize()
313 Возвращает NewTrack
```

<a id="sym-63059"></a>

## RewindDebugger::FPropertiesTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 316 · function

```
bool RewindDebugger::FPropertiesTrackCreator::HasDebugInfoInternal(const FObjectId & InObjectId) const
```

AST · строки 316–334

```
318 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPropertiesTrack::HasDebugInfoInternal)
319 Объявляет — bool bHasData = false;
321 Если (const TraceServices::IAnalysisSession* AnalysisSession = IRewindDebugger::Instance()->GetAnalysisSession())
323   Если (const FGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName))
325     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
326     Вызывает GameplayProvider->ReadObjectPropertiesTimeline(InObjectId.GetMainId(), [&bHasData](const IGameplayProvider::ObjectPropertiesTimeline & ObjPropsTimeline) { bHasData = true; })
333 Возвращает bHasData
```

<a id="sym-63060"></a>

## RewindDebugger::FPropertiesTrackCreator::HasDebugInfoInternal::__anon4ca5e6120302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.cpp, строка 327 · function

```
RewindDebugger::FPropertiesTrackCreator::HasDebugInfoInternal::__anon4ca5e6120302(const IGameplayProvider::ObjectPropertiesTimeline & ObjPropsTimeline)
```

Лямбда AST · строки 327–329

```
326 Захват лямбды — [&bHasData]
328 Записывает в bHasData значение true
```

<a id="sym-63061"></a>

## RewindDebugger::FPropertiesTrack::FPropertiesTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.h, строка 23 · prototype

```
RewindDebugger::FPropertiesTrack::FPropertiesTrack(uint64 InObjectId)
```

[Разбор связанной реализации](symbols-0064.md#sym-63039)

Комментарий исходника

```
Constructor
```

<a id="sym-63062"></a>

## RewindDebugger::FPropertiesTrack::Initialize

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.h, строка 26 · prototype

```
void RewindDebugger::FPropertiesTrack::Initialize()
```

[Разбор связанной реализации](symbols-0064.md#sym-63040)

Комментарий исходника

```
Initialize properties track
```

<a id="sym-63063"></a>

## RewindDebugger::FPropertiesTrack::GetTotalPropertyCountAtStart

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.h, строка 29 · prototype

```
int64 RewindDebugger::FPropertiesTrack::GetTotalPropertyCountAtStart() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63041)

Комментарий исходника

```
@return Total property count for traced object at the start of recording
```

<a id="sym-63064"></a>

## RewindDebugger::FPropertiesTrack::AddTrackedProperty

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.h, строка 32 · prototype

```
void RewindDebugger::FPropertiesTrack::AddTrackedProperty(uint32 InPropertyNameId)
```

[Разбор связанной реализации](symbols-0064.md#sym-63042)

Комментарий исходника

```
Add a property from the Rewind Debugger timeline
```

<a id="sym-63065"></a>

## RewindDebugger::FPropertiesTrack::RemoveTrackedProperty

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.h, строка 35 · prototype

```
void RewindDebugger::FPropertiesTrack::RemoveTrackedProperty(uint32 InPropertyNameId)
```

[Разбор связанной реализации](symbols-0064.md#sym-63044)

Комментарий исходника

```
Remove a property from the Rewind Debugger timeline
```

<a id="sym-63066"></a>

## RewindDebugger::FPropertiesTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.h, строка 39 · prototype

```
bool RewindDebugger::FPropertiesTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0064.md#sym-63046)

Комментарий исходника

```
Begin IRewindDebuggerTrack interface
```

<a id="sym-63067"></a>

## RewindDebugger::FPropertiesTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.h, строка 40 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FPropertiesTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0064.md#sym-63047)

<a id="sym-63068"></a>

## RewindDebugger::FPropertiesTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.h, строка 41 · prototype

```
FSlateIcon RewindDebugger::FPropertiesTrack::GetIconInternal()
```

[Разбор связанной реализации](symbols-0064.md#sym-63048)

<a id="sym-63069"></a>

## RewindDebugger::FPropertiesTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.h, строка 42 · prototype

```
FName RewindDebugger::FPropertiesTrack::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63049)

<a id="sym-63070"></a>

## RewindDebugger::FPropertiesTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.h, строка 43 · prototype

```
FText RewindDebugger::FPropertiesTrack::GetDisplayNameInternal() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63050)

<a id="sym-63071"></a>

## RewindDebugger::FPropertiesTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.h, строка 44 · prototype

```
uint64 RewindDebugger::FPropertiesTrack::GetObjectIdInternal() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63051)

<a id="sym-63072"></a>

## RewindDebugger::FPropertiesTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.h, строка 45 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FPropertiesTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63052)

<a id="sym-63073"></a>

## RewindDebugger::FPropertiesTrack::OnPropertyWatched

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.h, строка 49 · prototype

```
void RewindDebugger::FPropertiesTrack::OnPropertyWatched(uint64 InObjectId,uint32 InPropertyNameId)
```

[Разбор связанной реализации](symbols-0064.md#sym-63053)

Комментарий исходника

```
Event handler used to create tracks for watched properties
```

<a id="sym-63074"></a>

## RewindDebugger::FPropertiesTrack::OnPropertyUnwatched

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.h, строка 52 · prototype

```
void RewindDebugger::FPropertiesTrack::OnPropertyUnwatched(uint64 InObjectId,uint32 InPropertyNameId)
```

[Разбор связанной реализации](symbols-0064.md#sym-63054)

Комментарий исходника

```
Event handler used to delete tracks for an unwatched properties
```

<a id="sym-63075"></a>

## RewindDebugger::FPropertiesTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.h, строка 77 · prototype

```
FName RewindDebugger::FPropertiesTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63055)

Комментарий исходника

```
Begin IRewindDebuggerTrackCreator interface
```

<a id="sym-63076"></a>

## RewindDebugger::FPropertiesTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.h, строка 78 · prototype

```
FName RewindDebugger::FPropertiesTrackCreator::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63056)

<a id="sym-63077"></a>

## RewindDebugger::FPropertiesTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.h, строка 79 · prototype

```
void RewindDebugger::FPropertiesTrackCreator::GetTrackTypesInternal(TArray<FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63057)

<a id="sym-63078"></a>

## RewindDebugger::FPropertiesTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.h, строка 80 · prototype

```
TSharedPtr<FRewindDebuggerTrack> RewindDebugger::FPropertiesTrackCreator::CreateTrackInternal(const FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63058)

<a id="sym-63079"></a>

## RewindDebugger::FPropertiesTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertiesTrack.h, строка 81 · prototype

```
bool RewindDebugger::FPropertiesTrackCreator::HasDebugInfoInternal(const FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63059)

<a id="sym-63080"></a>

## FObjectPropertyHelpers::GetPropertyColor

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyHelpers.cpp, строка 13 · function

```
FLinearColor FObjectPropertyHelpers::GetPropertyColor(const FObjectPropertyValue & InProperty)
```

AST с фрагментами · строки 13–68

```
15 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
16 Вызывает check(RewindDebugger)
18 Если (const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession())
20   Если (const FGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName))
22     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
24     Объявляет — static const FString FloatString = TEXT("float");
25     Объявляет — static const FString DoubleString = TEXT("double");
26     Объявляет — static const FString UInt8String = TEXT("uint8");
27     Объявляет — static const FString Int32String = TEXT("int32");
28     Объявляет — static const FString Int64String = TEXT("int64");
31     Объявляет — const FString TypeString = GameplayProvider->GetPropertyName(InProperty.TypeStringId);
32     Объявляет — const FString ValueString = InProperty.Value;
36     Если (TypeString.Equals(FloatString))
38       Возвращает FLinearColor(0.357667f, 1.0f, 0.060000f, 1.0f)
40     Иначе
40       Если (TypeString.Equals(DoubleString))
42         Возвращает FLinearColor(0.039216f, 0.666667f, 0.0f, 1.0f)
44       Иначе
44         Если (IsBoolProperty(ValueString, TypeString))
46           Возвращает FLinearColor(0.300000f, 0.0f, 0.0f, 1.0f)
48         Иначе
48           Если (TypeString.Equals(UInt8String))
50             Возвращает FLinearColor(0.0f, 0.160000f, 0.131270f, 1.0f)
52           Иначе
52             Если (TypeString.Equals(Int32String))
54               Возвращает FLinearColor(0.013575f, 0.770000f, 0.429609f, 1.0f)
56             Иначе
56               Если (TypeString.Equals(Int64String))
58                 Возвращает FLinearColor(0.413575f, 0.770000f, 0.429609f, 1.0f)
60               Иначе
60                 Если (ValueString.IsNumeric())
62                   Возвращает FLinearColor(0.607717f, 0.224984f, 1.0f, 1.0f)
67 Возвращает FLinearColor(0.750000f, 0.6f, 0.4f, 1.0f)
```

<a id="sym-63081"></a>

## FObjectPropertyHelpers::GetVariantNodeFromProperty

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyHelpers.cpp, строка 70 · function

```
TSharedRef<FVariantTreeNode> FObjectPropertyHelpers::GetVariantNodeFromProperty(uint32 InPropertyIndex,const IGameplayProvider & InGameplayProvider,const TConstArrayView<FObjectPropertyValue> & InStorage)
```

AST · строки 70–120

```
72 Объявляет — static const FString Int32String = TEXT("int32");
73 Объявляет — static const FString FloatString = TEXT("float");
74 Объявляет — static const FString FVectorString = TEXT("FVector");
75 Объявляет — static const FString FVector2DString = TEXT("FVector2D");
76 Объявляет — static const FString FQuatString = TEXT("FQuat");
78 Объявляет — const FObjectPropertyValue & InValue = InStorage[InPropertyIndex];
80 Объявляет — const FText DisplayName = FText::FromName(GetPropertyDisplayName(InValue, InGameplayProvider));
81 Объявляет — const FString PropertyTypeString = InGameplayProvider.GetPropertyName(InValue.TypeStringId);
83 Объявляет — TSharedPtr<FVariantTreeNode> OutputNode;
85 Если (IsBoolProperty(InValue.Value, PropertyTypeString))
87   Записывает в OutputNode значение FVariantTreeNode::MakeBool(DisplayName, FString(InValue.Value).ToBool())
89 Иначе
89   Если (PropertyTypeString.Equals(Int32String))
91     Записывает в OutputNode значение FVariantTreeNode::MakeInt32(DisplayName, InValue.ValueAsFloat)
93   Иначе
93     Если (PropertyTypeString.Equals(FloatString))
95       Записывает в OutputNode значение FVariantTreeNode::MakeFloat(DisplayName, InValue.ValueAsFloat)
97     Иначе
97       Если (PropertyTypeString.Equals(FVectorString))
99         Объявляет — const FVector& Vec3 = FVector(InStorage[InPropertyIndex + 1].ValueAsFloat,InStorage[InPropertyIndex + 2].ValueAsFloat,InStorage[InPropertyIndex + 3].ValueAsFloat);
100         Записывает в OutputNode значение FVariantTreeNode::MakeVector(DisplayName, Vec3)
102       Иначе
102         Если (PropertyTypeString.Equals(FVector2DString))
104           Объявляет — const FVector2D Vec2D = { InStorage[InPropertyIndex + 1].ValueAsFloat, InStorage[InPropertyIndex + 2].ValueAsFloat };
105           Записывает в OutputNode значение FVariantTreeNode::MakeVector2D(DisplayName, Vec2D)
107         Иначе
107           Если (PropertyTypeString.Equals(FQuatString))
109             Объявляет — const FQuat Quat = { InStorage[InPropertyIndex + 1].ValueAsFloat, InStorage[InPropertyIndex + 2].ValueAsFloat, InStorage[InPropertyIndex + 3].ValueAsFloat, InStorage[InPropertyIndex + 4].ValueAsFloat };
110             Записывает в OutputNode значение FVariantTreeNode::MakeVector(DisplayName, Quat.Euler())
112           Иначе
114             Записывает в OutputNode значение FVariantTreeNode::MakeString(DisplayName, InValue.Value)
117 Вызывает OutputNode->SetPropertyNameId(InValue.NameId)
119 Возвращает OutputNode.ToSharedRef()
```

<a id="sym-63082"></a>

## FObjectPropertyHelpers::IsBoolProperty

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyHelpers.cpp, строка 122 · function

```
bool FObjectPropertyHelpers::IsBoolProperty(const FString & InPropertyValueString,const FString & InPropertyTypeString)
```

AST · строки 122–130

```
124 Объявляет — static const FString BoolString = TEXT("bool");
125 Объявляет — static const FString FalseString = TEXT("false");
126 Объявляет — static const FString TrueString = TEXT("true");
129 Возвращает InPropertyTypeString.Equals(BoolString) || InPropertyValueString.Equals(FalseString, ESearchCase::IgnoreCase) || InPropertyValueString.Equals(TrueString, ESearchCase::IgnoreCase)
```

<a id="sym-63083"></a>

## FObjectPropertyHelpers::GetPropertyDisplayName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyHelpers.cpp, строка 132 · function

```
FName FObjectPropertyHelpers::GetPropertyDisplayName(const FObjectPropertyValue & InProperty,const IGameplayProvider & InGameplayProvider)
```

AST · строки 132–159

```
135 Объявляет — const TCHAR * Name = InGameplayProvider.GetPropertyName(InProperty.NameId);
136 Объявляет — FString StringName { Name };
140 Объявляет — int32 SplitPos;
141 Если (StringName.FindLastChar('.', SplitPos))
143   Записывает в StringName значение StringName.RightChop(SplitPos + 1)
149 Объявляет — const bool bIsBool = IsBoolProperty(InProperty.Value, InGameplayProvider.GetPropertyName(InProperty.TypeStringId));
151 Ветка препроцессора — #if WITH_EDITOR
152   Объявляет — const UEditorStyleSettings* Settings = GetDefault<UEditorStyleSettings>();
153   Объявляет — const FName OutputName = Settings->bShowFriendlyNames ? *FName::NameToDisplayString(StringName, bIsBool) : *StringName;
154   Ветка препроцессора — #else
155     Объявляет — const FName OutputName = *FName::NameToDisplayString(StringName, bIsBool);
158 Возвращает OutputName
```

<a id="sym-63084"></a>

## FObjectPropertyHelpers::GetPropertyIcon

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyHelpers.cpp, строка 161 · function

```
FSlateIcon FObjectPropertyHelpers::GetPropertyIcon(const FObjectPropertyValue & InProperty)
```

AST с фрагментами · строки 161–189

```
163 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
164 Вызывает check(RewindDebugger)
166 Если (const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession())
168   Если (const FGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName))
170     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
171     Объявляет — const FString PropertyTypeString = GameplayProvider->GetPropertyName(InProperty.TypeStringId);
173     Если (PropertyTypeString.StartsWith(TEXT("TArray")))
175       Возвращает FSlateIcon("EditorStyle", "Kismet.VariableList.ArrayTypeIcon")
177     Иначе
177       Если (PropertyTypeString.StartsWith(TEXT("TMap")))
179         Возвращает FSlateIcon("EditorStyle", "Kismet.VariableList.MapKeyTypeIcon", NAME_None, "Kismet.VariableList.MapValueTypeIcon")
181       Иначе
181         Если (PropertyTypeString.StartsWith(TEXT("TSet")))
183           Возвращает FSlateIcon("EditorStyle", "Kismet.VariableList.SetTypeIcon")
188 Возвращает FSlateIcon("EditorStyle", "Kismet.VariableList.TypeIcon")
```

<a id="sym-63085"></a>

## FObjectPropertyHelpers::ReadObjectPropertyValueCached

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyHelpers.cpp, строка 191 · function

```
TPair<const FObjectPropertyValue *,uint32> FObjectPropertyHelpers::ReadObjectPropertyValueCached(RewindDebugger::FObjectPropertyInfo & InProperty,uint64 InObjectId,const IGameplayProvider & InGameplayProvider,const FObjectPropertiesMessage & InMessage)
```

AST · строки 191–234

```
193 Объявляет — TPair<const FObjectPropertyValue *, uint32> Output = { nullptr, 0 };
195 Вызывает InGameplayProvider.ReadObjectPropertiesStorage(InObjectId, InMessage, [&InProperty, &InMessage, &Output](const TConstArrayView<FObjectPropertyValue> & InStorage) { // Attempt to use cached index if (InProperty.CachedId != INDEX_NONE && InStorage.IsValidIndex(InProperty.CachedId)) { const FObjectPropertyValue & FoundPropertyValue = InStorage[InProperty.CachedId]; // Found property used previous known index. if (InProperty.Property.NameId == FoundPropertyValue.NameId) { Output.Key = &FoundPropertyValue; Output.Value = InProperty.CachedId; return; } } // No constant time access, now using linear search. { const int64 TotalPropertyCount = InMessage.PropertyValueEndIndex - InMessage.PropertyValueStartIndex; for (int64 i = 0; i < TotalPropertyCount; ++i) { if (InStorage.IsValidIndex(i)) { const FObjectPropertyValue & FoundPropertyValue = InStorage[i]; if (InProperty.Property.NameId == FoundPropertyValue.NameId) { InProperty.CachedId = i; Output.Key = &FoundPropertyValue; Output.Value = InProperty.CachedId; return; } } } } })
233 Возвращает Output
```

<a id="sym-63086"></a>

## FObjectPropertyHelpers::ReadObjectPropertyValueCached::__anon72654ac80102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyHelpers.cpp, строка 196 · function

```
FObjectPropertyHelpers::ReadObjectPropertyValueCached::__anon72654ac80102(const TConstArrayView<FObjectPropertyValue> & InStorage)
```

Лямбда AST · строки 196–231

```
195 Захват лямбды — [&InProperty, &InMessage, &Output]
198 Если (InProperty.CachedId != INDEX_NONE && InStorage.IsValidIndex(InProperty.CachedId))
200   Объявляет — const FObjectPropertyValue & FoundPropertyValue = InStorage[InProperty.CachedId];
203   Если (InProperty.Property.NameId == FoundPropertyValue.NameId)
205     Записывает в Output.Key значение &FoundPropertyValue
206     Записывает в Output.Value значение InProperty.CachedId
207     Завершает вызов без значения
213 Объявляет — const int64 TotalPropertyCount = InMessage.PropertyValueEndIndex - InMessage.PropertyValueStartIndex;
215 Цикл — for (int64 i = 0; i < TotalPropertyCount; ++i)
217   Если (InStorage.IsValidIndex(i))
219     Объявляет — const FObjectPropertyValue & FoundPropertyValue = InStorage[i];
220     Если (InProperty.Property.NameId == FoundPropertyValue.NameId)
222       Записывает в InProperty.CachedId значение i
224       Записывает в Output.Key значение &FoundPropertyValue
225       Записывает в Output.Value значение InProperty.CachedId
226       Завершает вызов без значения
```

<a id="sym-63087"></a>

## FObjectPropertyHelpers::FindPropertyValueFromNameId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyHelpers.cpp, строка 236 · function

```
bool FObjectPropertyHelpers::FindPropertyValueFromNameId(uint32 InPropertyNameId,uint64 InObjectId,const TraceServices::IAnalysisSession & InSession,double InStartTime,double InEndTime,RewindDebugger::FObjectPropertyInfo & InOutProperty)
```

AST · строки 236–269

```
238 Объявляет — bool bFoundProperty = false;
240 Если (const FGameplayProvider* GameplayProvider = InSession.ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName))
242   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
243   Вызывает GameplayProvider->ReadObjectPropertiesTimeline(InObjectId, [InStartTime, InEndTime, GameplayProvider, InObjectId, InPropertyNameId, &bFoundProperty, &InOutProperty](const IGameplayProvider::ObjectPropertiesTimeline & InObjPropsTimeline) { InObjPropsTimeline.EnumerateEvents(InStartTime, InEndTime, [GameplayProvider, InObjectId, InPropertyNameId, &bFoundProperty, &InOutProperty](double InStartTimeProcedure, double InEndTimeProcedure, uint32 InDepth, const FObjectPropertiesMessage& InMessage) -> TraceServices::EEventEnumerate { GameplayProvider->ReadObjectPropertiesStorage(InObjectId, InMessage, [GameplayProvider, InPropertyNameId, &bFoundProperty, &InOutProperty](const TConstArrayView<FObjectPropertyValue> & InStorage) { for (int32 i = 0; i < InStorage.Num(); ++i) { if (!bFoundProperty && InStorage[i].NameId == InPropertyNameId) { InOutProperty.Property = InStorage[i]; InOutProperty.Name = GetPropertyDisplayName(InStorage[i], *GameplayProvider); InOutProperty.CachedId = INDEX_NONE; bFoundProperty = true; return; } } }); return bFoundProperty ? TraceServices::EEventEnumerate::Stop : TraceServices::EEventEnumerate::Continue; }); })
268 Возвращает bFoundProperty
```

<a id="sym-63088"></a>

## FObjectPropertyHelpers::FindPropertyValueFromNameId::__anon72654ac80202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyHelpers.cpp, строка 244 · function

```
FObjectPropertyHelpers::FindPropertyValueFromNameId::__anon72654ac80202(const IGameplayProvider::ObjectPropertiesTimeline & InObjPropsTimeline)
```

Лямбда AST · строки 244–265

```
243 Захват лямбды — [InStartTime, InEndTime, GameplayProvider, InObjectId, InPropertyNameId, &bFoundProperty, &InOutProperty]
245 Вызывает InObjPropsTimeline.EnumerateEvents(InStartTime, InEndTime, [GameplayProvider, InObjectId, InPropertyNameId, &bFoundProperty, &InOutProperty](double InStartTimeProcedure, double InEndTimeProcedure, uint32 InDepth, const FObjectPropertiesMessage& InMessage) -> TraceServices::EEventEnumerate { GameplayProvider->ReadObjectPropertiesStorage(InObjectId, InMessage, [GameplayProvider, InPropertyNameId, &bFoundProperty, &InOutProperty](const TConstArrayView<FObjectPropertyValue> & InStorage) { for (int32 i = 0; i < InStorage.Num(); ++i) { if (!bFoundProperty && InStorage[i].NameId == InPropertyNameId) { InOutProperty.Property = InStorage[i]; InOutProperty.Name = GetPropertyDisplayName(InStorage[i], *GameplayProvider); InOutProperty.CachedId = INDEX_NONE; bFoundProperty = true; return; } } }); return bFoundProperty ? TraceServices::EEventEnumerate::Stop : TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-63089"></a>

## FObjectPropertyHelpers::FindPropertyValueFromNameId::__anon72654ac80202::__anon72654ac80302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyHelpers.cpp, строка 246 · function

```
TraceServices::EEventEnumerate FObjectPropertyHelpers::FindPropertyValueFromNameId::__anon72654ac80202::__anon72654ac80302(double InStartTimeProcedure, double InEndTimeProcedure, uint32 InDepth, const FObjectPropertiesMessage& InMessage)
```

Лямбда AST · строки 246–264

```
245 Захват лямбды — [GameplayProvider, InObjectId, InPropertyNameId, &bFoundProperty, &InOutProperty]
247 Вызывает GameplayProvider->ReadObjectPropertiesStorage(InObjectId, InMessage, [GameplayProvider, InPropertyNameId, &bFoundProperty, &InOutProperty](const TConstArrayView<FObjectPropertyValue> & InStorage) { for (int32 i = 0; i < InStorage.Num(); ++i) { if (!bFoundProperty && InStorage[i].NameId == InPropertyNameId) { InOutProperty.Property = InStorage[i]; InOutProperty.Name = GetPropertyDisplayName(InStorage[i], *GameplayProvider); InOutProperty.CachedId = INDEX_NONE; bFoundProperty = true; return; } } })
263 Возвращает bFoundProperty ? TraceServices::EEventEnumerate::Stop : TraceServices::EEventEnumerate::Continue
```

<a id="sym-63090"></a>

## FObjectPropertyHelpers::FindPropertyValueFromNameId::__anon72654ac80202::__anon72654ac80302::__anon72654ac80402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyHelpers.cpp, строка 248 · function

```
FObjectPropertyHelpers::FindPropertyValueFromNameId::__anon72654ac80202::__anon72654ac80302::__anon72654ac80402(const TConstArrayView<FObjectPropertyValue> & InStorage)
```

Лямбда AST · строки 248–261

```
247 Захват лямбды — [GameplayProvider, InPropertyNameId, &bFoundProperty, &InOutProperty]
249 Цикл — for (int32 i = 0; i < InStorage.Num(); ++i)
251   Если (!bFoundProperty && InStorage[i].NameId == InPropertyNameId)
253     Записывает в InOutProperty.Property значение InStorage[i]
254     Записывает в InOutProperty.Name значение GetPropertyDisplayName(InStorage[i], *GameplayProvider)
255     Записывает в InOutProperty.CachedId значение INDEX_NONE
257     Записывает в bFoundProperty значение true
258     Завершает вызов без значения
```

<a id="sym-63091"></a>

## FObjectPropertyHelpers::IsBoolProperty

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyHelpers.h, строка 23 · prototype

```
bool FObjectPropertyHelpers::IsBoolProperty(const FString & InPropertyValueString,const FString & InPropertyTypeString)
```

[Разбор связанной реализации](symbols-0064.md#sym-63082)

Комментарий исходника

```
@return True if traced property was a FBoolProperty.
```

<a id="sym-63092"></a>

## FObjectPropertyHelpers::GetPropertyDisplayName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyHelpers.h, строка 26 · prototype

```
FName FObjectPropertyHelpers::GetPropertyDisplayName(const FObjectPropertyValue & InProperty,const IGameplayProvider & InGameplayProvider)
```

[Разбор связанной реализации](symbols-0064.md#sym-63083)

Комментарий исходника

```
@return Get formatted property display name
```

<a id="sym-63093"></a>

## FObjectPropertyHelpers::GetPropertyIcon

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyHelpers.h, строка 29 · prototype

```
FSlateIcon FObjectPropertyHelpers::GetPropertyIcon(const FObjectPropertyValue & InProperty)
```

[Разбор связанной реализации](symbols-0064.md#sym-63084)

Комментарий исходника

```
@return Icon associated with the given property's type
```

<a id="sym-63094"></a>

## FObjectPropertyHelpers::GetPropertyColor

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyHelpers.h, строка 32 · prototype

```
FLinearColor FObjectPropertyHelpers::GetPropertyColor(const FObjectPropertyValue & InProperty)
```

[Разбор связанной реализации](symbols-0064.md#sym-63080)

Комментарий исходника

```
@return Color associated with the given property's type
```

<a id="sym-63095"></a>

## FObjectPropertyHelpers::GetVariantNodeFromProperty

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyHelpers.h, строка 37 · prototype

```
TSharedRef<FVariantTreeNode> FObjectPropertyHelpers::GetVariantNodeFromProperty(uint32 InPropertyIndex,const IGameplayProvider & InGameplayProvider,const TConstArrayView<FObjectPropertyValue> & InStorage)
```

[Разбор связанной реализации](symbols-0064.md#sym-63081)

Комментарий исходника

```
@return Variant display node from traced property
 @note Assumes an FAnalysisSessionReadScope has been created before accessing data in InStorage variable.
```

<a id="sym-63096"></a>

## FObjectPropertyHelpers::ReadObjectPropertyValueCached

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyHelpers.h, строка 40 · prototype

```
TPair<const FObjectPropertyValue *,uint32> FObjectPropertyHelpers::ReadObjectPropertyValueCached(RewindDebugger::FObjectPropertyInfo & InProperty,uint64 InObjectId,const IGameplayProvider & InGameplayProvider,const FObjectPropertiesMessage & InMessage)
```

[Разбор связанной реализации](symbols-0064.md#sym-63085)

Комментарий исходника

```
@return Read track's property traced value
```

<a id="sym-63097"></a>

## FObjectPropertyHelpers::FindPropertyValueFromNameId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyHelpers.h, строка 46 · prototype

```
bool FObjectPropertyHelpers::FindPropertyValueFromNameId(uint32 InPropertyNameId,uint64 InObjectId,const TraceServices::IAnalysisSession & InSession,double InStartTime,double InEndTime,RewindDebugger::FObjectPropertyInfo & InOutProperty)
```

[Разбор связанной реализации](symbols-0064.md#sym-63087)

Комментарий исходника

```
Find object property value given a named id.
@return True if property was found, false otherwise.
```

<a id="sym-63098"></a>

## RewindDebugger::FPropertyTrack::FPropertyTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 30 · function

```
RewindDebugger::FPropertyTrack::FPropertyTrack(uint64 InObjectId,const TSharedPtr<FObjectPropertyInfo> & InObjectProperty,const TSharedPtr<FPropertyTrack> & InParentTrack)
```

AST · строки 30–33

```
30 Инициализирует — : ObjectId(InObjectId), ObjectProperty(InObjectProperty), Parent(InParentTrack)
32 Записывает в Icon значение FObjectPropertyHelpers::GetPropertyIcon(InObjectProperty->Property)
```

<a id="sym-63099"></a>

## RewindDebugger::FPropertyTrack::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 35 · function

```
void RewindDebugger::FPropertyTrack::BuildContextMenu(FToolMenuSection & InMenuSection)
```

AST с фрагментами · строки 35–56

```
37 Ветка препроцессора — #if WITH_EDITOR
38   Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
39   Вызывает check(RewindDebugger)
41   Вызывает InMenuSection.AddMenuEntry(NAME_None, LOCTEXT("RemovePropertyTrack", "Remove Property Track"), LOCTEXT("RemovePropertyTrackTooltip", "Remove traced property track from timeline"), {}, FUIAction(FExecuteAction::CreateLambda([this]() { FPropertyWatchManager * PropertyWatchManager = FPropertyWatchManager::Instance(); check(PropertyWatchManager) if (!PropertyWatchManager->UnwatchProperty(ObjectId, ObjectProperty->Property.NameId)) { UE_LOGF(LogRewindDebugger, Warning, "Failed to unwatch property with id {%d}", ObjectProperty->Property.NameId); } })))
```

<a id="sym-63100"></a>

## RewindDebugger::FPropertyTrack::BuildContextMenu::__anon00f59eaa0102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 46 · function

```
RewindDebugger::FPropertyTrack::BuildContextMenu::__anon00f59eaa0102()
```

Лямбда AST с фрагментами · строки 46–54

```
45 Захват лямбды — [this]
47 Объявляет — FPropertyWatchManager * PropertyWatchManager = FPropertyWatchManager::Instance();
48 Вызывает check(PropertyWatchManager)
50 Если (!PropertyWatchManager->UnwatchProperty(ObjectId, ObjectProperty->Property.NameId))
52   Вызывает UE_LOGF(LogRewindDebugger, Warning, "Failed to unwatch property with id {%d}", ObjectProperty->Property.NameId)
```

<a id="sym-63101"></a>

## RewindDebugger::FPropertyTrack::GetObjectProperty

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 58 · function

```
const TSharedPtr<FObjectPropertyInfo> & RewindDebugger::FPropertyTrack::GetObjectProperty() const
```

Границы Ctags · строки 58–61

```
60 Возвращает ObjectProperty
```

<a id="sym-63102"></a>

## RewindDebugger::FPropertyTrack::GetPropertyName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 63 · function

```
const FName & RewindDebugger::FPropertyTrack::GetPropertyName() const
```

Границы Ctags · строки 63–66

```
65 Возвращает ObjectProperty->Name
```

<a id="sym-63103"></a>

## RewindDebugger::FPropertyTrack::GetChildren

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 68 · function

```
TConstArrayView<TSharedPtr<FPropertyTrack>> RewindDebugger::FPropertyTrack::GetChildren() const
```

AST · строки 68–71

```
70 Возвращает Children
```

<a id="sym-63104"></a>

## RewindDebugger::FPropertyTrack::GetParent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 73 · function

```
const TSharedPtr<FPropertyTrack> & RewindDebugger::FPropertyTrack::GetParent() const
```

Границы Ctags · строки 73–76

```
75 Возвращает Parent
```

<a id="sym-63105"></a>

## RewindDebugger::FPropertyTrack::AddUniqueChild

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 78 · function

```
bool RewindDebugger::FPropertyTrack::AddUniqueChild(const TSharedPtr<FPropertyTrack> & InTrack)
```

AST · строки 78–102

```
80 Объявляет — bool bSuccess = false;
82 Если (InTrack.IsValid())
84   Объявляет — const int32 PrevSize = Children.Num();
85   Вызывает Children.AddUnique(InTrack)
86   Записывает в bSuccess значение PrevSize != Children.Num()
88   Если (bSuccess)
91     Вызывает Children.StableSort([](const TSharedPtr<FPropertyTrack>& A, const TSharedPtr<FPropertyTrack>& B) { const FObjectPropertyValue& PropA = A.Get()->GetObjectProperty()->Property; const FObjectPropertyValue& PropB = B.Get()->GetObjectProperty()->Property; return PropA.NameId < PropB.NameId; })
101 Возвращает bSuccess
```

<a id="sym-63106"></a>

## RewindDebugger::FPropertyTrack::AddUniqueChild::__anon00f59eaa0202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 92 · function

```
RewindDebugger::FPropertyTrack::AddUniqueChild::__anon00f59eaa0202(const TSharedPtr<FPropertyTrack>& A, const TSharedPtr<FPropertyTrack>& B)
```

Лямбда AST · строки 92–97

```
91 Захват лямбды — []
93 Объявляет — const FObjectPropertyValue& PropA = A.Get()->GetObjectProperty()->Property;
94 Объявляет — const FObjectPropertyValue& PropB = B.Get()->GetObjectProperty()->Property;
96 Возвращает PropA.NameId < PropB.NameId
```

<a id="sym-63107"></a>

## RewindDebugger::FPropertyTrack::RemoveChild

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 104 · function

```
bool RewindDebugger::FPropertyTrack::RemoveChild(const TSharedPtr<FPropertyTrack> & InTrack)
```

AST · строки 104–115

```
106 Объявляет — bool bSuccess = false;
108 Если (InTrack.IsValid())
110   Вызывает Children.Remove(InTrack)
111   Записывает в bSuccess значение true
114 Возвращает bSuccess
```

<a id="sym-63108"></a>

## RewindDebugger::FPropertyTrack::SetParent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 117 · function

```
void RewindDebugger::FPropertyTrack::SetParent(const TSharedPtr<FPropertyTrack> & InParent)
```

Выполняет присваивание Parent из InParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в Parent значение InParent
```

<a id="sym-63109"></a>

## RewindDebugger::FPropertyTrack::ReadObjectPropertyValueAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 122 · function

```
bool RewindDebugger::FPropertyTrack::ReadObjectPropertyValueAtFrame(const TraceServices::FFrame & InFrame,const IGameplayProvider & InGameplayProvider,PropertyAtFrameCallback InCallback) const
```

AST · строки 122–143

```
124 Объявляет — bool bFoundProperty = false;
126 Вызывает InGameplayProvider.ReadObjectPropertiesTimeline(ObjectId, [this, &InGameplayProvider, &InFrame, &InCallback, &bFoundProperty](const IGameplayProvider::ObjectPropertiesTimeline & InObjPropsTimeline) { InObjPropsTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, &InGameplayProvider, &InCallback, &bFoundProperty](double InStartTime, double InEndTime, uint32 InDepth, const FObjectPropertiesMessage& InObjPropsMessage) -> TraceServices::EEventEnumerate { const auto & [ReadProperty, ReadPropertyIndex] = FObjectPropertyHelpers::ReadObjectPropertyValueCached(*ObjectProperty, ObjectId, InGameplayProvider, InObjPropsMessage); if (ReadProperty) { InCallback(*ReadProperty, ReadPropertyIndex, InObjPropsMessage); bFoundProperty = true; } return TraceServices::EEventEnumerate::Stop; }); })
142 Возвращает bFoundProperty
```

<a id="sym-63110"></a>

## RewindDebugger::FPropertyTrack::ReadObjectPropertyValueAtFrame::__anon00f59eaa0302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 127 · function

```
RewindDebugger::FPropertyTrack::ReadObjectPropertyValueAtFrame::__anon00f59eaa0302(const IGameplayProvider::ObjectPropertiesTimeline & InObjPropsTimeline)
```

Лямбда AST · строки 127–140

```
126 Захват лямбды — [this, &InGameplayProvider, &InFrame, &InCallback, &bFoundProperty]
128 Вызывает InObjPropsTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, &InGameplayProvider, &InCallback, &bFoundProperty](double InStartTime, double InEndTime, uint32 InDepth, const FObjectPropertiesMessage& InObjPropsMessage) -> TraceServices::EEventEnumerate { const auto & [ReadProperty, ReadPropertyIndex] = FObjectPropertyHelpers::ReadObjectPropertyValueCached(*ObjectProperty, ObjectId, InGameplayProvider, InObjPropsMessage); if (ReadProperty) { InCallback(*ReadProperty, ReadPropertyIndex, InObjPropsMessage); bFoundProperty = true; } return TraceServices::EEventEnumerate::Stop; })
```

<a id="sym-63111"></a>

## RewindDebugger::FPropertyTrack::ReadObjectPropertyValueAtFrame::__anon00f59eaa0302::__anon00f59eaa0402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 129 · function

```
TraceServices::EEventEnumerate RewindDebugger::FPropertyTrack::ReadObjectPropertyValueAtFrame::__anon00f59eaa0302::__anon00f59eaa0402(double InStartTime, double InEndTime, uint32 InDepth, const FObjectPropertiesMessage& InObjPropsMessage)
```

Лямбда AST · строки 129–139

```
128 Захват лямбды — [this, &InGameplayProvider, &InCallback, &bFoundProperty]
130 Объявляет — const auto & [ReadProperty, ReadPropertyIndex] = FObjectPropertyHelpers::ReadObjectPropertyValueCached(*ObjectProperty, ObjectId, InGameplayProvider, InObjPropsMessage);
132 Если (ReadProperty)
134   Вызывает InCallback(*ReadProperty, ReadPropertyIndex, InObjPropsMessage)
135   Записывает в bFoundProperty значение true
138 Возвращает TraceServices::EEventEnumerate::Stop
```

<a id="sym-63112"></a>

## RewindDebugger::FPropertyTrack::ReadObjectPropertyValueOverTime

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 145 · function

```
void RewindDebugger::FPropertyTrack::ReadObjectPropertyValueOverTime(double InStartTime,double InEndTime,PropertyOverTimeCallback InCallback) const
```

AST с фрагментами · строки 145–172

```
147 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
148 Вызывает check(RewindDebugger)
150 Если (const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession())
152   Если (const FGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName))
154     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
156     Вызывает GameplayProvider->ReadObjectPropertiesTimeline(ObjectId, [this, &InCallback, InStartTime, InEndTime, GameplayProvider](const IGameplayProvider::ObjectPropertiesTimeline & InObjPropsTimeline) { // Query properties over time InObjPropsTimeline.EnumerateEvents(InStartTime, InEndTime, [this, &InCallback, &InObjPropsTimeline, InStartTime, InEndTime, GameplayProvider](double InStartTimeInner, double InEndTimeInner, uint32 InDepth, const FObjectPropertiesMessage& InObjPropsMessage) -> TraceServices::EEventEnumerate { const auto & [ReadProperty, ReadPropertyIndex] =FObjectPropertyHelpers::ReadObjectPropertyValueCached(*ObjectProperty, ObjectId, *GameplayProvider, InObjPropsMessage); if (ReadProperty) { InCallback(*ReadProperty, ReadPropertyIndex, InObjPropsMessage, InObjPropsTimeline, InStartTime, InEndTime); } return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-63113"></a>

## RewindDebugger::FPropertyTrack::ReadObjectPropertyValueOverTime::__anon00f59eaa0502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 157 · function

```
RewindDebugger::FPropertyTrack::ReadObjectPropertyValueOverTime::__anon00f59eaa0502(const IGameplayProvider::ObjectPropertiesTimeline & InObjPropsTimeline)
```

Лямбда AST · строки 157–169

```
156 Захват лямбды — [this, &InCallback, InStartTime, InEndTime, GameplayProvider]
159 Вызывает InObjPropsTimeline.EnumerateEvents(InStartTime, InEndTime, [this, &InCallback, &InObjPropsTimeline, InStartTime, InEndTime, GameplayProvider](double InStartTimeInner, double InEndTimeInner, uint32 InDepth, const FObjectPropertiesMessage& InObjPropsMessage) -> TraceServices::EEventEnumerate { const auto & [ReadProperty, ReadPropertyIndex] =FObjectPropertyHelpers::ReadObjectPropertyValueCached(*ObjectProperty, ObjectId, *GameplayProvider, InObjPropsMessage); if (ReadProperty) { InCallback(*ReadProperty, ReadPropertyIndex, InObjPropsMessage, InObjPropsTimeline, InStartTime, InEndTime); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-63114"></a>

## RewindDebugger::FPropertyTrack::ReadObjectPropertyValueOverTime::__anon00f59eaa0502::__anon00f59eaa0602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 160 · function

```
TraceServices::EEventEnumerate RewindDebugger::FPropertyTrack::ReadObjectPropertyValueOverTime::__anon00f59eaa0502::__anon00f59eaa0602(double InStartTimeInner, double InEndTimeInner, uint32 InDepth, const FObjectPropertiesMessage& InObjPropsMessage)
```

Лямбда AST · строки 160–168

```
159 Захват лямбды — [this, &InCallback, &InObjPropsTimeline, InStartTime, InEndTime, GameplayProvider]
161 Объявляет — const auto & [ReadProperty, ReadPropertyIndex] =FObjectPropertyHelpers::ReadObjectPropertyValueCached(*ObjectProperty, ObjectId, *GameplayProvider, InObjPropsMessage);
162 Если (ReadProperty)
164   Вызывает InCallback(*ReadProperty, ReadPropertyIndex, InObjPropsMessage, InObjPropsTimeline, InStartTime, InEndTime)
167 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-63115"></a>

## RewindDebugger::FPropertyTrack::Create

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 174 · function

```
TSharedPtr<FPropertyTrack> RewindDebugger::FPropertyTrack::Create(uint64 InObjectId,const TSharedPtr<FObjectPropertyInfo> & InObjectProperty,const TSharedPtr<FPropertyTrack> & InParentTrack)
```

AST · строки 174–189

```
177 Если (FNumericPropertyTrack::CanBeCreated(*InObjectProperty))
179   Возвращает MakeShared<FNumericPropertyTrack>(InObjectId, InObjectProperty, InParentTrack)
183 Если (FBoolPropertyTrack::CanBeCreated(*InObjectProperty))
185   Возвращает MakeShared<FBoolPropertyTrack>(InObjectId, InObjectProperty, InParentTrack)
188 Возвращает MakeShared<FPropertyTrack>(InObjectId, InObjectProperty, InParentTrack)
```

<a id="sym-63116"></a>

## RewindDebugger::FPropertyTrack::CanBeCreated

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 191 · function

```
bool RewindDebugger::FPropertyTrack::CanBeCreated(const FObjectPropertyInfo & InObjectProperty)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 191–194

```
193 Возвращает true
```

<a id="sym-63117"></a>

## RewindDebugger::FPropertyTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 196 · function

```
bool RewindDebugger::FPropertyTrack::UpdateInternal()
```

AST · строки 196–207

```
199 Объявляет — bool bChanged = false;
201 Перебор — for (const TSharedPtr<FPropertyTrack> & Child : Children)
203   Записывает в bChanged значение Child->Update() || bChanged
206 Возвращает bChanged
```

<a id="sym-63118"></a>

## RewindDebugger::FPropertyTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 209 · function

```
TSharedPtr<SWidget> RewindDebugger::FPropertyTrack::GetDetailsViewInternal()
```

AST с фрагментами · строки 209–221

```
211 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
212 Фрагмент с неоднозначным синтаксисом — check(RewindDebugger) const
214 Объявляет — TSharedRef<SPropertyTrackView> View = SNew(SPropertyTrackView, ObjectId, RewindDebugger->CurrentTraceTime(), *RewindDebugger->GetAnalysisSession()) .CurrentTime_Raw(RewindDebugger, &IRewindDebugger::CurrentTraceTime);
217 Вызывает View->SetTrack(AsWeak())
218 Вызывает View->SetForegroundColor(FObjectPropertyHelpers::GetPropertyColor(ObjectProperty->Property))
220 Возвращает View
```

<a id="sym-63119"></a>

## RewindDebugger::FPropertyTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 223 · function

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FPropertyTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 223–226

```
225 Возвращает MakeConstArrayView<TSharedPtr<FRewindDebuggerTrack>>(reinterpret_cast<const TSharedPtr<FRewindDebuggerTrack>*>(Children.GetData()), Children.Num())
```

<a id="sym-63120"></a>

## RewindDebugger::FPropertyTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 228 · function

```
FSlateIcon RewindDebugger::FPropertyTrack::GetIconInternal()
```

AST · строки 228–231

```
230 Возвращает Icon
```

<a id="sym-63121"></a>

## RewindDebugger::FPropertyTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 233 · function

```
FName RewindDebugger::FPropertyTrack::GetNameInternal() const
```

AST · строки 233–237

```
235 Объявляет — static const FName Name = "VariantProperty";
236 Возвращает Name
```

<a id="sym-63122"></a>

## RewindDebugger::FPropertyTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 239 · function

```
FText RewindDebugger::FPropertyTrack::GetDisplayNameInternal() const
```

Возвращает результат FText::FromName с аргументами ObjectProperty->Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает FText::FromName(ObjectProperty->Name)
```

<a id="sym-63123"></a>

## RewindDebugger::FPropertyTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.cpp, строка 244 · function

```
uint64 RewindDebugger::FPropertyTrack::GetObjectIdInternal() const
```

AST · строки 244–247

```
246 Возвращает ObjectId
```

<a id="sym-63124"></a>

## RewindDebugger::FObjectPropertyInfo::FObjectPropertyInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 23 · function

```
RewindDebugger::FObjectPropertyInfo::FObjectPropertyInfo()
```

AST · строки 23–28

```
24 Инициализирует — : Name(NAME_None), Property(), CachedId(INDEX_NONE)
27 Пустое тело функции.
```

<a id="sym-63125"></a>

## RewindDebugger::FObjectPropertyInfo::FObjectPropertyInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 31 · function

```
RewindDebugger::FObjectPropertyInfo::FObjectPropertyInfo(const FName & Name,const FObjectPropertyValue & TracedProperty,int64 CachedId=INDEX_NONE)
```

AST · строки 31–36

```
32 Инициализирует — : Name(Name), Property(TracedProperty), CachedId(CachedId)
35 Пустое тело функции.
```

<a id="sym-63126"></a>

## RewindDebugger::FPropertyTrack::FPropertyTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 61 · prototype

```
BASE_PROPERTY_TRACK () RewindDebugger::FPropertyTrack::FPropertyTrack(uint64 InObjectId,const TSharedPtr<FObjectPropertyInfo> & InObjectProperty,const TSharedPtr<FPropertyTrack> & InParentTrack)
```

Комментарий исходника

```
Constructor
```

<a id="sym-63127"></a>

## RewindDebugger::FPropertyTrack::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 64 · prototype

```
void RewindDebugger::FPropertyTrack::BuildContextMenu(FToolMenuSection & InMenuSection)
```

[Разбор связанной реализации](symbols-0064.md#sym-63099)

Комментарий исходника

```
Begin IRewindDebuggerTrack interface
```

<a id="sym-63128"></a>

## RewindDebugger::FPropertyTrack::GetObjectProperty

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 68 · prototype

```
const TSharedPtr<FObjectPropertyInfo> & RewindDebugger::FPropertyTrack::GetObjectProperty() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63101)

Комментарий исходника

```
@return Internal data item for traced variable
```

<a id="sym-63129"></a>

## RewindDebugger::FPropertyTrack::GetPropertyName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 71 · prototype

```
const FName & RewindDebugger::FPropertyTrack::GetPropertyName() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63102)

Комментарий исходника

```
@return Property name identifier
```

<a id="sym-63130"></a>

## RewindDebugger::FPropertyTrack::GetChildren

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 74 · prototype

```
TConstArrayView<TSharedPtr<FPropertyTrack>> RewindDebugger::FPropertyTrack::GetChildren() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63103)

Комментарий исходника

```
@return Children property tracks
```

<a id="sym-63131"></a>

## RewindDebugger::FPropertyTrack::GetParent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 77 · prototype

```
const TSharedPtr<FPropertyTrack> & RewindDebugger::FPropertyTrack::GetParent() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63104)

Комментарий исходника

```
@return Parent track
```

<a id="sym-63132"></a>

## RewindDebugger::FPropertyTrack::AddUniqueChild

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 83 · prototype

```
bool RewindDebugger::FPropertyTrack::AddUniqueChild(const TSharedPtr<FPropertyTrack> & InTrack)
```

[Разбор связанной реализации](symbols-0064.md#sym-63105)

Комментарий исходника

```
Add a property track as a child
@return True if property was successfully added as a child.
```

<a id="sym-63133"></a>

## RewindDebugger::FPropertyTrack::RemoveChild

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 89 · prototype

```
bool RewindDebugger::FPropertyTrack::RemoveChild(const TSharedPtr<FPropertyTrack> & InTrack)
```

[Разбор связанной реализации](symbols-0064.md#sym-63107)

Комментарий исходника

```
Remove a child property track
@return True if property was successfully removed from child container.
```

<a id="sym-63134"></a>

## RewindDebugger::FPropertyTrack::SetParent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 95 · prototype

```
void RewindDebugger::FPropertyTrack::SetParent(const TSharedPtr<FPropertyTrack> & InParent)
```

[Разбор связанной реализации](symbols-0064.md#sym-63108)

Комментарий исходника

```
Update the track's parent.
@note This procedure does not validate if the parent - child relationship is valid.
```

<a id="sym-63135"></a>

## RewindDebugger::FPropertyTrack::ReadObjectPropertyValueAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 105 · prototype

```
bool RewindDebugger::FPropertyTrack::ReadObjectPropertyValueAtFrame(const TraceServices::FFrame & InFrame,const IGameplayProvider & InGameplayProvider,PropertyAtFrameCallback InCallback) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63109)

Комментарий исходника

```
Read value for internal property at a given frame.
@note Assumes function is called within a TraceServices::IAnalysisSession read access scope.
@return True if property value at given frame was found.
```

<a id="sym-63136"></a>

## RewindDebugger::FPropertyTrack::ReadObjectPropertyValueOverTime

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 111 · prototype

```
void RewindDebugger::FPropertyTrack::ReadObjectPropertyValueOverTime(double InStartTime,double InEndTime,PropertyOverTimeCallback InCallback) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63112)

Комментарий исходника

```
Read value for internal property over a range of time.
```

<a id="sym-63137"></a>

## RewindDebugger::FPropertyTrack::Create

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 114 · prototype

```
TSharedPtr<FPropertyTrack> RewindDebugger::FPropertyTrack::Create(uint64 InObjectId,const TSharedPtr<FObjectPropertyInfo> & InObjectProperty,const TSharedPtr<FPropertyTrack> & InParentTrack)
```

[Разбор связанной реализации](symbols-0064.md#sym-63115)

Комментарий исходника

```
@return Specialized Property Track, if any, for given object property.
```

<a id="sym-63138"></a>

## RewindDebugger::FPropertyTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 118 · prototype

```
bool RewindDebugger::FPropertyTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0064.md#sym-63117)

Комментарий исходника

```
Begin IRewindDebuggerTrack interface
```

<a id="sym-63139"></a>

## RewindDebugger::FPropertyTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 119 · prototype

```
TSharedPtr<SWidget> RewindDebugger::FPropertyTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0064.md#sym-63118)

<a id="sym-63140"></a>

## RewindDebugger::FPropertyTrack::GetChildrenInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 120 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> RewindDebugger::FPropertyTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63119)

<a id="sym-63141"></a>

## RewindDebugger::FPropertyTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 121 · prototype

```
FSlateIcon RewindDebugger::FPropertyTrack::GetIconInternal()
```

[Разбор связанной реализации](symbols-0064.md#sym-63120)

<a id="sym-63142"></a>

## RewindDebugger::FPropertyTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 122 · prototype

```
FName RewindDebugger::FPropertyTrack::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63121)

<a id="sym-63143"></a>

## RewindDebugger::FPropertyTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 123 · prototype

```
FText RewindDebugger::FPropertyTrack::GetDisplayNameInternal() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63122)

<a id="sym-63144"></a>

## RewindDebugger::FPropertyTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyTrack.h, строка 124 · prototype

```
uint64 RewindDebugger::FPropertyTrack::GetObjectIdInternal() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63123)

<a id="sym-63145"></a>

## FPropertyWatchManager::FPropertyWatchManager

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.cpp, строка 12 · function

```
FPropertyWatchManager::FPropertyWatchManager()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-63146"></a>

## FPropertyWatchManager::~FPropertyWatchManager

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.cpp, строка 16 · function

```
FPropertyWatchManager::~FPropertyWatchManager()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-63147"></a>

## FPropertyWatchManager::WatchProperty

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.cpp, строка 20 · function

```
bool FPropertyWatchManager::WatchProperty(uint64 InObjectId,uint32 InPropertyNameId)
```

AST · строки 20–41

```
22 Если (InPropertyNameId)
24   Объявляет — TArray<uint32> & WatchStorage = WatchedProperties.FindOrAdd(InObjectId);
26   Объявляет — const int32 PrevSize = WatchStorage.Num();
28   Вызывает WatchStorage.AddUnique(InPropertyNameId)
31   Объявляет — const bool bWasPropertyWatched = PrevSize != WatchStorage.Num();
32   Если (bWasPropertyWatched)
34     Вызывает OnPropertyWatchedDelegate.Broadcast(InObjectId, InPropertyNameId)
37   Возвращает bWasPropertyWatched
40 Возвращает false
```

<a id="sym-63148"></a>

## FPropertyWatchManager::UnwatchProperty

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.cpp, строка 43 · function

```
bool FPropertyWatchManager::UnwatchProperty(uint64 InObjectId,uint32 InPropertyNameId)
```

AST · строки 43–65

```
45 Если (InPropertyNameId)
47   Если (TArray<uint32> * WatchStorage = WatchedProperties.Find(InObjectId))
49     Объявляет — const int32 PrevSize = WatchStorage->Num();
51     Вызывает WatchStorage->RemoveSwap(InPropertyNameId, EAllowShrinking::No)
54     Объявляет — const bool bWasPropertyUnwatched = PrevSize != WatchStorage->Num();
55     Если (bWasPropertyUnwatched)
57       Вызывает OnPropertyUnwatchedDelegate.Broadcast(InObjectId, InPropertyNameId)
60     Возвращает bWasPropertyUnwatched
64 Возвращает false
```

<a id="sym-63149"></a>

## FPropertyWatchManager::GetWatchedPropertiesNum

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.cpp, строка 67 · function

```
int32 FPropertyWatchManager::GetWatchedPropertiesNum(uint64 InObjectId) const
```

AST · строки 67–74

```
69 Если (const TArray<uint32> * WatchStorage = WatchedProperties.Find(InObjectId))
71   Возвращает WatchStorage->Num()
73 Возвращает 0
```

<a id="sym-63150"></a>

## FPropertyWatchManager::GetWatchedProperties

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.cpp, строка 76 · function

```
TConstArrayView<uint32> FPropertyWatchManager::GetWatchedProperties(uint64 InObjectId) const
```

AST · строки 76–84

```
78 Если (const TArray<uint32> * WatchStorage = WatchedProperties.Find(InObjectId))
80   Возвращает MakeArrayView(WatchStorage->GetData(), WatchStorage->Num())
83 Возвращает {}
```

<a id="sym-63151"></a>

## FPropertyWatchManager::ClearWatchedProperties

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.cpp, строка 86 · function

```
void FPropertyWatchManager::ClearWatchedProperties(uint64 InObjetId)
```

Передаёт управление WatchedProperties.Remove с аргументами InObjetId. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает WatchedProperties.Remove(InObjetId)
```

<a id="sym-63152"></a>

## FPropertyWatchManager::ClearAllWatchedProperties

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.cpp, строка 91 · function

```
void FPropertyWatchManager::ClearAllWatchedProperties()
```

Передаёт управление WatchedProperties.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает WatchedProperties.Empty()
```

<a id="sym-63153"></a>

## FPropertyWatchManager::OnPropertyWatched

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.cpp, строка 96 · function

```
FPropertyWatchManager::FOnPropertyWatched & FPropertyWatchManager::OnPropertyWatched()
```

Границы Ctags · строки 96–99

```
98 Возвращает OnPropertyWatchedDelegate
```

<a id="sym-63154"></a>

## FPropertyWatchManager::OnPropertyUnwatched

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.cpp, строка 101 · function

```
FPropertyWatchManager::FOnPropertyUnwatched & FPropertyWatchManager::OnPropertyUnwatched()
```

Границы Ctags · строки 101–104

```
103 Возвращает OnPropertyUnwatchedDelegate
```

<a id="sym-63155"></a>

## FPropertyWatchManager::Initialize

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.cpp, строка 106 · function

```
void FPropertyWatchManager::Initialize()
```

AST · строки 106–119

```
108 Записывает в InternalInstance значение new FPropertyWatchManager
110 Ветка препроцессора — #if WITH_EDITOR
111   Вызывает FEditorDelegates::BeginPIE.AddLambda([](const bool bIsSimulating) { if (InternalInstance) { InternalInstance->ClearAllWatchedProperties(); } })
```

<a id="sym-63156"></a>

## FPropertyWatchManager::Initialize::__anona9fc57870102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.cpp, строка 112 · function

```
FPropertyWatchManager::Initialize::__anona9fc57870102(const bool bIsSimulating)
```

Лямбда AST · строки 112–117

```
111 Захват лямбды — []
113 Если (InternalInstance)
115   Вызывает InternalInstance->ClearAllWatchedProperties()
```

<a id="sym-63157"></a>

## FPropertyWatchManager::Shutdown

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.cpp, строка 121 · function

```
void FPropertyWatchManager::Shutdown()
```

AST · строки 121–125

```
123 Операция — delete InternalInstance
124 Записывает в InternalInstance значение nullptr
```

<a id="sym-63158"></a>

## FPropertyWatchManager::Instance

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.cpp, строка 127 · function

```
FPropertyWatchManager * FPropertyWatchManager::Instance()
```

AST с фрагментами · строки 127–131

```
129 Вызывает check(InternalInstance != nullptr)
130 Возвращает InternalInstance
```

<a id="sym-63159"></a>

## FPropertyWatchManager::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.h, строка 18 · prototype

```
FPropertyWatchManager::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPropertyWatched,uint64,uint32)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPropertyWatched,uint64,uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-63160"></a>

## FPropertyWatchManager::~FPropertyWatchManager

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.h, строка 25 · prototype

```
FPropertyWatchManager::~FPropertyWatchManager()
```

[Разбор связанной реализации](symbols-0064.md#sym-63146)

Комментарий исходника

```
Destructor
```

<a id="sym-63161"></a>

## FPropertyWatchManager::WatchProperty

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.h, строка 31 · prototype

```
bool FPropertyWatchManager::WatchProperty(uint64 InObjectId,uint32 InPropertyNameId)
```

[Разбор связанной реализации](symbols-0064.md#sym-63147)

Комментарий исходника

```
Start watching a property
@return Whether property was started to being watched. If property is already being watched this will return false.
```

<a id="sym-63162"></a>

## FPropertyWatchManager::UnwatchProperty

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.h, строка 37 · prototype

```
bool FPropertyWatchManager::UnwatchProperty(uint64 InObjectId,uint32 InPropertyNameId)
```

[Разбор связанной реализации](symbols-0064.md#sym-63148)

Комментарий исходника

```
Stop watching a property
@return Whether property was stopped being watched. If property is already not watched this will return false.
```

<a id="sym-63163"></a>

## FPropertyWatchManager::GetWatchedPropertiesNum

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.h, строка 40 · prototype

```
int32 FPropertyWatchManager::GetWatchedPropertiesNum(uint64 InObjectId) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63149)

Комментарий исходника

```
@return The total number of watched properties for a specific object
```

<a id="sym-63164"></a>

## FPropertyWatchManager::GetWatchedProperties

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.h, строка 43 · prototype

```
TConstArrayView<uint32> FPropertyWatchManager::GetWatchedProperties(uint64 InObjectId) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63150)

Комментарий исходника

```
@return A view of all the watched properties for a specific object
```

<a id="sym-63165"></a>

## FPropertyWatchManager::ClearWatchedProperties

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.h, строка 46 · prototype

```
void FPropertyWatchManager::ClearWatchedProperties(uint64 InObjetId)
```

[Разбор связанной реализации](symbols-0064.md#sym-63151)

Комментарий исходника

```
Stop watching all the registered properties of a given object
```

<a id="sym-63166"></a>

## FPropertyWatchManager::ClearAllWatchedProperties

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.h, строка 49 · prototype

```
void FPropertyWatchManager::ClearAllWatchedProperties()
```

[Разбор связанной реализации](symbols-0064.md#sym-63152)

Комментарий исходника

```
Stop watching all registered properties
```

<a id="sym-63167"></a>

## FPropertyWatchManager::OnPropertyWatched

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.h, строка 52 · prototype

```
FOnPropertyWatched & FPropertyWatchManager::OnPropertyWatched()
```

[Разбор связанной реализации](symbols-0064.md#sym-63153)

Комментарий исходника

```
@return Delete that broadcast when any property has started to be watched
```

<a id="sym-63168"></a>

## FPropertyWatchManager::OnPropertyUnwatched

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.h, строка 55 · prototype

```
FOnPropertyUnwatched & FPropertyWatchManager::OnPropertyUnwatched()
```

[Разбор связанной реализации](symbols-0064.md#sym-63154)

Комментарий исходника

```
@return Delete that broadcasts when any property has ceased to be watched
```

<a id="sym-63169"></a>

## FPropertyWatchManager::Initialize

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.h, строка 58 · prototype

```
void FPropertyWatchManager::Initialize()
```

[Разбор связанной реализации](symbols-0064.md#sym-63155)

Комментарий исходника

```
Create singleton instance
```

<a id="sym-63170"></a>

## FPropertyWatchManager::Shutdown

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.h, строка 61 · prototype

```
void FPropertyWatchManager::Shutdown()
```

[Разбор связанной реализации](symbols-0064.md#sym-63157)

Комментарий исходника

```
Destroy singleton instance
```

<a id="sym-63171"></a>

## FPropertyWatchManager::Instance

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/PropertyWatchManager.h, строка 64 · prototype

```
FPropertyWatchManager * FPropertyWatchManager::Instance()
```

[Разбор связанной реализации](symbols-0064.md#sym-63158)

Комментарий исходника

```
@return Current PropertyWatchManager singleton instance
```

<a id="sym-63172"></a>

## FAnimGraphSchematicPropertyNode::FAnimGraphSchematicPropertyNode

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 65 · function

```
FAnimGraphSchematicPropertyNode::FAnimGraphSchematicPropertyNode(const FText & InName,const TSharedPtr<FAnimNodeValueMessage> & InValue,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 65–69

```
66 Инициализирует — : AnalysisSession(InAnalysisSession) , Name(InName) , Value(InValue)
69 Пустое тело функции.
```

<a id="sym-63173"></a>

## FAnimGraphSchematicPropertyNode::MakeValueWidget

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 71 · function

```
TSharedRef<SWidget> FAnimGraphSchematicPropertyNode::MakeValueWidget()
```

AST · строки 71–82

```
73 Объявляет — TSharedPtr<FAnimNodeValueMessage> PinnedValue = Value.Pin();
74 Если (PinnedValue.IsValid())
76   Возвращает SVariantValueView::MakeVariantValueWidget(AnalysisSession, PinnedValue.ToSharedRef()->Value, FText::GetEmpty())
78 Иначе
80   Возвращает SNullWidget::NullWidget
```

<a id="sym-63174"></a>

## SAnimGraphSchematicPropertyNode::Construct

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 99 · function

```
void SAnimGraphSchematicPropertyNode::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FAnimGraphSchematicPropertyNode> InNode)
```

AST · строки 99–108

```
101 Записывает в Node значение InNode
103 Вызывает SMultiColumnTableRow<TSharedRef<FAnimGraphSchematicPropertyNode>>::Construct( FSuperRowType::FArguments() .Padding(1.0f), InOwnerTable )
```

<a id="sym-63175"></a>

## SAnimGraphSchematicPropertyNode::GenerateWidgetForColumn

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 111 · function

```
TSharedRef<SWidget> SAnimGraphSchematicPropertyNode::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 111–157

```
113 Объявляет — const bool bIsRoot = !Node->Parent.IsValid();
115 Если (InColumnName == AnimGraphSchematicPropertyColumns::Name)
117   Возвращает SNew(SBorder) .BorderImage(bIsRoot ? FGameplayInsightsStyle::Get().GetBrush("SchematicViewRootLeft") : FCoreStyle::Get().GetBrush("NoBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(6, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(0) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle(bIsRoot ? "ExpandableArea.TitleFont" : "SmallFont")) .Text(Node->Name) ] ]
140 Иначе
140   Если (InColumnName == AnimGraphSchematicPropertyColumns::Value)
142     Возвращает SNew(SBorder) .BorderImage(bIsRoot ? FGameplayInsightsStyle::Get().GetBrush("SchematicViewRootMid") : FCoreStyle::Get().GetBrush("NoBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ Node->MakeValueWidget() ] ]
156 Возвращает SNullWidget::NullWidget
```

<a id="sym-63176"></a>

## FAnimGraphSchematicNode::FAnimGraphSchematicNode

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 166 · function

```
FAnimGraphSchematicNode::FAnimGraphSchematicNode(int32 InNodeId,uint64 InAnimInstanceId,const FText & InType,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 166–174

```
167 Инициализирует — : AnalysisSession(InAnalysisSession) , NodeId(InNodeId) , AnimInstanceId(InAnimInstanceId) , Type(InType) , FilterState(EAnimGraphSchematicFilterState::Hidden) , bLinearized(false)
173 Пустое тело функции.
```

<a id="sym-63177"></a>

## FAnimGraphSchematicNode::MakePropertyNodes

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 176 · function

```
void FAnimGraphSchematicNode::MakePropertyNodes(TArray<TSharedRef<FAnimGraphSchematicPropertyNode>> & OutNodes)
```

AST · строки 176–188

```
179 Объявляет — TSharedRef<FAnimGraphSchematicPropertyNode> Root = MakeShared<FAnimGraphSchematicPropertyNode>(Type, nullptr, AnalysisSession);
180 Вызывает OutNodes.Add(Root)
182 Перебор — for(TSharedRef<FAnimNodeValueMessage> Value : Values)
184   Объявляет — TSharedRef<FAnimGraphSchematicPropertyNode> NewNode = MakeShared<FAnimGraphSchematicPropertyNode>(FText::FromString(Value->Key), Value, AnalysisSession);
185   Вызывает Root->Children.Add(NewNode)
186   Записывает в NewNode->Parent значение Root
```

<a id="sym-63178"></a>

## SAnimGraphSchematicNode::SLATE_BEGIN_ARGS

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 214 · function

```
SAnimGraphSchematicNode::SLATE_BEGIN_ARGS(SAnimGraphSchematicNode)
```

AST · строки 214–214

```
214 Пустое тело функции.
```

<a id="sym-63179"></a>

## SAnimGraphSchematicNode::SLATE_ATTRIBUTE

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 216 · function

```
SAnimGraphSchematicNode::SLATE_ATTRIBUTE(FText,FilterText)
```

Границы Ctags · строки 216–230

```
222 Записывает в Node значение InNode
223 Записывает в FilterText значение InArgs._FilterText
225 Вызывает SMultiColumnTableRow<TSharedRef<FAnimGraphSchematicNode>>::Construct( FSuperRowType::FArguments() .Padding(1.0f), InOwnerTable )
```

<a id="sym-63180"></a>

## SAnimGraphSchematicNode::GenerateWidgetForColumn

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 233 · function

```
TSharedRef<SWidget> SAnimGraphSchematicNode::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 233–393

```
235 Объявляет — const bool bIsRoot = !Node->Parent.IsValid();
237 Если (InColumnName == AnimGraphSchematicColumns::Type)
239   Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
241   Объявляет — bool bHasValidInfo = false;
242   Объявляет — FString AnimInstanceClassPathName;
243   Объявляет — const int32 AnimNodeId = Node->NodeId;
244   Объявляет — const uint64 AnimInstanceId = Node->AnimInstanceId;
246   Если (const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession())
248     Если (const FGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName))
250       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
252       Объявляет — const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(Node->AnimInstanceId);
253       Объявляет — const FClassInfo* AnimInstanceClassInfo = ObjectInfo ? GameplayProvider->FindClassInfo(ObjectInfo->ClassId) : nullptr;
255       Если (ObjectInfo && AnimInstanceClassInfo)
257         Записывает в bHasValidInfo значение true
258         Записывает в AnimInstanceClassPathName значение AnimInstanceClassInfo->PathName
263   Если (bHasValidInfo)
265     Ветка препроцессора — #if WITH_EDITOR
266       Возвращает SNew(SBorder) .BorderImage(bIsRoot ? FGameplayInsightsStyle::Get().GetBrush("SchematicViewRootLeft") : FCoreStyle::Get().GetBrush("NoBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(6, 0, 0, 0) [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(12) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SHyperlink) .Text(Node->Type) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallText")) .ToolTipText(FText::Format(LOCTEXT("AssetHyperlinkTooltipFormat", "Open node '{0}'"), Node->Type)) .HighlightText(FilterText) .OnNavigate_Lambda([AnimNodeId, AnimInstanceClassPathName, AnimInstanceId]() { TSoftObjectPtr<UAnimBlueprintGeneratedClass> InstanceClass; InstanceClass = FSoftObjectPath(AnimInstanceClassPathName); if (InstanceClass.LoadSynchronous()) { if (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(InstanceClass.Get()->ClassGeneratedBy)) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimBlueprint); if (UObject* SelectedInstance = FObjectTrace::GetObjectFromId(AnimInstanceId)) { AnimBlueprint->SetObjectBeingDebugged(SelectedInstance); } if (IAnimationBlueprintEditor* AnimBlueprintEditor = static_cast<IAnimationBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AnimBlueprint, true))) { int32 AnimNodeIndex = InstanceClass.Get()->GetAnimNodeProperties().Num() - AnimNodeId - 1; TWeakObjectPtr<const UEdGraphNode>* GraphNode = InstanceClass.Get()->AnimBlueprintDebugData.NodePropertyIndexToNodeMap.Find(AnimNodeIndex); if (GraphNode != nullptr && GraphNode->Get()) { AnimBlueprintEditor->JumpToHyperlink(GraphNode->Get()); } } } } }) ] ]
318       Ветка препроцессора — #else
319         Возвращает SNew(SBorder) .BorderImage(bIsRoot ? FGameplayInsightsStyle::Get().GetBrush("SchematicViewRootLeft") : FCoreStyle::Get().GetBrush("NoBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(6, 0, 0, 0) [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(12) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SHyperlink) .Text(Node->Type) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallText")) .HighlightText(FilterText) ] ]
344   Иначе
346     Возвращает SNew(SBorder) .BorderImage(bIsRoot ? FGameplayInsightsStyle::Get().GetBrush("SchematicViewRootLeft") : FCoreStyle::Get().GetBrush("NoBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(6, 0, 0, 0) [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(12) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SHyperlink) .Text(Node->Type) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallText")) .HighlightText(FilterText) ] ]
371 Иначе
373   Объявляет — TSharedPtr<SWidget> ValueWidget = SNullWidget::NullWidget;
374   Объявляет — TSharedRef<FAnimNodeValueMessage>* ValuePtr = Node->KeysAndValues.Find(InColumnName);
375   Если (ValuePtr)
377     Записывает в ValueWidget значение SVariantValueView::MakeVariantValueWidget(Node->AnalysisSession, (*ValuePtr)->Value, FText::GetEmpty())
380   Возвращает SNew(SBorder) .BorderImage(bIsRoot ? FGameplayInsightsStyle::Get().GetBrush("SchematicViewRootMid") : FCoreStyle::Get().GetBrush("NoBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ ValueWidget.ToSharedRef() ] ]
```

<a id="sym-63181"></a>

## SAnimGraphSchematicNode::GenerateWidgetForColumn::__anon163156660102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 289 · function

```
SAnimGraphSchematicNode::GenerateWidgetForColumn::__anon163156660102()
```

Лямбда AST · строки 289–315

```
288 Захват лямбды — [AnimNodeId, AnimInstanceClassPathName, AnimInstanceId]
290 Объявляет — TSoftObjectPtr<UAnimBlueprintGeneratedClass> InstanceClass;
291 Записывает в InstanceClass значение FSoftObjectPath(AnimInstanceClassPathName)
293 Если (InstanceClass.LoadSynchronous())
295   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(InstanceClass.Get()->ClassGeneratedBy))
297     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimBlueprint)
299     Если (UObject* SelectedInstance = FObjectTrace::GetObjectFromId(AnimInstanceId))
301       Вызывает AnimBlueprint->SetObjectBeingDebugged(SelectedInstance)
304     Если (IAnimationBlueprintEditor* AnimBlueprintEditor = static_cast<IAnimationBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AnimBlueprint, true)))
306       Объявляет — int32 AnimNodeIndex = InstanceClass.Get()->GetAnimNodeProperties().Num() - AnimNodeId - 1;
307       Объявляет — TWeakObjectPtr<const UEdGraphNode>* GraphNode = InstanceClass.Get()->AnimBlueprintDebugData.NodePropertyIndexToNodeMap.Find(AnimNodeIndex);
308       Если (GraphNode != nullptr && GraphNode->Get())
310         Вызывает AnimBlueprintEditor->JumpToHyperlink(GraphNode->Get())
```

<a id="sym-63182"></a>

## SAnimGraphSchematicView::Construct

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 400 · function

```
void SAnimGraphSchematicView::Construct(const FArguments & InArgs,uint64 InAnimInstanceId,double InTimeMarker,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 400–479

```
402 Записывает в AnimInstanceId значение InAnimInstanceId
403 Записывает в TimeMarker значение InTimeMarker
404 Записывает в AnalysisSession значение &InAnalysisSession
407 Записывает в HeaderRow значение SNew(SHeaderRow)
410 Вызывает Columns.Add(AnimGraphSchematicColumns::Type, { 0, true })
411 Вызывает Columns.Add(AnimGraphSchematicColumns::Name, { 1, true })
412 Вызывает Columns.Add(AnimGraphSchematicColumns::Asset, { 2, true })
413 Вызывает Columns.Add(AnimGraphSchematicColumns::Weight, { 99999, true })
414 Вызывает Columns.Add(AnimGraphSchematicColumns::RootMotionWeight, { 100000, false })
416 Записывает в TreeView значение SNew(STreeView<TSharedRef<FAnimGraphSchematicNode>>) .TreeItemsSource(&FilteredNodes) .OnGenerateRow(this, &SAnimGraphSchematicView::HandleGenerateRow) .OnGetChildren(this, &SAnimGraphSchematicView::HandleGetChildren) .HeaderRow(HeaderRow.ToSharedRef()) .OnSelectionChanged(this, &SAnimGraphSchematicView::HandleSelectionChanged)
423 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged_Lambda([this](const FText& InText){ FilterText = InText; RefreshFilter(); }) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(Splitter, SSplitter) .Orientation(Orient_Vertical) +SSplitter::Slot() .Value(0.7f) [ SNew(SScrollBorder, TreeView.ToSharedRef()) [ TreeView.ToSharedRef() ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) [ SAssignNew(ViewButton, SComboButton) .ContentPadding(0) .ForegroundColor(this, &SAnimGraphSchematicView::GetViewButtonForegroundColor) .ButtonStyle(FGameplayInsightsStyle::Get(), "SchematicViewViewButton") .OnGetMenuContent(this, &SAnimGraphSchematicView::HandleGetViewMenuContent) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FGameplayInsightsStyle::Get().GetBrush("SchematicViewViewButtonIcon")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ViewButton", "View Options")) ] ] ] ]
477 Вызывает RefreshColumns()
478 Вызывает RefreshNodes()
```

<a id="sym-63183"></a>

## SAnimGraphSchematicView::Construct::__anon163156660202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 430 · function

```
SAnimGraphSchematicView::Construct::__anon163156660202(const FText& InText)
```

Лямбда AST · строки 430–430

```
430 Захват лямбды — [this]
430 Записывает в FilterText значение InText
430 Вызывает RefreshFilter()
```

<a id="sym-63184"></a>

## SAnimGraphSchematicView::HandleGenerateRow

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 481 · function

```
TSharedRef<ITableRow> SAnimGraphSchematicView::HandleGenerateRow(TSharedRef<FAnimGraphSchematicNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 481–486

```
483 Возвращает SNew(SAnimGraphSchematicNode, OwnerTable, Item) .FilterText_Lambda([this](){ return FilterText; })
```

<a id="sym-63185"></a>

## SAnimGraphSchematicView::HandleGenerateRow::__anon163156660302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 485 · function

```
SAnimGraphSchematicView::HandleGenerateRow::__anon163156660302()
```

Лямбда AST · строки 485–485

```
485 Захват лямбды — [this]
485 Возвращает FilterText
```

<a id="sym-63186"></a>

## SAnimGraphSchematicView::HandleGetChildren

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 488 · function

```
void SAnimGraphSchematicView::HandleGetChildren(TSharedRef<FAnimGraphSchematicNode> InItem,TArray<TSharedRef<FAnimGraphSchematicNode>> & OutChildren)
```

AST · строки 488–497

```
490 Перебор — for(const TSharedRef<FAnimGraphSchematicNode>& Child : InItem->FlattenedLinearChildren)
492   Если (Child->FilterState != EAnimGraphSchematicFilterState::Hidden)
494     Вызывает OutChildren.Add(Child)
```

<a id="sym-63187"></a>

## SAnimGraphSchematicView::HandleGeneratePropertyRow

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 499 · function

```
TSharedRef<ITableRow> SAnimGraphSchematicView::HandleGeneratePropertyRow(TSharedRef<FAnimGraphSchematicPropertyNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SAnimGraphSchematicPropertyNode, OwnerTable, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–503

```
501 Возвращает SNew(SAnimGraphSchematicPropertyNode, OwnerTable, Item)
```

<a id="sym-63188"></a>

## SAnimGraphSchematicView::HandleGetPropertyChildren

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 505 · function

```
void SAnimGraphSchematicView::HandleGetPropertyChildren(TSharedRef<FAnimGraphSchematicPropertyNode> InItem,TArray<TSharedRef<FAnimGraphSchematicPropertyNode>> & OutChildren)
```

Передаёт управление OutChildren.Append с аргументами InItem->Children. Сам вызов записан как отдельная инструкция.

AST · строки 505–508

```
507 Вызывает OutChildren.Append(InItem->Children)
```

<a id="sym-63189"></a>

## AddChildren_Helper

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 511 · function

```
void AddChildren_Helper(TSharedRef<FAnimGraphSchematicNode> InItem,TArray<TSharedRef<FAnimGraphSchematicNode>> & OutChildren)
```

AST · строки 511–536

```
513 Если (InItem->FlattenedLinearChildren.Num() == 0)
515   Если (InItem->Children.Num() == 1)
517     Если (!InItem->Children[0]->bLinearized)
519       Записывает в InItem->Children[0]->bLinearized значение true
520       Вызывает OutChildren.Add(InItem->Children[0])
521       Вызывает AddChildren_Helper(InItem->Children[0], OutChildren)
524   Иначе
524     Если (InItem->Children.Num() > 1)
526       Перебор — for(const TSharedRef<FAnimGraphSchematicNode>& Child : InItem->Children)
528         Если (!Child->bLinearized)
530           Записывает в Child->bLinearized значение true
531           Вызывает OutChildren.Add(Child)
```

<a id="sym-63190"></a>

## SAnimGraphSchematicView::RefreshNodes

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 538 · function

```
void SAnimGraphSchematicView::RefreshNodes()
```

AST · строки 538–710

```
540 Вызывает UnfilteredNodes.Reset()
541 Вызывает FilteredNodes.Reset()
542 Вызывает LinearNodes.Reset()
544 Объявляет — TMap<int32, TSharedRef<FAnimGraphSchematicNode>> NodeMap;
546 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
547 Объявляет — const FGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
549 Если (AnimationProvider && GameplayProvider)
551   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
552   Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
554   Вызывает AnimationProvider->ReadAnimGraphTimeline(AnimInstanceId, [this, &NodeMap, AnimationProvider, GameplayProvider](const FAnimationProvider::AnimGraphTimeline& InGraphTimeline) { bool bFrameFound; TraceServices::FFrame Frame; { TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession); const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*AnalysisSession); bFrameFound = FrameProvider.GetFrameFromTime(TraceFrameType_Game, TimeMarker, Frame); } if (bFrameFound) { InGraphTimeline.EnumerateEvents(Frame.StartTime, Frame.EndTime, [this, &NodeMap, AnimationProvider, GameplayProvider](double InGraphStartTime, double InGraphEndTime, uint32 InDepth, const FAnimGraphMessage& InMessage) { // Check for an update phase (which contains weights) if(InMessage.Phase == EAnimGraphPhase::Update) { AnimationProvider->ReadAnimNodesTimeline(AnimInstanceId, [this, &NodeMap, InGraphStartTime, InGraphEndTime](const FAnimationProvider::AnimNodesTimeline& InNodesTimeline) { InNodesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [this, &NodeMap](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeMessage& InMessage) { if(InMessage.NodeId != INDEX_NONE && InMessage.Phase == EAnimGraphPhase::Update) { TSharedPtr<FAnimGraphSchematicNode> Node; TSharedRef<FAnimGraphSchematicNode>* ExistingNodePtr = NodeMap.Find(InMessage.NodeId); if(ExistingNodePtr == nullptr) { Node = NodeMap.Add(InMessage.NodeId, MakeShared<FAnimGraphSchematicNode>(InMessage.NodeId, AnimInstanceId, FText::FromString(InMessage.NodeName), *AnalysisSession)); // Add dummy values for weight and root motion weight TSharedRef<FAnimNodeValueMessage> WeightMessage = MakeShared<FAnimNodeValueMessage>(); WeightMessage->NodeId = InMessage.NodeId; WeightMessage->FrameCounter = InMessage.FrameCounter; WeightMessage->Value.Type = EAnimNodeValueType::Float; WeightMessage->Key = TEXT("Weight"); WeightMessage->Value.Float.Value = InMessage.Weight; Node->KeysAndValues.Add(AnimGraphSchematicColumns::Weight, WeightMessage); Node->Values.Add(WeightMessage); TSharedRef<FAnimNodeValueMessage> RootMotionWeightMessage = MakeShared<FAnimNodeValueMessage>(); RootMotionWeightMessage->NodeId = InMessage.NodeId; RootMotionWeightMessage->FrameCounter = InMessage.FrameCounter; RootMotionWeightMessage->Value.Type = EAnimNodeValueType::Float; RootMotionWeightMessage->Key = TEXT("Root Motion Weight"); RootMotionWeightMessage->Value.Float.Value = InMessage.RootMotionWeight; Node->KeysAndValues.Add(AnimGraphSchematicColumns::RootMotionWeight, RootMotionWeightMessage); Node->Values.Add(RootMotionWeightMessage); LinearNodes.Add(Node.ToSharedRef()); } else { Node = *ExistingNodePtr; } if(InMessage.PreviousNodeId != INDEX_NONE) { check(InMessage.NodeId != InMessage.PreviousNodeId); TSharedRef<FAnimGraphSchematicNode>* ExistingPreviousNodePtr = NodeMap.Find(InMessage.PreviousNodeId); if(ExistingPreviousNodePtr != nullptr) { TSharedRef<FAnimGraphSchematicNode> PreviousNode = *ExistingPreviousNodePtr; PreviousNode->Children.Add(Node.ToSharedRef()); Node->Parent = PreviousNode; } } } return TraceServices::EEventEnumerate::Continue; }); }); // TODO: Add visualizations of the reset of the data below // AnimationProvider->ReadStateMachinesTimeline(AnimInstanceId, [InGraphStartTime, InGraphEndTime](const FAnimationProvider::StateMachinesTimeline& InStateMachinesTimeline) // { // InStateMachinesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [](double InStartTime, double InEndTime, uint32 InDepth, const FAnimStateMachineMessage& InMessage) // { // //DebugData.RecordStateData(InMessage.StateMachineIndex, InMessage.StateIndex, InMessage.StateWeight, InMessage.ElapsedTime); // }); // }); // // AnimationProvider->ReadAnimSequencePlayersTimeline(AnimInstanceId, [InGraphStartTime, InGraphEndTime, GameplayProvider](const FAnimationProvider::AnimSequencePlayersTimeline& InSequencePlayersTimeline) // { // InSequencePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [](double InStartTime, double InEndTime, uint32 InDepth, const FAnimSequencePlayerMessage& InMessage) // { // //DebugData.RecordSequencePlayer(InMessage.NodeId, InMessage.Position, InMessage.Length, InMessage.FrameCount); // }); // }); // // AnimationProvider->ReadAnimBlendSpacePlayersTimeline(AnimInstanceId, [InGraphStartTime, InGraphEndTime, GameplayProvider](const FAnimationProvider::BlendSpacePlayersTimeline& InBlendSpacePlayersTimeline) // { // InBlendSpacePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [GameplayProvider](double InStartTime, double InEndTime, uint32 InDepth, const FBlendSpacePlayerMessage& InMessage) // { // // UBlendSpace* BlendSpace = nullptr; // // const FObjectInfo* BlendSpaceInfo = GameplayProvider->FindObjectInfo(InMessage.BlendSpaceId); // // if(BlendSpaceInfo) // // { // // BlendSpace = TSoftObjectPtr<UBlendSpace>(FSoftObjectPath(BlendSpaceInfo->PathName)).LoadSynchronous(); // // } // // // // DebugData.RecordBlendSpacePlayer(InMessage.NodeId, BlendSpace, InMessage.PositionX, InMessage.PositionY, InMessage.PositionZ); // }); // }); } AnimationProvider->ReadAnimNodeValuesTimeline(AnimInstanceId, [this, InGraphStartTime, InGraphEndTime, AnimationProvider, &NodeMap](const FAnimationProvider::AnimNodeValuesTimeline& InNodeValuesTimeline) { InNodeValuesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [this, AnimationProvider, &NodeMap](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeValueMessage& InMessage) { TSharedRef<FAnimGraphSchematicNode>* ExistingNodePtr = NodeMap.Find(InMessage.NodeId); if(ExistingNodePtr != nullptr) { TSharedRef<FAnimGraphSchematicNode> ExistingNode = *ExistingNodePtr; FName Key = InMessage.Key; // Add to columns (+2 to leave space for the fixed type and name columns in the index range) Columns.FindOrAdd(Key, { Columns.Num() + 2, false }); TSharedRef<FAnimNodeValueMessage> SharedMessage = MakeShared<FAnimNodeValueMessage>(); SharedMessage.Get() = InMessage; ExistingNode->KeysAndValues.Add(Key, SharedMessage); ExistingNode->Values.Add(SharedMessage); } return TraceServices::EEventEnumerate::Continue; }); }); return TraceServices::EEventEnumerate::Continue; }); }; })
689 Вызывает Columns.ValueSort([](const FColumnState& Column0, const FColumnState& Column1) { return Column0.SortIndex < Column1.SortIndex; })
695 Перебор — for(const TSharedRef<FAnimGraphSchematicNode>& Node : LinearNodes)
697   Если (!Node->Parent.IsValid())
699     Вызывает UnfilteredNodes.Add(Node)
704 Перебор — for(const TSharedRef<FAnimGraphSchematicNode>& Node : LinearNodes)
706   Вызывает AddChildren_Helper(Node, Node->FlattenedLinearChildren)
709 Вызывает RefreshFilter()
```

<a id="sym-63191"></a>

## SAnimGraphSchematicView::RefreshNodes::__anon163156660402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 555 · function

```
SAnimGraphSchematicView::RefreshNodes::__anon163156660402(const FAnimationProvider::AnimGraphTimeline& InGraphTimeline)
```

Лямбда AST · строки 555–685

```
554 Захват лямбды — [this, &NodeMap, AnimationProvider, GameplayProvider]
556 Объявляет — bool bFrameFound;
557 Объявляет — TraceServices::FFrame Frame;
559 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
560 Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*AnalysisSession);
561 Записывает в bFrameFound значение FrameProvider.GetFrameFromTime(TraceFrameType_Game, TimeMarker, Frame)
564 Если (bFrameFound)
566   Вызывает InGraphTimeline.EnumerateEvents(Frame.StartTime, Frame.EndTime, [this, &NodeMap, AnimationProvider, GameplayProvider](double InGraphStartTime, double InGraphEndTime, uint32 InDepth, const FAnimGraphMessage& InMessage) { // Check for an update phase (which contains weights) if(InMessage.Phase == EAnimGraphPhase::Update) { AnimationProvider->ReadAnimNodesTimeline(AnimInstanceId, [this, &NodeMap, InGraphStartTime, InGraphEndTime](const FAnimationProvider::AnimNodesTimeline& InNodesTimeline) { InNodesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [this, &NodeMap](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeMessage& InMessage) { if(InMessage.NodeId != INDEX_NONE && InMessage.Phase == EAnimGraphPhase::Update) { TSharedPtr<FAnimGraphSchematicNode> Node; TSharedRef<FAnimGraphSchematicNode>* ExistingNodePtr = NodeMap.Find(InMessage.NodeId); if(ExistingNodePtr == nullptr) { Node = NodeMap.Add(InMessage.NodeId, MakeShared<FAnimGraphSchematicNode>(InMessage.NodeId, AnimInstanceId, FText::FromString(InMessage.NodeName), *AnalysisSession)); // Add dummy values for weight and root motion weight TSharedRef<FAnimNodeValueMessage> WeightMessage = MakeShared<FAnimNodeValueMessage>(); WeightMessage->NodeId = InMessage.NodeId; WeightMessage->FrameCounter = InMessage.FrameCounter; WeightMessage->Value.Type = EAnimNodeValueType::Float; WeightMessage->Key = TEXT("Weight"); WeightMessage->Value.Float.Value = InMessage.Weight; Node->KeysAndValues.Add(AnimGraphSchematicColumns::Weight, WeightMessage); Node->Values.Add(WeightMessage); TSharedRef<FAnimNodeValueMessage> RootMotionWeightMessage = MakeShared<FAnimNodeValueMessage>(); RootMotionWeightMessage->NodeId = InMessage.NodeId; RootMotionWeightMessage->FrameCounter = InMessage.FrameCounter; RootMotionWeightMessage->Value.Type = EAnimNodeValueType::Float; RootMotionWeightMessage->Key = TEXT("Root Motion Weight"); RootMotionWeightMessage->Value.Float.Value = InMessage.RootMotionWeight; Node->KeysAndValues.Add(AnimGraphSchematicColumns::RootMotionWeight, RootMotionWeightMessage); Node->Values.Add(RootMotionWeightMessage); LinearNodes.Add(Node.ToSharedRef()); } else { Node = *ExistingNodePtr; } if(InMessage.PreviousNodeId != INDEX_NONE) { check(InMessage.NodeId != InMessage.PreviousNodeId); TSharedRef<FAnimGraphSchematicNode>* ExistingPreviousNodePtr = NodeMap.Find(InMessage.PreviousNodeId); if(ExistingPreviousNodePtr != nullptr) { TSharedRef<FAnimGraphSchematicNode> PreviousNode = *ExistingPreviousNodePtr; PreviousNode->Children.Add(Node.ToSharedRef()); Node->Parent = PreviousNode; } } } return TraceServices::EEventEnumerate::Continue; }); }); // TODO: Add visualizations of the reset of the data below // AnimationProvider->ReadStateMachinesTimeline(AnimInstanceId, [InGraphStartTime, InGraphEndTime](const FAnimationProvider::StateMachinesTimeline& InStateMachinesTimeline) // { // InStateMachinesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [](double InStartTime, double InEndTime, uint32 InDepth, const FAnimStateMachineMessage& InMessage) // { // //DebugData.RecordStateData(InMessage.StateMachineIndex, InMessage.StateIndex, InMessage.StateWeight, InMessage.ElapsedTime); // }); // }); // // AnimationProvider->ReadAnimSequencePlayersTimeline(AnimInstanceId, [InGraphStartTime, InGraphEndTime, GameplayProvider](const FAnimationProvider::AnimSequencePlayersTimeline& InSequencePlayersTimeline) // { // InSequencePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [](double InStartTime, double InEndTime, uint32 InDepth, const FAnimSequencePlayerMessage& InMessage) // { // //DebugData.RecordSequencePlayer(InMessage.NodeId, InMessage.Position, InMessage.Length, InMessage.FrameCount); // }); // }); // // AnimationProvider->ReadAnimBlendSpacePlayersTimeline(AnimInstanceId, [InGraphStartTime, InGraphEndTime, GameplayProvider](const FAnimationProvider::BlendSpacePlayersTimeline& InBlendSpacePlayersTimeline) // { // InBlendSpacePlayersTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [GameplayProvider](double InStartTime, double InEndTime, uint32 InDepth, const FBlendSpacePlayerMessage& InMessage) // { // // UBlendSpace* BlendSpace = nullptr; // // const FObjectInfo* BlendSpaceInfo = GameplayProvider->FindObjectInfo(InMessage.BlendSpaceId); // // if(BlendSpaceInfo) // // { // // BlendSpace = TSoftObjectPtr<UBlendSpace>(FSoftObjectPath(BlendSpaceInfo->PathName)).LoadSynchronous(); // // } // // // // DebugData.RecordBlendSpacePlayer(InMessage.NodeId, BlendSpace, InMessage.PositionX, InMessage.PositionY, InMessage.PositionZ); // }); // }); } AnimationProvider->ReadAnimNodeValuesTimeline(AnimInstanceId, [this, InGraphStartTime, InGraphEndTime, AnimationProvider, &NodeMap](const FAnimationProvider::AnimNodeValuesTimeline& InNodeValuesTimeline) { InNodeValuesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [this, AnimationProvider, &NodeMap](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeValueMessage& InMessage) { TSharedRef<FAnimGraphSchematicNode>* ExistingNodePtr = NodeMap.Find(InMessage.NodeId); if(ExistingNodePtr != nullptr) { TSharedRef<FAnimGraphSchematicNode> ExistingNode = *ExistingNodePtr; FName Key = InMessage.Key; // Add to columns (+2 to leave space for the fixed type and name columns in the index range) Columns.FindOrAdd(Key, { Columns.Num() + 2, false }); TSharedRef<FAnimNodeValueMessage> SharedMessage = MakeShared<FAnimNodeValueMessage>(); SharedMessage.Get() = InMessage; ExistingNode->KeysAndValues.Add(Key, SharedMessage); ExistingNode->Values.Add(SharedMessage); } return TraceServices::EEventEnumerate::Continue; }); }); return TraceServices::EEventEnumerate::Continue; })
684 Операция — ;
```

<a id="sym-63192"></a>

## SAnimGraphSchematicView::RefreshNodes::__anon163156660402::__anon163156660502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 567 · function

```
SAnimGraphSchematicView::RefreshNodes::__anon163156660402::__anon163156660502(double InGraphStartTime, double InGraphEndTime, uint32 InDepth, const FAnimGraphMessage& InMessage)
```

Лямбда AST · строки 567–683

```
566 Захват лямбды — [this, &NodeMap, AnimationProvider, GameplayProvider]
569 Если (InMessage.Phase == EAnimGraphPhase::Update)
571   Вызывает AnimationProvider->ReadAnimNodesTimeline(AnimInstanceId, [this, &NodeMap, InGraphStartTime, InGraphEndTime](const FAnimationProvider::AnimNodesTimeline& InNodesTimeline) { InNodesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [this, &NodeMap](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeMessage& InMessage) { if(InMessage.NodeId != INDEX_NONE && InMessage.Phase == EAnimGraphPhase::Update) { TSharedPtr<FAnimGraphSchematicNode> Node; TSharedRef<FAnimGraphSchematicNode>* ExistingNodePtr = NodeMap.Find(InMessage.NodeId); if(ExistingNodePtr == nullptr) { Node = NodeMap.Add(InMessage.NodeId, MakeShared<FAnimGraphSchematicNode>(InMessage.NodeId, AnimInstanceId, FText::FromString(InMessage.NodeName), *AnalysisSession)); // Add dummy values for weight and root motion weight TSharedRef<FAnimNodeValueMessage> WeightMessage = MakeShared<FAnimNodeValueMessage>(); WeightMessage->NodeId = InMessage.NodeId; WeightMessage->FrameCounter = InMessage.FrameCounter; WeightMessage->Value.Type = EAnimNodeValueType::Float; WeightMessage->Key = TEXT("Weight"); WeightMessage->Value.Float.Value = InMessage.Weight; Node->KeysAndValues.Add(AnimGraphSchematicColumns::Weight, WeightMessage); Node->Values.Add(WeightMessage); TSharedRef<FAnimNodeValueMessage> RootMotionWeightMessage = MakeShared<FAnimNodeValueMessage>(); RootMotionWeightMessage->NodeId = InMessage.NodeId; RootMotionWeightMessage->FrameCounter = InMessage.FrameCounter; RootMotionWeightMessage->Value.Type = EAnimNodeValueType::Float; RootMotionWeightMessage->Key = TEXT("Root Motion Weight"); RootMotionWeightMessage->Value.Float.Value = InMessage.RootMotionWeight; Node->KeysAndValues.Add(AnimGraphSchematicColumns::RootMotionWeight, RootMotionWeightMessage); Node->Values.Add(RootMotionWeightMessage); LinearNodes.Add(Node.ToSharedRef()); } else { Node = *ExistingNodePtr; } if(InMessage.PreviousNodeId != INDEX_NONE) { check(InMessage.NodeId != InMessage.PreviousNodeId); TSharedRef<FAnimGraphSchematicNode>* ExistingPreviousNodePtr = NodeMap.Find(InMessage.PreviousNodeId); if(ExistingPreviousNodePtr != nullptr) { TSharedRef<FAnimGraphSchematicNode> PreviousNode = *ExistingPreviousNodePtr; PreviousNode->Children.Add(Node.ToSharedRef()); Node->Parent = PreviousNode; } } } return TraceServices::EEventEnumerate::Continue; }); })
661 Вызывает AnimationProvider->ReadAnimNodeValuesTimeline(AnimInstanceId, [this, InGraphStartTime, InGraphEndTime, AnimationProvider, &NodeMap](const FAnimationProvider::AnimNodeValuesTimeline& InNodeValuesTimeline) { InNodeValuesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [this, AnimationProvider, &NodeMap](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeValueMessage& InMessage) { TSharedRef<FAnimGraphSchematicNode>* ExistingNodePtr = NodeMap.Find(InMessage.NodeId); if(ExistingNodePtr != nullptr) { TSharedRef<FAnimGraphSchematicNode> ExistingNode = *ExistingNodePtr; FName Key = InMessage.Key; // Add to columns (+2 to leave space for the fixed type and name columns in the index range) Columns.FindOrAdd(Key, { Columns.Num() + 2, false }); TSharedRef<FAnimNodeValueMessage> SharedMessage = MakeShared<FAnimNodeValueMessage>(); SharedMessage.Get() = InMessage; ExistingNode->KeysAndValues.Add(Key, SharedMessage); ExistingNode->Values.Add(SharedMessage); } return TraceServices::EEventEnumerate::Continue; }); })
682 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-63193"></a>

## SAnimGraphSchematicView::RefreshNodes::__anon163156660402::__anon163156660502::__anon163156660602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 572 · function

```
SAnimGraphSchematicView::RefreshNodes::__anon163156660402::__anon163156660502::__anon163156660602(const FAnimationProvider::AnimNodesTimeline& InNodesTimeline)
```

Лямбда AST · строки 572–625

```
571 Захват лямбды — [this, &NodeMap, InGraphStartTime, InGraphEndTime]
573 Вызывает InNodesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [this, &NodeMap](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeMessage& InMessage) { if(InMessage.NodeId != INDEX_NONE && InMessage.Phase == EAnimGraphPhase::Update) { TSharedPtr<FAnimGraphSchematicNode> Node; TSharedRef<FAnimGraphSchematicNode>* ExistingNodePtr = NodeMap.Find(InMessage.NodeId); if(ExistingNodePtr == nullptr) { Node = NodeMap.Add(InMessage.NodeId, MakeShared<FAnimGraphSchematicNode>(InMessage.NodeId, AnimInstanceId, FText::FromString(InMessage.NodeName), *AnalysisSession)); // Add dummy values for weight and root motion weight TSharedRef<FAnimNodeValueMessage> WeightMessage = MakeShared<FAnimNodeValueMessage>(); WeightMessage->NodeId = InMessage.NodeId; WeightMessage->FrameCounter = InMessage.FrameCounter; WeightMessage->Value.Type = EAnimNodeValueType::Float; WeightMessage->Key = TEXT("Weight"); WeightMessage->Value.Float.Value = InMessage.Weight; Node->KeysAndValues.Add(AnimGraphSchematicColumns::Weight, WeightMessage); Node->Values.Add(WeightMessage); TSharedRef<FAnimNodeValueMessage> RootMotionWeightMessage = MakeShared<FAnimNodeValueMessage>(); RootMotionWeightMessage->NodeId = InMessage.NodeId; RootMotionWeightMessage->FrameCounter = InMessage.FrameCounter; RootMotionWeightMessage->Value.Type = EAnimNodeValueType::Float; RootMotionWeightMessage->Key = TEXT("Root Motion Weight"); RootMotionWeightMessage->Value.Float.Value = InMessage.RootMotionWeight; Node->KeysAndValues.Add(AnimGraphSchematicColumns::RootMotionWeight, RootMotionWeightMessage); Node->Values.Add(RootMotionWeightMessage); LinearNodes.Add(Node.ToSharedRef()); } else { Node = *ExistingNodePtr; } if(InMessage.PreviousNodeId != INDEX_NONE) { check(InMessage.NodeId != InMessage.PreviousNodeId); TSharedRef<FAnimGraphSchematicNode>* ExistingPreviousNodePtr = NodeMap.Find(InMessage.PreviousNodeId); if(ExistingPreviousNodePtr != nullptr) { TSharedRef<FAnimGraphSchematicNode> PreviousNode = *ExistingPreviousNodePtr; PreviousNode->Children.Add(Node.ToSharedRef()); Node->Parent = PreviousNode; } } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-63194"></a>

## SAnimGraphSchematicView::RefreshNodes::__anon163156660402::__anon163156660502::__anon163156660602::__anon163156660702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 574 · function

```
SAnimGraphSchematicView::RefreshNodes::__anon163156660402::__anon163156660502::__anon163156660602::__anon163156660702(double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeMessage& InMessage)
```

Лямбда AST · строки 574–624

```
573 Захват лямбды — [this, &NodeMap]
575 Если (InMessage.NodeId != INDEX_NONE && InMessage.Phase == EAnimGraphPhase::Update)
577   Объявляет — TSharedPtr<FAnimGraphSchematicNode> Node;
578   Объявляет — TSharedRef<FAnimGraphSchematicNode>* ExistingNodePtr = NodeMap.Find(InMessage.NodeId);
579   Если (ExistingNodePtr == nullptr)
581     Записывает в Node значение NodeMap.Add(InMessage.NodeId, MakeShared<FAnimGraphSchematicNode>(InMessage.NodeId, AnimInstanceId, FText::FromString(InMessage.NodeName), *AnalysisSession))
584     Объявляет — TSharedRef<FAnimNodeValueMessage> WeightMessage = MakeShared<FAnimNodeValueMessage>();
585     Записывает в WeightMessage->NodeId значение InMessage.NodeId
586     Записывает в WeightMessage->FrameCounter значение InMessage.FrameCounter
587     Записывает в WeightMessage->Value.Type значение EAnimNodeValueType::Float
588     Записывает в WeightMessage->Key значение TEXT("Weight")
589     Записывает в WeightMessage->Value.Float.Value значение InMessage.Weight
591     Вызывает Node->KeysAndValues.Add(AnimGraphSchematicColumns::Weight, WeightMessage)
592     Вызывает Node->Values.Add(WeightMessage)
594     Объявляет — TSharedRef<FAnimNodeValueMessage> RootMotionWeightMessage = MakeShared<FAnimNodeValueMessage>();
595     Записывает в RootMotionWeightMessage->NodeId значение InMessage.NodeId
596     Записывает в RootMotionWeightMessage->FrameCounter значение InMessage.FrameCounter
597     Записывает в RootMotionWeightMessage->Value.Type значение EAnimNodeValueType::Float
598     Записывает в RootMotionWeightMessage->Key значение TEXT("Root Motion Weight")
599     Записывает в RootMotionWeightMessage->Value.Float.Value значение InMessage.RootMotionWeight
601     Вызывает Node->KeysAndValues.Add(AnimGraphSchematicColumns::RootMotionWeight, RootMotionWeightMessage)
602     Вызывает Node->Values.Add(RootMotionWeightMessage)
604     Вызывает LinearNodes.Add(Node.ToSharedRef())
606   Иначе
608     Записывает в Node значение *ExistingNodePtr
611   Если (InMessage.PreviousNodeId != INDEX_NONE)
613     Вызывает check(InMessage.NodeId != InMessage.PreviousNodeId)
614     Объявляет — TSharedRef<FAnimGraphSchematicNode>* ExistingPreviousNodePtr = NodeMap.Find(InMessage.PreviousNodeId);
615     Если (ExistingPreviousNodePtr != nullptr)
617       Объявляет — TSharedRef<FAnimGraphSchematicNode> PreviousNode = *ExistingPreviousNodePtr;
618       Вызывает PreviousNode->Children.Add(Node.ToSharedRef())
619       Записывает в Node->Parent значение PreviousNode
623 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-63195"></a>

## SAnimGraphSchematicView::RefreshNodes::__anon163156660402::__anon163156660502::__anon163156660802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 662 · function

```
SAnimGraphSchematicView::RefreshNodes::__anon163156660402::__anon163156660502::__anon163156660802(const FAnimationProvider::AnimNodeValuesTimeline& InNodeValuesTimeline)
```

Лямбда AST · строки 662–681

```
661 Захват лямбды — [this, InGraphStartTime, InGraphEndTime, AnimationProvider, &NodeMap]
663 Вызывает InNodeValuesTimeline.EnumerateEvents(InGraphStartTime, InGraphEndTime, [this, AnimationProvider, &NodeMap](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeValueMessage& InMessage) { TSharedRef<FAnimGraphSchematicNode>* ExistingNodePtr = NodeMap.Find(InMessage.NodeId); if(ExistingNodePtr != nullptr) { TSharedRef<FAnimGraphSchematicNode> ExistingNode = *ExistingNodePtr; FName Key = InMessage.Key; // Add to columns (+2 to leave space for the fixed type and name columns in the index range) Columns.FindOrAdd(Key, { Columns.Num() + 2, false }); TSharedRef<FAnimNodeValueMessage> SharedMessage = MakeShared<FAnimNodeValueMessage>(); SharedMessage.Get() = InMessage; ExistingNode->KeysAndValues.Add(Key, SharedMessage); ExistingNode->Values.Add(SharedMessage); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-63196"></a>

## SAnimGraphSchematicView::RefreshNodes::__anon163156660402::__anon163156660502::__anon163156660802::__anon163156660902

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 664 · function

```
SAnimGraphSchematicView::RefreshNodes::__anon163156660402::__anon163156660502::__anon163156660802::__anon163156660902(double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeValueMessage& InMessage)
```

Лямбда AST · строки 664–680

```
663 Захват лямбды — [this, AnimationProvider, &NodeMap]
665 Объявляет — TSharedRef<FAnimGraphSchematicNode>* ExistingNodePtr = NodeMap.Find(InMessage.NodeId);
666 Если (ExistingNodePtr != nullptr)
668   Объявляет — TSharedRef<FAnimGraphSchematicNode> ExistingNode = *ExistingNodePtr;
670   Объявляет — FName Key = InMessage.Key;
673   Вызывает Columns.FindOrAdd(Key, { Columns.Num() + 2, false })
674   Объявляет — TSharedRef<FAnimNodeValueMessage> SharedMessage = MakeShared<FAnimNodeValueMessage>();
675   Записывает в SharedMessage.Get() значение InMessage
676   Вызывает ExistingNode->KeysAndValues.Add(Key, SharedMessage)
677   Вызывает ExistingNode->Values.Add(SharedMessage)
679 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-63197"></a>

## SAnimGraphSchematicView::RefreshNodes::__anon163156660a02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 690 · function

```
SAnimGraphSchematicView::RefreshNodes::__anon163156660a02(const FColumnState& Column0, const FColumnState& Column1)
```

Лямбда AST · строки 690–692

```
689 Захват лямбды — []
691 Возвращает Column0.SortIndex < Column1.SortIndex
```

<a id="sym-63198"></a>

## SAnimGraphSchematicView::RefreshFilter_Helper

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 712 · function

```
EAnimGraphSchematicFilterState SAnimGraphSchematicView::RefreshFilter_Helper(const TSharedRef<FAnimGraphSchematicNode> & InNode)
```

AST · строки 712–743

```
714 Записывает в InNode->FilterState значение EAnimGraphSchematicFilterState::Hidden
716 Перебор — for(const TSharedRef<FAnimGraphSchematicNode>& ChildNode : InNode->FlattenedLinearChildren)
718   Объявляет — EAnimGraphSchematicFilterState ChildFilterState = RefreshFilter_Helper(ChildNode);
719   Записывает в InNode->FilterState значение FMath::Max(ChildFilterState, InNode->FilterState)
722 Если (InNode->FilterState == EAnimGraphSchematicFilterState::Hidden)
724   Если (FilterText.IsEmpty())
726     Записывает в InNode->FilterState значение EAnimGraphSchematicFilterState::Visible
728   Иначе
728     Если (InNode->Type.ToString().Contains(FilterText.ToString()))
730       Записывает в InNode->FilterState значение EAnimGraphSchematicFilterState::Highlighted
732     Иначе
734       Записывает в InNode->FilterState значение EAnimGraphSchematicFilterState::Hidden
738 Объявляет — bool bAutoExpand = (FilterText.IsEmpty() && InNode->FilterState != EAnimGraphSchematicFilterState::Hidden) || (!FilterText.IsEmpty() && InNode->FilterState == EAnimGraphSchematicFilterState::Highlighted);
740 Вызывает TreeView->SetItemExpansion(InNode, bAutoExpand)
742 Возвращает InNode->FilterState
```

<a id="sym-63199"></a>

## SAnimGraphSchematicView::RefreshFilter

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 745 · function

```
void SAnimGraphSchematicView::RefreshFilter()
```

AST · строки 745–775

```
747 Вызывает FilteredNodes.Reset()
749 Перебор — for(const TSharedRef<FAnimGraphSchematicNode>& RootNode : UnfilteredNodes)
751   Объявляет — EAnimGraphSchematicFilterState FilterState = RefreshFilter_Helper(RootNode);
752   Если (FilterState != EAnimGraphSchematicFilterState::Hidden)
754     Вызывает FilteredNodes.Add(RootNode)
759 Объявляет — TArray<TSharedRef<FAnimGraphSchematicNode>> SelectedItems;
760 Перебор — for(const TSharedRef<FAnimGraphSchematicNode>& Node : LinearNodes)
762   Если (SelectedNodeIds.Contains(Node->NodeId))
764     Вызывает SelectedItems.Add(Node)
768 Если (SelectedItems.Num() > 0)
770   Вызывает TreeView->SetItemSelection(SelectedItems, true)
771   Вызывает TreeView->RequestScrollIntoView(SelectedItems.Last())
774 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-63200"></a>

## SAnimGraphSchematicView::SetTimeMarker

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 777 · function

```
void SAnimGraphSchematicView::SetTimeMarker(double InTimeMarker)
```

AST · строки 777–784

```
779 Если (TimeMarker != InTimeMarker)
781   Записывает в TimeMarker значение InTimeMarker
782   Вызывает RefreshNodes()
```

<a id="sym-63201"></a>

## SAnimGraphSchematicView::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 787 · function

```
FName SAnimGraphSchematicView::GetName() const
```

AST · строки 787–790

```
789 Возвращает AnimGraphSchematicName
```

<a id="sym-63202"></a>

## SAnimGraphSchematicView::HandleGetViewMenuContent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 792 · function

```
TSharedRef<SWidget> SAnimGraphSchematicView::HandleGetViewMenuContent()
```

AST · строки 792–842

```
794 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
796 Вызывает MenuBuilder.BeginSection("Columns", LOCTEXT("ColumnsMenuHeader", "Columns"))
798 Если (Columns.Num() > 0)
800   Перебор — for(const TPair<FName, FColumnState>& ColumnPair : Columns)
802     Объявляет — const FName ColumnId = ColumnPair.Key;
804     Вызывает MenuBuilder.AddMenuEntry( FText::FromName(ColumnId), LOCTEXT("ColumnTooltip", "Enable/disable this column"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, ColumnId]() { if(FColumnState* StatePtr = Columns.Find(ColumnId)) { StatePtr->bEnabled = !StatePtr->bEnabled; } RefreshColumns(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, ColumnId]() { return Columns.FindRef(ColumnId).bEnabled; }) ), NAME_None, EUserInterfaceActionType::Check )
829 Иначе
831   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NoColumns", "No Optional Columns Found"), LOCTEXT("NoColumnsTooltip", "No Optional Columns Found in the Current Session"), FSlateIcon(), FUIAction() )
839 Вызывает MenuBuilder.EndSection()
841 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-63203"></a>

## SAnimGraphSchematicView::HandleGetViewMenuContent::__anon163156660b02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 810 · function

```
SAnimGraphSchematicView::HandleGetViewMenuContent::__anon163156660b02()
```

Лямбда AST · строки 810–817

```
809 Захват лямбды — [this, ColumnId]
811 Если (FColumnState* StatePtr = Columns.Find(ColumnId))
813   Записывает в StatePtr->bEnabled значение !StatePtr->bEnabled
816 Вызывает RefreshColumns()
```

<a id="sym-63204"></a>

## SAnimGraphSchematicView::HandleGetViewMenuContent::__anon163156660c02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 820 · function

```
SAnimGraphSchematicView::HandleGetViewMenuContent::__anon163156660c02()
```

Лямбда AST · строки 820–822

```
819 Захват лямбды — [this, ColumnId]
821 Возвращает Columns.FindRef(ColumnId).bEnabled
```

<a id="sym-63205"></a>

## SAnimGraphSchematicView::RefreshColumns

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 844 · function

```
void SAnimGraphSchematicView::RefreshColumns()
```

AST · строки 844–864

```
846 Вызывает HeaderRow->ClearColumns()
848 Вызывает Columns.ValueSort([](const FColumnState& Column0, const FColumnState& Column1) { return Column0.SortIndex < Column1.SortIndex; })
853 Перебор — for(const TPair<FName, FColumnState>& ColumnPair : Columns)
855   Если (ColumnPair.Value.bEnabled)
857     Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(ColumnPair.Key) .DefaultLabel(FText::FromName(ColumnPair.Key)) )
```

<a id="sym-63206"></a>

## SAnimGraphSchematicView::RefreshColumns::__anon163156660d02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 849 · function

```
SAnimGraphSchematicView::RefreshColumns::__anon163156660d02(const FColumnState& Column0, const FColumnState& Column1)
```

Лямбда AST · строки 849–851

```
848 Захват лямбды — []
850 Возвращает Column0.SortIndex < Column1.SortIndex
```

<a id="sym-63207"></a>

## SAnimGraphSchematicView::GetViewButtonForegroundColor

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 866 · function

```
FSlateColor SAnimGraphSchematicView::GetViewButtonForegroundColor() const
```

AST · строки 866–872

```
868 Объявляет — static const FName InvertedForegroundName("InvertedForeground");
869 Объявляет — static const FName DefaultForegroundName("DefaultForeground");
871 Возвращает ViewButton->IsHovered() ? FCoreStyle::Get().GetSlateColor(InvertedForegroundName) : FCoreStyle::Get().GetSlateColor(DefaultForegroundName)
```

<a id="sym-63208"></a>

## SAnimGraphSchematicView::HandleSelectionChanged

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 874 · function

```
void SAnimGraphSchematicView::HandleSelectionChanged(TSharedPtr<FAnimGraphSchematicNode> InNode,ESelectInfo::Type InSelectInfo)
```

AST · строки 874–890

```
876 Объявляет — TArray<TSharedRef<FAnimGraphSchematicNode>> SelectedNodes;
877 Вызывает TreeView->GetSelectedItems(SelectedNodes)
880 Если (InSelectInfo != ESelectInfo::Direct)
882   Вызывает SelectedNodeIds.Reset()
883   Перебор — for(const TSharedRef<FAnimGraphSchematicNode>& Item : SelectedNodes)
885     Вызывает SelectedNodeIds.Add(Item->NodeId)
889 Вызывает RefreshDetails(SelectedNodes)
```

<a id="sym-63209"></a>

## SAnimGraphSchematicView::RefreshDetails

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 892 · function

```
void SAnimGraphSchematicView::RefreshDetails(const TArray<TSharedRef<FAnimGraphSchematicNode>> & InNodes)
```

AST · строки 892–961

```
894 Если (InNodes.Num() > 0)
897   Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
899   Если (DetailsContentBox.IsValid())
901     Записывает в VerticalBox значение DetailsContentBox.Pin()
902     Вызывает VerticalBox->ClearChildren()
904   Иначе
906     Записывает в VerticalBox значение SNew(SVerticalBox)
907     Записывает в DetailsContentBox значение VerticalBox
909     Операция — Splitter->AddSlot() .Value(0.3f) [ VerticalBox.ToSharedRef() ]
917   Вызывает PropertyNodes.Reset()
919   Перебор — for(const TSharedRef<FAnimGraphSchematicNode>& Node : InNodes)
921     Вызывает Node->MakePropertyNodes(PropertyNodes)
924   Записывает в PropertyTreeView значение SNew(STreeView<TSharedRef<FAnimGraphSchematicPropertyNode>>) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SAnimGraphSchematicView::HandleGeneratePropertyRow) .OnGetChildren(this, &SAnimGraphSchematicView::HandleGetPropertyChildren) .TreeItemsSource(&PropertyNodes) .HeaderRow( SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) +SHeaderRow::Column(AnimGraphSchematicPropertyColumns::Name) .DefaultLabel(LOCTEXT("PropertiesNameColumn", "Name")) +SHeaderRow::Column(AnimGraphSchematicPropertyColumns::Value) .DefaultLabel(LOCTEXT("PropertiesValueColumn", "Value")) )
938   Перебор — for(const TSharedRef<FAnimGraphSchematicPropertyNode>& RootNode : PropertyNodes)
940     Вызывает PropertyTreeView->SetItemExpansion(RootNode, true)
943   Операция — VerticalBox->AddSlot() .FillHeight(1.0f) [ SNew(SScrollBorder, PropertyTreeView.ToSharedRef()) [ PropertyTreeView.ToSharedRef() ] ]
952 Иначе
955   Если (DetailsContentBox.IsValid())
957     Вызывает DetailsContentBox.Pin()->ClearChildren()
958     Вызывает Splitter->RemoveAt(1)
```

<a id="sym-63210"></a>

## FAnimGraphSchematicTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 964 · function

```
FName FAnimGraphSchematicTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 964–967

```
966 Возвращает UAnimInstance::StaticClass()->GetFName()
```

<a id="sym-63211"></a>

## FAnimGraphSchematicTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 969 · function

```
FName FAnimGraphSchematicTrackCreator::GetNameInternal() const
```

AST · строки 969–972

```
971 Возвращает AnimGraphSchematicName
```

<a id="sym-63212"></a>

## FAnimGraphSchematicTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 974 · function

```
void FAnimGraphSchematicTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

AST · строки 974–977

```
976 Вызывает Types.Add({AnimGraphSchematicName, LOCTEXT("Anim Graph", "Anim Graph")})
```

<a id="sym-63213"></a>

## FAnimGraphSchematicTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 979 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> FAnimGraphSchematicTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 979–982

```
981 Возвращает MakeShared<FAnimGraphSchematicTrack>(InObjectId.GetMainId())
```

<a id="sym-63214"></a>

## FAnimGraphSchematicTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 985 · function

```
FText FAnimGraphSchematicTrack::GetDisplayNameInternal() const
```

Возвращает результат LOCTEXT с аргументами "Anim Graph Update", "Anim Graph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 985–988

```
987 Возвращает LOCTEXT("Anim Graph Update", "Anim Graph")
```

<a id="sym-63215"></a>

## FAnimGraphSchematicTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 990 · function

```
FName FAnimGraphSchematicTrack::GetNameInternal() const
```

AST · строки 990–993

```
992 Возвращает AnimGraphSchematicName
```

<a id="sym-63216"></a>

## FAnimGraphSchematicTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 995 · function

```
FSlateIcon FAnimGraphSchematicTrack::GetIconInternal()
```

AST · строки 995–1002

```
997 Ветка препроцессора — #if WITH_EDITOR
998   Возвращает FSlateIconFinder::FindIconForClass(UAnimInstance::StaticClass())
999   Ветка препроцессора — #else
1000     Возвращает FSlateIcon()
```

<a id="sym-63217"></a>

## FAnimGraphSchematicTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 1004 · function

```
TSharedPtr<SWidget> FAnimGraphSchematicTrack::GetDetailsViewInternal()
```

AST · строки 1004–1021

```
1006 Объявляет — TSharedPtr<SAnimGraphSchematicView> NewView;
1008 Если (IRewindDebugger* RewindDebugger = IRewindDebugger::Instance())
1010   Если (const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession())
1012     Если (!View.IsValid())
1014       Записывает в NewView значение SNew(SAnimGraphSchematicView, AnimInstanceId, RewindDebugger->CurrentTraceTime(), *AnalysisSession)
1015       Записывает в View значение NewView.ToWeakPtr()
1020 Возвращает NewView
```

<a id="sym-63218"></a>

## FAnimGraphSchematicTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 1023 · function

```
bool FAnimGraphSchematicTrack::UpdateInternal()
```

AST · строки 1023–1033

```
1025 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
1026 Объявляет — TSharedPtr<IRewindDebuggerView> PinnedView = View.Pin();
1027 Если (PinnedView.IsValid())
1029   Вызывает PinnedView->SetTimeMarker(RewindDebugger->CurrentTraceTime())
1032 Возвращает false
```

<a id="sym-63219"></a>

## FAnimGraphSchematicTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 1036 · function

```
bool FAnimGraphSchematicTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 1036–1051

```
1038 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = IRewindDebugger::Instance()->GetAnalysisSession();
1040 Объявляет — bool bHasData = false;
1041 Если (const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName))
1043   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
1044   Вызывает AnimationProvider->ReadAnimGraphTimeline(InObjectId.GetMainId(), [&bHasData](const FAnimationProvider::AnimGraphTimeline& InGraphTimeline) { bHasData = true; })
1050 Возвращает bHasData
```

<a id="sym-63220"></a>

## FAnimGraphSchematicTrackCreator::HasDebugInfoInternal::__anon163156660e02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.cpp, строка 1045 · function

```
FAnimGraphSchematicTrackCreator::HasDebugInfoInternal::__anon163156660e02(const FAnimationProvider::AnimGraphTimeline& InGraphTimeline)
```

Лямбда AST · строки 1045–1047

```
1044 Захват лямбды — [&bHasData]
1046 Записывает в bHasData значение true
```

<a id="sym-63221"></a>

## SAnimGraphSchematicView::SLATE_BEGIN_ARGS

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 27 · function

```
SAnimGraphSchematicView::SLATE_BEGIN_ARGS(SAnimGraphSchematicView)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-63222"></a>

## SAnimGraphSchematicView::Construct

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 30 · prototype

```
void SAnimGraphSchematicView::Construct(const FArguments & InArgs,uint64 InAnimInstanceId,double InTimeMarker,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0064.md#sym-63182)

<a id="sym-63223"></a>

## SAnimGraphSchematicView::GetAnimInstanceId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 32 · function

```
uint64 SAnimGraphSchematicView::GetAnimInstanceId() const
```

AST · строки 32–32

```
32 Возвращает AnimInstanceId
```

<a id="sym-63224"></a>

## SAnimGraphSchematicView::SetTimeMarker

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 34 · prototype

```
void SAnimGraphSchematicView::SetTimeMarker(double InTimeMarker)
```

[Разбор связанной реализации](symbols-0064.md#sym-63200)

<a id="sym-63225"></a>

## SAnimGraphSchematicView::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 35 · prototype

```
FName SAnimGraphSchematicView::GetName() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63201)

<a id="sym-63226"></a>

## SAnimGraphSchematicView::GetObjectId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 36 · function

```
uint64 SAnimGraphSchematicView::GetObjectId() const
```

AST · строки 36–36

```
36 Возвращает AnimInstanceId
```

<a id="sym-63227"></a>

## SAnimGraphSchematicView::HandleGenerateRow

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 40 · prototype

```
TSharedRef<ITableRow> SAnimGraphSchematicView::HandleGenerateRow(TSharedRef<FAnimGraphSchematicNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0064.md#sym-63184)

Комментарий исходника

```
Generate a row widget for an item
```

<a id="sym-63228"></a>

## SAnimGraphSchematicView::HandleGetChildren

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 43 · prototype

```
void SAnimGraphSchematicView::HandleGetChildren(TSharedRef<FAnimGraphSchematicNode> InItem,TArray<TSharedRef<FAnimGraphSchematicNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-0064.md#sym-63186)

Комментарий исходника

```
Get the children of an item
```

<a id="sym-63229"></a>

## SAnimGraphSchematicView::HandleGeneratePropertyRow

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 46 · prototype

```
TSharedRef<ITableRow> SAnimGraphSchematicView::HandleGeneratePropertyRow(TSharedRef<FAnimGraphSchematicPropertyNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0064.md#sym-63187)

Комментарий исходника

```
Generate a row widget for a property item
```

<a id="sym-63230"></a>

## SAnimGraphSchematicView::HandleGetPropertyChildren

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 49 · prototype

```
void SAnimGraphSchematicView::HandleGetPropertyChildren(TSharedRef<FAnimGraphSchematicPropertyNode> InItem,TArray<TSharedRef<FAnimGraphSchematicPropertyNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-0064.md#sym-63188)

Комментарий исходника

```
Get the children of a property item
```

<a id="sym-63231"></a>

## SAnimGraphSchematicView::HandleTimeMarkerChanged

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 52 · prototype

```
void SAnimGraphSchematicView::HandleTimeMarkerChanged(UE::Insights::Timing::ETimeChangedFlags InFlags,double InTimeMarker)
```

Комментарий исходника

```
Handle the time marker being scrubbed
```

<a id="sym-63232"></a>

## SAnimGraphSchematicView::HandleSelectionChanged

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 55 · prototype

```
void SAnimGraphSchematicView::HandleSelectionChanged(TSharedPtr<FAnimGraphSchematicNode> InNode,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0064.md#sym-63208)

Комментарий исходника

```
Handle tree selection changing
```

<a id="sym-63233"></a>

## SAnimGraphSchematicView::RefreshNodes

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 58 · prototype

```
void SAnimGraphSchematicView::RefreshNodes()
```

[Разбор связанной реализации](symbols-0064.md#sym-63190)

Комментарий исходника

```
Refresh the unfiltered and filtered nodes
```

<a id="sym-63234"></a>

## SAnimGraphSchematicView::RefreshFilter_Helper

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 61 · prototype

```
EAnimGraphSchematicFilterState SAnimGraphSchematicView::RefreshFilter_Helper(const TSharedRef<FAnimGraphSchematicNode> & InNode)
```

[Разбор связанной реализации](symbols-0064.md#sym-63198)

Комментарий исходника

```
Recursive helper to filter tree
```

<a id="sym-63235"></a>

## SAnimGraphSchematicView::RefreshColumns

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 64 · prototype

```
void SAnimGraphSchematicView::RefreshColumns()
```

[Разбор связанной реализации](symbols-0064.md#sym-63205)

Комментарий исходника

```
Refresh the displayed columns
```

<a id="sym-63236"></a>

## SAnimGraphSchematicView::RefreshFilter

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 67 · prototype

```
void SAnimGraphSchematicView::RefreshFilter()
```

[Разбор связанной реализации](symbols-0064.md#sym-63199)

Комментарий исходника

```
Refresh the filtered nodes
```

<a id="sym-63237"></a>

## SAnimGraphSchematicView::RefreshDetails

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 70 · prototype

```
void SAnimGraphSchematicView::RefreshDetails(const TArray<TSharedRef<FAnimGraphSchematicNode>> & InNodes)
```

[Разбор связанной реализации](symbols-0064.md#sym-63209)

Комментарий исходника

```
Refresh the details panel
```

<a id="sym-63238"></a>

## SAnimGraphSchematicView::HandleGetViewMenuContent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 73 · prototype

```
TSharedRef<SWidget> SAnimGraphSchematicView::HandleGetViewMenuContent()
```

[Разбор связанной реализации](symbols-0064.md#sym-63202)

Комментарий исходника

```
Handle getting content for the view menu
```

<a id="sym-63239"></a>

## SAnimGraphSchematicView::GetViewButtonForegroundColor

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 76 · prototype

```
FSlateColor SAnimGraphSchematicView::GetViewButtonForegroundColor() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63207)

Комментарий исходника

```
Handle inverting the color of the button text when hovered
```

<a id="sym-63240"></a>

## FAnimGraphSchematicTrack::FAnimGraphSchematicTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 124 · function

```
FAnimGraphSchematicTrack::FAnimGraphSchematicTrack(uint64 InObjectId)
```

AST · строки 124–127

```
125 Инициализирует — : AnimInstanceId(InObjectId)
126 Пустое тело функции.
```

<a id="sym-63241"></a>

## FAnimGraphSchematicTrack::GetIconInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 130 · prototype

```
FSlateIcon FAnimGraphSchematicTrack::GetIconInternal()
```

[Разбор связанной реализации](symbols-0064.md#sym-63216)

<a id="sym-63242"></a>

## FAnimGraphSchematicTrack::GetDetailsViewInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 131 · prototype

```
TSharedPtr<SWidget> FAnimGraphSchematicTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0064.md#sym-63217)

<a id="sym-63243"></a>

## FAnimGraphSchematicTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 132 · prototype

```
FName FAnimGraphSchematicTrack::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63215)

<a id="sym-63244"></a>

## FAnimGraphSchematicTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 133 · prototype

```
FText FAnimGraphSchematicTrack::GetDisplayNameInternal() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63214)

<a id="sym-63245"></a>

## FAnimGraphSchematicTrack::GetObjectIdInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 134 · function

```
uint64 FAnimGraphSchematicTrack::GetObjectIdInternal() const
```

AST · строки 134–134

```
134 Возвращает AnimInstanceId
```

<a id="sym-63246"></a>

## FAnimGraphSchematicTrack::UpdateInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 135 · prototype

```
bool FAnimGraphSchematicTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0064.md#sym-63218)

<a id="sym-63247"></a>

## FAnimGraphSchematicTrackCreator::GetTargetTypeNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 146 · prototype

```
FName FAnimGraphSchematicTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63210)

<a id="sym-63248"></a>

## FAnimGraphSchematicTrackCreator::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 147 · prototype

```
FName FAnimGraphSchematicTrackCreator::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63211)

<a id="sym-63249"></a>

## FAnimGraphSchematicTrackCreator::GetTrackTypesInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 148 · prototype

```
void FAnimGraphSchematicTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63212)

<a id="sym-63250"></a>

## FAnimGraphSchematicTrackCreator::CreateTrackInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 149 · prototype

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> FAnimGraphSchematicTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63213)

<a id="sym-63251"></a>

## FAnimGraphSchematicTrackCreator::HasDebugInfoInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimGraphSchematicView.h, строка 150 · prototype

```
bool FAnimGraphSchematicTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63219)

<a id="sym-63252"></a>

## SAnimationCurvesView::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimationCurvesView.cpp, строка 12 · function

```
void SAnimationCurvesView::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

AST · строки 12–41

```
14 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
16 Если (AnimationProvider)
18   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
20   Объявляет — TSharedRef<FVariantTreeNode> Header = OutVariants.Add_GetRef(FVariantTreeNode::MakeHeader(LOCTEXT("Animation Curves", "Animation Curves"), 0));
22   Вызывает AnimationProvider->ReadSkeletalMeshPoseTimeline(ObjectId, [this, &Header, &AnimationProvider, &InFrame](const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves) { InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this ,&Header, &AnimationProvider, &InFrame](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { if(InStartTime >= InFrame.StartTime && InStartTime <= InFrame.EndTime) { AnimationProvider->EnumerateSkeletalMeshCurves(InMessage, [this, &Header, &AnimationProvider](const FSkeletalMeshNamedCurve& InCurve) { if (!bCurveFilterSet || InCurve.Id == CurveFilter) { const TCHAR* CurveName = AnimationProvider->GetName(InCurve.Id); Header->AddChild(FVariantTreeNode::MakeFloat(FText::FromString(CurveName), InCurve.Value)); } }); } return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-63253"></a>

## SAnimationCurvesView::GetVariantsAtFrame::__anon4bf675f60102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimationCurvesView.cpp, строка 23 · function

```
SAnimationCurvesView::GetVariantsAtFrame::__anon4bf675f60102(const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves)
```

Лямбда AST · строки 23–39

```
22 Захват лямбды — [this, &Header, &AnimationProvider, &InFrame]
24 Вызывает InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this ,&Header, &AnimationProvider, &InFrame](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { if(InStartTime >= InFrame.StartTime && InStartTime <= InFrame.EndTime) { AnimationProvider->EnumerateSkeletalMeshCurves(InMessage, [this, &Header, &AnimationProvider](const FSkeletalMeshNamedCurve& InCurve) { if (!bCurveFilterSet || InCurve.Id == CurveFilter) { const TCHAR* CurveName = AnimationProvider->GetName(InCurve.Id); Header->AddChild(FVariantTreeNode::MakeFloat(FText::FromString(CurveName), InCurve.Value)); } }); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-63254"></a>

## SAnimationCurvesView::GetVariantsAtFrame::__anon4bf675f60102::__anon4bf675f60202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimationCurvesView.cpp, строка 25 · function

```
SAnimationCurvesView::GetVariantsAtFrame::__anon4bf675f60102::__anon4bf675f60202(double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage)
```

Лямбда AST · строки 25–38

```
24 Захват лямбды — [this ,&Header, &AnimationProvider, &InFrame]
26 Если (InStartTime >= InFrame.StartTime && InStartTime <= InFrame.EndTime)
28   Вызывает AnimationProvider->EnumerateSkeletalMeshCurves(InMessage, [this, &Header, &AnimationProvider](const FSkeletalMeshNamedCurve& InCurve) { if (!bCurveFilterSet || InCurve.Id == CurveFilter) { const TCHAR* CurveName = AnimationProvider->GetName(InCurve.Id); Header->AddChild(FVariantTreeNode::MakeFloat(FText::FromString(CurveName), InCurve.Value)); } })
37 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-63255"></a>

## SAnimationCurvesView::GetVariantsAtFrame::__anon4bf675f60102::__anon4bf675f60202::__anon4bf675f60302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimationCurvesView.cpp, строка 29 · function

```
SAnimationCurvesView::GetVariantsAtFrame::__anon4bf675f60102::__anon4bf675f60202::__anon4bf675f60302(const FSkeletalMeshNamedCurve& InCurve)
```

Лямбда AST · строки 29–35

```
28 Захват лямбды — [this, &Header, &AnimationProvider]
30 Если (!bCurveFilterSet || InCurve.Id == CurveFilter)
32   Объявляет — const TCHAR* CurveName = AnimationProvider->GetName(InCurve.Id);
33   Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(FText::FromString(CurveName), InCurve.Value))
```

<a id="sym-63256"></a>

## SAnimationCurvesView::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimationCurvesView.cpp, строка 44 · function

```
FName SAnimationCurvesView::GetName() const
```

AST · строки 44–47

```
46 Возвращает AnimationCurvesName
```

<a id="sym-63257"></a>

## SAnimationCurvesView::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimationCurvesView.h, строка 13 · prototype

```
void SAnimationCurvesView::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63252)

<a id="sym-63258"></a>

## SAnimationCurvesView::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimationCurvesView.h, строка 14 · prototype

```
FName SAnimationCurvesView::GetName() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63256)

<a id="sym-63259"></a>

## SAnimationCurvesView::SetCurveFilter

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimationCurvesView.h, строка 16 · function

```
void SAnimationCurvesView::SetCurveFilter(uint32 InCurveFilter)
```

AST · строки 16–20

```
18 Записывает в CurveFilter значение InCurveFilter
19 Записывает в bCurveFilterSet значение true
```

<a id="sym-63260"></a>

## SAnimationCurvesView::ClearCurveFilter

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SAnimationCurvesView.h, строка 22 · function

```
void SAnimationCurvesView::ClearCurveFilter()
```

Выполняет присваивание bCurveFilterSet из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в bCurveFilterSet значение false
```

<a id="sym-63261"></a>

## SBlendWeightsView::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SBlendWeightsView.cpp, строка 13 · function

```
void SBlendWeightsView::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

AST · строки 13–74

```
15 Объявляет — const FGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
16 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
18 Если (GameplayProvider && AnimationProvider)
20   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
21   Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
23   Вызывает AnimationProvider->ReadTickRecordTimeline(ObjectId, [this, &AnimationProvider, &GameplayProvider, &OutVariants, &InFrame](const FAnimationProvider::TickRecordTimeline& InTimeline) { InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, &AnimationProvider, &GameplayProvider, &OutVariants, &InFrame](double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage) { if(InStartTime >= InFrame.StartTime && InEndTime <= InFrame.EndTime) { if (bAssetFilterSet) { if (InMessage.NodeId != NodeIdFilter || InMessage.AssetId != AssetIdFilter) { return TraceServices::EEventEnumerate::Continue; } } const FClassInfo& ClassInfo = GameplayProvider->GetClassInfoFromObject(InMessage.AssetId); TSharedRef<FVariantTreeNode> Header = OutVariants.Add_GetRef(FVariantTreeNode::MakeObject(FText::FromString(ClassInfo.Name), InMessage.AssetId, InMessage.AssetId, InMessage.PlaybackTime, InMessage.BlendSpaceFilteredPositionX, InMessage.BlendSpaceFilteredPositionY)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendWeight", "Blend Weight"), InMessage.BlendWeight)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("PlaybackTime", "Playback Time"), InMessage.PlaybackTime)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("RootMotionWeight", "Root Motion Weight"), InMessage.RootMotionWeight)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("PlayRate", "Play Rate"), InMessage.PlayRate)); if(InMessage.bIsBlendSpace) { Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpacePositionX", "Blend Space Position X"), InMessage.BlendSpacePositionX)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpacePositionY", "Blend Space Position Y"), InMessage.BlendSpacePositionY)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpaceFilteredPositionX", "Blend Space Filtered Position X"), InMessage.BlendSpaceFilteredPositionX)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpaceFilteredPositionY", "Blend Space Filtered Position Y"), InMessage.BlendSpaceFilteredPositionY)); } static FString NoGroupName(LOCTEXT("NoSyncGroupName", "None").ToString()); const TCHAR* CurveName = InMessage.bSyncGroupNameId == 0 ? *NoGroupName : AnimationProvider->GetName(InMessage.bSyncGroupNameId); TSharedRef<FVariantTreeNode> SyncGroup = FVariantTreeNode::MakeString(LOCTEXT("SyncGroupName", "Sync Group Name"), CurveName); Header->AddChild(SyncGroup); // @todo: I'd like to query the name of the sync markers given their index tho I'd prefer to load and cache the related asset in the respective blend weight track to avoid loading it every time here. Additionally, I'd like to add sync groups sub-tracks / curve tracks in a follow up CL. if (InMessage.bSyncGroupNameId != 0) { SyncGroup->AddChild(FVariantTreeNode::MakeBool(LOCTEXT("IsSyncGroupLeader", "Is Sync Group Leader"), InMessage.bIsSyncGroupLeader)); SyncGroup->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("SyncLeaderScore", "Sync Leader Score"), InMessage.SyncLeaderScore)); SyncGroup->AddChild(FVariantTreeNode::MakeInt32(LOCTEXT("PreviousMarker", "Previous Marker"), InMessage.PrevMarkerIndex)); SyncGroup->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("PrevMarkerTime", "Time To Previous Marker"), InMessage.TimeToPrevMarker)); SyncGroup->AddChild(FVariantTreeNode::MakeInt32(LOCTEXT("NextMarker", "Next Marker"), InMessage.NextMarkerIndex)); SyncGroup->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("NextMarkerTime", "Time To Next Marker"), InMessage.TimeToNextMarker)); } } return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-63262"></a>

## SBlendWeightsView::GetVariantsAtFrame::__anonfd17d53e0102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SBlendWeightsView.cpp, строка 24 · function

```
SBlendWeightsView::GetVariantsAtFrame::__anonfd17d53e0102(const FAnimationProvider::TickRecordTimeline& InTimeline)
```

Лямбда AST · строки 24–72

```
23 Захват лямбды — [this, &AnimationProvider, &GameplayProvider, &OutVariants, &InFrame]
25 Вызывает InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, &AnimationProvider, &GameplayProvider, &OutVariants, &InFrame](double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage) { if(InStartTime >= InFrame.StartTime && InEndTime <= InFrame.EndTime) { if (bAssetFilterSet) { if (InMessage.NodeId != NodeIdFilter || InMessage.AssetId != AssetIdFilter) { return TraceServices::EEventEnumerate::Continue; } } const FClassInfo& ClassInfo = GameplayProvider->GetClassInfoFromObject(InMessage.AssetId); TSharedRef<FVariantTreeNode> Header = OutVariants.Add_GetRef(FVariantTreeNode::MakeObject(FText::FromString(ClassInfo.Name), InMessage.AssetId, InMessage.AssetId, InMessage.PlaybackTime, InMessage.BlendSpaceFilteredPositionX, InMessage.BlendSpaceFilteredPositionY)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendWeight", "Blend Weight"), InMessage.BlendWeight)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("PlaybackTime", "Playback Time"), InMessage.PlaybackTime)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("RootMotionWeight", "Root Motion Weight"), InMessage.RootMotionWeight)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("PlayRate", "Play Rate"), InMessage.PlayRate)); if(InMessage.bIsBlendSpace) { Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpacePositionX", "Blend Space Position X"), InMessage.BlendSpacePositionX)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpacePositionY", "Blend Space Position Y"), InMessage.BlendSpacePositionY)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpaceFilteredPositionX", "Blend Space Filtered Position X"), InMessage.BlendSpaceFilteredPositionX)); Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpaceFilteredPositionY", "Blend Space Filtered Position Y"), InMessage.BlendSpaceFilteredPositionY)); } static FString NoGroupName(LOCTEXT("NoSyncGroupName", "None").ToString()); const TCHAR* CurveName = InMessage.bSyncGroupNameId == 0 ? *NoGroupName : AnimationProvider->GetName(InMessage.bSyncGroupNameId); TSharedRef<FVariantTreeNode> SyncGroup = FVariantTreeNode::MakeString(LOCTEXT("SyncGroupName", "Sync Group Name"), CurveName); Header->AddChild(SyncGroup); // @todo: I'd like to query the name of the sync markers given their index tho I'd prefer to load and cache the related asset in the respective blend weight track to avoid loading it every time here. Additionally, I'd like to add sync groups sub-tracks / curve tracks in a follow up CL. if (InMessage.bSyncGroupNameId != 0) { SyncGroup->AddChild(FVariantTreeNode::MakeBool(LOCTEXT("IsSyncGroupLeader", "Is Sync Group Leader"), InMessage.bIsSyncGroupLeader)); SyncGroup->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("SyncLeaderScore", "Sync Leader Score"), InMessage.SyncLeaderScore)); SyncGroup->AddChild(FVariantTreeNode::MakeInt32(LOCTEXT("PreviousMarker", "Previous Marker"), InMessage.PrevMarkerIndex)); SyncGroup->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("PrevMarkerTime", "Time To Previous Marker"), InMessage.TimeToPrevMarker)); SyncGroup->AddChild(FVariantTreeNode::MakeInt32(LOCTEXT("NextMarker", "Next Marker"), InMessage.NextMarkerIndex)); SyncGroup->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("NextMarkerTime", "Time To Next Marker"), InMessage.TimeToNextMarker)); } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-63263"></a>

## SBlendWeightsView::GetVariantsAtFrame::__anonfd17d53e0102::__anonfd17d53e0202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SBlendWeightsView.cpp, строка 26 · function

```
SBlendWeightsView::GetVariantsAtFrame::__anonfd17d53e0102::__anonfd17d53e0202(double InStartTime, double InEndTime, uint32 InDepth, const FTickRecordMessage& InMessage)
```

Лямбда AST · строки 26–71

```
25 Захват лямбды — [this, &AnimationProvider, &GameplayProvider, &OutVariants, &InFrame]
27 Если (InStartTime >= InFrame.StartTime && InEndTime <= InFrame.EndTime)
29   Если (bAssetFilterSet)
31     Если (InMessage.NodeId != NodeIdFilter || InMessage.AssetId != AssetIdFilter)
33       Возвращает TraceServices::EEventEnumerate::Continue
37   Объявляет — const FClassInfo& ClassInfo = GameplayProvider->GetClassInfoFromObject(InMessage.AssetId);
38   Объявляет — TSharedRef<FVariantTreeNode> Header = OutVariants.Add_GetRef(FVariantTreeNode::MakeObject(FText::FromString(ClassInfo.Name), InMessage.AssetId, InMessage.AssetId, InMessage.PlaybackTime, InMessage.BlendSpaceFilteredPositionX, InMessage.BlendSpaceFilteredPositionY));
41   Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendWeight", "Blend Weight"), InMessage.BlendWeight))
42   Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("PlaybackTime", "Playback Time"), InMessage.PlaybackTime))
43   Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("RootMotionWeight", "Root Motion Weight"), InMessage.RootMotionWeight))
44   Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("PlayRate", "Play Rate"), InMessage.PlayRate))
46   Если (InMessage.bIsBlendSpace)
48     Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpacePositionX", "Blend Space Position X"), InMessage.BlendSpacePositionX))
49     Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpacePositionY", "Blend Space Position Y"), InMessage.BlendSpacePositionY))
50     Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpaceFilteredPositionX", "Blend Space Filtered Position X"), InMessage.BlendSpaceFilteredPositionX))
51     Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("BlendSpaceFilteredPositionY", "Blend Space Filtered Position Y"), InMessage.BlendSpaceFilteredPositionY))
54   Объявляет — static FString NoGroupName(LOCTEXT("NoSyncGroupName", "None").ToString());
55   Объявляет — const TCHAR* CurveName = InMessage.bSyncGroupNameId == 0 ? *NoGroupName : AnimationProvider->GetName(InMessage.bSyncGroupNameId);
56   Объявляет — TSharedRef<FVariantTreeNode> SyncGroup = FVariantTreeNode::MakeString(LOCTEXT("SyncGroupName", "Sync Group Name"), CurveName);
57   Вызывает Header->AddChild(SyncGroup)
60   Если (InMessage.bSyncGroupNameId != 0)
62     Вызывает SyncGroup->AddChild(FVariantTreeNode::MakeBool(LOCTEXT("IsSyncGroupLeader", "Is Sync Group Leader"), InMessage.bIsSyncGroupLeader))
63     Вызывает SyncGroup->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("SyncLeaderScore", "Sync Leader Score"), InMessage.SyncLeaderScore))
64     Вызывает SyncGroup->AddChild(FVariantTreeNode::MakeInt32(LOCTEXT("PreviousMarker", "Previous Marker"), InMessage.PrevMarkerIndex))
65     Вызывает SyncGroup->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("PrevMarkerTime", "Time To Previous Marker"), InMessage.TimeToPrevMarker))
66     Вызывает SyncGroup->AddChild(FVariantTreeNode::MakeInt32(LOCTEXT("NextMarker", "Next Marker"), InMessage.NextMarkerIndex))
67     Вызывает SyncGroup->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("NextMarkerTime", "Time To Next Marker"), InMessage.TimeToNextMarker))
70 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-63264"></a>

## SBlendWeightsView::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SBlendWeightsView.cpp, строка 78 · function

```
FName SBlendWeightsView::GetName() const
```

AST · строки 78–81

```
80 Возвращает BlendWeightsName
```

<a id="sym-63265"></a>

## SBlendWeightsView::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SBlendWeightsView.h, строка 13 · prototype

```
void SBlendWeightsView::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63261)

<a id="sym-63266"></a>

## SBlendWeightsView::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SBlendWeightsView.h, строка 14 · prototype

```
FName SBlendWeightsView::GetName() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63264)

<a id="sym-63267"></a>

## SBlendWeightsView::SetAssetFilter

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SBlendWeightsView.h, строка 16 · function

```
void SBlendWeightsView::SetAssetFilter(uint64 InAssetIdFilter,uint32 InNodeIdFilter)
```

AST · строки 16–21

```
18 Записывает в AssetIdFilter значение InAssetIdFilter
19 Записывает в NodeIdFilter значение InNodeIdFilter
20 Записывает в bAssetFilterSet значение true
```

<a id="sym-63268"></a>

## SBlendWeightsView::ClearAssetFilter

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SBlendWeightsView.h, строка 23 · function

```
void SBlendWeightsView::ClearAssetFilter()
```

Выполняет присваивание bAssetFilterSet из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в bAssetFilterSet значение false
```

<a id="sym-63269"></a>

## SCurveTimelineView::Construct

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SCurveTimelineView.cpp, строка 13 · function

```
void SCurveTimelineView::Construct(const SCurveTimelineView::FArguments & InArgs)
```

AST · строки 13–27

```
15 Записывает в ViewRange значение InArgs._ViewRange
16 Записывает в CurveColor значение InArgs._CurveColor
17 Записывает в FillColor значение InArgs._FillColor
18 Записывает в RenderFill значение InArgs._RenderFill
19 Записывает в DesiredSize значение InArgs._DesiredSize
20 Записывает в CurveData значение InArgs._CurveData
21 Записывает в TrackName значение InArgs._TrackName
24 Записывает в Clipping значение EWidgetClipping::ClipToBounds
26 Записывает в FillBrush значение FAppStyle::GetBrush("Sequencer.SectionArea.Background")
```

<a id="sym-63270"></a>

## SCurveTimelineView::OnPaint

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SCurveTimelineView.cpp, строка 29 · function

```
int32 SCurveTimelineView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 29–34

```
31 Объявляет — int32 NewLayer = PaintCurve( AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled );
33 Возвращает FMath::Max( NewLayer, SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, NewLayer, InWidgetStyle, ShouldBeEnabled( bParentEnabled ) ) )
```

<a id="sym-63271"></a>

## SCurveTimelineView::OnMouseMove

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SCurveTimelineView.cpp, строка 36 · function

```
FReply SCurveTimelineView::OnMouseMove(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 36–40

```
38 Вызывает UpdateCurveToolTip(InMyGeometry, InMouseEvent)
39 Возвращает FReply::Unhandled()
```

<a id="sym-63272"></a>

## SCurveTimelineView::UpdateCurveToolTip

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SCurveTimelineView.cpp, строка 42 · function

```
void SCurveTimelineView::UpdateCurveToolTip(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 42–123

```
44 Если (InMyGeometry.IsUnderLocation(InMouseEvent.GetScreenSpacePosition()))
46   Если (const TSharedPtr<FTimelineCurveData> Curve = CurveData.Get())
49     Объявляет — const FVector2D HitPosition = InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
52     Объявляет — const TRange<double> DebugTimeRange = ViewRange.Get();
53     Объявляет — const SSimpleTimeSlider::FScrubRangeToScreen RangeToScreen( DebugTimeRange, InMyGeometry.GetLocalSize() );
56     Объявляет — const double TargetTime = RangeToScreen.LocalXToInput(HitPosition.X);
59     Объявляет — TArray<FTimelineCurveData::CurvePoint> & CurvePoints = Curve->Points;
60     Объявляет — const int NumPoints = CurvePoints.Num();
62     Если (NumPoints > 0)
64       Цикл — for (int i = 1; i < NumPoints; ++i)
66         Объявляет — const FTimelineCurveData::CurvePoint& Point1 = CurvePoints[i-1];
67         Объявляет — const FTimelineCurveData::CurvePoint& Point2 = CurvePoints[i];
70         Если ( Point1.Time >= TargetTime && TargetTime <= Point2.Time)
73           Объявляет — const float Delta1 = abs(TargetTime - Point1.Time);
74           Объявляет — const float Delta2 = abs(TargetTime - Point2.Time);
77           Объявляет — const FTimelineCurveData::CurvePoint & TargetPoint = Delta1 < Delta2 ? Point1 : Point2;
80           Объявляет — FNumberFormattingOptions FormattingOptions;
81           Записывает в FormattingOptions.MaximumFractionalDigits значение 3
82           Записывает в CurveToolTipOutputText значение FText::Format(LOCTEXT("CurveToolTipValueFormat", "Value: {0}"), FText::AsNumber(TargetPoint.Value, &FormattingOptions))
83           Записывает в CurveToolTipInputText значение FText::Format(LOCTEXT("CurveToolTipTimeFormat", "Time: {0}"), FText::AsNumber(TargetPoint.Time, &FormattingOptions))
86           Если (CurveToolTip.IsValid() == false)
88             Вызывает SetToolTip( SAssignNew(CurveToolTip, SToolTip) .BorderImage( FCoreStyle::Get().GetBrush( "ToolTip.BrightBackground" ) ) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(STextBlock) .Text(this, &SCurveTimelineView::GetTrackName) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(FLinearColor::Black) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text(this, &SCurveTimelineView::GetCurveToolTipInputText) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(FLinearColor::Black) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text(this, &SCurveTimelineView::GetCurveToolTipOutputText) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(FLinearColor::Black) ] ])
117           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-63273"></a>

## SCurveTimelineView::ComputeDesiredSize

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SCurveTimelineView.cpp, строка 125 · function

```
FVector2D SCurveTimelineView::ComputeDesiredSize(float) const
```

Возвращает результат DesiredSize.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает DesiredSize.Get()
```

<a id="sym-63274"></a>

## SCurveTimelineView::PaintCurve

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SCurveTimelineView.cpp, строка 130 · function

```
int32 SCurveTimelineView::PaintCurve(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 130–265

```
132 Объявляет — static const float LargeFrameTime = 0.125;
135 Объявляет — TRange<double> DebugTimeRange = ViewRange.Get();
136 Объявляет — FLinearColor LineColor = CurveColor.Get();
138 Объявляет — SSimpleTimeSlider::FScrubRangeToScreen RangeToScreen( DebugTimeRange, AllottedGeometry.GetLocalSize() );
139 Объявляет — FVector2D Size = AllottedGeometry.GetLocalSize();
141 Если (TSharedPtr<FTimelineCurveData> Curve = CurveData.Get())
145   Объявляет — float MinValue = 1.0e10;
146   Объявляет — float MaxValue = -1.0e10;
148   Если (bUseFixedRange)
150     Записывает в MinValue значение FixedRangeMin
151     Записывает в MaxValue значение FixedRangeMax
153   Иначе
155     Перебор — for(auto& Point : Curve->Points)
157       Записывает в MinValue значение FMath::Min(MinValue, Point.Value)
158       Записывает в MaxValue значение FMath::Max(MaxValue, Point.Value)
162   Объявляет — const float Range = FMath::Max(UE_KINDA_SMALL_NUMBER, MaxValue - MinValue);
164   Объявляет — auto &CurvePoints = Curve->Points;
165   Объявляет — const int NumPoints = CurvePoints.Num();
167   Объявляет — const ESlateDrawEffect LineDrawEffects = ESlateDrawEffect::NoPixelSnapping;
169   Если (NumPoints > 0)
171     Если (RenderFill.Get())
174       Объявляет — const FSlateRenderTransform& Transform = AllottedGeometry.GetAccumulatedRenderTransform();
175       Объявляет — FColor Color = FillColor.Get().ToFColor(true);
177       Объявляет — float Y1 = Size.Y-1;
178       Цикл — for(int i=1; i<NumPoints; i++)
180         Объявляет — const FTimelineCurveData::CurvePoint& Point2 = CurvePoints[i];
183         Объявляет — double CurrentTime = CurvePoints[i].Time;
184         Объявляет — double PreviousTime = CurrentTime;
185         Цикл — for (int j = i - 1; j >= 0; j--)
187           Если (CurvePoints[j].Time != CurrentTime)
189             Записывает в PreviousTime значение CurvePoints[j].Time
190             Выходит из ближайшего цикла или switch — break;
194         Объявляет — const float NormalizedValue = (Point2.Value - MinValue) / Range;
195         Объявляет — float Y2 = Size.Y - (Size.Y - 2) * NormalizedValue;
197         Если (CurrentTime - PreviousTime < LargeFrameTime)
199           Объявляет — float X1 = RangeToScreen.InputToLocalX(PreviousTime);
200           Объявляет — float X2 = RangeToScreen.InputToLocalX(CurrentTime);
201           Объявляет — FPaintGeometry PaintGeo = AllottedGeometry.ToPaintGeometry(FVector2f(X2-X1, Y1-Y2), FSlateLayoutTransform(FVector2f(X1, Y2)));
202           Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, PaintGeo, FillBrush, ESlateDrawEffect::None, FillColor.Get())
206     Иначе
209       Объявляет — TArray<FVector2D> Points;
210       Вызывает Points.Reserve(NumPoints)
212       Объявляет — auto MakeLines = [&OutDrawElements, &LayerId, &AllottedGeometry, &Points, &LineDrawEffects, &LineColor]() { if (Points.IsEmpty()) { return; } if (Points.Num() == 1) { // adding an additional point AdditionalPixels apart to be able to draw a line static const float AdditionalPixels = 2.f; const FVector2D AdditionalPoint(Points[0].X + AdditionalPixels, Points[0].Y); Points.Add(AdditionalPoint); } FSlateDrawElement::MakeLines( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), Points, LineDrawEffects, LineColor, false ); };
238       Объявляет — float PrevTime = CurvePoints[0].Time;
239       Цикл — for(int i=0; i<NumPoints; i++)
241         Объявляет — const FTimelineCurveData::CurvePoint& Point = CurvePoints[i];
242         Если (Point.Time - PrevTime > LargeFrameTime)
245           Вызывает MakeLines()
247           Вызывает Points.SetNum(0,EAllowShrinking::No)
250         Объявляет — float X = RangeToScreen.InputToLocalX(Point.Time);
251         Записывает в PrevTime значение Point.Time
252         Объявляет — const float NormalizedValue = (Point.Value - MinValue) / Range;
253         Объявляет — float Y = Size.Y - (Size.Y - 2) * NormalizedValue;
254         Вызывает Points.Add(FVector2D(X,Y))
257       Вызывает MakeLines()
264 Возвращает LayerId
```

<a id="sym-63275"></a>

## SCurveTimelineView::PaintCurve::__anon21dfcc1a0102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SCurveTimelineView.cpp, строка 213 · function

```
SCurveTimelineView::PaintCurve::__anon21dfcc1a0102()
```

Лямбда AST · строки 213–236

```
212 Захват лямбды — [&OutDrawElements, &LayerId, &AllottedGeometry, &Points, &LineDrawEffects, &LineColor]
214 Если (Points.IsEmpty())
216   Завершает вызов без значения
219 Если (Points.Num() == 1)
222   Объявляет — static const float AdditionalPixels = 2.f;
223   Объявляет — const FVector2D AdditionalPoint(Points[0].X + AdditionalPixels, Points[0].Y);
224   Вызывает Points.Add(AdditionalPoint)
227 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), Points, LineDrawEffects, LineColor, false )
```

<a id="sym-63276"></a>

## SGameplayInsightsTransportControls::Construct

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.cpp, строка 22 · function

```
void SGameplayInsightsTransportControls::Construct(const FArguments & InArgs,FGameplaySharedData & InSharedData)
```

AST · строки 22–137

```
24 Записывает в SharedData значение &InSharedData
26 Записывает в PlayRate значение 1.0
27 Записывает в bPlaying значение false
28 Записывает в bReverse значение false
29 Записывает в bSettingMarker значение false
30 Записывает в SelectionStartTime значение 0.0
31 Записывает в SelectionEndTime значение 0.0
32 Записывает в bSelectionRangeValid значение false
33 Записывает в bLooping значение true
35 Вызывает SharedData->GetTimingViewSession().OnTimeMarkerChanged().AddSP(this, &SGameplayInsightsTransportControls::HandleTimeMarkerChanged)
36 Вызывает SharedData->GetTimingViewSession().OnSelectionChanged().AddSP(this, &SGameplayInsightsTransportControls::HandleSelectionRangeChanged)
38 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
40 Объявляет — FTransportControlArgs TransportControlArgs;
41 Записывает в TransportControlArgs.OnForwardPlay значение FOnClicked::CreateSP(this, &SGameplayInsightsTransportControls::OnClick_Forward)
42 Записывает в TransportControlArgs.OnBackwardPlay значение FOnClicked::CreateSP(this, &SGameplayInsightsTransportControls::OnClick_Backward)
43 Записывает в TransportControlArgs.OnForwardStep значение FOnClicked::CreateSP(this, &SGameplayInsightsTransportControls::OnClick_Forward_Step)
44 Записывает в TransportControlArgs.OnBackwardStep значение FOnClicked::CreateSP(this, &SGameplayInsightsTransportControls::OnClick_Backward_Step)
45 Записывает в TransportControlArgs.OnForwardEnd значение FOnClicked::CreateSP(this, &SGameplayInsightsTransportControls::OnClick_Forward_End)
46 Записывает в TransportControlArgs.OnBackwardEnd значение FOnClicked::CreateSP(this, &SGameplayInsightsTransportControls::OnClick_Backward_End)
47 Записывает в TransportControlArgs.OnGetPlaybackMode значение FOnGetPlaybackMode::CreateSP(this, &SGameplayInsightsTransportControls::GetPlaybackMode)
48 Записывает в TransportControlArgs.OnToggleLooping значение FOnClicked::CreateSP(this, &SGameplayInsightsTransportControls::OnClick_ToggleLooping)
49 Записывает в TransportControlArgs.OnGetLooping значение FOnGetLooping::CreateSP(this, &SGameplayInsightsTransportControls::GetLooping)
51 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ EditorWidgetsModule.CreateTransportControl(TransportControlArgs) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(SSpinBox<double>) .Value_Lambda([this](){ return PlayRate; }) .ToolTipText(LOCTEXT("PlayRate", "Playback speed")) .OnValueCommitted_Lambda([this](double InValue, ETextCommit::Type InCommitType){ PlayRate = InValue; }) .MinValue(0.001f) .MaxValue(100.0f) .Style(&FGameplayInsightsStyle::Get().GetWidgetStyle<FSpinBoxStyle>("TransportControls.HyperlinkSpinBox")) .ClearKeyboardFocusOnCommit(true) .Delta(0.01f) .LinearDeltaSensitivity(25) .TypeInterface(MakeShared<TNumericUnitTypeInterface<double>>(EUnit::Multiplier)) ] ]
78 Вызывает RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateLambda([this](double InCurrentTime, float InDeltaTime) { if(bPlaying) { double CurrentTime = SharedData->GetTimingViewSession().GetTimeMarker(); double Delta = (double)(bReverse ? -InDeltaTime : InDeltaTime); if(bSelectionRangeValid) { // Loop within the range if the selection is valid double NewTime = CurrentTime + (Delta * PlayRate); if(bReverse) { if(NewTime < SelectionStartTime) { if(bLooping) { NewTime = SelectionEndTime; } else { NewTime = SelectionStartTime; bPlaying = false; } } else if(NewTime > SelectionEndTime) { NewTime = SelectionEndTime; } } else { if(NewTime < SelectionStartTime) { NewTime = SelectionStartTime; } else if(NewTime > SelectionEndTime) { if(bLooping) { NewTime = SelectionStartTime; } else { NewTime = SelectionEndTime; bPlaying = false; } } } SetTimeMarker(NewTime, false); } else { SetTimeMarker(CurrentTime + (Delta * PlayRate), false); } } return EActiveTimerReturnType::Continue; }))
```

<a id="sym-63277"></a>

## SGameplayInsightsTransportControls::Construct::__anon0b6f983d0102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.cpp, строка 65 · function

```
SGameplayInsightsTransportControls::Construct::__anon0b6f983d0102()
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [this]
65 Возвращает PlayRate
```

<a id="sym-63278"></a>

## SGameplayInsightsTransportControls::Construct::__anon0b6f983d0202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.cpp, строка 67 · function

```
SGameplayInsightsTransportControls::Construct::__anon0b6f983d0202(double InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [this]
67 Записывает в PlayRate значение InValue
```

<a id="sym-63279"></a>

## SGameplayInsightsTransportControls::Construct::__anon0b6f983d0302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.cpp, строка 79 · function

```
SGameplayInsightsTransportControls::Construct::__anon0b6f983d0302(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 79–136

```
78 Захват лямбды — [this]
80 Если (bPlaying)
82   Объявляет — double CurrentTime = SharedData->GetTimingViewSession().GetTimeMarker();
83   Объявляет — double Delta = (double)(bReverse ? -InDeltaTime : InDeltaTime);
84   Если (bSelectionRangeValid)
87     Объявляет — double NewTime = CurrentTime + (Delta * PlayRate);
88     Если (bReverse)
90       Если (NewTime < SelectionStartTime)
92         Если (bLooping)
94           Записывает в NewTime значение SelectionEndTime
96         Иначе
98           Записывает в NewTime значение SelectionStartTime
99           Записывает в bPlaying значение false
102       Иначе
102         Если (NewTime > SelectionEndTime)
104           Записывает в NewTime значение SelectionEndTime
107     Иначе
109       Если (NewTime < SelectionStartTime)
111         Записывает в NewTime значение SelectionStartTime
113       Иначе
113         Если (NewTime > SelectionEndTime)
115           Если (bLooping)
117             Записывает в NewTime значение SelectionStartTime
119           Иначе
121             Записывает в NewTime значение SelectionEndTime
122             Записывает в bPlaying значение false
127     Вызывает SetTimeMarker(NewTime, false)
129   Иначе
131     Вызывает SetTimeMarker(CurrentTime + (Delta * PlayRate), false)
135 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-63280"></a>

## SGameplayInsightsTransportControls::OnClick_Forward_Step

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.cpp, строка 139 · function

```
FReply SGameplayInsightsTransportControls::OnClick_Forward_Step()
```

AST · строки 139–171

```
141 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(SharedData->GetAnalysisSession());
142 Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(SharedData->GetAnalysisSession());
144 Объявляет — double CurrentTime = SharedData->GetTimingViewSession().GetTimeMarker();
145 Если (CurrentTime == std::numeric_limits<double>::infinity())
147   Объявляет — const TraceServices::FFrame* FirstFrame = FramesProvider.GetFrame(ETraceFrameType::TraceFrameType_Game, 0);
148   Если (FirstFrame)
150     Записывает в CurrentTime значение FirstFrame->StartTime + (double)SMALL_NUMBER
154 Объявляет — TraceServices::FFrame Frame;
155 Если (FramesProvider.GetFrameFromTime(ETraceFrameType::TraceFrameType_Game, CurrentTime, Frame))
157   Если (Frame.Index < FramesProvider.GetFrameCount(ETraceFrameType::TraceFrameType_Game) - 1)
159     Объявляет — const TraceServices::FFrame* NextFrame = FramesProvider.GetFrame(ETraceFrameType::TraceFrameType_Game, Frame.Index + 1);
160     Если (NextFrame)
162       Вызывает SetTimeMarker(NextFrame->StartTime + (double)SMALL_NUMBER, false)
167 Записывает в bPlaying значение false
168 Записывает в bReverse значение false
170 Возвращает FReply::Handled()
```

<a id="sym-63281"></a>

## SGameplayInsightsTransportControls::OnClick_Forward_End

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.cpp, строка 173 · function

```
FReply SGameplayInsightsTransportControls::OnClick_Forward_End()
```

AST · строки 173–191

```
175 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(SharedData->GetAnalysisSession());
176 Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(SharedData->GetAnalysisSession());
178 Если (FramesProvider.GetFrameCount(ETraceFrameType::TraceFrameType_Game) > 0)
180   Объявляет — const TraceServices::FFrame* LastFrame = FramesProvider.GetFrame(ETraceFrameType::TraceFrameType_Game, FramesProvider.GetFrameCount(ETraceFrameType::TraceFrameType_Game) - 1);
181   Если (LastFrame)
183     Вызывает SetTimeMarker(LastFrame->StartTime + (double)SMALL_NUMBER, true)
187 Записывает в bPlaying значение false
188 Записывает в bReverse значение false
190 Возвращает FReply::Handled()
```

<a id="sym-63282"></a>

## SGameplayInsightsTransportControls::OnClick_Backward_Step

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.cpp, строка 193 · function

```
FReply SGameplayInsightsTransportControls::OnClick_Backward_Step()
```

AST · строки 193–225

```
195 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(SharedData->GetAnalysisSession());
196 Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(SharedData->GetAnalysisSession());
198 Объявляет — double CurrentTime = SharedData->GetTimingViewSession().GetTimeMarker();
199 Если (CurrentTime == std::numeric_limits<double>::infinity())
201   Объявляет — const TraceServices::FFrame* LastFrame = FramesProvider.GetFrame(ETraceFrameType::TraceFrameType_Game, FramesProvider.GetFrameCount(TraceFrameType_Game) - 1);
202   Если (LastFrame)
204     Записывает в CurrentTime значение LastFrame->StartTime + (double)SMALL_NUMBER
208 Объявляет — TraceServices::FFrame Frame;
209 Если (FramesProvider.GetFrameFromTime(ETraceFrameType::TraceFrameType_Game, CurrentTime, Frame))
211   Если (Frame.Index > 0)
213     Объявляет — const TraceServices::FFrame* PrevFrame = FramesProvider.GetFrame(ETraceFrameType::TraceFrameType_Game, Frame.Index - 1);
214     Если (PrevFrame)
216       Вызывает SetTimeMarker(PrevFrame->StartTime + (double)SMALL_NUMBER, false)
221 Записывает в bPlaying значение false
222 Записывает в bReverse значение false
224 Возвращает FReply::Handled()
```

<a id="sym-63283"></a>

## SGameplayInsightsTransportControls::OnClick_Backward_End

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.cpp, строка 227 · function

```
FReply SGameplayInsightsTransportControls::OnClick_Backward_End()
```

AST · строки 227–242

```
229 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(SharedData->GetAnalysisSession());
230 Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(SharedData->GetAnalysisSession());
232 Объявляет — const TraceServices::FFrame* FirstFrame = FramesProvider.GetFrame(ETraceFrameType::TraceFrameType_Game, 0);
233 Если (FirstFrame)
235   Вызывает SetTimeMarker(FirstFrame->StartTime + (double)SMALL_NUMBER, true)
238 Записывает в bPlaying значение false
239 Записывает в bReverse значение false
241 Возвращает FReply::Handled()
```

<a id="sym-63284"></a>

## SGameplayInsightsTransportControls::OnClick_Forward

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.cpp, строка 244 · function

```
FReply SGameplayInsightsTransportControls::OnClick_Forward()
```

AST · строки 244–262

```
246 Объявляет — double CurrentTime = SharedData->GetTimingViewSession().GetTimeMarker();
247 Если (CurrentTime == std::numeric_limits<double>::infinity())
249   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(SharedData->GetAnalysisSession());
250   Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(SharedData->GetAnalysisSession());
252   Объявляет — const TraceServices::FFrame* FirstFrame = FramesProvider.GetFrame(ETraceFrameType::TraceFrameType_Game, 0);
253   Если (FirstFrame)
255     Вызывает SetTimeMarker(FirstFrame->StartTime + (double)SMALL_NUMBER, false)
259 Записывает в bPlaying значение bReverse ? true : !bPlaying
260 Записывает в bReverse значение false
261 Возвращает FReply::Handled()
```

<a id="sym-63285"></a>

## SGameplayInsightsTransportControls::OnClick_Backward

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.cpp, строка 264 · function

```
FReply SGameplayInsightsTransportControls::OnClick_Backward()
```

AST · строки 264–282

```
266 Объявляет — double CurrentTime = SharedData->GetTimingViewSession().GetTimeMarker();
267 Если (CurrentTime == std::numeric_limits<double>::infinity())
269   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(SharedData->GetAnalysisSession());
270   Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(SharedData->GetAnalysisSession());
272   Объявляет — const TraceServices::FFrame* LastFrame = FramesProvider.GetFrame(ETraceFrameType::TraceFrameType_Game, FramesProvider.GetFrameCount(TraceFrameType_Game) - 1);
273   Если (LastFrame)
275     Вызывает SetTimeMarker(LastFrame->StartTime + (double)SMALL_NUMBER, false)
279 Записывает в bPlaying значение !bReverse ? true : !bPlaying
280 Записывает в bReverse значение true
281 Возвращает FReply::Handled()
```

<a id="sym-63286"></a>

## SGameplayInsightsTransportControls::OnClick_ToggleLooping

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.cpp, строка 284 · function

```
FReply SGameplayInsightsTransportControls::OnClick_ToggleLooping()
```

AST · строки 284–288

```
286 Записывает в bLooping значение !bLooping
287 Возвращает FReply::Handled()
```

<a id="sym-63287"></a>

## SGameplayInsightsTransportControls::GetLooping

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.cpp, строка 290 · function

```
bool SGameplayInsightsTransportControls::GetLooping() const
```

AST · строки 290–293

```
292 Возвращает bLooping
```

<a id="sym-63288"></a>

## SGameplayInsightsTransportControls::GetPlaybackMode

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.cpp, строка 295 · function

```
EPlaybackMode::Type SGameplayInsightsTransportControls::GetPlaybackMode() const
```

AST · строки 295–303

```
297 Если (bPlaying)
299   Возвращает bReverse ? EPlaybackMode::PlayingReverse : EPlaybackMode::PlayingForward
302 Возвращает EPlaybackMode::Stopped
```

<a id="sym-63289"></a>

## SGameplayInsightsTransportControls::SetTimeMarker

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.cpp, строка 305 · function

```
void SGameplayInsightsTransportControls::SetTimeMarker(double InTime,bool bInScroll)
```

AST · строки 305–317

```
307 Записывает в bSettingMarker значение true
308 Если (bInScroll)
310   Вызывает SharedData->GetTimingViewSession().SetAndCenterOnTimeMarker(InTime)
312 Иначе
314   Вызывает SharedData->GetTimingViewSession().SetTimeMarker(InTime)
316 Записывает в bSettingMarker значение false
```

<a id="sym-63290"></a>

## SGameplayInsightsTransportControls::HandleTimeMarkerChanged

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.cpp, строка 319 · function

```
void SGameplayInsightsTransportControls::HandleTimeMarkerChanged(UE::Insights::Timing::ETimeChangedFlags InFlags,double InTimeMarker)
```

AST · строки 319–326

```
321 Если (!bSettingMarker)
324   Записывает в bPlaying значение false
```

<a id="sym-63291"></a>

## SGameplayInsightsTransportControls::HandleSelectionRangeChanged

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.cpp, строка 328 · function

```
void SGameplayInsightsTransportControls::HandleSelectionRangeChanged(UE::Insights::Timing::ETimeChangedFlags InFlags,double InStartTime,double InEndTime)
```

AST · строки 328–337

```
330 Если (InFlags != UE::Insights::Timing::ETimeChangedFlags::Interactive)
332   Записывает в bSelectionRangeValid значение InStartTime != std::numeric_limits<double>::infinity() && InEndTime != std::numeric_limits<double>::infinity() && InEndTime > InStartTime
334   Записывает в SelectionStartTime значение InStartTime
335   Записывает в SelectionEndTime значение InEndTime
```

<a id="sym-63292"></a>

## SGameplayInsightsTransportControls::SLATE_BEGIN_ARGS

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.h, строка 20 · function

```
SGameplayInsightsTransportControls::SLATE_BEGIN_ARGS(SGameplayInsightsTransportControls)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-63293"></a>

## SGameplayInsightsTransportControls::SLATE_END_ARGS

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.h, строка 22 · prototype

```
SGameplayInsightsTransportControls::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-63294"></a>

## SGameplayInsightsTransportControls::OnClick_Forward_Step

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.h, строка 27 · prototype

```
FReply SGameplayInsightsTransportControls::OnClick_Forward_Step()
```

[Разбор связанной реализации](symbols-0064.md#sym-63280)

<a id="sym-63295"></a>

## SGameplayInsightsTransportControls::OnClick_Forward_End

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.h, строка 29 · prototype

```
FReply SGameplayInsightsTransportControls::OnClick_Forward_End()
```

[Разбор связанной реализации](symbols-0064.md#sym-63281)

<a id="sym-63296"></a>

## SGameplayInsightsTransportControls::OnClick_Backward_Step

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.h, строка 31 · prototype

```
FReply SGameplayInsightsTransportControls::OnClick_Backward_Step()
```

[Разбор связанной реализации](symbols-0064.md#sym-63282)

<a id="sym-63297"></a>

## SGameplayInsightsTransportControls::OnClick_Backward_End

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.h, строка 33 · prototype

```
FReply SGameplayInsightsTransportControls::OnClick_Backward_End()
```

[Разбор связанной реализации](symbols-0064.md#sym-63283)

<a id="sym-63298"></a>

## SGameplayInsightsTransportControls::OnClick_Forward

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.h, строка 35 · prototype

```
FReply SGameplayInsightsTransportControls::OnClick_Forward()
```

[Разбор связанной реализации](symbols-0064.md#sym-63284)

<a id="sym-63299"></a>

## SGameplayInsightsTransportControls::OnClick_Backward

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.h, строка 37 · prototype

```
FReply SGameplayInsightsTransportControls::OnClick_Backward()
```

[Разбор связанной реализации](symbols-0064.md#sym-63285)

<a id="sym-63300"></a>

## SGameplayInsightsTransportControls::OnClick_ToggleLooping

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.h, строка 39 · prototype

```
FReply SGameplayInsightsTransportControls::OnClick_ToggleLooping()
```

[Разбор связанной реализации](symbols-0064.md#sym-63286)

<a id="sym-63301"></a>

## SGameplayInsightsTransportControls::GetLooping

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.h, строка 41 · prototype

```
bool SGameplayInsightsTransportControls::GetLooping() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63287)

<a id="sym-63302"></a>

## SGameplayInsightsTransportControls::GetPlaybackMode

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.h, строка 43 · prototype

```
EPlaybackMode::Type SGameplayInsightsTransportControls::GetPlaybackMode() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63288)

<a id="sym-63303"></a>

## SGameplayInsightsTransportControls::SetTimeMarker

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.h, строка 45 · prototype

```
void SGameplayInsightsTransportControls::SetTimeMarker(double InTime,bool bInScroll)
```

[Разбор связанной реализации](symbols-0064.md#sym-63289)

<a id="sym-63304"></a>

## SGameplayInsightsTransportControls::HandleTimeMarkerChanged

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.h, строка 47 · prototype

```
void SGameplayInsightsTransportControls::HandleTimeMarkerChanged(UE::Insights::Timing::ETimeChangedFlags InFlags,double InTimeMarker)
```

[Разбор связанной реализации](symbols-0064.md#sym-63290)

<a id="sym-63305"></a>

## SGameplayInsightsTransportControls::HandleSelectionRangeChanged

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayInsightsTransportControls.h, строка 49 · prototype

```
void SGameplayInsightsTransportControls::HandleSelectionRangeChanged(UE::Insights::Timing::ETimeChangedFlags InFlags,double InStartTime,double InEndTime)
```

[Разбор связанной реализации](symbols-0064.md#sym-63291)

<a id="sym-63306"></a>

## FGameplayTrackTreeEntry::FGameplayTrackTreeEntry

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 28 · function

```
FGameplayTrackTreeEntry::FGameplayTrackTreeEntry(TSharedRef<FBaseTimingTrack> InTimingTrack)
```

AST · строки 28–33

```
29 Инициализирует — : WeakTimingTrack(InTimingTrack) , FilterState(EGameplayTrackFilterState::Hidden) , bIsAnyChildVisible(false) , bAreAllChildrenVisible(false)
33 Пустое тело функции.
```

<a id="sym-63307"></a>

## FGameplayTrackTreeEntry::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 35 · function

```
FText FGameplayTrackTreeEntry::GetName() const
```

AST · строки 35–46

```
37 Объявляет — FText Name;
39 Объявляет — TSharedPtr<FBaseTimingTrack> TimingTrack = WeakTimingTrack.Pin();
40 Если (TimingTrack.IsValid())
42   Записывает в Name значение FText::FromString(TimingTrack->GetName())
45 Возвращает Name
```

<a id="sym-63308"></a>

## FGameplayTrackTreeEntry::GetCheckBoxState

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 48 · function

```
ECheckBoxState FGameplayTrackTreeEntry::GetCheckBoxState() const
```

AST · строки 48–60

```
50 Если (IsVisible())
52   Возвращает ECheckBoxState::Checked
54 Иначе
54   Если (bIsAnyChildVisible)
56     Возвращает ECheckBoxState::Undetermined
59 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-63309"></a>

## FGameplayTrackTreeEntry::IsVisible

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 62 · function

```
bool FGameplayTrackTreeEntry::IsVisible() const
```

AST · строки 62–71

```
64 Объявляет — TSharedPtr<FBaseTimingTrack> TimingTrack = WeakTimingTrack.Pin();
65 Если (TimingTrack.IsValid())
67   Возвращает TimingTrack->IsVisible()
70 Возвращает false
```

<a id="sym-63310"></a>

## FGameplayTrackTreeEntry::SetVisibilityFlag

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 73 · function

```
void FGameplayTrackTreeEntry::SetVisibilityFlag(bool bInIsVisible)
```

AST · строки 73–85

```
75 Объявляет — TSharedPtr<FBaseTimingTrack> TimingTrack = WeakTimingTrack.Pin();
76 Если (TimingTrack.IsValid())
78   Вызывает TimingTrack->SetVisibilityFlag(bInIsVisible)
81 Перебор — for(const TSharedRef<FGameplayTrackTreeEntry>& Child : Children)
83   Вызывает Child->SetVisibilityFlag(bInIsVisible)
```

<a id="sym-63311"></a>

## FGameplayTrackTreeEntry::CacheVisibility

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 87 · function

```
void FGameplayTrackTreeEntry::CacheVisibility()
```

Передаёт управление CacheVisibility_Helper с аргументами bIsAnyChildVisible, bAreAllChildrenVisible. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает CacheVisibility_Helper(bIsAnyChildVisible, bAreAllChildrenVisible)
```

<a id="sym-63312"></a>

## FGameplayTrackTreeEntry::CacheVisibility_Helper

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 94 · function

```
void FGameplayTrackTreeEntry::CacheVisibility_Helper(bool & bOutAnyChildVisible,bool & bOutAllChildrenVisible)
```

AST · строки 94–109

```
96 Записывает в bIsAnyChildVisible значение false
97 Записывает в bAreAllChildrenVisible значение Children.Num() > 0
99 Перебор — for(const TSharedRef<FGameplayTrackTreeEntry>& Child : Children)
101   Обновляет bIsAnyChildVisible операцией |= с Child->IsVisible()
102   Обновляет bAreAllChildrenVisible операцией &= с Child->IsVisible()
104   Вызывает Child->CacheVisibility_Helper(Child->bIsAnyChildVisible, Child->bAreAllChildrenVisible)
106   Обновляет bOutAnyChildVisible операцией |= с Child->bIsAnyChildVisible
107   Обновляет bOutAllChildrenVisible операцией &= с Child->bAreAllChildrenVisible
```

<a id="sym-63313"></a>

## SGameplayTrackTreeEntry::SLATE_BEGIN_ARGS

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 124 · function

```
SGameplayTrackTreeEntry::SLATE_BEGIN_ARGS(SGameplayTrackTreeEntry)
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-63314"></a>

## SGameplayTrackTreeEntry::SLATE_ARGUMENT

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 126 · function

```
SGameplayTrackTreeEntry::SLATE_ARGUMENT(TSharedPtr<FGameplayTrackTreeEntry>,TreeEntry)
```

Границы Ctags · строки 126–167

```
134 Записывает в WeakTreeEntry значение InArgs._TreeEntry
135 Записывает в SearchText значение InArgs._SearchText
136 Записывает в Tree значение InTree
138 Операция — ChildSlot [ SNew(SCheckBox) .IsChecked_Lambda([this]() { TSharedPtr<FGameplayTrackTreeEntry> TreeEntry = WeakTreeEntry.Pin(); if(TreeEntry.IsValid()) { return TreeEntry->GetCheckBoxState(); } return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InCheckBoxState) { TSharedPtr<FGameplayTrackTreeEntry> TreeEntry = WeakTreeEntry.Pin(); if(TreeEntry.IsValid()) { TreeEntry->SetVisibilityFlag(InCheckBoxState == ECheckBoxState::Checked); Tree.Pin()->CacheVisibility(); } }) .Content() [ SNew(STextBlock) .Text(InArgs._TreeEntry->GetName()) .HighlightText(SearchText) ] ]
```

<a id="sym-63315"></a>

## SGameplayTrackTreeEntry::SLATE_ARGUMENT::__anon6f5f69f80102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 142 · function

```
SGameplayTrackTreeEntry::SLATE_ARGUMENT::__anon6f5f69f80102()
```

Лямбда AST · строки 142–149

```
141 Захват лямбды — [this]
143 Объявляет — TSharedPtr<FGameplayTrackTreeEntry> TreeEntry = WeakTreeEntry.Pin();
144 Если (TreeEntry.IsValid())
146   Возвращает TreeEntry->GetCheckBoxState()
148 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-63316"></a>

## SGameplayTrackTreeEntry::SLATE_ARGUMENT::__anon6f5f69f80202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 151 · function

```
SGameplayTrackTreeEntry::SLATE_ARGUMENT::__anon6f5f69f80202(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 151–159

```
150 Захват лямбды — [this]
152 Объявляет — TSharedPtr<FGameplayTrackTreeEntry> TreeEntry = WeakTreeEntry.Pin();
153 Если (TreeEntry.IsValid())
155   Вызывает TreeEntry->SetVisibilityFlag(InCheckBoxState == ECheckBoxState::Checked)
157   Вызывает Tree.Pin()->CacheVisibility()
```

<a id="sym-63317"></a>

## SGameplayTrackTree::Construct

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 179 · function

```
void SGameplayTrackTree::Construct(const FArguments & InArgs,FGameplaySharedData & InSharedData)
```

AST · строки 179–260

```
181 Записывает в SharedData значение &InSharedData
183 Вызывает InSharedData.OnTracksChanged().AddSP(this, &SGameplayTrackTree::HandleTracksChanged)
185 Записывает в TreeView значение SNew(STreeView<TSharedRef<FGameplayTrackTreeEntry>>) .SelectionMode(ESelectionMode::None) .TreeItemsSource(&FilteredTracks) .OnGenerateRow(this, &SGameplayTrackTree::OnGenerateRow) .OnGetChildren(this, &SGameplayTrackTree::OnGetChildren)
191 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ // Checkbox for bulk operations SNew(SCheckBox) .IsChecked_Lambda([this]() { int32 NumVisible = 0; for (TSharedRef<FGameplayTrackTreeEntry> Track : FilteredTracks) { if (Track->IsVisible()) { NumVisible++; } } if (NumVisible == 0) { return ECheckBoxState::Unchecked; } else if (NumVisible == FilteredTracks.Num()) { return ECheckBoxState::Checked; } return ECheckBoxState::Undetermined; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InCheckBoxState) { const bool bVisible = InCheckBoxState != ECheckBoxState::Unchecked; for (TSharedRef<FGameplayTrackTreeEntry> Track : FilteredTracks) { Track->SetVisibilityFlag(bVisible); } CacheVisibility(); }) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ // Search box allows for filtering SAssignNew(SearchBox, SSearchBox) .OnTextChanged_Lambda([this](const FText& InText){ SearchText = InText; RefreshFilter(); }) ] ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBorder, TreeView.ToSharedRef()) [ TreeView.ToSharedRef() ] ] ]
256 Вызывает FSlateApplication::Get().SetKeyboardFocus(SearchBox)
257 Вызывает FSlateApplication::Get().SetUserFocus(0, SearchBox)
259 Вызывает RefreshFilter()
```

<a id="sym-63318"></a>

## SGameplayTrackTree::Construct::__anon6f5f69f80302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 205 · function

```
SGameplayTrackTree::Construct::__anon6f5f69f80302()
```

Лямбда AST · строки 205–225

```
204 Захват лямбды — [this]
206 Объявляет — int32 NumVisible = 0;
207 Перебор — for (TSharedRef<FGameplayTrackTreeEntry> Track : FilteredTracks)
209   Если (Track->IsVisible())
211     Операция — NumVisible++
215 Если (NumVisible == 0)
217   Возвращает ECheckBoxState::Unchecked
219 Иначе
219   Если (NumVisible == FilteredTracks.Num())
221     Возвращает ECheckBoxState::Checked
224 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-63319"></a>

## SGameplayTrackTree::Construct::__anon6f5f69f80402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 227 · function

```
SGameplayTrackTree::Construct::__anon6f5f69f80402(ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 227–235

```
226 Захват лямбды — [this]
228 Объявляет — const bool bVisible = InCheckBoxState != ECheckBoxState::Unchecked;
229 Перебор — for (TSharedRef<FGameplayTrackTreeEntry> Track : FilteredTracks)
231   Вызывает Track->SetVisibilityFlag(bVisible)
234 Вызывает CacheVisibility()
```

<a id="sym-63320"></a>

## SGameplayTrackTree::Construct::__anon6f5f69f80502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 242 · function

```
SGameplayTrackTree::Construct::__anon6f5f69f80502(const FText& InText)
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — [this]
242 Записывает в SearchText значение InText
242 Вызывает RefreshFilter()
```

<a id="sym-63321"></a>

## SGameplayTrackTree::HandleTracksChanged

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 262 · function

```
void SGameplayTrackTree::HandleTracksChanged()
```

Передаёт управление RefreshFilter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает RefreshFilter()
```

<a id="sym-63322"></a>

## SGameplayTrackTree::OnGenerateRow

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 267 · function

```
TSharedRef<ITableRow> SGameplayTrackTree::OnGenerateRow(TSharedRef<FGameplayTrackTreeEntry> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 267–277

```
269 Возвращает SNew(STableRow<TSharedRef<FGameplayTrackTreeEntry>>, InOwnerTable) .ToolTipText(InItem->GetName()) [ SNew(SGameplayTrackTreeEntry, SharedThis(this)) .TreeEntry(InItem) .SearchText_Lambda([this](){ return SearchText; }) ]
```

<a id="sym-63323"></a>

## SGameplayTrackTree::OnGenerateRow::__anon6f5f69f80602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 275 · function

```
SGameplayTrackTree::OnGenerateRow::__anon6f5f69f80602()
```

Лямбда AST · строки 275–275

```
275 Захват лямбды — [this]
275 Возвращает SearchText
```

<a id="sym-63324"></a>

## SGameplayTrackTree::OnGetChildren

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 279 · function

```
void SGameplayTrackTree::OnGetChildren(TSharedRef<FGameplayTrackTreeEntry> InItem,TArray<TSharedRef<FGameplayTrackTreeEntry>> & OutChildren)
```

AST · строки 279–288

```
281 Перебор — for(const TSharedRef<FGameplayTrackTreeEntry>& ChildItem : InItem->Children)
283   Если (ChildItem->FilterState != EGameplayTrackFilterState::Hidden)
285     Вызывает OutChildren.Add(ChildItem)
```

<a id="sym-63325"></a>

## SGameplayTrackTree::RefreshFilter_Helper

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 290 · function

```
EGameplayTrackFilterState SGameplayTrackTree::RefreshFilter_Helper(const TSharedRef<FGameplayTrackTreeEntry> & InTreeEntry)
```

AST · строки 290–340

```
292 Объявляет — TSharedPtr<FObjectEventsTrack> ObjectEventsTrack;
293 Объявляет — TSharedPtr<FBaseTimingTrack> TimingTrack = InTreeEntry->WeakTimingTrack.Pin();
294 Если (TimingTrack.IsValid())
296   Если (TimingTrack->Is<FObjectEventsTrack>())
298     Записывает в ObjectEventsTrack значение StaticCastSharedPtr<FObjectEventsTrack>(TimingTrack)
302 Если (ObjectEventsTrack.IsValid() && ObjectEventsTrack->GetGameplayTrack().GetChildTracks().Num() > 0)
304   Записывает в InTreeEntry->FilterState значение EGameplayTrackFilterState::Hidden
306   Перебор — for(FGameplayTrack* ChildTrack : ObjectEventsTrack->GetGameplayTrack().GetChildTracks())
308     Объявляет — TSharedRef<FGameplayTrackTreeEntry> NewTreeEntry = MakeShared<FGameplayTrackTreeEntry>(ChildTrack->GetTimingTrack());
309     Вызывает InTreeEntry->Children.Add(NewTreeEntry)
311     Вызывает TreeView->SetItemExpansion(NewTreeEntry, true)
313     Объявляет — EGameplayTrackFilterState ChildFilterState = RefreshFilter_Helper(NewTreeEntry);
314     Записывает в InTreeEntry->FilterState значение FMath::Max(ChildFilterState, InTreeEntry->FilterState)
318 Если (InTreeEntry->FilterState == EGameplayTrackFilterState::Hidden)
320   Если (SearchText.IsEmpty())
322     Записывает в InTreeEntry->FilterState значение EGameplayTrackFilterState::Visible
324   Иначе
324     Если (InTreeEntry->GetName().ToString().Contains(SearchText.ToString()))
326       Записывает в InTreeEntry->FilterState значение EGameplayTrackFilterState::Highlighted
328     Иначе
330       Записывает в InTreeEntry->FilterState значение EGameplayTrackFilterState::Hidden
334 Если (InTreeEntry->FilterState == EGameplayTrackFilterState::Highlighted)
336   Вызывает TreeView->SetItemExpansion(InTreeEntry, true)
339 Возвращает InTreeEntry->FilterState
```

<a id="sym-63326"></a>

## SGameplayTrackTree::RefreshFilter

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 342 · function

```
void SGameplayTrackTree::RefreshFilter()
```

AST · строки 342–362

```
344 Вызывает FilteredTracks.Reset()
345 Вызывает RootEntries.Reset()
347 Перебор — for(const TSharedRef<FBaseTimingTrack>& RootTrack : SharedData->GetRootTracks())
349   Объявляет — TSharedRef<FGameplayTrackTreeEntry> NewTreeEntry = MakeShared<FGameplayTrackTreeEntry>(RootTrack);
350   Вызывает RootEntries.Add(NewTreeEntry)
351   Объявляет — EGameplayTrackFilterState FilterState = RefreshFilter_Helper(NewTreeEntry);
352   Если (FilterState != EGameplayTrackFilterState::Hidden)
354     Вызывает FilteredTracks.Add(NewTreeEntry)
355     Вызывает TreeView->SetItemExpansion(NewTreeEntry, true)
359 Вызывает CacheVisibility()
361 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-63327"></a>

## SGameplayTrackTree::CacheVisibility

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.cpp, строка 364 · function

```
void SGameplayTrackTree::CacheVisibility()
```

AST · строки 364–370

```
366 Перебор — for(const TSharedRef<FGameplayTrackTreeEntry>& RootEntry : RootEntries)
368   Вызывает RootEntry->CacheVisibility()
```

<a id="sym-63328"></a>

## SGameplayTrackTree::SLATE_BEGIN_ARGS

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.h, строка 19 · function

```
SGameplayTrackTree::SLATE_BEGIN_ARGS(SGameplayTrackTree)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-63329"></a>

## SGameplayTrackTree::SLATE_END_ARGS

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.h, строка 21 · prototype

```
SGameplayTrackTree::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-63330"></a>

## SGameplayTrackTree::CacheVisibility

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.h, строка 25 · prototype

```
void SGameplayTrackTree::CacheVisibility()
```

[Разбор связанной реализации](symbols-0064.md#sym-63327)

<a id="sym-63331"></a>

## SGameplayTrackTree::OnGenerateRow

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.h, строка 29 · prototype

```
TSharedRef<ITableRow> SGameplayTrackTree::OnGenerateRow(TSharedRef<FGameplayTrackTreeEntry> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0064.md#sym-63322)

Комментарий исходника

```
Generate a row for the tree
```

<a id="sym-63332"></a>

## SGameplayTrackTree::OnGetChildren

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.h, строка 32 · prototype

```
void SGameplayTrackTree::OnGetChildren(TSharedRef<FGameplayTrackTreeEntry> InItem,TArray<TSharedRef<FGameplayTrackTreeEntry>> & OutChildren)
```

[Разбор связанной реализации](symbols-0064.md#sym-63324)

Комментарий исходника

```
Get the children of an item
```

<a id="sym-63333"></a>

## SGameplayTrackTree::RefreshFilter

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.h, строка 35 · prototype

```
void SGameplayTrackTree::RefreshFilter()
```

[Разбор связанной реализации](symbols-0064.md#sym-63326)

Комментарий исходника

```
Refresh the tree as the filter has changed
```

<a id="sym-63334"></a>

## SGameplayTrackTree::RefreshFilter_Helper

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.h, строка 38 · prototype

```
EGameplayTrackFilterState SGameplayTrackTree::RefreshFilter_Helper(const TSharedRef<FGameplayTrackTreeEntry> & InTreeEntry)
```

[Разбор связанной реализации](symbols-0064.md#sym-63325)

Комментарий исходника

```
Recursive helper to filter tree
```

<a id="sym-63335"></a>

## SGameplayTrackTree::HandleTracksChanged

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SGameplayTrackTree.h, строка 41 · prototype

```
void SGameplayTrackTree::HandleTracksChanged()
```

[Разбор связанной реализации](symbols-0064.md#sym-63321)

Комментарий исходника

```
Handle the tracks changing under us
```

<a id="sym-63336"></a>

## SInertializationDetailsView::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SInertializationDetailsView.cpp, строка 19 · function

```
void SInertializationDetailsView::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

AST · строки 19–108

```
21 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
23 Объявляет — TSortedMap<TTuple<int32, uint64>, FInertializationDetailsNodeItem, TInlineAllocator<8>> NodeMap;
25 Если (AnimationProvider)
27   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
31   Вызывает AnimationProvider->ReadAnimNodesTimeline(ObjectId, [this, &NodeMap, &AnimationProvider, &InFrame](const FAnimationProvider::AnimNodesTimeline& InTimeline) { InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, &NodeMap, &AnimationProvider, &InFrame](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeMessage& InMessage) { if (InStartTime >= InFrame.StartTime && InEndTime <= InFrame.EndTime) { if (bFilterSet && InMessage.NodeId != NodeIdFilter) { return TraceServices::EEventEnumerate::Continue; } for (const TCHAR* InertializationNodeType : { TEXT("AnimNode_DeadBlending"), TEXT("AnimNode_Inertialization") }) { if (FCString::Strcmp(InertializationNodeType, InMessage.NodeTypeName) == 0) { NodeMap.FindOrAdd({ InMessage.NodeId, InMessage.AnimInstanceId }); break; } } } return TraceServices::EEventEnumerate::Continue; }); })
57   Вызывает AnimationProvider->ReadAnimNodeValuesTimeline(ObjectId, [this, &NodeMap, &AnimationProvider, &InFrame](const FAnimationProvider::AnimNodeValuesTimeline& InTimeline) { InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, &NodeMap, &AnimationProvider, &InFrame](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeValueMessage& InMessage) { if (InStartTime >= InFrame.StartTime && InEndTime <= InFrame.EndTime) { if (FInertializationDetailsNodeItem* NodeItem = NodeMap.Find({ InMessage.NodeId, InMessage.AnimInstanceId })) { NodeItem->PropertyNames.Add(InMessage.Key); NodeItem->PropertyValues.Add(InMessage.Value); } } return TraceServices::EEventEnumerate::Continue; }); })
76 Перебор — for (TPair<TTuple<int32, uint64>, FInertializationDetailsNodeItem>& NodePair : NodeMap)
78   Объявляет — bool bInertializationActive = false;
80   Объявляет — const int32 PropertyNum = NodePair.Value.PropertyNames.Num();
84   Цикл — for (int32 PropertyIdx = 0; PropertyIdx < PropertyNum; PropertyIdx++)
86     Если (FCString::Strcmp(NodePair.Value.PropertyNames[PropertyIdx], TEXT("State")) == 0 && FCString::Strcmp(NodePair.Value.PropertyValues[PropertyIdx].String.Value, TEXT("EInertializationState::Active")) == 0)
89       Записывает в bInertializationActive значение true
95   Если (bInertializationActive)
97     Объявляет — TSharedRef<FVariantTreeNode> Header = OutVariants.Add_GetRef( FVariantTreeNode::MakeAnimNode(LOCTEXT("InertializationNode", "Inertialization Node"), NodePair.Key.Get<0>(), NodePair.Key.Get<1>()));
100     Цикл — for (int32 PropertyIdx = 0; PropertyIdx < PropertyNum; PropertyIdx++)
102       Вызывает Header->AddChild(MakeShared<FVariantTreeNode>( FText::FromString(NodePair.Value.PropertyNames[PropertyIdx]), NodePair.Value.PropertyValues[PropertyIdx], 0, INDEX_NONE))
```

<a id="sym-63337"></a>

## SInertializationDetailsView::GetVariantsAtFrame::__anonda65871a0102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SInertializationDetailsView.cpp, строка 32 · function

```
SInertializationDetailsView::GetVariantsAtFrame::__anonda65871a0102(const FAnimationProvider::AnimNodesTimeline& InTimeline)
```

Лямбда AST · строки 32–54

```
31 Захват лямбды — [this, &NodeMap, &AnimationProvider, &InFrame]
33 Вызывает InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, &NodeMap, &AnimationProvider, &InFrame](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeMessage& InMessage) { if (InStartTime >= InFrame.StartTime && InEndTime <= InFrame.EndTime) { if (bFilterSet && InMessage.NodeId != NodeIdFilter) { return TraceServices::EEventEnumerate::Continue; } for (const TCHAR* InertializationNodeType : { TEXT("AnimNode_DeadBlending"), TEXT("AnimNode_Inertialization") }) { if (FCString::Strcmp(InertializationNodeType, InMessage.NodeTypeName) == 0) { NodeMap.FindOrAdd({ InMessage.NodeId, InMessage.AnimInstanceId }); break; } } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-63338"></a>

## SInertializationDetailsView::GetVariantsAtFrame::__anonda65871a0102::__anonda65871a0202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SInertializationDetailsView.cpp, строка 34 · function

```
SInertializationDetailsView::GetVariantsAtFrame::__anonda65871a0102::__anonda65871a0202(double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeMessage& InMessage)
```

Лямбда AST · строки 34–53

```
33 Захват лямбды — [this, &NodeMap, &AnimationProvider, &InFrame]
35 Если (InStartTime >= InFrame.StartTime && InEndTime <= InFrame.EndTime)
37   Если (bFilterSet && InMessage.NodeId != NodeIdFilter)
39     Возвращает TraceServices::EEventEnumerate::Continue
42   Перебор — for (const TCHAR* InertializationNodeType : { TEXT("AnimNode_DeadBlending"), TEXT("AnimNode_Inertialization") })
44     Если (FCString::Strcmp(InertializationNodeType, InMessage.NodeTypeName) == 0)
46       Вызывает NodeMap.FindOrAdd({ InMessage.NodeId, InMessage.AnimInstanceId })
47       Выходит из ближайшего цикла или switch — break;
52 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-63339"></a>

## SInertializationDetailsView::GetVariantsAtFrame::__anonda65871a0302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SInertializationDetailsView.cpp, строка 58 · function

```
SInertializationDetailsView::GetVariantsAtFrame::__anonda65871a0302(const FAnimationProvider::AnimNodeValuesTimeline& InTimeline)
```

Лямбда AST · строки 58–71

```
57 Захват лямбды — [this, &NodeMap, &AnimationProvider, &InFrame]
59 Вызывает InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, &NodeMap, &AnimationProvider, &InFrame](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeValueMessage& InMessage) { if (InStartTime >= InFrame.StartTime && InEndTime <= InFrame.EndTime) { if (FInertializationDetailsNodeItem* NodeItem = NodeMap.Find({ InMessage.NodeId, InMessage.AnimInstanceId })) { NodeItem->PropertyNames.Add(InMessage.Key); NodeItem->PropertyValues.Add(InMessage.Value); } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-63340"></a>

## SInertializationDetailsView::GetVariantsAtFrame::__anonda65871a0302::__anonda65871a0402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SInertializationDetailsView.cpp, строка 60 · function

```
SInertializationDetailsView::GetVariantsAtFrame::__anonda65871a0302::__anonda65871a0402(double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeValueMessage& InMessage)
```

Лямбда AST · строки 60–70

```
59 Захват лямбды — [this, &NodeMap, &AnimationProvider, &InFrame]
61 Если (InStartTime >= InFrame.StartTime && InEndTime <= InFrame.EndTime)
63   Если (FInertializationDetailsNodeItem* NodeItem = NodeMap.Find({ InMessage.NodeId, InMessage.AnimInstanceId }))
65     Вызывает NodeItem->PropertyNames.Add(InMessage.Key)
66     Вызывает NodeItem->PropertyValues.Add(InMessage.Value)
69 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-63341"></a>

## SInertializationDetailsView::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SInertializationDetailsView.cpp, строка 112 · function

```
FName SInertializationDetailsView::GetName() const
```

AST · строки 112–115

```
114 Возвращает InertializationDetailsName
```

<a id="sym-63342"></a>

## SInertializationDetailsView::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SInertializationDetailsView.h, строка 13 · prototype

```
void SInertializationDetailsView::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63336)

<a id="sym-63343"></a>

## SInertializationDetailsView::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SInertializationDetailsView.h, строка 14 · prototype

```
FName SInertializationDetailsView::GetName() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63341)

<a id="sym-63344"></a>

## SInertializationDetailsView::SetFilter

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SInertializationDetailsView.h, строка 16 · function

```
void SInertializationDetailsView::SetFilter(uint32 InNodeIdFilter)
```

AST · строки 16–20

```
18 Записывает в NodeIdFilter значение InNodeIdFilter
19 Записывает в bFilterSet значение true
```

<a id="sym-63345"></a>

## SInertializationDetailsView::ClearFilter

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SInertializationDetailsView.h, строка 22 · function

```
void SInertializationDetailsView::ClearFilter()
```

Выполняет присваивание bFilterSet из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в bFilterSet значение false
```

<a id="sym-63346"></a>

## SMontageView::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SMontageView.cpp, строка 19 · function

```
void SMontageView::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

AST · строки 19–56

```
21 Объявляет — const FGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
22 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
24 Если (AnimationProvider && GameplayProvider)
26   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
27   Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
29   Вызывает AnimationProvider->ReadMontageTimeline(ObjectId, [this, &InFrame, &AnimationProvider, &GameplayProvider, &OutVariants](const FAnimationProvider::AnimMontageTimeline& InTimeline) { InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, &AnimationProvider, &GameplayProvider, &OutVariants, &InFrame](double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage) { if(InStartTime >= InFrame.StartTime && InEndTime <= InFrame.EndTime) { if (!bAssetFilterSet || InMessage.MontageId == AssetIdFilter) { const FObjectInfo& MontageInfo = GameplayProvider->GetObjectInfo(InMessage.MontageId); TSharedRef<FVariantTreeNode> MontageHeader = OutVariants.Add_GetRef(FVariantTreeNode::MakeObject(FText::FromString(MontageInfo.Name), InMessage.MontageId, InMessage.MontageId, InMessage.Position)); MontageHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventWeight", "Weight"), InMessage.Weight)); MontageHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventDesiredWeight", "Desired Weight"), InMessage.DesiredWeight)); MontageHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventPosition", "Position"), InMessage.Position)); const TCHAR* CurrentSectionName = AnimationProvider->GetName(InMessage.CurrentSectionNameId); MontageHeader->AddChild(FVariantTreeNode::MakeString(LOCTEXT("CurrentSectionName", "Current Section"), CurrentSectionName)); const TCHAR* NextSectionName = AnimationProvider->GetName(InMessage.NextSectionNameId); MontageHeader->AddChild(FVariantTreeNode::MakeString(LOCTEXT("NextSectionName", "Next Section"), NextSectionName)); } } return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-63347"></a>

## SMontageView::GetVariantsAtFrame::__anona8fa00e90102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SMontageView.cpp, строка 30 · function

```
SMontageView::GetVariantsAtFrame::__anona8fa00e90102(const FAnimationProvider::AnimMontageTimeline& InTimeline)
```

Лямбда AST · строки 30–53

```
29 Захват лямбды — [this, &InFrame, &AnimationProvider, &GameplayProvider, &OutVariants]
31 Вызывает InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, &AnimationProvider, &GameplayProvider, &OutVariants, &InFrame](double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage) { if(InStartTime >= InFrame.StartTime && InEndTime <= InFrame.EndTime) { if (!bAssetFilterSet || InMessage.MontageId == AssetIdFilter) { const FObjectInfo& MontageInfo = GameplayProvider->GetObjectInfo(InMessage.MontageId); TSharedRef<FVariantTreeNode> MontageHeader = OutVariants.Add_GetRef(FVariantTreeNode::MakeObject(FText::FromString(MontageInfo.Name), InMessage.MontageId, InMessage.MontageId, InMessage.Position)); MontageHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventWeight", "Weight"), InMessage.Weight)); MontageHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventDesiredWeight", "Desired Weight"), InMessage.DesiredWeight)); MontageHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventPosition", "Position"), InMessage.Position)); const TCHAR* CurrentSectionName = AnimationProvider->GetName(InMessage.CurrentSectionNameId); MontageHeader->AddChild(FVariantTreeNode::MakeString(LOCTEXT("CurrentSectionName", "Current Section"), CurrentSectionName)); const TCHAR* NextSectionName = AnimationProvider->GetName(InMessage.NextSectionNameId); MontageHeader->AddChild(FVariantTreeNode::MakeString(LOCTEXT("NextSectionName", "Next Section"), NextSectionName)); } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-63348"></a>

## SMontageView::GetVariantsAtFrame::__anona8fa00e90102::__anona8fa00e90202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SMontageView.cpp, строка 32 · function

```
SMontageView::GetVariantsAtFrame::__anona8fa00e90102::__anona8fa00e90202(double InStartTime, double InEndTime, uint32 InDepth, const FAnimMontageMessage& InMessage)
```

Лямбда AST · строки 32–52

```
31 Захват лямбды — [this, &AnimationProvider, &GameplayProvider, &OutVariants, &InFrame]
33 Если (InStartTime >= InFrame.StartTime && InEndTime <= InFrame.EndTime)
35   Если (!bAssetFilterSet || InMessage.MontageId == AssetIdFilter)
37     Объявляет — const FObjectInfo& MontageInfo = GameplayProvider->GetObjectInfo(InMessage.MontageId);
39     Объявляет — TSharedRef<FVariantTreeNode> MontageHeader = OutVariants.Add_GetRef(FVariantTreeNode::MakeObject(FText::FromString(MontageInfo.Name), InMessage.MontageId, InMessage.MontageId, InMessage.Position));
41     Вызывает MontageHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventWeight", "Weight"), InMessage.Weight))
42     Вызывает MontageHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventDesiredWeight", "Desired Weight"), InMessage.DesiredWeight))
43     Вызывает MontageHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventPosition", "Position"), InMessage.Position))
45     Объявляет — const TCHAR* CurrentSectionName = AnimationProvider->GetName(InMessage.CurrentSectionNameId);
46     Вызывает MontageHeader->AddChild(FVariantTreeNode::MakeString(LOCTEXT("CurrentSectionName", "Current Section"), CurrentSectionName))
47     Объявляет — const TCHAR* NextSectionName = AnimationProvider->GetName(InMessage.NextSectionNameId);
48     Вызывает MontageHeader->AddChild(FVariantTreeNode::MakeString(LOCTEXT("NextSectionName", "Next Section"), NextSectionName))
51 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-63349"></a>

## SMontageView::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SMontageView.cpp, строка 61 · function

```
FName SMontageView::GetName() const
```

AST · строки 61–64

```
63 Возвращает MontageName
```

<a id="sym-63350"></a>

## SMontageView::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SMontageView.h, строка 13 · prototype

```
void SMontageView::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63346)

<a id="sym-63351"></a>

## SMontageView::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SMontageView.h, строка 14 · prototype

```
FName SMontageView::GetName() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63349)

<a id="sym-63352"></a>

## SMontageView::SetAssetFilter

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SMontageView.h, строка 16 · function

```
void SMontageView::SetAssetFilter(uint64 InAssetIdFilter)
```

AST · строки 16–20

```
18 Записывает в AssetIdFilter значение InAssetIdFilter
19 Записывает в bAssetFilterSet значение true
```

<a id="sym-63353"></a>

## SMontageView::ClearAssetFilter

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SMontageView.h, строка 22 · function

```
void SMontageView::ClearAssetFilter()
```

Выполняет присваивание bAssetFilterSet из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в bAssetFilterSet значение false
```

<a id="sym-63354"></a>

## GetNotifyType

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SNotifiesView.cpp, строка 19 · function

```
const TCHAR * GetNotifyType(EAnimNotifyMessageType InType,bool bInForEvent)
```

AST · строки 19–62

```
21 Выбор ветви — switch (InType)
23   Ветка EAnimNotifyMessageType::Begin
24   Ветка EAnimNotifyMessageType::End
25   Ветка EAnimNotifyMessageType::Tick
27     Объявляет — static FText StateType = LOCTEXT("AnimNotifyState", "Anim Notify State");
28     Объявляет — static FText BeginType = LOCTEXT("AnimNotifyStateBegin", "Anim Notify State (Begin)");
29     Объявляет — static FText EndType = LOCTEXT("AnimNotifyStateEnd", "Anim Notify State (End)");
30     Объявляет — static FText TickType = LOCTEXT("AnimNotifyStateTick", "Anim Notify State (Tick)");
31     Если (bInForEvent)
33       Выбор ветви — switch (InType)
35         Ветка EAnimNotifyMessageType::Begin
36           Возвращает *BeginType.ToString()
37         Ветка EAnimNotifyMessageType::End
38           Возвращает *EndType.ToString()
39         Ветка EAnimNotifyMessageType::Tick
40           Возвращает *TickType.ToString()
43     Иначе
45       Возвращает *StateType.ToString()
48   Ветка EAnimNotifyMessageType::Event
50     Объявляет — static FText Type = LOCTEXT("AnimNotify", "Anim Notify");
51     Возвращает *Type.ToString()
53   Ветка EAnimNotifyMessageType::SyncMarker
55     Объявляет — static FText Type = LOCTEXT("SyncMarker", "Sync Marker");
56     Возвращает *Type.ToString()
60 Объявляет — static FText UnknownType = LOCTEXT("UnknownType", "Unknown");
61 Возвращает *UnknownType.ToString()
```

<a id="sym-63355"></a>

## SNotifiesView::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SNotifiesView.cpp, строка 64 · function

```
void SNotifiesView::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

AST · строки 64–113

```
66 Объявляет — TSharedRef<FVariantTreeNode> Header = OutVariants.Add_GetRef(FVariantTreeNode::MakeHeader(LOCTEXT("AnimNotifiesHeader", "Notifies and Sync Markers"), 0));
68 Объявляет — const FGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
69 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
71 Если (GameplayProvider && AnimationProvider)
73   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
74   Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
75   Объявляет — bool bForEvent = true;
76   Объявляет — auto ProcessEvent = [this, &AnimationProvider, &GameplayProvider, &Header, &bForEvent](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage) { if (bFilterIsSet && InMessage.NameId != FilterNotifyNameId) { return TraceServices::EEventEnumerate::Continue; } const TCHAR* Name = AnimationProvider->GetName(InMessage.NameId); TSharedRef<FVariantTreeNode> NotifyHeader = Header->AddChild(FVariantTreeNode::MakeHeader(FText::FromString(Name), InMessage.NameId)); NotifyHeader->AddChild(FVariantTreeNode::MakeString(LOCTEXT("EventType", "Type"), GetNotifyType(InMessage.NotifyEventType, bForEvent))); NotifyHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventDuration", "Duration"), InEndTime - InStartTime)); NotifyHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventTime", "Time"), InStartTime)); if(InMessage.NotifyEventType != EAnimNotifyMessageType::SyncMarker) { NotifyHeader->AddChild(FVariantTreeNode::MakeObject(LOCTEXT("Asset", "Asset"), InMessage.AssetId, InMessage.AssetId, InMessage.Time)); const FObjectInfo& NotifyInfo = GameplayProvider->GetObjectInfo(InMessage.NotifyId); bool bIsState = InMessage.NotifyEventType == EAnimNotifyMessageType::Begin || InMessage.NotifyEventType == EAnimNotifyMessageType::End || InMessage.NotifyEventType == EAnimNotifyMessageType::Tick; NotifyHeader->AddChild(FVariantTreeNode::MakeClass((bIsState ? LOCTEXT("Notify State Class", "Notify State Class") : LOCTEXT("NotifyClass", "Notify Class")), NotifyInfo.ClassId)); } return TraceServices::EEventEnumerate::Continue; };
102   Вызывает AnimationProvider->ReadNotifyTimeline(ObjectId, [&InFrame, &ProcessEvent](const FAnimationProvider::AnimNotifyTimeline& InTimeline) { InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, ProcessEvent); })
107   Записывает в bForEvent значение true
108   Вызывает AnimationProvider->EnumerateNotifyStateTimelines(ObjectId, [&InFrame, &ProcessEvent](uint32 InNotifyNameId, const FAnimationProvider::AnimNotifyTimeline& InTimeline) { InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, ProcessEvent); })
```

<a id="sym-63356"></a>

## SNotifiesView::GetVariantsAtFrame::__anon8683407f0102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SNotifiesView.cpp, строка 77 · function

```
SNotifiesView::GetVariantsAtFrame::__anon8683407f0102(double InStartTime, double InEndTime, uint32 InDepth, const FAnimNotifyMessage& InMessage)
```

Лямбда AST · строки 77–100

```
76 Захват лямбды — [this, &AnimationProvider, &GameplayProvider, &Header, &bForEvent]
78 Если (bFilterIsSet && InMessage.NameId != FilterNotifyNameId)
80   Возвращает TraceServices::EEventEnumerate::Continue
83 Объявляет — const TCHAR* Name = AnimationProvider->GetName(InMessage.NameId);
84 Объявляет — TSharedRef<FVariantTreeNode> NotifyHeader = Header->AddChild(FVariantTreeNode::MakeHeader(FText::FromString(Name), InMessage.NameId));
86 Вызывает NotifyHeader->AddChild(FVariantTreeNode::MakeString(LOCTEXT("EventType", "Type"), GetNotifyType(InMessage.NotifyEventType, bForEvent)))
87 Вызывает NotifyHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventDuration", "Duration"), InEndTime - InStartTime))
88 Вызывает NotifyHeader->AddChild(FVariantTreeNode::MakeFloat(LOCTEXT("EventTime", "Time"), InStartTime))
90 Если (InMessage.NotifyEventType != EAnimNotifyMessageType::SyncMarker)
92   Вызывает NotifyHeader->AddChild(FVariantTreeNode::MakeObject(LOCTEXT("Asset", "Asset"), InMessage.AssetId, InMessage.AssetId, InMessage.Time))
94   Объявляет — const FObjectInfo& NotifyInfo = GameplayProvider->GetObjectInfo(InMessage.NotifyId);
95   Объявляет — bool bIsState = InMessage.NotifyEventType == EAnimNotifyMessageType::Begin || InMessage.NotifyEventType == EAnimNotifyMessageType::End || InMessage.NotifyEventType == EAnimNotifyMessageType::Tick;
96   Вызывает NotifyHeader->AddChild(FVariantTreeNode::MakeClass((bIsState ? LOCTEXT("Notify State Class", "Notify State Class") : LOCTEXT("NotifyClass", "Notify Class")), NotifyInfo.ClassId))
99 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-63357"></a>

## SNotifiesView::GetVariantsAtFrame::__anon8683407f0202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SNotifiesView.cpp, строка 103 · function

```
SNotifiesView::GetVariantsAtFrame::__anon8683407f0202(const FAnimationProvider::AnimNotifyTimeline& InTimeline)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [&InFrame, &ProcessEvent]
104 Вызывает InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, ProcessEvent)
```

<a id="sym-63358"></a>

## SNotifiesView::GetVariantsAtFrame::__anon8683407f0302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SNotifiesView.cpp, строка 109 · function

```
SNotifiesView::GetVariantsAtFrame::__anon8683407f0302(uint32 InNotifyNameId, const FAnimationProvider::AnimNotifyTimeline& InTimeline)
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — [&InFrame, &ProcessEvent]
110 Вызывает InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, ProcessEvent)
```

<a id="sym-63359"></a>

## SNotifiesView::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SNotifiesView.cpp, строка 118 · function

```
FName SNotifiesView::GetName() const
```

AST · строки 118–121

```
120 Возвращает NotifiesName
```

<a id="sym-63360"></a>

## SNotifiesView::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SNotifiesView.h, строка 13 · prototype

```
void SNotifiesView::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63355)

<a id="sym-63361"></a>

## SNotifiesView::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SNotifiesView.h, строка 14 · prototype

```
FName SNotifiesView::GetName() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63359)

<a id="sym-63362"></a>

## SNotifiesView::SetNotifyFilter

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SNotifiesView.h, строка 16 · function

```
void SNotifiesView::SetNotifyFilter(uint64 NameId)
```

AST · строки 16–20

```
18 Записывает в FilterNotifyNameId значение NameId
19 Записывает в bFilterIsSet значение true
```

<a id="sym-63363"></a>

## SObjectPropertiesView::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SObjectPropertiesView.cpp, строка 19 · function

```
void SObjectPropertiesView::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

AST · строки 19–53

```
21 Если (const FGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName))
23   Объявляет — TSharedRef<FVariantTreeNode> Header = OutVariants.Add_GetRef(FVariantTreeNode::MakeHeader(LOCTEXT("PropertiesHeader", "Properties"), INDEX_NONE));
24   Объявляет — TArray<TSharedPtr<FVariantTreeNode>> PropertyVariants;
26   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
27   Вызывает GameplayProvider->ReadObjectPropertiesTimeline(ObjectId, [this, &InFrame, GameplayProvider, &Header, &PropertyVariants](const FGameplayProvider::ObjectPropertiesTimeline& InTimeline) { InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, GameplayProvider, &Header, &PropertyVariants](double InStartTime, double InEndTime, uint32 InDepth, const FObjectPropertiesMessage& InMessage) { GameplayProvider->ReadObjectPropertiesStorage(ObjectId, InMessage, [&PropertyVariants, &Header, GameplayProvider](const TConstArrayView<FObjectPropertyValue> & InStorage) { for (int32 i = 0; i < InStorage.Num(); ++i) { PropertyVariants.Add(FObjectPropertyHelpers::GetVariantNodeFromProperty(i, *GameplayProvider, InStorage)); // note assumes that order is parent->child in the properties array if(InStorage[i].ParentId != INDEX_NONE) { PropertyVariants[InStorage[i].ParentId]->AddChild(PropertyVariants.Last().ToSharedRef()); } else { Header->AddChild(PropertyVariants.Last().ToSharedRef()); } } }); return TraceServices::EEventEnumerate::Stop; }); })
```

<a id="sym-63364"></a>

## SObjectPropertiesView::GetVariantsAtFrame::__anonf2e337420102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SObjectPropertiesView.cpp, строка 28 · function

```
SObjectPropertiesView::GetVariantsAtFrame::__anonf2e337420102(const FGameplayProvider::ObjectPropertiesTimeline& InTimeline)
```

Лямбда AST · строки 28–51

```
27 Захват лямбды — [this, &InFrame, GameplayProvider, &Header, &PropertyVariants]
29 Вызывает InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, GameplayProvider, &Header, &PropertyVariants](double InStartTime, double InEndTime, uint32 InDepth, const FObjectPropertiesMessage& InMessage) { GameplayProvider->ReadObjectPropertiesStorage(ObjectId, InMessage, [&PropertyVariants, &Header, GameplayProvider](const TConstArrayView<FObjectPropertyValue> & InStorage) { for (int32 i = 0; i < InStorage.Num(); ++i) { PropertyVariants.Add(FObjectPropertyHelpers::GetVariantNodeFromProperty(i, *GameplayProvider, InStorage)); // note assumes that order is parent->child in the properties array if(InStorage[i].ParentId != INDEX_NONE) { PropertyVariants[InStorage[i].ParentId]->AddChild(PropertyVariants.Last().ToSharedRef()); } else { Header->AddChild(PropertyVariants.Last().ToSharedRef()); } } }); return TraceServices::EEventEnumerate::Stop; })
```

<a id="sym-63365"></a>

## SObjectPropertiesView::GetVariantsAtFrame::__anonf2e337420102::__anonf2e337420202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SObjectPropertiesView.cpp, строка 30 · function

```
SObjectPropertiesView::GetVariantsAtFrame::__anonf2e337420102::__anonf2e337420202(double InStartTime, double InEndTime, uint32 InDepth, const FObjectPropertiesMessage& InMessage)
```

Лямбда AST · строки 30–50

```
29 Захват лямбды — [this, GameplayProvider, &Header, &PropertyVariants]
31 Вызывает GameplayProvider->ReadObjectPropertiesStorage(ObjectId, InMessage, [&PropertyVariants, &Header, GameplayProvider](const TConstArrayView<FObjectPropertyValue> & InStorage) { for (int32 i = 0; i < InStorage.Num(); ++i) { PropertyVariants.Add(FObjectPropertyHelpers::GetVariantNodeFromProperty(i, *GameplayProvider, InStorage)); // note assumes that order is parent->child in the properties array if(InStorage[i].ParentId != INDEX_NONE) { PropertyVariants[InStorage[i].ParentId]->AddChild(PropertyVariants.Last().ToSharedRef()); } else { Header->AddChild(PropertyVariants.Last().ToSharedRef()); } } })
49 Возвращает TraceServices::EEventEnumerate::Stop
```

<a id="sym-63366"></a>

## SObjectPropertiesView::GetVariantsAtFrame::__anonf2e337420102::__anonf2e337420202::__anonf2e337420302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SObjectPropertiesView.cpp, строка 32 · function

```
SObjectPropertiesView::GetVariantsAtFrame::__anonf2e337420102::__anonf2e337420202::__anonf2e337420302(const TConstArrayView<FObjectPropertyValue> & InStorage)
```

Лямбда AST · строки 32–47

```
31 Захват лямбды — [&PropertyVariants, &Header, GameplayProvider]
33 Цикл — for (int32 i = 0; i < InStorage.Num(); ++i)
35   Вызывает PropertyVariants.Add(FObjectPropertyHelpers::GetVariantNodeFromProperty(i, *GameplayProvider, InStorage))
38   Если (InStorage[i].ParentId != INDEX_NONE)
40     Вызывает PropertyVariants[InStorage[i].ParentId]->AddChild(PropertyVariants.Last().ToSharedRef())
42   Иначе
44     Вызывает Header->AddChild(PropertyVariants.Last().ToSharedRef())
```

<a id="sym-63367"></a>

## SObjectPropertiesView::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SObjectPropertiesView.cpp, строка 57 · function

```
FName SObjectPropertiesView::GetName() const
```

AST · строки 57–60

```
59 Возвращает ObjectPropertiesName
```

<a id="sym-63368"></a>

## SObjectPropertiesView::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SObjectPropertiesView.cpp, строка 62 · function

```
void SObjectPropertiesView::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST с фрагментами · строки 62–89

```
64 Вызывает SPropertiesDebugViewBase::BuildContextMenu(MenuBuilder)
66 Вызывает MenuBuilder.BeginSection(GetName(), LOCTEXT("DetailsLabel", "Property"))
67 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddPropertyWatch", "Add Property Watch"), LOCTEXT("AddPropertyTooltip", "Adds a watch track for the given property"), {}, FExecuteAction::CreateLambda([this]() { FPropertyWatchManager * PropertyWatchManager = FPropertyWatchManager::Instance(); check(PropertyWatchManager) if (SelectedPropertyId) { if (!PropertyWatchManager->WatchProperty(ObjectId, SelectedPropertyId)) { UE_LOGF(LogRewindDebugger, Warning, "Failed to watch property with id {%d}", SelectedPropertyId); } } else { UE_LOGF(LogRewindDebugger, Warning, "No property was selected or an invalid property was used while attempting to add a property watch track.") } }))
88 Вызывает MenuBuilder.EndSection()
```

<a id="sym-63369"></a>

## SObjectPropertiesView::BuildContextMenu::__anonf2e337420402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SObjectPropertiesView.cpp, строка 72 · function

```
SObjectPropertiesView::BuildContextMenu::__anonf2e337420402()
```

Лямбда AST с фрагментами · строки 72–87

```
71 Захват лямбды — [this]
73 Объявляет — FPropertyWatchManager * PropertyWatchManager = FPropertyWatchManager::Instance();
74 Вызывает check(PropertyWatchManager)
76 Если (SelectedPropertyId)
78   Если (!PropertyWatchManager->WatchProperty(ObjectId, SelectedPropertyId))
80     Вызывает UE_LOGF(LogRewindDebugger, Warning, "Failed to watch property with id {%d}", SelectedPropertyId)
83 Иначе
85   Вызывает UE_LOGF(LogRewindDebugger, Warning, "No property was selected or an invalid property was used while attempting to add a property watch track.")
```

<a id="sym-63370"></a>

## SObjectPropertiesView::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SObjectPropertiesView.h, строка 17 · prototype

```
void SObjectPropertiesView::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63363)

Комментарий исходника

```
Begin SPropertiesDebugViewBase interface
```

<a id="sym-63371"></a>

## SObjectPropertiesView::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SObjectPropertiesView.h, строка 18 · prototype

```
FName SObjectPropertiesView::GetName() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63367)

<a id="sym-63372"></a>

## SObjectPropertiesView::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SObjectPropertiesView.h, строка 19 · prototype

```
void SObjectPropertiesView::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0064.md#sym-63368)

<a id="sym-63373"></a>

## SPoseWatchCurvesView::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPoseWatchCurvesView.cpp, строка 13 · function

```
void SPoseWatchCurvesView::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

AST · строки 13–44

```
15 Объявляет — const FAnimationProvider* AnimationProvider = AnalysisSession->ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
17 Если (AnimationProvider)
19   Объявляет — TSharedRef<FVariantTreeNode> Header = OutVariants.Add_GetRef(FVariantTreeNode::MakeHeader(LOCTEXT("Animation Curves", "Animation Curves"), 0));
21   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
22   Вызывает AnimationProvider->ReadPoseWatchTimeline(ObjectId, [this, &Header, &AnimationProvider, &InFrame](const FAnimationProvider::PoseWatchTimeline& InPoseWatchTimeline) { InPoseWatchTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, &Header, &AnimationProvider, &InFrame](double InStartTime, double InEndTime, uint32 InDepth, const FPoseWatchMessage& InMessage) { if (!bCurveFilterSet || InMessage.PoseWatchId == PoseWatchFilter) { if (InStartTime >= InFrame.StartTime && InStartTime <= InFrame.EndTime) { AnimationProvider->EnumeratePoseWatchCurves(InMessage, [this, &Header, &AnimationProvider](const FSkeletalMeshNamedCurve& InCurve) { if (!bCurveFilterSet || InCurve.Id == CurveFilter) { const TCHAR* CurveName = AnimationProvider->GetName(InCurve.Id); Header->AddChild(FVariantTreeNode::MakeFloat(FText::FromString(CurveName), InCurve.Value)); } }); } } return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-63374"></a>

## SPoseWatchCurvesView::GetVariantsAtFrame::__anon981539e40102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPoseWatchCurvesView.cpp, строка 23 · function

```
SPoseWatchCurvesView::GetVariantsAtFrame::__anon981539e40102(const FAnimationProvider::PoseWatchTimeline& InPoseWatchTimeline)
```

Лямбда AST · строки 23–42

```
22 Захват лямбды — [this, &Header, &AnimationProvider, &InFrame]
24 Вызывает InPoseWatchTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [this, &Header, &AnimationProvider, &InFrame](double InStartTime, double InEndTime, uint32 InDepth, const FPoseWatchMessage& InMessage) { if (!bCurveFilterSet || InMessage.PoseWatchId == PoseWatchFilter) { if (InStartTime >= InFrame.StartTime && InStartTime <= InFrame.EndTime) { AnimationProvider->EnumeratePoseWatchCurves(InMessage, [this, &Header, &AnimationProvider](const FSkeletalMeshNamedCurve& InCurve) { if (!bCurveFilterSet || InCurve.Id == CurveFilter) { const TCHAR* CurveName = AnimationProvider->GetName(InCurve.Id); Header->AddChild(FVariantTreeNode::MakeFloat(FText::FromString(CurveName), InCurve.Value)); } }); } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-63375"></a>

## SPoseWatchCurvesView::GetVariantsAtFrame::__anon981539e40102::__anon981539e40202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPoseWatchCurvesView.cpp, строка 25 · function

```
SPoseWatchCurvesView::GetVariantsAtFrame::__anon981539e40102::__anon981539e40202(double InStartTime, double InEndTime, uint32 InDepth, const FPoseWatchMessage& InMessage)
```

Лямбда AST · строки 25–41

```
24 Захват лямбды — [this, &Header, &AnimationProvider, &InFrame]
26 Если (!bCurveFilterSet || InMessage.PoseWatchId == PoseWatchFilter)
28   Если (InStartTime >= InFrame.StartTime && InStartTime <= InFrame.EndTime)
30     Вызывает AnimationProvider->EnumeratePoseWatchCurves(InMessage, [this, &Header, &AnimationProvider](const FSkeletalMeshNamedCurve& InCurve) { if (!bCurveFilterSet || InCurve.Id == CurveFilter) { const TCHAR* CurveName = AnimationProvider->GetName(InCurve.Id); Header->AddChild(FVariantTreeNode::MakeFloat(FText::FromString(CurveName), InCurve.Value)); } })
40 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-63376"></a>

## SPoseWatchCurvesView::GetVariantsAtFrame::__anon981539e40102::__anon981539e40202::__anon981539e40302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPoseWatchCurvesView.cpp, строка 31 · function

```
SPoseWatchCurvesView::GetVariantsAtFrame::__anon981539e40102::__anon981539e40202::__anon981539e40302(const FSkeletalMeshNamedCurve& InCurve)
```

Лямбда AST · строки 31–37

```
30 Захват лямбды — [this, &Header, &AnimationProvider]
32 Если (!bCurveFilterSet || InCurve.Id == CurveFilter)
34   Объявляет — const TCHAR* CurveName = AnimationProvider->GetName(InCurve.Id);
35   Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(FText::FromString(CurveName), InCurve.Value))
```

<a id="sym-63377"></a>

## SPoseWatchCurvesView::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPoseWatchCurvesView.cpp, строка 47 · function

```
FName SPoseWatchCurvesView::GetName() const
```

AST · строки 47–50

```
49 Возвращает PoseWatchCurvesName
```

<a id="sym-63378"></a>

## SPoseWatchCurvesView::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPoseWatchCurvesView.h, строка 13 · prototype

```
void SPoseWatchCurvesView::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63373)

<a id="sym-63379"></a>

## SPoseWatchCurvesView::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPoseWatchCurvesView.h, строка 14 · prototype

```
FName SPoseWatchCurvesView::GetName() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63377)

<a id="sym-63380"></a>

## SPoseWatchCurvesView::SetPoseWatchCurveFilter

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPoseWatchCurvesView.h, строка 16 · function

```
void SPoseWatchCurvesView::SetPoseWatchCurveFilter(uint64 InPoseWatchFilter,uint32 InCurveFilter)
```

AST · строки 16–21

```
18 Записывает в PoseWatchFilter значение InPoseWatchFilter
19 Записывает в CurveFilter значение InCurveFilter
20 Записывает в bCurveFilterSet значение true
```

<a id="sym-63381"></a>

## SPoseWatchCurvesView::ClearPoseWatchCurveFilter

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPoseWatchCurvesView.h, строка 23 · function

```
void SPoseWatchCurvesView::ClearPoseWatchCurveFilter()
```

Выполняет присваивание bCurveFilterSet из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в bCurveFilterSet значение false
```

<a id="sym-63382"></a>

## SPropertiesDebugViewBase::Construct

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertiesDebugViewBase.cpp, строка 14 · function

```
void SPropertiesDebugViewBase::Construct(const FArguments & InArgs,uint64 InObjectId,double InTimeMarker,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 14–30

```
16 Записывает в ObjectId значение InObjectId
17 Записывает в AnalysisSession значение &InAnalysisSession
18 Записывает в CurrentTime значение InArgs._CurrentTime
19 Записывает в SelectedPropertyId значение 0
21 Записывает в View значение SNew(SVariantValueView, InAnalysisSession) .OnGetVariantValues(this, &SPropertiesDebugViewBase::GetVariantsAtFrame) .OnContextMenuOpening(this, &SPropertiesDebugViewBase::CreateContextMenu) .OnMouseButtonDownOnVariantValue(this, &SPropertiesDebugViewBase::HandleOnMouseButtonDown)
26 Операция — ChildSlot [ View.ToSharedRef() ]
```

<a id="sym-63383"></a>

## SPropertiesDebugViewBase::SetTimeMarker

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertiesDebugViewBase.cpp, строка 32 · function

```
void SPropertiesDebugViewBase::SetTimeMarker(double Time)
```

AST · строки 32–45

```
34 Если (TimeMarker != Time)
36   Записывает в TimeMarker значение Time
37   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
38   Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(*AnalysisSession);
39   Объявляет — TraceServices::FFrame MarkerFrame;
40   Если (FramesProvider.GetFrameFromTime(ETraceFrameType::TraceFrameType_Game, TimeMarker, MarkerFrame))
42     Вызывает View->RequestRefresh(MarkerFrame)
```

<a id="sym-63384"></a>

## SPropertiesDebugViewBase::Tick

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertiesDebugViewBase.cpp, строка 47 · function

```
void SPropertiesDebugViewBase::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 47–55

```
49 Если (CurrentTime.IsBound())
51   Вызывает SetTimeMarker(CurrentTime.Get())
54 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-63385"></a>

## SPropertiesDebugViewBase::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertiesDebugViewBase.cpp, строка 57 · function

```
void SPropertiesDebugViewBase::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-63386"></a>

## SPropertiesDebugViewBase::CreateContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertiesDebugViewBase.cpp, строка 61 · function

```
TSharedPtr<SWidget> SPropertiesDebugViewBase::CreateContextMenu()
```

AST · строки 61–66

```
63 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
64 Вызывает BuildContextMenu(MenuBuilder)
65 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-63387"></a>

## SPropertiesDebugViewBase::HandleOnMouseButtonDown

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertiesDebugViewBase.cpp, строка 68 · function

```
void SPropertiesDebugViewBase::HandleOnMouseButtonDown(const TSharedPtr<FVariantTreeNode> & InVariantValueNode,const TraceServices::FFrame & InFrame,const FPointerEvent & InKeyEvent)
```

AST · строки 68–71

```
70 Записывает в SelectedPropertyId значение InVariantValueNode->GetPropertyNamedId()
```

<a id="sym-63388"></a>

## SPropertiesDebugViewBase::SLATE_BEGIN_ARGS

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertiesDebugViewBase.h, строка 15 · function

```
SPropertiesDebugViewBase::SLATE_BEGIN_ARGS(SPropertiesDebugViewBase)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-63389"></a>

## SPropertiesDebugViewBase::Construct

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertiesDebugViewBase.h, строка 19 · prototype

```
void SPropertiesDebugViewBase::Construct(const FArguments & InArgs,uint64 InObjectId,double InTimeMarker,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0064.md#sym-63382)

<a id="sym-63390"></a>

## SPropertiesDebugViewBase::SetTimeMarker

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertiesDebugViewBase.h, строка 22 · prototype

```
void SPropertiesDebugViewBase::SetTimeMarker(double InTimeMarker)
```

[Разбор связанной реализации](symbols-0064.md#sym-63383)

Комментарий исходника

```
Begin IRewindDebuggerView interface
```

<a id="sym-63391"></a>

## SPropertiesDebugViewBase::GetObjectId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertiesDebugViewBase.h, строка 23 · function

```
uint64 SPropertiesDebugViewBase::GetObjectId() const
```

AST · строки 23–23

```
23 Возвращает ObjectId
```

<a id="sym-63392"></a>

## SPropertiesDebugViewBase::Tick

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertiesDebugViewBase.h, строка 27 · prototype

```
void SPropertiesDebugViewBase::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0064.md#sym-63384)

Комментарий исходника

```
Begin SWidget interface
```

<a id="sym-63393"></a>

## SPropertiesDebugViewBase::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertiesDebugViewBase.h, строка 31 · prototype

```
void SPropertiesDebugViewBase::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63394"></a>

## SPropertiesDebugViewBase::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertiesDebugViewBase.h, строка 34 · prototype

```
void SPropertiesDebugViewBase::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0064.md#sym-63385)

Комментарий исходника

```
Build the context menu for the view widget
```

<a id="sym-63395"></a>

## SPropertiesDebugViewBase::GetView

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertiesDebugViewBase.h, строка 37 · function

```
const TSharedPtr<SVariantValueView> & SPropertiesDebugViewBase::GetView() const
```

Границы Ctags · строки 37–37

```
37 Возвращает View
```

<a id="sym-63396"></a>

## SPropertiesDebugViewBase::CreateContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertiesDebugViewBase.h, строка 44 · prototype

```
TSharedPtr<SWidget> SPropertiesDebugViewBase::CreateContextMenu()
```

[Разбор связанной реализации](symbols-0064.md#sym-63386)

Комментарий исходника

```
Setup base context menu
```

<a id="sym-63397"></a>

## SPropertiesDebugViewBase::HandleOnMouseButtonDown

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertiesDebugViewBase.h, строка 47 · prototype

```
void SPropertiesDebugViewBase::HandleOnMouseButtonDown(const TSharedPtr<FVariantTreeNode> & InVariantValueNode,const TraceServices::FFrame & InFrame,const FPointerEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0064.md#sym-63387)

Комментарий исходника

```
Handle mouse button event from widget
```

<a id="sym-63398"></a>

## SPropertyTrackView::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertyTrackView.cpp, строка 15 · function

```
void SPropertyTrackView::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

AST · строки 15–71

```
17 Объявляет — FMemMark Mark(FMemStack::Get());
19 Если (const TSharedPtr<RewindDebugger::FPropertyTrack> PropertyTrack = Track.Pin())
21   Объявляет — TSharedPtr<FVariantTreeNode> Header = OutVariants.Add_GetRef(FVariantTreeNode::MakeHeader(FText::FromName(PropertyTrack->GetPropertyName()), INDEX_NONE));
23   Если (const FGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName))
25     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
26     Объявляет — TArray<TSharedPtr<FVariantTreeNode>, TMemStackAllocator<>> PropertyVariants;
28     Вызывает PropertyTrack->ReadObjectPropertyValueAtFrame(InFrame, *GameplayProvider, [GameplayProvider, &PropertyTrack, &Header, &PropertyVariants, &OutVariants](const FObjectPropertyValue& InValue, uint32 InValueIndex, const FObjectPropertiesMessage& InMessage) { GameplayProvider->ReadObjectPropertiesStorage(PropertyTrack->GetUObjectId(), InMessage, [GameplayProvider, InValueIndex, &PropertyTrack, &Header, &PropertyVariants, &OutVariants](const TConstArrayView<FObjectPropertyValue> & InStorage) { // Handle case where out property has children. for (int32 i = InValueIndex; i < InStorage.Num(); ++i) { PropertyVariants.Add(FObjectPropertyHelpers::GetVariantNodeFromProperty(i, *GameplayProvider, InStorage)); // note assumes that order is parent->child in the properties array if (InStorage[i].ParentId != INDEX_NONE && uint32(InStorage[i].ParentId) >= InValueIndex && InStorage[i].ParentId < i) { if (InStorage[i].ParentId != INDEX_NONE && InStorage[i].ParentId != InValueIndex) { PropertyVariants[InStorage[i].ParentId - InValueIndex]->AddChild(PropertyVariants.Last().ToSharedRef()); } else { Header->AddChild(PropertyVariants.Last().ToSharedRef()); } } else if (i != InValueIndex) { break; } } // Single property case. if (Header->GetChildren().IsEmpty()) { // No need for a header. OutVariants.Pop(); OutVariants.Add(PropertyVariants[0].ToSharedRef()); } }); })
66   Иначе
68     Вызывает Header->AddChild(FVariantTreeNode::MakeString(FText::FromName(PropertyTrack->GetPropertyName()), PropertyTrack->GetObjectProperty()->Property.Value))
```

<a id="sym-63399"></a>

## SPropertyTrackView::GetVariantsAtFrame::__anonb14323780102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertyTrackView.cpp, строка 29 · function

```
SPropertyTrackView::GetVariantsAtFrame::__anonb14323780102(const FObjectPropertyValue& InValue, uint32 InValueIndex, const FObjectPropertiesMessage& InMessage)
```

Лямбда AST · строки 29–64

```
28 Захват лямбды — [GameplayProvider, &PropertyTrack, &Header, &PropertyVariants, &OutVariants]
30 Вызывает GameplayProvider->ReadObjectPropertiesStorage(PropertyTrack->GetUObjectId(), InMessage, [GameplayProvider, InValueIndex, &PropertyTrack, &Header, &PropertyVariants, &OutVariants](const TConstArrayView<FObjectPropertyValue> & InStorage) { // Handle case where out property has children. for (int32 i = InValueIndex; i < InStorage.Num(); ++i) { PropertyVariants.Add(FObjectPropertyHelpers::GetVariantNodeFromProperty(i, *GameplayProvider, InStorage)); // note assumes that order is parent->child in the properties array if (InStorage[i].ParentId != INDEX_NONE && uint32(InStorage[i].ParentId) >= InValueIndex && InStorage[i].ParentId < i) { if (InStorage[i].ParentId != INDEX_NONE && InStorage[i].ParentId != InValueIndex) { PropertyVariants[InStorage[i].ParentId - InValueIndex]->AddChild(PropertyVariants.Last().ToSharedRef()); } else { Header->AddChild(PropertyVariants.Last().ToSharedRef()); } } else if (i != InValueIndex) { break; } } // Single property case. if (Header->GetChildren().IsEmpty()) { // No need for a header. OutVariants.Pop(); OutVariants.Add(PropertyVariants[0].ToSharedRef()); } })
```

<a id="sym-63400"></a>

## SPropertyTrackView::GetVariantsAtFrame::__anonb14323780102::__anonb14323780202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertyTrackView.cpp, строка 31 · function

```
SPropertyTrackView::GetVariantsAtFrame::__anonb14323780102::__anonb14323780202(const TConstArrayView<FObjectPropertyValue> & InStorage)
```

Лямбда AST · строки 31–63

```
30 Захват лямбды — [GameplayProvider, InValueIndex, &PropertyTrack, &Header, &PropertyVariants, &OutVariants]
33 Цикл — for (int32 i = InValueIndex; i < InStorage.Num(); ++i)
35   Вызывает PropertyVariants.Add(FObjectPropertyHelpers::GetVariantNodeFromProperty(i, *GameplayProvider, InStorage))
38   Если (InStorage[i].ParentId != INDEX_NONE && uint32(InStorage[i].ParentId) >= InValueIndex && InStorage[i].ParentId < i)
40     Если (InStorage[i].ParentId != INDEX_NONE && InStorage[i].ParentId != InValueIndex)
42       Вызывает PropertyVariants[InStorage[i].ParentId - InValueIndex]->AddChild(PropertyVariants.Last().ToSharedRef())
44     Иначе
46       Вызывает Header->AddChild(PropertyVariants.Last().ToSharedRef())
49   Иначе
49     Если (i != InValueIndex)
51       Выходит из ближайшего цикла или switch — break;
56 Если (Header->GetChildren().IsEmpty())
59   Вызывает OutVariants.Pop()
61   Вызывает OutVariants.Add(PropertyVariants[0].ToSharedRef())
```

<a id="sym-63401"></a>

## SPropertyTrackView::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertyTrackView.cpp, строка 73 · function

```
FName SPropertyTrackView::GetName() const
```

AST · строки 73–76

```
75 Возвращает Track.IsValid() ? Track.Pin()->GetName() : FName(TEXT("SPropertyTrackView"))
```

<a id="sym-63402"></a>

## SPropertyTrackView::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertyTrackView.cpp, строка 78 · function

```
void SPropertyTrackView::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST с фрагментами · строки 78–105

```
80 Вызывает SPropertiesDebugViewBase::BuildContextMenu(MenuBuilder)
82 Вызывает MenuBuilder.BeginSection(GetName(), LOCTEXT("DetailsLabel", "Property"))
83 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddPropertyWatch", "Add Property Watch"), LOCTEXT("AddPropertyTooltip", "Adds a watch track for the given property"), {}, FExecuteAction::CreateLambda([this]() { FPropertyWatchManager * PropertyWatchManager = FPropertyWatchManager::Instance(); check(PropertyWatchManager) if (SelectedPropertyId) { if (!PropertyWatchManager->WatchProperty(ObjectId, SelectedPropertyId)) { UE_LOGF(LogRewindDebugger, Warning, "Failed to watch property with id {%d}", SelectedPropertyId); } } else { UE_LOGF(LogRewindDebugger, Warning, "No property was selected or an invalid property was used while attempting to add a property watch track.") } }))
104 Вызывает MenuBuilder.EndSection()
```

<a id="sym-63403"></a>

## SPropertyTrackView::BuildContextMenu::__anonb14323780302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertyTrackView.cpp, строка 88 · function

```
SPropertyTrackView::BuildContextMenu::__anonb14323780302()
```

Лямбда AST с фрагментами · строки 88–103

```
87 Захват лямбды — [this]
89 Объявляет — FPropertyWatchManager * PropertyWatchManager = FPropertyWatchManager::Instance();
90 Вызывает check(PropertyWatchManager)
92 Если (SelectedPropertyId)
94   Если (!PropertyWatchManager->WatchProperty(ObjectId, SelectedPropertyId))
96     Вызывает UE_LOGF(LogRewindDebugger, Warning, "Failed to watch property with id {%d}", SelectedPropertyId)
99 Иначе
101   Вызывает UE_LOGF(LogRewindDebugger, Warning, "No property was selected or an invalid property was used while attempting to add a property watch track.")
```

<a id="sym-63404"></a>

## SPropertyTrackView::SetTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertyTrackView.cpp, строка 108 · function

```
void SPropertyTrackView::SetTrack(const TWeakPtr<RewindDebugger::FPropertyTrack> & InTrack)
```

Выполняет присваивание Track из InTrack. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–111

```
110 Записывает в Track значение InTrack
```

<a id="sym-63405"></a>

## SPropertyTrackView::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertyTrackView.h, строка 25 · prototype

```
void SPropertyTrackView::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63398)

Комментарий исходника

```
Begin SPropertiesDebugViewBase interface
```

<a id="sym-63406"></a>

## SPropertyTrackView::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertyTrackView.h, строка 26 · prototype

```
FName SPropertyTrackView::GetName() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63401)

<a id="sym-63407"></a>

## SPropertyTrackView::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertyTrackView.h, строка 27 · prototype

```
void SPropertyTrackView::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0064.md#sym-63402)

<a id="sym-63408"></a>

## SPropertyTrackView::SetTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SPropertyTrackView.h, строка 31 · prototype

```
void SPropertyTrackView::SetTrack(const TWeakPtr<RewindDebugger::FPropertyTrack> & InTrack)
```

[Разбор связанной реализации](symbols-0064.md#sym-63404)

Комментарий исходника

```
Update the track from which information will be queried and displayed
```

<a id="sym-63409"></a>

## STrackVariantValueView::Construct

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/STrackVariantValueView.cpp, строка 13 · function

```
void STrackVariantValueView::Construct(const FArguments & InArgs,const TSharedRef<FBaseTimingTrack> & InTimingTrack,UE::Insights::Timing::ITimingViewSession & InTimingViewSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 13–48

```
15 Записывает в TimingTrack значение InTimingTrack
16 Записывает в AnalysisSession значение &InAnalysisSession
18 Вызывает InTimingViewSession.OnTimeMarkerChanged().AddSP(this, &STrackVariantValueView::HandleTimeMarkerChanged)
20 Операция — ChildSlot [ SAssignNew(VariantValueView, SVariantValueView, InAnalysisSession) .OnGetVariantValues_Lambda([this](const TraceServices::FFrame& InFrame, TArray<TSharedRef<FVariantTreeNode>>& OutValues) { TSharedPtr<FBaseTimingTrack> PinnedTrack = TimingTrack.Pin(); if(PinnedTrack.IsValid()) { if(PinnedTrack->Is<FGameplayTimingEventsTrack>()) { StaticCastSharedPtr<FGameplayTimingEventsTrack>(PinnedTrack)->GetVariantsAtFrame(InFrame, OutValues); } else if(PinnedTrack->Is<FGameplayGraphTrack>()) { StaticCastSharedPtr<FGameplayGraphTrack>(PinnedTrack)->GetVariantsAtFrame(InFrame, OutValues); } } }) ]
40 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(InAnalysisSession);
42 Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(InAnalysisSession);
43 Объявляет — TraceServices::FFrame MarkerFrame;
44 Если (FramesProvider.GetFrameFromTime(ETraceFrameType::TraceFrameType_Game, InTimingViewSession.GetTimeMarker(), MarkerFrame))
46   Вызывает VariantValueView->RequestRefresh(MarkerFrame)
```

<a id="sym-63410"></a>

## STrackVariantValueView::Construct::__anon437bab250102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/STrackVariantValueView.cpp, строка 24 · function

```
STrackVariantValueView::Construct::__anon437bab250102(const TraceServices::FFrame& InFrame, TArray<TSharedRef<FVariantTreeNode>>& OutValues)
```

Лямбда AST · строки 24–37

```
23 Захват лямбды — [this]
25 Объявляет — TSharedPtr<FBaseTimingTrack> PinnedTrack = TimingTrack.Pin();
26 Если (PinnedTrack.IsValid())
28   Если (PinnedTrack->Is<FGameplayTimingEventsTrack>())
30     Вызывает StaticCastSharedPtr<FGameplayTimingEventsTrack>(PinnedTrack)->GetVariantsAtFrame(InFrame, OutValues)
32   Иначе
32     Если (PinnedTrack->Is<FGameplayGraphTrack>())
34       Вызывает StaticCastSharedPtr<FGameplayGraphTrack>(PinnedTrack)->GetVariantsAtFrame(InFrame, OutValues)
```

<a id="sym-63411"></a>

## STrackVariantValueView::HandleTimeMarkerChanged

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/STrackVariantValueView.cpp, строка 50 · function

```
void STrackVariantValueView::HandleTimeMarkerChanged(UE::Insights::Timing::ETimeChangedFlags InFlags,double InTimeMarker)
```

AST · строки 50–60

```
52 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
54 Объявляет — const TraceServices::IFrameProvider& FramesProvider = TraceServices::ReadFrameProvider(*AnalysisSession);
55 Объявляет — TraceServices::FFrame MarkerFrame;
56 Если (FramesProvider.GetFrameFromTime(ETraceFrameType::TraceFrameType_Game, InTimeMarker, MarkerFrame))
58   Вызывает VariantValueView->RequestRefresh(MarkerFrame)
```

<a id="sym-63412"></a>

## STrackVariantValueView::SLATE_BEGIN_ARGS

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/STrackVariantValueView.h, строка 19 · function

```
STrackVariantValueView::SLATE_BEGIN_ARGS(STrackVariantValueView)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-63413"></a>

## STrackVariantValueView::SLATE_END_ARGS

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/STrackVariantValueView.h, строка 21 · prototype

```
STrackVariantValueView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-63414"></a>

## STrackVariantValueView::GetTimingTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/STrackVariantValueView.h, строка 25 · function

```
TSharedPtr<FBaseTimingTrack> STrackVariantValueView::GetTimingTrack() const
```

Возвращает результат TimingTrack.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает TimingTrack.Pin()
```

<a id="sym-63415"></a>

## STrackVariantValueView::HandleTimeMarkerChanged

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/STrackVariantValueView.h, строка 29 · prototype

```
void STrackVariantValueView::HandleTimeMarkerChanged(UE::Insights::Timing::ETimeChangedFlags InFlags,double InTimeMarker)
```

[Разбор связанной реализации](symbols-0064.md#sym-63411)

Комментарий исходника

```
Handle the time marker being scrubbed
```

<a id="sym-63416"></a>

## SVariantValueView::MakeVariantValueWidget

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 45 · function

```
TSharedRef<SWidget> SVariantValueView::MakeVariantValueWidget(const TraceServices::IAnalysisSession & InAnalysisSession,const FVariantValue & InValue,const TAttribute<FText> & InHighlightText)
```

AST · строки 45–341

```
47 Выбор ветви — switch(InValue.Type)
49   Ветка EAnimNodeValueType::Bool
50     Возвращает SNew(SCheckBox) .IsEnabled(false) .IsChecked(InValue.Bool.bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked)
55   Ветка EAnimNodeValueType::Int32
56     Возвращает SNew(SBox) .WidthOverride(125.0f) [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .Text(FText::AsNumber(InValue.Int32.Value)) .HighlightText(InHighlightText) ]
66   Ветка EAnimNodeValueType::Float
67     Возвращает SNew(SBox) .WidthOverride(125.0f) [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .Text(FText::AsNumber(InValue.Float.Value)) .HighlightText(InHighlightText) ]
77   Ветка EAnimNodeValueType::Vector2D
78     Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(125.0f) [ SNew(STextBlock) .IsEnabled(false) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .Text(FText::AsNumber(InValue.Vector2D.Value.X)) .HighlightText(InHighlightText) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(125.0f) [ SNew(STextBlock) .IsEnabled(false) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .Text(FText::AsNumber(InValue.Vector2D.Value.Y)) .HighlightText(InHighlightText) ] ]
106   Ветка EAnimNodeValueType::Vector
107     Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(125.0f) [ SNew(STextBlock) .IsEnabled(false) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .Text(FText::AsNumber(InValue.Vector.Value.X)) .HighlightText(InHighlightText) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(125.0f) [ SNew(STextBlock) .IsEnabled(false) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .Text(FText::AsNumber(InValue.Vector.Value.Y)) .HighlightText(InHighlightText) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(125.0f) [ SNew(STextBlock) .IsEnabled(false) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .Text(FText::AsNumber(InValue.Vector.Value.Z)) .HighlightText(InHighlightText) ] ]
148   Ветка EAnimNodeValueType::String
149     Возвращает SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .Text(FText::FromString(InValue.String.Value)) .HighlightText(InHighlightText)
155   Ветка EAnimNodeValueType::Object
157     Объявляет — const FGameplayProvider* GameplayProvider = InAnalysisSession.ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
158     Если (GameplayProvider)
160       Объявляет — FString ObjectName;
161       Объявляет — FString ObjectPathName;
163       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
164       Объявляет — const FObjectInfo& ObjectInfo = GameplayProvider->GetObjectInfo(InValue.Object.Value);
165       Записывает в ObjectName значение ObjectInfo.Name
166       Записывает в ObjectPathName значение ObjectInfo.PathName
168       Ветка препроцессора — #if WITH_EDITOR
169         Возвращает SNew(SHyperlink) .Text(FText::FromString(ObjectName)) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallText")) .ToolTipText(FText::Format(LOCTEXT("AssetHyperlinkTooltipFormat", "Open asset '{0}'"), FText::FromString(ObjectPathName))) .OnNavigate_Lambda([ObjectPathName, InValue]() { UObject* Asset = nullptr; FString PackagePathString = FPackageName::ObjectPathToPackageName(ObjectPathName); UPackage* Package = LoadPackage(NULL, ToCStr(PackagePathString), LOAD_NoRedirects); if (Package) { Package->FullyLoad(); FString AssetName = FPaths::GetBaseFilename(ObjectPathName); Asset = FindObject<UObject>(Package, *AssetName); } else { // fallback for unsaved assets Asset = FindObject<UObject>(nullptr, *ObjectPathName); } if (Asset != nullptr) { if (UAssetEditorSubsystem* AssetEditorSS = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()) { AssetEditorSS->OpenEditorForAsset(Asset); if (IAssetEditorInstance* Editor = AssetEditorSS->FindEditorForAsset(Asset, true)) { if (Editor->GetEditorName()=="AnimationEditor") { IAnimationEditor* AnimationEditor = static_cast<IAnimationEditor*>(Editor); UDebugSkelMeshComponent* PreviewComponent = AnimationEditor->GetPersonaToolkit()->GetPreviewMeshComponent(); PreviewComponent->PreviewInstance->SetPosition(InValue.Object.PlaybackTime); PreviewComponent->PreviewInstance->SetPlaying(false); PreviewComponent->PreviewInstance->SetBlendSpacePosition(FVector(InValue.Object.BlendX, InValue.Object.BlendY, 0.0f)); } } } } })
213         Ветка препроцессора — #else
214           Возвращает SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .Text(FText::FromString(ObjectName)) .ToolTipText(FText::FromString(ObjectPathName)) .HighlightText(InHighlightText)
223     Выходит из ближайшего цикла или switch — break;
225   Ветка EAnimNodeValueType::Class
227     Объявляет — const FGameplayProvider* GameplayProvider = InAnalysisSession.ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
228     Если (GameplayProvider)
230       Объявляет — FString ClassName;
231       Объявляет — FString ClassPathName;
233       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
234       Объявляет — const FClassInfo& ClassInfo = GameplayProvider->GetClassInfo(InValue.Class.Value);
235       Записывает в ClassName значение ClassInfo.Name
236       Записывает в ClassPathName значение ClassInfo.PathName
238       Ветка препроцессора — #if WITH_EDITOR
239         Возвращает SNew(SHyperlink) .Text(FText::FromString(ClassName)) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallText")) .ToolTipText(FText::Format(LOCTEXT("ClassHyperlinkTooltipFormat", "Open class '{0}'"), FText::FromString(ClassPathName))) .OnNavigate_Lambda([ClassName, ClassPathName]() { if (UClass* FoundClass = UClass::TryFindTypeSlow<UClass>(ClassName)) { if (FoundClass->IsNative()) { // for native classes navigatte to source code FSourceCodeNavigation::NavigateToClass(FoundClass); } } // for non-native classes, try opening the asset GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ClassPathName); })
258         Ветка препроцессора — #else
259           Возвращает SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .Text(FText::FromString(ClassName)) .ToolTipText(FText::FromString(ClassPathName)) .HighlightText(InHighlightText)
269   Ветка EAnimNodeValueType::AnimNode
271     Объявляет — const FGameplayProvider* GameplayProvider = InAnalysisSession.ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
272     Объявляет — const FAnimationProvider* AnimationProvider = InAnalysisSession.ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
274     Если (GameplayProvider && AnimationProvider)
276       Объявляет — FString AnimNodeName;
277       Объявляет — int32 AnimNodeId = INDEX_NONE;
278       Объявляет — FString AnimInstanceClassPathName;
280       Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
281       Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
283       Объявляет — const FAnimNodeInfo* AnimNodeInfo = AnimationProvider->FindAnimNodeInfo(InValue.AnimNode.Value, InValue.AnimNode.AnimInstanceId);
284       Объявляет — const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(InValue.AnimNode.AnimInstanceId);
285       Объявляет — const FClassInfo* AnimInstanceClassInfo = ObjectInfo ? GameplayProvider->FindClassInfo(ObjectInfo->ClassId) : nullptr;
287       Если (AnimNodeInfo && ObjectInfo && AnimInstanceClassInfo)
289         Записывает в AnimNodeName значение AnimNodeInfo->Name
290         Записывает в AnimNodeId значение AnimNodeInfo->Id
291         Записывает в AnimInstanceClassPathName значение AnimInstanceClassInfo->PathName
295       Если (AnimNodeId != INDEX_NONE)
297         Ветка препроцессора — #if WITH_EDITOR
298           Возвращает SNew(SHyperlink) .Text(FText::FromString(AnimNodeName)) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallText")) .ToolTipText(FText::Format(LOCTEXT("NodeHyperlinkTooltipFormat", "Open node '{0}'"), FText::FromString(AnimNodeName))) .OnNavigate_Lambda([AnimNodeId, AnimInstanceClassPathName, InValue]() { TSoftObjectPtr<UAnimBlueprintGeneratedClass> InstanceClass; InstanceClass = FSoftObjectPath(AnimInstanceClassPathName); if (InstanceClass.LoadSynchronous()) { if (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(InstanceClass.Get()->ClassGeneratedBy)) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimBlueprint); if (IAnimationBlueprintEditor* AnimBlueprintEditor = static_cast<IAnimationBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AnimBlueprint, true))) { int32 AnimNodeIndex = InstanceClass.Get()->GetAnimNodeProperties().Num() - AnimNodeId - 1; TWeakObjectPtr<const UEdGraphNode>* GraphNode = InstanceClass.Get()->AnimBlueprintDebugData.NodePropertyIndexToNodeMap.Find(AnimNodeIndex); if (GraphNode != nullptr && GraphNode->Get()) { AnimBlueprintEditor->JumpToHyperlink(GraphNode->Get()); } } } } })
326           Ветка препроцессора — #else
327             Возвращает SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .Text(FText::FromString(AnimNodeName)) .ToolTipText(FText::FromString(AnimNodeName)) .HighlightText(InHighlightText)
337     Выходит из ближайшего цикла или switch — break;
340 Возвращает SNullWidget::NullWidget
```

<a id="sym-63417"></a>

## SVariantValueView::MakeVariantValueWidget::__anon401f80100102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 175 · function

```
SVariantValueView::MakeVariantValueWidget::__anon401f80100102()
```

Лямбда AST · строки 175–212

```
174 Захват лямбды — [ObjectPathName, InValue]
176 Объявляет — UObject* Asset = nullptr;
178 Объявляет — FString PackagePathString = FPackageName::ObjectPathToPackageName(ObjectPathName);
180 Объявляет — UPackage* Package = LoadPackage(NULL, ToCStr(PackagePathString), LOAD_NoRedirects);
181 Если (Package)
183   Вызывает Package->FullyLoad()
185   Объявляет — FString AssetName = FPaths::GetBaseFilename(ObjectPathName);
186   Записывает в Asset значение FindObject<UObject>(Package, *AssetName)
188 Иначе
191   Записывает в Asset значение FindObject<UObject>(nullptr, *ObjectPathName)
194 Если (Asset != nullptr)
196   Если (UAssetEditorSubsystem* AssetEditorSS = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
198     Вызывает AssetEditorSS->OpenEditorForAsset(Asset)
199     Если (IAssetEditorInstance* Editor = AssetEditorSS->FindEditorForAsset(Asset, true))
201       Если (Editor->GetEditorName()=="AnimationEditor")
203         Объявляет — IAnimationEditor* AnimationEditor = static_cast<IAnimationEditor*>(Editor);
204         Объявляет — UDebugSkelMeshComponent* PreviewComponent = AnimationEditor->GetPersonaToolkit()->GetPreviewMeshComponent();
205         Вызывает PreviewComponent->PreviewInstance->SetPosition(InValue.Object.PlaybackTime)
206         Вызывает PreviewComponent->PreviewInstance->SetPlaying(false)
207         Вызывает PreviewComponent->PreviewInstance->SetBlendSpacePosition(FVector(InValue.Object.BlendX, InValue.Object.BlendY, 0.0f))
```

<a id="sym-63418"></a>

## SVariantValueView::MakeVariantValueWidget::__anon401f80100202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 245 · function

```
SVariantValueView::MakeVariantValueWidget::__anon401f80100202()
```

Лямбда AST · строки 245–257

```
244 Захват лямбды — [ClassName, ClassPathName]
246 Если (UClass* FoundClass = UClass::TryFindTypeSlow<UClass>(ClassName))
248   Если (FoundClass->IsNative())
251     Вызывает FSourceCodeNavigation::NavigateToClass(FoundClass)
256 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ClassPathName)
```

<a id="sym-63419"></a>

## SVariantValueView::MakeVariantValueWidget::__anon401f80100302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 304 · function

```
SVariantValueView::MakeVariantValueWidget::__anon401f80100302()
```

Лямбда AST · строки 304–325

```
303 Захват лямбды — [AnimNodeId, AnimInstanceClassPathName, InValue]
305 Объявляет — TSoftObjectPtr<UAnimBlueprintGeneratedClass> InstanceClass;
306 Записывает в InstanceClass значение FSoftObjectPath(AnimInstanceClassPathName)
308 Если (InstanceClass.LoadSynchronous())
310   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(InstanceClass.Get()->ClassGeneratedBy))
312     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimBlueprint)
314     Если (IAnimationBlueprintEditor* AnimBlueprintEditor = static_cast<IAnimationBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AnimBlueprint, true)))
316       Объявляет — int32 AnimNodeIndex = InstanceClass.Get()->GetAnimNodeProperties().Num() - AnimNodeId - 1;
317       Объявляет — TWeakObjectPtr<const UEdGraphNode>* GraphNode = InstanceClass.Get()->AnimBlueprintDebugData.NodePropertyIndexToNodeMap.Find(AnimNodeIndex);
318       Если (GraphNode != nullptr && GraphNode->Get())
320         Вызывает AnimBlueprintEditor->JumpToHyperlink(GraphNode->Get())
```

<a id="sym-63420"></a>

## SVariantValueNode::SLATE_BEGIN_ARGS

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 347 · function

```
SVariantValueNode::SLATE_BEGIN_ARGS(SVariantValueNode)
```

AST · строки 347–347

```
347 Пустое тело функции.
```

<a id="sym-63421"></a>

## SVariantValueNode::SLATE_ATTRIBUTE

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 349 · function

```
SVariantValueNode::SLATE_ATTRIBUTE(FText,HighlightText)
```

Границы Ctags · строки 349–365

```
355 Записывает в Node значение InNode
356 Записывает в AnalysisSession значение &InAnalysisSession
357 Записывает в HighlightText значение InArgs._HighlightText
358 Записывает в OnMouseButtonDownOnVariantValueNode значение InArgs._OnMouseButtonDownOnVariantValueNode
360 Вызывает SMultiColumnTableRow<TSharedRef<FVariantTreeNode>>::Construct( FSuperRowType::FArguments() .Padding(1.0f), InOwnerTable )
```

<a id="sym-63422"></a>

## SVariantValueNode::OnMouseButtonDown

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 367 · function

```
FReply SVariantValueNode::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 367–373

```
369 Вызывает OnMouseButtonDownOnVariantValueNode.ExecuteIfBound(Node, MouseEvent)
372 Возвращает FReply::Unhandled()
```

<a id="sym-63423"></a>

## SVariantValueNode::GenerateWidgetForColumn

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 376 · function

```
TSharedRef<SWidget> SVariantValueNode::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 376–423

```
378 Объявляет — const bool bIsRoot = !Node->GetParent().IsValid();
380 Если (InColumnName == VariantColumns::Name)
382   Возвращает SNew(SBorder) .BorderImage(bIsRoot ? FGameplayInsightsStyle::Get().GetBrush("SchematicViewRootLeft") : FCoreStyle::Get().GetBrush("NoBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(6, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(4) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle(bIsRoot ? "ExpandableArea.TitleFont" : "SmallFont")) .Text(Node->GetName()) .HighlightText(HighlightText) ] ]
406 Иначе
406   Если (InColumnName == VariantColumns::Value)
408     Возвращает SNew(SBorder) .BorderImage(bIsRoot ? FGameplayInsightsStyle::Get().GetBrush("SchematicViewRootMid") : FCoreStyle::Get().GetBrush("NoBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SVariantValueView::MakeVariantValueWidget(*AnalysisSession, Node->GetValue(), HighlightText) ] ]
422 Возвращает SNullWidget::NullWidget
```

<a id="sym-63424"></a>

## SVariantValueView::Construct

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 431 · function

```
void SVariantValueView::Construct(const FArguments & InArgs,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 431–487

```
433 Записывает в OnGetVariantValues значение InArgs._OnGetVariantValues
434 Записывает в OnMouseButtonDownOnVariantValue значение InArgs._OnMouseButtonDownOnVariantValue
436 Записывает в AnalysisSession значение &InAnalysisSession
437 Записывает в bNeedsRefresh значение false
438 Записывает в bRecordExpansion значение true
440 Записывает в TextFilter значение MakeShared<FTextFilterExpressionEvaluator>(ETextFilterExpressionEvaluatorMode::BasicString)
442 Записывает в VariantTreeView значение SNew(STreeView<TSharedRef<FVariantTreeNode>>) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow(this, &SVariantValueView::HandleGeneratePropertyRow) .OnGetChildren(this, &SVariantValueView::HandleGetPropertyChildren) .OnExpansionChanged(this, &SVariantValueView::HandleExpansionChanged) .OnContextMenuOpening(InArgs._OnContextMenuOpening) .TreeItemsSource(&FilteredNodes) .HeaderRow( SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) +SHeaderRow::Column(VariantColumns::Name) .DefaultLabel(LOCTEXT("ValueNameColumn", "Name")) +SHeaderRow::Column(VariantColumns::Value) .DefaultLabel(LOCTEXT("ValueValueColumn", "Value")) )
457 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SSearchBox) .OnTextChanged_Lambda([this](const FText& InText){ FilterText = InText; RefreshFilter(); }) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBorder, VariantTreeView.ToSharedRef()) [ VariantTreeView.ToSharedRef() ] ] ]
476 Вызывает RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateLambda([this](double InCurrentTime, float InDeltaTime) { if(bNeedsRefresh) { RefreshNodes(); bNeedsRefresh = false; } return EActiveTimerReturnType::Continue; }))
486 Вызывает BindCommands()
```

<a id="sym-63425"></a>

## SVariantValueView::Construct::__anon401f80100402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 464 · function

```
SVariantValueView::Construct::__anon401f80100402(const FText& InText)
```

Лямбда AST · строки 464–464

```
464 Захват лямбды — [this]
464 Записывает в FilterText значение InText
464 Вызывает RefreshFilter()
```

<a id="sym-63426"></a>

## SVariantValueView::Construct::__anon401f80100502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 477 · function

```
SVariantValueView::Construct::__anon401f80100502(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 477–484

```
476 Захват лямбды — [this]
478 Если (bNeedsRefresh)
480   Вызывает RefreshNodes()
481   Записывает в bNeedsRefresh значение false
483 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-63427"></a>

## SVariantValueView::BindCommands

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 489 · function

```
void SVariantValueView::BindCommands()
```

AST · строки 489–496

```
491 Записывает в CommandList значение MakeShared<FUICommandList>()
493 Вызывает CommandList->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SVariantValueView::HandleCopy), FCanExecuteAction::CreateSP(this, &SVariantValueView::CanCopy))
```

<a id="sym-63428"></a>

## SVariantValueView::OnKeyDown

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 498 · function

```
FReply SVariantValueView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 498–506

```
500 Если (CommandList->ProcessCommandBindings(InKeyEvent))
502   Возвращает FReply::Handled()
505 Возвращает FReply::Unhandled()
```

<a id="sym-63429"></a>

## SVariantValueView::HandleGeneratePropertyRow

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 508 · function

```
TSharedRef<ITableRow> SVariantValueView::HandleGeneratePropertyRow(TSharedRef<FVariantTreeNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 508–517

```
510 Возвращает SNew(SVariantValueNode, OwnerTable, Item, *AnalysisSession) .HighlightText(MakeAttributeLambda([this](){ return FilterText; })) .OnMouseButtonDownOnVariantValueNode_Lambda([this](const TSharedPtr<FVariantTreeNode> & InVariantValueNode, const FPointerEvent & InPointerEvent) { OnMouseButtonDownOnVariantValue.ExecuteIfBound(InVariantValueNode, Frame, InPointerEvent); })
```

<a id="sym-63430"></a>

## SVariantValueView::HandleGeneratePropertyRow::__anon401f80100602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 512 · function

```
SVariantValueView::HandleGeneratePropertyRow::__anon401f80100602()
```

Лямбда AST · строки 512–512

```
512 Захват лямбды — [this]
512 Возвращает FilterText
```

<a id="sym-63431"></a>

## SVariantValueView::HandleGeneratePropertyRow::__anon401f80100702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 514 · function

```
SVariantValueView::HandleGeneratePropertyRow::__anon401f80100702(const TSharedPtr<FVariantTreeNode> & InVariantValueNode, const FPointerEvent & InPointerEvent)
```

Лямбда AST · строки 514–516

```
513 Захват лямбды — [this]
515 Вызывает OnMouseButtonDownOnVariantValue.ExecuteIfBound(InVariantValueNode, Frame, InPointerEvent)
```

<a id="sym-63432"></a>

## SVariantValueView::HandleGetPropertyChildren

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 519 · function

```
void SVariantValueView::HandleGetPropertyChildren(TSharedRef<FVariantTreeNode> InItem,TArray<TSharedRef<FVariantTreeNode>> & OutChildren)
```

AST · строки 519–528

```
521 Перебор — for(const TSharedRef<FVariantTreeNode>& Child : InItem->GetChildren())
523   Если (Child->GetFilterState() != EVariantTreeNodeFilterState::Hidden)
525     Вызывает OutChildren.Add(Child)
```

<a id="sym-63433"></a>

## SVariantValueView::HandleExpansionChanged

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 530 · function

```
void SVariantValueView::HandleExpansionChanged(TSharedRef<FVariantTreeNode> InItem,bool bInExpanded)
```

AST · строки 530–546

```
532 Если (bRecordExpansion)
534   Если (InItem->GetId() != INDEX_NONE)
536     Если (bInExpanded)
538       Вызывает ExpandedIds.Add(InItem->GetId())
540     Иначе
542       Вызывает ExpandedIds.Remove(InItem->GetId())
```

<a id="sym-63434"></a>

## SVariantValueView::RefreshExpansionRecursive

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 548 · function

```
void SVariantValueView::RefreshExpansionRecursive(const TSharedRef<FVariantTreeNode> & InVariantTreeNode)
```

AST · строки 548–556

```
550 Перебор — for(const TSharedRef<FVariantTreeNode>& ChildNode : InVariantTreeNode->GetChildren())
552   Вызывает VariantTreeView->SetItemExpansion(ChildNode, ExpandedIds.Contains(ChildNode->GetId()))
554   Вызывает RefreshExpansionRecursive(ChildNode)
```

<a id="sym-63435"></a>

## SVariantValueView::RefreshNodes

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 558 · function

```
void SVariantValueView::RefreshNodes()
```

AST · строки 558–573

```
560 Вызывает VariantTreeNodes.Reset()
562 Вызывает OnGetVariantValues.ExecuteIfBound(Frame, VariantTreeNodes)
564 Если (VariantTreeNodes.Num() > 0)
566   Перебор — for(const TSharedRef<FVariantTreeNode>& VariantTreeNode : VariantTreeNodes)
568     Вызывает RefreshExpansionRecursive(VariantTreeNode)
572 Вызывает RefreshFilter()
```

<a id="sym-63436"></a>

## FVariantValueViewFilterContext::FVariantValueViewFilterContext

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 579 · function

```
FVariantValueViewFilterContext::FVariantValueViewFilterContext(const FString & InString)
```

AST · строки 579–582

```
580 Инициализирует — : String(InString)
581 Пустое тело функции.
```

<a id="sym-63437"></a>

## FVariantValueViewFilterContext::TestBasicStringExpression

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 584 · function

```
bool FVariantValueViewFilterContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

Возвращает результат TextFilterUtils::TestBasicStringExpression с аргументами String, InValue, InTextComparisonMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 584–587

```
586 Возвращает TextFilterUtils::TestBasicStringExpression(String, InValue, InTextComparisonMode)
```

<a id="sym-63438"></a>

## FVariantValueViewFilterContext::TestComplexExpression

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 589 · function

```
bool FVariantValueViewFilterContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 589–592

```
591 Возвращает false
```

<a id="sym-63439"></a>

## SVariantValueView::RefreshFilter_Helper

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 598 · function

```
EVariantTreeNodeFilterState SVariantValueView::RefreshFilter_Helper(const TSharedRef<FVariantTreeNode> & InNode)
```

AST · строки 598–632

```
600 Вызывает InNode->SetFilterState(EVariantTreeNodeFilterState::Hidden)
602 Перебор — for(const TSharedRef<FVariantTreeNode>& ChildNode : InNode->GetChildren())
604   Объявляет — EVariantTreeNodeFilterState ChildFilterState = RefreshFilter_Helper(ChildNode);
605   Вызывает InNode->SetFilterState(FMath::Max(ChildFilterState, InNode->GetFilterState()))
608 Если (InNode->GetFilterState() == EVariantTreeNodeFilterState::Hidden)
610   Если (FilterText.IsEmpty())
612     Вызывает InNode->SetFilterState(EVariantTreeNodeFilterState::Visible)
614   Иначе
614     Если (TextFilter->TestTextFilter(FVariantValueViewFilterContext(InNode->GetName().ToString())) || TextFilter->TestTextFilter(FVariantValueViewFilterContext(InNode->GetValueAsString(*AnalysisSession))))
617       Вызывает InNode->SetFilterState(EVariantTreeNodeFilterState::Highlighted)
619     Иначе
621       Вызывает InNode->SetFilterState(EVariantTreeNodeFilterState::Hidden)
626 Объявляет — TGuardValue<bool> GuardValue(bRecordExpansion, false);
627 Объявляет — bool bAutoExpand = !FilterText.IsEmpty() && InNode->GetFilterState() == EVariantTreeNodeFilterState::Highlighted;
628 Вызывает VariantTreeView->SetItemExpansion(InNode, bAutoExpand)
631 Возвращает InNode->GetFilterState()
```

<a id="sym-63440"></a>

## SVariantValueView::RefreshFilter

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 634 · function

```
void SVariantValueView::RefreshFilter()
```

AST · строки 634–662

```
636 Вызывает FilteredNodes.Reset()
638 Вызывает TextFilter->SetFilterText(FilterText)
640 Перебор — for(const TSharedRef<FVariantTreeNode>& VariantTreeNode : VariantTreeNodes)
642   Объявляет — EVariantTreeNodeFilterState FilterState = RefreshFilter_Helper(VariantTreeNode);
643   Если (FilterState != EVariantTreeNodeFilterState::Hidden)
645     Вызывает FilteredNodes.Add(VariantTreeNode)
649   Вызывает VariantTreeView->SetItemExpansion(VariantTreeNode, true)
652 Если (FilterText.IsEmpty())
655   Перебор — for (const TSharedRef<FVariantTreeNode>& VariantTreeNode : VariantTreeNodes)
657     Вызывает RefreshExpansionRecursive(VariantTreeNode)
661 Вызывает VariantTreeView->RequestTreeRefresh()
```

<a id="sym-63441"></a>

## SVariantValueView::CopyHelper

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 664 · function

```
void SVariantValueView::CopyHelper(const TSharedRef<FVariantTreeNode> & InNode,TStringBuilder<512> & InOutStringBuilder)
```

AST · строки 664–680

```
666 Если (InNode->GetFilterState() != EVariantTreeNodeFilterState::Hidden && VariantTreeView->IsItemSelected(InNode))
668   Объявляет — const TCHAR* ExpansionString = TEXT(" ");
669   Если (InNode->GetChildren().Num() > 0)
671     Записывает в ExpansionString значение VariantTreeView->IsItemExpanded(InNode) ? TEXT("+") : TEXT("-")
673   Вызывает InOutStringBuilder.Appendf(TEXT("%s %s\t\t%s\r\n"), ExpansionString, *InNode->GetName().ToString(), *InNode->GetValueAsString(*AnalysisSession))
676 Перебор — for (const TSharedRef<FVariantTreeNode>& ChildNode : InNode->GetChildren())
678   Вызывает CopyHelper(ChildNode, InOutStringBuilder)
```

<a id="sym-63442"></a>

## SVariantValueView::HandleCopy

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 682 · function

```
void SVariantValueView::HandleCopy()
```

AST · строки 682–691

```
684 Объявляет — TStringBuilder<512> StringBuilder;
685 Перебор — for (const TSharedRef<FVariantTreeNode>& VariantTreeNode : FilteredNodes)
687   Вызывает CopyHelper(VariantTreeNode, StringBuilder)
690 Вызывает FPlatformApplicationMisc::ClipboardCopy(StringBuilder.GetData())
```

<a id="sym-63443"></a>

## SVariantValueView::CanCopy

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.cpp, строка 693 · function

```
bool SVariantValueView::CanCopy() const
```

AST · строки 693–696

```
695 Возвращает VariantTreeView->GetNumItemsSelected() > 0
```

<a id="sym-63444"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 19 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnGetVariantValues,const TraceServices::FFrame &,TArray<TSharedRef<FVariantTreeNode>> &)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetVariantValues,const TraceServices::FFrame &,TArray<TSharedRef<FVariantTreeNode>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-63445"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 20 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnMouseButtonDownOnVariantValue,const TSharedPtr<FVariantTreeNode> &,const TraceServices::FFrame &,const FPointerEvent &)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMouseButtonDownOnVariantValue,const TSharedPtr<FVariantTreeNode> &,const TraceServices::FFrame &,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-63446"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 21 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnMouseButtonDownOnVariantValueNode,const TSharedPtr<FVariantTreeNode> &,const FPointerEvent &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMouseButtonDownOnVariantValueNode,const TSharedPtr<FVariantTreeNode> &,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-63447"></a>

## SVariantValueView::SLATE_BEGIN_ARGS

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 26 · function

```
SVariantValueView::SLATE_BEGIN_ARGS(SVariantValueView)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-63448"></a>

## SVariantValueView::SLATE_EVENT

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 28 · prototype

```
SVariantValueView::SLATE_EVENT(FOnGetVariantValues,OnGetVariantValues)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-63449"></a>

## SVariantValueView::RequestRefresh

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 36 · function

```
void SVariantValueView::RequestRefresh(const TraceServices::FFrame & InFrame)
```

AST · строки 36–36

```
36 Записывает в Frame значение InFrame
36 Записывает в bNeedsRefresh значение true
```

<a id="sym-63450"></a>

## SVariantValueView::GetFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 39 · function

```
const TraceServices::FFrame & SVariantValueView::GetFrame() const
```

Границы Ctags · строки 39–39

```
39 Возвращает Frame
```

<a id="sym-63451"></a>

## SVariantValueView::GetAnalysisSession

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 42 · function

```
const TraceServices::IAnalysisSession & SVariantValueView::GetAnalysisSession() const
```

Границы Ctags · строки 42–42

```
42 Возвращает *AnalysisSession
```

<a id="sym-63452"></a>

## SVariantValueView::MakeVariantValueWidget

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 45 · prototype

```
TSharedRef<SWidget> SVariantValueView::MakeVariantValueWidget(const TraceServices::IAnalysisSession & InAnalysisSession,const FVariantValue & InValue,const TAttribute<FText> & InHighlightText)
```

[Разбор связанной реализации](symbols-0064.md#sym-63416)

Комментарий исходника

```
@return New Widget for the given Variant Value
```

<a id="sym-63453"></a>

## SVariantValueView::OnKeyDown

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 49 · prototype

```
FReply SVariantValueView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0064.md#sym-63428)

Комментарий исходника

```
SWidget interface
```

<a id="sym-63454"></a>

## SVariantValueView::BindCommands

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 52 · prototype

```
void SVariantValueView::BindCommands()
```

[Разбор связанной реализации](symbols-0064.md#sym-63427)

Комментарий исходника

```
Bind commands to actions
```

<a id="sym-63455"></a>

## SVariantValueView::HandleGeneratePropertyRow

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 55 · prototype

```
TSharedRef<ITableRow> SVariantValueView::HandleGeneratePropertyRow(TSharedRef<FVariantTreeNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0064.md#sym-63429)

Комментарий исходника

```
Generate a row widget for a property item
```

<a id="sym-63456"></a>

## SVariantValueView::HandleGetPropertyChildren

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 58 · prototype

```
void SVariantValueView::HandleGetPropertyChildren(TSharedRef<FVariantTreeNode> InItem,TArray<TSharedRef<FVariantTreeNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-0064.md#sym-63432)

Комментарий исходника

```
Get the children of a property item
```

<a id="sym-63457"></a>

## SVariantValueView::HandleExpansionChanged

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 61 · prototype

```
void SVariantValueView::HandleExpansionChanged(TSharedRef<FVariantTreeNode> InItem,bool bInExpanded)
```

[Разбор связанной реализации](symbols-0064.md#sym-63433)

Комментарий исходника

```
Persist expansion state when it changes
```

<a id="sym-63458"></a>

## SVariantValueView::RefreshNodes

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 64 · prototype

```
void SVariantValueView::RefreshNodes()
```

[Разбор связанной реализации](symbols-0064.md#sym-63435)

Комментарий исходника

```
Refresh the nodes
```

<a id="sym-63459"></a>

## SVariantValueView::RefreshFilter_Helper

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 67 · prototype

```
EVariantTreeNodeFilterState SVariantValueView::RefreshFilter_Helper(const TSharedRef<FVariantTreeNode> & InNode)
```

[Разбор связанной реализации](symbols-0064.md#sym-63439)

Комментарий исходника

```
Helper function for RefreshFilter()
```

<a id="sym-63460"></a>

## SVariantValueView::RefreshFilter

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 70 · prototype

```
void SVariantValueView::RefreshFilter()
```

[Разбор связанной реализации](symbols-0064.md#sym-63440)

Комментарий исходника

```
Refresh the filtered nodes
```

<a id="sym-63461"></a>

## SVariantValueView::RefreshExpansionRecursive

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 73 · prototype

```
void SVariantValueView::RefreshExpansionRecursive(const TSharedRef<FVariantTreeNode> & InVariantTreeNode)
```

[Разбор связанной реализации](symbols-0064.md#sym-63434)

Комментарий исходника

```
Refresh node expansion state
```

<a id="sym-63462"></a>

## SVariantValueView::CopyHelper

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 76 · prototype

```
void SVariantValueView::CopyHelper(const TSharedRef<FVariantTreeNode> & InNode,TStringBuilder<512> & InOutStringBuilder)
```

[Разбор связанной реализации](symbols-0064.md#sym-63441)

Комментарий исходника

```
Recursive helper function for copying
```

<a id="sym-63463"></a>

## SVariantValueView::HandleCopy

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 79 · prototype

```
void SVariantValueView::HandleCopy()
```

[Разбор связанной реализации](symbols-0064.md#sym-63442)

Комментарий исходника

```
Handle Ctrl+C
```

<a id="sym-63464"></a>

## SVariantValueView::CanCopy

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SVariantValueView.h, строка 82 · prototype

```
bool SVariantValueView::CanCopy() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63443)

Комментарий исходника

```
Check if copy can occur
```

<a id="sym-63465"></a>

## INSIGHTS_IMPLEMENT_RTTI

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 20 · function

```
INSIGHTS_IMPLEMENT_RTTI(FSkeletalMeshCurvesTrack)
```

Границы Ctags · строки 20–26

```
25 Пустое тело функции.
```

<a id="sym-63466"></a>

## FSkeletalMeshCurvesTrack::AddAllSeries

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 28 · function

```
void FSkeletalMeshCurvesTrack::AddAllSeries()
```

AST · строки 28–71

```
30 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
32 Объявляет — bool bFirstSeries = AllSeries.Num() == 0;
33 Если (AnimationProvider)
35   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
37   Вызывает AnimationProvider->EnumerateSkeletalMeshCurveIds(GetGameplayTrack().GetObjectId(), [this, &bFirstSeries, &AnimationProvider](uint32 InCurveId) { if(!AllSeries.ContainsByPredicate([InCurveId](const TSharedPtr<FGraphSeries>& InSeries){ return StaticCastSharedPtr<FSkeletalMeshCurveSeries>(InSeries)->CurveId == InCurveId; })) { auto MakeCurveSeriesColor = [](uint32 InSeed, bool bInLine) { FRandomStream Stream(InSeed); const uint8 Hue = (uint8)(Stream.FRand() * 255.0f); const uint8 SatVal = bInLine ? 196 : 128; return FLinearColor::MakeFromHSV8(Hue, SatVal, SatVal); }; TSharedRef<FSkeletalMeshCurveSeries> Series = MakeShared<FSkeletalMeshCurveSeries>(); const TCHAR* CurveName = AnimationProvider->GetName(InCurveId); Series->SetName(CurveName); Series->SetDescription(FText::Format(LOCTEXT("CurveNameFormat", "Values for curve '{0}'"), FText::FromString(CurveName))); const FLinearColor LineColor = MakeCurveSeriesColor(InCurveId, true); const FLinearColor FillColor = MakeCurveSeriesColor(InCurveId, false); Series->SetColor(LineColor, LineColor, FillColor); Series->CurveId = InCurveId; Series->SetVisibility(bFirstSeries); Series->SetBaselineY(25.0f); Series->SetScaleY(20.0f); Series->EnableAutoZoom(); AllSeries.Add(Series); bFirstSeries = false; } })
```

<a id="sym-63467"></a>

## FSkeletalMeshCurvesTrack::AddAllSeries::__anonb66b41df0102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 38 · function

```
FSkeletalMeshCurvesTrack::AddAllSeries::__anonb66b41df0102(uint32 InCurveId)
```

Лямбда AST · строки 38–69

```
37 Захват лямбды — [this, &bFirstSeries, &AnimationProvider]
39 Если (!AllSeries.ContainsByPredicate([InCurveId](const TSharedPtr<FGraphSeries>& InSeries){ return StaticCastSharedPtr<FSkeletalMeshCurveSeries>(InSeries)->CurveId == InCurveId; }))
41   Объявляет — auto MakeCurveSeriesColor = [](uint32 InSeed, bool bInLine) { FRandomStream Stream(InSeed); const uint8 Hue = (uint8)(Stream.FRand() * 255.0f); const uint8 SatVal = bInLine ? 196 : 128; return FLinearColor::MakeFromHSV8(Hue, SatVal, SatVal); };
49   Объявляет — TSharedRef<FSkeletalMeshCurveSeries> Series = MakeShared<FSkeletalMeshCurveSeries>();
51   Объявляет — const TCHAR* CurveName = AnimationProvider->GetName(InCurveId);
53   Вызывает Series->SetName(CurveName)
54   Вызывает Series->SetDescription(FText::Format(LOCTEXT("CurveNameFormat", "Values for curve '{0}'"), FText::FromString(CurveName)))
56   Объявляет — const FLinearColor LineColor = MakeCurveSeriesColor(InCurveId, true);
57   Объявляет — const FLinearColor FillColor = MakeCurveSeriesColor(InCurveId, false);
58   Вызывает Series->SetColor(LineColor, LineColor, FillColor)
60   Записывает в Series->CurveId значение InCurveId
61   Вызывает Series->SetVisibility(bFirstSeries)
62   Вызывает Series->SetBaselineY(25.0f)
63   Вызывает Series->SetScaleY(20.0f)
64   Вызывает Series->EnableAutoZoom()
65   Вызывает AllSeries.Add(Series)
67   Записывает в bFirstSeries значение false
```

<a id="sym-63468"></a>

## FSkeletalMeshCurvesTrack::AddAllSeries::__anonb66b41df0102::__anonb66b41df0202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 39 · function

```
FSkeletalMeshCurvesTrack::AddAllSeries::__anonb66b41df0102::__anonb66b41df0202(const TSharedPtr<FGraphSeries>& InSeries)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — [InCurveId]
39 Возвращает StaticCastSharedPtr<FSkeletalMeshCurveSeries>(InSeries)->CurveId == InCurveId
```

<a id="sym-63469"></a>

## FSkeletalMeshCurvesTrack::AddAllSeries::__anonb66b41df0102::__anonb66b41df0302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 42 · function

```
FSkeletalMeshCurvesTrack::AddAllSeries::__anonb66b41df0102::__anonb66b41df0302(uint32 InSeed, bool bInLine)
```

Лямбда AST · строки 42–47

```
41 Захват лямбды — []
43 Объявляет — FRandomStream Stream(InSeed);
44 Объявляет — const uint8 Hue = (uint8)(Stream.FRand() * 255.0f);
45 Объявляет — const uint8 SatVal = bInLine ? 196 : 128;
46 Возвращает FLinearColor::MakeFromHSV8(Hue, SatVal, SatVal)
```

<a id="sym-63470"></a>

## FSkeletalMeshCurvesTrack::UpdateSeriesBounds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 73 · function

```
bool FSkeletalMeshCurvesTrack::UpdateSeriesBounds(FGameplayGraphSeries & InSeries,const FTimingTrackViewport & InViewport)
```

AST · строки 73–106

```
75 Объявляет — bool bFoundEvents = false;
77 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
79 Если (AnimationProvider)
81   Объявляет — FSkeletalMeshCurveSeries& CurveSeries = *static_cast<FSkeletalMeshCurveSeries*>(&InSeries);
83   Записывает в CurveSeries.CurrentMin значение 0.0f
84   Записывает в CurveSeries.CurrentMax значение 0.0f
86   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
87   Вызывает AnimationProvider->ReadSkeletalMeshPoseTimeline(GetGameplayTrack().GetObjectId(), [&bFoundEvents, &InViewport, &CurveSeries, &AnimationProvider](const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves) { InTimeline.EnumerateEvents(InViewport.GetStartTime(), InViewport.GetEndTime(), [&bFoundEvents, &CurveSeries, &AnimationProvider](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { AnimationProvider->EnumerateSkeletalMeshCurves(InMessage, [&bFoundEvents, &CurveSeries](const FSkeletalMeshNamedCurve& InCurve) { if(InCurve.Id == CurveSeries.CurveId) { CurveSeries.CurrentMin = FMath::Min(CurveSeries.CurrentMin, InCurve.Value); CurveSeries.CurrentMax = FMath::Max(CurveSeries.CurrentMax, InCurve.Value); bFoundEvents = true; } }); return TraceServices::EEventEnumerate::Continue; }); })
105 Возвращает bFoundEvents
```

<a id="sym-63471"></a>

## FSkeletalMeshCurvesTrack::UpdateSeriesBounds::__anonb66b41df0402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 88 · function

```
FSkeletalMeshCurvesTrack::UpdateSeriesBounds::__anonb66b41df0402(const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves)
```

Лямбда AST · строки 88–102

```
87 Захват лямбды — [&bFoundEvents, &InViewport, &CurveSeries, &AnimationProvider]
89 Вызывает InTimeline.EnumerateEvents(InViewport.GetStartTime(), InViewport.GetEndTime(), [&bFoundEvents, &CurveSeries, &AnimationProvider](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { AnimationProvider->EnumerateSkeletalMeshCurves(InMessage, [&bFoundEvents, &CurveSeries](const FSkeletalMeshNamedCurve& InCurve) { if(InCurve.Id == CurveSeries.CurveId) { CurveSeries.CurrentMin = FMath::Min(CurveSeries.CurrentMin, InCurve.Value); CurveSeries.CurrentMax = FMath::Max(CurveSeries.CurrentMax, InCurve.Value); bFoundEvents = true; } }); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-63472"></a>

## FSkeletalMeshCurvesTrack::UpdateSeriesBounds::__anonb66b41df0402::__anonb66b41df0502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 90 · function

```
FSkeletalMeshCurvesTrack::UpdateSeriesBounds::__anonb66b41df0402::__anonb66b41df0502(double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage)
```

Лямбда AST · строки 90–101

```
89 Захват лямбды — [&bFoundEvents, &CurveSeries, &AnimationProvider]
91 Вызывает AnimationProvider->EnumerateSkeletalMeshCurves(InMessage, [&bFoundEvents, &CurveSeries](const FSkeletalMeshNamedCurve& InCurve) { if(InCurve.Id == CurveSeries.CurveId) { CurveSeries.CurrentMin = FMath::Min(CurveSeries.CurrentMin, InCurve.Value); CurveSeries.CurrentMax = FMath::Max(CurveSeries.CurrentMax, InCurve.Value); bFoundEvents = true; } })
100 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-63473"></a>

## FSkeletalMeshCurvesTrack::UpdateSeriesBounds::__anonb66b41df0402::__anonb66b41df0502::__anonb66b41df0602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 92 · function

```
FSkeletalMeshCurvesTrack::UpdateSeriesBounds::__anonb66b41df0402::__anonb66b41df0502::__anonb66b41df0602(const FSkeletalMeshNamedCurve& InCurve)
```

Лямбда AST · строки 92–99

```
91 Захват лямбды — [&bFoundEvents, &CurveSeries]
93 Если (InCurve.Id == CurveSeries.CurveId)
95   Записывает в CurveSeries.CurrentMin значение FMath::Min(CurveSeries.CurrentMin, InCurve.Value)
96   Записывает в CurveSeries.CurrentMax значение FMath::Max(CurveSeries.CurrentMax, InCurve.Value)
97   Записывает в bFoundEvents значение true
```

<a id="sym-63474"></a>

## FSkeletalMeshCurvesTrack::UpdateSeries

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 108 · function

```
void FSkeletalMeshCurvesTrack::UpdateSeries(FGameplayGraphSeries & InSeries,const FTimingTrackViewport & InViewport)
```

AST · строки 108–141

```
110 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
112 Если (AnimationProvider)
114   Объявляет — FSkeletalMeshCurveSeries& CurveSeries = *static_cast<FSkeletalMeshCurveSeries*>(&InSeries);
116   Объявляет — FGraphTrackBuilder Builder(*this, CurveSeries, InViewport);
118   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
119   Вызывает AnimationProvider->ReadSkeletalMeshPoseTimeline(GetGameplayTrack().GetObjectId(), [this, &Builder, &InViewport, &CurveSeries, &AnimationProvider](const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves) { int32 FrameCounter = 0; int32 LastFrameWithCurve = 0; InTimeline.EnumerateEvents(InViewport.GetStartTime(), InViewport.GetEndTime(), [this, &FrameCounter, &LastFrameWithCurve, &Builder, &CurveSeries, &AnimationProvider](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { FrameCounter++; AnimationProvider->EnumerateSkeletalMeshCurves(InMessage, [this, &FrameCounter, &LastFrameWithCurve, &Builder, &CurveSeries, &InStartTime, &InEndTime](const FSkeletalMeshNamedCurve& InCurve) { if(InCurve.Id == CurveSeries.CurveId) { Builder.AddEvent(InStartTime, InEndTime - InStartTime, InCurve.Value, LastFrameWithCurve == FrameCounter - 1); LastFrameWithCurve = FrameCounter; } }); return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-63475"></a>

## FSkeletalMeshCurvesTrack::UpdateSeries::__anonb66b41df0702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 120 · function

```
FSkeletalMeshCurvesTrack::UpdateSeries::__anonb66b41df0702(const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves)
```

Лямбда AST · строки 120–139

```
119 Захват лямбды — [this, &Builder, &InViewport, &CurveSeries, &AnimationProvider]
121 Объявляет — int32 FrameCounter = 0;
122 Объявляет — int32 LastFrameWithCurve = 0;
124 Вызывает InTimeline.EnumerateEvents(InViewport.GetStartTime(), InViewport.GetEndTime(), [this, &FrameCounter, &LastFrameWithCurve, &Builder, &CurveSeries, &AnimationProvider](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { FrameCounter++; AnimationProvider->EnumerateSkeletalMeshCurves(InMessage, [this, &FrameCounter, &LastFrameWithCurve, &Builder, &CurveSeries, &InStartTime, &InEndTime](const FSkeletalMeshNamedCurve& InCurve) { if(InCurve.Id == CurveSeries.CurveId) { Builder.AddEvent(InStartTime, InEndTime - InStartTime, InCurve.Value, LastFrameWithCurve == FrameCounter - 1); LastFrameWithCurve = FrameCounter; } }); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-63476"></a>

## FSkeletalMeshCurvesTrack::UpdateSeries::__anonb66b41df0702::__anonb66b41df0802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 125 · function

```
FSkeletalMeshCurvesTrack::UpdateSeries::__anonb66b41df0702::__anonb66b41df0802(double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage)
```

Лямбда AST · строки 125–138

```
124 Захват лямбды — [this, &FrameCounter, &LastFrameWithCurve, &Builder, &CurveSeries, &AnimationProvider]
126 Операция — FrameCounter++
128 Вызывает AnimationProvider->EnumerateSkeletalMeshCurves(InMessage, [this, &FrameCounter, &LastFrameWithCurve, &Builder, &CurveSeries, &InStartTime, &InEndTime](const FSkeletalMeshNamedCurve& InCurve) { if(InCurve.Id == CurveSeries.CurveId) { Builder.AddEvent(InStartTime, InEndTime - InStartTime, InCurve.Value, LastFrameWithCurve == FrameCounter - 1); LastFrameWithCurve = FrameCounter; } })
137 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-63477"></a>

## FSkeletalMeshCurvesTrack::UpdateSeries::__anonb66b41df0702::__anonb66b41df0802::__anonb66b41df0902

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 129 · function

```
FSkeletalMeshCurvesTrack::UpdateSeries::__anonb66b41df0702::__anonb66b41df0802::__anonb66b41df0902(const FSkeletalMeshNamedCurve& InCurve)
```

Лямбда AST · строки 129–136

```
128 Захват лямбды — [this, &FrameCounter, &LastFrameWithCurve, &Builder, &CurveSeries, &InStartTime, &InEndTime]
130 Если (InCurve.Id == CurveSeries.CurveId)
132   Вызывает Builder.AddEvent(InStartTime, InEndTime - InStartTime, InCurve.Value, LastFrameWithCurve == FrameCounter - 1)
134   Записывает в LastFrameWithCurve значение FrameCounter
```

<a id="sym-63478"></a>

## FSkeletalMeshCurvesTrack::InitTooltip

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 143 · function

```
void FSkeletalMeshCurvesTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & HoveredTimingEvent) const
```

AST · строки 143–169

```
145 Объявляет — const FGraphTrackEvent& GraphTrackEvent = *static_cast<const FGraphTrackEvent*>(&HoveredTimingEvent);
147 Объявляет — FTimingEventSearchParameters SearchParameters(HoveredTimingEvent.GetStartTime(), HoveredTimingEvent.GetEndTime(), ETimingEventSearchFlags::StopAtFirstMatch);
149 Вызывает FindSkeletalMeshPoseMessage(SearchParameters, [this, &Tooltip, &GraphTrackEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FSkeletalMeshPoseMessage& InMessage) { Tooltip.ResetContent(); Tooltip.AddTitle(GetName()); const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName); if(AnimationProvider) { TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider); const TCHAR* CurveName = AnimationProvider->GetName(StaticCastSharedRef<const FSkeletalMeshCurveSeries>(GraphTrackEvent.GetSeries())->CurveId); Tooltip.AddNameValueTextLine(LOCTEXT("CurveName", "Curve").ToString(), CurveName); } Tooltip.AddNameValueTextLine(LOCTEXT("EventTime", "Time").ToString(), FText::AsNumber(InFoundStartTime).ToString()); Tooltip.AddNameValueTextLine(LOCTEXT("EventValue", "Value").ToString(), FText::AsNumber(GraphTrackEvent.GetValue()).ToString()); Tooltip.UpdateLayout(); })
```

<a id="sym-63479"></a>

## FSkeletalMeshCurvesTrack::InitTooltip::__anonb66b41df0a02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 150 · function

```
FSkeletalMeshCurvesTrack::InitTooltip::__anonb66b41df0a02(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FSkeletalMeshPoseMessage& InMessage)
```

Лямбда AST · строки 150–168

```
149 Захват лямбды — [this, &Tooltip, &GraphTrackEvent]
151 Вызывает Tooltip.ResetContent()
153 Вызывает Tooltip.AddTitle(GetName())
155 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
156 Если (AnimationProvider)
158   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
159   Объявляет — const TCHAR* CurveName = AnimationProvider->GetName(StaticCastSharedRef<const FSkeletalMeshCurveSeries>(GraphTrackEvent.GetSeries())->CurveId);
161   Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("CurveName", "Curve").ToString(), CurveName)
164 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventTime", "Time").ToString(), FText::AsNumber(InFoundStartTime).ToString())
165 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventValue", "Value").ToString(), FText::AsNumber(GraphTrackEvent.GetValue()).ToString())
167 Вызывает Tooltip.UpdateLayout()
```

<a id="sym-63480"></a>

## FSkeletalMeshCurvesTrack::SearchEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 171 · function

```
const TSharedPtr<const ITimingEvent> FSkeletalMeshCurvesTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

AST · строки 171–181

```
173 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent;
175 Вызывает FindSkeletalMeshPoseMessage(InSearchParameters, [this, &FoundEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FSkeletalMeshPoseMessage& InFoundMessage) { FoundEvent = MakeShared<const FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth); })
180 Возвращает FoundEvent
```

<a id="sym-63481"></a>

## FSkeletalMeshCurvesTrack::SearchEvent::__anonb66b41df0b02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 176 · function

```
FSkeletalMeshCurvesTrack::SearchEvent::__anonb66b41df0b02(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FSkeletalMeshPoseMessage& InFoundMessage)
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — [this, &FoundEvent]
177 Записывает в FoundEvent значение MakeShared<const FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth)
```

<a id="sym-63482"></a>

## FSkeletalMeshCurvesTrack::FindSkeletalMeshPoseMessage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 183 · function

```
void FSkeletalMeshCurvesTrack::FindSkeletalMeshPoseMessage(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FSkeletalMeshPoseMessage &)> InFoundPredicate) const
```

AST · строки 183–211

```
185 Вызывает TTimingEventSearch<FSkeletalMeshPoseMessage>::Search( InParameters, [this](TTimingEventSearch<FSkeletalMeshPoseMessage>::FContext& InContext) { const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName); if(AnimationProvider) { TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider); AnimationProvider->ReadSkeletalMeshPoseTimeline(GetGameplayTrack().GetObjectId(), [&InContext](const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves) { InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; }); }); } }, [&InFoundPredicate](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FSkeletalMeshPoseMessage& InEvent) { InFoundPredicate(InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent); })
```

<a id="sym-63483"></a>

## FSkeletalMeshCurvesTrack::FindSkeletalMeshPoseMessage::__anonb66b41df0c02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 189 · function

```
FSkeletalMeshCurvesTrack::FindSkeletalMeshPoseMessage::__anonb66b41df0c02(TTimingEventSearch<FSkeletalMeshPoseMessage>::FContext& InContext)
```

Лямбда AST · строки 189–205

```
188 Захват лямбды — [this]
190 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
192 Если (AnimationProvider)
194   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
196   Вызывает AnimationProvider->ReadSkeletalMeshPoseTimeline(GetGameplayTrack().GetObjectId(), [&InContext](const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves) { InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-63484"></a>

## FSkeletalMeshCurvesTrack::FindSkeletalMeshPoseMessage::__anonb66b41df0c02::__anonb66b41df0d02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 197 · function

```
FSkeletalMeshCurvesTrack::FindSkeletalMeshPoseMessage::__anonb66b41df0c02::__anonb66b41df0d02(const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves)
```

Лямбда AST · строки 197–203

```
196 Захват лямбды — [&InContext]
198 Вызывает InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-63485"></a>

## FSkeletalMeshCurvesTrack::FindSkeletalMeshPoseMessage::__anonb66b41df0c02::__anonb66b41df0d02::__anonb66b41df0e02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 199 · function

```
FSkeletalMeshCurvesTrack::FindSkeletalMeshPoseMessage::__anonb66b41df0c02::__anonb66b41df0d02::__anonb66b41df0e02(double InEventStartTime, double InEventEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage)
```

Лямбда AST · строки 199–202

```
198 Захват лямбды — [&InContext]
200 Вызывает InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage)
201 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-63486"></a>

## FSkeletalMeshCurvesTrack::FindSkeletalMeshPoseMessage::__anonb66b41df0f02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 208 · function

```
FSkeletalMeshCurvesTrack::FindSkeletalMeshPoseMessage::__anonb66b41df0f02(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FSkeletalMeshPoseMessage& InEvent)
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — [&InFoundPredicate]
209 Вызывает InFoundPredicate(InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent)
```

<a id="sym-63487"></a>

## FSkeletalMeshCurvesTrack::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 213 · function

```
void FSkeletalMeshCurvesTrack::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

AST · строки 213–238

```
215 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
216 Если (AnimationProvider)
218   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
220   Объявляет — TSharedRef<FVariantTreeNode> Header = OutVariants.Add_GetRef(FVariantTreeNode::MakeHeader(FText::FromString(GetName()), 0));
222   Вызывает AnimationProvider->ReadSkeletalMeshPoseTimeline(GetGameplayTrack().GetObjectId(), [&Header, &AnimationProvider, &InFrame](const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves) { InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [&Header, &AnimationProvider, &InFrame](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { if(InStartTime >= InFrame.StartTime && InStartTime <= InFrame.EndTime) { AnimationProvider->EnumerateSkeletalMeshCurves(InMessage, [&Header, &AnimationProvider](const FSkeletalMeshNamedCurve& InCurve) { const TCHAR* CurveName = AnimationProvider->GetName(InCurve.Id); Header->AddChild(FVariantTreeNode::MakeFloat(FText::FromString(CurveName), InCurve.Value)); }); } return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-63488"></a>

## FSkeletalMeshCurvesTrack::GetVariantsAtFrame::__anonb66b41df1002

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 223 · function

```
FSkeletalMeshCurvesTrack::GetVariantsAtFrame::__anonb66b41df1002(const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves)
```

Лямбда AST · строки 223–236

```
222 Захват лямбды — [&Header, &AnimationProvider, &InFrame]
224 Вызывает InTimeline.EnumerateEvents(InFrame.StartTime, InFrame.EndTime, [&Header, &AnimationProvider, &InFrame](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { if(InStartTime >= InFrame.StartTime && InStartTime <= InFrame.EndTime) { AnimationProvider->EnumerateSkeletalMeshCurves(InMessage, [&Header, &AnimationProvider](const FSkeletalMeshNamedCurve& InCurve) { const TCHAR* CurveName = AnimationProvider->GetName(InCurve.Id); Header->AddChild(FVariantTreeNode::MakeFloat(FText::FromString(CurveName), InCurve.Value)); }); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-63489"></a>

## FSkeletalMeshCurvesTrack::GetVariantsAtFrame::__anonb66b41df1002::__anonb66b41df1102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 225 · function

```
FSkeletalMeshCurvesTrack::GetVariantsAtFrame::__anonb66b41df1002::__anonb66b41df1102(double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage)
```

Лямбда AST · строки 225–235

```
224 Захват лямбды — [&Header, &AnimationProvider, &InFrame]
226 Если (InStartTime >= InFrame.StartTime && InStartTime <= InFrame.EndTime)
228   Вызывает AnimationProvider->EnumerateSkeletalMeshCurves(InMessage, [&Header, &AnimationProvider](const FSkeletalMeshNamedCurve& InCurve) { const TCHAR* CurveName = AnimationProvider->GetName(InCurve.Id); Header->AddChild(FVariantTreeNode::MakeFloat(FText::FromString(CurveName), InCurve.Value)); })
234 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-63490"></a>

## FSkeletalMeshCurvesTrack::GetVariantsAtFrame::__anonb66b41df1002::__anonb66b41df1102::__anonb66b41df1202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.cpp, строка 229 · function

```
FSkeletalMeshCurvesTrack::GetVariantsAtFrame::__anonb66b41df1002::__anonb66b41df1102::__anonb66b41df1202(const FSkeletalMeshNamedCurve& InCurve)
```

Лямбда AST · строки 229–232

```
228 Захват лямбды — [&Header, &AnimationProvider]
230 Объявляет — const TCHAR* CurveName = AnimationProvider->GetName(InCurve.Id);
231 Вызывает Header->AddChild(FVariantTreeNode::MakeFloat(FText::FromString(CurveName), InCurve.Value))
```

<a id="sym-63491"></a>

## FSkeletalMeshCurvesTrack::FSkeletalMeshCurvesTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.h, строка 23 · prototype

```
FSkeletalMeshCurvesTrack::FSkeletalMeshCurvesTrack(const FAnimationSharedData & InSharedData,uint64 InObjectID,const TCHAR * InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-63492"></a>

## FSkeletalMeshCurvesTrack::InitTooltip

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.h, строка 25 · prototype

```
void FSkeletalMeshCurvesTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & HoveredTimingEvent) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63478)

<a id="sym-63493"></a>

## FSkeletalMeshCurvesTrack::SearchEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.h, строка 26 · prototype

```
const TSharedPtr<const ITimingEvent> FSkeletalMeshCurvesTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63480)

<a id="sym-63494"></a>

## FSkeletalMeshCurvesTrack::AddAllSeries

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.h, строка 27 · prototype

```
void FSkeletalMeshCurvesTrack::AddAllSeries()
```

[Разбор связанной реализации](symbols-0064.md#sym-63466)

<a id="sym-63495"></a>

## FSkeletalMeshCurvesTrack::UpdateSeriesBounds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.h, строка 28 · prototype

```
bool FSkeletalMeshCurvesTrack::UpdateSeriesBounds(FGameplayGraphSeries & InSeries,const FTimingTrackViewport & InViewport)
```

[Разбор связанной реализации](symbols-0064.md#sym-63470)

<a id="sym-63496"></a>

## FSkeletalMeshCurvesTrack::UpdateSeries

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.h, строка 29 · prototype

```
void FSkeletalMeshCurvesTrack::UpdateSeries(FGameplayGraphSeries & InSeries,const FTimingTrackViewport & InViewport)
```

[Разбор связанной реализации](symbols-0064.md#sym-63474)

<a id="sym-63497"></a>

## FSkeletalMeshCurvesTrack::GetVariantsAtFrame

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.h, строка 30 · prototype

```
void FSkeletalMeshCurvesTrack::GetVariantsAtFrame(const TraceServices::FFrame & InFrame,TArray<TSharedRef<FVariantTreeNode>> & OutVariants) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63487)

<a id="sym-63498"></a>

## FSkeletalMeshCurvesTrack::FindSkeletalMeshPoseMessage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshCurvesTrack.h, строка 34 · prototype

```
void FSkeletalMeshCurvesTrack::FindSkeletalMeshPoseMessage(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FSkeletalMeshPoseMessage &)> InFoundPredicate) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63482)

Комментарий исходника

```
Helper function used to find a skeletal mesh pose
```

<a id="sym-63499"></a>

## INSIGHTS_IMPLEMENT_RTTI

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 26 · function

```
INSIGHTS_IMPLEMENT_RTTI(FSkeletalMeshPoseTrack)
```

Границы Ctags · строки 26–41

```
36 Ветка препроцессора — #if WITH_ENGINE
37   Записывает в OnWorldCleanupHandle значение FWorldDelegates::OnWorldCleanup.AddRaw(this, &FSkeletalMeshPoseTrack::OnWorldCleanup)
38   Записывает в OnWorldBeginTearDownHandle значение FWorldDelegates::OnWorldBeginTearDown.AddRaw(this, &FSkeletalMeshPoseTrack::RemoveWorld)
39   Записывает в OnPreWorldFinishDestroyHandle значение FWorldDelegates::OnPreWorldFinishDestroy.AddRaw(this, &FSkeletalMeshPoseTrack::RemoveWorld)
```

<a id="sym-63500"></a>

## FSkeletalMeshPoseTrack::~FSkeletalMeshPoseTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 43 · function

```
FSkeletalMeshPoseTrack::~FSkeletalMeshPoseTrack()
```

AST · строки 43–68

```
45 Ветка препроцессора — #if WITH_ENGINE
46   Вызывает FWorldDelegates::OnPreWorldFinishDestroy.Remove(OnPreWorldFinishDestroyHandle)
47   Вызывает FWorldDelegates::OnWorldBeginTearDown.Remove(OnWorldBeginTearDownHandle)
48   Вызывает FWorldDelegates::OnWorldCleanup.Remove(OnWorldCleanupHandle)
50   Перебор — for(auto& WorldCacheEntry : WorldCache)
52     Если (WorldCacheEntry.Value.Component)
54       Вызывает WorldCacheEntry.Value.Component->UnregisterComponent()
55       Вызывает WorldCacheEntry.Value.Component->MarkAsGarbage()
56       Записывает в WorldCacheEntry.Value.Component значение nullptr
59     Если (WorldCacheEntry.Value.Actor)
61       Вызывает WorldCacheEntry.Value.Actor->Destroy()
62       Записывает в WorldCacheEntry.Value.Actor значение nullptr
66   Вызывает WorldCache.Empty()
```

<a id="sym-63501"></a>

## FSkeletalMeshPoseTrack::BuildDrawState

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 70 · function

```
void FSkeletalMeshPoseTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 70–87

```
72 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
74 Если (AnimationProvider)
76   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
78   Вызывает AnimationProvider->ReadSkeletalMeshPoseTimeline(GetGameplayTrack().GetObjectId(), [&Context, &Builder](const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves) { InTimeline.EnumerateEvents(Context.GetViewport().GetStartTime(), Context.GetViewport().GetEndTime(), [&Builder](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { Builder.AddEvent(InStartTime, InEndTime, 0, InMessage.MeshName); return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-63502"></a>

## FSkeletalMeshPoseTrack::BuildDrawState::__anon3846ee7e0102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 79 · function

```
FSkeletalMeshPoseTrack::BuildDrawState::__anon3846ee7e0102(const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves)
```

Лямбда AST · строки 79–85

```
78 Захват лямбды — [&Context, &Builder]
80 Вызывает InTimeline.EnumerateEvents(Context.GetViewport().GetStartTime(), Context.GetViewport().GetEndTime(), [&Builder](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { Builder.AddEvent(InStartTime, InEndTime, 0, InMessage.MeshName); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-63503"></a>

## FSkeletalMeshPoseTrack::BuildDrawState::__anon3846ee7e0102::__anon3846ee7e0202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 81 · function

```
FSkeletalMeshPoseTrack::BuildDrawState::__anon3846ee7e0102::__anon3846ee7e0202(double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage)
```

Лямбда AST · строки 81–84

```
80 Захват лямбды — [&Builder]
82 Вызывает Builder.AddEvent(InStartTime, InEndTime, 0, InMessage.MeshName)
83 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-63504"></a>

## FSkeletalMeshPoseTrack::Draw

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 89 · function

```
void FSkeletalMeshPoseTrack::Draw(const ITimingTrackDrawContext & Context) const
```

AST · строки 89–93

```
91 Вызывает DrawEvents(Context)
92 Вызывает GetGameplayTrack().DrawHeaderForTimingTrack(Context, *this, false)
```

<a id="sym-63505"></a>

## FSkeletalMeshPoseTrack::InitTooltip

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 95 · function

```
void FSkeletalMeshPoseTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & HoveredTimingEvent) const
```

AST · строки 95–136

```
97 Объявляет — FTimingEventSearchParameters SearchParameters(HoveredTimingEvent.GetStartTime(), HoveredTimingEvent.GetEndTime(), ETimingEventSearchFlags::StopAtFirstMatch);
99 Вызывает FindSkeletalMeshPoseMessage(SearchParameters, [this, &Tooltip](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FSkeletalMeshPoseMessage& InMessage) { Tooltip.ResetContent(); Tooltip.AddTitle(LOCTEXT("SkeletalMeshPoseTooltipTitle", "Skeletal Mesh Pose").ToString()); Tooltip.AddNameValueTextLine(LOCTEXT("EventTime", "Time").ToString(), FText::AsNumber(InFoundStartTime).ToString()); FString PathName; { const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName); TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider); const FObjectInfo* SkeletalMeshObjectInfo = GameplayProvider->FindObjectInfo(InMessage.MeshId); if (SkeletalMeshObjectInfo) { PathName = SkeletalMeshObjectInfo->PathName; } } if (!PathName.IsEmpty()) { Tooltip.AddNameValueTextLine(LOCTEXT("Mesh", "Mesh").ToString(), PathName); FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")); if(!AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(PathName)).IsValid()) { Tooltip.AddTextLine(LOCTEXT("MeshNotFound", "Mesh not found").ToString(), FLinearColor::Red); } } Tooltip.AddNameValueTextLine(LOCTEXT("BoneCount", "Bone Count").ToString(), FText::AsNumber(InMessage.NumTransforms).ToString()); Tooltip.AddNameValueTextLine(LOCTEXT("CurveCount", "Curve Count").ToString(), FText::AsNumber(InMessage.NumCurves).ToString()); Tooltip.AddNameValueTextLine(LOCTEXT("LODIndex", "LOD").ToString(), FText::AsNumber(InMessage.LodIndex).ToString()); Tooltip.AddNameValueTextLine(LOCTEXT("EventWorld", "World").ToString(), GetGameplayTrack().GetWorldName(SharedData.GetAnalysisSession()).ToString()); Tooltip.UpdateLayout(); })
```

<a id="sym-63506"></a>

## FSkeletalMeshPoseTrack::InitTooltip::__anon3846ee7e0302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 100 · function

```
FSkeletalMeshPoseTrack::InitTooltip::__anon3846ee7e0302(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FSkeletalMeshPoseMessage& InMessage)
```

Лямбда AST · строки 100–135

```
99 Захват лямбды — [this, &Tooltip]
101 Вызывает Tooltip.ResetContent()
103 Вызывает Tooltip.AddTitle(LOCTEXT("SkeletalMeshPoseTooltipTitle", "Skeletal Mesh Pose").ToString())
105 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventTime", "Time").ToString(), FText::AsNumber(InFoundStartTime).ToString())
107 Объявляет — FString PathName;
109 Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
110 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
111 Объявляет — const FObjectInfo* SkeletalMeshObjectInfo = GameplayProvider->FindObjectInfo(InMessage.MeshId);
112 Если (SkeletalMeshObjectInfo)
114   Записывает в PathName значение SkeletalMeshObjectInfo->PathName
118 Если (!PathName.IsEmpty())
120   Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("Mesh", "Mesh").ToString(), PathName)
122   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
123   Если (!AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(PathName)).IsValid())
125     Вызывает Tooltip.AddTextLine(LOCTEXT("MeshNotFound", "Mesh not found").ToString(), FLinearColor::Red)
129 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("BoneCount", "Bone Count").ToString(), FText::AsNumber(InMessage.NumTransforms).ToString())
130 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("CurveCount", "Curve Count").ToString(), FText::AsNumber(InMessage.NumCurves).ToString())
131 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("LODIndex", "LOD").ToString(), FText::AsNumber(InMessage.LodIndex).ToString())
132 Вызывает Tooltip.AddNameValueTextLine(LOCTEXT("EventWorld", "World").ToString(), GetGameplayTrack().GetWorldName(SharedData.GetAnalysisSession()).ToString())
134 Вызывает Tooltip.UpdateLayout()
```

<a id="sym-63507"></a>

## FSkeletalMeshPoseTrack::SearchEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 138 · function

```
const TSharedPtr<const ITimingEvent> FSkeletalMeshPoseTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

AST · строки 138–148

```
140 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent;
142 Вызывает FindSkeletalMeshPoseMessage(InSearchParameters, [this, &FoundEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FSkeletalMeshPoseMessage& InFoundMessage) { FoundEvent = MakeShared<const FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth); })
147 Возвращает FoundEvent
```

<a id="sym-63508"></a>

## FSkeletalMeshPoseTrack::SearchEvent::__anon3846ee7e0402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 143 · function

```
FSkeletalMeshPoseTrack::SearchEvent::__anon3846ee7e0402(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FSkeletalMeshPoseMessage& InFoundMessage)
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — [this, &FoundEvent]
144 Записывает в FoundEvent значение MakeShared<const FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth)
```

<a id="sym-63509"></a>

## FSkeletalMeshPoseTrack::FindSkeletalMeshPoseMessage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 150 · function

```
void FSkeletalMeshPoseTrack::FindSkeletalMeshPoseMessage(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FSkeletalMeshPoseMessage &)> InFoundPredicate) const
```

AST · строки 150–178

```
152 Вызывает TTimingEventSearch<FSkeletalMeshPoseMessage>::Search( InParameters, [this](TTimingEventSearch<FSkeletalMeshPoseMessage>::FContext& InContext) { const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName); if(AnimationProvider) { TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider); AnimationProvider->ReadSkeletalMeshPoseTimeline(GetGameplayTrack().GetObjectId(), [&InContext](const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves) { InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; }); }); } }, [&InFoundPredicate](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FSkeletalMeshPoseMessage& InEvent) { InFoundPredicate(InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent); })
```

<a id="sym-63510"></a>

## FSkeletalMeshPoseTrack::FindSkeletalMeshPoseMessage::__anon3846ee7e0502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 156 · function

```
FSkeletalMeshPoseTrack::FindSkeletalMeshPoseMessage::__anon3846ee7e0502(TTimingEventSearch<FSkeletalMeshPoseMessage>::FContext& InContext)
```

Лямбда AST · строки 156–172

```
155 Захват лямбды — [this]
157 Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
159 Если (AnimationProvider)
161   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
163   Вызывает AnimationProvider->ReadSkeletalMeshPoseTimeline(GetGameplayTrack().GetObjectId(), [&InContext](const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves) { InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-63511"></a>

## FSkeletalMeshPoseTrack::FindSkeletalMeshPoseMessage::__anon3846ee7e0502::__anon3846ee7e0602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 164 · function

```
FSkeletalMeshPoseTrack::FindSkeletalMeshPoseMessage::__anon3846ee7e0502::__anon3846ee7e0602(const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves)
```

Лямбда AST · строки 164–170

```
163 Захват лямбды — [&InContext]
165 Вызывает InTimeline.EnumerateEvents(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, [&InContext](double InEventStartTime, double InEventEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-63512"></a>

## FSkeletalMeshPoseTrack::FindSkeletalMeshPoseMessage::__anon3846ee7e0502::__anon3846ee7e0602::__anon3846ee7e0702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 166 · function

```
FSkeletalMeshPoseTrack::FindSkeletalMeshPoseMessage::__anon3846ee7e0502::__anon3846ee7e0602::__anon3846ee7e0702(double InEventStartTime, double InEventEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage)
```

Лямбда AST · строки 166–169

```
165 Захват лямбды — [&InContext]
167 Вызывает InContext.Check(InEventStartTime, InEventEndTime, 0, InMessage)
168 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-63513"></a>

## FSkeletalMeshPoseTrack::FindSkeletalMeshPoseMessage::__anon3846ee7e0802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 175 · function

```
FSkeletalMeshPoseTrack::FindSkeletalMeshPoseMessage::__anon3846ee7e0802(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const FSkeletalMeshPoseMessage& InEvent)
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — [&InFoundPredicate]
176 Вызывает InFoundPredicate(InFoundStartTime, InFoundEndTime, InFoundDepth, InEvent)
```

<a id="sym-63514"></a>

## FSkeletalMeshPoseTrack::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 180 · function

```
void FSkeletalMeshPoseTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 180–356

```
182 Ветка препроцессора — #if WITH_ENGINE
183   Вызывает MenuBuilder.BeginSection(TEXT("DrawingSection"), LOCTEXT("Drawing", "Drawing (Component)"))
185   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleDrawPose", "Draw Pose"), LOCTEXT("ToggleDrawPose_Tooltip", "Draw the poses in this track"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { bDrawPose = !bDrawPose; UpdateComponentVisibility(); SharedData.InvalidateViewports(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this](){ return bDrawPose; })), NAME_None, EUserInterfaceActionType::ToggleButton )
202   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleDrawSkeleton", "Draw Skeleton"), LOCTEXT("ToggleDrawSkeleton_Tooltip", "Draw the skeleton for poses in this track (when pose drawing is also enabled)"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { bDrawSkeleton = !bDrawSkeleton; SharedData.InvalidateViewports(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this](){ return bDrawSkeleton; })), NAME_None, EUserInterfaceActionType::ToggleButton )
218   Вызывает MenuBuilder.EndSection()
220   Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
222   Если (GameplayProvider)
224     Объявляет — FString ActorName;
225     Объявляет — RewindDebugger::FObjectId ActorObjectId;
227     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
229     Объявляет — const FObjectInfo* ComponentObjectInfo = GameplayProvider->FindObjectInfo(GetGameplayTrack().GetAssociatedObjectId());
230     Если (ComponentObjectInfo != nullptr)
233       Объявляет — const FObjectInfo* ActorObjectInfo = GameplayProvider->FindObjectInfo(ComponentObjectInfo->GetOuterId());
234       Если (ActorObjectInfo != nullptr)
236         Записывает в ActorName значение ActorObjectInfo->Name
237         Записывает в ActorObjectId значение ActorObjectInfo->GetId()
242     Если (ActorObjectId.IsSet())
245       Вызывает MenuBuilder.BeginSection(TEXT("DrawingSection"), FText::Format(LOCTEXT("DrawingActor", "Drawing ({0})"), FText::FromString(ActorName)))
247       Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleDrawPoseActor", "Draw Pose for Actor"), LOCTEXT("ToggleDrawPoseActor_Tooltip", "Draw the poses in this track and all other tracks for the current actor"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, ActorObjectId, GameplayProvider]() { TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider); bool bSetDrawPose = true; SharedData.EnumerateSkeletalMeshPoseTracks([GameplayProvider, ActorObjectId, &bSetDrawPose](const TSharedRef<FSkeletalMeshPoseTrack>& InTrack) { const FObjectInfo* OtherComponentObjectInfo = GameplayProvider->FindObjectInfo(InTrack->GetGameplayTrack().GetAssociatedObjectId()); if(OtherComponentObjectInfo && OtherComponentObjectInfo->GetOuterId() == ActorObjectId) { bSetDrawPose &= InTrack->bDrawPose; } }); SharedData.EnumerateSkeletalMeshPoseTracks([GameplayProvider, ActorObjectId, &bSetDrawPose](const TSharedRef<FSkeletalMeshPoseTrack>& InTrack) { const FObjectInfo* OtherComponentObjectInfo = GameplayProvider->FindObjectInfo(InTrack->GetGameplayTrack().GetAssociatedObjectId()); if(OtherComponentObjectInfo && OtherComponentObjectInfo->GetOuterId() == ActorObjectId) { InTrack->bDrawPose = !bSetDrawPose; InTrack->UpdateComponentVisibility(); } }); SharedData.InvalidateViewports(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, ActorObjectId, GameplayProvider]() { TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider); bool bDrawPoseSet = true; SharedData.EnumerateSkeletalMeshPoseTracks([GameplayProvider, ActorObjectId, &bDrawPoseSet](const TSharedRef<FSkeletalMeshPoseTrack>& InTrack) { const FObjectInfo* OtherComponentObjectInfo = GameplayProvider->FindObjectInfo(InTrack->GetGameplayTrack().GetAssociatedObjectId()); if(OtherComponentObjectInfo && OtherComponentObjectInfo->GetOuterId() == ActorObjectId) { bDrawPoseSet &= InTrack->bDrawPose; } }); return bDrawPoseSet; })), NAME_None, EUserInterfaceActionType::ToggleButton )
299       Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleDrawSkeletonActor", "Draw Skeleton for Actor"), LOCTEXT("ToggleDrawSkeletonActor_Tooltip", "Draw the skeleton for poses in this track and all other tracks for the current actor (when pose drawing is also enabled)"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, ActorObjectId, GameplayProvider]() { TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider); bool bSetDrawSkeleton = true; SharedData.EnumerateSkeletalMeshPoseTracks([GameplayProvider, ActorObjectId, &bSetDrawSkeleton](const TSharedRef<FSkeletalMeshPoseTrack>& InTrack) { const FObjectInfo* OtherComponentObjectInfo = GameplayProvider->FindObjectInfo(InTrack->GetGameplayTrack().GetAssociatedObjectId()); if(OtherComponentObjectInfo && OtherComponentObjectInfo->GetOuterId() == ActorObjectId) { bSetDrawSkeleton &= InTrack->bDrawSkeleton; } }); SharedData.EnumerateSkeletalMeshPoseTracks([GameplayProvider, ActorObjectId, &bSetDrawSkeleton](const TSharedRef<FSkeletalMeshPoseTrack>& InTrack) { const FObjectInfo* OtherComponentObjectInfo = GameplayProvider->FindObjectInfo(InTrack->GetGameplayTrack().GetAssociatedObjectId()); if(OtherComponentObjectInfo && OtherComponentObjectInfo->GetOuterId() == ActorObjectId) { InTrack->bDrawSkeleton = !bSetDrawSkeleton; InTrack->UpdateComponentVisibility(); } }); SharedData.InvalidateViewports(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, ActorObjectId, GameplayProvider]() { TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider); bool bDrawSkeletonSet = true; SharedData.EnumerateSkeletalMeshPoseTracks([GameplayProvider, ActorObjectId, &bDrawSkeletonSet](const TSharedRef<FSkeletalMeshPoseTrack>& InTrack) { const FObjectInfo* OtherComponentObjectInfo = GameplayProvider->FindObjectInfo(InTrack->GetGameplayTrack().GetAssociatedObjectId()); if(OtherComponentObjectInfo && OtherComponentObjectInfo->GetOuterId() == ActorObjectId) { bDrawSkeletonSet &= InTrack->bDrawSkeleton; } }); return bDrawSkeletonSet; })), NAME_None, EUserInterfaceActionType::ToggleButton )
351       Вызывает MenuBuilder.EndSection()
```

<a id="sym-63515"></a>

## FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e0902

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 191 · function

```
FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e0902()
```

Лямбда AST · строки 191–195

```
190 Захват лямбды — [this]
192 Записывает в bDrawPose значение !bDrawPose
193 Вызывает UpdateComponentVisibility()
194 Вызывает SharedData.InvalidateViewports()
```

<a id="sym-63516"></a>

## FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e0a02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 197 · function

```
FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e0a02()
```

Лямбда AST · строки 197–197

```
197 Захват лямбды — [this]
197 Возвращает bDrawPose
```

<a id="sym-63517"></a>

## FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e0b02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 208 · function

```
FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e0b02()
```

Лямбда AST · строки 208–211

```
207 Захват лямбды — [this]
209 Записывает в bDrawSkeleton значение !bDrawSkeleton
210 Вызывает SharedData.InvalidateViewports()
```

<a id="sym-63518"></a>

## FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e0c02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 213 · function

```
FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e0c02()
```

Лямбда AST · строки 213–213

```
213 Захват лямбды — [this]
213 Возвращает bDrawSkeleton
```

<a id="sym-63519"></a>

## FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e0d02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 253 · function

```
FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e0d02()
```

Лямбда AST · строки 253–277

```
252 Захват лямбды — [this, ActorObjectId, GameplayProvider]
254 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
256 Объявляет — bool bSetDrawPose = true;
257 Вызывает SharedData.EnumerateSkeletalMeshPoseTracks([GameplayProvider, ActorObjectId, &bSetDrawPose](const TSharedRef<FSkeletalMeshPoseTrack>& InTrack) { const FObjectInfo* OtherComponentObjectInfo = GameplayProvider->FindObjectInfo(InTrack->GetGameplayTrack().GetAssociatedObjectId()); if(OtherComponentObjectInfo && OtherComponentObjectInfo->GetOuterId() == ActorObjectId) { bSetDrawPose &= InTrack->bDrawPose; } })
266 Вызывает SharedData.EnumerateSkeletalMeshPoseTracks([GameplayProvider, ActorObjectId, &bSetDrawPose](const TSharedRef<FSkeletalMeshPoseTrack>& InTrack) { const FObjectInfo* OtherComponentObjectInfo = GameplayProvider->FindObjectInfo(InTrack->GetGameplayTrack().GetAssociatedObjectId()); if(OtherComponentObjectInfo && OtherComponentObjectInfo->GetOuterId() == ActorObjectId) { InTrack->bDrawPose = !bSetDrawPose; InTrack->UpdateComponentVisibility(); } })
276 Вызывает SharedData.InvalidateViewports()
```

<a id="sym-63520"></a>

## FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e0d02::__anon3846ee7e0e02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 258 · function

```
FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e0d02::__anon3846ee7e0e02(const TSharedRef<FSkeletalMeshPoseTrack>& InTrack)
```

Лямбда AST · строки 258–264

```
257 Захват лямбды — [GameplayProvider, ActorObjectId, &bSetDrawPose]
259 Объявляет — const FObjectInfo* OtherComponentObjectInfo = GameplayProvider->FindObjectInfo(InTrack->GetGameplayTrack().GetAssociatedObjectId());
260 Если (OtherComponentObjectInfo && OtherComponentObjectInfo->GetOuterId() == ActorObjectId)
262   Обновляет bSetDrawPose операцией &= с InTrack->bDrawPose
```

<a id="sym-63521"></a>

## FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e0d02::__anon3846ee7e0f02

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 267 · function

```
FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e0d02::__anon3846ee7e0f02(const TSharedRef<FSkeletalMeshPoseTrack>& InTrack)
```

Лямбда AST · строки 267–274

```
266 Захват лямбды — [GameplayProvider, ActorObjectId, &bSetDrawPose]
268 Объявляет — const FObjectInfo* OtherComponentObjectInfo = GameplayProvider->FindObjectInfo(InTrack->GetGameplayTrack().GetAssociatedObjectId());
269 Если (OtherComponentObjectInfo && OtherComponentObjectInfo->GetOuterId() == ActorObjectId)
271   Записывает в InTrack->bDrawPose значение !bSetDrawPose
272   Вызывает InTrack->UpdateComponentVisibility()
```

<a id="sym-63522"></a>

## FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e1002

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 280 · function

```
FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e1002()
```

Лямбда AST · строки 280–294

```
279 Захват лямбды — [this, ActorObjectId, GameplayProvider]
281 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
283 Объявляет — bool bDrawPoseSet = true;
284 Вызывает SharedData.EnumerateSkeletalMeshPoseTracks([GameplayProvider, ActorObjectId, &bDrawPoseSet](const TSharedRef<FSkeletalMeshPoseTrack>& InTrack) { const FObjectInfo* OtherComponentObjectInfo = GameplayProvider->FindObjectInfo(InTrack->GetGameplayTrack().GetAssociatedObjectId()); if(OtherComponentObjectInfo && OtherComponentObjectInfo->GetOuterId() == ActorObjectId) { bDrawPoseSet &= InTrack->bDrawPose; } })
293 Возвращает bDrawPoseSet
```

<a id="sym-63523"></a>

## FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e1002::__anon3846ee7e1102

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 285 · function

```
FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e1002::__anon3846ee7e1102(const TSharedRef<FSkeletalMeshPoseTrack>& InTrack)
```

Лямбда AST · строки 285–291

```
284 Захват лямбды — [GameplayProvider, ActorObjectId, &bDrawPoseSet]
286 Объявляет — const FObjectInfo* OtherComponentObjectInfo = GameplayProvider->FindObjectInfo(InTrack->GetGameplayTrack().GetAssociatedObjectId());
287 Если (OtherComponentObjectInfo && OtherComponentObjectInfo->GetOuterId() == ActorObjectId)
289   Обновляет bDrawPoseSet операцией &= с InTrack->bDrawPose
```

<a id="sym-63524"></a>

## FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e1202

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 305 · function

```
FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e1202()
```

Лямбда AST · строки 305–329

```
304 Захват лямбды — [this, ActorObjectId, GameplayProvider]
306 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
308 Объявляет — bool bSetDrawSkeleton = true;
309 Вызывает SharedData.EnumerateSkeletalMeshPoseTracks([GameplayProvider, ActorObjectId, &bSetDrawSkeleton](const TSharedRef<FSkeletalMeshPoseTrack>& InTrack) { const FObjectInfo* OtherComponentObjectInfo = GameplayProvider->FindObjectInfo(InTrack->GetGameplayTrack().GetAssociatedObjectId()); if(OtherComponentObjectInfo && OtherComponentObjectInfo->GetOuterId() == ActorObjectId) { bSetDrawSkeleton &= InTrack->bDrawSkeleton; } })
318 Вызывает SharedData.EnumerateSkeletalMeshPoseTracks([GameplayProvider, ActorObjectId, &bSetDrawSkeleton](const TSharedRef<FSkeletalMeshPoseTrack>& InTrack) { const FObjectInfo* OtherComponentObjectInfo = GameplayProvider->FindObjectInfo(InTrack->GetGameplayTrack().GetAssociatedObjectId()); if(OtherComponentObjectInfo && OtherComponentObjectInfo->GetOuterId() == ActorObjectId) { InTrack->bDrawSkeleton = !bSetDrawSkeleton; InTrack->UpdateComponentVisibility(); } })
328 Вызывает SharedData.InvalidateViewports()
```

<a id="sym-63525"></a>

## FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e1202::__anon3846ee7e1302

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 310 · function

```
FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e1202::__anon3846ee7e1302(const TSharedRef<FSkeletalMeshPoseTrack>& InTrack)
```

Лямбда AST · строки 310–316

```
309 Захват лямбды — [GameplayProvider, ActorObjectId, &bSetDrawSkeleton]
311 Объявляет — const FObjectInfo* OtherComponentObjectInfo = GameplayProvider->FindObjectInfo(InTrack->GetGameplayTrack().GetAssociatedObjectId());
312 Если (OtherComponentObjectInfo && OtherComponentObjectInfo->GetOuterId() == ActorObjectId)
314   Обновляет bSetDrawSkeleton операцией &= с InTrack->bDrawSkeleton
```

<a id="sym-63526"></a>

## FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e1202::__anon3846ee7e1402

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 319 · function

```
FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e1202::__anon3846ee7e1402(const TSharedRef<FSkeletalMeshPoseTrack>& InTrack)
```

Лямбда AST · строки 319–326

```
318 Захват лямбды — [GameplayProvider, ActorObjectId, &bSetDrawSkeleton]
320 Объявляет — const FObjectInfo* OtherComponentObjectInfo = GameplayProvider->FindObjectInfo(InTrack->GetGameplayTrack().GetAssociatedObjectId());
321 Если (OtherComponentObjectInfo && OtherComponentObjectInfo->GetOuterId() == ActorObjectId)
323   Записывает в InTrack->bDrawSkeleton значение !bSetDrawSkeleton
324   Вызывает InTrack->UpdateComponentVisibility()
```

<a id="sym-63527"></a>

## FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e1502

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 332 · function

```
FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e1502()
```

Лямбда AST · строки 332–346

```
331 Захват лямбды — [this, ActorObjectId, GameplayProvider]
333 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
335 Объявляет — bool bDrawSkeletonSet = true;
336 Вызывает SharedData.EnumerateSkeletalMeshPoseTracks([GameplayProvider, ActorObjectId, &bDrawSkeletonSet](const TSharedRef<FSkeletalMeshPoseTrack>& InTrack) { const FObjectInfo* OtherComponentObjectInfo = GameplayProvider->FindObjectInfo(InTrack->GetGameplayTrack().GetAssociatedObjectId()); if(OtherComponentObjectInfo && OtherComponentObjectInfo->GetOuterId() == ActorObjectId) { bDrawSkeletonSet &= InTrack->bDrawSkeleton; } })
345 Возвращает bDrawSkeletonSet
```

<a id="sym-63528"></a>

## FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e1502::__anon3846ee7e1602

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 337 · function

```
FSkeletalMeshPoseTrack::BuildContextMenu::__anon3846ee7e1502::__anon3846ee7e1602(const TSharedRef<FSkeletalMeshPoseTrack>& InTrack)
```

Лямбда AST · строки 337–343

```
336 Захват лямбды — [GameplayProvider, ActorObjectId, &bDrawSkeletonSet]
338 Объявляет — const FObjectInfo* OtherComponentObjectInfo = GameplayProvider->FindObjectInfo(InTrack->GetGameplayTrack().GetAssociatedObjectId());
339 Если (OtherComponentObjectInfo && OtherComponentObjectInfo->GetOuterId() == ActorObjectId)
341   Обновляет bDrawSkeletonSet операцией &= с InTrack->bDrawSkeleton
```

<a id="sym-63529"></a>

## FSkeletalMeshPoseTrack::OnWorldCleanup

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 360 · function

```
void FSkeletalMeshPoseTrack::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

Передаёт управление RemoveWorld с аргументами InWorld. Сам вызов записан как отдельная инструкция.

AST · строки 360–363

```
362 Вызывает RemoveWorld(InWorld)
```

<a id="sym-63530"></a>

## FSkeletalMeshPoseTrack::RemoveWorld

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 365 · function

```
void FSkeletalMeshPoseTrack::RemoveWorld(UWorld * InWorld)
```

AST · строки 365–377

```
367 Объявляет — FWorldComponentCache& CacheForWorld = GetWorldCache(InWorld);
369 Если (CacheForWorld.Component)
371   Вызывает CacheForWorld.Component->UnregisterComponent()
372   Вызывает CacheForWorld.Component->MarkAsGarbage()
373   Записывает в CacheForWorld.Component значение nullptr
376 Вызывает WorldCache.Remove(TWeakObjectPtr<UWorld>(InWorld))
```

<a id="sym-63531"></a>

## FSkeletalMeshPoseTrack::GetComponent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 379 · function

```
USkeletalMeshComponent * FSkeletalMeshPoseTrack::GetComponent(UWorld * InWorld)
```

AST · строки 379–387

```
381 Если (InWorld)
383   Возвращает GetWorldCache(InWorld).GetComponent()
386 Возвращает nullptr
```

<a id="sym-63532"></a>

## FSkeletalMeshPoseTrack::DrawPoses

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 389 · function

```
void FSkeletalMeshPoseTrack::DrawPoses(UWorld * InWorld,double InTime,double InFrameStartTime,double InFrameEndTime)
```

AST · строки 389–441

```
391 Если (SharedData.IsAnalysisSessionValid())
393   Объявляет — const FAnimationProvider* AnimationProvider = SharedData.GetAnalysisSession().ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
394   Объявляет — const FGameplayProvider* GameplayProvider = SharedData.GetAnalysisSession().ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
396   Если (AnimationProvider && GameplayProvider)
398     Объявляет — FWorldComponentCache& CacheForWorld = GetWorldCache(InWorld);
399     Если (CacheForWorld.Component)
401       Вызывает CacheForWorld.Component->SetVisibility(false)
404     Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
405     Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
406     Вызывает AnimationProvider->ReadSkeletalMeshPoseTimeline(GetGameplayTrack().GetObjectId(), [this, &CacheForWorld, &AnimationProvider, &GameplayProvider, &InFrameStartTime, &InFrameEndTime](const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves) { InTimeline.EnumerateEvents(InFrameStartTime, InFrameEndTime, [this, &CacheForWorld, &AnimationProvider, &GameplayProvider, &InFrameStartTime, &InFrameEndTime](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { if(InStartTime >= InFrameStartTime && InStartTime <= InFrameEndTime) { const FSkeletalMeshInfo* SkeletalMeshInfo = AnimationProvider->FindSkeletalMeshInfo(InMessage.MeshId); const FObjectInfo* SkeletalMeshObjectInfo = GameplayProvider->FindObjectInfo(InMessage.MeshId); if(SkeletalMeshInfo && SkeletalMeshObjectInfo) { UInsightsSkeletalMeshComponent* Component = CacheForWorld.GetComponent(); Component->SetVisibility(bDrawPose); if(CacheForWorld.Time != InFrameStartTime) { USkeletalMesh* SkeletalMesh = TSoftObjectPtr<USkeletalMesh>(FSoftObjectPath(SkeletalMeshObjectInfo->PathName)).LoadSynchronous(); if(SkeletalMesh) { Component->SetSkeletalMesh(SkeletalMesh); } Component->SetPoseFromProvider(*AnimationProvider, InMessage, *SkeletalMeshInfo); CacheForWorld.Time = InFrameStartTime; } Component->SetDrawDebugSkeleton(bDrawSkeleton); Component->SetDebugDrawColor(Color); } } return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-63533"></a>

## FSkeletalMeshPoseTrack::DrawPoses::__anon3846ee7e1702

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 407 · function

```
FSkeletalMeshPoseTrack::DrawPoses::__anon3846ee7e1702(const FAnimationProvider::SkeletalMeshPoseTimeline& InTimeline, bool bInHasCurves)
```

Лямбда AST · строки 407–438

```
406 Захват лямбды — [this, &CacheForWorld, &AnimationProvider, &GameplayProvider, &InFrameStartTime, &InFrameEndTime]
408 Вызывает InTimeline.EnumerateEvents(InFrameStartTime, InFrameEndTime, [this, &CacheForWorld, &AnimationProvider, &GameplayProvider, &InFrameStartTime, &InFrameEndTime](double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage) { if(InStartTime >= InFrameStartTime && InStartTime <= InFrameEndTime) { const FSkeletalMeshInfo* SkeletalMeshInfo = AnimationProvider->FindSkeletalMeshInfo(InMessage.MeshId); const FObjectInfo* SkeletalMeshObjectInfo = GameplayProvider->FindObjectInfo(InMessage.MeshId); if(SkeletalMeshInfo && SkeletalMeshObjectInfo) { UInsightsSkeletalMeshComponent* Component = CacheForWorld.GetComponent(); Component->SetVisibility(bDrawPose); if(CacheForWorld.Time != InFrameStartTime) { USkeletalMesh* SkeletalMesh = TSoftObjectPtr<USkeletalMesh>(FSoftObjectPath(SkeletalMeshObjectInfo->PathName)).LoadSynchronous(); if(SkeletalMesh) { Component->SetSkeletalMesh(SkeletalMesh); } Component->SetPoseFromProvider(*AnimationProvider, InMessage, *SkeletalMeshInfo); CacheForWorld.Time = InFrameStartTime; } Component->SetDrawDebugSkeleton(bDrawSkeleton); Component->SetDebugDrawColor(Color); } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-63534"></a>

## FSkeletalMeshPoseTrack::DrawPoses::__anon3846ee7e1702::__anon3846ee7e1802

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 409 · function

```
FSkeletalMeshPoseTrack::DrawPoses::__anon3846ee7e1702::__anon3846ee7e1802(double InStartTime, double InEndTime, uint32 InDepth, const FSkeletalMeshPoseMessage& InMessage)
```

Лямбда AST · строки 409–437

```
408 Захват лямбды — [this, &CacheForWorld, &AnimationProvider, &GameplayProvider, &InFrameStartTime, &InFrameEndTime]
410 Если (InStartTime >= InFrameStartTime && InStartTime <= InFrameEndTime)
412   Объявляет — const FSkeletalMeshInfo* SkeletalMeshInfo = AnimationProvider->FindSkeletalMeshInfo(InMessage.MeshId);
413   Объявляет — const FObjectInfo* SkeletalMeshObjectInfo = GameplayProvider->FindObjectInfo(InMessage.MeshId);
414   Если (SkeletalMeshInfo && SkeletalMeshObjectInfo)
416     Объявляет — UInsightsSkeletalMeshComponent* Component = CacheForWorld.GetComponent();
417     Вызывает Component->SetVisibility(bDrawPose)
419     Если (CacheForWorld.Time != InFrameStartTime)
421       Объявляет — USkeletalMesh* SkeletalMesh = TSoftObjectPtr<USkeletalMesh>(FSoftObjectPath(SkeletalMeshObjectInfo->PathName)).LoadSynchronous();
422       Если (SkeletalMesh)
424         Вызывает Component->SetSkeletalMesh(SkeletalMesh)
427       Вызывает Component->SetPoseFromProvider(*AnimationProvider, InMessage, *SkeletalMeshInfo)
429       Записывает в CacheForWorld.Time значение InFrameStartTime
432     Вызывает Component->SetDrawDebugSkeleton(bDrawSkeleton)
433     Вызывает Component->SetDebugDrawColor(Color)
436 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-63535"></a>

## FSkeletalMeshPoseTrack::GetWorldCache

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 443 · function

```
FSkeletalMeshPoseTrack::FWorldComponentCache & FSkeletalMeshPoseTrack::GetWorldCache(UWorld * InWorld)
```

Границы Ctags · строки 443–448

```
445 Объявляет — FWorldComponentCache& Cache = WorldCache.FindOrAdd(TWeakObjectPtr<UWorld>(InWorld));
446 Записывает в Cache.World значение InWorld
447 Возвращает Cache
```

<a id="sym-63536"></a>

## FSkeletalMeshPoseTrack::FWorldComponentCache::GetComponent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 450 · function

```
UInsightsSkeletalMeshComponent * FSkeletalMeshPoseTrack::FWorldComponentCache::GetComponent()
```

Границы Ctags · строки 450–479

```
452 Если (Actor == nullptr)
454   Объявляет — FActorSpawnParameters ActorSpawnParameters;
455   Записывает в ActorSpawnParameters.bHideFromSceneOutliner значение true
456   Обновляет ActorSpawnParameters.ObjectFlags операцией |= с RF_Transient
458   Записывает в Actor значение World->SpawnActor<AActor>(ActorSpawnParameters)
459   Вызывает Actor->SetActorLabel(TEXT("Insights"))
461   Записывает в Time значение 0.0
464 Если (Component == nullptr)
466   Записывает в Component значение NewObject<UInsightsSkeletalMeshComponent>(Actor)
467   Записывает в Component->PrimaryComponentTick.bStartWithTickEnabled значение false
468   Записывает в Component->PrimaryComponentTick.bCanEverTick значение false
470   Вызывает Actor->AddInstanceComponent(Component)
472   Вызывает Component->SetAnimationMode(EAnimationMode::AnimationCustomMode)
473   Вызывает Component->RegisterComponentWithWorld(World)
475   Записывает в Time значение 0.0
478 Возвращает Component
```

<a id="sym-63537"></a>

## FSkeletalMeshPoseTrack::AddReferencedObjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 481 · function

```
void FSkeletalMeshPoseTrack::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 481–488

```
483 Перебор — for(auto& WorldCacheEntry : WorldCache)
485   Вызывает Collector.AddReferencedObject(WorldCacheEntry.Value.Actor)
486   Вызывает Collector.AddReferencedObject(WorldCacheEntry.Value.Component)
```

<a id="sym-63538"></a>

## FSkeletalMeshPoseTrack::UpdateComponentVisibility

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.cpp, строка 490 · function

```
void FSkeletalMeshPoseTrack::UpdateComponentVisibility()
```

AST · строки 490–499

```
492 Перебор — for(auto& WorldCacheEntry : WorldCache)
494   Если (WorldCacheEntry.Value.Component)
496     Вызывает WorldCacheEntry.Value.Component->SetVisibility(bDrawPose)
```

<a id="sym-63539"></a>

## FSkeletalMeshPoseTrack::FSkeletalMeshPoseTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 31 · prototype

```
FSkeletalMeshPoseTrack::FSkeletalMeshPoseTrack(const FAnimationSharedData & InSharedData,uint64 InObjectID,const TCHAR * InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-63540"></a>

## FSkeletalMeshPoseTrack::~FSkeletalMeshPoseTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 32 · prototype

```
FSkeletalMeshPoseTrack::~FSkeletalMeshPoseTrack()
```

[Разбор связанной реализации](symbols-0064.md#sym-63500)

<a id="sym-63541"></a>

## FSkeletalMeshPoseTrack::BuildDrawState

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 34 · prototype

```
void FSkeletalMeshPoseTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0064.md#sym-63501)

<a id="sym-63542"></a>

## FSkeletalMeshPoseTrack::Draw

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 35 · prototype

```
void FSkeletalMeshPoseTrack::Draw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63504)

<a id="sym-63543"></a>

## FSkeletalMeshPoseTrack::InitTooltip

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 36 · prototype

```
void FSkeletalMeshPoseTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & HoveredTimingEvent) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63505)

<a id="sym-63544"></a>

## FSkeletalMeshPoseTrack::SearchEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 37 · prototype

```
const TSharedPtr<const ITimingEvent> FSkeletalMeshPoseTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63507)

<a id="sym-63545"></a>

## FSkeletalMeshPoseTrack::BuildContextMenu

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 38 · prototype

```
void FSkeletalMeshPoseTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0064.md#sym-63514)

<a id="sym-63546"></a>

## FSkeletalMeshPoseTrack::SetDrawPose

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 41 · function

```
void FSkeletalMeshPoseTrack::SetDrawPose(bool bInDrawPose)
```

Выполняет присваивание bDrawPose из bInDrawPose. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в bDrawPose значение bInDrawPose
```

<a id="sym-63547"></a>

## FSkeletalMeshPoseTrack::ShouldDrawPose

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 42 · function

```
bool FSkeletalMeshPoseTrack::ShouldDrawPose() const
```

AST · строки 42–42

```
42 Возвращает bDrawPose
```

<a id="sym-63548"></a>

## FSkeletalMeshPoseTrack::ShouldDrawSkeleton

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 43 · function

```
bool FSkeletalMeshPoseTrack::ShouldDrawSkeleton() const
```

AST · строки 43–43

```
43 Возвращает bDrawSkeleton
```

<a id="sym-63549"></a>

## FSkeletalMeshPoseTrack::MarkPotentiallyDebugged

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 46 · function

```
void FSkeletalMeshPoseTrack::MarkPotentiallyDebugged()
```

Выполняет присваивание bPotentiallyDebugged из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в bPotentiallyDebugged значение true
```

<a id="sym-63550"></a>

## FSkeletalMeshPoseTrack::IsPotentiallyDebugged

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 47 · function

```
bool FSkeletalMeshPoseTrack::IsPotentiallyDebugged() const
```

AST · строки 47–47

```
47 Возвращает bPotentiallyDebugged
```

<a id="sym-63551"></a>

## FSkeletalMeshPoseTrack::GetComponent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 51 · prototype

```
USkeletalMeshComponent * FSkeletalMeshPoseTrack::GetComponent(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0064.md#sym-63531)

Комментарий исходника

```
Get the component for the specified world
```

<a id="sym-63552"></a>

## FSkeletalMeshPoseTrack::OnWorldCleanup

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 54 · prototype

```
void FSkeletalMeshPoseTrack::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0064.md#sym-63529)

Комментарий исходника

```
Handle worlds being torn down
```

<a id="sym-63553"></a>

## FSkeletalMeshPoseTrack::RemoveWorld

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 55 · prototype

```
void FSkeletalMeshPoseTrack::RemoveWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0064.md#sym-63530)

<a id="sym-63554"></a>

## FSkeletalMeshPoseTrack::DrawPoses

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 58 · prototype

```
void FSkeletalMeshPoseTrack::DrawPoses(UWorld * InWorld,double InTime,double InFrameStartTime,double InFrameEndTime)
```

[Разбор связанной реализации](symbols-0064.md#sym-63532)

Комментарий исходника

```
Draw poses at the specified time
```

<a id="sym-63555"></a>

## FSkeletalMeshPoseTrack::AddReferencedObjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 61 · prototype

```
void FSkeletalMeshPoseTrack::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0064.md#sym-63537)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-63556"></a>

## FSkeletalMeshPoseTrack::GetReferencerName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 62 · function

```
FString FSkeletalMeshPoseTrack::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "InsightsSkeletalMeshPoseTrack". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает TEXT("InsightsSkeletalMeshPoseTrack")
```

<a id="sym-63557"></a>

## FSkeletalMeshPoseTrack::FindSkeletalMeshPoseMessage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 67 · prototype

```
void FSkeletalMeshPoseTrack::FindSkeletalMeshPoseMessage(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const FSkeletalMeshPoseMessage &)> InFoundPredicate) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63509)

Комментарий исходника

```
Helper function used to find a skeletal mesh pose
```

<a id="sym-63558"></a>

## FSkeletalMeshPoseTrack::UpdateComponentVisibility

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 71 · prototype

```
void FSkeletalMeshPoseTrack::UpdateComponentVisibility()
```

[Разбор связанной реализации](symbols-0064.md#sym-63538)

Комментарий исходника

```
Updates component visibility based on draw pose flag
```

<a id="sym-63559"></a>

## FSkeletalMeshPoseTrack::FWorldComponentCache::FWorldComponentCache

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 93 · function

```
FSkeletalMeshPoseTrack::FWorldComponentCache::FWorldComponentCache()
```

AST · строки 93–98

```
94 Инициализирует — : World(nullptr) , Actor(nullptr) , Component(nullptr) , Time(0.0)
98 Пустое тело функции.
```

<a id="sym-63560"></a>

## FSkeletalMeshPoseTrack::FWorldComponentCache::GetComponent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 101 · prototype

```
UInsightsSkeletalMeshComponent * FSkeletalMeshPoseTrack::FWorldComponentCache::GetComponent()
```

[Разбор связанной реализации](symbols-0064.md#sym-63536)

Комментарий исходника

```
Get a cached component for this world
```

<a id="sym-63561"></a>

## FSkeletalMeshPoseTrack::GetWorldCache

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/SkeletalMeshPoseTrack.h, строка 117 · prototype

```
FWorldComponentCache & FSkeletalMeshPoseTrack::GetWorldCache(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0064.md#sym-63535)

Комментарий исходника

```
Get the cached data for a world
```

<a id="sym-63562"></a>

## FVariantTreeNode::GetValueAsString

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.cpp, строка 11 · function

```
FString FVariantTreeNode::GetValueAsString(const TraceServices::IAnalysisSession & InAnalysisSession) const
```

AST · строки 11–69

```
13 Выбор ветви — switch(Value.Type)
15   Ветка EAnimNodeValueType::Bool
16     Возвращает (Value.Bool.bValue ? LOCTEXT("true", "true") : LOCTEXT("false", "false")).ToString()
17   Ветка EAnimNodeValueType::Int32
18     Возвращает FText::AsNumber(Value.Int32.Value).ToString()
19   Ветка EAnimNodeValueType::Float
20     Возвращает FText::AsNumber(Value.Float.Value).ToString()
21   Ветка EAnimNodeValueType::Vector2D
22     Возвращает FText::Format(LOCTEXT("Vector2DFormat", "{0}, {1}"), FText::AsNumber(Value.Vector2D.Value.X), FText::AsNumber(Value.Vector2D.Value.Y)).ToString()
23   Ветка EAnimNodeValueType::Vector
24     Возвращает FText::Format(LOCTEXT("VectorFormat", "{0}, {1}, {2}"), FText::AsNumber(Value.Vector.Value.X), FText::AsNumber(Value.Vector.Value.Y), FText::AsNumber(Value.Vector.Value.Z)).ToString()
25   Ветка EAnimNodeValueType::String
26     Возвращает Value.String.Value
27   Ветка EAnimNodeValueType::Object
29     Объявляет — const FGameplayProvider* GameplayProvider = InAnalysisSession.ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
30     Если (GameplayProvider)
32       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
34       Объявляет — const FObjectInfo& ObjectInfo = GameplayProvider->GetObjectInfo(Value.Object.Value);
35       Возвращает ObjectInfo.PathName
38     Выходит из ближайшего цикла или switch — break;
40   Ветка EAnimNodeValueType::Class
42     Объявляет — const FGameplayProvider* GameplayProvider = InAnalysisSession.ReadProvider<FGameplayProvider>(FGameplayProvider::ProviderName);
43     Если (GameplayProvider)
45       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
47       Объявляет — const FClassInfo& ClassInfo = GameplayProvider->GetClassInfo(Value.Class.Value);
48       Возвращает ClassInfo.PathName
51     Выходит из ближайшего цикла или switch — break;
53   Ветка EAnimNodeValueType::AnimNode
55     Объявляет — const FAnimationProvider* AnimationProvider = InAnalysisSession.ReadProvider<FAnimationProvider>(FAnimationProvider::ProviderName);
56     Если (AnimationProvider)
58       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*AnimationProvider);
60       Объявляет — const FAnimNodeInfo* AnimNodeInfo = AnimationProvider->FindAnimNodeInfo(Value.AnimNode.Value, Value.AnimNode.AnimInstanceId);
61       Возвращает AnimNodeInfo ? AnimNodeInfo->Name : TEXT("")
64     Выходит из ближайшего цикла или switch — break;
68 Возвращает FString()
```

<a id="sym-63563"></a>

## FVariantTreeNode::FVariantTreeNode

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 21 · function

```
FVariantTreeNode::FVariantTreeNode(const FText & InName,const FVariantValue & InValue,uint64 InId=INDEX_NONE)
```

AST · строки 21–26

```
22 Инициализирует — : Name(InName) , Value(InValue) , PropertyNameId(0) , Id(InId)
26 Пустое тело функции.
```

<a id="sym-63564"></a>

## FVariantTreeNode::FVariantTreeNode

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 28 · function

```
FVariantTreeNode::FVariantTreeNode(const FText & InName,const FVariantValue & InValue,uint32 InPropertyNamedId=0,uint64 InId=INDEX_NONE)
```

AST · строки 28–33

```
29 Инициализирует — : Name(InName) , Value(InValue) , PropertyNameId(InPropertyNamedId) , Id(InId)
33 Пустое тело функции.
```

<a id="sym-63565"></a>

## FVariantTreeNode::AddChild

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 35 · function

```
const TSharedRef<FVariantTreeNode> & FVariantTreeNode::AddChild(const TSharedRef<FVariantTreeNode> & InChild)
```

Границы Ctags · строки 35–40

```
37 Вызывает check(!InChild->Parent.IsValid())
38 Записывает в InChild->Parent значение SharedThis(this)
39 Возвращает Children.Add_GetRef(InChild)
```

<a id="sym-63566"></a>

## FVariantTreeNode::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 42 · function

```
FText FVariantTreeNode::GetName() const
```

AST · строки 42–42

```
42 Возвращает Name
```

<a id="sym-63567"></a>

## FVariantTreeNode::GetValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 44 · function

```
const FVariantValue & FVariantTreeNode::GetValue() const
```

Границы Ctags · строки 44–44

```
44 Возвращает Value
```

<a id="sym-63568"></a>

## FVariantTreeNode::GetValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 46 · function

```
FVariantValue & FVariantTreeNode::GetValue()
```

Границы Ctags · строки 46–46

```
46 Возвращает Value
```

<a id="sym-63569"></a>

## FVariantTreeNode::GetParent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 48 · function

```
TSharedPtr<FVariantTreeNode> FVariantTreeNode::GetParent() const
```

Возвращает результат Parent.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает Parent.Pin()
```

<a id="sym-63570"></a>

## FVariantTreeNode::GetChildren

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 50 · function

```
const TArray<TSharedRef<FVariantTreeNode>> & FVariantTreeNode::GetChildren() const
```

Границы Ctags · строки 50–50

```
50 Возвращает Children
```

<a id="sym-63571"></a>

## FVariantTreeNode::GetId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 52 · function

```
uint64 FVariantTreeNode::GetId() const
```

AST · строки 52–52

```
52 Возвращает Id
```

<a id="sym-63572"></a>

## FVariantTreeNode::GetPropertyNamedId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 54 · function

```
uint32 FVariantTreeNode::GetPropertyNamedId() const
```

AST · строки 54–54

```
54 Возвращает PropertyNameId
```

<a id="sym-63573"></a>

## FVariantTreeNode::SetPropertyNameId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 56 · function

```
void FVariantTreeNode::SetPropertyNameId(uint32 InPropertyNameId)
```

Выполняет присваивание PropertyNameId из InPropertyNameId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в PropertyNameId значение InPropertyNameId
```

<a id="sym-63574"></a>

## FVariantTreeNode::SetFilterState

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 58 · function

```
void FVariantTreeNode::SetFilterState(EVariantTreeNodeFilterState InFilterState)
```

Выполняет присваивание FilterState из InFilterState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–58

```
58 Записывает в FilterState значение InFilterState
```

<a id="sym-63575"></a>

## FVariantTreeNode::GetFilterState

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 60 · function

```
EVariantTreeNodeFilterState FVariantTreeNode::GetFilterState() const
```

AST · строки 60–60

```
60 Возвращает FilterState
```

<a id="sym-63576"></a>

## FVariantTreeNode::GetValueAsString

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 62 · prototype

```
FString FVariantTreeNode::GetValueAsString(const TraceServices::IAnalysisSession & InAnalysisSession) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63562)

<a id="sym-63577"></a>

## FVariantTreeNode::MakeHeader

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 64 · function

```
TSharedRef<FVariantTreeNode> FVariantTreeNode::MakeHeader(const FText & InName,uint64 InId)
```

AST · строки 64–71

```
66 Объявляет — FVariantValue Value;
67 Записывает в Value.Type значение EAnimNodeValueType::String
68 Записывает в Value.String.Value значение TEXT("")
70 Возвращает MakeShared<FVariantTreeNode>(InName, Value, InId)
```

<a id="sym-63578"></a>

## FVariantTreeNode::MakeBool

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 73 · function

```
TSharedRef<FVariantTreeNode> FVariantTreeNode::MakeBool(const FText & InName,bool InValue,uint64 InId=INDEX_NONE)
```

AST · строки 73–80

```
75 Объявляет — FVariantValue Value;
76 Записывает в Value.Type значение EAnimNodeValueType::Bool
77 Записывает в Value.Bool.bValue значение InValue
79 Возвращает MakeShared<FVariantTreeNode>(InName, Value, InId)
```

<a id="sym-63579"></a>

## FVariantTreeNode::MakeInt32

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 82 · function

```
TSharedRef<FVariantTreeNode> FVariantTreeNode::MakeInt32(const FText & InName,int32 InValue,uint64 InId=INDEX_NONE)
```

AST · строки 82–89

```
84 Объявляет — FVariantValue Value;
85 Записывает в Value.Type значение EAnimNodeValueType::Int32
86 Записывает в Value.Int32.Value значение InValue
88 Возвращает MakeShared<FVariantTreeNode>(InName, Value, InId)
```

<a id="sym-63580"></a>

## FVariantTreeNode::MakeFloat

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 91 · function

```
TSharedRef<FVariantTreeNode> FVariantTreeNode::MakeFloat(const FText & InName,float InValue,uint64 InId=INDEX_NONE)
```

AST · строки 91–98

```
93 Объявляет — FVariantValue Value;
94 Записывает в Value.Type значение EAnimNodeValueType::Float
95 Записывает в Value.Float.Value значение InValue
97 Возвращает MakeShared<FVariantTreeNode>(InName, Value, InId)
```

<a id="sym-63581"></a>

## FVariantTreeNode::MakeVector2D

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 100 · function

```
TSharedRef<FVariantTreeNode> FVariantTreeNode::MakeVector2D(const FText & InName,const FVector2D & InValue,uint64 InId=INDEX_NONE)
```

AST · строки 100–107

```
102 Объявляет — FVariantValue Value;
103 Записывает в Value.Type значение EAnimNodeValueType::Vector2D
104 Записывает в Value.Vector2D.Value значение InValue
106 Возвращает MakeShared<FVariantTreeNode>(InName, Value, InId)
```

<a id="sym-63582"></a>

## FVariantTreeNode::MakeVector

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 110 · function

```
TSharedRef<FVariantTreeNode> FVariantTreeNode::MakeVector(const FText & InName,const FVector & InValue,uint64 InId=INDEX_NONE)
```

AST · строки 110–117

```
112 Объявляет — FVariantValue Value;
113 Записывает в Value.Type значение EAnimNodeValueType::Vector
114 Записывает в Value.Vector.Value значение InValue
116 Возвращает MakeShared<FVariantTreeNode>(InName, Value, InId)
```

<a id="sym-63583"></a>

## FVariantTreeNode::MakeString

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 119 · function

```
TSharedRef<FVariantTreeNode> FVariantTreeNode::MakeString(const FText & InName,const TCHAR * InValue,uint64 InId=INDEX_NONE)
```

AST · строки 119–126

```
121 Объявляет — FVariantValue Value;
122 Записывает в Value.Type значение EAnimNodeValueType::String
123 Записывает в Value.String.Value значение InValue
125 Возвращает MakeShared<FVariantTreeNode>(InName, Value, InId)
```

<a id="sym-63584"></a>

## FVariantTreeNode::MakeObject

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 128 · function

```
TSharedRef<FVariantTreeNode> FVariantTreeNode::MakeObject(const FText & InName,uint64 InValue,uint64 InId=INDEX_NONE,float PlaybackTime=0.0f,float BlendX=0.0f,float BlendY=0.0f)
```

AST · строки 128–138

```
130 Объявляет — FVariantValue Value;
131 Записывает в Value.Type значение EAnimNodeValueType::Object
132 Записывает в Value.Object.Value значение InValue
133 Записывает в Value.Object.PlaybackTime значение PlaybackTime
134 Записывает в Value.Object.BlendX значение BlendX
135 Записывает в Value.Object.BlendY значение BlendY
137 Возвращает MakeShared<FVariantTreeNode>(InName, Value, InId)
```

<a id="sym-63585"></a>

## FVariantTreeNode::MakeClass

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 140 · function

```
TSharedRef<FVariantTreeNode> FVariantTreeNode::MakeClass(const FText & InName,uint64 InValue,uint64 InId=INDEX_NONE)
```

AST · строки 140–147

```
142 Объявляет — FVariantValue Value;
143 Записывает в Value.Type значение EAnimNodeValueType::Class
144 Записывает в Value.Class.Value значение InValue
146 Возвращает MakeShared<FVariantTreeNode>(InName, Value, InId)
```

<a id="sym-63586"></a>

## FVariantTreeNode::MakeAnimNode

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Private/VariantTreeNode.h, строка 149 · function

```
TSharedRef<FVariantTreeNode> FVariantTreeNode::MakeAnimNode(const FText & InName,uint64 InValue,uint64 InAnimInstanceId,uint64 InId=INDEX_NONE)
```

AST · строки 149–157

```
151 Объявляет — FVariantValue Value;
152 Записывает в Value.Type значение EAnimNodeValueType::AnimNode
153 Записывает в Value.AnimNode.Value значение InValue
154 Записывает в Value.AnimNode.AnimInstanceId значение InAnimInstanceId
156 Возвращает MakeShared<FVariantTreeNode>(InName, Value, InId)
```

<a id="sym-63587"></a>

## FVariantValue::FVariantValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 154 · function

```
FVariantValue::FVariantValue()
```

AST · строки 154–157

```
155 Инициализирует — : Vector(FVector::ZeroVector)
156 Пустое тело функции.
```

<a id="sym-63588"></a>

## FVariantValue::FVector2DEntry::FVector2DEntry

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 161 · function

```
FVariantValue::FVector2DEntry::FVector2DEntry(const FVector2D & InVector)
```

AST · строки 161–163

```
162 Инициализирует — : Value(InVector)
163 Пустое тело функции.
```

<a id="sym-63589"></a>

## FVariantValue::FVectorEntry::FVectorEntry

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 170 · function

```
FVariantValue::FVectorEntry::FVectorEntry(const FVector & InVector)
```

AST · строки 170–172

```
171 Инициализирует — : Value(InVector)
172 Пустое тело функции.
```

<a id="sym-63590"></a>

## IAnimationProvider::EnumerateSkeletalMeshPoseTimelines

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 344 · prototype

```
void IAnimationProvider::EnumerateSkeletalMeshPoseTimelines(TFunctionRef<void (uint64 ObjectId,const SkeletalMeshPoseTimeline &)> Callback) const
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63591"></a>

## IAnimationProvider::ReadSkeletalMeshPoseTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 345 · prototype

```
bool IAnimationProvider::ReadSkeletalMeshPoseTimeline(uint64 InObjectId,TFunctionRef<void (const SkeletalMeshPoseTimeline &,bool)> Callback) const
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63592"></a>

## IAnimationProvider::GetSkeletalMeshComponentSpacePose

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 346 · prototype

```
void IAnimationProvider::GetSkeletalMeshComponentSpacePose(const FSkeletalMeshPoseMessage & InMessage,const FSkeletalMeshInfo & InMeshInfo,FTransform & OutComponentToWorld,TArray<FTransform> & OutTransforms) const
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63593"></a>

## IAnimationProvider::EnumerateSkeletalMeshCurveIds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 347 · prototype

```
void IAnimationProvider::EnumerateSkeletalMeshCurveIds(uint64 InObjectId,TFunctionRef<void (uint32)> Callback) const
```

Явное объявление · строки 347–347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63594"></a>

## IAnimationProvider::GetPoseWatchData

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 348 · prototype

```
void IAnimationProvider::GetPoseWatchData(const FPoseWatchMessage & InMessage,TArray<FTransform> & BoneTransforms,TArray<uint16> & RequiredBones) const
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63595"></a>

## IAnimationProvider::EnumerateSkeletalMeshCurves

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 349 · prototype

```
void IAnimationProvider::EnumerateSkeletalMeshCurves(const FSkeletalMeshPoseMessage & InMessage,TFunctionRef<void (const FSkeletalMeshNamedCurve &)> Callback) const
```

Явное объявление · строки 349–349

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63596"></a>

## IAnimationProvider::EnumeratePoseWatchCurves

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 350 · prototype

```
void IAnimationProvider::EnumeratePoseWatchCurves(const FPoseWatchMessage & InMessage,TFunctionRef<void (const FSkeletalMeshNamedCurve &)> Callback) const
```

Явное объявление · строки 350–350

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63597"></a>

## IAnimationProvider::EnumerateExternalMorphSets

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 351 · prototype

```
void IAnimationProvider::EnumerateExternalMorphSets(const FSkeletalMeshPoseMessage & InMessage,TFunctionRef<void (const FExternalMorphWeightMessage &)> Callback) const
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63598"></a>

## IAnimationProvider::ReadTickRecordTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 352 · prototype

```
bool IAnimationProvider::ReadTickRecordTimeline(uint64 InObjectId,TFunctionRef<void (const TickRecordTimeline &)> Callback) const
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63599"></a>

## IAnimationProvider::ReadInertializationTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 353 · prototype

```
bool IAnimationProvider::ReadInertializationTimeline(uint64 InObjectId,TFunctionRef<void (const InertializationTimeline &)> Callback) const
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63600"></a>

## IAnimationProvider::EnumerateInertializationNodes

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 354 · prototype

```
void IAnimationProvider::EnumerateInertializationNodes(uint64 InObjectId,TFunctionRef<void (int32,EInertializationType)> Callback) const
```

Явное объявление · строки 354–354

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63601"></a>

## IAnimationProvider::EnumerateTickRecordIds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 355 · prototype

```
void IAnimationProvider::EnumerateTickRecordIds(uint64 InObjectId,TFunctionRef<void (uint64,int32)> Callback) const
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63602"></a>

## IAnimationProvider::EnumerateAnimGraphTimelines

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 356 · prototype

```
void IAnimationProvider::EnumerateAnimGraphTimelines(TFunctionRef<void (uint64 ObjectId,const AnimGraphTimeline &)> Callback) const
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63603"></a>

## IAnimationProvider::ReadAnimGraphTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 357 · prototype

```
bool IAnimationProvider::ReadAnimGraphTimeline(uint64 InObjectId,TFunctionRef<void (const AnimGraphTimeline &)> Callback) const
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63604"></a>

## IAnimationProvider::ReadAnimNodesTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 358 · prototype

```
bool IAnimationProvider::ReadAnimNodesTimeline(uint64 InObjectId,TFunctionRef<void (const AnimNodesTimeline &)> Callback) const
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63605"></a>

## IAnimationProvider::ReadAnimNodeValuesTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 359 · prototype

```
bool IAnimationProvider::ReadAnimNodeValuesTimeline(uint64 InObjectId,TFunctionRef<void (const AnimNodeValuesTimeline &)> Callback) const
```

Явное объявление · строки 359–359

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63606"></a>

## IAnimationProvider::ReadAnimAttributesTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 360 · prototype

```
bool IAnimationProvider::ReadAnimAttributesTimeline(uint64 InObjectId,TFunctionRef<void (const AnimAttributeTimeline &)> Callback) const
```

Явное объявление · строки 360–360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63607"></a>

## IAnimationProvider::ReadAnimSequencePlayersTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 361 · prototype

```
bool IAnimationProvider::ReadAnimSequencePlayersTimeline(uint64 InObjectId,TFunctionRef<void (const AnimSequencePlayersTimeline &)> Callback) const
```

Явное объявление · строки 361–361

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63608"></a>

## IAnimationProvider::ReadAnimBlendSpacePlayersTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 362 · prototype

```
bool IAnimationProvider::ReadAnimBlendSpacePlayersTimeline(uint64 InObjectId,TFunctionRef<void (const BlendSpacePlayersTimeline &)> Callback) const
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63609"></a>

## IAnimationProvider::ReadStateMachinesTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 363 · prototype

```
bool IAnimationProvider::ReadStateMachinesTimeline(uint64 InObjectId,TFunctionRef<void (const StateMachinesTimeline &)> Callback) const
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63610"></a>

## IAnimationProvider::ReadNotifyTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 364 · prototype

```
bool IAnimationProvider::ReadNotifyTimeline(uint64 InObjectId,TFunctionRef<void (const AnimNotifyTimeline &)> Callback) const
```

Явное объявление · строки 364–364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63611"></a>

## IAnimationProvider::EnumerateNotifyStateTimelines

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 365 · prototype

```
void IAnimationProvider::EnumerateNotifyStateTimelines(uint64 InObjectId,TFunctionRef<void (uint64,const AnimNotifyTimeline &)> Callback) const
```

Явное объявление · строки 365–365

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63612"></a>

## IAnimationProvider::ReadMontageTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 366 · prototype

```
bool IAnimationProvider::ReadMontageTimeline(uint64 InObjectId,TFunctionRef<void (const AnimMontageTimeline &)> Callback) const
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63613"></a>

## IAnimationProvider::EnumerateMontageIds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 367 · prototype

```
void IAnimationProvider::EnumerateMontageIds(uint64 InObjectId,TFunctionRef<void (uint64)> Callback) const
```

Явное объявление · строки 367–367

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63614"></a>

## IAnimationProvider::ReadAnimSyncTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 368 · prototype

```
bool IAnimationProvider::ReadAnimSyncTimeline(uint64 InObjectId,TFunctionRef<void (const AnimSyncTimeline &)> Callback) const
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63615"></a>

## IAnimationProvider::ReadPoseWatchTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 369 · prototype

```
bool IAnimationProvider::ReadPoseWatchTimeline(uint64 InObjectId,TFunctionRef<void (const PoseWatchTimeline &)> Callback) const
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63616"></a>

## IAnimationProvider::FindSkeletalMeshInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 370 · prototype

```
const FSkeletalMeshInfo * IAnimationProvider::FindSkeletalMeshInfo(uint64 InObjectId) const
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63617"></a>

## IAnimationProvider::FindAnimNodeInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 371 · prototype

```
const FAnimNodeInfo * IAnimationProvider::FindAnimNodeInfo(int32 InNodeId,uint64 InAnimInstanceId) const
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63618"></a>

## IAnimationProvider::GetName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 372 · prototype

```
const TCHAR * IAnimationProvider::GetName(uint32 InId) const
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63619"></a>

## IAnimationProvider::FormatNodeKeyValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 373 · prototype

```
FText IAnimationProvider::FormatNodeKeyValue(const FAnimNodeValueMessage & InMessage) const
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63620"></a>

## IAnimationProvider::FormatNodeValue

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IAnimationProvider.h, строка 374 · prototype

```
FText IAnimationProvider::FormatNodeValue(const FAnimNodeValueMessage & InMessage) const
```

Явное объявление · строки 374–374

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63621"></a>

## IGameplayInsightsModule::EnableObjectPropertyTrace

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayInsightsModule.h, строка 25 · prototype

```
void IGameplayInsightsModule::EnableObjectPropertyTrace(UObject * Object,bool bEnable=true)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63622"></a>

## IGameplayInsightsModule::IsObjectPropertyTraceEnabled

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayInsightsModule.h, строка 27 · prototype

```
bool IGameplayInsightsModule::IsObjectPropertyTraceEnabled(UObject * Object)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63623"></a>

## IGameplayInsightsModule::StartTrace

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayInsightsModule.h, строка 29 · prototype

```
void IGameplayInsightsModule::StartTrace()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63624"></a>

## FObjectInfo::FObjectInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 33 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FObjectInfo::FObjectInfo(const FObjectInfo & Other)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-63625"></a>

## FObjectInfo::FObjectInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 34 · prototype

```
FObjectInfo::FObjectInfo(FObjectInfo && Other)
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-63626"></a>

## FObjectInfo::operator =

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 35 · prototype

```
FObjectInfo & FObjectInfo::operator =(const FObjectInfo & Other)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-63627"></a>

## FObjectInfo::operator =

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 36 · prototype

```
FObjectInfo & FObjectInfo::operator =(FObjectInfo && Other)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-63628"></a>

## FObjectInfo::FObjectInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 39 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FObjectInfo::FObjectInfo(const RewindDebugger::FObjectId & ObjectId,const RewindDebugger::FObjectId & OuterObjectId,const uint64 ClassId,const TCHAR * Name,const TCHAR * PathName,EObjectInfoFlags Flags)
```

AST · строки 39–48

```
41 Инициализирует — : ObjectId(ObjectId) , OuterObjectId(OuterObjectId) , ClassId(ClassId) , Name(Name) , PathName(PathName) , Flags(Flags)
47 Пустое тело функции.
```

<a id="sym-63629"></a>

## FObjectInfo::GetId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 51 · function

```
const RewindDebugger::FObjectId & FObjectInfo::GetId() const
```

Границы Ctags · строки 51–54

```
53 Возвращает ObjectId
```

<a id="sym-63630"></a>

## FObjectInfo::GetOuterId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 57 · function

```
const RewindDebugger::FObjectId & FObjectInfo::GetOuterId() const
```

Границы Ctags · строки 57–60

```
59 Возвращает OuterObjectId
```

<a id="sym-63631"></a>

## FObjectInfo::GetUObjectId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 63 · function

```
uint64 FObjectInfo::GetUObjectId() const
```

Возвращает результат ObjectId.GetMainId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает ObjectId.GetMainId()
```

<a id="sym-63632"></a>

## FObjectInfo::GetOuterUObjectId

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 69 · function

```
uint64 FObjectInfo::GetOuterUObjectId() const
```

Возвращает результат OuterObjectId.GetMainId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает OuterObjectId.GetMainId()
```

<a id="sym-63633"></a>

## FObjectEventMessage::FObjectEventMessage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 117 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FObjectEventMessage::FObjectEventMessage()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-63634"></a>

## FObjectEventMessage::FObjectEventMessage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 118 · prototype

```
FObjectEventMessage::FObjectEventMessage(const FObjectEventMessage & Other)
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-63635"></a>

## FObjectEventMessage::FObjectEventMessage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 119 · prototype

```
FObjectEventMessage::FObjectEventMessage(FObjectEventMessage && Other)
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-63636"></a>

## FObjectEventMessage::operator =

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 120 · prototype

```
FObjectEventMessage & FObjectEventMessage::operator =(const FObjectEventMessage & Other)
```

Явное объявление · строки 120–120

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-63637"></a>

## FObjectEventMessage::operator =

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 121 · prototype

```
FObjectEventMessage & FObjectEventMessage::operator =(FObjectEventMessage && Other)
```

Явное объявление · строки 121–121

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-63638"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 184 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnObjectEndPlay,uint64,double,const FObjectInfo &)
```

Явное объявление · строки 184–184

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnObjectEndPlay,uint64,double,const FObjectInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-63639"></a>

## IGameplayProvider::ReadObjectEventsTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 194 · prototype

```
bool IGameplayProvider::ReadObjectEventsTimeline(const RewindDebugger::FObjectId & InObjectId,TFunctionRef<void (const ObjectEventsTimeline &)> Callback) const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63640"></a>

## IGameplayProvider::ReadObjectEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 195 · prototype

```
bool IGameplayProvider::ReadObjectEvent(const RewindDebugger::FObjectId & InObjectId,uint64 InMessageId,TFunctionRef<void (const FObjectEventMessage &)> Callback) const
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63641"></a>

## IGameplayProvider::ReadObjectPropertiesTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 196 · prototype

```
bool IGameplayProvider::ReadObjectPropertiesTimeline(uint64 InObjectId,TFunctionRef<void (const ObjectPropertiesTimeline &)> Callback) const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63642"></a>

## IGameplayProvider::ReadObjectPropertiesStorage

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 197 · prototype

```
bool IGameplayProvider::ReadObjectPropertiesStorage(uint64 InObjectId,const FObjectPropertiesMessage & InMessage,TFunctionRef<void (const TConstArrayView<FObjectPropertyValue> &)> Callback) const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63643"></a>

## IGameplayProvider::EnumerateObjectPropertyValues

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 198 · prototype

```
void IGameplayProvider::EnumerateObjectPropertyValues(uint64 InObjectId,const FObjectPropertiesMessage & InMessage,TFunctionRef<void (const FObjectPropertyValue &)> Callback) const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63644"></a>

## IGameplayProvider::EnumerateObjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 199 · prototype

```
void IGameplayProvider::EnumerateObjects(TFunctionRef<void (const FObjectInfo &)> Callback) const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63645"></a>

## IGameplayProvider::EnumerateObjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 200 · prototype

```
void IGameplayProvider::EnumerateObjects(double StartTime,double EndTime,TFunctionRef<void (const FObjectInfo &)> Callback) const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63646"></a>

## IGameplayProvider::EnumerateWorlds

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 201 · prototype

```
void IGameplayProvider::EnumerateWorlds(TFunctionRef<void (const FWorldInfo &)> Callback) const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63647"></a>

## IGameplayProvider::EnumerateSubobjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 202 · prototype

```
void IGameplayProvider::EnumerateSubobjects(const RewindDebugger::FObjectId & InObjectId,TFunctionRef<void (const RewindDebugger::FObjectId & SubObjectId)> Callback) const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63648"></a>

## IGameplayProvider::FindPropertyValueFromStorageIndex

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 203 · prototype

```
const FObjectPropertyValue * IGameplayProvider::FindPropertyValueFromStorageIndex(uint64 InObjectId,int64 InStorageIndex) const
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63649"></a>

## IGameplayProvider::FindClassInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 204 · prototype

```
const FClassInfo * IGameplayProvider::FindClassInfo(uint64 InClassId) const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63650"></a>

## IGameplayProvider::FindType

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 205 · prototype

```
const UStruct * IGameplayProvider::FindType(uint64 InTypeId,bool bSearchBlueprints) const
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63651"></a>

## IGameplayProvider::FindClass

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 207 · function

```
const UClass * IGameplayProvider::FindClass(const uint64 InClassId,const bool bSearchBlueprints) const
```

AST · строки 207–210

```
209 Возвращает Cast<UClass>(FindType(InClassId, bSearchBlueprints))
```

<a id="sym-63652"></a>

## IGameplayProvider::FindClassInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 211 · prototype

```
const FClassInfo * IGameplayProvider::FindClassInfo(const TCHAR * InClassPath) const
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63653"></a>

## IGameplayProvider::IsSubClassOf

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 212 · prototype

```
bool IGameplayProvider::IsSubClassOf(uint64 InSubClassId,uint64 InParentClassId) const
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63654"></a>

## IGameplayProvider::FindObjectInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 213 · prototype

```
const FObjectInfo * IGameplayProvider::FindObjectInfo(const uint64 InObjectId) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63678)

<a id="sym-63655"></a>

## IGameplayProvider::FindObjectInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 214 · prototype

```
const FObjectInfo * IGameplayProvider::FindObjectInfo(const RewindDebugger::FObjectId & InObjectId) const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63656"></a>

## IGameplayProvider::FindWorldInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 215 · prototype

```
const FWorldInfo * IGameplayProvider::FindWorldInfo(uint64 InObjectId) const
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63657"></a>

## IGameplayProvider::FindWorldInfoFromObject

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 216 · prototype

```
const FWorldInfo * IGameplayProvider::FindWorldInfoFromObject(uint64 InObjectId) const
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63658"></a>

## IGameplayProvider::IsWorld

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 217 · prototype

```
bool IGameplayProvider::IsWorld(uint64 InObjectId) const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63659"></a>

## IGameplayProvider::GetClassInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 218 · prototype

```
const FClassInfo & IGameplayProvider::GetClassInfo(uint64 InClassId) const
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63660"></a>

## IGameplayProvider::GetClassInfoFromObject

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 219 · prototype

```
const FClassInfo & IGameplayProvider::GetClassInfoFromObject(uint64 InObjectId) const
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63661"></a>

## IGameplayProvider::GetObjectInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 220 · prototype

```
const FObjectInfo & IGameplayProvider::GetObjectInfo(const uint64 InObjectId) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63679)

<a id="sym-63662"></a>

## IGameplayProvider::GetObjectInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 221 · prototype

```
const FObjectInfo & IGameplayProvider::GetObjectInfo(const RewindDebugger::FObjectId & InObjectId) const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63663"></a>

## IGameplayProvider::OnObjectEndPlay

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 222 · prototype

```
FOnObjectEndPlay & IGameplayProvider::OnObjectEndPlay()
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63664"></a>

## IGameplayProvider::GetPropertyName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 223 · prototype

```
const TCHAR * IGameplayProvider::GetPropertyName(uint32 InPropertyStringId) const
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63665"></a>

## IGameplayProvider::GetRecordingInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 224 · prototype

```
const RecordingInfoTimeline * IGameplayProvider::GetRecordingInfo(uint32 RecordingId) const
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63666"></a>

## IGameplayProvider::ReadViewTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 225 · prototype

```
void IGameplayProvider::ReadViewTimeline(TFunctionRef<void (const ViewTimeline &)> Callback) const
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63667"></a>

## IGameplayProvider::FindPossessingController

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 226 · prototype

```
uint64 IGameplayProvider::FindPossessingController(uint64 Pawn,double Time) const
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63668"></a>

## IGameplayProvider::GetObjectTraceLifetime

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 227 · prototype

```
TRange<double> IGameplayProvider::GetObjectTraceLifetime(const RewindDebugger::FObjectId & InObjectId) const
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63669"></a>

## IGameplayProvider::GetObjectRecordingLifetime

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 228 · prototype

```
TRange<double> IGameplayProvider::GetObjectRecordingLifetime(const RewindDebugger::FObjectId & InObjectId) const
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63670"></a>

## IGameplayProvider::GetRecordingDuration

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 229 · prototype

```
double IGameplayProvider::GetRecordingDuration() const
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63671"></a>

## IGameplayProvider::FindIconForClass

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 230 · prototype

```
FSlateIcon IGameplayProvider::FindIconForClass(uint64 ClassId) const
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63672"></a>

## IGameplayProvider::GetObjectTransform

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 231 · prototype

```
bool IGameplayProvider::GetObjectTransform(uint64 InObjectId,double InStartTime,double InEndTime,FTransform & OutTransform) const
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-63673"></a>

## IGameplayProvider::ReadObjectEventsTimeline

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 234 · function

```
bool IGameplayProvider::ReadObjectEventsTimeline(uint64 InObjectId,TFunctionRef<void (const ObjectEventsTimeline &)> InCallback) const
```

AST · строки 234–237

```
236 Возвращает ReadObjectEventsTimeline(RewindDebugger::FObjectId(InObjectId), InCallback)
```

<a id="sym-63674"></a>

## IGameplayProvider::ReadObjectEvent

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 240 · function

```
bool IGameplayProvider::ReadObjectEvent(uint64 InObjectId,uint64 InMessageId,TFunctionRef<void (const FObjectEventMessage &)> InCallback) const
```

AST · строки 240–243

```
242 Возвращает ReadObjectEvent(RewindDebugger::FObjectId(InObjectId), InMessageId, InCallback)
```

<a id="sym-63675"></a>

## IGameplayProvider::EnumerateSubobjects

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 246 · function

```
void IGameplayProvider::EnumerateSubobjects(uint64 InObjectId,TFunctionRef<void (uint64 SubobjectId)> InCallback) const
```

AST · строки 246–248

```
247 Пустое тело функции.
```

<a id="sym-63676"></a>

## IGameplayProvider::GetObjectTraceLifetime

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 251 · function

```
TRange<double> IGameplayProvider::GetObjectTraceLifetime(uint64 InObjectId) const
```

AST · строки 251–254

```
253 Возвращает GetObjectTraceLifetime(RewindDebugger::FObjectId(InObjectId))
```

<a id="sym-63677"></a>

## IGameplayProvider::GetObjectRecordingLifetime

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 257 · function

```
TRange<double> IGameplayProvider::GetObjectRecordingLifetime(uint64 InObjectId) const
```

AST · строки 257–260

```
259 Возвращает GetObjectRecordingLifetime(RewindDebugger::FObjectId(InObjectId))
```

<a id="sym-63678"></a>

## IGameplayProvider::FindObjectInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 263 · function

```
const FObjectInfo * IGameplayProvider::FindObjectInfo(const uint64 InObjectId) const
```

AST · строки 263–266

```
265 Возвращает FindObjectInfo(RewindDebugger::FObjectId(InObjectId))
```

<a id="sym-63679"></a>

## IGameplayProvider::GetObjectInfo

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/IGameplayProvider.h, строка 268 · function

```
const FObjectInfo & IGameplayProvider::GetObjectInfo(const uint64 InObjectId) const
```

Границы Ctags · строки 268–271

```
270 Возвращает GetObjectInfo(RewindDebugger::FObjectId(InObjectId))
```

<a id="sym-63680"></a>

## FObjectAsTraceIdProxyArchiveReader::FObjectAsTraceIdProxyArchiveReader

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/ObjectAsTraceIdProxyArchiveReader.h, строка 29 · prototype

```
FObjectAsTraceIdProxyArchiveReader::FObjectAsTraceIdProxyArchiveReader(FArchive & InInnerArchive,const class IGameplayProvider * InGameplayProvider)
```

[Разбор связанной реализации](symbols-0063.md#sym-62916)

Комментарий исходника

```
Creates and initializes a new instance.

@param InInnerArchive - The inner archive to proxy.
@param bInLoadIfFindFails - Indicates whether to try and load a ref'd object if we don't find it
```

<a id="sym-63681"></a>

## FObjectAsTraceIdProxyArchiveReader::~FObjectAsTraceIdProxyArchiveReader

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/ObjectAsTraceIdProxyArchiveReader.h, строка 31 · prototype

```
FObjectAsTraceIdProxyArchiveReader::~FObjectAsTraceIdProxyArchiveReader()
```

[Разбор связанной реализации](symbols-0063.md#sym-62917)

<a id="sym-63682"></a>

## FObjectAsTraceIdProxyArchiveReader::operator <<

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/ObjectAsTraceIdProxyArchiveReader.h, строка 33 · prototype

```
FArchive & FObjectAsTraceIdProxyArchiveReader::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-0063.md#sym-62918)

<a id="sym-63683"></a>

## FObjectAsTraceIdProxyArchiveReader::operator <<

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/ObjectAsTraceIdProxyArchiveReader.h, строка 34 · prototype

```
FArchive & FObjectAsTraceIdProxyArchiveReader::operator <<(FWeakObjectPtr & Obj)
```

[Разбор связанной реализации](symbols-0063.md#sym-62919)

<a id="sym-63684"></a>

## FObjectAsTraceIdProxyArchiveReader::operator <<

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/ObjectAsTraceIdProxyArchiveReader.h, строка 35 · prototype

```
FArchive & FObjectAsTraceIdProxyArchiveReader::operator <<(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0063.md#sym-62920)

<a id="sym-63685"></a>

## FObjectAsTraceIdProxyArchiveReader::operator <<

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/ObjectAsTraceIdProxyArchiveReader.h, строка 36 · prototype

```
FArchive & FObjectAsTraceIdProxyArchiveReader::operator <<(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-0063.md#sym-62921)

<a id="sym-63686"></a>

## FObjectAsTraceIdProxyArchiveReader::operator <<

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/ObjectAsTraceIdProxyArchiveReader.h, строка 37 · prototype

```
FArchive & FObjectAsTraceIdProxyArchiveReader::operator <<(FObjectPtr & Obj)
```

[Разбор связанной реализации](symbols-0063.md#sym-62922)

<a id="sym-63687"></a>

## FRewindDebuggerPlaceholderTrack::FRewindDebuggerPlaceholderTrack

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/RewindDebuggerPlaceholderTrack.h, строка 11 · function

```
FRewindDebuggerPlaceholderTrack::FRewindDebuggerPlaceholderTrack(const FName & InObjectName,const FText & InDisplayName)
```

AST · строки 11–14

```
12 Инициализирует — : ObjectName(InObjectName), DisplayName(InDisplayName)
13 Пустое тело функции.
```

<a id="sym-63688"></a>

## FRewindDebuggerPlaceholderTrack::GetNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/RewindDebuggerPlaceholderTrack.h, строка 17 · function

```
FName FRewindDebuggerPlaceholderTrack::GetNameInternal() const
```

AST · строки 17–17

```
17 Возвращает ObjectName
```

<a id="sym-63689"></a>

## FRewindDebuggerPlaceholderTrack::GetDisplayNameInternal

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/RewindDebuggerPlaceholderTrack.h, строка 18 · function

```
FText FRewindDebuggerPlaceholderTrack::GetDisplayNameInternal() const
```

AST · строки 18–18

```
18 Возвращает DisplayName
```

<a id="sym-63690"></a>

## SCurveTimelineView::SLATE_BEGIN_ARGS

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/SCurveTimelineView.h, строка 31 · function

```
SCurveTimelineView::SLATE_BEGIN_ARGS(SCurveTimelineView)
```

AST · строки 31–35

```
32 Инициализирует — : _ViewRange(TRange<double>(0,10)) , _DesiredSize(FVector2D(100.f,20.f)) , _RenderFill(false)
35 Пустое тело функции.
```

<a id="sym-63691"></a>

## SCurveTimelineView::SLATE_ATTRIBUTE

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/SCurveTimelineView.h, строка 37 · prototype

```
SCurveTimelineView::SLATE_ATTRIBUTE(TRange<double>,ViewRange)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
View time range
```

<a id="sym-63692"></a>

## SCurveTimelineView::SLATE_ATTRIBUTE

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/SCurveTimelineView.h, строка 40 · prototype

```
SCurveTimelineView::SLATE_ATTRIBUTE(TSharedPtr<FTimelineCurveData>,CurveData)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Data for curve to render
```

<a id="sym-63693"></a>

## SCurveTimelineView::SLATE_ATTRIBUTE

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/SCurveTimelineView.h, строка 43 · prototype

```
SCurveTimelineView::SLATE_ATTRIBUTE(FVector2D,DesiredSize)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Desired widget size
```

<a id="sym-63694"></a>

## SCurveTimelineView::SLATE_ATTRIBUTE

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/SCurveTimelineView.h, строка 46 · prototype

```
SCurveTimelineView::SLATE_ATTRIBUTE(FLinearColor,CurveColor)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Curve Color
```

<a id="sym-63695"></a>

## SCurveTimelineView::SLATE_ATTRIBUTE

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/SCurveTimelineView.h, строка 49 · prototype

```
SCurveTimelineView::SLATE_ATTRIBUTE(FLinearColor,FillColor)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Fill Color
```

<a id="sym-63696"></a>

## SCurveTimelineView::SLATE_ATTRIBUTE

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/SCurveTimelineView.h, строка 52 · prototype

```
SCurveTimelineView::SLATE_ATTRIBUTE(bool,RenderFill)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Enable Fill rendering
```

<a id="sym-63697"></a>

## SCurveTimelineView::SLATE_ATTRIBUTE

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/SCurveTimelineView.h, строка 55 · prototype

```
SCurveTimelineView::SLATE_ATTRIBUTE(FText,TrackName)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Track Name for tool tip
```

<a id="sym-63698"></a>

## SCurveTimelineView::SLATE_END_ARGS

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/SCurveTimelineView.h, строка 57 · prototype

```
SCurveTimelineView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-63699"></a>

## SCurveTimelineView::SetFixedRange

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/SCurveTimelineView.h, строка 68 · function

```
void SCurveTimelineView::SetFixedRange(float Min,float Max)
```

AST · строки 68–73

```
70 Записывает в bUseFixedRange значение true
71 Записывает в FixedRangeMin значение Min
72 Записывает в FixedRangeMax значение Max
```

<a id="sym-63700"></a>

## SCurveTimelineView::GetTrackName

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/SCurveTimelineView.h, строка 75 · function

```
FText SCurveTimelineView::GetTrackName() const
```

Возвращает результат TrackName.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает TrackName.Get()
```

<a id="sym-63701"></a>

## SCurveTimelineView::GetCurveToolTipInputText

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/SCurveTimelineView.h, строка 76 · function

```
FText SCurveTimelineView::GetCurveToolTipInputText() const
```

AST · строки 76–76

```
76 Возвращает CurveToolTipInputText
```

<a id="sym-63702"></a>

## SCurveTimelineView::GetCurveToolTipOutputText

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/SCurveTimelineView.h, строка 77 · function

```
FText SCurveTimelineView::GetCurveToolTipOutputText() const
```

AST · строки 77–77

```
77 Возвращает CurveToolTipOutputText
```

<a id="sym-63703"></a>

## SCurveTimelineView::ComputeDesiredSize

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/SCurveTimelineView.h, строка 81 · prototype

```
UE_API FVector2D SCurveTimelineView::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63273)

Комментарий исходника

```
SWidget interface
```

<a id="sym-63704"></a>

## SCurveTimelineView::OnPaint

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/SCurveTimelineView.h, строка 82 · prototype

```
UE_API int32 SCurveTimelineView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63270)

<a id="sym-63705"></a>

## SCurveTimelineView::OnMouseMove

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/SCurveTimelineView.h, строка 83 · prototype

```
UE_API FReply SCurveTimelineView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0064.md#sym-63271)

<a id="sym-63706"></a>

## SCurveTimelineView::PaintCurve

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/SCurveTimelineView.h, строка 85 · prototype

```
UE_API int32 SCurveTimelineView::PaintCurve(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63274)

<a id="sym-63707"></a>

## SCurveTimelineView::UpdateCurveToolTip

Plugins/Animation/GameplayInsights/Source/GameplayInsights/Public/SCurveTimelineView.h, строка 86 · prototype

```
UE_API void SCurveTimelineView::UpdateCurveToolTip(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0064.md#sym-63272)

<a id="sym-63708"></a>

## IMPLEMENT_MODULE

Plugins/Animation/GameplayInsights/Source/GameplayInsightsEditor/Private/GamePlayInsightsEditor.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,GameplayInsightsEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-63709"></a>

## UInsightsSkeletalMeshComponent::SetPoseFromProvider

Plugins/Animation/GameplayInsights/Source/GameplayInsightsEditor/Private/InsightsSkeletalMeshComponent.cpp, строка 9 · function

```
void UInsightsSkeletalMeshComponent::SetPoseFromProvider(const IAnimationProvider & InProvider,const FSkeletalMeshPoseMessage & InMessage,const FSkeletalMeshInfo & SkeletalMeshInfo)
```

AST · строки 9–31

```
12 Объявляет — FTransform ComponentToWorldTransform;
13 Вызывает InProvider.GetSkeletalMeshComponentSpacePose(InMessage, SkeletalMeshInfo, ComponentToWorldTransform, GetEditableComponentSpaceTransforms())
16 Вызывает SetRelativeTransform(ComponentToWorldTransform)
19 Вызывает SetForcedLOD(InMessage.LodIndex + 1)
22 Записывает в bNeedToFlipSpaceBaseBuffers значение true
23 Записывает в bHasValidBoneTransform значение false
24 Вызывает FlipEditableSpaceBases()
25 Записывает в bHasValidBoneTransform значение true
27 Вызывает InvalidateCachedBounds()
28 Вызывает UpdateBounds()
29 Вызывает MarkRenderTransformDirty()
30 Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-63710"></a>

## UInsightsSkeletalMeshComponent::InitAnim

Plugins/Animation/GameplayInsights/Source/GameplayInsightsEditor/Private/InsightsSkeletalMeshComponent.cpp, строка 33 · function

```
void UInsightsSkeletalMeshComponent::InitAnim(bool bForceReInit)
```

AST · строки 33–53

```
35 Если (GetSkeletalMeshAsset())
37   Объявляет — const FReferenceSkeleton& SkeletalMeshRefSkeleton = GetSkeletalMeshAsset()->GetRefSkeleton();
39   Цикл — for (int32 BaseIndex = 0; BaseIndex < 2; ++BaseIndex)
41     Вызывает BoneVisibilityStates[BaseIndex].SetNum(SkeletalMeshRefSkeleton.GetNum())
43     Цикл — for (int32 BoneIndex = 0; BoneIndex < SkeletalMeshRefSkeleton.GetNum(); BoneIndex++)
45       Записывает в BoneVisibilityStates[BaseIndex][BoneIndex] значение BVS_Visible
49   Вызывает MorphTargetWeights.SetNumZeroed(GetSkeletalMeshAsset()->GetMorphTargets().Num())
52 Вызывает USkeletalMeshComponent::InitAnim(bForceReInit)
```

<a id="sym-63711"></a>

## UInsightsSkeletalMeshComponent::SetPoseFromProvider

Plugins/Animation/GameplayInsights/Source/GameplayInsightsEditor/Public/InsightsSkeletalMeshComponent.h, строка 22 · prototype

```
UE_API void UInsightsSkeletalMeshComponent::SetPoseFromProvider(const IAnimationProvider & InProvider,const FSkeletalMeshPoseMessage & InMessage,const FSkeletalMeshInfo & SkeletalMeshInfo)
```

[Разбор связанной реализации](symbols-0064.md#sym-63709)

Комментарий исходника

```
Set this component up from a provider & message
```

<a id="sym-63712"></a>

## UInsightsSkeletalMeshComponent::InitAnim

Plugins/Animation/GameplayInsights/Source/GameplayInsightsEditor/Public/InsightsSkeletalMeshComponent.h, строка 25 · prototype

```
UE_API void UInsightsSkeletalMeshComponent::InitAnim(bool bForceReInit)
```

[Разбор связанной реализации](symbols-0064.md#sym-63710)

Комментарий исходника

```
USkeletalMeshComponent interface
```

<a id="sym-63713"></a>

## OpenAnimBlueprintAndAttachDebugger

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/AnimInstanceHelpers.cpp, строка 22 · function

```
bool OpenAnimBlueprintAndAttachDebugger(const TraceServices::IAnalysisSession * Session,uint64 ObjectId)
```

AST · строки 22–80

```
24 Если (const IGameplayProvider* GameplayProvider = Session->ReadProvider<IGameplayProvider>("GameplayProvider"))
27   Объявляет — FString ClassPathName;
29   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
30   Если (const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(ObjectId))
32     Если (const FClassInfo* ClassInfo = GameplayProvider->FindClassInfo(ObjectInfo->ClassId))
34       Записывает в ClassPathName значение ClassInfo->PathName
40   Если (!ClassPathName.IsEmpty())
42     Если (UAnimBlueprintGeneratedClass* InstanceClass = TSoftObjectPtr<UAnimBlueprintGeneratedClass>(FSoftObjectPath(ClassPathName)).LoadSynchronous())
44       Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(InstanceClass->ClassGeneratedBy))
46         Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimBlueprint)
48         Объявляет — UObject* SelectedInstance = nullptr;
49         Ветка препроцессора — #if OBJECT_TRACE_ENABLED
50           Записывает в SelectedInstance значение FObjectTrace::GetObjectFromId(ObjectId)
52         Если (SelectedInstance == nullptr)
54           Если (FRewindDebuggerAnimation* RewindDebuggerAnimation = FRewindDebuggerAnimation::GetInstance())
56             Записывает в SelectedInstance значение RewindDebuggerAnimation->GetDebugAnimInstance(ObjectId)
60         Если (SelectedInstance)
62           Вызывает AnimBlueprint->SetObjectBeingDebugged(SelectedInstance)
65         Если (IAnimationBlueprintEditor* AnimBlueprintEditor = static_cast<IAnimationBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AnimBlueprint, true)))
68           Если (AnimBlueprint->FunctionGraphs.Num() > 0)
70             Вызывает AnimBlueprintEditor->JumpToHyperlink(AnimBlueprint->FunctionGraphs[0])
74         Возвращает true
79 Возвращает false
```

<a id="sym-63714"></a>

## FAnimInstanceDoubleClickHandler::HandleDoubleClick

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/AnimInstanceHelpers.cpp, строка 82 · function

```
bool FAnimInstanceDoubleClickHandler::HandleDoubleClick(IRewindDebugger * RewindDebugger)
```

AST · строки 82–90

```
84 Объявляет — TSharedPtr<FDebugObjectInfo> SelectedObject = RewindDebugger->GetSelectedObject();
85 Если (SelectedObject.IsValid())
87   Возвращает OpenAnimBlueprintAndAttachDebugger(RewindDebugger->GetAnalysisSession(), SelectedObject->GetUObjectId())
89 Возвращает false
```

<a id="sym-63715"></a>

## FAnimInstanceDoubleClickHandler::GetTargetTypeName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/AnimInstanceHelpers.cpp, строка 92 · function

```
FName FAnimInstanceDoubleClickHandler::GetTargetTypeName() const
```

AST · строки 92–96

```
94 Объявляет — static const FName ObjectTypeName = "AnimInstance";
95 Возвращает ObjectTypeName
```

<a id="sym-63716"></a>

## FAnimInstanceMenu::Register

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/AnimInstanceHelpers.cpp, строка 98 · function

```
void FAnimInstanceMenu::Register()
```

AST · строки 98–123

```
100 Ветка препроцессора — #if OBJECT_TRACE_ENABLED
101   Объявляет — UToolMenu* Menu = UToolMenus::Get()->FindMenu(FRewindDebuggerModule::TrackContextMenuName);
102   Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("Blueprint");
103   Вызывает Section.AddDynamicEntry("DebugAnimInstanceEntry", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { URewindDebuggerTrackContextMenuContext* Context = InSection.FindContext<URewindDebuggerTrackContextMenuContext>(); if (Context && Context->SelectedObject.IsValid() && Context->TypeHierarchy.Contains("AnimInstance")) { InSection.AddMenuEntry(NAME_None, LOCTEXT("Open AnimBP", "Open/Debug AnimGraph"), LOCTEXT("Open AnimBP ToolTip", "Open this Animation Blueprint and attach the debugger to this instance"), FSlateIcon(), FExecuteAction::CreateLambda([ObjectId = Context->SelectedObject->GetUObjectId()]() { const TraceServices::IAnalysisSession* Session = FRewindDebugger::Instance() ? FRewindDebugger::Instance()->GetAnalysisSession() : nullptr; if (Session) { OpenAnimBlueprintAndAttachDebugger(Session, ObjectId); } })); } }))
```

<a id="sym-63717"></a>

## FAnimInstanceMenu::Register::__anon659683f20102

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/AnimInstanceHelpers.cpp, строка 104 · function

```
FAnimInstanceMenu::Register::__anon659683f20102(FToolMenuSection& InSection)
```

Лямбда AST · строки 104–121

```
103 Захват лямбды — []
105 Объявляет — URewindDebuggerTrackContextMenuContext* Context = InSection.FindContext<URewindDebuggerTrackContextMenuContext>();
106 Если (Context && Context->SelectedObject.IsValid() && Context->TypeHierarchy.Contains("AnimInstance"))
108   Вызывает InSection.AddMenuEntry(NAME_None, LOCTEXT("Open AnimBP", "Open/Debug AnimGraph"), LOCTEXT("Open AnimBP ToolTip", "Open this Animation Blueprint and attach the debugger to this instance"), FSlateIcon(), FExecuteAction::CreateLambda([ObjectId = Context->SelectedObject->GetUObjectId()]() { const TraceServices::IAnalysisSession* Session = FRewindDebugger::Instance() ? FRewindDebugger::Instance()->GetAnalysisSession() : nullptr; if (Session) { OpenAnimBlueprintAndAttachDebugger(Session, ObjectId); } }))
```

<a id="sym-63718"></a>

## FAnimInstanceMenu::Register::__anon659683f20102::__anon659683f20202

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/AnimInstanceHelpers.cpp, строка 113 · function

```
FAnimInstanceMenu::Register::__anon659683f20102::__anon659683f20202()
```

Лямбда AST · строки 113–119

```
112 Захват лямбды — [ObjectId = Context->SelectedObject->GetUObjectId()]
114 Объявляет — const TraceServices::IAnalysisSession* Session = FRewindDebugger::Instance() ? FRewindDebugger::Instance()->GetAnalysisSession() : nullptr;
115 Если (Session)
117   Вызывает OpenAnimBlueprintAndAttachDebugger(Session, ObjectId)
```

<a id="sym-63719"></a>

## FAnimInstanceDoubleClickHandler::GetTargetTypeName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/AnimInstanceHelpers.h, строка 8 · prototype

```
FName FAnimInstanceDoubleClickHandler::GetTargetTypeName() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63715)

<a id="sym-63720"></a>

## FAnimInstanceDoubleClickHandler::HandleDoubleClick

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/AnimInstanceHelpers.h, строка 9 · prototype

```
bool FAnimInstanceDoubleClickHandler::HandleDoubleClick(IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0064.md#sym-63714)

<a id="sym-63721"></a>

## FAnimInstanceMenu::Register

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/AnimInstanceHelpers.h, строка 15 · prototype

```
void FAnimInstanceMenu::Register()
```

[Разбор связанной реализации](symbols-0064.md#sym-63716)

<a id="sym-63722"></a>

## TBindablePropertyInitializer::TBindablePropertyInitializer

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BindableProperty.h, строка 48 · function

```
TBindablePropertyInitializer::TBindablePropertyInitializer()
```

AST · строки 48–52

```
50 Записывает в Source значение nullptr
51 Записывает в Value значение T()
```

<a id="sym-63723"></a>

## TBindablePropertyInitializer::TBindablePropertyInitializer

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BindableProperty.h, строка 54 · function

```
TBindablePropertyInitializer::TBindablePropertyInitializer(TBindableProperty<T,BindingType> * InSource)
```

AST · строки 54–58

```
56 Записывает в Source значение InSource
57 Записывает в Value значение T()
```

<a id="sym-63724"></a>

## TBindablePropertyInitializer::TBindablePropertyInitializer

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BindableProperty.h, строка 60 · function

```
TBindablePropertyInitializer::TBindablePropertyInitializer(TBindableProperty<T,BindingType> * InSource,const T & InitialValue)
```

AST · строки 60–64

```
62 Записывает в Source значение InSource
63 Записывает в Value значение InitialValue
```

<a id="sym-63725"></a>

## TBindablePropertyInitializer::TBindablePropertyInitializer

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BindableProperty.h, строка 66 · function

```
TBindablePropertyInitializer::TBindablePropertyInitializer(const T & InValue)
```

AST · строки 66–70

```
68 Записывает в Source значение nullptr
69 Записывает в Value значение InValue
```

<a id="sym-63726"></a>

## TBindableProperty::DECLARE_DELEGATE_OneParam

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BindableProperty.h, строка 80 · prototype

```
TBindableProperty::DECLARE_DELEGATE_OneParam(FOnPropertyChanged,T NewValue)
```

Явное объявление · строки 80–80

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPropertyChanged,T NewValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-63727"></a>

## TBindableProperty::TBindableProperty

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BindableProperty.h, строка 84 · prototype

```
TBindableProperty::TBindableProperty(const TBindableProperty<T,BindingType> &)
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-63728"></a>

## TBindableProperty::TBindableProperty

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BindableProperty.h, строка 85 · prototype

```
TBindableProperty::TBindableProperty(TBindableProperty<T,BindingType> &&)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-63729"></a>

## TBindableProperty::operator =

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BindableProperty.h, строка 86 · prototype

```
TBindableProperty & TBindableProperty::operator =(const TBindableProperty<T,BindingType> &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-63730"></a>

## TBindableProperty::TBindableProperty

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BindableProperty.h, строка 88 · function

```
TBindableProperty::TBindableProperty()
```

AST · строки 88–91

```
89 Инициализирует — : InternalValue()
90 Пустое тело функции.
```

<a id="sym-63731"></a>

## TBindableProperty::~TBindableProperty

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BindableProperty.h, строка 93 · function

```
TBindableProperty::~TBindableProperty()
```

AST · строки 93–101

```
95 Вызывает ClearBinding()
97 Перебор — for(TBindableProperty<T, BindingType>* BoundProperty : BoundTo)
99   Записывает в BoundProperty->BoundFrom значение nullptr
```

<a id="sym-63732"></a>

## TBindableProperty::IsBound

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BindableProperty.h, строка 103 · function

```
bool TBindableProperty::IsBound()
```

Результат определяет оператор != для левого операнда BoundFrom и правого операнда nullptr.

AST · строки 103–106

```
105 Возвращает BoundFrom != nullptr
```

<a id="sym-63733"></a>

## TBindableProperty::Set

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BindableProperty.h, строка 108 · function

```
void TBindableProperty::Set(const T & NewValue)
```

AST · строки 108–114

```
110 Если (!IsBound() || BindingType == BindingType_TwoWay)
112   Вызывает SetInternal(NewValue)
```

<a id="sym-63734"></a>

## TBindableProperty::Get

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BindableProperty.h, строка 116 · function

```
const T & TBindableProperty::Get() const
```

Границы Ctags · строки 116–119

```
118 Возвращает InternalValue
```

<a id="sym-63735"></a>

## TBindableProperty::ClearBinding

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BindableProperty.h, строка 121 · function

```
void TBindableProperty::ClearBinding()
```

AST · строки 121–128

```
123 Если (BoundFrom)
125   Вызывает BoundFrom->RemoveBinding(this)
126   Записывает в BoundFrom значение nullptr
```

<a id="sym-63736"></a>

## TBindableProperty::Bind

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BindableProperty.h, строка 130 · function

```
void TBindableProperty::Bind(TBindableProperty<T,BindingType> * Source)
```

AST · строки 130–147

```
132 Если (Source)
134   Если (BindingType == BindingType_Out)
136     Вызывает ClearBinding()
137     Вызывает AddBinding(Source)
138     Записывает в Source->BoundFrom значение this
140   Иначе
142     Вызывает ClearBinding()
143     Вызывает Source->AddBinding(this)
144     Записывает в BoundFrom значение Source
```

<a id="sym-63737"></a>

## TBindableProperty::Initialize

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BindableProperty.h, строка 150 · function

```
void TBindableProperty::Initialize(const TBindablePropertyInitializer<T,BindingType> & Initializer)
```

AST · строки 150–161

```
152 Если (Initializer.Source)
154   Записывает в InternalValue значение Initializer.Value
155   Вызывает Bind(Initializer.Source)
157 Иначе
159   Вызывает Set(Initializer.Value)
```

<a id="sym-63738"></a>

## TBindableProperty::AddBinding

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BindableProperty.h, строка 171 · function

```
void TBindableProperty::AddBinding(TBindableProperty<T,BindingType> * Target)
```

AST · строки 171–175

```
173 Вызывает BoundTo.Add(Target)
174 Вызывает Target->SetInternal(InternalValue)
```

<a id="sym-63739"></a>

## TBindableProperty::RemoveBinding

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BindableProperty.h, строка 177 · function

```
void TBindableProperty::RemoveBinding(TBindableProperty<T,BindingType> * Target)
```

Передаёт управление BoundTo.Remove с аргументами Target. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает BoundTo.Remove(Target)
```

<a id="sym-63740"></a>

## TBindableProperty::SetInternal

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BindableProperty.h, строка 182 · function

```
void TBindableProperty::SetInternal(const T & NewValue)
```

AST · строки 182–199

```
184 Записывает в InternalValue значение NewValue
185 Вызывает OnPropertyChanged.ExecuteIfBound(InternalValue)
187 Перебор — for (TBindableProperty<T, BindingType>* BoundProperty : BoundTo)
189   Вызывает BoundProperty->SetInternal(InternalValue)
192 Если (BindingType == BindingType_TwoWay)
194   Если (BoundFrom)
196     Вызывает BoundFrom->SetInternal(InternalValue)
```

<a id="sym-63741"></a>

## OpenBlueprintAndAttachDebugger

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BlueprintDoubleClickHandler.cpp, строка 16 · function

```
bool OpenBlueprintAndAttachDebugger(const TraceServices::IAnalysisSession * Session,uint64 ObjectId)
```

AST · строки 16–53

```
18 Если (const IGameplayProvider* GameplayProvider = Session->ReadProvider<IGameplayProvider>("GameplayProvider"))
21   Объявляет — FString ClassPathName;
23   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
24   Если (const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(ObjectId))
26     Если (const FClassInfo* ClassInfo = GameplayProvider->FindClassInfo(ObjectInfo->ClassId))
28       Записывает в ClassPathName значение ClassInfo->PathName
34   Если (!ClassPathName.IsEmpty())
36     Если (const UBlueprintGeneratedClass* InstanceClass = TSoftObjectPtr<UBlueprintGeneratedClass>(FSoftObjectPath(ClassPathName)).LoadSynchronous())
38       Если (UBlueprint* Blueprint = Cast<UBlueprint>(InstanceClass->ClassGeneratedBy))
40         Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint)
42         Если (UObject* SelectedInstance = FObjectTrace::GetObjectFromId(ObjectId))
44           Вызывает Blueprint->SetObjectBeingDebugged(SelectedInstance)
47         Возвращает true
52 Возвращает false
```

<a id="sym-63742"></a>

## FBlueprintDoubleClickHandler::HandleDoubleClick

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BlueprintDoubleClickHandler.cpp, строка 57 · function

```
bool FBlueprintDoubleClickHandler::HandleDoubleClick(IRewindDebugger * RewindDebugger)
```

AST · строки 57–68

```
59 Ветка препроцессора — #if OBJECT_TRACE_ENABLED
60   Объявляет — const TSharedPtr<FDebugObjectInfo> SelectedObject = RewindDebugger->GetSelectedObject();
61   Если (SelectedObject.IsValid())
63     Возвращает OpenBlueprintAndAttachDebugger(RewindDebugger->GetAnalysisSession(), SelectedObject->GetUObjectId())
67 Возвращает false
```

<a id="sym-63743"></a>

## FBlueprintDoubleClickHandler::GetTargetTypeName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BlueprintDoubleClickHandler.cpp, строка 70 · function

```
FName FBlueprintDoubleClickHandler::GetTargetTypeName() const
```

AST · строки 70–74

```
72 Объявляет — static const FName ObjectTypeName = "Object";
73 Возвращает ObjectTypeName
```

<a id="sym-63744"></a>

## FBlueprintDoubleClickHandler::GetTargetTypeName

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BlueprintDoubleClickHandler.h, строка 8 · prototype

```
FName FBlueprintDoubleClickHandler::GetTargetTypeName() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63743)

<a id="sym-63745"></a>

## FBlueprintDoubleClickHandler::HandleDoubleClick

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/BlueprintDoubleClickHandler.h, строка 9 · prototype

```
bool FBlueprintDoubleClickHandler::HandleDoubleClick(IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0064.md#sym-63742)

<a id="sym-63746"></a>

## FPropertyTraceMenu::Register

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/PropertyTraceMenu.cpp, строка 12 · function

```
void FPropertyTraceMenu::Register()
```

AST · строки 12–62

```
14 Ветка препроцессора — #if OBJECT_TRACE_ENABLED
16   Объявляет — UToolMenu* Menu = UToolMenus::Get()->FindMenu(FRewindDebuggerModule::TrackContextMenuName);
17   Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("Object");
18   Вызывает Section.AddDynamicEntry("AssetManagerEditorViewCommands", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { URewindDebuggerTrackContextMenuContext* Context = InSection.FindContext<URewindDebuggerTrackContextMenuContext>(); if (Context && Context->SelectedObject.IsValid()) { InSection.AddMenuEntry( NAME_None, LOCTEXT("Trace Object Properties", "Trace Object Properties"), LOCTEXT("Trace Object Properties Tooltip", "Record this object's properties so they will show in the Rewind Debugger when scrubbing."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([SelectedObject = Context->SelectedObject]() { IGameplayInsightsModule& GameplayInsightsModule = FModuleManager::GetModuleChecked<IGameplayInsightsModule>("GameplayInsights"); if (SelectedObject.IsValid()) { if (UObject* Object = FObjectTrace::GetObjectFromId(SelectedObject->GetUObjectId())) { GameplayInsightsModule.EnableObjectPropertyTrace(Object, !GameplayInsightsModule.IsObjectPropertyTraceEnabled(Object)); } } }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([SelectedObject = Context->SelectedObject]() { IGameplayInsightsModule& GameplayInsightsModule = FModuleManager::GetModuleChecked<IGameplayInsightsModule>("GameplayInsights"); bool bEnabled = false; if (SelectedObject.IsValid()) { if (UObject* Object = FObjectTrace::GetObjectFromId(SelectedObject->GetUObjectId())) { bEnabled = GameplayInsightsModule.IsObjectPropertyTraceEnabled(Object); } } return bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ), FIsActionButtonVisible() ), EUserInterfaceActionType::Check ); } }))
```

<a id="sym-63747"></a>

## FPropertyTraceMenu::Register::__anone376668e0102

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/PropertyTraceMenu.cpp, строка 19 · function

```
FPropertyTraceMenu::Register::__anone376668e0102(FToolMenuSection& InSection)
```

Лямбда AST · строки 19–60

```
18 Захват лямбды — []
20 Объявляет — URewindDebuggerTrackContextMenuContext* Context = InSection.FindContext<URewindDebuggerTrackContextMenuContext>();
21 Если (Context && Context->SelectedObject.IsValid())
23   Вызывает InSection.AddMenuEntry( NAME_None, LOCTEXT("Trace Object Properties", "Trace Object Properties"), LOCTEXT("Trace Object Properties Tooltip", "Record this object's properties so they will show in the Rewind Debugger when scrubbing."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([SelectedObject = Context->SelectedObject]() { IGameplayInsightsModule& GameplayInsightsModule = FModuleManager::GetModuleChecked<IGameplayInsightsModule>("GameplayInsights"); if (SelectedObject.IsValid()) { if (UObject* Object = FObjectTrace::GetObjectFromId(SelectedObject->GetUObjectId())) { GameplayInsightsModule.EnableObjectPropertyTrace(Object, !GameplayInsightsModule.IsObjectPropertyTraceEnabled(Object)); } } }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([SelectedObject = Context->SelectedObject]() { IGameplayInsightsModule& GameplayInsightsModule = FModuleManager::GetModuleChecked<IGameplayInsightsModule>("GameplayInsights"); bool bEnabled = false; if (SelectedObject.IsValid()) { if (UObject* Object = FObjectTrace::GetObjectFromId(SelectedObject->GetUObjectId())) { bEnabled = GameplayInsightsModule.IsObjectPropertyTraceEnabled(Object); } } return bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ), FIsActionButtonVisible() ), EUserInterfaceActionType::Check )
```

<a id="sym-63748"></a>

## FPropertyTraceMenu::Register::__anone376668e0102::__anone376668e0202

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/PropertyTraceMenu.cpp, строка 29 · function

```
FPropertyTraceMenu::Register::__anone376668e0102::__anone376668e0202()
```

Лямбда AST · строки 29–38

```
28 Захват лямбды — [SelectedObject = Context->SelectedObject]
30 Объявляет — IGameplayInsightsModule& GameplayInsightsModule = FModuleManager::GetModuleChecked<IGameplayInsightsModule>("GameplayInsights");
31 Если (SelectedObject.IsValid())
33   Если (UObject* Object = FObjectTrace::GetObjectFromId(SelectedObject->GetUObjectId()))
35     Вызывает GameplayInsightsModule.EnableObjectPropertyTrace(Object, !GameplayInsightsModule.IsObjectPropertyTraceEnabled(Object))
```

<a id="sym-63749"></a>

## FPropertyTraceMenu::Register::__anone376668e0102::__anone376668e0302

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/PropertyTraceMenu.cpp, строка 41 · function

```
FPropertyTraceMenu::Register::__anone376668e0102::__anone376668e0302()
```

Лямбда AST · строки 41–53

```
40 Захват лямбды — [SelectedObject = Context->SelectedObject]
42 Объявляет — IGameplayInsightsModule& GameplayInsightsModule = FModuleManager::GetModuleChecked<IGameplayInsightsModule>("GameplayInsights");
43 Объявляет — bool bEnabled = false;
45 Если (SelectedObject.IsValid())
47   Если (UObject* Object = FObjectTrace::GetObjectFromId(SelectedObject->GetUObjectId()))
49     Записывает в bEnabled значение GameplayInsightsModule.IsObjectPropertyTraceEnabled(Object)
52 Возвращает bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-63750"></a>

## FPropertyTraceMenu::Register

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/PropertyTraceMenu.h, строка 9 · prototype

```
void FPropertyTraceMenu::Register()
```

[Разбор связанной реализации](symbols-0064.md#sym-63746)

<a id="sym-63751"></a>

## UE::RewindDebugger::IterateExtensions

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 46 · function

```
void UE::RewindDebugger::IterateExtensions(TFunction<void (IRewindDebuggerExtension * Extension)> IteratorFunction)
```

AST · строки 46–57

```
49 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
51 Объявляет — const int32 NumExtensions = ModularFeatures.GetModularFeatureImplementationCount(IRewindDebuggerExtension::ModularFeatureName);
52 Цикл — for (int32 ExtensionIndex = 0; ExtensionIndex < NumExtensions; ++ExtensionIndex)
54   Объявляет — IRewindDebuggerExtension* Extension = static_cast<IRewindDebuggerExtension*>(ModularFeatures.GetModularFeatureImplementation(IRewindDebuggerExtension::ModularFeatureName, ExtensionIndex));
55   Вызывает IteratorFunction(Extension)
```

<a id="sym-63752"></a>

## UE::RewindDebugger::TraceSubobjects

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 59 · function

```
void UE::RewindDebugger::TraceSubobjects(const UObject * OuterObject)
```

AST · строки 59–67

```
61 Объявляет — TArray<UObject*> Subobjects;
62 Вызывает GetObjectsWithOuter(OuterObject, Subobjects, EGetObjectsFlags::IncludeNestedObjects)
63 Перебор — for (const UObject* Subobject : Subobjects)
65   Вызывает TRACE_OBJECT_LIFETIME_BEGIN(Subobject)
```

<a id="sym-63753"></a>

## FRewindDebugger::FRewindDebugger

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 70 · function

```
FRewindDebugger::FRewindDebugger()
```

AST · строки 70–154

```
72 Объявляет — using namespace RewindDebugger;
74 Ветка препроцессора — #if WITH_TRACE_BASED_DEBUGGERS
75   Объявляет — using namespace UE::TraceBasedDebuggers;
77   Если (FRewindDebuggerRuntime::Instance() == nullptr)
79     Вызывает FRewindDebuggerRuntime::Initialize()
82   Если (FRewindDebuggerRuntime* Runtime = FRewindDebuggerRuntime::Instance())
84     Записывает в ClearRecordingHandle значение Runtime->ClearRecording.AddRaw(this, &FRewindDebugger::OnClearRecording)
88 Вызывает FRewindDebuggerTrackCreators::EnumerateCreators([this](const IRewindDebuggerTrackCreator* Creator) { Creator->GetTrackTypes(TrackTypes); })
93 Вызывает RecordingDuration.Set(0)
95 Записывает в PreBeginPIEHandle значение FEditorDelegates::PreBeginPIE.AddRaw(this, &FRewindDebugger::OnPIEStarted)
96 Записывает в PausePIEHandle значение FEditorDelegates::PausePIE.AddRaw(this, &FRewindDebugger::OnPIEPaused)
97 Записывает в ResumePIEHandle значение FEditorDelegates::ResumePIE.AddRaw(this, &FRewindDebugger::OnPIEResumed)
98 Записывает в SingleStepPIEHandle значение FEditorDelegates::SingleStepPIE.AddRaw(this, &FRewindDebugger::OnPIESingleStepped)
100 Записывает в ShutdownPIEHandle значение FEditorDelegates::ShutdownPIE.AddRaw(this, &FRewindDebugger::OnPIEStopped)
101 Записывает в SIESwitchHandle значение FEditorDelegates::OnSwitchBeginPIEAndSIE.AddRaw(this, &FRewindDebugger::OnSIESwitch)
103 Записывает в RootObjectName.OnPropertyChanged значение RootObjectName.OnPropertyChanged.CreateLambda([this](FString Target) { URewindDebuggerSettings& Settings = URewindDebuggerSettings::Get(); if (Settings.DebugTargetActor != Target) { Settings.DebugTargetActor = Target; Settings.Modify(); Settings.SaveConfig(); } GetTargetObjectIds(CandidateIds); // make sure all the SubObjects of the root object have been traced #if OBJECT_TRACE_ENABLED for (const FObjectId& TargetObjectId : CandidateIds) { if (const UObject* TargetObject = FObjectTrace::GetObjectFromId(TargetObjectId.GetMainId())) { UE::RewindDebugger::TraceSubobjects(TargetObject); } } #endif RefreshDebugTracks(); })
128 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("RewindDebugger"), 0.0f, [this](float DeltaTime) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FRewindDebuggerModule_Tick); Tick(DeltaTime); return true; })
137 Ветка препроцессора — #if WITH_TRACE_BASED_DEBUGGERS
138   Объявляет — using namespace UE::RewindDebugger;
139   Если (const TSharedPtr<FRemoteSessionsManager> RemoteSessionManager = FRewindDebuggerEngineEditorBridge::Get().GetSessionsManager())
142     Записывает в RecordingControls значение MakeShared<FDebuggerRecordingControls>(FRewindDebuggerModule::MainStatusBarName , RemoteSessionManager.ToSharedRef() , DebuggerGuid , LogRewindDebugger)
146     Вызывает RecordingControls->Initialize()
147     Вызывает RecordingControls->AddToMenu(FRewindDebuggerModule::MainToolBarName)
149     Вызывает RecordingControls->OnRecordingStarted.BindRaw(this, &FRewindDebugger::HandleRecordingStarted)
150     Вызывает RecordingControls->OnRecordingStopped.BindRaw(this, &FRewindDebugger::HandleRecordingStopped)
151     Вызывает RecordingControls->OnSessionSelected.BindRaw(this, &FRewindDebugger::HandleSessionSelected)
```

<a id="sym-63754"></a>

## FRewindDebugger::FRewindDebugger::__anon6d04fb730102

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 89 · function

```
FRewindDebugger::FRewindDebugger::__anon6d04fb730102(const IRewindDebuggerTrackCreator* Creator)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [this]
90 Вызывает Creator->GetTrackTypes(TrackTypes)
```

<a id="sym-63755"></a>

## FRewindDebugger::FRewindDebugger::__anon6d04fb730202

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 104 · function

```
FRewindDebugger::FRewindDebugger::__anon6d04fb730202(FString Target)
```

Лямбда AST · строки 104–126

```
103 Захват лямбды — [this]
105 Объявляет — URewindDebuggerSettings& Settings = URewindDebuggerSettings::Get();
106 Если (Settings.DebugTargetActor != Target)
108   Записывает в Settings.DebugTargetActor значение Target
109   Вызывает Settings.Modify()
110   Вызывает Settings.SaveConfig()
113 Вызывает GetTargetObjectIds(CandidateIds)
115 Ветка препроцессора — #if OBJECT_TRACE_ENABLED
116   Перебор — for (const FObjectId& TargetObjectId : CandidateIds)
118     Если (const UObject* TargetObject = FObjectTrace::GetObjectFromId(TargetObjectId.GetMainId()))
120       Вызывает UE::RewindDebugger::TraceSubobjects(TargetObject)
125 Вызывает RefreshDebugTracks()
```

<a id="sym-63756"></a>

## FRewindDebugger::FRewindDebugger::__anon6d04fb730302

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 129 · function

```
FRewindDebugger::FRewindDebugger::__anon6d04fb730302(float DeltaTime)
```

Лямбда AST · строки 129–135

```
128 Захват лямбды — [this]
130 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FRewindDebuggerModule_Tick)
132 Вызывает Tick(DeltaTime)
134 Возвращает true
```

<a id="sym-63757"></a>

## FRewindDebugger::~FRewindDebugger

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 156 · function

```
FRewindDebugger::~FRewindDebugger()
```

AST · строки 156–196

```
158 Вызывает FEditorDelegates::PreBeginPIE.Remove(PreBeginPIEHandle)
159 Вызывает FEditorDelegates::PausePIE.Remove(PausePIEHandle)
160 Вызывает FEditorDelegates::ResumePIE.Remove(ResumePIEHandle)
161 Вызывает FEditorDelegates::SingleStepPIE.Remove(SingleStepPIEHandle)
162 Вызывает FEditorDelegates::ShutdownPIE.Remove(ShutdownPIEHandle)
163 Вызывает FEditorDelegates::OnSwitchBeginPIEAndSIE.Remove(SIESwitchHandle)
165 Вызывает FTSTicker::RemoveTicker(TickerHandle)
167 Ветка препроцессора — #if WITH_TRACE_BASED_DEBUGGERS
168   Если (RewindDebugger::FRewindDebuggerRuntime* Runtime = RewindDebugger::FRewindDebuggerRuntime::Instance())
170     Вызывает Runtime->ClearRecording.Remove(ClearRecordingHandle)
173   Если (RecordingControls)
175     Вызывает RecordingControls->OnRecordingStarted.Unbind()
176     Вызывает RecordingControls->OnRecordingStopped.Unbind()
177     Вызывает RecordingControls->OnSessionSelected.Unbind()
181   Объявляет — using namespace UE::TraceBasedDebuggers;
182   Если (ActiveAnalysisDescriptors.Num())
184     Если (const TSharedPtr<FTraceSessionsManager> TraceManager = FRewindDebuggerModule::Get().GetTraceSessionsManager())
186       Перебор — for (const FTraceSessionDescriptor& ActiveAnalysisDescriptor : ActiveAnalysisDescriptors)
188         Если (ActiveAnalysisDescriptor.IsValid())
190           Вызывает TraceManager->CloseSession(ActiveAnalysisDescriptor.SessionName)
```

<a id="sym-63758"></a>

## FRewindDebugger::Initialize

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 198 · function

```
void FRewindDebugger::Initialize()
```

AST · строки 198–209

```
200 Объявляет — FRewindDebugger* Instance = new FRewindDebugger;
201 Записывает в InternalInstance значение Instance
205 Если (GEditor->bIsSimulatingInEditor || GEditor->PlayWorld)
207   Вызывает Instance->OnPIEStarted(true)
```

<a id="sym-63759"></a>

## FRewindDebugger::Shutdown

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 211 · function

```
void FRewindDebugger::Shutdown()
```

AST · строки 211–214

```
213 Операция — delete InternalInstance
```

<a id="sym-63760"></a>

## FRewindDebugger::SetTrackListChangedDelegate

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 216 · function

```
void FRewindDebugger::SetTrackListChangedDelegate(const FOnTrackListChanged & InTrackListChangedDelegate)
```

Выполняет присваивание TrackListChangedDelegate из InTrackListChangedDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–219

```
218 Записывает в TrackListChangedDelegate значение InTrackListChangedDelegate
```

<a id="sym-63761"></a>

## FRewindDebugger::SetTrackCursorDelegate

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 221 · function

```
void FRewindDebugger::SetTrackCursorDelegate(const FOnTrackCursor & InTrackCursorDelegate)
```

Выполняет присваивание TrackCursorDelegate из InTrackCursorDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 221–224

```
223 Записывает в TrackCursorDelegate значение InTrackCursorDelegate
```

<a id="sym-63762"></a>

## FRewindDebugger::OnPIEStarted

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 226 · function

```
void FRewindDebugger::OnPIEStarted(bool bSimulating)
```

AST · строки 226–247

```
228 Записывает в bPIEStarted значение true
229 Записывает в bPIESimulating значение true
231 Если (ShouldAutoRecordOnPIE())
233   Вызывает StartRecordingLocalSession()
235   Ветка препроцессора — #if WITH_TRACE_BASED_DEBUGGERS
240     Если (::RewindDebugger::FRewindDebuggerRuntime* Runtime = ::RewindDebugger::FRewindDebuggerRuntime::Instance())
242       Объявляет — constexpr float MaxWaitTimeSeconds = 3.0f;
243       Вызывает Runtime->WaitForTraceChannelsEnabled(MaxWaitTimeSeconds)
```

<a id="sym-63763"></a>

## FRewindDebugger::OnPIEPaused

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 249 · function

```
void FRewindDebugger::OnPIEPaused(bool bSimulating)
```

AST · строки 249–267

```
251 Записывает в bPIESimulating значение false
252 Записывает в ControlState значение EControlState::Pause
254 Если (ShouldAutoEject() && FPlayWorldCommandCallbacks::IsInPIE())
256   Объявляет — bool CanEject = false;
257   Цикл — for (auto It = GUnrealEd->SlatePlayInEditorMap.CreateIterator(); It; ++It)
259     Записывает в CanEject значение CanEject || It.Value().DestinationSlateViewport.IsValid()
262   Если (CanEject)
264     Вызывает GEditor->RequestToggleBetweenPIEandSIE()
```

<a id="sym-63764"></a>

## FRewindDebugger::OnPIEResumed

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 269 · function

```
void FRewindDebugger::OnPIEResumed(bool bSimulating)
```

AST · строки 269–283

```
271 Записывает в bPIESimulating значение true
273 Если (IsRecordingLocalSession())
276   Записывает в bAutoScrollToLastItem значение true
279 Если (ShouldAutoEject() && FPlayWorldCommandCallbacks::IsInSIE())
281   Вызывает GEditor->RequestToggleBetweenPIEandSIE()
```

<a id="sym-63765"></a>

## FRewindDebugger::OnPIESingleStepped

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 285 · function

```
void FRewindDebugger::OnPIESingleStepped(bool bSimulating)
```

AST · строки 285–292

```
287 Если (IsRecordingLocalSession())
290   Записывает в bAutoScrollToLastItem значение true
```

<a id="sym-63766"></a>

## FRewindDebugger::OnSIESwitch

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 294 · function

```
void FRewindDebugger::OnSIESwitch(bool bSimulating)
```

AST · строки 294–304

```
296 Если (!bSimulating)
298   Объявляет — const FActorPickerModeModule& ActorPickerMode = FModuleManager::Get().GetModuleChecked<FActorPickerModeModule>("ActorPickerMode");
299   Если (ActorPickerMode.IsInActorPickingMode())
301     Вызывает ActorPickerMode.EndActorPickingMode()
```

<a id="sym-63767"></a>

## FRewindDebugger::OnPIEStopped

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 306 · function

```
void FRewindDebugger::OnPIEStopped(bool bSimulating)
```

AST · строки 306–316

```
308 Если (IsRecordingLocalSession())
310   Вызывает StopRecordingLocalSession()
313 Записывает в bPIEStarted значение false
314 Записывает в bPIESimulating значение false
315 Записывает в bDisplayWorldIdValid значение false
```

<a id="sym-63768"></a>

## FRewindDebugger::GetRootObjectPosition

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 318 · function

```
bool FRewindDebugger::GetRootObjectPosition(FVector & OutPosition) const
```

AST · строки 318–322

```
320 Записывает в OutPosition значение RootObjectPosition.Get(FVector::ZeroVector)
321 Возвращает RootObjectPosition.IsSet()
```

<a id="sym-63769"></a>

## FRewindDebugger::SetRootObjectPosition

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 324 · function

```
void FRewindDebugger::SetRootObjectPosition(const TOptional<FVector> & InPosition)
```

Выполняет присваивание RootObjectPosition из InPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 324–327

```
326 Записывает в RootObjectPosition значение InPosition
```

<a id="sym-63770"></a>

## FRewindDebugger::GetTargetObjectIds

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 329 · function

```
void FRewindDebugger::GetTargetObjectIds(TArray<RewindDebugger::FObjectId> & OutTargetObjectIds) const
```

AST · строки 329–367

```
332 Вызывает OutTargetObjectIds.Empty(1)
334 Если (RootObjectName.Get() == "")
336   Завершает вызов без значения
339 Если (const TraceServices::IAnalysisSession* Session = GetAnalysisSession())
341   Если (const IGameplayProvider* GameplayProvider = Session->ReadProvider<IGameplayProvider>("GameplayProvider"))
343     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
344     Вызывает GameplayProvider->EnumerateObjects(CurrentTraceRange.GetLowerBoundValue(), CurrentTraceRange.GetUpperBoundValue(), [this, &OutTargetObjectIds](const FObjectInfo& InObjectInfo) { if (RootObjectName.Get() == InObjectInfo.Name) { OutTargetObjectIds.Add(InObjectInfo.GetId()); } })
355 Ветка препроцессора — #if OBJECT_TRACE_ENABLED
356   Если (IsRecordingLocalSession())
358     Перебор — for (const RewindDebugger::FObjectId& CandidateId : CandidateIds)
360       Если (const UObject* TargetObject = FObjectTrace::GetObjectFromId(CandidateId.GetMainId()))
362         Вызывает UE::RewindDebugger::TraceSubobjects(TargetObject)
```

<a id="sym-63771"></a>

## FRewindDebugger::GetTargetObjectIds::__anon6d04fb730402

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 345 · function

```
FRewindDebugger::GetTargetObjectIds::__anon6d04fb730402(const FObjectInfo& InObjectInfo)
```

Лямбда AST · строки 345–350

```
344 Захват лямбды — [this, &OutTargetObjectIds]
346 Если (RootObjectName.Get() == InObjectInfo.Name)
348   Вызывает OutTargetObjectIds.Add(InObjectInfo.GetId())
```

<a id="sym-63772"></a>

## FRewindDebugger::RefreshDebugTracks

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 369 · function

```
void FRewindDebugger::RefreshDebugTracks()
```

AST · строки 369–443

```
371 Объявляет — static const FName DebugMessageTrackName = "DebugMessageDummyTrack";
372 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRewindDebugger::RefreshDebugTracks)
374 Если (CandidateIds.Num() == 0)
376   Вызывает GetTargetObjectIds(CandidateIds)
379 Объявляет — const FString SelectionName = RootObjectName.Get();
381 Если (CandidateIds.Num() == 0 && !SelectionName.IsEmpty())
385   Если (DebugTracks.Num() != UE::RewindDebugger::NumDefaultDebugTracks)
388     Вызывает DebugTracks.SetNum(0)
389     Вызывает DebugTracks.SetNum(UE::RewindDebugger::NumDefaultDebugTracks)
392   Если (DebugTracks[1] == nullptr || DebugTracks[0] == nullptr || DebugTracks[0]->GetName().ToString() != SelectionName)
394     Записывает в DebugTracks[0] значение MakeShared<FRewindDebuggerPlaceholderTrack>(FName(SelectionName), FText::FromString(SelectionName))
395     Записывает в DebugTracks[1] значение MakeShared<FRewindDebuggerPlaceholderTrack>(DebugMessageTrackName, NSLOCTEXT("RewindDebugger", "No Debug Data", " - Start a recording to debug"))
396     Вызывает OnTrackListChanged()
399 Иначе
399   Если (DebugTracks.Num() || CandidateIds.Num())
401     Объявляет — bool bChanged = false;
404     Цикл — for (int TrackIndex = DebugTracks.Num() - 1; TrackIndex >= 0; TrackIndex--)
406       Если (!CandidateIds.Contains(DebugTracks[TrackIndex]->GetAssociatedObjectId()))
408         Вызывает DebugTracks.RemoveAt(TrackIndex)
413     Перебор — for (const RewindDebugger::FObjectId& CandidateIdentifier : CandidateIds)
415       Объявляет — const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>* FoundTrack = DebugTracks.FindByPredicate( [CandidateIdentifier](const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& Track) { return Track->GetAssociatedObjectId() == CandidateIdentifier; });
421       Если (!FoundTrack)
423         Вызывает DebugTracks.Add(MakeShared<RewindDebugger::FRewindDebuggerObjectTrack>(CandidateIdentifier, RootObjectName.Get(), true))
424         Записывает в bChanged значение true
429     Перебор — for (const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& DebugTrack : DebugTracks)
431       Если (DebugTrack->Update())
433         Вызывает UE_LOGF(LogRewindDebugger, Verbose, "List changed by: '%ls'", *DebugTrack->GetDisplayName().ToString())
434         Записывает в bChanged значение true
438     Если (bChanged)
440       Вызывает OnTrackListChanged()
```

<a id="sym-63773"></a>

## FRewindDebugger::RefreshDebugTracks::__anon6d04fb730502

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 417 · function

```
FRewindDebugger::RefreshDebugTracks::__anon6d04fb730502(const TSharedPtr<RewindDebugger::FRewindDebuggerTrack>& Track)
```

Лямбда AST · строки 417–419

```
416 Захват лямбды — [CandidateIdentifier]
418 Возвращает Track->GetAssociatedObjectId() == CandidateIdentifier
```

<a id="sym-63774"></a>

## FRewindDebugger::CanStartRecording

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 445 · function

```
bool FRewindDebugger::CanStartRecording() const
```

Возвращает результат CanStartRecordingLocalSession без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–449

```
448 Возвращает CanStartRecordingLocalSession()
```

<a id="sym-63775"></a>

## FRewindDebugger::StartRecording

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 451 · function

```
void FRewindDebugger::StartRecording() const
```

Передаёт управление StartRecordingLocalSession без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 451–455

```
454 Вызывает StartRecordingLocalSession()
```

<a id="sym-63776"></a>

## FRewindDebugger::CanStartRecordingLocalSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 457 · function

```
bool FRewindDebugger::CanStartRecordingLocalSession() const
```

AST · строки 457–463

```
461 Возвращает RecordingControls && RecordingControls->CanStartRecordingLocalSession()
```

<a id="sym-63777"></a>

## FRewindDebugger::StartRecordingLocalSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 465 · function

```
void FRewindDebugger::StartRecordingLocalSession() const
```

AST · строки 465–476

```
467 Если (!CanStartRecordingLocalSession())
469   Завершает вызов без значения
472 Если (RecordingControls)
474   Вызывает RecordingControls->StartRecordingLocalSession()
```

<a id="sym-63778"></a>

## FRewindDebugger::HandleRecordingStarted

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 479 · function

```
void FRewindDebugger::HandleRecordingStarted(const TSharedPtr<UE::TraceBasedDebuggers::FSessionInfo> & InSessionInfo)
```

AST · строки 479–486

```
481 Если (RecordingControls && RecordingControls->IsRecordingLocalSession())
484   Записывает в bAutoScrollToLastItem значение true
```

<a id="sym-63779"></a>

## FRewindDebugger::HandleRecordingStopped

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 488 · function

```
void FRewindDebugger::HandleRecordingStopped(const TSharedPtr<UE::TraceBasedDebuggers::FSessionInfo> & InSessionInfo)
```

AST · строки 488–501

```
490 Объявляет — using namespace UE::TraceBasedDebuggers;
491 Объявляет — const FTraceSessionDescriptor* ExistingDescriptor = ActiveAnalysisDescriptors.FindByPredicate( [SessionInfo = InSessionInfo](const FTraceSessionDescriptor& Descriptor) { return Descriptor.RemoteSessionID == SessionInfo->InstanceId; });
497 Если (ExistingDescriptor)
499   Вызывает StopAnalysisSession(*ExistingDescriptor)
```

<a id="sym-63780"></a>

## FRewindDebugger::HandleRecordingStopped::__anon6d04fb730602

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 493 · function

```
FRewindDebugger::HandleRecordingStopped::__anon6d04fb730602(const FTraceSessionDescriptor& Descriptor)
```

Лямбда AST · строки 493–495

```
492 Захват лямбды — [SessionInfo = InSessionInfo]
494 Возвращает Descriptor.RemoteSessionID == SessionInfo->InstanceId
```

<a id="sym-63781"></a>

## FRewindDebugger::HandleSessionSelected

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 503 · function

```
void FRewindDebugger::HandleSessionSelected(const TSharedPtr<UE::TraceBasedDebuggers::FSessionInfo> & InSessionInfo)
```

AST · строки 503–530

```
505 Объявляет — using namespace UE::TraceBasedDebuggers;
508 Если (SelectedDescriptor.IsValid() && !SelectedDescriptor.RemoteSessionID.IsValid())
511   Завершает вызов без значения
514 Объявляет — const FTraceSessionDescriptor* ExistingDescriptor = ActiveAnalysisDescriptors.FindByPredicate( [SessionInfo = InSessionInfo](const FTraceSessionDescriptor& Descriptor) { return Descriptor.RemoteSessionID == SessionInfo->InstanceId; });
520 Вызывает ClearTrackData()
522 Если (ExistingDescriptor)
524   Вызывает SetSelectedAnalysisSession(*ExistingDescriptor)
526 Иначе
528   Вызывает SetSelectedAnalysisSession(FTraceSessionDescriptor{})
```

<a id="sym-63782"></a>

## FRewindDebugger::HandleSessionSelected::__anon6d04fb730702

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 516 · function

```
FRewindDebugger::HandleSessionSelected::__anon6d04fb730702(const FTraceSessionDescriptor& Descriptor)
```

Лямбда AST · строки 516–518

```
515 Захват лямбды — [SessionInfo = InSessionInfo]
517 Возвращает Descriptor.RemoteSessionID == SessionInfo->InstanceId
```

<a id="sym-63783"></a>

## FRewindDebugger::StopRecordingLocalSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 533 · function

```
void FRewindDebugger::StopRecordingLocalSession() const
```

AST · строки 533–539

```
535 Если (RecordingControls)
537   Вызывает RecordingControls->StopRecordingLocalSession()
```

<a id="sym-63784"></a>

## FRewindDebugger::IsRecordingLocalSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 541 · function

```
bool FRewindDebugger::IsRecordingLocalSession() const
```

AST · строки 541–545

```
543 Возвращает RecordingControls && RecordingControls->IsRecordingLocalSession()
```

<a id="sym-63785"></a>

## FRewindDebugger::StopLocalRecording

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 548 · function

```
void FRewindDebugger::StopLocalRecording() const
```

AST · строки 548–555

```
550 Объявляет — RewindDebugger::FRewindDebuggerRuntime* Runtime = RewindDebugger::FRewindDebuggerRuntime::Instance();
551 Если (Runtime != nullptr && Runtime->IsRecording())
553   Вызывает Runtime->StopRecording()
```

<a id="sym-63786"></a>

## FRewindDebugger::CanOpenTrace

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 558 · function

```
bool FRewindDebugger::CanOpenTrace() const
```

AST · строки 558–561

```
560 Возвращает !IsRecordingLocalSession()
```

<a id="sym-63787"></a>

## FRewindDebugger::OpenTrace

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 563 · function

```
void FRewindDebugger::OpenTrace(const FString & FilePath)
```

AST · строки 563–585

```
565 Вызывает ClearAnalysis()
567 Записывает в bDisplayWorldIdValid значение false
569 Ветка препроцессора — #if UE_WITH_TRACE_BASED_DEBUGGERS_ANALYSIS
570   Объявляет — using namespace UE::TraceBasedDebuggers;
571   Если (const TSharedPtr<FTraceSessionsManager> TraceSessionsManager = FRewindDebuggerModule::Get().GetTraceSessionsManager())
573     Объявляет — FTraceSessionDescriptor NewSessionFromFileDescriptor;
574     Записывает в NewSessionFromFileDescriptor.SessionName значение TraceSessionsManager->LoadTraceFile(FilePath)
575     Записывает в NewSessionFromFileDescriptor.bIsLiveSession значение false
577     Если (NewSessionFromFileDescriptor.IsValid())
579       Вызывает OpenAnalysisSession(NewSessionFromFileDescriptor)
```

<a id="sym-63788"></a>

## FRewindDebugger::OpenTrace

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 587 · function

```
void FRewindDebugger::OpenTrace()
```

AST · строки 587–615

```
589 Объявляет — const FString FolderPath = "";
591 Объявляет — TArray<FString> OutOpenFilenames;
592 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
594   Объявляет — FString ExtensionStr;
595   Обновляет ExtensionStr операцией += с TEXT("Unreal Trace|*.utrace|")
597   Вызывает DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("OpenDialogTitle", "Open Rewind Debugger Recording").ToString(), FolderPath, TEXT(""), *ExtensionStr, EFileDialogFlags::None, OutOpenFilenames )
608 Если (OutOpenFilenames.Num() > 0)
610   Если (OutOpenFilenames[0].EndsWith(TEXT("utrace")))
612     Вызывает OpenTrace(OutOpenFilenames[0])
```

<a id="sym-63789"></a>

## FRewindDebugger::CanClearAnalysis

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 619 · function

```
bool FRewindDebugger::CanClearAnalysis() const
```

AST · строки 619–622

```
621 Возвращает GetAnalysisSession() != nullptr || RecordingDuration.Get() > 0.f
```

<a id="sym-63790"></a>

## FRewindDebugger::ClearAnalysis

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 624 · function

```
void FRewindDebugger::ClearAnalysis()
```

AST · строки 624–628

```
626 Вызывает ClearActiveAnalysisSession()
627 Вызывает ClearTrackData()
```

<a id="sym-63791"></a>

## FRewindDebugger::ClearTrackData

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 630 · function

```
void FRewindDebugger::ClearTrackData()
```

AST · строки 630–650

```
632 Вызывает RecordingDuration.Set(0)
634 Вызывает CandidateIds.Empty()
635 Вызывает CurrentTraceRange.SetLowerBoundValue(0)
636 Вызывает CurrentTraceRange.SetUpperBoundValue(0)
637 Вызывает RecordingDuration.Set(0.0)
638 Вызывает SetCurrentScrubTime(0.0, EAutoScrollChange::PreserveCurrentState)
640 Вызывает ClearTrackSelection()
643 Вызывает UE::RewindDebugger::IterateExtensions([this](IRewindDebuggerExtension* Extension) { Extension->Clear(this); } )
649 Вызывает RefreshDebugTracks()
```

<a id="sym-63792"></a>

## FRewindDebugger::ClearTrackData::__anon6d04fb730802

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 644 · function

```
FRewindDebugger::ClearTrackData::__anon6d04fb730802(IRewindDebuggerExtension* Extension)
```

Лямбда AST · строки 644–646

```
643 Захват лямбды — [this]
645 Вызывает Extension->Clear(this)
```

<a id="sym-63793"></a>

## FRewindDebugger::OnClearRecording

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 652 · function

```
void FRewindDebugger::OnClearRecording()
```

AST · строки 652–657

```
654 Вызывает RootObjectPosition.Reset()
656 Вызывает ClearTrackData()
```

<a id="sym-63794"></a>

## FRewindDebugger::ToggleAutoScroll

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 659 · function

```
void FRewindDebugger::ToggleAutoScroll()
```

AST · строки 659–667

```
661 Записывает в bAutoScrollToLastItem значение !bAutoScrollToLastItem
662 Если (bAutoScrollToLastItem)
664   Вызывает SetCurrentScrubTime(RecordingDuration.Get(), EAutoScrollChange::PreserveCurrentState)
665   Вызывает TrackCursorDelegate.ExecuteIfBound(/*bReverse*/false)
```

<a id="sym-63795"></a>

## FRewindDebugger::CanEnableAutoScroll

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 669 · function

```
bool FRewindDebugger::CanEnableAutoScroll() const
```

AST · строки 669–672

```
671 Возвращает GetAnalysisSession() != nullptr
```

<a id="sym-63796"></a>

## FRewindDebugger::IsAutoScrollEnabled

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 674 · function

```
bool FRewindDebugger::IsAutoScrollEnabled() const
```

AST · строки 674–677

```
676 Возвращает bAutoScrollToLastItem
```

<a id="sym-63797"></a>

## FRewindDebugger::ShouldAutoRecordOnPIE

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 679 · function

```
bool FRewindDebugger::ShouldAutoRecordOnPIE() const
```

AST · строки 679–682

```
681 Возвращает URewindDebuggerSettings::Get().bShouldAutoRecordOnPIE
```

<a id="sym-63798"></a>

## FRewindDebugger::SetShouldAutoRecordOnPIE

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 684 · function

```
void FRewindDebugger::SetShouldAutoRecordOnPIE(bool value)
```

AST · строки 684–690

```
686 Объявляет — URewindDebuggerSettings& RewindDebuggerSettings = URewindDebuggerSettings::Get();
687 Вызывает RewindDebuggerSettings.Modify()
688 Записывает в RewindDebuggerSettings.bShouldAutoRecordOnPIE значение value
689 Вызывает RewindDebuggerSettings.SaveConfig()
```

<a id="sym-63799"></a>

## FRewindDebugger::ShouldAutoEject

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 692 · function

```
bool FRewindDebugger::ShouldAutoEject() const
```

AST · строки 692–695

```
694 Возвращает URewindDebuggerSettings::Get().bShouldAutoEject
```

<a id="sym-63800"></a>

## FRewindDebugger::SetShouldAutoEject

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 697 · function

```
void FRewindDebugger::SetShouldAutoEject(bool value)
```

AST · строки 697–703

```
699 Объявляет — URewindDebuggerSettings& RewindDebuggerSettings = URewindDebuggerSettings::Get();
700 Вызывает RewindDebuggerSettings.Modify()
701 Записывает в RewindDebuggerSettings.bShouldAutoEject значение value
702 Вызывает RewindDebuggerSettings.SaveConfig()
```

<a id="sym-63801"></a>

## FRewindDebugger::CanUsePlaybackControls

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 705 · function

```
bool FRewindDebugger::CanUsePlaybackControls() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 705–709

```
708 Возвращает true
```

<a id="sym-63802"></a>

## FRewindDebugger::CanPause

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 711 · function

```
bool FRewindDebugger::CanPause() const
```

Результат определяет оператор != для левого операнда ControlState и правого операнда EControlState::Pause.

AST · строки 711–714

```
713 Возвращает ControlState != EControlState::Pause
```

<a id="sym-63803"></a>

## FRewindDebugger::Pause

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 716 · function

```
void FRewindDebugger::Pause()
```

AST · строки 716–727

```
718 Если (CanPause())
720   Если (bPIESimulating)
725   Записывает в ControlState значение EControlState::Pause
```

<a id="sym-63804"></a>

## FRewindDebugger::IsPlaying

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 729 · function

```
bool FRewindDebugger::IsPlaying() const
```

AST · строки 729–732

```
731 Возвращает ControlState == EControlState::Play && CanUsePlaybackControls()
```

<a id="sym-63805"></a>

## FRewindDebugger::CanPlay

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 734 · function

```
bool FRewindDebugger::CanPlay() const
```

AST · строки 734–737

```
736 Возвращает ControlState != EControlState::Play && CanUsePlaybackControls() && RecordingDuration.Get() > 0
```

<a id="sym-63806"></a>

## FRewindDebugger::Play

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 739 · function

```
void FRewindDebugger::Play()
```

AST · строки 739–751

```
741 Если (CanPlay())
745   Объявляет — const double AdjustedTime = (ScrubTimeInformation.ElapsedTime >= RecordingDuration.Get()) ? 0 : ScrubTimeInformation.ElapsedTime;
746   Вызывает SetCurrentScrubTime(AdjustedTime, EAutoScrollChange::Disable)
747   Вызывает TrackCursorDelegate.ExecuteIfBound(/*bReverse*/false)
749   Записывает в ControlState значение EControlState::Play
```

<a id="sym-63807"></a>

## FRewindDebugger::CanPlayReverse

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 753 · function

```
bool FRewindDebugger::CanPlayReverse() const
```

AST · строки 753–756

```
755 Возвращает ControlState != EControlState::PlayReverse && CanUsePlaybackControls() && RecordingDuration.Get() > 0
```

<a id="sym-63808"></a>

## FRewindDebugger::PlayReverse

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 758 · function

```
void FRewindDebugger::PlayReverse()
```

AST · строки 758–770

```
760 Если (CanPlayReverse())
764   Объявляет — const double AdjustedTime = (ScrubTimeInformation.ElapsedTime <= 0) ? RecordingDuration.Get() : ScrubTimeInformation.ElapsedTime;
765   Вызывает SetCurrentScrubTime(AdjustedTime, EAutoScrollChange::Disable)
766   Вызывает TrackCursorDelegate.ExecuteIfBound(/*bReverse*/true)
768   Записывает в ControlState значение EControlState::PlayReverse
```

<a id="sym-63809"></a>

## FRewindDebugger::CanScrub

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 772 · function

```
bool FRewindDebugger::CanScrub() const
```

AST · строки 772–775

```
774 Возвращает CanUsePlaybackControls() && RecordingDuration.Get() > 0
```

<a id="sym-63810"></a>

## FRewindDebugger::ScrubToStart

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 777 · function

```
void FRewindDebugger::ScrubToStart()
```

AST · строки 777–785

```
779 Если (CanScrub())
781   Вызывает Pause()
782   Вызывает SetCurrentScrubTime(0, EAutoScrollChange::Disable)
783   Вызывает TrackCursorDelegate.ExecuteIfBound(/*bReverse*/false)
```

<a id="sym-63811"></a>

## FRewindDebugger::ScrubToEnd

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 787 · function

```
void FRewindDebugger::ScrubToEnd()
```

AST · строки 787–795

```
789 Если (CanScrub())
791   Вызывает Pause()
792   Вызывает SetCurrentScrubTime(RecordingDuration.Get(), EAutoScrollChange::Disable)
793   Вызывает TrackCursorDelegate.ExecuteIfBound(/*bReverse*/false)
```

<a id="sym-63812"></a>

## FRewindDebugger::Step

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 797 · function

```
void FRewindDebugger::Step(const int32 InNumberOfFrames)
```

AST · строки 797–850

```
799 Если (CanScrub())
801   Вызывает Pause()
803   Если (FMath::Abs(InNumberOfFrames) == 1 && SelectedTrack)
806     Объявляет — const TOptional<double> NewScrubTime = SelectedTrack->GetStepFrameTime( InNumberOfFrames == 1 ? RewindDebugger::EStepMode::Forward : RewindDebugger::EStepMode::Backward , ScrubTimeInformation);
812     Если (NewScrubTime.IsSet())
814       Вызывает SetCurrentScrubTime(NewScrubTime.GetValue(), EAutoScrollChange::Disable)
815       Вызывает TrackCursorDelegate.ExecuteIfBound(/*bReverse*/false)
816       Завершает вызов без значения
820   Если (const TraceServices::IAnalysisSession* Session = GetAnalysisSession())
822     Если (const IGameplayProvider* GameplayProvider = Session->ReadProvider<IGameplayProvider>("GameplayProvider"))
824       Объявляет — bool bEventFound = false;
825       Объявляет — double ElapsedTime = 0;
827       Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
828       Если (const IGameplayProvider::RecordingInfoTimeline* Recording = GameplayProvider->GetRecordingInfo(RecordingIndex))
830         Объявляет — const uint64 EventCount = Recording->GetEventCount();
832         Если (EventCount > 0)
834           Записывает в ScrubTimeInformation.FrameIndex значение FMath::Clamp<int64>(ScrubTimeInformation.FrameIndex + InNumberOfFrames, 0, (int64)EventCount - 1)
835           Объявляет — const FRecordingInfoMessage& Event = Recording->GetEvent(ScrubTimeInformation.FrameIndex);
836           Записывает в bEventFound значение true
837           Записывает в ElapsedTime значение Event.ElapsedTime
842       Если (bEventFound)
844         Вызывает SetCurrentScrubTime(ElapsedTime, EAutoScrollChange::Disable)
845         Вызывает TrackCursorDelegate.ExecuteIfBound(/*bReverse*/false)
```

<a id="sym-63813"></a>

## FRewindDebugger::StepForward

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 852 · function

```
void FRewindDebugger::StepForward()
```

Передаёт управление Step с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 852–855

```
854 Вызывает Step(1)
```

<a id="sym-63814"></a>

## FRewindDebugger::StepBackward

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 857 · function

```
void FRewindDebugger::StepBackward()
```

Передаёт управление Step с аргументами -1. Сам вызов записан как отдельная инструкция.

AST · строки 857–860

```
859 Вызывает Step(-1)
```

<a id="sym-63815"></a>

## FRewindDebugger::ScrubToTime

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 862 · function

```
void FRewindDebugger::ScrubToTime(const double ScrubTime,bool bIsScrubbing)
```

AST · строки 862–872

```
864 Если (CanScrub())
866   Вызывает Pause()
867   Вызывает SetCurrentScrubTime(ScrubTime, EAutoScrollChange::Disable)
```

<a id="sym-63816"></a>

## FRewindDebugger::GetWorldToVisualize

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 874 · function

```
UWorld * FRewindDebugger::GetWorldToVisualize() const
```

AST · строки 874–888

```
878 Объявляет — UWorld* World = nullptr;
880 Объявляет — UEditorEngine* EditorEngine = Cast<UEditorEngine>(GEngine);
881 Если (GIsEditor && EditorEngine != nullptr && World == nullptr)
884   Записывает в World значение EditorEngine->PlayWorld != nullptr ? ToRawPtr(EditorEngine->PlayWorld) : EditorEngine->GetEditorWorldContext().World()
887 Возвращает World
```

<a id="sym-63817"></a>

## FRewindDebugger::IsRecording

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 890 · function

```
bool FRewindDebugger::IsRecording() const
```

AST · строки 890–894

```
893 Возвращает RecordingControls ? RecordingControls->IsRecordingLocalSession() : false
```

<a id="sym-63818"></a>

## FRewindDebugger::IsAnalyzingLocalSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 896 · function

```
bool FRewindDebugger::IsAnalyzingLocalSession() const
```

AST · строки 896–901

```
898 Возвращает SelectedDescriptor.IsValid() && SelectedDescriptor.RemoteSessionID.IsValid() && SelectedDescriptor.RemoteSessionID == UE::TraceBasedDebuggers::FRemoteSessionsManager::LocalEditorSessionID
```

<a id="sym-63819"></a>

## FRewindDebugger::IsAnalyzingRemoteSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 903 · function

```
bool FRewindDebugger::IsAnalyzingRemoteSession() const
```

AST · строки 903–908

```
905 Возвращает SelectedDescriptor.IsValid() && SelectedDescriptor.RemoteSessionID.IsValid() && SelectedDescriptor.RemoteSessionID != UE::TraceBasedDebuggers::FRemoteSessionsManager::LocalEditorSessionID
```

<a id="sym-63820"></a>

## FRewindDebugger::IsAnalyzingTraceFile

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 910 · function

```
bool FRewindDebugger::IsAnalyzingTraceFile() const
```

AST · строки 910–914

```
912 Возвращает SelectedDescriptor.IsValid() && !SelectedDescriptor.RemoteSessionID.IsValid()
```

<a id="sym-63821"></a>

## FRewindDebugger::SetCurrentViewRange

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 916 · function

```
void FRewindDebugger::SetCurrentViewRange(const TRange<double> & Range)
```

AST · строки 916–927

```
918 Записывает в CurrentViewRange значение Range
919 Если (const TraceServices::IAnalysisSession* Session = GetAnalysisSession())
921   Вызывает GetScrubTimeInformation(CurrentViewRange.GetLowerBoundValue(), LowerBoundViewTimeInformation, RecordingIndex, Session)
922   Вызывает GetScrubTimeInformation(CurrentViewRange.GetUpperBoundValue(), UpperBoundViewTimeInformation, RecordingIndex, Session)
924   Вызывает CurrentTraceRange.SetLowerBoundValue(LowerBoundViewTimeInformation.ProfileTime)
925   Вызывает CurrentTraceRange.SetUpperBoundValue(UpperBoundViewTimeInformation.ProfileTime)
```

<a id="sym-63822"></a>

## FRewindDebugger::SetCurrentScrubTime

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 929 · function

```
void FRewindDebugger::SetCurrentScrubTime(const double Time,const EAutoScrollChange AutoScrollChange)
```

AST · строки 929–946

```
931 Если (const TraceServices::IAnalysisSession* Session = GetAnalysisSession())
933   Вызывает GetScrubTimeInformation(Time, ScrubTimeInformation, RecordingIndex, Session)
935   Вызывает TraceTime.Set(ScrubTimeInformation.ProfileTime)
939 Записывает в ScrubTimeInformation.ElapsedTime значение Time
941 Если (bAutoScrollToLastItem && AutoScrollChange == EAutoScrollChange::Disable)
944   Записывает в bAutoScrollToLastItem значение false
```

<a id="sym-63823"></a>

## FRewindDebugger::GetScrubTimeInformation

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 948 · function

```
void FRewindDebugger::GetScrubTimeInformation(double InDebugTime,FScrubTimeInformation & InOutTimeInformation,uint16 InRecordingIndex,const TraceServices::IAnalysisSession * AnalysisSession)
```

AST · строки 948–1072

```
950 Объявляет — const IGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<IGameplayProvider>("GameplayProvider");
952 Если (GameplayProvider)
954   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
955   Если (const IGameplayProvider::RecordingInfoTimeline* Recording = GameplayProvider->GetRecordingInfo(InRecordingIndex))
957     Объявляет — const uint64 EventCount = Recording->GetEventCount();
959     Если (EventCount > 0)
961       Объявляет — int ScrubFrameIndex = InOutTimeInformation.FrameIndex;
962       Объявляет — const FRecordingInfoMessage& FirstEvent = Recording->GetEvent(0);
963       Объявляет — const FRecordingInfoMessage& LastEvent = Recording->GetEvent(EventCount - 1);
966       Если (InDebugTime <= FirstEvent.ElapsedTime)
968         Записывает в ScrubFrameIndex значение FMath::Min<uint64>(1, EventCount - 1)
970       Иначе
970         Если (InDebugTime >= LastEvent.ElapsedTime)
972           Записывает в ScrubFrameIndex значение EventCount - 1
975         Иначе
977           Объявляет — const FRecordingInfoMessage& ScrubEvent = Recording->GetEvent(ScrubFrameIndex);
978           Объявляет — constexpr float MaxTimeDifferenceInSeconds = 15.0f / 60.0f;
981           Если (FMath::Abs(InDebugTime - ScrubEvent.ElapsedTime) <= MaxTimeDifferenceInSeconds)
983             Если (Recording->GetEvent(ScrubFrameIndex).ElapsedTime > InDebugTime)
985               Цикл — for (uint64 EventIndex = ScrubFrameIndex; EventIndex > 0; EventIndex--)
987                 Объявляет — const FRecordingInfoMessage& Event = Recording->GetEvent(EventIndex);
988                 Объявляет — const FRecordingInfoMessage& NextEvent = Recording->GetEvent(EventIndex - 1);
989                 Если (Event.ElapsedTime >= InDebugTime && NextEvent.ElapsedTime <= InDebugTime)
991                   Если (Event.ElapsedTime - InDebugTime < InDebugTime - NextEvent.ElapsedTime)
993                     Записывает в ScrubFrameIndex значение EventIndex
995                   Иначе
997                     Записывает в ScrubFrameIndex значение EventIndex - 1
999                   Выходит из ближайшего цикла или switch — break;
1003             Иначе
1005               Цикл — for (uint64 EventIndex = ScrubFrameIndex; EventIndex < EventCount - 1; EventIndex++)
1007                 Объявляет — const FRecordingInfoMessage& Event = Recording->GetEvent(EventIndex);
1008                 Объявляет — const FRecordingInfoMessage& NextEvent = Recording->GetEvent(EventIndex + 1);
1009                 Если (Event.ElapsedTime <= InDebugTime && NextEvent.ElapsedTime >= InDebugTime)
1011                   Если (InDebugTime - Event.ElapsedTime < NextEvent.ElapsedTime - InDebugTime)
1013                     Записывает в ScrubFrameIndex значение EventIndex
1015                   Иначе
1017                     Записывает в ScrubFrameIndex значение EventIndex + 1
1019                   Выходит из ближайшего цикла или switch — break;
1025           Иначе
1027             Объявляет — uint64 StartEventIndex = 0;
1028             Объявляет — uint64 EndEventIndex = EventCount - 1;
1030             Цикл с условием — while (EndEventIndex - StartEventIndex > 1)
1032               Объявляет — const uint64 MiddleEventIndex = ((StartEventIndex + EndEventIndex) / 2);
1033               Объявляет — const FRecordingInfoMessage& MiddleEvent = Recording->GetEvent(MiddleEventIndex);
1034               Если (InDebugTime < MiddleEvent.ElapsedTime)
1036                 Записывает в EndEventIndex значение MiddleEventIndex
1038               Иначе
1040                 Записывает в StartEventIndex значение MiddleEventIndex
1045             Вызывает check(EndEventIndex == StartEventIndex + 1)
1047             Объявляет — const FRecordingInfoMessage& Event = Recording->GetEvent(StartEventIndex);
1048             Объявляет — const FRecordingInfoMessage& NextEvent = Recording->GetEvent(EndEventIndex);
1051             Вызывает check(Event.ElapsedTime <= InDebugTime && NextEvent.ElapsedTime >= InDebugTime)
1054             Если (InDebugTime - Event.ElapsedTime < NextEvent.ElapsedTime - InDebugTime)
1056               Записывает в ScrubFrameIndex значение StartEventIndex
1058             Иначе
1060               Записывает в ScrubFrameIndex значение EndEventIndex
1065       Объявляет — const FRecordingInfoMessage& Event = Recording->GetEvent(ScrubFrameIndex);
1066       Записывает в InOutTimeInformation.FrameIndex значение ScrubFrameIndex
1067       Записывает в InOutTimeInformation.ProfileTime значение Event.ProfileTime
1068       Записывает в InOutTimeInformation.ElapsedTime значение Event.ElapsedTime
```

<a id="sym-63824"></a>

## FRewindDebugger::GetSelectedDebugSessionInfo

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1074 · function

```
TSharedPtr<UE::TraceBasedDebuggers::FSessionInfo> FRewindDebugger::GetSelectedDebugSessionInfo() const
```

AST · строки 1074–1077

```
1076 Возвращает RecordingControls ? RecordingControls->GetCurrentSessionInfo() : nullptr
```

<a id="sym-63825"></a>

## FRewindDebugger::GetAnalysisSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1079 · function

```
const TraceServices::IAnalysisSession * FRewindDebugger::GetAnalysisSession() const
```

AST · строки 1079–1082

```
1081 Возвращает GetAnalysisSessionAsShared().Get()
```

<a id="sym-63826"></a>

## FRewindDebugger::GetAnalysisSessionAsShared

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1084 · function

```
TSharedPtr<const TraceServices::IAnalysisSession> FRewindDebugger::GetAnalysisSessionAsShared() const
```

AST · строки 1084–1100

```
1086 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = nullptr;
1088 Ветка препроцессора — #if UE_WITH_TRACE_BASED_DEBUGGERS_ANALYSIS
1089   Если (SelectedDescriptor.IsValid())
1091     Объявляет — using namespace UE::TraceBasedDebuggers;
1092     Если (const TSharedPtr<FTraceSessionsManager> TraceManager = FRewindDebuggerModule::Get().GetTraceSessionsManager())
1094       Записывает в Session значение TraceManager->GetSession(SelectedDescriptor.SessionName)
1099 Возвращает Session
```

<a id="sym-63827"></a>

## FRewindDebugger::GetRootObjectId

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1102 · function

```
uint64 FRewindDebugger::GetRootObjectId() const
```

AST · строки 1102–1105

```
1104 Возвращает DebuggedObjects.Num() ? DebuggedObjects[0]->GetUObjectId() : RewindDebugger::FObjectId::InvalidId
```

<a id="sym-63828"></a>

## FRewindDebugger::FindTypedOuterInfo

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1107 · function

```
const FObjectInfo * FRewindDebugger::FindTypedOuterInfo(TNotNull<const UStruct * > InType,TNotNull<const IGameplayProvider * > InGameplayProvider,const uint64 InObjectId) const
```

AST · строки 1107–1127

```
1109 Объявляет — const FClassInfo* TypeInfo = InGameplayProvider->FindClassInfo(*InType->GetPathName());
1111 Объявляет — uint64 ObjectId(InObjectId);
1112 Цикл с условием — while (true)
1114   Объявляет — const FObjectInfo& ObjectInfo = InGameplayProvider->GetObjectInfo(ObjectId);
1115   Если (InGameplayProvider->IsSubClassOf(ObjectInfo.ClassId, TypeInfo->Id))
1117     Возвращает &ObjectInfo
1120   Если (!ObjectInfo.GetOuterId().IsSet())
1122     Возвращает nullptr
1125   Записывает в ObjectId значение ObjectInfo.GetOuterUObjectId()
```

<a id="sym-63829"></a>

## FRewindDebugger::ConnectToLiveSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1131 · function

```
bool FRewindDebugger::ConnectToLiveSession(const uint32 SessionID,const FStringView InSessionAddress)
```

AST · строки 1131–1148

```
1133 Объявляет — using namespace UE::TraceBasedDebuggers;
1134 Если (const TSharedPtr<FTraceSessionsManager> TraceSessionsManager = FRewindDebuggerModule::Get().GetTraceSessionsManager())
1136   Объявляет — FTraceSessionDescriptor NewSessionDescriptor;
1137   Записывает в NewSessionDescriptor.bIsLiveSession значение true
1138   Записывает в NewSessionDescriptor.SessionName значение TraceSessionsManager->ConnectToLiveSession(InSessionAddress, SessionID)
1140   Если (NewSessionDescriptor.IsValid())
1142     Вызывает OpenAnalysisSession(NewSessionDescriptor)
1143     Возвращает true
1147 Возвращает false
```

<a id="sym-63830"></a>

## FRewindDebugger::ConnectToLiveSession_Direct

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1150 · function

```
bool FRewindDebugger::ConnectToLiveSession_Direct(const FGuid & InRemoteSessionID)
```

AST · строки 1150–1168

```
1152 Объявляет — using namespace UE::TraceBasedDebuggers;
1153 Если (const TSharedPtr<FTraceSessionsManager> TraceSessionsManager = FRewindDebuggerModule::Get().GetTraceSessionsManager())
1155   Объявляет — FTraceSessionDescriptor NewSessionDescriptor;
1156   Записывает в NewSessionDescriptor.RemoteSessionID значение InRemoteSessionID
1157   Записывает в NewSessionDescriptor.bIsLiveSession значение true
1158   Записывает в NewSessionDescriptor.SessionName значение TraceSessionsManager->ConnectToLiveSession_Direct(InRemoteSessionID, NewSessionDescriptor.SessionPort)
1160   Если (NewSessionDescriptor.IsValid())
1162     Вызывает OpenAnalysisSession(NewSessionDescriptor)
1163     Возвращает true
1167 Возвращает false
```

<a id="sym-63831"></a>

## FRewindDebugger::ConnectToLiveSession_Relay

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1170 · function

```
bool FRewindDebugger::ConnectToLiveSession_Relay(const FGuid & InRemoteSessionID)
```

AST · строки 1170–1188

```
1172 Объявляет — using namespace UE::TraceBasedDebuggers;
1173 Если (const TSharedPtr<FTraceSessionsManager> TraceSessionsManager = FRewindDebuggerModule::Get().GetTraceSessionsManager())
1175   Объявляет — FTraceSessionDescriptor NewSessionDescriptor;
1176   Записывает в NewSessionDescriptor.bIsLiveSession значение true
1177   Записывает в NewSessionDescriptor.RemoteSessionID значение InRemoteSessionID
1178   Записывает в NewSessionDescriptor.SessionName значение TraceSessionsManager->ConnectToLiveSession_Relay(InRemoteSessionID)
1180   Если (NewSessionDescriptor.IsValid())
1182     Вызывает OpenAnalysisSession(NewSessionDescriptor)
1183     Возвращает true
1187 Возвращает false
```

<a id="sym-63832"></a>

## FRewindDebugger::SetSelectedAnalysisSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1190 · function

```
void FRewindDebugger::SetSelectedAnalysisSession(const UE::TraceBasedDebuggers::FTraceSessionDescriptor & InSessionDescriptor)
```

AST · строки 1190–1196

```
1192 Записывает в SelectedDescriptor значение InSessionDescriptor
1195 Записывает в bAutoScrollToLastItem значение true
```

<a id="sym-63833"></a>

## FRewindDebugger::OpenAnalysisSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1198 · function

```
void FRewindDebugger::OpenAnalysisSession(const UE::TraceBasedDebuggers::FTraceSessionDescriptor & InSessionDescriptor)
```

AST · строки 1198–1237

```
1200 Объявляет — using namespace UE::TraceBasedDebuggers;
1202 Объявляет — const TSharedPtr<FTraceSessionsManager> TraceManager = FRewindDebuggerModule::Get().GetTraceSessionsManager();
1203 Вызывает ActiveAnalysisDescriptors.RemoveAll([&InSessionDescriptor, TraceManager](const FTraceSessionDescriptor& Element) { // We currently don't have a way to reselect an analysis session from a trace file // so we can clear it when a new analysis starts (from file or remote). // In the case or remote sessions, we close only if from the same remote session Id. const bool bClosePreviousSession = !Element.RemoteSessionID.IsValid() || Element.RemoteSessionID == InSessionDescriptor.RemoteSessionID; if (bClosePreviousSession) { if (TraceManager) { TraceManager->CloseSession(Element.SessionName); } return true; } return false; })
1223 Вызывает ActiveAnalysisDescriptors.Emplace(InSessionDescriptor)
1225 Вызывает ClearTrackData()
1227 Вызывает SetSelectedAnalysisSession(InSessionDescriptor)
1230 Вызывает UE::RewindDebugger::IterateExtensions([this](IRewindDebuggerExtension* Extension) { Extension->AnalysisSessionOpened(this); })
1236 Записывает в bDisplayWorldIdValid значение false
```

<a id="sym-63834"></a>

## FRewindDebugger::OpenAnalysisSession::__anon6d04fb730902

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1204 · function

```
FRewindDebugger::OpenAnalysisSession::__anon6d04fb730902(const FTraceSessionDescriptor& Element)
```

Лямбда AST · строки 1204–1221

```
1203 Захват лямбды — [&InSessionDescriptor, TraceManager]
1208 Объявляет — const bool bClosePreviousSession = !Element.RemoteSessionID.IsValid() || Element.RemoteSessionID == InSessionDescriptor.RemoteSessionID;
1211 Если (bClosePreviousSession)
1213   Если (TraceManager)
1215     Вызывает TraceManager->CloseSession(Element.SessionName)
1217   Возвращает true
1220 Возвращает false
```

<a id="sym-63835"></a>

## FRewindDebugger::OpenAnalysisSession::__anon6d04fb730a02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1231 · function

```
FRewindDebugger::OpenAnalysisSession::__anon6d04fb730a02(IRewindDebuggerExtension* Extension)
```

Лямбда AST · строки 1231–1233

```
1230 Захват лямбды — [this]
1232 Вызывает Extension->AnalysisSessionOpened(this)
```

<a id="sym-63836"></a>

## FRewindDebugger::ClearAnalysisSessionLinkedToRemoteSessionID

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1239 · function

```
void FRewindDebugger::ClearAnalysisSessionLinkedToRemoteSessionID(const FGuid & InRemoteSessionID)
```

AST · строки 1239–1251

```
1241 Объявляет — using namespace UE::TraceBasedDebuggers;
1243 Если (const FTraceSessionDescriptor* ExistingDescriptor = ActiveAnalysisDescriptors.FindByPredicate( [InRemoteSessionID](const FTraceSessionDescriptor& Descriptor) { return Descriptor.RemoteSessionID == InRemoteSessionID; }))
1249   Вызывает ClearAnalysisSession(*ExistingDescriptor)
```

<a id="sym-63837"></a>

## FRewindDebugger::ClearAnalysisSessionLinkedToRemoteSessionID::__anon6d04fb730b02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1245 · function

```
FRewindDebugger::ClearAnalysisSessionLinkedToRemoteSessionID::__anon6d04fb730b02(const FTraceSessionDescriptor& Descriptor)
```

Лямбда AST · строки 1245–1247

```
1244 Захват лямбды — [InRemoteSessionID]
1246 Возвращает Descriptor.RemoteSessionID == InRemoteSessionID
```

<a id="sym-63838"></a>

## FRewindDebugger::StopAnalysisSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1253 · function

```
void FRewindDebugger::StopAnalysisSession(const UE::TraceBasedDebuggers::FTraceSessionDescriptor & InSessionDescriptor)
```

AST · строки 1253–1270

```
1255 Объявляет — using namespace UE::TraceBasedDebuggers;
1257 Если (InSessionDescriptor.IsValid())
1259   Если (const TSharedPtr<FTraceSessionsManager> TraceManager = FRewindDebuggerModule::Get().GetTraceSessionsManager())
1261     Вызывает TraceManager->StopSession(InSessionDescriptor.SessionName)
1265   Вызывает UE::RewindDebugger::IterateExtensions([this](IRewindDebuggerExtension* Extension) { Extension->AnalysisSessionClosed(this); })
```

<a id="sym-63839"></a>

## FRewindDebugger::StopAnalysisSession::__anon6d04fb730c02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1266 · function

```
FRewindDebugger::StopAnalysisSession::__anon6d04fb730c02(IRewindDebuggerExtension* Extension)
```

Лямбда AST · строки 1266–1268

```
1265 Захват лямбды — [this]
1267 Вызывает Extension->AnalysisSessionClosed(this)
```

<a id="sym-63840"></a>

## FRewindDebugger::ClearAnalysisSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1272 · function

```
void FRewindDebugger::ClearAnalysisSession(const UE::TraceBasedDebuggers::FTraceSessionDescriptor & InSessionDescriptor)
```

AST · строки 1272–1299

```
1274 Объявляет — using namespace UE::TraceBasedDebuggers;
1276 Если (InSessionDescriptor.IsValid())
1278   Если (const TSharedPtr<FTraceSessionsManager> TraceManager = FRewindDebuggerModule::Get().GetTraceSessionsManager())
1280     Вызывает TraceManager->CloseSession(InSessionDescriptor.SessionName)
1284   Вызывает UE::RewindDebugger::IterateExtensions([this](IRewindDebuggerExtension* Extension) { Extension->AnalysisSessionClosed(this); })
1289   Вызывает ActiveAnalysisDescriptors.RemoveAll([&InSessionDescriptor](const FTraceSessionDescriptor& Element) { return Element.RemoteSessionID == InSessionDescriptor.RemoteSessionID; })
1294   Если (SelectedDescriptor == InSessionDescriptor)
1296     Вызывает SetSelectedAnalysisSession(FTraceSessionDescriptor{})
```

<a id="sym-63841"></a>

## FRewindDebugger::ClearAnalysisSession::__anon6d04fb730d02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1285 · function

```
FRewindDebugger::ClearAnalysisSession::__anon6d04fb730d02(IRewindDebuggerExtension* Extension)
```

Лямбда AST · строки 1285–1287

```
1284 Захват лямбды — [this]
1286 Вызывает Extension->AnalysisSessionClosed(this)
```

<a id="sym-63842"></a>

## FRewindDebugger::ClearAnalysisSession::__anon6d04fb730e02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1290 · function

```
FRewindDebugger::ClearAnalysisSession::__anon6d04fb730e02(const FTraceSessionDescriptor& Element)
```

Лямбда AST · строки 1290–1292

```
1289 Захват лямбды — [&InSessionDescriptor]
1291 Возвращает Element.RemoteSessionID == InSessionDescriptor.RemoteSessionID
```

<a id="sym-63843"></a>

## FRewindDebugger::ClearActiveAnalysisSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1303 · function

```
void FRewindDebugger::ClearActiveAnalysisSession()
```

AST · строки 1303–1313

```
1305 Ветка препроцессора — #if UE_WITH_TRACE_BASED_DEBUGGERS_ANALYSIS
1306   Объявляет — using namespace UE::TraceBasedDebuggers;
1308   Если (SelectedDescriptor.IsValid())
1310     Вызывает ClearAnalysisSession(SelectedDescriptor)
```

<a id="sym-63844"></a>

## FRewindDebugger::Tick

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1315 · function

```
void FRewindDebugger::Tick(float DeltaTime)
```

AST · строки 1315–1413

```
1317 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRewindDebugger::Tick)
1319 Если (const TraceServices::IAnalysisSession* Session = GetAnalysisSession())
1321   Объявляет — double RecordingDurationValue = 0;
1323   Если (const IGameplayProvider* GameplayProvider = Session->ReadProvider<IGameplayProvider>("GameplayProvider"))
1325     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
1327     Записывает в RecordingDurationValue значение GameplayProvider->GetRecordingDuration()
1330     Если (!bDisplayWorldIdValid && (GetAnalysisSession() != nullptr))
1332       Вызывает GameplayProvider->EnumerateWorlds([this](const FWorldInfo& WorldInfo) { if (WorldInfo.Type == FWorldInfo::EType::PIE) { if (WorldInfo.NetMode == FWorldInfo::ENetMode::Client && WorldInfo.PIEInstanceId == 1) { DisplayWorldId = WorldInfo.Id; bDisplayWorldIdValid = true; } if (WorldInfo.NetMode == FWorldInfo::ENetMode::Standalone && WorldInfo.PIEInstanceId == 0) { DisplayWorldId = WorldInfo.Id; bDisplayWorldIdValid = true; } } else if (WorldInfo.Type == FWorldInfo::EType::Game) { DisplayWorldId = WorldInfo.Id; bDisplayWorldIdValid = true; } })
1356   Объявляет — bool bNewDataAvailable = false;
1357   Если (RecordingDurationValue > RecordingDuration.Get() && (IsAnalyzingTraceFile() || IsAnalyzingRemoteSession()))
1361     Вызывает SetCurrentViewRange(GetCurrentViewRange())
1362     Записывает в bNewDataAvailable значение true
1364   Вызывает RecordingDuration.Set(RecordingDurationValue)
1366   Вызывает RefreshDebugTracks()
1368   Если (bAutoScrollToLastItem)
1372     Если (IsRecordingLocalSession() || bNewDataAvailable)
1375       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRewindDebugger::Tick_UpdateSimulating)
1376       Вызывает SetCurrentScrubTime(RecordingDuration.Get(), EAutoScrollChange::PreserveCurrentState)
1377       Вызывает TrackCursorDelegate.ExecuteIfBound(/*bReverse*/false)
1381     Вызывает RootObjectPosition.Reset()
1383   Иначе
1385     Объявляет — const double CurrentScrubTime = ScrubTimeInformation.ElapsedTime;
1386     Если (RecordingDuration.Get() > 0 && CurrentScrubTime <= RecordingDuration.Get())
1388       Если (ControlState == EControlState::Play || ControlState == EControlState::PlayReverse)
1390         Объявляет — const float PlaybackRate = URewindDebuggerSettings::Get().PlaybackRate;
1391         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRewindDebugger::Tick_UpdatePlayback)
1392         Объявляет — const float Rate = PlaybackRate * (ControlState == EControlState::Play ? 1 : -1);
1393         Вызывает SetCurrentScrubTime(FMath::Clamp(CurrentScrubTime + Rate * DeltaTime, 0.0f, RecordingDuration.Get()), EAutoScrollChange::Disable)
1394         Вызывает TrackCursorDelegate.ExecuteIfBound(/*bReverse*/Rate < 0)
1396         Если (CurrentScrubTime == 0 || CurrentScrubTime == RecordingDuration.Get())
1399           Записывает в ControlState значение EControlState::Pause
1406   Вызывает UE::RewindDebugger::IterateExtensions([DeltaTime, this](IRewindDebuggerExtension* Extension) { TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*Extension->GetName()); Extension->Update(DeltaTime, this); } )
```

<a id="sym-63845"></a>

## FRewindDebugger::Tick::__anon6d04fb730f02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1333 · function

```
FRewindDebugger::Tick::__anon6d04fb730f02(const FWorldInfo& WorldInfo)
```

Лямбда AST · строки 1333–1352

```
1332 Захват лямбды — [this]
1334 Если (WorldInfo.Type == FWorldInfo::EType::PIE)
1336   Если (WorldInfo.NetMode == FWorldInfo::ENetMode::Client && WorldInfo.PIEInstanceId == 1)
1338     Записывает в DisplayWorldId значение WorldInfo.Id
1339     Записывает в bDisplayWorldIdValid значение true
1341   Если (WorldInfo.NetMode == FWorldInfo::ENetMode::Standalone && WorldInfo.PIEInstanceId == 0)
1343     Записывает в DisplayWorldId значение WorldInfo.Id
1344     Записывает в bDisplayWorldIdValid значение true
1347 Иначе
1347   Если (WorldInfo.Type == FWorldInfo::EType::Game)
1349     Записывает в DisplayWorldId значение WorldInfo.Id
1350     Записывает в bDisplayWorldIdValid значение true
```

<a id="sym-63846"></a>

## FRewindDebugger::Tick::__anon6d04fb731002

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1407 · function

```
FRewindDebugger::Tick::__anon6d04fb731002(IRewindDebuggerExtension* Extension)
```

Лямбда AST · строки 1407–1410

```
1406 Захват лямбды — [DeltaTime, this]
1408 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*Extension->GetName())
1409 Вызывает Extension->Update(DeltaTime, this)
```

<a id="sym-63847"></a>

## FRewindDebugger::OnTrackListChanged

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1415 · function

```
void FRewindDebugger::OnTrackListChanged()
```

AST · строки 1415–1425

```
1417 Вызывает TrackListChangedDelegate.ExecuteIfBound()
1419 Вызывает UE::RewindDebugger::IterateExtensions([this](IRewindDebuggerExtension* Extension) { TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*Extension->GetName()); Extension->OnTrackListChanged(this); } )
```

<a id="sym-63848"></a>

## FRewindDebugger::OnTrackListChanged::__anon6d04fb731102

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1420 · function

```
FRewindDebugger::OnTrackListChanged::__anon6d04fb731102(IRewindDebuggerExtension* Extension)
```

Лямбда AST · строки 1420–1423

```
1419 Захват лямбды — [this]
1421 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*Extension->GetName())
1422 Вызывает Extension->OnTrackListChanged(this)
```

<a id="sym-63849"></a>

## FRewindDebugger::OpenDetailsPanel

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1427 · function

```
void FRewindDebugger::OpenDetailsPanel()
```

AST · строки 1427–1431

```
1429 Записывает в bIsDetailsPanelOpen значение true
1430 Вызывает TrackSelectionChanged(SelectedTrack)
```

<a id="sym-63850"></a>

## FRewindDebugger::ClearTrackSelection

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1433 · function

```
void FRewindDebugger::ClearTrackSelection()
```

AST · строки 1433–1453

```
1435 Вызывает SelectedTrack.Reset()
1437 Если (bIsDetailsPanelOpen)
1439   Объявляет — const FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1440   Объявляет — const TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
1442   Если (DetailsPanelWidget.IsValid())
1446     Если (EmptyDetails == nullptr)
1448       Записывает в EmptyDetails значение SNew(SSpacer)
1450     Вызывает DetailsPanelWidget->SetContent(EmptyDetails.ToSharedRef())
```

<a id="sym-63851"></a>

## FRewindDebugger::TrackSelectionChanged

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1455 · function

```
void FRewindDebugger::TrackSelectionChanged(const TSharedPtr<RewindDebugger::FRewindDebuggerTrack> InSelectedTrack)
```

AST · строки 1455–1476

```
1457 Записывает в SelectedTrack значение InSelectedTrack
1458 Если (!SelectedTrack.IsValid())
1461   Завершает вызов без значения
1464 Если (bIsDetailsPanelOpen)
1466   Объявляет — const FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1467   Объявляет — const TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
1469   Объявляет — const TSharedPtr<SDockTab> DetailsTab = LevelEditorTabManager->TryInvokeTab(FRewindDebuggerModule::DetailsTabName );
1471   Если (DetailsTab.IsValid())
1473     Вызывает UpdateDetailsPanel(DetailsTab.ToSharedRef())
```

<a id="sym-63852"></a>

## FRewindDebugger::UpdateDetailsPanel

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1478 · function

```
void FRewindDebugger::UpdateDetailsPanel(TSharedRef<SDockTab> DetailsTab)
```

AST · строки 1478–1510

```
1480 Если (bIsDetailsPanelOpen)
1482   Если (!DetailsPanelWidget.IsValid())
1484     Записывает в DetailsPanelWidget значение SNew(SBox)
1487   Если (DetailsTab->GetContent() != DetailsPanelWidget)
1489     Вызывает DetailsTab->SetContent(DetailsPanelWidget.ToSharedRef())
1492   Объявляет — TSharedPtr<SWidget> DetailsView;
1494   Если (SelectedTrack)
1496     Записывает в DetailsView значение SelectedTrack->GetDetailsView()
1499   Если (!DetailsView.IsValid())
1501     Если (EmptyDetails == nullptr)
1503       Записывает в EmptyDetails значение SNew(SSpacer)
1505     Записывает в DetailsView значение EmptyDetails
1508   Вызывает DetailsPanelWidget->SetContent(DetailsView.ToSharedRef())
```

<a id="sym-63853"></a>

## FRewindDebugger::RegisterTrackContextMenu

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1512 · function

```
void FRewindDebugger::RegisterTrackContextMenu()
```

AST · строки 1512–1526

```
1514 Объявляет — UToolMenu* Menu = UToolMenus::Get()->FindMenu(FRewindDebuggerModule::TrackContextMenuName);
1516 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("SelectedTrack");
1518 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const URewindDebuggerTrackContextMenuContext* Context = InSection.FindContext<URewindDebuggerTrackContextMenuContext>(); if (Context && Context->SelectedTrack.IsValid()) { Context->SelectedTrack->BuildContextMenu(InSection); } }))
```

<a id="sym-63854"></a>

## FRewindDebugger::RegisterTrackContextMenu::__anon6d04fb731202

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1519 · function

```
FRewindDebugger::RegisterTrackContextMenu::__anon6d04fb731202(FToolMenuSection& InSection)
```

Лямбда AST · строки 1519–1525

```
1518 Захват лямбды — []
1520 Объявляет — const URewindDebuggerTrackContextMenuContext* Context = InSection.FindContext<URewindDebuggerTrackContextMenuContext>();
1521 Если (Context && Context->SelectedTrack.IsValid())
1523   Вызывает Context->SelectedTrack->BuildContextMenu(InSection)
```

<a id="sym-63855"></a>

## FRewindDebugger::MakeOtherWorldsMenu

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1528 · function

```
void FRewindDebugger::MakeOtherWorldsMenu(UToolMenu * Menu)
```

AST · строки 1528–1594

```
1530 Объявляет — const FRewindDebugger* RewindDebugger = Instance();
1532 Объявляет — FToolMenuSection& Section = Menu->AddSection("Other Worlds", LOCTEXT("Other Worlds", "Other Worlds"));
1534 Если (const TraceServices::IAnalysisSession* Session = RewindDebugger->GetAnalysisSession())
1536   Объявляет — const IGameplayProvider* GameplayProvider = Session->ReadProvider<IGameplayProvider>("GameplayProvider");
1538   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
1539   Вызывает GameplayProvider->EnumerateWorlds([GameplayProvider, &Section](const FWorldInfo& WorldInfo) { const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(WorldInfo.Id); FString Name = ObjectInfo->Name; if (WorldInfo.NetMode == FWorldInfo::ENetMode::DedicatedServer) { return; } else if (WorldInfo.Type == FWorldInfo::EType::Game || WorldInfo.Type == FWorldInfo::EType::PIE) { return; } else { if (WorldInfo.Type == FWorldInfo::EType::Editor) { Name = Name + " (Editor)"; } else if (WorldInfo.Type == FWorldInfo::EType::Inactive) { Name = Name + " (Editor)"; } else if (WorldInfo.Type == FWorldInfo::EType::EditorPreview) { Name = Name + " (Editor Preview)"; } else if (WorldInfo.Type == FWorldInfo::EType::GamePreview) { Name = Name + " (Game Preview)"; } else if (WorldInfo.Type == FWorldInfo::EType::GameRPC) { Name = Name + " (Game RPC)"; } } Section.AddMenuEntry(FName(ObjectInfo->Name, WorldInfo.Id), FText::FromString(Name), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([World = WorldInfo.Id]() { Instance()->SetDisplayWorld(World); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([World = WorldInfo.Id]() { return Instance()->DisplayWorldId == World; })), EUserInterfaceActionType::Check ); })
```

<a id="sym-63856"></a>

## FRewindDebugger::MakeOtherWorldsMenu::__anon6d04fb731302

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1540 · function

```
FRewindDebugger::MakeOtherWorldsMenu::__anon6d04fb731302(const FWorldInfo& WorldInfo)
```

Лямбда AST · строки 1540–1592

```
1539 Захват лямбды — [GameplayProvider, &Section]
1541 Объявляет — const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(WorldInfo.Id);
1542 Объявляет — FString Name = ObjectInfo->Name;
1544 Если (WorldInfo.NetMode == FWorldInfo::ENetMode::DedicatedServer)
1546   Завершает вызов без значения
1548 Иначе
1548   Если (WorldInfo.Type == FWorldInfo::EType::Game || WorldInfo.Type == FWorldInfo::EType::PIE)
1550     Завершает вызов без значения
1552   Иначе
1554     Если (WorldInfo.Type == FWorldInfo::EType::Editor)
1556       Записывает в Name значение Name + " (Editor)"
1558     Иначе
1558       Если (WorldInfo.Type == FWorldInfo::EType::Inactive)
1560         Записывает в Name значение Name + " (Editor)"
1562       Иначе
1562         Если (WorldInfo.Type == FWorldInfo::EType::EditorPreview)
1564           Записывает в Name значение Name + " (Editor Preview)"
1566         Иначе
1566           Если (WorldInfo.Type == FWorldInfo::EType::GamePreview)
1568             Записывает в Name значение Name + " (Game Preview)"
1570           Иначе
1570             Если (WorldInfo.Type == FWorldInfo::EType::GameRPC)
1572               Записывает в Name значение Name + " (Game RPC)"
1576 Вызывает Section.AddMenuEntry(FName(ObjectInfo->Name, WorldInfo.Id), FText::FromString(Name), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([World = WorldInfo.Id]() { Instance()->SetDisplayWorld(World); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([World = WorldInfo.Id]() { return Instance()->DisplayWorldId == World; })), EUserInterfaceActionType::Check )
```

<a id="sym-63857"></a>

## FRewindDebugger::MakeOtherWorldsMenu::__anon6d04fb731302::__anon6d04fb731402

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1581 · function

```
FRewindDebugger::MakeOtherWorldsMenu::__anon6d04fb731302::__anon6d04fb731402()
```

Лямбда AST · строки 1581–1583

```
1580 Захват лямбды — [World = WorldInfo.Id]
1582 Вызывает Instance()->SetDisplayWorld(World)
```

<a id="sym-63858"></a>

## FRewindDebugger::MakeOtherWorldsMenu::__anon6d04fb731302::__anon6d04fb731502

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1586 · function

```
FRewindDebugger::MakeOtherWorldsMenu::__anon6d04fb731302::__anon6d04fb731502()
```

Лямбда AST · строки 1586–1588

```
1585 Захват лямбды — [World = WorldInfo.Id]
1587 Возвращает Instance()->DisplayWorldId == World
```

<a id="sym-63859"></a>

## FRewindDebugger::SetDisplayWorld

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1596 · function

```
void FRewindDebugger::SetDisplayWorld(uint64 WorldId)
```

AST · строки 1596–1605

```
1598 Записывает в DisplayWorldId значение WorldId
1600 Вызывает UE::RewindDebugger::IterateExtensions([this](IRewindDebuggerExtension* Extension) { Extension->Clear(this); Extension->Update(0.0, this); })
```

<a id="sym-63860"></a>

## FRewindDebugger::SetDisplayWorld::__anon6d04fb731602

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1601 · function

```
FRewindDebugger::SetDisplayWorld::__anon6d04fb731602(IRewindDebuggerExtension* Extension)
```

Лямбда AST · строки 1601–1604

```
1600 Захват лямбды — [this]
1602 Вызывает Extension->Clear(this)
1603 Вызывает Extension->Update(0.0, this)
```

<a id="sym-63861"></a>

## FRewindDebugger::MakeWorldsMenu

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1607 · function

```
void FRewindDebugger::MakeWorldsMenu(UToolMenu * Menu)
```

AST · строки 1607–1677

```
1609 Объявляет — const FRewindDebugger* RewindDebugger = Instance();
1611 Объявляет — FToolMenuSection& ServerWorldsSection = Menu->AddSection("Server Worlds", LOCTEXT("Server", "Server"));
1612 Объявляет — FToolMenuSection& GameWorldsSection = Menu->AddSection("Game Worlds", LOCTEXT("Game Worlds", "Game Worlds"));
1613 Объявляет — FToolMenuSection& OtherWorldsSection = Menu->AddSection("Other Worlds", LOCTEXT("Other Worlds", "Other Worlds"));
1615 Вызывает OtherWorldsSection.AddSubMenu("Other Worlds", LOCTEXT("Other Worlds", "Other Worlds"), LOCTEXT("Other Worlds Tooltip", "Additional worlds such as  Editor Preview worlds"), FNewToolMenuChoice( FNewToolMenuDelegate::CreateStatic(MakeOtherWorldsMenu) ))
1622 Если (const TraceServices::IAnalysisSession* Session = RewindDebugger->GetAnalysisSession())
1624   Объявляет — const IGameplayProvider* GameplayProvider = Session->ReadProvider<IGameplayProvider>("GameplayProvider");
1625   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
1626   Вызывает GameplayProvider->EnumerateWorlds([GameplayProvider, &GameWorldsSection, &OtherWorldsSection, &ServerWorldsSection](const FWorldInfo& WorldInfo) { const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(WorldInfo.Id); if (ObjectInfo == nullptr) { UE_LOGF(LogRewindDebugger, Error, "Unable to find Object information associated to the provided World Id. Might be caused by missing data in the recording."); return; } FString Name = ObjectInfo->Name; FToolMenuSection* Section = &OtherWorldsSection; if (WorldInfo.NetMode == FWorldInfo::ENetMode::DedicatedServer) { Section = &ServerWorldsSection; Name = Name + " (Server)"; } else if (WorldInfo.Type == FWorldInfo::EType::Game || WorldInfo.Type == FWorldInfo::EType::PIE) { Section = &GameWorldsSection; if (WorldInfo.NetMode == FWorldInfo::ENetMode::Client && WorldInfo.PIEInstanceId >= 0) { Name = Name + " (Client " + FString::FromInt(WorldInfo.PIEInstanceId) + ")"; } if (WorldInfo.NetMode == FWorldInfo::ENetMode::Standalone && WorldInfo.PIEInstanceId >= 0) { Name = Name + " (Standalone " + FString::FromInt(WorldInfo.PIEInstanceId) + ")"; } } else { return; } Section->AddMenuEntry(FName(ObjectInfo->Name, WorldInfo.Id), FText::FromString(Name), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([World = WorldInfo.Id]() { Instance()->SetDisplayWorld(World); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([World = WorldInfo.Id]() { return Instance()->DisplayWorldId == World; })), EUserInterfaceActionType::Check ); })
```

<a id="sym-63862"></a>

## FRewindDebugger::MakeWorldsMenu::__anon6d04fb731702

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1627 · function

```
FRewindDebugger::MakeWorldsMenu::__anon6d04fb731702(const FWorldInfo& WorldInfo)
```

Лямбда AST · строки 1627–1675

```
1626 Захват лямбды — [GameplayProvider, &GameWorldsSection, &OtherWorldsSection, &ServerWorldsSection]
1628 Объявляет — const FObjectInfo* ObjectInfo = GameplayProvider->FindObjectInfo(WorldInfo.Id);
1629 Если (ObjectInfo == nullptr)
1631   Вызывает UE_LOGF(LogRewindDebugger, Error, "Unable to find Object information associated to the provided World Id. Might be caused by missing data in the recording.")
1632   Завершает вызов без значения
1634 Объявляет — FString Name = ObjectInfo->Name;
1636 Объявляет — FToolMenuSection* Section = &OtherWorldsSection;
1638 Если (WorldInfo.NetMode == FWorldInfo::ENetMode::DedicatedServer)
1640   Записывает в Section значение &ServerWorldsSection
1641   Записывает в Name значение Name + " (Server)"
1643 Иначе
1643   Если (WorldInfo.Type == FWorldInfo::EType::Game || WorldInfo.Type == FWorldInfo::EType::PIE)
1645     Записывает в Section значение &GameWorldsSection
1646     Если (WorldInfo.NetMode == FWorldInfo::ENetMode::Client && WorldInfo.PIEInstanceId >= 0)
1648       Записывает в Name значение Name + " (Client " + FString::FromInt(WorldInfo.PIEInstanceId) + ")"
1650     Если (WorldInfo.NetMode == FWorldInfo::ENetMode::Standalone && WorldInfo.PIEInstanceId >= 0)
1652       Записывает в Name значение Name + " (Standalone " + FString::FromInt(WorldInfo.PIEInstanceId) + ")"
1655   Иначе
1657     Завершает вызов без значения
1660 Вызывает Section->AddMenuEntry(FName(ObjectInfo->Name, WorldInfo.Id), FText::FromString(Name), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([World = WorldInfo.Id]() { Instance()->SetDisplayWorld(World); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([World = WorldInfo.Id]() { return Instance()->DisplayWorldId == World; })), EUserInterfaceActionType::Check )
```

<a id="sym-63863"></a>

## FRewindDebugger::MakeWorldsMenu::__anon6d04fb731702::__anon6d04fb731802

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1665 · function

```
FRewindDebugger::MakeWorldsMenu::__anon6d04fb731702::__anon6d04fb731802()
```

Лямбда AST · строки 1665–1667

```
1664 Захват лямбды — [World = WorldInfo.Id]
1666 Вызывает Instance()->SetDisplayWorld(World)
```

<a id="sym-63864"></a>

## FRewindDebugger::MakeWorldsMenu::__anon6d04fb731702::__anon6d04fb731902

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1670 · function

```
FRewindDebugger::MakeWorldsMenu::__anon6d04fb731702::__anon6d04fb731902()
```

Лямбда AST · строки 1670–1672

```
1669 Захват лямбды — [World = WorldInfo.Id]
1671 Возвращает Instance()->DisplayWorldId == World
```

<a id="sym-63865"></a>

## FRewindDebugger::RegisterPreviewMenu

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1679 · function

```
void FRewindDebugger::RegisterPreviewMenu()
```

AST · строки 1679–1686

```
1681 Если (!UToolMenus::Get()->IsMenuRegistered(FRewindDebuggerModule::PreviewMenuName))
1683   Объявляет — UToolMenu* PreviewMenu = UToolMenus::Get()->RegisterMenu(FRewindDebuggerModule::PreviewMenuName);
1684   Вызывает PreviewMenu->AddDynamicSection("Worlds", FNewSectionConstructChoice(FNewToolMenuDelegate::CreateStatic(&FRewindDebugger::MakeWorldsMenu)))
```

<a id="sym-63866"></a>

## FRewindDebugger::RegisterToolBar

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1688 · function

```
void FRewindDebugger::RegisterToolBar()
```

AST · строки 1688–1924

```
1690 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(FRewindDebuggerModule::MainToolBarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
1692 Объявляет — const FRewindDebuggerCommands& Commands = FRewindDebuggerCommands::Get();
1696 Объявляет — FToolMenuSection& PlaybackSection = Menu->FindOrAddSection("PlaybackControls");
1697 Вызывает PlaybackSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.FirstFrame, FText(), TAttribute<FText>(), FSlateIcon("RewindDebuggerStyle", "RewindDebugger.FirstFrame")))
1703 Вызывает PlaybackSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.PreviousFrame, FText(), TAttribute<FText>::CreateLambda([]() { FText Override; if (Instance()->SelectedTrack.IsValid()) { Override = Instance()->SelectedTrack->GetStepCommandTooltip(RewindDebugger::EStepMode::Backward); } return Override.IsEmpty() ? FRewindDebuggerCommands::Get().PreviousFrame->GetDescription() : Override; }), FSlateIcon("RewindDebuggerStyle", "RewindDebugger.PreviousFrame")))
1718 Вызывает PlaybackSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.ReversePlay, FText(), TAttribute<FText>(), FSlateIcon("RewindDebuggerStyle", "RewindDebugger.ReversePlay")))
1724 Вызывает PlaybackSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.Pause, FText(), FText::Format(LOCTEXT("PauseButtonTooltip", "{0} ({1})"), Commands.Pause->GetDescription(), Commands.PauseOrPlay->GetInputText()), FSlateIcon("RewindDebuggerStyle", "RewindDebugger.Pause")))
1730 Вызывает PlaybackSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.Play, FText(), FText::Format(LOCTEXT("PlayButtonTooltip", "{0} ({1})"), Commands.Play->GetDescription(), Commands.PauseOrPlay->GetInputText()), FSlateIcon("RewindDebuggerStyle", "RewindDebugger.Play")))
1736 Объявляет — FToolMenuEntry& PlayBackOptions = PlaybackSection.AddEntry(FToolMenuEntry::InitComboButton( "PlaybackOptions", FUIAction(), FNewToolMenuChoice(FNewToolMenuWidget::CreateLambda([](const FToolMenuContext& Context) { static const FName MenuName = "RewindDebugger.Playback.OptionsMenu"; if (!UToolMenus::Get()->IsMenuRegistered(MenuName)) { UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName); FToolMenuSection& OptionsSection = Menu->FindOrAddSection("PlaybackSpeed", LOCTEXT("PlaybackSpeedLabel", "Playback Speed")); // Preset play rate options for (const float Rate : { 0.1f, 0.25f, 0.5f, 1.0f, 2.0f }) { const FText RateLabel = FText::FromString(FString::SanitizeFloat(Rate)); OptionsSection.AddEntry( FToolMenuEntry::InitMenuEntry( FName(*FString::SanitizeFloat(Rate)), RateLabel, FText::Format(LOCTEXT("SetPlaybackSpeedTooltipFmt", "Set playback speed to {0}"), RateLabel), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Rate]() { URewindDebuggerSettings::Get().PlaybackRate = Rate; } ), FCanExecuteAction(), FIsActionChecked::CreateLambda([Rate]() { return FMath::IsNearlyEqual(URewindDebuggerSettings::Get().PlaybackRate, Rate); } ) ), EUserInterfaceActionType::RadioButton ) ); } // Manually set the play rate OptionsSection.AddEntry( FToolMenuEntry::InitWidget( "ManuallySetPlayRate", SNew(SNumericEntryBox<float>) .Value_Lambda([]() { return URewindDebuggerSettings::Get().PlaybackRate; }) .OnValueChanged_Lambda([](float Value) { URewindDebuggerSettings::Get().PlaybackRate = Value; }), FText::GetEmpty(), true, false, true ) ); } return UToolMenus::Get()->GenerateWidget(MenuName, Context); }) ), FText::GetEmpty(), LOCTEXT("PlaybackOptionsTooltip", "Playback options") ));
1801 Записывает в PlayBackOptions.StyleNameOverride значение FName("RewindDebugger.Toolbar.Primary")
1802 Записывает в PlayBackOptions.ToolBarData.bSimpleComboBox значение true
1804 Вызывает PlaybackSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.NextFrame, FText(), TAttribute<FText>::CreateLambda([]() { FText Override; if (Instance()->SelectedTrack.IsValid()) { Override = Instance()->SelectedTrack->GetStepCommandTooltip(RewindDebugger::EStepMode::Forward); } return Override.IsEmpty() ? FRewindDebuggerCommands::Get().NextFrame->GetDescription() : Override; }), FSlateIcon("RewindDebuggerStyle", "RewindDebugger.NextFrame")))
1819 Вызывает PlaybackSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.LastFrame, FText(), TAttribute<FText>(), FSlateIcon("RewindDebuggerStyle", "RewindDebugger.LastFrame")))
1828 Объявляет — FToolMenuSection& TraceSection = Menu->FindOrAddSection("TraceActions");
1829 Вызывает TraceSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.OpenTrace, FText(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FolderOpen")))
1835 Вызывает TraceSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.ClearAnalysis, FText(), TAttribute<FText>(), FSlateIcon("RewindDebuggerStyle", "RewindDebugger.ClearAnalysis")))
1844 Объявляет — FToolMenuSection& PIESection = Menu->FindOrAddSection("PIEControls", FText::GetEmpty(), FToolMenuInsert("PlaybackControls", EToolMenuInsertType::Before));
1845 Вызывает PIESection.AddDynamicEntry("PIEControls", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { const TValueOrError<bool, FText> AuthorizationResult = IPIEAuthorizer::IsPIEAuthorized(/*bIsSimulateInEditor*/false); if (AuthorizationResult.HasValue() && AuthorizationResult.GetValue()) { const FRewindDebuggerCommands& Commands = FRewindDebuggerCommands::Get(); InSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.AutoEject, FText(), TAttribute<FText>(), FSlateIcon("RewindDebuggerStyle", "RewindDebugger.AutoEject"))); InSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.AutoRecord, FText(), TAttribute<FText>(), FSlateIcon("RewindDebuggerStyle", "RewindDebugger.AutoRecord"))); InSection.AddSeparator(NAME_None); } }))
1872 Вызывает RegisterPreviewMenu()
1874 Объявляет — FToolMenuSection& PreviewSection = Menu->FindOrAddSection("PreviewControls", FText::GetEmpty(), FToolMenuInsert("TraceActions", EToolMenuInsertType::After));
1875 Вызывает PreviewSection.AddEntry(FToolMenuEntry::InitComboButton( "PreviewWorld", FUIAction( FExecuteAction(), FCanExecuteAction::CreateLambda([]() { return !Instance()->IsPIESimulating(); }) ), FNewToolMenuChoice(FNewToolMenuWidget::CreateLambda([](const FToolMenuContext& Context) { return UToolMenus::Get()->GenerateWidget(FRewindDebuggerModule::PreviewMenuName, Context); } )), LOCTEXT("DisplayWorldLabel", "Preview"), LOCTEXT("DisplayWorldTooltip", "Select which world to use when spawning preview objects (e.g. Skeletal Meshes) from a trace file"), FSlateIcon("RewindDebuggerStyle", "RewindDebugger.Preview") ))
1894 Объявляет — FToolMenuSection& CategoriesSection = Menu->FindOrAddSection("CategoriesControls");
1895 Вызывает CategoriesSection.AddEntry(FToolMenuEntry::InitComboButton( "Categories", FUIAction(), FNewToolMenuChoice(FNewToolMenuWidget::CreateLambda([](const FToolMenuContext& Context) { return UToolMenus::Get()->GenerateWidget(FRewindDebuggerModule::CategoriesMenuName, Context); } )), LOCTEXT("CategoriesLabel", "Categories"), LOCTEXT("CategoriesTooltip", "Filter which log categories are recorded and displayed in the viewport"), FSlateIcon("RewindDebuggerStyle", "RewindDebugger.Filter") ))
1909 Вызывает Menu->SetStyleSet(&FRewindDebuggerStyle::Get())
1910 Записывает в Menu->StyleName значение "RewindDebugger.Toolbar"
1913 Объявляет — UToolMenu* RightMenu = UToolMenus::Get()->RegisterMenu(FRewindDebuggerModule::RightToolBarName, NAME_None, EMultiBoxType::ToolBar);
1914 Объявляет — FToolMenuSection& RightSection = RightMenu->FindOrAddSection("PlaybackControls");
1915 Вызывает RightSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.AutoScroll, FText(), TAttribute<FText>(), FSlateIcon("RewindDebuggerStyle", "RewindDebugger.AutoScroll")) )
1922 Вызывает RightMenu->SetStyleSet(&FRewindDebuggerStyle::Get())
1923 Записывает в RightMenu->StyleName значение "RewindDebugger.Toolbar"
```

<a id="sym-63867"></a>

## FRewindDebugger::RegisterToolBar::__anon6d04fb731a02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1707 · function

```
FRewindDebugger::RegisterToolBar::__anon6d04fb731a02()
```

Лямбда AST · строки 1707–1715

```
1706 Захват лямбды — []
1708 Объявляет — FText Override;
1709 Если (Instance()->SelectedTrack.IsValid())
1711   Записывает в Override значение Instance()->SelectedTrack->GetStepCommandTooltip(RewindDebugger::EStepMode::Backward)
1714 Возвращает Override.IsEmpty() ? FRewindDebuggerCommands::Get().PreviousFrame->GetDescription() : Override
```

<a id="sym-63868"></a>

## FRewindDebugger::RegisterToolBar::__anon6d04fb731b02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1740 · function

```
FRewindDebugger::RegisterToolBar::__anon6d04fb731b02(const FToolMenuContext& Context)
```

Лямбда AST · строки 1740–1796

```
1739 Захват лямбды — []
1741 Объявляет — static const FName MenuName = "RewindDebugger.Playback.OptionsMenu";
1743 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
1745   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName);
1746   Объявляет — FToolMenuSection& OptionsSection = Menu->FindOrAddSection("PlaybackSpeed", LOCTEXT("PlaybackSpeedLabel", "Playback Speed"));
1749   Перебор — for (const float Rate : { 0.1f, 0.25f, 0.5f, 1.0f, 2.0f })
1751     Объявляет — const FText RateLabel = FText::FromString(FString::SanitizeFloat(Rate));
1752     Вызывает OptionsSection.AddEntry( FToolMenuEntry::InitMenuEntry( FName(*FString::SanitizeFloat(Rate)), RateLabel, FText::Format(LOCTEXT("SetPlaybackSpeedTooltipFmt", "Set playback speed to {0}"), RateLabel), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Rate]() { URewindDebuggerSettings::Get().PlaybackRate = Rate; } ), FCanExecuteAction(), FIsActionChecked::CreateLambda([Rate]() { return FMath::IsNearlyEqual(URewindDebuggerSettings::Get().PlaybackRate, Rate); } ) ), EUserInterfaceActionType::RadioButton ) )
1777   Вызывает OptionsSection.AddEntry( FToolMenuEntry::InitWidget( "ManuallySetPlayRate", SNew(SNumericEntryBox<float>) .Value_Lambda([]() { return URewindDebuggerSettings::Get().PlaybackRate; }) .OnValueChanged_Lambda([](float Value) { URewindDebuggerSettings::Get().PlaybackRate = Value; }), FText::GetEmpty(), true, false, true ) )
1795 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, Context)
```

<a id="sym-63869"></a>

## FRewindDebugger::RegisterToolBar::__anon6d04fb731b02::__anon6d04fb731c02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1760 · function

```
FRewindDebugger::RegisterToolBar::__anon6d04fb731b02::__anon6d04fb731c02()
```

Лямбда AST · строки 1760–1762

```
1759 Захват лямбды — [Rate]
1761 Записывает в URewindDebuggerSettings::Get().PlaybackRate значение Rate
```

<a id="sym-63870"></a>

## FRewindDebugger::RegisterToolBar::__anon6d04fb731b02::__anon6d04fb731d02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1766 · function

```
FRewindDebugger::RegisterToolBar::__anon6d04fb731b02::__anon6d04fb731d02()
```

Лямбда AST · строки 1766–1768

```
1765 Захват лямбды — [Rate]
1767 Возвращает FMath::IsNearlyEqual(URewindDebuggerSettings::Get().PlaybackRate, Rate)
```

<a id="sym-63871"></a>

## FRewindDebugger::RegisterToolBar::__anon6d04fb731b02::__anon6d04fb731e02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1782 · function

```
FRewindDebugger::RegisterToolBar::__anon6d04fb731b02::__anon6d04fb731e02()
```

Лямбда AST · строки 1782–1784

```
1781 Захват лямбды — []
1783 Возвращает URewindDebuggerSettings::Get().PlaybackRate
```

<a id="sym-63872"></a>

## FRewindDebugger::RegisterToolBar::__anon6d04fb731b02::__anon6d04fb731f02

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1786 · function

```
FRewindDebugger::RegisterToolBar::__anon6d04fb731b02::__anon6d04fb731f02(float Value)
```

Лямбда AST · строки 1786–1788

```
1785 Захват лямбды — []
1787 Записывает в URewindDebuggerSettings::Get().PlaybackRate значение Value
```

<a id="sym-63873"></a>

## FRewindDebugger::RegisterToolBar::__anon6d04fb732002

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1808 · function

```
FRewindDebugger::RegisterToolBar::__anon6d04fb732002()
```

Лямбда AST · строки 1808–1816

```
1807 Захват лямбды — []
1809 Объявляет — FText Override;
1810 Если (Instance()->SelectedTrack.IsValid())
1812   Записывает в Override значение Instance()->SelectedTrack->GetStepCommandTooltip(RewindDebugger::EStepMode::Forward)
1815 Возвращает Override.IsEmpty() ? FRewindDebuggerCommands::Get().NextFrame->GetDescription() : Override
```

<a id="sym-63874"></a>

## FRewindDebugger::RegisterToolBar::__anon6d04fb732102

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1846 · function

```
FRewindDebugger::RegisterToolBar::__anon6d04fb732102(FToolMenuSection& InSection)
```

Лямбда AST · строки 1846–1867

```
1845 Захват лямбды — []
1847 Объявляет — const TValueOrError<bool, FText> AuthorizationResult = IPIEAuthorizer::IsPIEAuthorized(/*bIsSimulateInEditor*/false);
1848 Если (AuthorizationResult.HasValue() && AuthorizationResult.GetValue())
1851   Объявляет — const FRewindDebuggerCommands& Commands = FRewindDebuggerCommands::Get();
1853   Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.AutoEject, FText(), TAttribute<FText>(), FSlateIcon("RewindDebuggerStyle", "RewindDebugger.AutoEject")))
1859   Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.AutoRecord, FText(), TAttribute<FText>(), FSlateIcon("RewindDebuggerStyle", "RewindDebugger.AutoRecord")))
1865   Вызывает InSection.AddSeparator(NAME_None)
```

<a id="sym-63875"></a>

## FRewindDebugger::RegisterToolBar::__anon6d04fb732202

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1879 · function

```
FRewindDebugger::RegisterToolBar::__anon6d04fb732202()
```

Лямбда AST · строки 1879–1879

```
1879 Захват лямбды — []
1879 Возвращает !Instance()->IsPIESimulating()
```

<a id="sym-63876"></a>

## FRewindDebugger::RegisterToolBar::__anon6d04fb732302

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1882 · function

```
FRewindDebugger::RegisterToolBar::__anon6d04fb732302(const FToolMenuContext& Context)
```

Лямбда AST · строки 1882–1884

```
1881 Захват лямбды — []
1883 Возвращает UToolMenus::Get()->GenerateWidget(FRewindDebuggerModule::PreviewMenuName, Context)
```

<a id="sym-63877"></a>

## FRewindDebugger::RegisterToolBar::__anon6d04fb732402

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1899 · function

```
FRewindDebugger::RegisterToolBar::__anon6d04fb732402(const FToolMenuContext& Context)
```

Лямбда AST · строки 1899–1901

```
1898 Захват лямбды — []
1900 Возвращает UToolMenus::Get()->GenerateWidget(FRewindDebuggerModule::CategoriesMenuName, Context)
```

<a id="sym-63878"></a>

## FRewindDebugger::TrackDoubleClicked

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1926 · function

```
void FRewindDebugger::TrackDoubleClicked(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> InSelectedTrack)
```

AST · строки 1926–1935

```
1928 Если (!InSelectedTrack.IsValid())
1930   Завершает вызов без значения
1933 Записывает в SelectedTrack значение InSelectedTrack
1934 Вызывает SelectedTrack->HandleDoubleClick()
```

<a id="sym-63879"></a>

## FRewindDebugger::BuildTrackContextMenu

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1937 · function

```
TSharedPtr<SWidget> FRewindDebugger::BuildTrackContextMenu() const
```

AST · строки 1937–1963

```
1939 Объявляет — URewindDebuggerTrackContextMenuContext* MenuContext = NewObject<URewindDebuggerTrackContextMenuContext>();
1940 Записывает в MenuContext->SelectedObject значение GetSelectedObject()
1941 Записывает в MenuContext->SelectedTrack значение SelectedTrack
1943 Если (SelectedTrack.IsValid())
1946   Если (const TraceServices::IAnalysisSession* Session = GetAnalysisSession())
1948     Объявляет — const IGameplayProvider* GameplayProvider = Session->ReadProvider<IGameplayProvider>("GameplayProvider");
1949     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
1951     Объявляет — const FObjectInfo& ObjectInfo = GameplayProvider->GetObjectInfo(SelectedTrack->GetAssociatedObjectId());
1952     Объявляет — uint64 ClassId = ObjectInfo.ClassId;
1953     Цикл с условием — while (ClassId != 0)
1955       Объявляет — const FClassInfo& ClassInfo = GameplayProvider->GetClassInfo(ClassId);
1956       Вызывает MenuContext->TypeHierarchy.Add(ClassInfo.Name)
1957       Записывает в ClassId значение ClassInfo.SuperId
1962 Возвращает UToolMenus::Get()->GenerateWidget(FRewindDebuggerModule::TrackContextMenuName, FToolMenuContext(MenuContext))
```

<a id="sym-63880"></a>

## FRewindDebugger::GetSelectedObject

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1965 · function

```
TSharedPtr<FDebugObjectInfo> FRewindDebugger::GetSelectedObject() const
```

AST · строки 1965–1980

```
1967 Если (SelectedTrack.IsValid())
1969   Если (!SelectedObject.IsValid())
1971     Записывает в SelectedObject значение MakeShared<FDebugObjectInfo>()
1974   Записывает в SelectedObject->Id значение SelectedTrack->GetAssociatedObjectId()
1975   Записывает в SelectedObject->ObjectName значение SelectedTrack->GetDisplayName().ToString()
1976   Возвращает SelectedObject
1979 Возвращает TSharedPtr<FDebugObjectInfo>()
```

<a id="sym-63881"></a>

## FRewindDebugger::SetObjectToDebug

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 1982 · function

```
void FRewindDebugger::SetObjectToDebug(const RewindDebugger::FObjectId ObjectId)
```

AST · строки 1982–1998

```
1984 Если (IsObjectCurrentlyDebugged(ObjectId.GetMainId()))
1986   Завершает вызов без значения
1989 Если (GetAnalysisSession() == nullptr)
1991   Вызывает UE_LOGF(LogRewindDebugger, Log, "Unable to set the object to debug since there is no active session")
1992   Завершает вызов без значения
1995 Записывает в CandidateIds значение {ObjectId}
1997 Вызывает RefreshDebugTracks()
```

<a id="sym-63882"></a>

## FRewindDebugger::GetSelectedTrack

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 2000 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> FRewindDebugger::GetSelectedTrack() const
```

AST · строки 2000–2003

```
2002 Возвращает SelectedTrack
```

<a id="sym-63883"></a>

## FRewindDebugger::SelectTrack

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 2005 · function

```
void FRewindDebugger::SelectTrack(RewindDebugger::FObjectId ObjectId)
```

AST · строки 2005–2024

```
2007 Объявляет — using namespace RewindDebugger;
2008 Перебор — for (const TSharedPtr<FRewindDebuggerTrack>& Track : DebugTracks)
2010   Если (FRewindDebuggerTrack::Visit(Track, [this, ObjectId](const TSharedPtr<FRewindDebuggerTrack>& Track) { if (Track->GetAssociatedObjectId() == ObjectId) { TrackSelectionChanged(Track); return FRewindDebuggerTrack::EVisitResult::Break; } return FRewindDebuggerTrack::EVisitResult::Continue; }) == FRewindDebuggerTrack::EVisitResult::Break)
2021     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-63884"></a>

## FRewindDebugger::SelectTrack::__anon6d04fb732502

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 2011 · function

```
FRewindDebugger::SelectTrack::__anon6d04fb732502(const TSharedPtr<FRewindDebuggerTrack>& Track)
```

Лямбда AST · строки 2011–2019

```
2010 Захват лямбды — [this, ObjectId]
2012 Если (Track->GetAssociatedObjectId() == ObjectId)
2014   Вызывает TrackSelectionChanged(Track)
2015   Возвращает FRewindDebuggerTrack::EVisitResult::Break
2018 Возвращает FRewindDebuggerTrack::EVisitResult::Continue
```

<a id="sym-63885"></a>

## FRewindDebugger::RefreshDebuggedObjects

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 2027 · function

```
void FRewindDebugger::RefreshDebuggedObjects(TArray<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>> & InTracks,TArray<TSharedPtr<FDebugObjectInfo>> & OutObjects)
```

AST · строки 2027–2040

```
2029 Объявляет — using namespace RewindDebugger;
2031 Вызывает OutObjects.SetNum(0, EAllowShrinking::No)
2032 Перебор — for (const TSharedPtr<FRewindDebuggerTrack>& Track : InTracks)
2034   Вызывает FRewindDebuggerTrack::Visit(Track, [&OutObjects](const TSharedPtr<FRewindDebuggerTrack>& Track) { OutObjects.Add(MakeShared<FDebugObjectInfo>(Track->GetAssociatedObjectId(), Track->GetDisplayName().ToString())); return FRewindDebuggerTrack::EVisitResult::Continue; })
```

<a id="sym-63886"></a>

## FRewindDebugger::RefreshDebuggedObjects::__anon6d04fb732602

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 2035 · function

```
FRewindDebugger::RefreshDebuggedObjects::__anon6d04fb732602(const TSharedPtr<FRewindDebuggerTrack>& Track)
```

Лямбда AST · строки 2035–2038

```
2034 Захват лямбды — [&OutObjects]
2036 Вызывает OutObjects.Add(MakeShared<FDebugObjectInfo>(Track->GetAssociatedObjectId(), Track->GetDisplayName().ToString()))
2037 Возвращает FRewindDebuggerTrack::EVisitResult::Continue
```

<a id="sym-63887"></a>

## FRewindDebugger::GetDebuggedObjects

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 2042 · function

```
TArray<TSharedPtr<FDebugObjectInfo>> & FRewindDebugger::GetDebuggedObjects()
```

Границы Ctags · строки 2042–2046

```
2044 Вызывает RefreshDebuggedObjects(DebugTracks, DebuggedObjects)
2045 Возвращает DebuggedObjects
```

<a id="sym-63888"></a>

## FRewindDebugger::IsObjectCurrentlyDebugged

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 2048 · function

```
bool FRewindDebugger::IsObjectCurrentlyDebugged(uint64 InObjectId) const
```

AST · строки 2048–2068

```
2050 Объявляет — using namespace RewindDebugger;
2051 Перебор — for (const TSharedPtr<FRewindDebuggerTrack>& Track : DebugTracks)
2053   Если (FRewindDebuggerTrack::Visit(Track, [InObjectId](TSharedPtr<FRewindDebuggerTrack> Track) { if (Track->GetUObjectId() == InObjectId) { return FRewindDebuggerTrack::EVisitResult::Break; } return FRewindDebuggerTrack::EVisitResult::Continue; }) == FRewindDebuggerTrack::EVisitResult::Break)
2063     Возвращает true
2067 Возвращает false
```

<a id="sym-63889"></a>

## FRewindDebugger::IsObjectCurrentlyDebugged::__anon6d04fb732702

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.cpp, строка 2054 · function

```
FRewindDebugger::IsObjectCurrentlyDebugged::__anon6d04fb732702(TSharedPtr<FRewindDebuggerTrack> Track)
```

Лямбда AST · строки 2054–2061

```
2053 Захват лямбды — [InObjectId]
2055 Если (Track->GetUObjectId() == InObjectId)
2057   Возвращает FRewindDebuggerTrack::EVisitResult::Break
2060 Возвращает FRewindDebuggerTrack::EVisitResult::Continue
```

<a id="sym-63890"></a>

## FRewindDebugger::FRewindDebugger

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 48 · prototype

```
FRewindDebugger::FRewindDebugger()
```

[Разбор связанной реализации](symbols-0064.md#sym-63753)

<a id="sym-63891"></a>

## FRewindDebugger::~FRewindDebugger

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 49 · prototype

```
FRewindDebugger::~FRewindDebugger()
```

[Разбор связанной реализации](symbols-0064.md#sym-63757)

<a id="sym-63892"></a>

## FRewindDebugger::CurrentTraceTime

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 52 · function

```
double FRewindDebugger::CurrentTraceTime() const
```

Возвращает результат TraceTime.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает TraceTime.Get()
```

<a id="sym-63893"></a>

## FRewindDebugger::GetScrubTime

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 57 · function

```
double FRewindDebugger::GetScrubTime() const
```

AST · строки 57–60

```
59 Возвращает ScrubTimeInformation.ElapsedTime
```

<a id="sym-63894"></a>

## FRewindDebugger::SetScrubTime

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 62 · function

```
void FRewindDebugger::SetScrubTime(double Time)
```

AST · строки 62–69

```
66 Объявляет — const double ClampedTime = FMath::Clamp(Time, 0.0, RecordingDuration.Get());
67 Вызывает SetCurrentScrubTime(ClampedTime, EAutoScrollChange::Disable)
68 Вызывает TrackCursorDelegate.ExecuteIfBound(/*bReverse*/false)
```

<a id="sym-63895"></a>

## FRewindDebugger::CenterViewOnTime

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 71 · function

```
void FRewindDebugger::CenterViewOnTime(double Time)
```

Передаёт управление CenterViewOnTimeDelegate.ExecuteIfBound с аргументами Time. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает CenterViewOnTimeDelegate.ExecuteIfBound(Time)
```

<a id="sym-63896"></a>

## FRewindDebugger::GetCurrentTraceRange

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 76 · function

```
const TRange<double> & FRewindDebugger::GetCurrentTraceRange() const
```

Границы Ctags · строки 76–79

```
78 Возвращает CurrentTraceRange
```

<a id="sym-63897"></a>

## FRewindDebugger::GetCurrentViewRange

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 81 · function

```
const TRange<double> & FRewindDebugger::GetCurrentViewRange() const
```

Границы Ctags · строки 81–84

```
83 Возвращает CurrentViewRange
```

<a id="sym-63898"></a>

## FRewindDebugger::GetSelectedDebugSessionInfo

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 86 · prototype

```
TSharedPtr<UE::TraceBasedDebuggers::FSessionInfo> FRewindDebugger::GetSelectedDebugSessionInfo() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63824)

<a id="sym-63899"></a>

## FRewindDebugger::GetAnalysisSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 87 · prototype

```
const TraceServices::IAnalysisSession * FRewindDebugger::GetAnalysisSession() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63825)

<a id="sym-63900"></a>

## FRewindDebugger::GetAnalysisSessionAsShared

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 88 · prototype

```
TSharedPtr<const TraceServices::IAnalysisSession> FRewindDebugger::GetAnalysisSessionAsShared() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63826)

<a id="sym-63901"></a>

## FRewindDebugger::GetRootObjectId

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 89 · prototype

```
uint64 FRewindDebugger::GetRootObjectId() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63827)

<a id="sym-63902"></a>

## FRewindDebugger::GetRootObjectPosition

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 90 · prototype

```
bool FRewindDebugger::GetRootObjectPosition(FVector & OutPosition) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63768)

<a id="sym-63903"></a>

## FRewindDebugger::SetRootObjectPosition

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 91 · prototype

```
void FRewindDebugger::SetRootObjectPosition(const TOptional<FVector> & InPosition)
```

[Разбор связанной реализации](symbols-0064.md#sym-63769)

<a id="sym-63904"></a>

## FRewindDebugger::GetWorldToVisualize

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 92 · prototype

```
UWorld * FRewindDebugger::GetWorldToVisualize() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63816)

<a id="sym-63905"></a>

## FRewindDebugger::IsRecording

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 93 · prototype

```
bool FRewindDebugger::IsRecording() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63817)

<a id="sym-63906"></a>

## FRewindDebugger::IsPIESimulating

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 94 · function

```
bool FRewindDebugger::IsPIESimulating() const
```

AST · строки 94–97

```
96 Возвращает bPIESimulating
```

<a id="sym-63907"></a>

## FRewindDebugger::IsPIEStarted

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 98 · function

```
bool FRewindDebugger::IsPIEStarted() const
```

AST · строки 98–101

```
100 Возвращает bPIEStarted
```

<a id="sym-63908"></a>

## FRewindDebugger::GetRecordingDuration

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 103 · function

```
double FRewindDebugger::GetRecordingDuration() const
```

Возвращает результат RecordingDuration.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает RecordingDuration.Get()
```

<a id="sym-63909"></a>

## FRewindDebugger::GetSelectedObject

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 108 · prototype

```
TSharedPtr<FDebugObjectInfo> FRewindDebugger::GetSelectedObject() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63880)

<a id="sym-63910"></a>

## FRewindDebugger::GetSelectedTrack

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 109 · prototype

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> FRewindDebugger::GetSelectedTrack() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63882)

<a id="sym-63911"></a>

## FRewindDebugger::SelectTrack

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 110 · prototype

```
void FRewindDebugger::SelectTrack(RewindDebugger::FObjectId ObjectId)
```

[Разбор связанной реализации](symbols-0064.md#sym-63883)

<a id="sym-63912"></a>

## FRewindDebugger::SetObjectToDebug

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 111 · prototype

```
void FRewindDebugger::SetObjectToDebug(RewindDebugger::FObjectId ObjectId)
```

[Разбор связанной реализации](symbols-0064.md#sym-63881)

<a id="sym-63913"></a>

## FRewindDebugger::GetDebuggedObjects

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 112 · prototype

```
TArray<TSharedPtr<FDebugObjectInfo>> & FRewindDebugger::GetDebuggedObjects()
```

[Разбор связанной реализации](symbols-0064.md#sym-63887)

<a id="sym-63914"></a>

## FRewindDebugger::IsObjectCurrentlyDebugged

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 113 · prototype

```
bool FRewindDebugger::IsObjectCurrentlyDebugged(uint64 ObjectId) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63888)

<a id="sym-63915"></a>

## FRewindDebugger::ShouldDisplayWorld

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 114 · function

```
bool FRewindDebugger::ShouldDisplayWorld(uint64 WorldId)
```

Результат определяет оператор == для левого операнда DisplayWorldId и правого операнда WorldId.

AST · строки 114–117

```
116 Возвращает DisplayWorldId == WorldId
```

<a id="sym-63916"></a>

## FRewindDebugger::IsAnalyzingLocalSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 120 · prototype

```
bool FRewindDebugger::IsAnalyzingLocalSession() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63818)

Комментарий исходника

```
@return Whether the debugger is currently analyzing a trace session from the current process (e.g., PIE)
```

<a id="sym-63917"></a>

## FRewindDebugger::IsAnalyzingRemoteSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 123 · prototype

```
bool FRewindDebugger::IsAnalyzingRemoteSession() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63819)

Комментарий исходника

```
@return Whether the debugger is currently analyzing a remote trace session (e.g., external process like standalone game, client, server)
```

<a id="sym-63918"></a>

## FRewindDebugger::IsAnalyzingTraceFile

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 126 · prototype

```
bool FRewindDebugger::IsAnalyzingTraceFile() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63820)

Комментарий исходника

```
@return Whether the debugger is currently analyzing a trace file
```

<a id="sym-63919"></a>

## FRewindDebugger::GetTargetObjectIds

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 128 · prototype

```
void FRewindDebugger::GetTargetObjectIds(TArray<RewindDebugger::FObjectId> & OutTargetObjectIds) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63770)

<a id="sym-63920"></a>

## FRewindDebugger::GetTracks

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 130 · function

```
TArray<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>> & FRewindDebugger::GetTracks()
```

Границы Ctags · строки 130–133

```
132 Возвращает DebugTracks
```

<a id="sym-63921"></a>

## FRewindDebugger::Initialize

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 136 · prototype

```
void FRewindDebugger::Initialize()
```

[Разбор связанной реализации](symbols-0064.md#sym-63758)

Комментарий исходника

```
create singleton instance
```

<a id="sym-63922"></a>

## FRewindDebugger::Shutdown

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 139 · prototype

```
void FRewindDebugger::Shutdown()
```

[Разбор связанной реализации](symbols-0064.md#sym-63759)

Комментарий исходника

```
destroy singleton instance
```

<a id="sym-63923"></a>

## FRewindDebugger::Instance

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 142 · function

```
FRewindDebugger * FRewindDebugger::Instance()
```

AST · строки 142–145

```
144 Возвращает static_cast<FRewindDebugger*>(InternalInstance)
```

<a id="sym-63924"></a>

## FRewindDebugger::CanStartRecording

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 147 · prototype

```
bool FRewindDebugger::CanStartRecording() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63774)

<a id="sym-63925"></a>

## FRewindDebugger::StartRecording

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 150 · prototype

```
void FRewindDebugger::StartRecording() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63775)

Комментарий исходника

```
Starts a new recording for the local session
```

<a id="sym-63926"></a>

## FRewindDebugger::StartRecordingLocalSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 152 · prototype

```
void FRewindDebugger::StartRecordingLocalSession() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63777)

<a id="sym-63927"></a>

## FRewindDebugger::CanStartRecordingLocalSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 153 · prototype

```
bool FRewindDebugger::CanStartRecordingLocalSession() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63776)

<a id="sym-63928"></a>

## FRewindDebugger::IsRecordingLocalSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 154 · prototype

```
bool FRewindDebugger::IsRecordingLocalSession() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63784)

<a id="sym-63929"></a>

## FRewindDebugger::OnClearRecording

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 156 · prototype

```
void FRewindDebugger::OnClearRecording()
```

[Разбор связанной реализации](symbols-0064.md#sym-63793)

<a id="sym-63930"></a>

## FRewindDebugger::CanOpenTrace

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 158 · prototype

```
bool FRewindDebugger::CanOpenTrace() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63786)

<a id="sym-63931"></a>

## FRewindDebugger::OpenTrace

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 159 · prototype

```
void FRewindDebugger::OpenTrace(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0064.md#sym-63787)

<a id="sym-63932"></a>

## FRewindDebugger::OpenTrace

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 160 · prototype

```
void FRewindDebugger::OpenTrace()
```

[Разбор связанной реализации](symbols-0064.md#sym-63788)

<a id="sym-63933"></a>

## FRewindDebugger::CanClearAnalysis

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 163 · prototype

```
bool FRewindDebugger::CanClearAnalysis() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63789)

Комментарий исходника

```
@return Whether there is an active analysis session to close and/or tracks data to clear
```

<a id="sym-63934"></a>

## FRewindDebugger::ClearAnalysis

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 166 · prototype

```
void FRewindDebugger::ClearAnalysis()
```

[Разбор связанной реализации](symbols-0064.md#sym-63790)

Комментарий исходника

```
Closes the currently selected analysis session and clears debugger and tracks data
```

<a id="sym-63935"></a>

## FRewindDebugger::ClearTrackData

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 169 · prototype

```
void FRewindDebugger::ClearTrackData()
```

[Разбор связанной реализации](symbols-0064.md#sym-63791)

Комментарий исходника

```
Clears all debugger and track data associated to the current, or last, analysis session
```

<a id="sym-63936"></a>

## FRewindDebugger::ToggleAutoScroll

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 171 · prototype

```
void FRewindDebugger::ToggleAutoScroll()
```

[Разбор связанной реализации](symbols-0064.md#sym-63794)

<a id="sym-63937"></a>

## FRewindDebugger::CanEnableAutoScroll

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 172 · prototype

```
bool FRewindDebugger::CanEnableAutoScroll() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63795)

<a id="sym-63938"></a>

## FRewindDebugger::IsAutoScrollEnabled

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 173 · prototype

```
bool FRewindDebugger::IsAutoScrollEnabled() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63796)

<a id="sym-63939"></a>

## FRewindDebugger::ShouldAutoRecordOnPIE

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 175 · prototype

```
bool FRewindDebugger::ShouldAutoRecordOnPIE() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63797)

<a id="sym-63940"></a>

## FRewindDebugger::SetShouldAutoRecordOnPIE

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 176 · prototype

```
void FRewindDebugger::SetShouldAutoRecordOnPIE(bool InValue)
```

[Разбор связанной реализации](symbols-0064.md#sym-63798)

<a id="sym-63941"></a>

## FRewindDebugger::ShouldAutoEject

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 178 · prototype

```
bool FRewindDebugger::ShouldAutoEject() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63799)

<a id="sym-63942"></a>

## FRewindDebugger::SetShouldAutoEject

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 179 · prototype

```
void FRewindDebugger::SetShouldAutoEject(bool InValue)
```

[Разбор связанной реализации](symbols-0064.md#sym-63800)

<a id="sym-63943"></a>

## FRewindDebugger::StopRecordingLocalSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 181 · prototype

```
void FRewindDebugger::StopRecordingLocalSession() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63783)

<a id="sym-63944"></a>

## FRewindDebugger::CanStopRecordingLocalSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 182 · function

```
bool FRewindDebugger::CanStopRecordingLocalSession() const
```

Возвращает результат IsRecordingLocalSession без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает IsRecordingLocalSession()
```

<a id="sym-63945"></a>

## FRewindDebugger::CanPause

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 189 · prototype

```
bool FRewindDebugger::CanPause() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63802)

<a id="sym-63946"></a>

## FRewindDebugger::Pause

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 190 · prototype

```
void FRewindDebugger::Pause()
```

[Разбор связанной реализации](symbols-0064.md#sym-63803)

<a id="sym-63947"></a>

## FRewindDebugger::CanPlay

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 192 · prototype

```
bool FRewindDebugger::CanPlay() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63805)

<a id="sym-63948"></a>

## FRewindDebugger::Play

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 193 · prototype

```
void FRewindDebugger::Play()
```

[Разбор связанной реализации](symbols-0064.md#sym-63806)

<a id="sym-63949"></a>

## FRewindDebugger::IsPlaying

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 194 · prototype

```
bool FRewindDebugger::IsPlaying() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63804)

<a id="sym-63950"></a>

## FRewindDebugger::CanPlayReverse

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 196 · prototype

```
bool FRewindDebugger::CanPlayReverse() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63807)

<a id="sym-63951"></a>

## FRewindDebugger::PlayReverse

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 197 · prototype

```
void FRewindDebugger::PlayReverse()
```

[Разбор связанной реализации](symbols-0064.md#sym-63808)

<a id="sym-63952"></a>

## FRewindDebugger::ScrubToStart

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 199 · prototype

```
void FRewindDebugger::ScrubToStart()
```

[Разбор связанной реализации](symbols-0064.md#sym-63810)

<a id="sym-63953"></a>

## FRewindDebugger::ScrubToEnd

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 200 · prototype

```
void FRewindDebugger::ScrubToEnd()
```

[Разбор связанной реализации](symbols-0064.md#sym-63811)

<a id="sym-63954"></a>

## FRewindDebugger::Step

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 201 · prototype

```
void FRewindDebugger::Step(int32 InNumberOfFrames)
```

[Разбор связанной реализации](symbols-0064.md#sym-63812)

<a id="sym-63955"></a>

## FRewindDebugger::StepForward

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 202 · prototype

```
void FRewindDebugger::StepForward()
```

[Разбор связанной реализации](symbols-0064.md#sym-63813)

<a id="sym-63956"></a>

## FRewindDebugger::StepBackward

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 203 · prototype

```
void FRewindDebugger::StepBackward()
```

[Разбор связанной реализации](symbols-0064.md#sym-63814)

<a id="sym-63957"></a>

## FRewindDebugger::CanScrub

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 205 · prototype

```
bool FRewindDebugger::CanScrub() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63809)

<a id="sym-63958"></a>

## FRewindDebugger::ScrubToTime

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 206 · prototype

```
void FRewindDebugger::ScrubToTime(double ScrubTime,bool bIsScrubbing)
```

[Разбор связанной реализации](symbols-0064.md#sym-63815)

<a id="sym-63959"></a>

## FRewindDebugger::Tick

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 209 · prototype

```
void FRewindDebugger::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0064.md#sym-63844)

Комментарий исходника

```
Tick function: While recording, update recording duration.  While paused, and we have recorded data, update skinned mesh poses for the current frame, and handle playback.
```

<a id="sym-63960"></a>

## FRewindDebugger::RefreshDebugTracks

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 212 · prototype

```
void FRewindDebugger::RefreshDebugTracks()
```

[Разбор связанной реализации](symbols-0064.md#sym-63772)

Комментарий исходника

```
update the list of tracks for the currently selected debug target
```

<a id="sym-63961"></a>

## FRewindDebugger::SetCurrentViewRange

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 214 · prototype

```
void FRewindDebugger::SetCurrentViewRange(const TRange<double> & Range)
```

[Разбор связанной реализации](symbols-0064.md#sym-63821)

<a id="sym-63962"></a>

## FRewindDebugger::DECLARE_DELEGATE

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 216 · prototype

```
FRewindDebugger::DECLARE_DELEGATE(FOnTrackListChanged)
```

Явное объявление · строки 216–216

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTrackListChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-63963"></a>

## FRewindDebugger::TrackDoubleClicked

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 219 · prototype

```
void FRewindDebugger::TrackDoubleClicked(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> InSelectedTrack)
```

[Разбор связанной реализации](symbols-0064.md#sym-63878)

<a id="sym-63964"></a>

## FRewindDebugger::TrackSelectionChanged

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 220 · prototype

```
void FRewindDebugger::TrackSelectionChanged(TSharedPtr<RewindDebugger::FRewindDebuggerTrack> InSelectedTrack)
```

[Разбор связанной реализации](symbols-0064.md#sym-63851)

<a id="sym-63965"></a>

## FRewindDebugger::ClearTrackSelection

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 221 · prototype

```
void FRewindDebugger::ClearTrackSelection()
```

[Разбор связанной реализации](symbols-0064.md#sym-63850)

<a id="sym-63966"></a>

## FRewindDebugger::BuildTrackContextMenu

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 223 · prototype

```
TSharedPtr<SWidget> FRewindDebugger::BuildTrackContextMenu() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63879)

<a id="sym-63967"></a>

## FRewindDebugger::UpdateDetailsPanel

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 225 · prototype

```
void FRewindDebugger::UpdateDetailsPanel(TSharedRef<SDockTab> DetailsTab)
```

[Разбор связанной реализации](symbols-0064.md#sym-63852)

<a id="sym-63968"></a>

## FRewindDebugger::RegisterTrackContextMenu

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 226 · prototype

```
void FRewindDebugger::RegisterTrackContextMenu()
```

[Разбор связанной реализации](symbols-0064.md#sym-63853)

<a id="sym-63969"></a>

## FRewindDebugger::MakeOtherWorldsMenu

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 227 · prototype

```
void FRewindDebugger::MakeOtherWorldsMenu(class UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0064.md#sym-63855)

<a id="sym-63970"></a>

## FRewindDebugger::SetDisplayWorld

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 228 · prototype

```
void FRewindDebugger::SetDisplayWorld(uint64 WorldId)
```

[Разбор связанной реализации](symbols-0064.md#sym-63859)

<a id="sym-63971"></a>

## FRewindDebugger::MakeWorldsMenu

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 229 · prototype

```
void FRewindDebugger::MakeWorldsMenu(class UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0064.md#sym-63861)

<a id="sym-63972"></a>

## FRewindDebugger::RegisterPreviewMenu

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 230 · prototype

```
void FRewindDebugger::RegisterPreviewMenu()
```

[Разбор связанной реализации](symbols-0064.md#sym-63865)

<a id="sym-63973"></a>

## FRewindDebugger::RegisterToolBar

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 231 · prototype

```
void FRewindDebugger::RegisterToolBar()
```

[Разбор связанной реализации](symbols-0064.md#sym-63866)

<a id="sym-63974"></a>

## FRewindDebugger::DECLARE_DELEGATE_OneParam

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 233 · prototype

```
FRewindDebugger::DECLARE_DELEGATE_OneParam(FOnTrackCursor,bool)
```

Явное объявление · строки 233–233

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTrackCursor,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-63975"></a>

## FRewindDebugger::DECLARE_DELEGATE_OneParam

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 236 · function

```
FRewindDebugger::DECLARE_DELEGATE_OneParam(FOnCenterViewOnTime,double)
```

Выполняет присваивание CenterViewOnTimeDelegate из InCenterViewOnTimeDelegate. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 236–240

```
239 Записывает в CenterViewOnTimeDelegate значение InCenterViewOnTimeDelegate
```

<a id="sym-63976"></a>

## FRewindDebugger::GetTraceTimeProperty

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 245 · function

```
TBindableProperty<double> * FRewindDebugger::GetTraceTimeProperty()
```

Применяет унарный оператор & к TraceTime и возвращает результат.

AST · строки 245–248

```
247 Возвращает &TraceTime
```

<a id="sym-63977"></a>

## FRewindDebugger::GetRecordingDurationProperty

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 250 · function

```
TBindableProperty<double> * FRewindDebugger::GetRecordingDurationProperty()
```

Применяет унарный оператор & к RecordingDuration и возвращает результат.

AST · строки 250–253

```
252 Возвращает &RecordingDuration
```

<a id="sym-63978"></a>

## FRewindDebugger::GetRootObjectNameProperty

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 255 · function

```
TBindableProperty<FString,BindingType_Out> * FRewindDebugger::GetRootObjectNameProperty()
```

Применяет унарный оператор & к RootObjectName и возвращает результат.

AST · строки 255–258

```
257 Возвращает &RootObjectName
```

<a id="sym-63979"></a>

## FRewindDebugger::GetDebugTargetActorProperty

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 261 · function

```
TBindableProperty<FString,BindingType_Out> * FRewindDebugger::GetDebugTargetActorProperty()
```

Возвращает результат GetRootObjectNameProperty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает GetRootObjectNameProperty()
```

<a id="sym-63980"></a>

## FRewindDebugger::OpenDetailsPanel

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 266 · prototype

```
void FRewindDebugger::OpenDetailsPanel()
```

[Разбор связанной реализации](symbols-0064.md#sym-63849)

<a id="sym-63981"></a>

## FRewindDebugger::SetIsDetailsPanelOpen

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 267 · function

```
void FRewindDebugger::SetIsDetailsPanelOpen(bool bIsOpen)
```

Выполняет присваивание bIsDetailsPanelOpen из bIsOpen. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 267–270

```
269 Записывает в bIsDetailsPanelOpen значение bIsOpen
```

<a id="sym-63982"></a>

## FRewindDebugger::FindTypedOuterInfo

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 272 · prototype

```
const FObjectInfo * FRewindDebugger::FindTypedOuterInfo(TNotNull<const UStruct * > InType,TNotNull<const IGameplayProvider * > InGameplayProvider,uint64 InObjectId) const
```

[Разбор связанной реализации](symbols-0064.md#sym-63828)

<a id="sym-63983"></a>

## FRewindDebugger::GetTrackTypes

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 274 · function

```
TArrayView<RewindDebugger::FRewindDebuggerTrackType> FRewindDebugger::GetTrackTypes()
```

AST · строки 274–277

```
276 Возвращает TrackTypes
```

<a id="sym-63984"></a>

## FRewindDebugger::ConnectToLiveSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 281 · prototype

```
bool FRewindDebugger::ConnectToLiveSession(uint32 SessionID,FStringView InSessionAddress)
```

[Разбор связанной реализации](symbols-0064.md#sym-63829)

<a id="sym-63985"></a>

## FRewindDebugger::ConnectToLiveSession_Direct

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 282 · prototype

```
bool FRewindDebugger::ConnectToLiveSession_Direct(const FGuid & InRemoteSessionID)
```

[Разбор связанной реализации](symbols-0064.md#sym-63830)

<a id="sym-63986"></a>

## FRewindDebugger::ConnectToLiveSession_Relay

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 283 · prototype

```
bool FRewindDebugger::ConnectToLiveSession_Relay(const FGuid & InRemoteSessionID)
```

[Разбор связанной реализации](symbols-0064.md#sym-63831)

<a id="sym-63987"></a>

## FRewindDebugger::ClearAnalysisSessionLinkedToRemoteSessionID

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 290 · prototype

```
void FRewindDebugger::ClearAnalysisSessionLinkedToRemoteSessionID(const FGuid & InRemoteSessionID)
```

[Разбор связанной реализации](symbols-0064.md#sym-63836)

Комментарий исходника

```
Finds the trace session analysis linked to the provided remote session ID,
then calls ClearAnalysisSession.
@see ClearAnalysisSession
```

<a id="sym-63988"></a>

## FRewindDebugger::GetCurrentSessionDescriptor

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 292 · function

```
const UE::TraceBasedDebuggers::FTraceSessionDescriptor & FRewindDebugger::GetCurrentSessionDescriptor() const
```

Границы Ctags · строки 292–295

```
294 Возвращает SelectedDescriptor
```

<a id="sym-63989"></a>

## FRewindDebugger::SetSelectedAnalysisSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 299 · prototype

```
void FRewindDebugger::SetSelectedAnalysisSession(const UE::TraceBasedDebuggers::FTraceSessionDescriptor & InSessionDescriptor)
```

[Разбор связанной реализации](symbols-0064.md#sym-63832)

Комментарий исходника

```
Sets the analysis session as the one used by the debugger
```

<a id="sym-63990"></a>

## FRewindDebugger::OpenAnalysisSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 306 · prototype

```
void FRewindDebugger::OpenAnalysisSession(const UE::TraceBasedDebuggers::FTraceSessionDescriptor & InSessionDescriptor)
```

[Разбор связанной реализации](symbols-0064.md#sym-63833)

Комментарий исходника

```
Adds the provided session descriptor to the list of active analysis sessions,
sets the selected analysis session that the debugger will represent and notifies extensions.
@see SetSelectedAnalysisSession
```

<a id="sym-63991"></a>

## FRewindDebugger::StopAnalysisSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 316 · prototype

```
void FRewindDebugger::StopAnalysisSession(const UE::TraceBasedDebuggers::FTraceSessionDescriptor & InSessionDescriptor)
```

[Разбор связанной реализации](symbols-0064.md#sym-63838)

Комментарий исходника

```
Stops the trace analysis session associated to the remote session specified in the
provided session descriptor and notifies the extensions.
@note Unlike ClearAnalysisSession this method will keep the session available by not removing it
from the Trace Sessions Manager.
The current session selection is not affected.
@see ClearAnalysisSession
```

<a id="sym-63992"></a>

## FRewindDebugger::ClearAnalysisSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 327 · prototype

```
void FRewindDebugger::ClearAnalysisSession(const UE::TraceBasedDebuggers::FTraceSessionDescriptor & InSessionDescriptor)
```

[Разбор связанной реализации](symbols-0064.md#sym-63840)

Комментарий исходника

```
Closes the trace analysis session (i.e., stop and remove from the Trace Sessions Manager)
associated to the remote session specified in the provided session descriptor,
notifies the extensions and removes the session from the active sessions.
Clears the current selected session, if applicable.
@note Consider using StopAnalysisSession if the session information still need to be accessed after stopping the analysis.
@see StopAnalysisSession
@see SetSelectedAnalysisSession
```

<a id="sym-63993"></a>

## FRewindDebugger::HandleRecordingStarted

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 329 · prototype

```
void FRewindDebugger::HandleRecordingStarted(const TSharedPtr<UE::TraceBasedDebuggers::FSessionInfo> & InSessionInfo)
```

[Разбор связанной реализации](symbols-0064.md#sym-63778)

<a id="sym-63994"></a>

## FRewindDebugger::HandleRecordingStopped

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 330 · prototype

```
void FRewindDebugger::HandleRecordingStopped(const TSharedPtr<UE::TraceBasedDebuggers::FSessionInfo> & InSessionInfo)
```

[Разбор связанной реализации](symbols-0064.md#sym-63779)

<a id="sym-63995"></a>

## FRewindDebugger::HandleSessionSelected

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 331 · prototype

```
void FRewindDebugger::HandleSessionSelected(const TSharedPtr<UE::TraceBasedDebuggers::FSessionInfo> & InSessionInfo)
```

[Разбор связанной реализации](symbols-0064.md#sym-63781)

<a id="sym-63996"></a>

## FRewindDebugger::ClearActiveAnalysisSession

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 336 · prototype

```
void FRewindDebugger::ClearActiveAnalysisSession()
```

[Разбор связанной реализации](symbols-0064.md#sym-63843)

<a id="sym-63997"></a>

## FRewindDebugger::StopLocalRecording

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 339 · prototype

```
void FRewindDebugger::StopLocalRecording() const
```

[Разбор связанной реализации](symbols-0064.md#sym-63785)

<a id="sym-63998"></a>

## FRewindDebugger::RefreshDebuggedObjects

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 342 · prototype

```
void FRewindDebugger::RefreshDebuggedObjects(TArray<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>> & InTracks,TArray<TSharedPtr<FDebugObjectInfo>> & OutObjects)
```

[Разбор связанной реализации](symbols-0064.md#sym-63885)

<a id="sym-63999"></a>

## FRewindDebugger::OnTrackListChanged

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 344 · prototype

```
void FRewindDebugger::OnTrackListChanged()
```

[Разбор связанной реализации](symbols-0064.md#sym-63847)

<a id="sym-64000"></a>

## FRewindDebugger::OnPIEStarted

Plugins/Animation/GameplayInsights/Source/RewindDebugger/Private/RewindDebugger.h, строка 346 · prototype

```
void FRewindDebugger::OnPIEStarted(bool bSimulating)
```

[Разбор связанной реализации](symbols-0064.md#sym-63762)


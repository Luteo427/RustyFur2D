# Записи 568001–569000

[По модулям](README.md) · [Предыдущий том](symbols-0568.md) · [Следующий том](symbols-0570.md)

<a id="sym-568001"></a>

## FPCGDeltaBase::ComputeKey

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverride.cpp, строка 124 · function

```
FPCGDeltaKey FPCGDeltaBase::ComputeKey(const FPCGDeltaSettings & DeltaSettings,const FTransform & InTransform,const FBox & InWorldBounds)
```

AST · строки 124–138

```
126 Объявляет — using namespace PCG::DataOverride::Keys;
127 Выбор ветви — switch (DeltaSettings.KeyTarget)
129   Ветка EPCGSpatialKeyTarget::Position
130     Возвращает FPCGLocationDeltaKey(InTransform.GetLocation(), DeltaSettings.SpatialTolerance)
131   Ветка EPCGSpatialKeyTarget::AABB
132     Возвращает FPCGAABBDeltaKey(InWorldBounds, DeltaSettings.SpatialTolerance)
133   Ветка EPCGSpatialKeyTarget::Transform
134     Возвращает FPCGTransformDeltaKey(InTransform, DeltaSettings.SpatialTolerance)
135   Ветка default
136     Возвращает {}
```

<a id="sym-568002"></a>

## PCG::DataOverride::Helpers::ComputeDataHash

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideHelpers.cpp, строка 23 · function

```
FXxHash64 PCG::DataOverride::Helpers::ComputeDataHash(const FPCGStack & InStack)
```

AST · строки 23–50

```
25 Объявляет — FXxHash64Builder HashBuilder;
27 Перебор — for (const FPCGStackFrame& Frame : InStack.GetStackFrames())
29   Если (Frame.IsLoopIndexFrame())
31     Объявляет — const int32 LoopIndex = Frame.LoopIndex;
32     Вызывает HashBuilder.Update(&LoopIndex, sizeof(LoopIndex))
34   Иначе
37     Объявляет — const UObject* FrameObject = Frame.GetObject_NoGuard();
38     Если (!FrameObject || FrameObject->Implements<UPCGGraphExecutionSource>())
40       Переходит к следующей итерации — continue;
43     Объявляет — const FString Path = Frame.Object.ToString();
44     Вызывает HashBuilder.Update(*Path, Path.Len() * sizeof(TCHAR))
48 Объявляет — const FXxHash64 Result = HashBuilder.Finalize();
49 Возвращает Result
```

<a id="sym-568003"></a>

## PCG::DataOverride::Helpers::ComputeNodeOverrideKey

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideHelpers.cpp, строка 52 · function

```
FXxHash64 PCG::DataOverride::Helpers::ComputeNodeOverrideKey(const FPCGStack & InExecutionStack,const UPCGNode * InNode)
```

AST · строки 52–57

```
54 Объявляет — FPCGStack NodeStack = InExecutionStack;
55 Вызывает NodeStack.PushFrame(InNode)
56 Возвращает ComputeDataHash(NodeStack)
```

<a id="sym-568004"></a>

## PCG::DataOverride::Helpers::ComputePinOverrideKey

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideHelpers.cpp, строка 59 · function

```
FXxHash64 PCG::DataOverride::Helpers::ComputePinOverrideKey(const FPCGStack & InExecutionStack,const UPCGNode * InNode,const FName PinLabel)
```

AST · строки 59–62

```
61 Возвращает ComputePinOverrideKey(ComputeNodeOverrideKey(InExecutionStack, InNode), PinLabel)
```

<a id="sym-568005"></a>

## PCG::DataOverride::Helpers::ComputePinOverrideKey

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideHelpers.cpp, строка 64 · function

```
FXxHash64 PCG::DataOverride::Helpers::ComputePinOverrideKey(const FXxHash64 NodeKey,const FName PinLabel)
```

AST · строки 64–78

```
66 Если (PinLabel == NAME_None)
68   Возвращает NodeKey
71 Объявляет — FXxHash64Builder HashBuilder;
72 Вызывает HashBuilder.Update(&NodeKey.Hash, sizeof(NodeKey.Hash))
74 Объявляет — const FString PinString = PinLabel.ToString();
75 Вызывает HashBuilder.Update(*PinString, PinString.Len() * sizeof(TCHAR))
77 Возвращает HashBuilder.Finalize()
```

<a id="sym-568006"></a>

## PCG::DataOverride::Helpers::GetOverridePins

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideHelpers.cpp, строка 80 · function

```
const TArray<TObjectPtr<UPCGPin>> * PCG::DataOverride::Helpers::GetOverridePins(const UPCGNode * InNode)
```

AST · строки 80–92

```
82 Вызывает check(InNode)
83 Объявляет — const UPCGSettings* Settings = InNode->GetSettings();
84 Объявляет — const FPCGElementPtr Element = Settings ? Settings->GetElement() : nullptr;
85 Если (!Element)
87   Возвращает nullptr
90 Объявляет — const bool bUsesInputPins = Element->GetDataOverridePhase() == EPCGDataOverridePhase::PrepareData;
91 Возвращает bUsesInputPins ? &InNode->GetInputPins() : &InNode->GetOutputPins()
```

<a id="sym-568007"></a>

## PCG::DataOverride::Helpers::CollectNodeStorageKeys

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideHelpers.cpp, строка 95 · function

```
TArray<FPCGSourceDataStorageKey> PCG::DataOverride::Helpers::CollectNodeStorageKeys(const UPCGNode * InNode,const IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 95–135

```
97 Объявляет — TArray<FPCGSourceDataStorageKey> Keys;
98 Если (!InNode || !InExecutionSource)
100   Возвращает Keys
103 Объявляет — const TArray<TObjectPtr<UPCGPin>>* OverridePins = GetOverridePins(InNode);
104 Если (!OverridePins)
106   Возвращает Keys
109 Объявляет — const FPCGGraphExecutionInspection& Inspection = InExecutionSource->GetExecutionState().GetInspection();
111 Объявляет — const TSet<FPCGGraphExecutionInspection::FNodeExecutedNotificationData> StackSet = Inspection.GetExecutedNodeStacks(InNode);
112 Если (StackSet.IsEmpty())
114   Возвращает Keys
117 Перебор — for (const FPCGGraphExecutionInspection::FNodeExecutedNotificationData& StackData : StackSet)
119   Объявляет — const FXxHash64 NodeKey = ComputeNodeOverrideKey(StackData.Stack, InNode);
121   Перебор — for (const UPCGPin* Pin : *OverridePins)
123     Если (!Pin)
125       Переходит к следующей итерации — continue;
128     Вызывает Keys.Emplace(Constants::DefaultOverrideLabel, ComputePinOverrideKey(NodeKey, Pin->Properties.Label).Hash)
131   Вызывает Keys.Emplace(Constants::DefaultOverrideLabel, NodeKey.Hash)
134 Возвращает Keys
```

<a id="sym-568008"></a>

## PCG::DataOverride::Helpers::GetSourceDataContainer

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideHelpers.cpp, строка 138 · function

```
const FPCGSourceDataContainer * PCG::DataOverride::Helpers::GetSourceDataContainer(const IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 138–141

```
140 Возвращает InExecutionSource ? InExecutionSource->GetExecutionState().GetSourceDataContainer() : nullptr
```

<a id="sym-568009"></a>

## PCG::DataOverride::Helpers::GetMutableSourceDataContainer

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideHelpers.cpp, строка 143 · function

```
FPCGSourceDataContainer * PCG::DataOverride::Helpers::GetMutableSourceDataContainer(IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 143–146

```
145 Возвращает InExecutionSource ? InExecutionSource->GetExecutionState().GetSourceDataContainer() : nullptr
```

<a id="sym-568010"></a>

## PCG::DataOverride::Helpers::RefreshExecutionSource

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideHelpers.cpp, строка 148 · function

```
void PCG::DataOverride::Helpers::RefreshExecutionSource(IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 148–169

```
150 Если (!InExecutionSource)
152   Завершает вызов без значения
155 Объявляет — IPCGGraphExecutionState& State = InExecutionSource->GetExecutionState();
156 Если (State.IsManagedByRuntimeGenSystem())
158   Если (UPCGSubsystem* Subsystem = State.GetWorld() ? State.GetWorld()->GetSubsystem<UPCGSubsystem>() : nullptr)
160     Вызывает Subsystem->RefreshRuntimeGenExecutionSource(InExecutionSource)
163 Иначе
165   Объявляет — IPCGGraphExecutionState::FGenerateParams Params;
166   Записывает в Params.bEvenIfAlreadyGenerated значение true
167   Вызывает State.Generate(Params)
```

<a id="sym-568011"></a>

## PCG::DataOverride::Keys::ComputePositionHash

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideHelpers.cpp, строка 174 · function

```
FXxHash64 PCG::DataOverride::Keys::ComputePositionHash(const FVector & InLocation,const double Tolerance)
```

AST · строки 174–190

```
178 Если (FMath::IsNearlyZero(FMath::Max(Tolerance, 0.0)))
180   Возвращает FXxHash64::HashBuffer(&InLocation, sizeof(InLocation))
184 Объявляет — const int64 GridX = FMath::RoundToInt(InLocation.X / Tolerance);
185 Объявляет — const int64 GridY = FMath::RoundToInt(InLocation.Y / Tolerance);
186 Объявляет — const int64 GridZ = FMath::RoundToInt(InLocation.Z / Tolerance);
188 Объявляет — const int64 Grid[] = {GridX, GridY, GridZ};
189 Возвращает FXxHash64::HashBuffer(&Grid, sizeof(Grid))
```

<a id="sym-568012"></a>

## PCG::DataOverride::Keys::ComputeTransformHash

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideHelpers.cpp, строка 192 · function

```
FXxHash64 PCG::DataOverride::Keys::ComputeTransformHash(const FTransform & InTransform,const double Tolerance)
```

AST · строки 192–228

```
194 Если (FMath::IsNearlyZero(FMath::Max(Tolerance, 0.0)))
199   Объявляет — const FQuat Rotation = InTransform.GetRotation();
200   Объявляет — const FVector Translation = InTransform.GetTranslation();
201   Объявляет — const FVector Scale = InTransform.GetScale3D();
203   Объявляет — FXxHash64Builder HashBuilder;
204   Вызывает HashBuilder.Update(&Rotation, sizeof(Rotation))
205   Вызывает HashBuilder.Update(&Translation, sizeof(Translation))
206   Вызывает HashBuilder.Update(&Scale, sizeof(Scale))
208   Возвращает HashBuilder.Finalize()
211 Объявляет — const FVector Location = InTransform.GetLocation();
212 Объявляет — const int64 GridX = FMath::RoundToInt(Location.X / Tolerance);
213 Объявляет — const int64 GridY = FMath::RoundToInt(Location.Y / Tolerance);
214 Объявляет — const int64 GridZ = FMath::RoundToInt(Location.Z / Tolerance);
216 Объявляет — FXxHash64Builder HashBuilder;
217 Объявляет — const int64 Grid[] = {GridX, GridY, GridZ};
218 Вызывает HashBuilder.Update(Grid, sizeof(Grid))
222 Объявляет — const FQuat Rotation = InTransform.GetRotation();
223 Вызывает HashBuilder.Update(&Rotation, sizeof(Rotation))
224 Объявляет — const FVector Scale = InTransform.GetScale3D();
225 Вызывает HashBuilder.Update(&Scale, sizeof(Scale))
227 Возвращает HashBuilder.Finalize()
```

<a id="sym-568013"></a>

## PCG::DataOverride::Keys::ComputeAABBHash

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideHelpers.cpp, строка 230 · function

```
FXxHash64 PCG::DataOverride::Keys::ComputeAABBHash(const FBox & InBounds,const double Tolerance)
```

AST · строки 230–248

```
233 Если (FMath::IsNearlyZero(FMath::Max(Tolerance, 0.0)))
235   Возвращает FXxHash64::HashBuffer(&InBounds, sizeof(InBounds))
238 Объявляет — const int64 Grid[] = { FMath::RoundToInt(InBounds.Min.X / Tolerance), FMath::RoundToInt(InBounds.Min.Y / Tolerance), FMath::RoundToInt(InBounds.Min.Z / Tolerance), FMath::RoundToInt(InBounds.Max.X / Tolerance), FMath::RoundToInt(InBounds.Max.Y / Tolerance), FMath::RoundToInt(InBounds.Max.Z / Tolerance) };
247 Возвращает FXxHash64::HashBuffer(&Grid, sizeof(Grid))
```

<a id="sym-568014"></a>

## PCG::DataOverride::Keys::ComputeCompositeHash

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideHelpers.cpp, строка 250 · function

```
FXxHash64 PCG::DataOverride::Keys::ComputeCompositeHash(const FTransform & InTransform,const double Tolerance,const bool bIncludePosition,const bool bIncludeRotation,const bool bIncludeScale)
```

AST · строки 250–291

```
253 Если (!bIncludePosition && !bIncludeRotation && !bIncludeScale)
255   Возвращает ComputeTransformHash(InTransform, Tolerance)
259 Если (bIncludePosition && bIncludeRotation && bIncludeScale)
261   Возвращает ComputeTransformHash(InTransform, Tolerance)
264 Если (bIncludePosition && !bIncludeRotation && !bIncludeScale)
266   Возвращает ComputePositionHash(InTransform.GetLocation(), Tolerance)
270 Объявляет — FXxHash64Builder HashBuilder;
272 Если (bIncludePosition)
274   Объявляет — const FXxHash64 PositionHash = ComputePositionHash(InTransform.GetLocation(), Tolerance);
275   Вызывает HashBuilder.Update(&PositionHash, sizeof(PositionHash))
278 Если (bIncludeRotation)
280   Объявляет — const FQuat Rotation = InTransform.GetRotation();
281   Вызывает HashBuilder.Update(&Rotation, sizeof(Rotation))
284 Если (bIncludeScale)
286   Объявляет — const FVector Scale = InTransform.GetScale3D();
287   Вызывает HashBuilder.Update(&Scale, sizeof(Scale))
290 Возвращает HashBuilder.Finalize()
```

<a id="sym-568015"></a>

## PCG::DataOverride::HasNodeLevelDataOverrides

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideHelpers.cpp, строка 294 · function

```
bool PCG::DataOverride::HasNodeLevelDataOverrides(FPCGContext * Context)
```

AST · строки 294–306

```
296 Объявляет — const FPCGSourceDataContainer* DataContainer = Context ? Context->GetSourceDataContainer() : nullptr;
297 Объявляет — const FPCGStack* Stack = DataContainer ? Context->GetStack() : nullptr;
298 Если (!DataContainer || !Stack || DataContainer->IsEmpty())
300   Возвращает false
303 Объявляет — const FXxHash64 NodeKey = Helpers::ComputeNodeOverrideKey(*Stack, Context->Node);
304 Объявляет — const FPCGSourceDataStorageKey NodeStorageKey(Constants::DefaultOverrideLabel, NodeKey.Hash);
305 Возвращает DataContainer->Get<FPCGDeltaCollection>(NodeStorageKey).IsValid()
```

<a id="sym-568016"></a>

## PCG::DataOverride::HasPinLevelDataOverrides

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideHelpers.cpp, строка 308 · function

```
bool PCG::DataOverride::HasPinLevelDataOverrides(FPCGContext * Context,const FPCGTaggedData & InTaggedData)
```

AST · строки 308–320

```
310 Объявляет — const FPCGSourceDataContainer* DataContainer = Context ? Context->GetSourceDataContainer() : nullptr;
311 Объявляет — const FPCGStack* Stack = DataContainer ? Context->GetStack() : nullptr;
312 Если (!DataContainer || !Stack || DataContainer->IsEmpty())
314   Возвращает false
317 Объявляет — const FXxHash64 PinKey = Helpers::ComputePinOverrideKey(*Stack, Context->Node, InTaggedData.Pin);
318 Объявляет — const FPCGSourceDataStorageKey PinStorageKey(Constants::DefaultOverrideLabel, PinKey.Hash);
319 Возвращает DataContainer->Get<FPCGDeltaCollection>(PinStorageKey).IsValid()
```

<a id="sym-568017"></a>

## PCG::DataOverride::HasAnyDataOverrides

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideHelpers.cpp, строка 322 · function

```
bool PCG::DataOverride::HasAnyDataOverrides(FPCGContext * Context,const TArrayView<const FPCGTaggedData> InTaggedData)
```

AST · строки 322–338

```
324 Если (HasNodeLevelDataOverrides(Context))
326   Возвращает true
329 Перебор — for (const FPCGTaggedData& TaggedData : InTaggedData)
331   Если (HasPinLevelDataOverrides(Context, TaggedData))
333     Возвращает true
337 Возвращает false
```

<a id="sym-568018"></a>

## PCG::DataOverride::ApplyDataOverrides

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideHelpers.cpp, строка 341 · function

```
void PCG::DataOverride::ApplyDataOverrides(FPCGContext * Context,const TArrayView<FPCGTaggedData> OutTaggedData)
```

AST · строки 341–449

```
343 Объявляет — const FPCGSourceDataContainer* DataContainer = Context ? Context->GetSourceDataContainer() : nullptr;
344 Если (!DataContainer)
346   Завершает вызов без значения
349 Объявляет — const FPCGStack* Stack = Context->GetStack();
350 Если (!Stack)
352   Завершает вызов без значения
355 Объявляет — const FXxHash64 NodeKey = Helpers::ComputeNodeOverrideKey(*Stack, Context->Node);
358 Объявляет — TMap<FPCGSourceDataStorageKey, TArray<FPCGDeltaKey>> ResolvedDeltas;
360 Перебор — for (FPCGTaggedData& TaggedData : OutTaggedData)
364   Если (UPCGData* PCGData = const_cast<UPCGData*>(Cast<UPCGData>(TaggedData.Data)))
367     Объявляет — FPCGSourceDataStorageKey StorageKey(Constants::DefaultOverrideLabel, Helpers::ComputePinOverrideKey(NodeKey, TaggedData.Pin).Hash);
370     Объявляет — FConstSharedStruct SharedStruct = DataContainer->Get<FPCGDeltaCollection>(StorageKey);
371     Объявляет — const FPCGDeltaCollection* DeltaCollection = SharedStruct.IsValid() ? SharedStruct.GetPtr<const FPCGDeltaCollection>() : nullptr;
374     Если (!DeltaCollection)
376       Записывает в StorageKey значение FPCGSourceDataStorageKey(Constants::DefaultOverrideLabel, NodeKey.Hash)
377       Записывает в SharedStruct значение DataContainer->Get<FPCGDeltaCollection>(StorageKey)
378       Записывает в DeltaCollection значение SharedStruct.IsValid() ? SharedStruct.GetPtr<const FPCGDeltaCollection>() : nullptr
381     Если (DeltaCollection && !DeltaCollection->IsEmpty())
384       Объявляет — auto MarkResolved = [&ResolvedDeltas, &StorageKey](const FPCGDeltaKey& InKey) { #if WITH_EDITOR ResolvedDeltas.FindOrAdd(StorageKey).AddUnique(InKey); #endif };
393       Вызывает DeltaCollection->ForEachDelta([DeltaCollection, PCGData, &TaggedData, &MarkResolved] (const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaStruct) { if (const FPCGDeltaBase* Delta = DeltaStruct.GetPtr<FPCGDeltaBase>()) { const PCGIndexing::FPCGIndexCollection Candidates = Delta->FilterCandidates(PCGData); if (!Candidates.IsValid()) { // Delta does not use candidate filtering. Delta->Apply(PCGData, INDEX_NONE); MarkResolved(DeltaKey); } else if (!Candidates.IsEmpty()) { if (const int32 ResolvedIndex = Delta->Resolve(PCGData, Candidates, DeltaCollection->Settings); ResolvedIndex != INDEX_NONE) { // Full data override. if (Delta->UsesReplacementData()) { if (UPCGData* ReplacementData = Delta->GetReplacementData()) { TaggedData.Data = ReplacementData; MarkResolved(DeltaKey); // Stop iterating if replacement occurred. return false; } UE_LOGF(LogPCG, Error, "Delta marked as replacing but returned null replacement data"); // @todo_pcg: Is this a resolution or should it be considered orphan? } else // Partial override. { Delta->Apply(PCGData, ResolvedIndex); MarkResolved(DeltaKey); } } } } return true; })
438 Ветка препроцессора — #if WITH_EDITOR
440   Если (Context->ExecutionSource.IsValid())
442     Объявляет — FPCGGraphExecutionInspection& Inspection = Context->ExecutionSource->GetExecutionState().GetInspection();
443     Перебор — for (TPair<FPCGSourceDataStorageKey, TArray<FPCGDeltaKey>>& Pair : ResolvedDeltas)
445       Вызывает Inspection.NotifyDeltasResolved(Pair.Key, MoveTemp(Pair.Value))
```

<a id="sym-568019"></a>

## PCG::DataOverride::ApplyDataOverrides::__anon4aac99340102

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideHelpers.cpp, строка 385 · function

```
PCG::DataOverride::ApplyDataOverrides::__anon4aac99340102(const FPCGDeltaKey& InKey)
```

Лямбда AST · строки 385–389

```
384 Захват лямбды — [&ResolvedDeltas, &StorageKey]
386 Ветка препроцессора — #if WITH_EDITOR
387   Вызывает ResolvedDeltas.FindOrAdd(StorageKey).AddUnique(InKey)
```

<a id="sym-568020"></a>

## PCG::DataOverride::ApplyDataOverrides::__anon4aac99340202

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideHelpers.cpp, строка 395 · function

```
PCG::DataOverride::ApplyDataOverrides::__anon4aac99340202(const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaStruct)
```

Лямбда AST · строки 395–433

```
393 Захват лямбды — [DeltaCollection, PCGData, &TaggedData, &MarkResolved]
396 Если (const FPCGDeltaBase* Delta = DeltaStruct.GetPtr<FPCGDeltaBase>())
398   Объявляет — const PCGIndexing::FPCGIndexCollection Candidates = Delta->FilterCandidates(PCGData);
400   Если (!Candidates.IsValid())
403     Вызывает Delta->Apply(PCGData, INDEX_NONE)
404     Вызывает MarkResolved(DeltaKey)
406   Иначе
406     Если (!Candidates.IsEmpty())
408       Если (const int32 ResolvedIndex = Delta->Resolve(PCGData, Candidates, DeltaCollection->Settings); ResolvedIndex != INDEX_NONE)
411         Если (Delta->UsesReplacementData())
413           Если (UPCGData* ReplacementData = Delta->GetReplacementData())
415             Записывает в TaggedData.Data значение ReplacementData
416             Вызывает MarkResolved(DeltaKey)
418             Возвращает false
420           Вызывает UE_LOGF(LogPCG, Error, "Delta marked as replacing but returned null replacement data")
423         Иначе
425           Вызывает Delta->Apply(PCGData, ResolvedIndex)
426           Вызывает MarkResolved(DeltaKey)
432 Возвращает true
```

<a id="sym-568021"></a>

## FPCGPointDeltaBase::FilterCandidates

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverridePoints.cpp, строка 9 · function

```
PCGIndexing::FPCGIndexCollection FPCGPointDeltaBase::FilterCandidates(const UPCGData * InData) const
```

AST · строки 9–31

```
11 Если (const UPCGBasePointData* PointData = Cast<UPCGBasePointData>(InData))
13   Объявляет — PCGIndexing::FPCGIndexCollection Collection(PointData->GetNumPoints());
15   Объявляет — TArray<int32> CandidateIndices;
16   Объявляет — const PCGPointOctree::FPointOctree& Octree = PointData->GetPointOctree();
18   Вызывает Octree.FindElementsWithBoundsTest( Bounds, [&CandidateIndices](const PCGPointOctree::FPointRef& Ref) { CandidateIndices.Add(Ref.Index); })
25   Обновляет Collection операцией += с CandidateIndices
27   Возвращает Collection
30 Возвращает PCGIndexing::FPCGIndexCollection::Invalid()
```

<a id="sym-568022"></a>

## FPCGPointDeltaBase::FilterCandidates::__anond0bc121e0102

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverridePoints.cpp, строка 21 · function

```
FPCGPointDeltaBase::FilterCandidates::__anond0bc121e0102(const PCGPointOctree::FPointRef& Ref)
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — [&CandidateIndices]
22 Вызывает CandidateIndices.Add(Ref.Index)
```

<a id="sym-568023"></a>

## FPCGPointDeltaBase::Resolve

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverridePoints.cpp, строка 33 · function

```
int32 FPCGPointDeltaBase::Resolve(const UPCGData * InData,const PCGIndexing::FPCGIndexCollection & FilteredCandidates,const FPCGDeltaSettings & DeltaSettings) const
```

AST · строки 33–65

```
35 Объявляет — using namespace PCG::DataOverride;
37 Объявляет — int32 ResolvedIndex = INDEX_NONE;
38 Объявляет — const UPCGBasePointData* PointData = Cast<UPCGBasePointData>(InData);
39 Если (!PointData)
41   Возвращает ResolvedIndex
44 Объявляет — FPCGDeltaKey DeltaKey = ComputeKey(DeltaSettings, OriginalTransform, Bounds);
46 Вызывает FilteredCandidates.ForEach([&ResolvedIndex, &DeltaKey, &DeltaSettings, PointData](const PCGIndexing::FPCGIndexRange& IndexRange) { for (int32 Index = IndexRange.StartIndex; Index < IndexRange.EndIndex; ++Index) { FTransform Transform = PointData->GetTransform(Index); FBox LocalBounds = PointData->GetLocalBounds(Index); FBox WorldBounds = LocalBounds.TransformBy(Transform); if (FPCGDeltaKey CandidateKey = ComputeKey(DeltaSettings, Transform, WorldBounds); DeltaKey == CandidateKey) { ResolvedIndex = Index; return true; } } return false; })
64 Возвращает ResolvedIndex
```

<a id="sym-568024"></a>

## FPCGPointDeltaBase::Resolve::__anond0bc121e0202

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverridePoints.cpp, строка 47 · function

```
FPCGPointDeltaBase::Resolve::__anond0bc121e0202(const PCGIndexing::FPCGIndexRange& IndexRange)
```

Лямбда AST · строки 47–62

```
46 Захват лямбды — [&ResolvedIndex, &DeltaKey, &DeltaSettings, PointData]
48 Цикл — for (int32 Index = IndexRange.StartIndex; Index < IndexRange.EndIndex; ++Index)
50   Объявляет — FTransform Transform = PointData->GetTransform(Index);
51   Объявляет — FBox LocalBounds = PointData->GetLocalBounds(Index);
52   Объявляет — FBox WorldBounds = LocalBounds.TransformBy(Transform);
54   Если (FPCGDeltaKey CandidateKey = ComputeKey(DeltaSettings, Transform, WorldBounds); DeltaKey == CandidateKey)
56     Записывает в ResolvedIndex значение Index
57     Возвращает true
61 Возвращает false
```

<a id="sym-568025"></a>

## FPCGPointTransformDelta::GetDeltaName

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverridePoints.cpp, строка 67 · function

```
FName FPCGPointTransformDelta::GetDeltaName() const
```

Возвращает результат GetDeltaNameStatic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает GetDeltaNameStatic()
```

<a id="sym-568026"></a>

## FPCGPointTransformDelta::Apply

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverridePoints.cpp, строка 72 · function

```
bool FPCGPointTransformDelta::Apply(UPCGData * InData,const int32 ResolvedIndex) const
```

AST · строки 72–106

```
74 Если (UPCGPointArrayData* PointData = Cast<UPCGPointArrayData>(InData))
76   Если (PointData->IsEmpty())
78     Возвращает false
81   Объявляет — TPCGValueRange<FTransform> TransformRange = PointData->GetTransformValueRange();
83   Если (TransformRange.IsValidIndex(ResolvedIndex))
85     Если (bOverridePosition)
87       Вызывает TransformRange[ResolvedIndex].SetLocation(TransformOverride.GetLocation())
90     Если (bOverrideRotation)
92       Вызывает TransformRange[ResolvedIndex].SetRotation(TransformOverride.GetRotation())
95     Если (bOverrideScale)
97       Вызывает TransformRange[ResolvedIndex].SetScale3D(TransformOverride.GetScale3D())
100     Возвращает true
105 Возвращает false
```

<a id="sym-568027"></a>

## FPCGPointTransformOffsetDelta::GetDeltaName

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverridePoints.cpp, строка 108 · function

```
FName FPCGPointTransformOffsetDelta::GetDeltaName() const
```

Возвращает результат GetDeltaNameStatic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает GetDeltaNameStatic()
```

<a id="sym-568028"></a>

## FPCGPointTransformOffsetDelta::Apply

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverridePoints.cpp, строка 113 · function

```
bool FPCGPointTransformOffsetDelta::Apply(UPCGData * InData,int32 ResolvedIndex) const
```

AST · строки 113–147

```
115 Если (UPCGPointArrayData* PointData = Cast<UPCGPointArrayData>(InData))
117   Если (PointData->IsEmpty())
119     Возвращает false
122   Объявляет — const TPCGValueRange<FTransform> TransformRange = PointData->GetTransformValueRange();
123   Если (TransformRange.IsValidIndex(ResolvedIndex))
125     Если (bOffsetPosition)
127       Вызывает TransformRange[ResolvedIndex].AddToTranslation(TransformOffset.GetLocation())
130     Если (bOffsetRotation)
132       Вызывает TransformRange[ResolvedIndex].SetRotation(TransformOffset.GetRotation() * TransformRange[ResolvedIndex].GetRotation())
135     Если (bOffsetScale)
137       Объявляет — const FVector CurrentScale = TransformRange[ResolvedIndex].GetScale3D();
138       Вызывает TransformRange[ResolvedIndex].SetScale3D(CurrentScale * TransformOffset.GetScale3D())
141     Возвращает true
146 Возвращает false
```

<a id="sym-568029"></a>

## FPCGPointDeletionDelta::GetDeltaName

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverridePoints.cpp, строка 149 · function

```
FName FPCGPointDeletionDelta::GetDeltaName() const
```

Возвращает результат GetDeltaNameStatic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает GetDeltaNameStatic()
```

<a id="sym-568030"></a>

## FPCGPointDeletionDelta::Apply

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverridePoints.cpp, строка 154 · function

```
bool FPCGPointDeletionDelta::Apply(UPCGData * InData,const int32 ResolvedIndex) const
```

AST · строки 154–174

```
156 Если (UPCGPointArrayData* PointData = Cast<UPCGPointArrayData>(InData))
158   Если (PointData->IsEmpty() || ResolvedIndex == INDEX_NONE)
160     Возвращает false
163   Объявляет — TPCGValueRange<FTransform> TransformRange = PointData->GetTransformValueRange();
164   Если (TransformRange.IsValidIndex(ResolvedIndex))
168     Вызывает TransformRange[ResolvedIndex].SetScale3D(FVector::ZeroVector)
169     Возвращает true
173 Возвращает false
```

<a id="sym-568031"></a>

## FPCGPointInsertionDelta::GetDeltaName

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverridePoints.cpp, строка 176 · function

```
FName FPCGPointInsertionDelta::GetDeltaName() const
```

Возвращает результат GetDeltaNameStatic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает GetDeltaNameStatic()
```

<a id="sym-568032"></a>

## FPCGPointInsertionDelta::FilterCandidates

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverridePoints.cpp, строка 181 · function

```
PCGIndexing::FPCGIndexCollection FPCGPointInsertionDelta::FilterCandidates(const UPCGData * InData) const
```

Возвращает результат PCGIndexing::FPCGIndexCollection::Invalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–185

```
184 Возвращает PCGIndexing::FPCGIndexCollection::Invalid()
```

<a id="sym-568033"></a>

## FPCGPointInsertionDelta::Apply

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverridePoints.cpp, строка 187 · function

```
bool FPCGPointInsertionDelta::Apply(UPCGData * InData,const int32 ResolvedIndex) const
```

AST · строки 187–217

```
189 Если (UPCGPointArrayData* PointData = Cast<UPCGPointArrayData>(InData))
191   Если (InsertedPoints.IsEmpty())
193     Возвращает false
196   Объявляет — const int32 OriginalPointCount = PointData->GetNumPoints();
197   Если (!ensure(std::numeric_limits<int32>::max() - OriginalPointCount >= InsertedPoints.Num()))
200     Возвращает false
203   Вызывает PointData->SetNumPoints(OriginalPointCount + InsertedPoints.Num())
205   Объявляет — FPCGPointValueRanges PointRanges(PointData, /*bAllocate=*/true);
207   Цикл — for (int32 I = 0; I < InsertedPoints.Num(); ++I)
209     Вызывает PointRanges.SetFromPoint(OriginalPointCount + I, InsertedPoints[I])
212   Возвращает true
216 Возвращает false
```

<a id="sym-568034"></a>

## FPCGPolygon2DDataDelta::GetDeltaNameStatic

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverridePolygon.cpp, строка 13 · function

```
FName FPCGPolygon2DDataDelta::GetDeltaNameStatic()
```

AST · строки 13–16

```
15 Возвращает PCG::DataOverride::Polygon::Constants::PolygonOverrideDeltaName
```

<a id="sym-568035"></a>

## FPCGPolygon2DDataDelta::FilterCandidates

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverridePolygon.cpp, строка 18 · function

```
PCGIndexing::FPCGIndexCollection FPCGPolygon2DDataDelta::FilterCandidates(const UPCGData * InData) const
```

AST · строки 18–33

```
20 Если (!PolygonOverride)
22   Возвращает PCGIndexing::FPCGIndexCollection::Invalid()
25 Если (const UPCGPolygon2DData* PolygonData = Cast<UPCGPolygon2DData>(InData))
27   Объявляет — PCGIndexing::FPCGIndexCollection IndexCollection(PolygonData->GetNumVertices());
28   Вызывает IndexCollection.AddRange(0, PolygonData->GetNumVertices())
29   Возвращает IndexCollection
32 Возвращает PCGIndexing::FPCGIndexCollection::Invalid()
```

<a id="sym-568036"></a>

## FPCGPolygon2DDataDelta::Resolve

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverridePolygon.cpp, строка 35 · function

```
int32 FPCGPolygon2DDataDelta::Resolve(const UPCGData * InData,const PCGIndexing::FPCGIndexCollection & FilteredCandidates,const FPCGDeltaSettings & DeltaSettings) const
```

AST · строки 35–54

```
38 Если (!PolygonOverride || FilteredCandidates.IsEmpty() || (DeltaSettings.KeyTarget == EPCGSpatialKeyTarget::AABB))
40   Возвращает INDEX_NONE
43 Если (const UPCGPolygon2DData* PolygonData = Cast<UPCGPolygon2DData>(InData); PolygonData && PolygonData->GetNumVertices() > 0)
45   Объявляет — const FPCGDeltaKey InputKey = ComputeKey(DeltaSettings, PolygonData->GetTransformAtDistance(0, 0.0, true), FBox{});
47   Объявляет — const FPCGDeltaKey OverrideKey = ComputeKey(DeltaSettings, OriginalStartTransform, FBox{});
50   Возвращает InputKey == OverrideKey ? 0 : INDEX_NONE
53 Возвращает INDEX_NONE
```

<a id="sym-568037"></a>

## FPCGPolygon2DDataDelta::GetDeltaName

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverridePolygon.cpp, строка 56 · function

```
FName FPCGPolygon2DDataDelta::GetDeltaName() const
```

Возвращает результат GetDeltaNameStatic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает GetDeltaNameStatic()
```

<a id="sym-568038"></a>

## FPCGPolygon2DDataDelta::Apply

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverridePolygon.cpp, строка 61 · function

```
bool FPCGPolygon2DDataDelta::Apply(UPCGData * InData,int32 ResolvedIndex) const
```

AST · строки 61–66

```
64 Вызывает checkNoEntry()
65 Возвращает false
```

<a id="sym-568039"></a>

## FPCGPolygon2DDataDelta::GetReplacementData

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverridePolygon.cpp, строка 68 · function

```
UPCGData * FPCGPolygon2DDataDelta::GetReplacementData() const
```

AST · строки 68–71

```
70 Возвращает PolygonOverride
```

<a id="sym-568040"></a>

## FPCGSplineDataDelta::GetDeltaNameStatic

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideSpline.cpp, строка 14 · function

```
FName FPCGSplineDataDelta::GetDeltaNameStatic()
```

AST · строки 14–17

```
16 Возвращает PCG::DataOverride::Spline::Constants::SplineOverrideDeltaName
```

<a id="sym-568041"></a>

## FPCGSplineDataDelta::FilterCandidates

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideSpline.cpp, строка 19 · function

```
PCGIndexing::FPCGIndexCollection FPCGSplineDataDelta::FilterCandidates(const UPCGData * InData) const
```

AST · строки 19–34

```
21 Если (!SplineOverride)
23   Возвращает PCGIndexing::FPCGIndexCollection::Invalid()
26 Если (const UPCGSplineData* SplineData = Cast<UPCGSplineData>(InData))
28   Объявляет — PCGIndexing::FPCGIndexCollection IndexCollection(SplineData->GetNumVertices());
29   Вызывает IndexCollection.AddRange(0, SplineData->GetNumVertices())
30   Возвращает IndexCollection
33 Возвращает PCGIndexing::FPCGIndexCollection::Invalid()
```

<a id="sym-568042"></a>

## FPCGSplineDataDelta::Resolve

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideSpline.cpp, строка 36 · function

```
int32 FPCGSplineDataDelta::Resolve(const UPCGData * InData,const PCGIndexing::FPCGIndexCollection & FilteredCandidates,const FPCGDeltaSettings & DeltaSettings) const
```

AST · строки 36–56

```
39 Если (!SplineOverride || FilteredCandidates.IsEmpty() || (DeltaSettings.KeyTarget == EPCGSpatialKeyTarget::AABB))
41   Возвращает INDEX_NONE
44 Если (const UPCGSplineData* SplineData = Cast<UPCGSplineData>(InData); SplineData && SplineData->GetNumVertices() > 0)
46   Объявляет — FSplinePoint InputSplinePoint = SplineData->GetSplinePoints()[0];
47   Объявляет — FTransform InputSplinePointTransform{InputSplinePoint.Rotation, InputSplinePoint.Position, InputSplinePoint.Scale};
48   Объявляет — FPCGDeltaKey InputKey = ComputeKey(DeltaSettings, InputSplinePointTransform, FBox{});
49   Объявляет — FPCGDeltaKey OverrideKey = ComputeKey(DeltaSettings, OriginalStartTransform, FBox{});
52   Возвращает InputKey == OverrideKey ? 0 : INDEX_NONE
55 Возвращает INDEX_NONE
```

<a id="sym-568043"></a>

## FPCGSplineDataDelta::GetDeltaName

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideSpline.cpp, строка 58 · function

```
FName FPCGSplineDataDelta::GetDeltaName() const
```

Возвращает результат GetDeltaNameStatic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает GetDeltaNameStatic()
```

<a id="sym-568044"></a>

## FPCGSplineDataDelta::Apply

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideSpline.cpp, строка 63 · function

```
bool FPCGSplineDataDelta::Apply(UPCGData * InData,int32 ResolvedIndex) const
```

AST · строки 63–68

```
66 Вызывает checkNoEntry()
67 Возвращает false
```

<a id="sym-568045"></a>

## FPCGSplineDataDelta::GetReplacementData

Plugins/PCG/Source/PCG/Private/Graph/DataOverride/PCGDataOverrideSpline.cpp, строка 70 · function

```
UPCGData * FPCGSplineDataDelta::GetReplacementData() const
```

AST · строки 70–73

```
72 Возвращает SplineOverride
```

<a id="sym-568046"></a>

## __anon7dfa00040102

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 58 · function

```
__anon7dfa00040102(UWorld* InWorld)
```

Лямбда AST · строки 58–63

```
57 Захват лямбды — []
59 Если (UPCGSubsystem* PCGSubsystem = UWorld::GetSubsystem<UPCGSubsystem>(InWorld))
61   Вызывает PCGSubsystem->ResetCacheStats()
```

<a id="sym-568047"></a>

## __anon7dfa00040202

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 69 · function

```
__anon7dfa00040202(UWorld* InWorld)
```

Лямбда AST · строки 69–74

```
68 Захват лямбды — []
70 Если (UPCGSubsystem* PCGSubsystem = UWorld::GetSubsystem<UPCGSubsystem>(InWorld))
72   Вызывает PCGSubsystem->LogCacheStats()
```

<a id="sym-568048"></a>

## __anon7dfa00040302

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 82 · function

```
__anon7dfa00040302(IConsoleVariable* InVariable)
```

Лямбда AST · строки 82–90

```
81 Захват лямбды — []
84 Вызывает UE_LOGF(LogPCG, Warning, "pcg.Cache.Enabled is deprecated in 5.7. use pcg.Cache.Editor.Enabled and pcg.Cache.Runtime.Enabled instead.")
85 Вызывает check(InVariable)
86 Объявляет — bool bNewValue = true;
87 Вызывает InVariable->GetValue(bNewValue)
88 Вызывает CVarCacheEnabledRuntime->Set(bNewValue, ECVF_SetByCode)
89 Вызывает CVarCacheEnabledEditor->Set(bNewValue, ECVF_SetByCode)
```

<a id="sym-568049"></a>

## __anon7dfa00040402

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 96 · function

```
__anon7dfa00040402(IConsoleVariable* InVariable)
```

Лямбда AST · строки 96–104

```
95 Захват лямбды — []
98 Вызывает UE_LOGF(LogPCG, Warning, "pcg.Cache.MemoryBudgetMB is deprecated in 5.7. use pcg.Cache.Editor.MemoryBudgetMB and pcg.Cache.Runtime.MemoryBudgetMB instead.")
99 Вызывает check(InVariable)
100 Объявляет — int32 NewValue = 6144;
101 Вызывает InVariable->GetValue(NewValue)
102 Вызывает CVarCacheMemoryBudgetEditorMB->Set(NewValue, ECVF_SetByCode)
103 Вызывает CVarCacheMemoryBudgetRuntimeMB->Set(NewValue, ECVF_SetByCode)
```

<a id="sym-568050"></a>

## FPCGGraphCache::IsGatheringCacheSize

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 124 · function

```
bool FPCGGraphCache::IsGatheringCacheSize()
```

AST · строки 124–127

```
126 Возвращает PCGGraphCacheHelpers::bIsGatheringCacheSize
```

<a id="sym-568051"></a>

## FPCGGraphCache::CacheSizeDetailLevel

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 129 · function

```
int FPCGGraphCache::CacheSizeDetailLevel()
```

AST · строки 129–133

```
132 Возвращает IsGatheringCacheSize() ? PCGGraphCacheHelpers::CVarCacheSizeDetailLevel.GetValueOnAnyThread() : 0
```

<a id="sym-568052"></a>

## FPCGGraphCache::FPCGGraphCache

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 135 · function

```
FPCGGraphCache::FPCGGraphCache(bool bGameWorld)
```

AST · строки 135–140

```
136 Инициализирует — : bIsGameWorld(bGameWorld)
138 Объявляет — const int32 InitialMaxCapacity = IsEnabled() ? GPCGGraphCacheInitialCapacity : 0;
139 Вызывает CacheData.Empty(InitialMaxCapacity)
```

<a id="sym-568053"></a>

## FPCGGraphCache::~FPCGGraphCache

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 142 · function

```
FPCGGraphCache::~FPCGGraphCache()
```

Передаёт управление ClearCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает ClearCache()
```

<a id="sym-568054"></a>

## FPCGGraphCache::ResetStats

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 147 · function

```
void FPCGGraphCache::ResetStats()
```

AST · строки 147–150

```
149 Записывает в Stats значение FPCGCacheStats()
```

<a id="sym-568055"></a>

## FPCGGraphCache::LogStats

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 152 · function

```
void FPCGGraphCache::LogStats()
```

AST · строки 152–201

```
154 Объявляет — PCG::TScopeLock ScopedLock(CacheLock);
155 Объявляет — const float HitRate = Stats.GetCount > 0 ? ((float)Stats.HitCount / Stats.GetCount) * 100.f : 0.f;
157 Вызывает UE_LOGF(LogPCG, Log, "Cache Stats : %lld Stores, %lld Hits / %lld Gets (%.2f %%), %lld Grow count / %lld Remove count / %d Entry count / %.2f Memory(MB)", Stats.StoreCount, Stats.HitCount, Stats.GetCount, HitRate, Stats.GrowCount, Stats.RemoveCount, CacheData.Num(), TotalMemoryUsed / 1024.f / 1024.f)
167 Операция — struct FPerClassStats { int32 Instances = 0; uint64 TotalMemoryUsed = 0; }
173 Объявляет — TMap<UClass*, FPerClassStats> PerClassStats;
174 Объявляет — FPerClassStats UnknownStats;
176 Перебор — for (const auto& [UID, MemoryRecord] : MemoryRecords)
178   Если (UObject* DataPtr = MemoryRecord.Data.ResolveObjectPtr())
180     Объявляет — FPerClassStats& ClassStats = PerClassStats.FindOrAdd(DataPtr->GetClass());
181     Операция — ++ClassStats.Instances
182     Обновляет ClassStats.TotalMemoryUsed операцией += с MemoryRecord.MemoryPerInstance
184   Иначе
187     Операция — ++UnknownStats.Instances
188     Обновляет UnknownStats.TotalMemoryUsed операцией += с MemoryRecord.MemoryPerInstance
192 Перебор — for (const auto& [ClassPtr, ClassStats] : PerClassStats)
194   Вызывает UE_LOGF(LogPCG, Log, "Cache Stats: %ls : %d Instances : %.2f Memory(MB)", *ClassPtr->GetPathName(), ClassStats.Instances, ClassStats.TotalMemoryUsed / 1024.f / 1024.f)
197 Если (UnknownStats.Instances > 0)
199   Вызывает UE_LOGF(LogPCG, Log, "Cache Stats: <Unknown type> : %d Instances : %.2f Memory(MB)", UnknownStats.Instances, UnknownStats.TotalMemoryUsed / 1024.f / 1024.f)
```

<a id="sym-568056"></a>

## FPCGGraphCache::IsEnabled

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 203 · function

```
bool FPCGGraphCache::IsEnabled() const
```

AST · строки 203–206

```
205 Возвращает bIsGameWorld ? CVarCacheEnabledRuntime.GetValueOnAnyThread() : CVarCacheEnabledEditor.GetValueOnAnyThread()
```

<a id="sym-568057"></a>

## FPCGGraphCache::GetMemoryBudgetMB

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 208 · function

```
int32 FPCGGraphCache::GetMemoryBudgetMB() const
```

AST · строки 208–211

```
210 Возвращает bIsGameWorld ? CVarCacheMemoryBudgetRuntimeMB.GetValueOnAnyThread() : CVarCacheMemoryBudgetEditorMB.GetValueOnAnyThread()
```

<a id="sym-568058"></a>

## FPCGGraphCache::GetFromCache

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 213 · function

```
bool FPCGGraphCache::GetFromCache(const FPCGGetFromCacheParams & Params,FPCGDataCollection & OutOutput) const
```

AST · строки 213–262

```
215 Если (!IsEnabled())
217   Возвращает false
220 Объявляет — const UPCGNode* InNode = Params.Node;
221 Объявляет — const IPCGElement* InElement = Params.Element;
222 Объявляет — const IPCGGraphExecutionSource* InExecutionSource = Params.ExecutionSource;
223 Объявляет — const FPCGCrc& InDependenciesCrc = Params.Crc;
225 Если (!InDependenciesCrc.IsValid())
227   Вызывает UE_LOGF(LogPCG, Warning, "Invalid dependencies passed to FPCGGraphCache::GetFromCache(), lookup aborted.")
228   Возвращает false
231 Объявляет — const bool bDebuggingEnabled = IsDebuggingEnabled() && InExecutionSource && InNode;
234 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCache::GetFromCache)
235 Объявляет — PCG::TScopeLock ScopedLock(CacheLock);
236 Операция — ++Stats.GetCount
238 Объявляет — FPCGCacheEntryKey CacheKey(InElement, InDependenciesCrc);
239 Если (const FPCGDataCollection* Value = const_cast<FPCGGraphCache*>(this)->CacheData.FindAndTouch(CacheKey))
241   Если (bDebuggingEnabled)
244     Вызывает UE_LOGF(LogPCG, Log, "         [%ls] %ls\t\tCACHE HIT %u", *InExecutionSource->GetExecutionState().GetDebugName(), *InNode->GetNodeTitle(EPCGNodeTitleType::ListView).ToString(), InDependenciesCrc.GetValue())
247   Записывает в OutOutput значение *Value
248   Операция — ++Stats.HitCount
250   Возвращает true
252 Иначе
254   Если (bDebuggingEnabled)
256     Вызывает UE_LOGF(LogPCG, Warning, "[%ls] %ls\t\tCACHE MISS %u", *InExecutionSource->GetExecutionState().GetDebugName(), *InNode->GetNodeTitle(EPCGNodeTitleType::ListView).ToString(), InDependenciesCrc.GetValue())
259   Возвращает false
```

<a id="sym-568059"></a>

## FPCGGraphCache::StoreInCache

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 264 · function

```
void FPCGGraphCache::StoreInCache(const FPCGStoreInCacheParams & Params,const FPCGDataCollection & InOutput)
```

AST · строки 264–299

```
266 Если (!IsEnabled())
268   Завершает вызов без значения
271 Объявляет — const IPCGElement* InElement = Params.Element;
272 Объявляет — const FPCGCrc& InDependenciesCrc = Params.Crc;
274 Если (!ensure(InDependenciesCrc.IsValid()))
276   Завершает вызов без значения
280 Перебор — for (const FPCGTaggedData& Data : InOutput.TaggedData)
282   Вызывает ensure(!Data.Data || Data.Data->IsCacheable())
286 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCache::StoreInCache)
287 Объявляет — PCG::TScopeLock ScopedLock(CacheLock);
289 Операция — ++Stats.StoreCount
290 Если (CacheData.Num() == CacheData.Max())
292   Операция — ++Stats.GrowCount
293   Вызывает GrowCache_Unsafe()
296 Объявляет — const FPCGCacheEntryKey CacheKey(InElement, InDependenciesCrc);
297 Вызывает AddToCacheInternal(CacheKey, InOutput, /*bAddToMemory=*/true)
```

<a id="sym-568060"></a>

## FPCGGraphCache::ClearCache

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 301 · function

```
void FPCGGraphCache::ClearCache()
```

AST · строки 301–307

```
303 Объявляет — PCG::TScopeLock ScopedLock(CacheLock);
306 Вызывает ClearCacheInternal(CacheData.Max(), /*bClearMemory=*/true)
```

<a id="sym-568061"></a>

## FPCGGraphCache::EnforceMemoryBudget

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 309 · function

```
bool FPCGGraphCache::EnforceMemoryBudget()
```

AST · строки 309–341

```
311 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCache::FPCGGraphCache::EnforceMemoryBudget)
312 Если (!IsEnabled())
314   Возвращает false
317 Если (!CVarCacheMemoryBudgetEnabled.GetValueOnAnyThread())
319   Возвращает false
322 Объявляет — const uint64 MemoryBudget = static_cast<uint64>(GetMemoryBudgetMB()) * 1024 * 1024;
323 Если (TotalMemoryUsed <= MemoryBudget)
325   Возвращает false
329 Объявляет — PCG::TScopeLock ScopedLock(CacheLock);
330 Объявляет — const float MemoryCleanupRatio = FMath::Clamp(CVarCacheMemoryCleanupRatio.GetValueOnAnyThread(), 0.0f, 1.0f);
331 Объявляет — const uint64 TargetCacheMemoryUsage = static_cast<uint64>(MemoryCleanupRatio * MemoryBudget);
333 Цикл с условием — while (TotalMemoryUsed > TargetCacheMemoryUsage && CacheData.Num() > 0)
335   Вызывает RemoveFromCacheInternal(CacheData.GetLeastRecentKey())
337 Вызывает ValidateElementToCacheEntryKeys()
340 Возвращает true
```

<a id="sym-568062"></a>

## FPCGGraphCache::CleanFromCache

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 344 · function

```
void FPCGGraphCache::CleanFromCache(const IPCGElement * InElement,const UPCGSettings * InSettings)
```

AST · строки 344–371

```
346 Если (!InElement)
348   Завершает вызов без значения
351 Если (IsDebuggingEnabled())
353   Вызывает UE_LOGF(LogPCG, Warning, "[] \t\tCACHE: PURGED [%ls]", InSettings ? *InSettings->GetDefaultNodeTitle().ToString() : TEXT("AnonymousElement"))
357 Объявляет — PCG::TScopeLock ScopedLock(CacheLock);
359 Вызывает ValidateElementToCacheEntryKeys()
361 Объявляет — TSet<FPCGCacheEntryKey> ElementCacheEntryKeys;
362 Вызывает ElementToCacheEntryKeys.RemoveAndCopyValue(InElement, ElementCacheEntryKeys)
364 Перебор — for (const FPCGCacheEntryKey& Key : ElementCacheEntryKeys)
366   Вызывает RemoveFromCacheInternal(Key)
369 Вызывает ValidateElementToCacheEntryKeys()
```

<a id="sym-568063"></a>

## FPCGGraphCache::GetGraphCacheEntryCount

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 373 · function

```
uint32 FPCGGraphCache::GetGraphCacheEntryCount(IPCGElement * InElement) const
```

AST · строки 373–384

```
375 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCache::GetFromCache)
376 Объявляет — PCG::TScopeLock ScopedLock(CacheLock);
378 Если (const TSet<FPCGCacheEntryKey>* ElementCacheEntryKeys = ElementToCacheEntryKeys.Find(InElement))
380   Возвращает ElementCacheEntryKeys->Num()
383 Возвращает 0
```

<a id="sym-568064"></a>

## FPCGGraphCache::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 387 · function

```
void FPCGGraphCache::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 387–396

```
389 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCache::AddReferencedObjects)
390 Объявляет — PCG::TScopeLock ScopedLock(CacheLock);
392 Перебор — for (FPCGDataCollection& CacheEntry : CacheData)
394   Вызывает CacheEntry.AddReferences(Collector)
```

<a id="sym-568065"></a>

## FPCGGraphCache::ValidateElementToCacheEntryKeys

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 398 · function

```
void FPCGGraphCache::ValidateElementToCacheEntryKeys() const
```

AST · строки 398–410

```
400 Если (CVarValidateElementToCacheEntryKeys.GetValueOnAnyThread())
402   Объявляет — int32 CacheKeyCount = 0;
403   Перебор — for (const auto& Kvp : ElementToCacheEntryKeys)
405     Обновляет CacheKeyCount операцией += с Kvp.Value.Num()
408   Вызывает check(CacheKeyCount == CacheData.Num())
```

<a id="sym-568066"></a>

## FPCGGraphCache::ClearCacheInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 412 · function

```
void FPCGGraphCache::ClearCacheInternal(int32 InMaxEntries,bool bClearMemory)
```

AST · строки 412–422

```
414 Если (bClearMemory)
416   Вызывает MemoryRecords.Empty()
417   Записывает в TotalMemoryUsed значение 0
420 Вызывает CacheData.Empty(InMaxEntries)
421 Вызывает ElementToCacheEntryKeys.Empty()
```

<a id="sym-568067"></a>

## FPCGGraphCache::AddToCacheInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 424 · function

```
void FPCGGraphCache::AddToCacheInternal(const FPCGCacheEntryKey & InKey,const FPCGDataCollection & InCollection,bool bAddToMemory)
```

AST · строки 424–442

```
428 Если (CacheData.Num() == CacheData.Max())
430   Вызывает RemoveFromCacheInternal(CacheData.GetLeastRecentKey())
433 Вызывает CacheData.Add(InKey, InCollection)
434 Вызывает ElementToCacheEntryKeys.FindOrAdd(InKey.GetElement()).Add(InKey)
436 Если (bAddToMemory)
438   Вызывает AddDataToAccountedMemory(InCollection)
441 Вызывает ValidateElementToCacheEntryKeys()
```

<a id="sym-568068"></a>

## FPCGGraphCache::RemoveFromCacheInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 444 · function

```
void FPCGGraphCache::RemoveFromCacheInternal(const FPCGCacheEntryKey & InKey)
```

AST · строки 444–462

```
446 Операция — ++Stats.RemoveCount
448 Если (TSet<FPCGCacheEntryKey>* ElementCacheEntryKeys = ElementToCacheEntryKeys.Find(InKey.GetElement()))
450   Вызывает ElementCacheEntryKeys->Remove(InKey)
451   Если (ElementCacheEntryKeys->IsEmpty())
453     Вызывает ElementToCacheEntryKeys.Remove(InKey.GetElement())
457 Если (const FPCGDataCollection* RemovedData = CacheData.Find(InKey))
459   Вызывает RemoveFromMemoryTotal(*RemovedData)
460   Вызывает CacheData.Remove(InKey)
```

<a id="sym-568069"></a>

## FPCGGraphCache::GrowCache_Unsafe

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 464 · function

```
void FPCGGraphCache::GrowCache_Unsafe()
```

AST · строки 464–470

```
466 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCache::GrowCache_Unsafe)
468 Объявляет — const int32 NewSize = (CacheData.Num() > 0) ? (2 * CacheData.Num()) : GPCGGraphCacheInitialCapacity;
469 Вызывает CacheData.SetMaxNumElements(NewSize)
```

<a id="sym-568070"></a>

## FPCGGraphCache::AddDataToAccountedMemory

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 472 · function

```
void FPCGGraphCache::AddDataToAccountedMemory(const FPCGDataCollection & InCollection)
```

AST с фрагментами · строки 472–513

```
474 Перебор — for (const FPCGTaggedData& Data : InCollection.TaggedData)
476   Если (Data.Data)
478     Вызывает Data.Data->VisitDataNetwork([this](const UPCGData* Data) { if (Data) { // Find or add record if (FCachedMemoryRecord* ExistingRecord = MemoryRecords.Find(Data->UID)) { ExistingRecord->InstanceCount++; } else { PCGGraphCacheHelpers::bIsGatheringCacheSize = PCGGraphCacheHelpers::CVarEnableTLSGatherCacheSize.GetValueOnAnyThread(); ON_SCOPE_EXIT { PCGGraphCacheHelpers::bIsGatheringCacheSize = false; }; // @todo_pcg: revisit usage of EResourceSizeMode::Exclusive instead of EResourceSizeMode::EstimatedTotals FResourceSizeEx ResSize = FResourceSizeEx(EResourceSizeMode::Exclusive); // Calculate data size. Function is non-const but is const-like, especially when // resource mode is Exclusive. The other mode calls a function to find all outer'd // objects which is non-const. const_cast<UPCGData*>(Data)->GetResourceSizeEx(ResSize); const SIZE_T DataSize = ResSize.GetDedicatedSystemMemoryBytes(); FCachedMemoryRecord& NewRecord = MemoryRecords.Add(Data->UID); NewRecord.Data = Data; NewRecord.MemoryPerInstance = DataSize; NewRecord.InstanceCount = 1; TotalMemoryUsed += DataSize; } } })
```

<a id="sym-568071"></a>

## FPCGGraphCache::AddDataToAccountedMemory::__anon7dfa00040502

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 479 · function

```
FPCGGraphCache::AddDataToAccountedMemory::__anon7dfa00040502(const UPCGData* Data)
```

Лямбда AST с фрагментами · строки 479–510

```
478 Захват лямбды — [this]
480 Если (Data)
483   Если (FCachedMemoryRecord* ExistingRecord = MemoryRecords.Find(Data->UID))
485     Операция — ExistingRecord->InstanceCount++
487   Иначе
489     Записывает в PCGGraphCacheHelpers::bIsGatheringCacheSize значение PCGGraphCacheHelpers::CVarEnableTLSGatherCacheSize.GetValueOnAnyThread()
490     Операция — ON_SCOPE_EXIT { PCGGraphCacheHelpers::bIsGatheringCacheSize = false; }
496     Объявляет — FResourceSizeEx ResSize = FResourceSizeEx(EResourceSizeMode::Exclusive);
500     Вызывает const_cast<UPCGData*>(Data)->GetResourceSizeEx(ResSize)
501     Объявляет — const SIZE_T DataSize = ResSize.GetDedicatedSystemMemoryBytes();
503     Объявляет — FCachedMemoryRecord& NewRecord = MemoryRecords.Add(Data->UID);
504     Записывает в NewRecord.Data значение Data
505     Записывает в NewRecord.MemoryPerInstance значение DataSize
506     Записывает в NewRecord.InstanceCount значение 1
507     Обновляет TotalMemoryUsed операцией += с DataSize
```

<a id="sym-568072"></a>

## FPCGGraphCache::RemoveFromMemoryTotal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 515 · function

```
void FPCGGraphCache::RemoveFromMemoryTotal(const FPCGDataCollection & InCollection)
```

AST · строки 515–551

```
517 Перебор — for (const FPCGTaggedData& Data : InCollection.TaggedData)
519   Если (Data.Data)
521     Вызывает Data.Data->VisitDataNetwork([this](const UPCGData* Data) { FCachedMemoryRecord* Record = Data ? MemoryRecords.Find(Data->UID) : nullptr; if (ensure(Record)) { // Update instance count if (ensure(Record->InstanceCount > 0)) { --Record->InstanceCount; } if (Record->InstanceCount == 0) { // Last instance removed, update accordingly if (TotalMemoryUsed >= Record->MemoryPerInstance) { TotalMemoryUsed -= Record->MemoryPerInstance; } else { // Should not normally reach here but it seems to happen in rare cases. Clamp to 0. TotalMemoryUsed = 0; } MemoryRecords.Remove(Data->UID); } } })
```

<a id="sym-568073"></a>

## FPCGGraphCache::RemoveFromMemoryTotal::__anon7dfa00040602

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 522 · function

```
FPCGGraphCache::RemoveFromMemoryTotal::__anon7dfa00040602(const UPCGData* Data)
```

Лямбда AST · строки 522–548

```
521 Захват лямбды — [this]
523 Объявляет — FCachedMemoryRecord* Record = Data ? MemoryRecords.Find(Data->UID) : nullptr;
524 Если (ensure(Record))
527   Если (ensure(Record->InstanceCount > 0))
529     Операция — --Record->InstanceCount
532   Если (Record->InstanceCount == 0)
535     Если (TotalMemoryUsed >= Record->MemoryPerInstance)
537       Обновляет TotalMemoryUsed операцией -= с Record->MemoryPerInstance
539     Иначе
542       Записывает в TotalMemoryUsed значение 0
545     Вызывает MemoryRecords.Remove(Data->UID)
```

<a id="sym-568074"></a>

## FPCGGraphCache::IsDebuggingEnabled

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 553 · function

```
bool FPCGGraphCache::IsDebuggingEnabled() const
```

Возвращает результат CVarCacheDebugging.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 553–556

```
555 Возвращает CVarCacheDebugging.GetValueOnAnyThread()
```

<a id="sym-568075"></a>

## MigrateCVarsIfNeeded

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 561 · function

```
void MigrateCVarsIfNeeded()
```

AST · строки 561–606

```
563 Объявляет — static bool bDone = false;
564 Если (bDone)
566   Завершает вызов без значения
568 Записывает в bDone значение true
570 Объявляет — auto SetFromIni = [](uint32 InFlags, uint32 InSetBy) { // Treat any of these as "user set in ini" (covers typical places users put CVars) return InSetBy == ECVF_SetBySystemSettingsIni || // [SystemSettings] sections in *Engine.ini InSetBy == ECVF_SetByConsoleVariablesIni || // ConsoleVariables.ini InSetBy == ECVF_SetByDeviceProfile || // DeviceProfiles.ini (InFlags & ECVF_CreatedFromIni) != 0; // Created by ini before registration };
579 Объявляет — const uint32 CacheEnabledFlags = CVarCacheEnabled_DEPRECATED->GetFlags();
580 Объявляет — const uint32 CacheEnabledSetBy = (CacheEnabledFlags & ECVF_SetByMask);
582 Если (SetFromIni(CacheEnabledFlags, CacheEnabledSetBy))
584   Объявляет — const bool bValue = CVarCacheEnabled_DEPRECATED->GetBool();
587   Вызывает CVarCacheEnabledRuntime->Set(bValue, (EConsoleVariableFlags)CacheEnabledSetBy)
588   Вызывает CVarCacheEnabledEditor->Set(bValue, (EConsoleVariableFlags)CacheEnabledSetBy)
590   Вызывает UE_LOGF(LogPCG, Warning, "Cvar 'pcg.Cache.Enabled' was set from ini but is deprecated in 5.7. Migrated value to pcg.Cache.Runtime.Enabled=%d, pcg.Cache.Editor.Enabled=%d (SetBy=0x%x).", bValue, bValue, CacheEnabledSetBy)
593 Объявляет — const uint32 CacheBudgetFlags = CVarCacheMemoryBudgetMB_DEPRECATED->GetFlags();
594 Объявляет — const uint32 CacheBudgetSetBy = (CacheBudgetFlags & ECVF_SetByMask);
596 Если (SetFromIni(CacheBudgetFlags, CacheBudgetSetBy))
598   Объявляет — const int32 Value = CVarCacheMemoryBudgetMB_DEPRECATED->GetInt();
601   Вызывает CVarCacheMemoryBudgetRuntimeMB->Set(Value, (EConsoleVariableFlags)CacheBudgetSetBy)
602   Вызывает CVarCacheMemoryBudgetEditorMB->Set(Value, (EConsoleVariableFlags)CacheBudgetSetBy)
604   Вызывает UE_LOGF(LogPCG, Warning, "Cvar 'pcg.Cache.MemoryBudgetMB' was set from ini but is deprecated in 5.7. Migrated value to pcg.Cache.Runtime.MemoryBudgetMB=%d, pcg.Cache.Editor.MemoryBudgetMB=%d (SetBy=0x%x).", Value, Value, CacheBudgetSetBy)
```

<a id="sym-568076"></a>

## MigrateCVarsIfNeeded::__anon7dfa00040702

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 571 · function

```
MigrateCVarsIfNeeded::__anon7dfa00040702(uint32 InFlags, uint32 InSetBy)
```

Лямбда AST · строки 571–577

```
570 Захват лямбды — []
573 Возвращает InSetBy == ECVF_SetBySystemSettingsIni || // [SystemSettings] sections in *Engine.ini InSetBy == ECVF_SetByConsoleVariablesIni || // ConsoleVariables.ini InSetBy == ECVF_SetByDeviceProfile || // DeviceProfiles.ini (InFlags & ECVF_CreatedFromIni) != 0
```

<a id="sym-568077"></a>

## GCVarMigrationSink

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.cpp, строка 609 · prototype

```
FAutoConsoleVariableSink GCVarMigrationSink(FConsoleCommandDelegate::CreateStatic (& MigrateCVarsIfNeeded))
```

Комментарий исходника

```
Register a sink so this runs at the right time (after ini load / on first cvar change tick).
```

<a id="sym-568078"></a>

## FCachedMemoryRecord::FCachedMemoryRecord

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 21 · prototype

```
FCachedMemoryRecord::FCachedMemoryRecord()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-568079"></a>

## FPCGCacheEntryKey::FPCGCacheEntryKey

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 35 · function

```
FPCGCacheEntryKey::FPCGCacheEntryKey(const IPCGElement * InElement,const FPCGCrc & InCrc)
```

AST · строки 35–44

```
36 Инициализирует — : Element(InElement) , CrcHash(InCrc.GetValue())
39 Вызывает check(Element)
40 Вызывает ensure(InCrc.IsValid())
42 Записывает в Hash значение GetTypeHash(Element)
43 Записывает в Hash значение HashCombine(Hash, CrcHash)
```

<a id="sym-568080"></a>

## FPCGCacheEntryKey::operator ==

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 46 · function

```
bool FPCGCacheEntryKey::operator ==(const FPCGCacheEntryKey & Other) const
```

AST · строки 46–49

```
48 Возвращает Element == Other.Element && CrcHash == Other.CrcHash
```

<a id="sym-568081"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 51 · function

```
uint32 GetTypeHash(const FPCGCacheEntryKey & Key)
```

AST · строки 51–54

```
53 Возвращает Key.Hash
```

<a id="sym-568082"></a>

## FPCGCacheEntryKey::GetElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 56 · function

```
const IPCGElement * FPCGCacheEntryKey::GetElement() const
```

AST · строки 56–56

```
56 Возвращает Element
```

<a id="sym-568083"></a>

## FPCGGraphCache::FPCGGraphCache

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 77 · prototype

```
FPCGGraphCache::FPCGGraphCache(bool bGameWorld)
```

[Разбор связанной реализации](symbols-0569.md#sym-568052)

<a id="sym-568084"></a>

## FPCGGraphCache::~FPCGGraphCache

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 78 · prototype

```
FPCGGraphCache::~FPCGGraphCache()
```

[Разбор связанной реализации](symbols-0569.md#sym-568053)

<a id="sym-568085"></a>

## FPCGGraphCache::IsGatheringCacheSize

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 81 · prototype

```
bool FPCGGraphCache::IsGatheringCacheSize()
```

[Разбор связанной реализации](symbols-0569.md#sym-568050)

Комментарий исходника

```
Returns whether a GetResourceSizeEx call is done for cache sizing (or pcg memory profiling) scope vs. the system-level resource gathering.
```

<a id="sym-568086"></a>

## FPCGGraphCache::CacheSizeDetailLevel

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 84 · prototype

```
int FPCGGraphCache::CacheSizeDetailLevel()
```

[Разбор связанной реализации](symbols-0569.md#sym-568051)

Комментарий исходника

```
Memory details required in the GetResourceSizeEx calls. Will always be 0 (e.g. full) when not gathering for the cache.
```

<a id="sym-568087"></a>

## FPCGGraphCache::IsEnabled

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 86 · prototype

```
bool FPCGGraphCache::IsEnabled() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568056)

<a id="sym-568088"></a>

## FPCGGraphCache::GetMemoryBudgetMB

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 88 · prototype

```
int32 FPCGGraphCache::GetMemoryBudgetMB() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568057)

<a id="sym-568089"></a>

## FPCGGraphCache::GetFromCache

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 91 · prototype

```
bool FPCGGraphCache::GetFromCache(const FPCGGetFromCacheParams & Params,FPCGDataCollection & OutCollection) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568058)

Комментарий исходника

```
Returns true if data was found from the cache, in which case the outputs are written in OutOutput. InNode is optional and for logging only.
```

<a id="sym-568090"></a>

## FPCGGraphCache::StoreInCache

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 94 · prototype

```
void FPCGGraphCache::StoreInCache(const FPCGStoreInCacheParams & Params,const FPCGDataCollection & InCollection)
```

[Разбор связанной реализации](symbols-0569.md#sym-568059)

Комментарий исходника

```
Stores data in the cache for later use
```

<a id="sym-568091"></a>

## FPCGGraphCache::ClearCache

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 97 · prototype

```
void FPCGGraphCache::ClearCache()
```

[Разбор связанной реализации](symbols-0569.md#sym-568060)

Комментарий исходника

```
Removes all entries from the cache, unroots data, etc.
```

<a id="sym-568092"></a>

## FPCGGraphCache::EnforceMemoryBudget

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 100 · prototype

```
bool FPCGGraphCache::EnforceMemoryBudget()
```

[Разбор связанной реализации](symbols-0569.md#sym-568061)

Комментарий исходника

```
While memory usage is more than budget, remove cache entries for elements, LRU policy. Returns true if something removed.
```

<a id="sym-568093"></a>

## FPCGGraphCache::IsDebuggingEnabled

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 103 · prototype

```
bool FPCGGraphCache::IsDebuggingEnabled() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568074)

Комментарий исходника

```
True if debugging features enabled. Exposes a CVar so it can be called from editor module.
```

<a id="sym-568094"></a>

## FPCGGraphCache::ResetStats

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 106 · prototype

```
void FPCGGraphCache::ResetStats()
```

[Разбор связанной реализации](symbols-0569.md#sym-568054)

Комментарий исходника

```
Reset cache stats.
```

<a id="sym-568095"></a>

## FPCGGraphCache::LogStats

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 109 · prototype

```
void FPCGGraphCache::LogStats()
```

[Разбор связанной реализации](symbols-0569.md#sym-568055)

Комментарий исходника

```
Log cache stats.
```

<a id="sym-568096"></a>

## FPCGGraphCache::CleanFromCache

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 113 · prototype

```
void FPCGGraphCache::CleanFromCache(const IPCGElement * InElement,const UPCGSettings * InSettings=nullptr)
```

[Разбор связанной реализации](symbols-0569.md#sym-568062)

Комментарий исходника

```
Clears any cache entry for the given data. InSettings is optional and for logging only.
```

<a id="sym-568097"></a>

## FPCGGraphCache::GetGraphCacheEntryCount

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 116 · prototype

```
uint32 FPCGGraphCache::GetGraphCacheEntryCount(IPCGElement * InElement) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568063)

Комментарий исходника

```
Returns number of copies of data cached for InElement.
```

<a id="sym-568098"></a>

## FPCGGraphCache::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 120 · prototype

```
void FPCGGraphCache::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0569.md#sym-568064)

Комментарий исходника

```
~Begin FGCObject interface
```

<a id="sym-568099"></a>

## FPCGGraphCache::GetReferencerName

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 121 · function

```
FString FPCGGraphCache::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPCGGraphCache". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает TEXT("FPCGGraphCache")
```

<a id="sym-568100"></a>

## FPCGGraphCache::GrowCache_Unsafe

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 126 · prototype

```
void FPCGGraphCache::GrowCache_Unsafe()
```

[Разбор связанной реализации](symbols-0569.md#sym-568069)

Комментарий исходника

```
Grow cache entry capacity, preserving current entries.
```

<a id="sym-568101"></a>

## FPCGGraphCache::AddDataToAccountedMemory

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 129 · prototype

```
void FPCGGraphCache::AddDataToAccountedMemory(const FPCGDataCollection & InCollection)
```

[Разбор связанной реализации](symbols-0569.md#sym-568070)

Комментарий исходника

```
For each data element in collection, keep records of memory usage and instance count.
```

<a id="sym-568102"></a>

## FPCGGraphCache::RemoveFromMemoryTotal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 132 · prototype

```
void FPCGGraphCache::RemoveFromMemoryTotal(const FPCGDataCollection & InCollection)
```

[Разбор связанной реализации](symbols-0569.md#sym-568072)

Комментарий исходника

```
For each data element in collection, update records to reflect removal and update total memory figure if all instances removed.
```

<a id="sym-568103"></a>

## FPCGGraphCache::ClearCacheInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 134 · prototype

```
void FPCGGraphCache::ClearCacheInternal(int32 InMaxEntries,bool bClearMemory)
```

[Разбор связанной реализации](symbols-0569.md#sym-568066)

<a id="sym-568104"></a>

## FPCGGraphCache::AddToCacheInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 135 · prototype

```
void FPCGGraphCache::AddToCacheInternal(const FPCGCacheEntryKey & InKey,const FPCGDataCollection & InCollection,bool bAddToMemory)
```

[Разбор связанной реализации](symbols-0569.md#sym-568067)

<a id="sym-568105"></a>

## FPCGGraphCache::RemoveFromCacheInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 136 · prototype

```
void FPCGGraphCache::RemoveFromCacheInternal(const FPCGCacheEntryKey & InKey)
```

[Разбор связанной реализации](symbols-0569.md#sym-568068)

<a id="sym-568106"></a>

## FPCGGraphCache::ValidateElementToCacheEntryKeys

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCache.h, строка 137 · prototype

```
void FPCGGraphCache::ValidateElementToCacheEntryKeys() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568065)

<a id="sym-568107"></a>

## FPCGGraphTasks::FPCGGraphTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilationData.h, строка 18 · prototype

```
FPCGGraphTasks::FPCGGraphTasks()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-568108"></a>

## FPCGGraphTasks::FPCGGraphTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilationData.h, строка 20 · function

```
FPCGGraphTasks::FPCGGraphTasks(TArray<FPCGGraphTask> InGraphTasks)
```

AST · строки 20–22

```
21 Инициализирует — : GraphTasks(std::move(InGraphTasks))
22 Пустое тело функции.
```

<a id="sym-568109"></a>

## FPCGComputeGraphs::FPCGComputeGraphs

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilationData.h, строка 34 · prototype

```
FPCGComputeGraphs::FPCGComputeGraphs()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-568110"></a>

## FPCGComputeGraphs::FPCGComputeGraphs

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilationData.h, строка 36 · function

```
FPCGComputeGraphs::FPCGComputeGraphs(TArray<TObjectPtr<UPCGComputeGraph>> InComputeGraphs)
```

AST · строки 36–38

```
37 Инициализирует — : ComputeGraphs(std::move(InComputeGraphs))
38 Пустое тело функции.
```

<a id="sym-568111"></a>

## PCGGraphCompiler::FTaskInputOrigin::FTaskInputOrigin

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 43 · function

```
PCGGraphCompiler::FTaskInputOrigin::FTaskInputOrigin(FPCGGraphTaskInput * InTaskInput)
```

AST · строки 43–47

```
46 Записывает в TaskInput значение (InTaskInput && InTaskInput->UpstreamPin.IsSet()) ? InTaskInput : nullptr
```

<a id="sym-568112"></a>

## PCGGraphCompiler::GetTypeHash

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 49 · function

```
uint32 PCGGraphCompiler::GetTypeHash(const FTaskInputOrigin & Value)
```

AST · строки 49–53

```
51 Вызывает check(!Value.TaskInput || Value.TaskInput->UpstreamPin.IsSet())
52 Возвращает Value.TaskInput ? HashCombine(Value.TaskInput->TaskId, GetTypeHash(Value.TaskInput->UpstreamPin.GetValue())) : PointerHash(nullptr)
```

<a id="sym-568113"></a>

## PCGGraphCompiler::FTaskInputOrigin::operator ==

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 55 · function

```
bool PCGGraphCompiler::FTaskInputOrigin::operator ==(const FTaskInputOrigin & Other) const
```

AST · строки 55–73

```
57 Если (!TaskInput && !Other.TaskInput)
59   Возвращает true
61 Иначе
61   Если (!TaskInput || !Other.TaskInput || TaskInput->TaskId != Other.TaskInput->TaskId)
63     Возвращает false
65   Иначе
68     Объявляет — const FPCGPinProperties& Properties = TaskInput->UpstreamPin.GetValue();
69     Объявляет — const FPCGPinProperties& OtherProperties = Other.TaskInput->UpstreamPin.GetValue();
71     Возвращает Properties == OtherProperties
```

<a id="sym-568114"></a>

## FPCGGraphCompilerCache::GetCompiledComputeGraph

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 79 · function

```
UPCGComputeGraph * FPCGGraphCompilerCache::GetCompiledComputeGraph(const UPCGGraph * InGraph,uint32 GridSize,uint32 ComputeGraphIndex)
```

AST · строки 79–112

```
81 Ветка препроцессора — #if WITH_EDITOR
83   Объявляет — PCG::TSharedScopeLock ReadLock(GraphToTaskMapLock);
85   Если (TMap<uint32, TArray<TObjectPtr<UPCGComputeGraph>>>* GridSizeToComputeGraphs = TopGraphToComputeGraphMap.Find(InGraph))
87     Если (TArray<TObjectPtr<UPCGComputeGraph>>* ComputeGraphs = GridSizeToComputeGraphs->Find(GridSize))
89       Если (ComputeGraphs->IsValidIndex(ComputeGraphIndex))
91         Возвращает (*ComputeGraphs)[ComputeGraphIndex]
96   Ветка препроцессора — #else
98     Объявляет — const UPCGGraphCompilationData* CookedData = InGraph ? InGraph->GetCookedCompilationData().Get() : nullptr;
100     Если (CookedData)
102       Объявляет — const FPCGComputeGraphs* CookedComputeGraphs = CookedData->ComputeGraphs.Find(GridSize);
104       Если (CookedComputeGraphs && CookedComputeGraphs->ComputeGraphs.IsValidIndex(ComputeGraphIndex))
106         Возвращает CookedComputeGraphs->ComputeGraphs[ComputeGraphIndex]
111 Возвращает nullptr
```

<a id="sym-568115"></a>

## FPCGGraphCompilerCache::RemoveFromCache

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 115 · function

```
void FPCGGraphCompilerCache::RemoveFromCache(UPCGGraph * InGraph)
```

AST · строки 115–121

```
117 Вызывает UE_LOGF(LogPCG, Verbose, "FPCGGraphCompilerCache::RemoveFromCache '%ls'", *InGraph->GetName())
119 Вызывает check(InGraph)
120 Вызывает RemoveFromCacheRecursive(InGraph)
```

<a id="sym-568116"></a>

## FPCGGraphCompilerCache::RemoveFromCacheRecursive

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 123 · function

```
void FPCGGraphCompilerCache::RemoveFromCacheRecursive(UPCGGraph * InGraph)
```

AST · строки 123–146

```
126 Объявляет — PCG::TUniqueScopeLock WriteLock(GraphToTaskMapLock);
127 Вызывает GraphToTaskMap.Remove(InGraph)
128 Вызывает GraphToStackContextMap.Remove(InGraph)
129 Вызывает TopGraphToTaskMap.Remove(InGraph)
130 Вызывает TopGraphToStackContextMap.Remove(InGraph)
131 Вызывает TopGraphToComputeGraphMap.Remove(InGraph)
134 Объявляет — TArray<UPCGGraph*> ParentGraphs;
137 Объявляет — PCG::TScopeLock Lock(GraphDependenciesLock);
138 Вызывает GraphDependencies.MultiFind(InGraph, ParentGraphs)
139 Вызывает GraphDependencies.Remove(InGraph)
142 Перебор — for (UPCGGraph* Graph : ParentGraphs)
144   Вызывает RemoveFromCacheRecursive(Graph)
```

<a id="sym-568117"></a>

## FPCGGraphCompiler::CompileGraph

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 149 · function

```
TArray<FPCGGraphTask> FPCGGraphCompiler::CompileGraph(UPCGGraph * InGraph,FPCGTaskId & NextId,FPCGStackContext & InOutStackContext)
```

AST · строки 149–403

```
151 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCompiler::CompileGraph)
152 Если (!InGraph)
154   Возвращает TArray<FPCGGraphTask>()
157 Вызывает InOutStackContext.PushFrame(InGraph)
159 Объявляет — TArray<FPCGGraphTask> CompiledTasks;
160 Объявляет — TMap<const UPCGNode*, FPCGTaskId> IdMapping;
161 Объявляет — TArray<const UPCGNode*> NodeQueue;
164 Перебор — for (const UPCGNode* Node : InGraph->GetNodes())
166   Если (!Node->HasInboundEdges())
168     Вызывает NodeQueue.Add(Node)
174 Вызывает NodeQueue.Add(InGraph->GetInputNode())
176 Цикл с условием — while (NodeQueue.Num() > 0)
178   Объявляет — const UPCGNode* Node = NodeQueue.Pop();
180   Объявляет — const UPCGBaseSubgraphNode* SubgraphNode = Cast<const UPCGBaseSubgraphNode>(Node);
181   Объявляет — UPCGGraph* Subgraph = SubgraphNode ? SubgraphNode->GetSubgraph().Get() : nullptr;
182   Объявляет — const UPCGBaseSubgraphSettings* SubgraphSettings = SubgraphNode ? Cast<const UPCGBaseSubgraphSettings>(SubgraphNode->GetSettings()) : nullptr;
186   Объявляет — const bool bIsRecursiveGraph = Subgraph && (InGraph == Subgraph || Subgraph->Contains(InGraph));
187   Объявляет — bool bIsDynamic = (!SubgraphSettings || SubgraphSettings->IsDynamicGraph());
188   Объявляет — const bool bIsNotDisabled = SubgraphSettings && SubgraphSettings->bEnabled;
190   Ветка препроцессора — #if WITH_EDITOR
191     Обновляет bIsDynamic операцией |= с PCGSystemSwitches::CVarForceDynamicGraphDispatch.GetValueOnAnyThread()
194   Если (Subgraph && !bIsDynamic && bIsNotDisabled && !bIsRecursiveGraph)
196     Объявляет — const FPCGTaskId PreId = NextId++;
200     Объявляет — FPCGStackContext SubgraphStackContext;
202     Объявляет — TArray<FPCGGraphTask> Subtasks = GetCompiledTasks(Subgraph, PCGHiGenGrid::UninitializedGridSize(), SubgraphStackContext, /*bIsTopGraph=*/false);
204     Ветка препроцессора — #if WITH_EDITOR
205       Вызывает Cache.GraphDependenciesLock.Lock()
206       Вызывает Cache.GraphDependencies.AddUnique(Subgraph, InGraph)
207       Вызывает Cache.GraphDependenciesLock.Unlock()
211     Вызывает InOutStackContext.PushFrame(Node)
212     Объявляет — const int32 StackOffset = InOutStackContext.GetNumStacks();
213     Перебор — for (FPCGGraphTask& Subtask : Subtasks)
215       Обновляет Subtask.StackIndex операцией += с StackOffset
217     Вызывает InOutStackContext.AppendStacks(SubgraphStackContext)
218     Вызывает InOutStackContext.PopFrame()
220     Вызывает OffsetNodeIds(Subtasks, NextId, PreId)
221     Обновляет NextId операцией += с Subtasks.Num()
223     Объявляет — const UPCGNode* SubgraphInputNode = Subgraph->GetInputNode();
224     Объявляет — const UPCGNode* SubgraphOutputNode = Subgraph->GetOutputNode();
227     Объявляет — FPCGGraphTask* InputNodeTask = Subtasks.FindByPredicate([SubgraphInputNode](const FPCGGraphTask& Subtask) { return Subtask.Node == SubgraphInputNode; });
231     Объявляет — FPCGGraphTask* OutputNodeTask = Subtasks.FindByPredicate([SubgraphOutputNode](const FPCGGraphTask& Subtask) { return Subtask.Node == SubgraphOutputNode; });
236     Объявляет — FPCGGraphTask& PreTask = CompiledTasks.Emplace_GetRef();
237     Записывает в PreTask.Node значение Node
238     Записывает в PreTask.NodeId значение PreId
239     Записывает в PreTask.StackIndex значение InOutStackContext.GetCurrentStackIndex()
241     Перебор — for (const UPCGPin* InputPin : Node->InputPins)
243       Вызывает check(InputPin)
245       Объявляет — const bool bIsOverrideOrUserParamPin = InputPin->Properties.IsOverrideOrUserParamPin();
246       Объявляет — const bool bIsDatalessPin = InputPin->Properties.IsDatalessPin();
248       Перебор — for (const UPCGEdge* InboundEdge : InputPin->Edges)
250         Если (InboundEdge && InboundEdge->IsValid())
254           Если (bIsOverrideOrUserParamPin || !InputNodeTask)
256             Вызывает PreTask.Inputs.Emplace(IdMapping[InboundEdge->InputPin->Node], InboundEdge->InputPin->Properties, InboundEdge->OutputPin->Properties, /*bInProvideData=*/true)
258           Иначе
260             Вызывает PreTask.Inputs.Emplace(IdMapping[InboundEdge->InputPin->Node], InboundEdge->InputPin->Properties, InboundEdge->OutputPin->Properties, /*bInProvideData=*/false)
261             Вызывает InputNodeTask->Inputs.Emplace(IdMapping[InboundEdge->InputPin->Node], InboundEdge->InputPin->Properties, InboundEdge->OutputPin->Properties, /*bInProvideData=*/!bIsDatalessPin)
264         Иначе
266           Вызывает UE_LOGFMT(LogPCG, Warning, "Invalid inbound edge on subgraph")
272     Если (InputNodeTask)
274       Вызывает InputNodeTask->Inputs.Emplace(PreId,/*InUpstreamPin=*/FPCGGraphTaskInput::NoPin, /*InDownstreamPin=*/FPCGGraphTaskInput::NoPin, /*bInProvideData=*/false)
279     Перебор — for (FPCGGraphTask& Subtask : Subtasks)
281       Если (!Subtask.Node || Subtask.Node->GetOuter() != Subgraph)
283         Переходит к следующей итерации — continue;
288       Объявляет — const UPCGSettings* Settings = Subtask.Node->GetSettings();
289       Объявляет — const bool bRequiresDataFromPreTask = Settings && Settings->RequiresDataFromPreTask();
290       Если (bRequiresDataFromPreTask || Subtask.Inputs.IsEmpty())
292         Вызывает Subtask.Inputs.Emplace(PreId, /*InUpstreamPin=*/FPCGGraphTaskInput::NoPin, /*InDownstreamPin=*/FPCGGraphTaskInput::NoPin, bRequiresDataFromPreTask)
293         Записывает в Subtask.bWasHookedToPreTask значение true
298     Вызывает CompiledTasks.Append(Subtasks)
301     Объявляет — const FPCGTaskId PostId = NextId++;
302     Объявляет — FPCGGraphTask& PostTask = CompiledTasks.Emplace_GetRef();
303     Записывает в PostTask.Node значение Node
304     Записывает в PostTask.NodeId значение PostId
305     Записывает в PostTask.StackIndex значение InOutStackContext.GetCurrentStackIndex()
308     Записывает в PostTask.ElementSource значение EPCGElementSource::Trivial
314     Вызывает PostTask.Inputs.Emplace(PreId, /*InUpstreamPin=*/FPCGGraphTaskInput::NoPin, /*InDownstreamPin=*/FPCGGraphTaskInput::NoPin, /*bInProvideData=*/false)
317     Если (OutputNodeTask)
319       Вызывает PostTask.Inputs.Emplace(OutputNodeTask->NodeId)
322     Вызывает check(!IdMapping.Contains(Node))
323     Вызывает IdMapping.Add(Node, PostId)
325   Иначе
327     Объявляет — const FPCGTaskId NodeId = NextId++;
328     Объявляет — FPCGGraphTask& Task = CompiledTasks.Emplace_GetRef();
329     Записывает в Task.Node значение Node
330     Записывает в Task.NodeId значение NodeId
331     Записывает в Task.StackIndex значение InOutStackContext.GetCurrentStackIndex()
333     Перебор — for (const UPCGPin* InputPin : Node->InputPins)
336       Объявляет — const bool bIsDatalessPin = InputPin->Properties.IsDatalessPin();
337       Перебор — for (const UPCGEdge* InboundEdge : InputPin->Edges)
339         Если (!InboundEdge || !InboundEdge->IsValid())
341           Вызывает UE_LOGFMT(LogPCG, Warning, "Unbound inbound edge")
342           Переходит к следующей итерации — continue;
345         Вызывает check(InboundEdge->OutputPin == InputPin)
346         Если (FPCGTaskId* InboundId = IdMapping.Find(InboundEdge->InputPin->Node))
348           Вызывает Task.Inputs.Emplace(*InboundId, InboundEdge->InputPin->Properties, InputPin->Properties, !bIsDatalessPin)
350         Иначе
352           Вызывает UE_LOGFMT(LogPCG, Error, "Inconsistent node linkage on node '{Node}'", FSoftObjectPath(Node))
353           Возвращает TArray<FPCGGraphTask>()
358     Вызывает check(!IdMapping.Contains(Node))
359     Вызывает IdMapping.Add(Node, NodeId)
363   Перебор — for (const UPCGPin* OutPin : Node->OutputPins)
365     Перебор — for (const UPCGEdge* OutboundEdge : OutPin->Edges)
367       Если (!OutboundEdge || !OutboundEdge->IsValid())
369         Вызывает UE_LOGFMT(LogPCG, Warning, "Unbound outbound edge")
370         Переходит к следующей итерации — continue;
373       Объявляет — const UPCGNode* OutboundNode = OutboundEdge->OutputPin->Node;
374       Вызывает check(OutboundNode)
376       Если (NodeQueue.Contains(OutboundNode))
378         Переходит к следующей итерации — continue;
381       Объявляет — bool bAllPrerequisitesMet = true;
383       Перебор — for (const UPCGPin* OutboundNodeInputPin : OutboundNode->InputPins)
385         Перебор — for (const UPCGEdge* OutboundNodeInboundEdge : OutboundNodeInputPin->Edges)
387           Если (OutboundNodeInboundEdge && OutboundNodeInboundEdge->IsValid())
389             Обновляет bAllPrerequisitesMet операцией &= с IdMapping.Contains(OutboundNodeInboundEdge->InputPin->Node)
394       Если (bAllPrerequisitesMet)
396         Вызывает NodeQueue.Add(OutboundNode)
402 Возвращает CompiledTasks
```

<a id="sym-568118"></a>

## FPCGGraphCompiler::CompileGraph::__anone5695deb0102

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 227 · function

```
FPCGGraphCompiler::CompileGraph::__anone5695deb0102(const FPCGGraphTask& Subtask)
```

Лямбда AST · строки 227–229

```
227 Захват лямбды — [SubgraphInputNode]
228 Возвращает Subtask.Node == SubgraphInputNode
```

<a id="sym-568119"></a>

## FPCGGraphCompiler::CompileGraph::__anone5695deb0202

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 231 · function

```
FPCGGraphCompiler::CompileGraph::__anone5695deb0202(const FPCGGraphTask& Subtask)
```

Лямбда AST · строки 231–233

```
231 Захват лямбды — [SubgraphOutputNode]
232 Возвращает Subtask.Node == SubgraphOutputNode
```

<a id="sym-568120"></a>

## FPCGGraphCompiler::Compile

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 405 · function

```
void FPCGGraphCompiler::Compile(UPCGGraph * InGraph)
```

AST · строки 405–448

```
407 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCompiler::Compile)
409 Объявляет — bool bAlreadyCached = false;
411 Объявляет — PCG::TSharedScopeLock ReadLock(Cache.GraphToTaskMapLock);
412 Записывает в bAlreadyCached значение Cache.GraphToTaskMap.Contains(InGraph)
415 Ветка препроцессора — #if !WITH_EDITOR
417   Объявляет — const UPCGGraphCompilationData* CookedData = InGraph ? InGraph->GetCookedCompilationData().Get() : nullptr;
419   Если (CookedData)
421     Обновляет bAlreadyCached операцией |= с !CookedData->Tasks.IsEmpty()
425 Если (bAlreadyCached)
427   Завершает вызов без значения
432 Объявляет — FPCGTaskId FirstId = 0;
433 Объявляет — FPCGStackContext StackContext;
434 Объявляет — TArray<FPCGGraphTask> CompiledTasks = CompileGraph(InGraph, FirstId, StackContext);
439 Если (!CompiledTasks.IsEmpty())
441   Объявляет — PCG::TUniqueScopeLock WriteLock(Cache.GraphToTaskMapLock);
442   Если (!Cache.GraphToTaskMap.Contains(InGraph))
444     Вызывает Cache.GraphToTaskMap.Add(InGraph, MoveTemp(CompiledTasks))
445     Вызывает Cache.GraphToStackContextMap.Add(InGraph, StackContext)
```

<a id="sym-568121"></a>

## FPCGGraphCompiler::GetPrecompiledTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 450 · function

```
TArray<FPCGGraphTask> FPCGGraphCompiler::GetPrecompiledTasks(const UPCGGraph * InGraph,uint32 GenerationGridSize,FPCGStackContext & OutStackContext,bool bIsTopGraph) const
```

AST · строки 450–475

```
453 Объявляет — PCG::TSharedScopeLock ReadLock(Cache.GraphToTaskMapLock);
455 Объявляет — const TArray<FPCGGraphTask>* ExistingTasks = nullptr;
456 Если (bIsTopGraph)
459   Объявляет — const TMap<uint32, TArray<FPCGGraphTask>>* GridSizeToCompiledGraph = Cache.TopGraphToTaskMap.Find(InGraph);
460   Записывает в ExistingTasks значение GridSizeToCompiledGraph ? GridSizeToCompiledGraph->Find(GenerationGridSize) : nullptr
462   Объявляет — const TMap<uint32, FPCGStackContext>* GridSizeToStackContext = Cache.TopGraphToStackContextMap.Find(InGraph);
463   Объявляет — const FPCGStackContext* ExistingStackContext = GridSizeToStackContext ? GridSizeToStackContext->Find(GenerationGridSize) : nullptr;
464   Записывает в OutStackContext значение ExistingStackContext ? *ExistingStackContext : FPCGStackContext()
467   Вызывает ensure(!ExistingTasks == !ExistingStackContext)
469 Иначе
471   Записывает в ExistingTasks значение Cache.GraphToTaskMap.Find(InGraph)
474 Возвращает ExistingTasks ? *ExistingTasks : TArray<FPCGGraphTask>()
```

<a id="sym-568122"></a>

## FPCGGraphCompiler::GetComputeGraph

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 477 · function

```
UPCGComputeGraph * FPCGGraphCompiler::GetComputeGraph(const UPCGGraph * InGraph,uint32 GridSize,uint32 ComputeGraphIndex)
```

Возвращает результат Cache.GetCompiledComputeGraph с аргументами InGraph, GridSize, ComputeGraphIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает Cache.GetCompiledComputeGraph(InGraph, GridSize, ComputeGraphIndex)
```

<a id="sym-568123"></a>

## FPCGGraphCompiler::ResolveGridSizes

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 482 · function

```
void FPCGGraphCompiler::ResolveGridSizes(uint32 GenerationGrid,const TArray<FPCGGraphTask> & CompiledTasks,const FPCGStackContext & StackContext,uint32 GenerationDefaultGrid,TArray<uint32> & InOutTaskGenerationGrid)
```

AST · строки 482–505

```
489 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCompiler::ResolveGridSizes)
491 Если (CompiledTasks.IsEmpty())
493   Завершает вызов без значения
495 Вызывает check(!InOutTaskGenerationGrid.IsEmpty())
498 Записывает в InOutTaskGenerationGrid[0] значение GenerationGrid
501 Цикл — for (int32 i = 1; i < CompiledTasks.Num(); ++i)
503   Вызывает CalculateGridRecursive(CompiledTasks[i].NodeId, GenerationDefaultGrid, StackContext, CompiledTasks, InOutTaskGenerationGrid)
```

<a id="sym-568124"></a>

## FPCGGraphCompiler::CreateGridLinkages

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 507 · function

```
void FPCGGraphCompiler::CreateGridLinkages(UPCGGraph * InGraph,uint32 InGenerationGrid,TArray<uint32> & InOutTaskGenerationGrid,TArray<FPCGGraphTask> & InOutCompiledTasks,const FPCGStackContext & InStackContext,bool bIsCooking)
```

AST с фрагментами · строки 507–616

```
521 Объявляет — const FPCGStack* CurrentStack = InStackContext.GetStack(InStackContext.GetCurrentStackIndex());
522 Если (InOutCompiledTasks.IsEmpty() || !ensure(CurrentStack))
524   Завершает вызов без значения
527 Объявляет — const int32 NumCompiledTasksBefore = InOutCompiledTasks.Num();
528 Цикл — for (FPCGTaskId TaskId = 0; TaskId < NumCompiledTasksBefore; ++TaskId)
530   Объявляет — const uint32 GraphGenerationGrid = InOutTaskGenerationGrid[TaskId];
532   Цикл — for (int32 InputIndex = 0; InputIndex < InOutCompiledTasks[TaskId].Inputs.Num(); ++InputIndex)
534     Объявляет — const FPCGGraphTaskInput TaskInput = InOutCompiledTasks[TaskId].Inputs[InputIndex];
536     Объявляет — const UPCGPin* UpstreamPin = nullptr;
537     Если (TaskInput.UpstreamPin.IsSet())
539       Если (const UPCGNode* Node = InOutCompiledTasks[TaskInput.TaskId].Node)
541         Записывает в UpstreamPin значение Node->GetOutputPin(TaskInput.UpstreamPin.GetValue().Label)
545     Если (!UpstreamPin)
548       Переходит к следующей итерации — continue;
551     Объявляет — const uint32 InputGraphGenerationGrid = InOutTaskGenerationGrid[TaskInput.TaskId];
554     Если (InputGraphGenerationGrid != PCGHiGenGrid::UninitializedGridSize() && InputGraphGenerationGrid > GraphGenerationGrid)
557       Объявляет — FString ResourceKey;
558       Если (!ensure(CurrentStack->CreateStackFramePath(ResourceKey, UpstreamPin->Node, UpstreamPin)))
560         Переходит к следующей итерации — continue;
564       Объявляет — FPCGGraphTask& LinkTask = InOutCompiledTasks.Emplace_GetRef();
565       Записывает в LinkTask.NodeId значение InOutCompiledTasks.Num() - 1
566       Записывает в LinkTask.StackIndex значение InOutCompiledTasks[TaskId].StackIndex
568       Объявляет — FPCGPinProperties UpstreamPinProps = UpstreamPin->Properties;
571       Если (const UPCGSettings* UpstreamSettings = InOutCompiledTasks[TaskInput.TaskId].Node ? InOutCompiledTasks[TaskInput.TaskId].Node->GetSettings() : nullptr)
573         Записывает в UpstreamPinProps.AllowedTypes значение UpstreamSettings->GetCurrentPinTypesID(UpstreamPin)
578       Объявляет — FPCGPinProperties DownstreamPinProps = UpstreamPinProps;
580       Вызывает LinkTask.Inputs.Emplace(TaskInput.TaskId, UpstreamPinProps, DownstreamPinProps)
582       Объявляет — const uint32 FromGrid = InOutTaskGenerationGrid[TaskInput.TaskId];
583       Объявляет — const uint32 ToGrid = InOutTaskGenerationGrid[TaskId];
585       Ветка препроцессора — #if WITH_EDITOR
586         Если (bIsCooking)
588           Объявляет — TObjectPtr<UPCGGridLinkageSettings> Settings = NewObject<UPCGGridLinkageSettings>(InGraph);
589           Записывает в Settings->FromGrid значение FromGrid
590           Записывает в Settings->ToGrid значение ToGrid
591           Записывает в Settings->GenerationGrid значение InGenerationGrid
592           Записывает в Settings->ResourceKey значение ResourceKey
593           Записывает в Settings->UpstreamPin значение UpstreamPin
595           Записывает в LinkTask.ElementSource значение EPCGElementSource::FromCookedSettings
596           Записывает в LinkTask.CookedSettings значение Settings
598         Фрагмент с неоднозначным синтаксисом — else
601       Записывает в LinkTask.Element значение MakeShared<PCGGraphExecutor::FPCGGridLinkageElement>(FromGrid, ToGrid, InGenerationGrid, ResourceKey, UpstreamPin)
605       Записывает в InOutCompiledTasks[TaskId].Inputs[InputIndex].TaskId значение LinkTask.NodeId
608       Записывает в InOutCompiledTasks[TaskId].Inputs[InputIndex].UpstreamPin значение UpstreamPinProps
612       Вызывает InOutTaskGenerationGrid.Add(FromGrid)
```

<a id="sym-568125"></a>

## FPCGGraphCompiler::CalculateGridRecursive

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 618 · function

```
uint32 FPCGGraphCompiler::CalculateGridRecursive(FPCGTaskId InTaskId,uint32 GenerationDefaultGrid,const FPCGStackContext & InStackContext,const TArray<FPCGGraphTask> & InCompiledTasks,TArray<uint32> & InOutTaskGenerationGrid)
```

AST · строки 618–682

```
625 Если (InOutTaskGenerationGrid[InTaskId] != PCGHiGenGrid::UninitializedGridSize())
627   Возвращает InOutTaskGenerationGrid[InTaskId]
630 Объявляет — const FPCGStack* Stack = InStackContext.GetStack(InCompiledTasks[InTaskId].StackIndex);
631 Вызывает check(Stack)
632 Объявляет — const bool bTopLevelGraph = InCompiledTasks[InTaskId].ParentId == InvalidPCGTaskId;
634 Объявляет — const UPCGNode* Node = InCompiledTasks[InTaskId].Node;
635 Объявляет — const UPCGSettings* Settings = Node ? Node->GetSettings() : nullptr;
636 Объявляет — const UPCGHiGenGridSizeSettings* GridSizeSettings = Cast<UPCGHiGenGridSizeSettings>(Settings);
638 Объявляет — uint32 GridSize = PCGHiGenGrid::UninitializedGridSize();
641 Если (GridSizeSettings && GridSizeSettings->bEnabled && bTopLevelGraph)
643   Записывает в GridSize значение FMath::Min(GenerationDefaultGrid, GridSizeSettings->GetScaledGridSize())
645 Иначе
647   Если (InCompiledTasks[InTaskId].Inputs.IsEmpty())
649     Если (bTopLevelGraph)
652       Записывает в GridSize значение GenerationDefaultGrid
654     Иначе
657       Вызывает check(InCompiledTasks[InTaskId].ParentId != InvalidPCGTaskId)
658       Записывает в GridSize значение CalculateGridRecursive(InCompiledTasks[InTaskId].ParentId, GenerationDefaultGrid, InStackContext, InCompiledTasks, InOutTaskGenerationGrid)
661   Иначе
665     Записывает в GridSize значение PCGHiGenGrid::UnboundedGridSize()
666     Перебор — for (FPCGGraphTaskInput InputTask : InCompiledTasks[InTaskId].Inputs)
668       Объявляет — const uint32 InputGridSize = CalculateGridRecursive(InputTask.TaskId, GenerationDefaultGrid, InStackContext, InCompiledTasks, InOutTaskGenerationGrid);
669       Если (PCGHiGenGrid::IsValidGridSize(InputGridSize))
671         Записывает в GridSize значение FMath::Min(InputGridSize, GridSize)
677 Вызывает ensure(GridSize != PCGHiGenGrid::UninitializedGridSize())
679 Записывает в InOutTaskGenerationGrid[InTaskId] значение GridSize
681 Возвращает GridSize
```

<a id="sym-568126"></a>

## FPCGGraphCompiler::CalculateStaticallyActiveRecursive

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 684 · function

```
bool FPCGGraphCompiler::CalculateStaticallyActiveRecursive(FPCGTaskId InTaskId,const TArray<FPCGGraphTask> & InCompiledTasks,TMap<FPCGTaskId,bool> & InOutTaskIdToActiveFlag)
```

AST · строки 684–817

```
686 Если (const bool* bEntry = InOutTaskIdToActiveFlag.Find(InTaskId))
688   Возвращает *bEntry
691 Объявляет — const UPCGNode* Node = InCompiledTasks[InTaskId].Node;
694 Если (InCompiledTasks[InTaskId].ParentId != InvalidPCGTaskId)
696   Объявляет — const bool bParentActive = CalculateStaticallyActiveRecursive(InCompiledTasks[InTaskId].ParentId, InCompiledTasks, InOutTaskIdToActiveFlag);
698   Если (!bParentActive || (Node && Node->GetSettings() && Node->GetSettings()->IsA<UPCGGraphInputOutputSettings>()))
700     Вызывает InOutTaskIdToActiveFlag.Add(InTaskId, bParentActive)
701     Возвращает bParentActive
705 Если (!Node)
707   Вызывает InOutTaskIdToActiveFlag.Add(InTaskId, true)
708   Возвращает true
713 Если (UPCGSubgraphSettings* SubgraphSettings = Cast<UPCGSubgraphSettings>(Node->GetSettings()))
715   Объявляет — FPCGTaskId TentativeSubgraphInputId = InCompiledTasks[InTaskId].Inputs.IsEmpty() ? InvalidPCGTaskId : InCompiledTasks[InTaskId].Inputs[0].TaskId;
717   Если (!SubgraphSettings->IsDynamicGraph() && TentativeSubgraphInputId != InvalidPCGTaskId && InCompiledTasks[TentativeSubgraphInputId].Node == Node)
719     Объявляет — const bool bSubgraphInputActive = CalculateStaticallyActiveRecursive(TentativeSubgraphInputId, InCompiledTasks, InOutTaskIdToActiveFlag);
721     Вызывает InOutTaskIdToActiveFlag.Add(InTaskId, bSubgraphInputActive)
722     Возвращает bSubgraphInputActive
726 Объявляет — TArray<FName, TInlineAllocator<8>> PinsRequiringActiveConnection;
729 Объявляет — bool bHasAnyNonAdvancedPins = false;
731 Перебор — for (UPCGPin* InputPin : Node->GetInputPins())
733   Если (!InputPin)
735     Переходит к следующей итерации — continue;
738   Если (!InputPin->Properties.IsAdvancedPin())
740     Записывает в bHasAnyNonAdvancedPins значение true
742     Если (Node->IsInputPinRequiredByExecution(InputPin))
744       Вызывает PinsRequiringActiveConnection.AddUnique(InputPin->Properties.Label)
749 Объявляет — bool bHasAnyNonAdvancedInputs = false;
750 Объявляет — bool bHasAnyActiveNonAdvancedInput = false;
752 Перебор — for (const FPCGGraphTaskInput& Input : InCompiledTasks[InTaskId].Inputs)
755   Если (Input.DownstreamPin.IsSet() && Input.DownstreamPin.GetValue().IsAdvancedPin())
757     Переходит к следующей итерации — continue;
760   Записывает в bHasAnyNonAdvancedInputs значение true
763   Объявляет — bool bInputActive = true;
766   Если (Input.UpstreamPin.IsSet())
768     Объявляет — const UPCGNode* UpstreamNode = InCompiledTasks[Input.TaskId].Node;
769     Если (const UPCGSettings* UpstreamSettings = UpstreamNode ? UpstreamNode->GetSettings() : nullptr)
771       Обновляет bInputActive операцией &= с UpstreamSettings->IsPinStaticallyActive(Input.UpstreamPin.GetValue().Label)
775   Если (bInputActive)
777     Обновляет bInputActive операцией &= с CalculateStaticallyActiveRecursive(Input.TaskId, InCompiledTasks, InOutTaskIdToActiveFlag)
780   Если (bInputActive)
782     Записывает в bHasAnyActiveNonAdvancedInput значение true
784     Если (Input.DownstreamPin.IsSet())
787       Вызывает PinsRequiringActiveConnection.Remove(Input.DownstreamPin.GetValue().Label)
792 Объявляет — const UPCGSettings* Settings = Node->GetSettings();
793 Объявляет — const bool bCanCullIfUnwired = Settings && Settings->CanCullTaskIfUnwired();
795 Объявляет — bool bActive = true;
797 Если (!PinsRequiringActiveConnection.IsEmpty())
800   Записывает в bActive значение false
802 Иначе
802   Если (bCanCullIfUnwired)
805     Записывает в bActive значение !(bHasAnyNonAdvancedPins && !bHasAnyActiveNonAdvancedInput)
807   Иначе
807     Если (bHasAnyNonAdvancedInputs)
811       Записывает в bActive значение bHasAnyActiveNonAdvancedInput || InCompiledTasks[InTaskId].Inputs.IsEmpty()
814 Вызывает InOutTaskIdToActiveFlag.Add(InTaskId, bActive)
816 Возвращает bActive
```

<a id="sym-568127"></a>

## FPCGGraphCompiler::CullTasksStaticInactive

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 819 · function

```
void FPCGGraphCompiler::CullTasksStaticInactive(TArray<FPCGGraphTask> & InOutCompiledTasks)
```

AST · строки 819–842

```
821 Если (InOutCompiledTasks.IsEmpty())
823   Завершает вызов без значения
826 Объявляет — TMap<FPCGTaskId, bool> NodeIdToActiveFlag;
828 Вызывает NodeIdToActiveFlag.Add(InOutCompiledTasks[0].NodeId, true)
830 Цикл — for (int i = 1; i < InOutCompiledTasks.Num(); ++i)
833   Вызывает CalculateStaticallyActiveRecursive(InOutCompiledTasks[i].NodeId, InOutCompiledTasks, NodeIdToActiveFlag)
836 Объявляет — auto ShouldCull = [&NodeIdToActiveFlag](const FPCGGraphTask& InTask) { const bool* bActive = NodeIdToActiveFlag.Find(InTask.NodeId); return bActive && !*bActive; };
841 Вызывает CullTasks(InOutCompiledTasks, /*bAddPassthroughWires=*/false, ShouldCull)
```

<a id="sym-568128"></a>

## FPCGGraphCompiler::CullTasksStaticInactive::__anone5695deb0302

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 837 · function

```
FPCGGraphCompiler::CullTasksStaticInactive::__anone5695deb0302(const FPCGGraphTask& InTask)
```

Лямбда AST · строки 837–840

```
836 Захват лямбды — [&NodeIdToActiveFlag]
838 Объявляет — const bool* bActive = NodeIdToActiveFlag.Find(InTask.NodeId);
839 Возвращает bActive && !*bActive
```

<a id="sym-568129"></a>

## FPCGGraphCompiler::CullTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 844 · function

```
void FPCGGraphCompiler::CullTasks(TArray<FPCGGraphTask> & InOutCompiledTasks,bool bAddPassthroughWires,TFunctionRef<bool (const FPCGGraphTask &)> CullTask,TArray<FPCGTaskId> * OutOptionalOldIdToNewIdMap)
```

AST · строки 844–965

```
846 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCompiler::CullTasks)
849 Если (InOutCompiledTasks.Num() < 2)
851   Завершает вызов без значения
854 Объявляет — TArray<FPCGTaskId> OldIdToNewId;
855 Вызывает OldIdToNewId.SetNumUninitialized(InOutCompiledTasks.Num())
858 Записывает в OldIdToNewId[0] значение 0
859 Цикл — for (int TaskIndex = 1; TaskIndex < InOutCompiledTasks.Num(); ++TaskIndex)
861   Записывает в OldIdToNewId[TaskIndex] значение CullTask(InOutCompiledTasks[TaskIndex]) ? InvalidPCGTaskId : 0
865 Если (bAddPassthroughWires)
867   Цикл — for (int TaskIndex = 1; TaskIndex < InOutCompiledTasks.Num(); ++TaskIndex)
869     Объявляет — FPCGGraphTask& Task = InOutCompiledTasks[TaskIndex];
870     Если (!Task.Node || Task.Node->GetInputPins().IsEmpty())
872       Переходит к следующей итерации — continue;
875     Объявляет — int InputIndex = 0;
876     Цикл с условием — while (InputIndex < Task.Inputs.Num())
878       Объявляет — const FPCGTaskId InputTaskId = Task.Inputs[InputIndex].TaskId;
881       Если (OldIdToNewId[InputTaskId] == InvalidPCGTaskId)
883         Объявляет — const FPCGGraphTask& CulledInputTask = InOutCompiledTasks[InputTaskId];
884         Если (CulledInputTask.Node && CulledInputTask.Node->GetInputPins().Num() > 1)
886           Вызывает ensureMsgf(false, TEXT("Task culling currently only supports nodes with a single input pin which are trivial to unwire."))
887           Переходит к следующей итерации — continue;
891         Вызывает Task.Inputs.Insert(CulledInputTask.Inputs, InputIndex + 1)
893         Объявляет — const int NewWireCount = CulledInputTask.Inputs.Num();
894         Цикл — for (int I = 0; I < NewWireCount; ++I)
896           Записывает в Task.Inputs[InputIndex + 1 + I].DownstreamPin значение Task.Inputs[InputIndex].DownstreamPin
900         Обновляет InputIndex операцией += с NewWireCount
903       Операция — ++InputIndex
909 Объявляет — int WriteIndex = 1;
910 Объявляет — int ReadIndex = 1;
911 Цикл с условием — while (ReadIndex < InOutCompiledTasks.Num())
914   Если (OldIdToNewId[ReadIndex] != InvalidPCGTaskId)
916     Если (WriteIndex != ReadIndex)
918       Записывает в InOutCompiledTasks[WriteIndex] значение MoveTemp(InOutCompiledTasks[ReadIndex])
919       Записывает в InOutCompiledTasks[WriteIndex].NodeId значение WriteIndex
922     Записывает в OldIdToNewId[ReadIndex] значение WriteIndex
923     Операция — ++WriteIndex
926   Операция — ++ReadIndex
929 Вызывает InOutCompiledTasks.SetNum(WriteIndex)
931 Перебор — for (FPCGGraphTask& Task : InOutCompiledTasks)
934   Цикл — for (int InputIndex = Task.Inputs.Num() - 1; InputIndex >= 0; --InputIndex)
936     Объявляет — const FPCGTaskId InputTaskId = Task.Inputs[InputIndex].TaskId;
937     Объявляет — const FPCGTaskId Remap = OldIdToNewId[InputTaskId];
938     Если (Remap != InvalidPCGTaskId)
940       Записывает в Task.Inputs[InputIndex].TaskId значение Remap
942     Иначе
944       Вызывает Task.Inputs.RemoveAt(InputIndex)
949   Если (Task.ParentId != InvalidPCGTaskId)
951     Объявляет — const FPCGTaskId RemappedParentId = OldIdToNewId[Task.ParentId];
953     Вызывает ensure(RemappedParentId != InvalidPCGTaskId)
956     Записывает в Task.ParentId значение RemappedParentId
961 Если (OutOptionalOldIdToNewIdMap)
963   Записывает в *OutOptionalOldIdToNewIdMap значение MoveTemp(OldIdToNewId)
```

<a id="sym-568130"></a>

## FPCGGraphCompiler::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 967 · function

```
void FPCGGraphCompiler::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 967–983

```
969 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCPGGraphCompiler::AddReferencedObjects)
971 Объявляет — PCG::TSharedScopeLock ReadLock(Cache.GraphToTaskMapLock);
973 Перебор — for (TPair<UPCGGraph*, TMap<uint32, TArray<TObjectPtr<UPCGComputeGraph>>>>& GraphToGridSizes : Cache.TopGraphToComputeGraphMap)
975   Перебор — for (TPair<uint32, TArray<TObjectPtr<UPCGComputeGraph>>>& GridSizeToComputeGraphs : GraphToGridSizes.Value)
977     Перебор — for (TObjectPtr<UPCGComputeGraph>& ComputeGraph : GridSizeToComputeGraphs.Value)
979       Вызывает Collector.AddReferencedObject(ComputeGraph)
```

<a id="sym-568131"></a>

## FPCGGraphCompiler::VisitTasksInExecutionOrder

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 985 · function

```
bool FPCGGraphCompiler::VisitTasksInExecutionOrder(const TArray<FPCGGraphTask> & InTasks,const TMap<FPCGTaskId,TArray<FPCGTaskId>> & InTaskToTaskSuccessors,const TFunction<bool (FPCGTaskId)> & InVisitor)
```

AST · строки 985–1052

```
988 Объявляет — TArray<FPCGTaskId> ReadyTaskIds;
989 Объявляет — TSet<FPCGTaskId> RemainingTaskIds;
990 Вызывает ReadyTaskIds.Reserve(InTasks.Num())
991 Вызывает RemainingTaskIds.Reserve(InTasks.Num())
994 Цикл — for (FPCGTaskId TaskId = 0; TaskId < InTasks.Num(); ++TaskId)
996   Если (InTasks[TaskId].Inputs.IsEmpty())
998     Вызывает ReadyTaskIds.Add(TaskId)
1000   Иначе
1002     Вызывает RemainingTaskIds.Add(TaskId)
1007 Цикл с условием — while (!ReadyTaskIds.IsEmpty() || !RemainingTaskIds.IsEmpty())
1009   Объявляет — FPCGTaskId ReadyTaskId = ReadyTaskIds.Pop();
1011   Если (!InVisitor(ReadyTaskId))
1013     Возвращает false
1017   Объявляет — const TArray<FPCGTaskId>* Successors = InTaskToTaskSuccessors.Find(ReadyTaskId);
1018   Если (!Successors)
1020     Переходит к следующей итерации — continue;
1023   Перебор — for (FPCGTaskId Successor : *Successors)
1025     Объявляет — const bool bSuccessorQueued = ReadyTaskIds.Contains(Successor);
1028     Вызывает check(bSuccessorQueued || RemainingTaskIds.Contains(Successor))
1030     Если (!bSuccessorQueued)
1032       Объявляет — bool bSuccessorReady = true;
1033       Перебор — for (const FPCGGraphTaskInput& Input : InTasks[Successor].Inputs)
1035         Если (ReadyTaskIds.Contains(Input.TaskId) || RemainingTaskIds.Contains(Input.TaskId))
1037           Записывает в bSuccessorReady значение false
1038           Выходит из ближайшего цикла или switch — break;
1042       Если (bSuccessorReady)
1044         Вызывает ReadyTaskIds.Add(Successor)
1045         Вызывает RemainingTaskIds.Remove(Successor)
1051 Возвращает true
```

<a id="sym-568132"></a>

## FPCGGraphCompiler::PostCullStackCleanup

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 1054 · function

```
void FPCGGraphCompiler::PostCullStackCleanup(TArray<FPCGGraphTask> & InCompiledTasks,FPCGStackContext & InOutStackContext)
```

AST · строки 1054–1095

```
1057 Объявляет — TArray<int32> ActiveStackIDs;
1058 Перебор — for (FPCGGraphTask& Task : InCompiledTasks)
1060   Вызывает ActiveStackIDs.AddUnique(Task.StackIndex)
1063 Если (ActiveStackIDs.Num() < InOutStackContext.GetNumStacks())
1066   Объявляет — TArray<int> RemovedCounts;
1067   Вызывает RemovedCounts.SetNumZeroed(InOutStackContext.GetNumStacks())
1070   Объявляет — TArray<FPCGStack>& Stacks = InOutStackContext.GetStacksMutable();
1071   Цикл — for (int StackIndex = Stacks.Num() - 1; StackIndex >= 0; --StackIndex)
1073     Если (!ActiveStackIDs.Contains(StackIndex))
1075       Вызывает Stacks.RemoveAt(StackIndex)
1076       Записывает в RemovedCounts[StackIndex] значение 1
1081   Цикл — for (int Index = 1; Index < RemovedCounts.Num(); ++Index)
1083     Обновляет RemovedCounts[Index] операцией += с RemovedCounts[Index - 1]
1087   Перебор — for (FPCGGraphTask& Task : InCompiledTasks)
1089     Если (ensure(RemovedCounts.IsValidIndex(Task.StackIndex)))
1091       Обновляет Task.StackIndex операцией -= с RemovedCounts[Task.StackIndex]
```

<a id="sym-568133"></a>

## FPCGGraphCompiler::CalculateDynamicActivePinDependencies

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 1097 · function

```
void FPCGGraphCompiler::CalculateDynamicActivePinDependencies(FPCGTaskId InTaskId,TArray<FPCGGraphTask> & InOutCompiledTasks)
```

AST · строки 1097–1244

```
1099 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCompiler::CalculateDynamicActivePinDependencies)
1101 Если (!ensure(InOutCompiledTasks.IsValidIndex(InTaskId)))
1103   Завершает вызов без значения
1106 Объявляет — auto LogTooManyOutputPinsWarning = [](const UPCGNode* InUpstreamNode) { UE_LOGFMT(LogPCG, Warning, "Number of output pins ({OutputPinCount}) on node {NodeName} exceeded maximum limit ({Limit}) for dynamic node culling. " "Dynamic culling will not function for this node's output pins.", InUpstreamNode->GetOutputPins().Num(), InUpstreamNode->GetName(), PCGPinIdHelpers::MaxOutputPins); };
1113 Объявляет — const UPCGNode* Node = InOutCompiledTasks[InTaskId].Node;
1117 Объявляет — TMap<FName, FPCGPinDependencyExpression> InputPinLabelToPinDependency;
1119 Перебор — for (const FPCGGraphTaskInput& Input : InOutCompiledTasks[InTaskId].Inputs)
1121   Если (!Input.DownstreamPin.IsSet())
1123     Переходит к следующей итерации — continue;
1126   Если (Node)
1128     Объявляет — const UPCGPin* InputPin = Node->GetInputPin(Input.DownstreamPin.GetValue().Label);
1131     Если (!InputPin || !Node->IsInputPinRequiredByExecution(InputPin))
1133       Переходит к следующей итерации — continue;
1136   Иначе
1142     Если (!Input.DownstreamPin.GetValue().IsRequiredPin())
1144       Переходит к следующей итерации — continue;
1148   Объявляет — const UPCGNode* UpstreamNode = InOutCompiledTasks[Input.TaskId].Node;
1149   Если (!UpstreamNode)
1151     Переходит к следующей итерации — continue;
1154   Если (UpstreamNode->GetOutputPins().Num() > PCGPinIdHelpers::MaxOutputPins)
1156     Вызывает LogTooManyOutputPinsWarning(UpstreamNode)
1157     Переходит к следующей итерации — continue;
1160   Объявляет — const int PinIndex = UpstreamNode->GetOutputPins().IndexOfByPredicate([&Input](const UPCGPin* InPin) { return InPin->Properties == Input.UpstreamPin; });
1165   Если (PinIndex != INDEX_NONE)
1167     Вызывает check(PinIndex < PCGPinIdHelpers::MaxOutputPins)
1169     Объявляет — FPCGPinDependencyExpression& PinDependency = InputPinLabelToPinDependency.FindOrAdd(Input.DownstreamPin.GetValue().Label);
1170     Вызывает PinDependency.AddPinDependency(PCGPinIdHelpers::NodeIdAndPinIndexToPinId(Input.TaskId, PinIndex))
1176 Объявляет — FPCGPinDependencyExpression PinDependency;
1178 Если (!InputPinLabelToPinDependency.IsEmpty())
1182   Перебор — for (TPair<FName, FPCGPinDependencyExpression>& PinExpression : InputPinLabelToPinDependency)
1184     Вызывает PinDependency.AppendUsingConjunction(PinExpression.Value)
1187 Иначе
1190   Объявляет — const bool bTreatAdvancedPinsAsNormal = (Node && Cast<UPCGGraphInputOutputSettings>(Node->GetSettings()) && !Cast<UPCGGraphInputOutputSettings>(Node->GetSettings())->IsInput());
1195   Перебор — for (const FPCGGraphTaskInput& Input : InOutCompiledTasks[InTaskId].Inputs)
1197     Если (Input.DownstreamPin.IsSet() && Input.DownstreamPin.GetValue().IsAdvancedPin() && !bTreatAdvancedPinsAsNormal)
1200       Переходит к следующей итерации — continue;
1203     Если (Input.UpstreamPin.IsSet())
1206       Объявляет — const UPCGNode* UpstreamNode = InOutCompiledTasks[Input.TaskId].Node;
1207       Если (!UpstreamNode)
1212         Вызывает PinDependency.AddPinDependency(PCGPinIdHelpers::NodeIdToPinId(Input.TaskId))
1214       Иначе
1216         Если (UpstreamNode->GetOutputPins().Num() > PCGPinIdHelpers::MaxOutputPins)
1218           Вызывает LogTooManyOutputPinsWarning(UpstreamNode)
1219           Переходит к следующей итерации — continue;
1222         Объявляет — const int PinIndex = UpstreamNode->GetOutputPins().IndexOfByPredicate([&Input](const UPCGPin* InPin) { return InPin->Properties.Label == Input.UpstreamPin.GetValue().Label; });
1227         Если (PinIndex != INDEX_NONE)
1229           Вызывает check(PinIndex < PCGPinIdHelpers::MaxOutputPins)
1231           Вызывает PinDependency.AddPinDependency(PCGPinIdHelpers::NodeIdAndPinIndexToPinId(Input.TaskId, PinIndex))
1235     Иначе
1238       Вызывает PinDependency.AddPinDependency(PCGPinIdHelpers::NodeIdToPinId(Input.TaskId))
1243 Записывает в InOutCompiledTasks[InTaskId].PinDependency значение MoveTemp(PinDependency)
```

<a id="sym-568134"></a>

## FPCGGraphCompiler::CalculateDynamicActivePinDependencies::__anone5695deb0402

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 1107 · function

```
FPCGGraphCompiler::CalculateDynamicActivePinDependencies::__anone5695deb0402(const UPCGNode* InUpstreamNode)
```

Лямбда AST · строки 1107–1111

```
1106 Захват лямбды — []
1108 Вызывает UE_LOGFMT(LogPCG, Warning, "Number of output pins ({OutputPinCount}) on node {NodeName} exceeded maximum limit ({Limit}) for dynamic node culling. " "Dynamic culling will not function for this node's output pins.", InUpstreamNode->GetOutputPins().Num(), InUpstreamNode->GetName(), PCGPinIdHelpers::MaxOutputPins)
```

<a id="sym-568135"></a>

## FPCGGraphCompiler::CalculateDynamicActivePinDependencies::__anone5695deb0502

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 1161 · function

```
FPCGGraphCompiler::CalculateDynamicActivePinDependencies::__anone5695deb0502(const UPCGPin* InPin)
```

Лямбда AST · строки 1161–1163

```
1160 Захват лямбды — [&Input]
1162 Возвращает InPin->Properties == Input.UpstreamPin
```

<a id="sym-568136"></a>

## FPCGGraphCompiler::CalculateDynamicActivePinDependencies::__anone5695deb0602

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 1223 · function

```
FPCGGraphCompiler::CalculateDynamicActivePinDependencies::__anone5695deb0602(const UPCGPin* InPin)
```

Лямбда AST · строки 1223–1225

```
1222 Захват лямбды — [&Input]
1224 Возвращает InPin->Properties.Label == Input.UpstreamPin.GetValue().Label
```

<a id="sym-568137"></a>

## FPCGGraphCompiler::GetCompiledTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 1246 · function

```
TArray<FPCGGraphTask> FPCGGraphCompiler::GetCompiledTasks(UPCGGraph * InGraph,uint32 GenerationGridSize,FPCGStackContext & OutStackContext,bool bIsTopGraph)
```

AST · строки 1246–1313

```
1248 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCompiler::GetCompiledTasks)
1249 Вызывает UE_LOG_CONTEXT("PCGGraph", FSoftObjectPath(InGraph))
1251 Ветка препроцессора — #if !WITH_EDITOR
1253   Если (InGraph)
1255     Если (UPCGGraphCompilationData* CookedData = InGraph->GetCookedCompilationData())
1257       Объявляет — FPCGGraphTasks* CookedTasks = CookedData->Tasks.Find(GenerationGridSize);
1258       Объявляет — const FPCGStackContext* CookedStackContext = CookedData->StackContexts.Find(GenerationGridSize);
1260       Если (CookedTasks && CookedStackContext)
1262         Перебор — for (FPCGGraphTask& GraphTask : CookedTasks->GraphTasks)
1264           Вызывает GraphTask.LoadCookedData()
1267         Записывает в OutStackContext значение *CookedStackContext
1268         Возвращает CookedTasks->GraphTasks
1274 Объявляет — TArray<FPCGGraphTask> CompiledTasks;
1276 Если (bIsTopGraph)
1279   Вызывает CompileTopGraph(InGraph, GenerationGridSize)
1282   Объявляет — PCG::TSharedScopeLock ReadLock(Cache.GraphToTaskMapLock);
1283   Объявляет — const TMap<uint32, TArray<FPCGGraphTask>>* GridSizeToCompiledGraph = Cache.TopGraphToTaskMap.Find(InGraph);
1284   Объявляет — const TArray<FPCGGraphTask>* Tasks = GridSizeToCompiledGraph ? GridSizeToCompiledGraph->Find(GenerationGridSize) : nullptr;
1286   Объявляет — const TMap<uint32, FPCGStackContext>* GridSizeToStackContext = Cache.TopGraphToStackContextMap.Find(InGraph);
1287   Объявляет — const FPCGStackContext* StackContext = GridSizeToStackContext ? GridSizeToStackContext->Find(GenerationGridSize) : nullptr;
1290   Вызывает ensure(!Tasks == !StackContext)
1292   Если (Tasks && StackContext)
1294     Записывает в CompiledTasks значение *Tasks
1295     Записывает в OutStackContext значение *StackContext
1298 Иначе
1301   Вызывает Compile(InGraph)
1304   Объявляет — PCG::TSharedScopeLock ReadLock(Cache.GraphToTaskMapLock);
1305   Если (TArray<FPCGGraphTask>* Tasks = Cache.GraphToTaskMap.Find(InGraph))
1307     Записывает в CompiledTasks значение *Tasks
1308     Записывает в OutStackContext значение Cache.GraphToStackContextMap[InGraph]
1312 Возвращает CompiledTasks
```

<a id="sym-568138"></a>

## FPCGGraphCompiler::OffsetNodeIds

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 1315 · function

```
void FPCGGraphCompiler::OffsetNodeIds(TArray<FPCGGraphTask> & Tasks,FPCGTaskId Offset,FPCGTaskId ParentId)
```

AST · строки 1315–1337

```
1317 Перебор — for (FPCGGraphTask& Task : Tasks)
1319   Обновляет Task.NodeId операцией += с Offset
1321   Если (Task.ParentId == InvalidPCGTaskId)
1323     Записывает в Task.ParentId значение ParentId
1325   Иначе
1327     Обновляет Task.ParentId операцией += с Offset
1330   Перебор — for (FPCGGraphTaskInput& Input : Task.Inputs)
1332     Обновляет Input.TaskId операцией += с Offset
1335   Вызывает Task.PinDependency.OffsetNodeIds(Offset)
```

<a id="sym-568139"></a>

## FPCGGraphCompiler::CompileTopGraph

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 1339 · function

```
void FPCGGraphCompiler::CompileTopGraph(UPCGGraph * InGraph,uint32 GenerationGridSize)
```

AST с фрагментами · строки 1339–1573

```
1341 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCompiler::CompileTopGraph)
1342 Объявляет — bool bAlreadyCached = false;
1345 Объявляет — PCG::TSharedScopeLock ReadLock(Cache.GraphToTaskMapLock);
1346 Объявляет — const TMap<uint32, TArray<FPCGGraphTask>>* GridSizeToCompiledGraph = Cache.TopGraphToTaskMap.Find(InGraph);
1347 Записывает в bAlreadyCached значение GridSizeToCompiledGraph && GridSizeToCompiledGraph->Contains(GenerationGridSize)
1350 Если (bAlreadyCached)
1352   Завершает вызов без значения
1355 Вызывает UE_LOGF(LogPCG, Verbose, "FPCGGraphCompiler::CompileTopGraph '%ls' grid: %u", *InGraph->GetName(), GenerationGridSize)
1358 Объявляет — FPCGStackContext StackContext;
1359 Объявляет — TArray<FPCGGraphTask> CompiledTasks = GetCompiledTasks(InGraph, GenerationGridSize, StackContext, /*bIsTopGraph=*/false);
1362 Если (CompiledTasks.Num() == 0)
1364   Завершает вызов без значения
1367 Если (PCGGraphCompiler::CVarEnableTaskStaticCulling.GetValueOnAnyThread())
1369   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TaskStaticCulling)
1373   Объявляет — auto RerouteCullTasks = [](const FPCGGraphTask& InTask) -> bool { if (const UPCGRerouteSettings* Settings = InTask.Node ? Cast<UPCGRerouteSettings>(InTask.Node->GetSettings()) : nullptr) { return InTask.Node->HasInboundEdges() && !Settings->bDebug; } else { return false; } };
1385   Вызывает CullTasks(CompiledTasks, /*bAddPassthroughWires=*/true, RerouteCullTasks)
1388   Вызывает CullTasksStaticInactive(CompiledTasks)
1392   Если (InGraph->IsHierarchicalGenerationEnabled() && GenerationGridSize != PCGHiGenGrid::UninitializedGridSize())
1394     Объявляет — const uint32 DefaultGrid = InGraph->GetDefaultGridSize();
1397     Объявляет — TArray<uint32> TaskGenerationGrid;
1398     Вызывает TaskGenerationGrid.SetNumZeroed(CompiledTasks.Num())
1399     Вызывает ResolveGridSizes(GenerationGridSize, CompiledTasks, StackContext, DefaultGrid, TaskGenerationGrid)
1402     Вызывает CreateGridLinkages(InGraph, GenerationGridSize, TaskGenerationGrid, CompiledTasks, StackContext, bIsCooking)
1405     Вызывает CullTasks(CompiledTasks, /*bAddPassthroughWires=*/false, [GenerationGridSize, &TaskGenerationGrid](const FPCGGraphTask& InTask) { const uint32 TaskGridSize = TaskGenerationGrid[InTask.NodeId]; if (TaskGridSize == PCGHiGenGrid::UninitializedGridSize()) { // Don't cull if no grid size set. return false; } if (InTask.Element && InTask.Element->IsGridLinkage()) // Non-cooking case { PCGGraphExecutor::FPCGGridLinkageElement* LinkElement = static_cast<PCGGraphExecutor::FPCGGridLinkageElement*>(InTask.Element.Get()); return LinkElement->GetFromGridSize() != GenerationGridSize && LinkElement->GetToGridSize() != GenerationGridSize; } else if (const UPCGGridLinkageSettings* GridLinkSettings = Cast<UPCGGridLinkageSettings>(InTask.CookedSettings)) // Cooking case { return GridLinkSettings->FromGrid != GenerationGridSize && GridLinkSettings->ToGrid != GenerationGridSize; } else { return TaskGridSize != GenerationGridSize; } })
1432 Ветка препроцессора — #if WITH_EDITOR
1433   Если (PCGGraphCompiler::CVarEnableGPUExecution.GetValueOnAnyThread())
1435     Вызывает FPCGGraphCompilerGPU::CreateGPUNodes(*this, InGraph, GenerationGridSize, CompiledTasks)
1437   Фрагмент с неоднозначным синтаксисом — else
1443 Объявляет — int CountBefore = CompiledTasks.Num();
1445 Вызывает CullTasks(CompiledTasks, /*bAddPassthroughWires=*/false, [](const FPCGGraphTask& InTask) { const UPCGSettings* Settings = InTask.Node ? InTask.Node->GetSettings() : nullptr; return Settings && Settings->ShouldExecuteOnGPU(); })
1451 Если (CountBefore > CompiledTasks.Num())
1453   Вызывает UE_LOGFMT(LogPCG, Warning, "One or more GPU nodes were culled from the graph!")
1459 Вызывает PostCullStackCleanup(CompiledTasks, StackContext)
1468 Цикл — for (int TaskIndex = 0; TaskIndex < CompiledTasks.Num(); ++TaskIndex)
1471   Вызывает CalculateDynamicActivePinDependencies(CompiledTasks[TaskIndex].NodeId, CompiledTasks)
1475 Объявляет — TSet<PCGGraphCompiler::FTaskInputOrigin> SeenInputs;
1476 Цикл — for (int TaskIndex = 0; TaskIndex < CompiledTasks.Num(); ++TaskIndex)
1478   Перебор — for (FPCGGraphTaskInput& TaskInput : CompiledTasks[TaskIndex].Inputs)
1480     Объявляет — PCGGraphCompiler::FTaskInputOrigin InputOrigin(&TaskInput);
1481     Если (!InputOrigin.TaskInput || !InputOrigin.TaskInput->bProvideData)
1483       Переходит к следующей итерации — continue;
1486     Если (PCGGraphCompiler::FTaskInputOrigin* It = SeenInputs.Find(InputOrigin))
1488       Вызывает check(It->TaskInput)
1489       Записывает в It->TaskInput->bIsUsedMultipleTimes значение true
1490       Записывает в TaskInput.bIsUsedMultipleTimes значение true
1492     Иначе
1498       Объявляет — const FPCGGraphTask* InputTask = CompiledTasks.IsValidIndex(TaskInput.TaskId) ? &CompiledTasks[TaskInput.TaskId] : nullptr;
1499       Объявляет — const bool bCrossBoundaries = InputTask && InputTask->IsGridLinkage();
1500       Записывает в TaskInput.bIsUsedMultipleTimes значение bCrossBoundaries
1501       Вызывает SeenInputs.Emplace(std::move(InputOrigin))
1506 Объявляет — const int TaskNum = CompiledTasks.Num();
1507 Объявляет — const FPCGTaskId PreExecuteTaskId = FPCGTaskId(TaskNum);
1508 Объявляет — const FPCGTaskId PostExecuteTaskId = PreExecuteTaskId + 1;
1510 Объявляет — FPCGGraphTask& PreExecuteTask = CompiledTasks.Emplace_GetRef();
1511 Записывает в PreExecuteTask.ElementSource значение EPCGElementSource::Trivial
1512 Записывает в PreExecuteTask.NodeId значение PreExecuteTaskId
1514 Цикл — for (int TaskIndex = 0; TaskIndex < TaskNum; ++TaskIndex)
1516   Объявляет — FPCGGraphTask& Task = CompiledTasks[TaskIndex];
1517   Объявляет — const UPCGSettings* Settings = Task.Node ? Task.Node->GetSettings() : nullptr;
1518   Объявляет — const bool bRequiresDataFromPreTask = Settings && Settings->RequiresDataFromPreTask();
1521   Если (!Task.bWasHookedToPreTask && (Task.Inputs.IsEmpty() || bRequiresDataFromPreTask))
1523     Вызывает Task.Inputs.Emplace(PreExecuteTaskId, /*InUpstreamPin=*/FPCGGraphTaskInput::NoPin, /*InDownstreamPin=*/FPCGGraphTaskInput::NoPin, bRequiresDataFromPreTask)
1524     Записывает в Task.bWasHookedToPreTask значение true
1527   Записывает в Task.CompiledTaskId значение Task.NodeId
1530 Объявляет — FPCGGraphTask& PostExecuteTask = CompiledTasks.Emplace_GetRef();
1531 Записывает в PostExecuteTask.ElementSource значение EPCGElementSource::TrivialPostGraph
1532 Записывает в PostExecuteTask.NodeId значение PostExecuteTaskId
1538 Объявляет — TSet<FPCGTaskId> TasksWithSuccessors;
1539 Объявляет — const UPCGNode* GraphOutputNode = InGraph->GetOutputNode();
1541 Цикл — for (int TaskIndex = TaskNum - 1; TaskIndex >= 0; --TaskIndex)
1543   Объявляет — const FPCGGraphTask& Task = CompiledTasks[TaskIndex];
1544   Если (!TasksWithSuccessors.Contains(Task.NodeId))
1549     Объявляет — const bool bProvideData = Task.Node == GraphOutputNode;
1550     Объявляет — FPCGGraphTaskInput& TaskInput = PostExecuteTask.Inputs.Emplace_GetRef(Task.NodeId, /*InUpstreamPin=*/FPCGGraphTaskInput::NoPin, /*InDownstreamPin=*/FPCGGraphTaskInput::NoPin, bProvideData);
1551     Записывает в TaskInput.bIsUsedMultipleTimes значение false
1554   Перебор — for (const FPCGGraphTaskInput& Input : Task.Inputs)
1556     Вызывает TasksWithSuccessors.Add(Input.TaskId)
1561 Объявляет — PCG::TUniqueScopeLock WriteLock(Cache.GraphToTaskMapLock);
1562 Объявляет — TMap<uint32, TArray<FPCGGraphTask>>& TasksPerGenerationGrid = Cache.TopGraphToTaskMap.FindOrAdd(InGraph);
1563 Если (!TasksPerGenerationGrid.Contains(GenerationGridSize))
1565   Вызывает TasksPerGenerationGrid.Add(GenerationGridSize, MoveTemp(CompiledTasks))
1568 Объявляет — TMap<uint32, FPCGStackContext>& StackContextPerGenerationGrid = Cache.TopGraphToStackContextMap.FindOrAdd(InGraph);
1569 Если (!StackContextPerGenerationGrid.Contains(GenerationGridSize))
1571   Вызывает StackContextPerGenerationGrid.Add(GenerationGridSize, MoveTemp(StackContext))
```

<a id="sym-568140"></a>

## FPCGGraphCompiler::CompileTopGraph::__anone5695deb0702

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 1374 · function

```
bool FPCGGraphCompiler::CompileTopGraph::__anone5695deb0702(const FPCGGraphTask& InTask)
```

Лямбда AST · строки 1374–1383

```
1373 Захват лямбды — []
1375 Если (const UPCGRerouteSettings* Settings = InTask.Node ? Cast<UPCGRerouteSettings>(InTask.Node->GetSettings()) : nullptr)
1377   Возвращает InTask.Node->HasInboundEdges() && !Settings->bDebug
1379 Иначе
1381   Возвращает false
```

<a id="sym-568141"></a>

## FPCGGraphCompiler::CompileTopGraph::__anone5695deb0802

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 1406 · function

```
FPCGGraphCompiler::CompileTopGraph::__anone5695deb0802(const FPCGGraphTask& InTask)
```

Лямбда AST · строки 1406–1427

```
1405 Захват лямбды — [GenerationGridSize, &TaskGenerationGrid]
1407 Объявляет — const uint32 TaskGridSize = TaskGenerationGrid[InTask.NodeId];
1408 Если (TaskGridSize == PCGHiGenGrid::UninitializedGridSize())
1411   Возвращает false
1414 Если (InTask.Element && InTask.Element->IsGridLinkage())
1416   Объявляет — PCGGraphExecutor::FPCGGridLinkageElement* LinkElement = static_cast<PCGGraphExecutor::FPCGGridLinkageElement*>(InTask.Element.Get());
1417   Возвращает LinkElement->GetFromGridSize() != GenerationGridSize && LinkElement->GetToGridSize() != GenerationGridSize
1419 Иначе
1419   Если (const UPCGGridLinkageSettings* GridLinkSettings = Cast<UPCGGridLinkageSettings>(InTask.CookedSettings))
1421     Возвращает GridLinkSettings->FromGrid != GenerationGridSize && GridLinkSettings->ToGrid != GenerationGridSize
1423   Иначе
1425     Возвращает TaskGridSize != GenerationGridSize
```

<a id="sym-568142"></a>

## FPCGGraphCompiler::CompileTopGraph::__anone5695deb0902

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 1446 · function

```
FPCGGraphCompiler::CompileTopGraph::__anone5695deb0902(const FPCGGraphTask& InTask)
```

Лямбда AST · строки 1446–1449

```
1445 Захват лямбды — []
1447 Объявляет — const UPCGSettings* Settings = InTask.Node ? InTask.Node->GetSettings() : nullptr;
1448 Возвращает Settings && Settings->ShouldExecuteOnGPU()
```

<a id="sym-568143"></a>

## FPCGGraphCompiler::GetSharedTrivialElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 1575 · function

```
FPCGElementPtr FPCGGraphCompiler::GetSharedTrivialElement()
```

AST · строки 1575–1594

```
1578 Объявляет — PCG::TSharedScopeLock ReadLock(SharedTrivialElementLock);
1580 Если (SharedTrivialElement)
1582   Возвращает SharedTrivialElement
1586 Объявляет — PCG::TUniqueScopeLock WriteLock(SharedTrivialElementLock);
1588 Если (!SharedTrivialElement)
1590   Записывает в SharedTrivialElement значение MakeShared<FPCGTrivialElement>()
1593 Возвращает SharedTrivialElement
```

<a id="sym-568144"></a>

## FPCGGraphCompiler::GetSharedGatherElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 1596 · function

```
FPCGElementPtr FPCGGraphCompiler::GetSharedGatherElement()
```

AST · строки 1596–1615

```
1599 Объявляет — PCG::TSharedScopeLock ReadLock(SharedGatherElementLock);
1601 Если (SharedGatherElement)
1603   Возвращает SharedGatherElement
1607 Объявляет — PCG::TUniqueScopeLock WriteLock(SharedGatherElementLock);
1609 Если (!SharedGatherElement)
1611   Записывает в SharedGatherElement значение MakeShared<FPCGGatherElement>()
1614 Возвращает SharedGatherElement
```

<a id="sym-568145"></a>

## FPCGGraphCompiler::GetSharedTrivialPostGraphElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 1617 · function

```
FPCGElementPtr FPCGGraphCompiler::GetSharedTrivialPostGraphElement()
```

AST · строки 1617–1636

```
1620 Объявляет — PCG::TSharedScopeLock ReadLock(SharedTrivialPostGraphElementLock);
1622 Если (SharedTrivialPostGraphElement)
1624   Возвращает SharedTrivialPostGraphElement
1628 Объявляет — PCG::TUniqueScopeLock WriteLock(SharedTrivialPostGraphElementLock);
1630 Если (!SharedTrivialPostGraphElement)
1632   Записывает в SharedTrivialPostGraphElement значение MakeShared<FPCGTrivialElement>()
1635 Возвращает SharedTrivialPostGraphElement
```

<a id="sym-568146"></a>

## FPCGGraphCompiler::ClearCache

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 1638 · function

```
void FPCGGraphCompiler::ClearCache()
```

AST · строки 1638–1646

```
1640 Объявляет — PCG::TUniqueScopeLock WriteLock(Cache.GraphToTaskMapLock);
1641 Вызывает Cache.GraphToTaskMap.Reset()
1642 Вызывает Cache.GraphToStackContextMap.Reset()
1643 Вызывает Cache.TopGraphToTaskMap.Reset()
1644 Вызывает Cache.TopGraphToStackContextMap.Reset()
1645 Вызывает Cache.TopGraphToComputeGraphMap.Reset()
```

<a id="sym-568147"></a>

## FPCGGraphCompiler::NotifyGraphChanged

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 1649 · function

```
void FPCGGraphCompiler::NotifyGraphChanged(UPCGGraph * InGraph,EPCGChangeType ChangeType)
```

AST · строки 1649–1655

```
1651 Если (InGraph && (ChangeType != EPCGChangeType::Cosmetic))
1653   Вызывает Cache.RemoveFromCache(InGraph)
```

<a id="sym-568148"></a>

## FPCGGraphCompiler::Recompile

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.cpp, строка 1657 · function

```
bool FPCGGraphCompiler::Recompile(UPCGGraph * InGraph,uint32 GenerationGridSize,bool bIsTopGraph)
```

AST · строки 1657–1679

```
1659 Объявляет — FPCGStackContext StackContextBefore;
1660 Объявляет — const TArray<FPCGGraphTask> TasksBefore = GetPrecompiledTasks(InGraph, GenerationGridSize, StackContextBefore, bIsTopGraph);
1663 Вызывает Cache.RemoveFromCache(InGraph)
1665 Объявляет — FPCGStackContext StackContextAfter;
1666 Объявляет — const TArray<FPCGGraphTask> TasksAfter = GetCompiledTasks(InGraph, GenerationGridSize, StackContextAfter, bIsTopGraph);
1668 Объявляет — bool bAllTasksEqual = TasksBefore.Num() == TasksAfter.Num();
1669 Если (bAllTasksEqual)
1671   Цикл — for (int I = 0; I < TasksBefore.Num(); ++I)
1673     Записывает в bAllTasksEqual значение bAllTasksEqual && TasksAfter[I].IsApproximatelyEqual(TasksBefore[I])
1678 Возвращает !bAllTasksEqual || (StackContextBefore != StackContextAfter)
```

<a id="sym-568149"></a>

## FPCGGraphCompilerCache::GetCompiledComputeGraph

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 23 · prototype

```
UPCGComputeGraph * FPCGGraphCompilerCache::GetCompiledComputeGraph(const UPCGGraph * InGraph,uint32 GridSize,uint32 ComputeGraphIndex)
```

[Разбор связанной реализации](symbols-0569.md#sym-568114)

<a id="sym-568150"></a>

## FPCGGraphCompilerCache::RemoveFromCache

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 26 · prototype

```
void FPCGGraphCompilerCache::RemoveFromCache(UPCGGraph * InGraph)
```

[Разбор связанной реализации](symbols-0569.md#sym-568115)

<a id="sym-568151"></a>

## FPCGGraphCompilerCache::RemoveFromCacheRecursive

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 31 · prototype

```
void FPCGGraphCompilerCache::RemoveFromCacheRecursive(UPCGGraph * InGraph)
```

[Разбор связанной реализации](symbols-0569.md#sym-568116)

<a id="sym-568152"></a>

## FPCGGraphCompiler::FPCGGraphCompiler

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 57 · function

```
FPCGGraphCompiler::FPCGGraphCompiler(bool bInIsCooking=false)
```

AST · строки 57–59

```
58 Инициализирует — : bIsCooking(bInIsCooking)
59 Пустое тело функции.
```

<a id="sym-568153"></a>

## FPCGGraphCompiler::Compile

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 61 · prototype

```
void FPCGGraphCompiler::Compile(UPCGGraph * InGraph)
```

[Разбор связанной реализации](symbols-0569.md#sym-568120)

<a id="sym-568154"></a>

## FPCGGraphCompiler::GetCompiledTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 62 · prototype

```
TArray<FPCGGraphTask> FPCGGraphCompiler::GetCompiledTasks(UPCGGraph * InGraph,uint32 GenerationGridSize,FPCGStackContext & OutStackContext,bool bIsTopGraph=true)
```

[Разбор связанной реализации](symbols-0569.md#sym-568137)

<a id="sym-568155"></a>

## FPCGGraphCompiler::GetPrecompiledTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 63 · prototype

```
TArray<FPCGGraphTask> FPCGGraphCompiler::GetPrecompiledTasks(const UPCGGraph * InGraph,uint32 GenerationGridSize,FPCGStackContext & OutStackContext,bool bIsTopGraph=true) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568121)

<a id="sym-568156"></a>

## FPCGGraphCompiler::GetCache

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 65 · function

```
FPCGGraphCompilerCache & FPCGGraphCompiler::GetCache()
```

Границы Ctags · строки 65–65

```
65 Возвращает Cache
```

<a id="sym-568157"></a>

## FPCGGraphCompiler::GetCache

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 66 · function

```
const FPCGGraphCompilerCache & FPCGGraphCompiler::GetCache() const
```

Границы Ctags · строки 66–66

```
66 Возвращает Cache
```

<a id="sym-568158"></a>

## FPCGGraphCompiler::GetComputeGraph

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 68 · prototype

```
UPCGComputeGraph * FPCGGraphCompiler::GetComputeGraph(const UPCGGraph * InGraph,uint32 GridSize,uint32 ComputeGraphIndex)
```

[Разбор связанной реализации](symbols-0569.md#sym-568122)

<a id="sym-568159"></a>

## FPCGGraphCompiler::IsCooking

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 70 · function

```
bool FPCGGraphCompiler::IsCooking() const
```

AST · строки 70–70

```
70 Возвращает bIsCooking
```

<a id="sym-568160"></a>

## FPCGGraphCompiler::OffsetNodeIds

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 72 · prototype

```
void FPCGGraphCompiler::OffsetNodeIds(TArray<FPCGGraphTask> & Tasks,FPCGTaskId Offset,FPCGTaskId ParentId)
```

[Разбор связанной реализации](symbols-0569.md#sym-568138)

<a id="sym-568161"></a>

## FPCGGraphCompiler::Recompile

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 78 · prototype

```
bool FPCGGraphCompiler::Recompile(UPCGGraph * InGraph,uint32 GenerationGridSize,bool bIsTopGraph=true)
```

[Разбор связанной реализации](symbols-0569.md#sym-568148)

Комментарий исходника

```
Checks whether the compiled result changes when recompiling InGraph. Note that this incurs the cost of a graph compilation each time it is called.
The cache will be updated with the latest compiled result. Returns true if the compiled result changes;
```

<a id="sym-568162"></a>

## FPCGGraphCompiler::NotifyGraphChanged

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 79 · prototype

```
void FPCGGraphCompiler::NotifyGraphChanged(UPCGGraph * InGraph,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0569.md#sym-568147)

<a id="sym-568163"></a>

## FPCGGraphCompiler::ClearCache

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 83 · prototype

```
void FPCGGraphCompiler::ClearCache()
```

[Разбор связанной реализации](symbols-0569.md#sym-568146)

Комментарий исходника

```
Flush all cached compiled graphs.
```

<a id="sym-568164"></a>

## FPCGGraphCompiler::GetSharedTrivialElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 86 · prototype

```
FPCGElementPtr FPCGGraphCompiler::GetSharedTrivialElement()
```

[Разбор связанной реализации](symbols-0569.md#sym-568143)

Комментарий исходника

```
Returns the trivial element object shared by all tasks that need it.
```

<a id="sym-568165"></a>

## FPCGGraphCompiler::GetSharedTrivialPostGraphElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 89 · prototype

```
FPCGElementPtr FPCGGraphCompiler::GetSharedTrivialPostGraphElement()
```

[Разбор связанной реализации](symbols-0569.md#sym-568145)

Комментарий исходника

```
Returns the post graph element, which is used to determine results caching behavior
```

<a id="sym-568166"></a>

## FPCGGraphCompiler::GetSharedGatherElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 92 · prototype

```
FPCGElementPtr FPCGGraphCompiler::GetSharedGatherElement()
```

[Разбор связанной реализации](symbols-0569.md#sym-568144)

Комментарий исходника

```
Returns the gather element object shared by all tasks that need it.
```

<a id="sym-568167"></a>

## FPCGGraphCompiler::CullTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 95 · prototype

```
void FPCGGraphCompiler::CullTasks(TArray<FPCGGraphTask> & InOutCompiledTasks,bool bAddPassthroughWires,TFunctionRef<bool (const FPCGGraphTask &)> CullTask,TArray<FPCGTaskId> * OutOptionalOldIdToNewIdMap=nullptr)
```

[Разбор связанной реализации](symbols-0569.md#sym-568129)

Комментарий исходника

```
Culls tasks based on a given lambda. Never culls the first (input) task in the array.
```

<a id="sym-568168"></a>

## FPCGGraphCompiler::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 97 · prototype

```
void FPCGGraphCompiler::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0569.md#sym-568130)

<a id="sym-568169"></a>

## FPCGGraphCompiler::VisitTasksInExecutionOrder

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 101 · prototype

```
bool FPCGGraphCompiler::VisitTasksInExecutionOrder(const TArray<FPCGGraphTask> & InTasks,const TMap<FPCGTaskId,TArray<FPCGTaskId>> & InTaskToTaskSuccessors,const TFunction<bool (FPCGTaskId)> & InVisitor)
```

[Разбор связанной реализации](symbols-0569.md#sym-568131)

Комментарий исходника

```
Executes lambda over provided tasks in execution order (task is not visited until all upstream dependencies are visited). Aborts if visitor lambda returns false.
Returns true if all tasks visited.
```

<a id="sym-568170"></a>

## FPCGGraphCompiler::CompileGraph

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 104 · prototype

```
TArray<FPCGGraphTask> FPCGGraphCompiler::CompileGraph(UPCGGraph * InGraph,FPCGTaskId & NextId,FPCGStackContext & InOutStackContext)
```

[Разбор связанной реализации](symbols-0569.md#sym-568117)

<a id="sym-568171"></a>

## FPCGGraphCompiler::CompileTopGraph

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 107 · prototype

```
void FPCGGraphCompiler::CompileTopGraph(UPCGGraph * InGraph,uint32 GenerationGridSize)
```

[Разбор связанной реализации](symbols-0569.md#sym-568139)

Комментарий исходника

```
Compiles the top graph and applies culling optimizations if a non-uninitialized grid size is provided.
```

<a id="sym-568172"></a>

## FPCGGraphCompiler::ResolveGridSizes

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 110 · prototype

```
void FPCGGraphCompiler::ResolveGridSizes(uint32 GenerationGridSize,const TArray<FPCGGraphTask> & CompiledTasks,const FPCGStackContext & StackContext,uint32 ScaledDefaultGridSize,TArray<uint32> & InOutTaskGenerationGrid)
```

[Разбор связанной реализации](symbols-0569.md#sym-568123)

Комментарий исходника

```
Propagates grid sizes through a graph's compiled tasks.
```

<a id="sym-568173"></a>

## FPCGGraphCompiler::CalculateGridRecursive

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 118 · prototype

```
uint32 FPCGGraphCompiler::CalculateGridRecursive(FPCGTaskId InTaskId,uint32 InScaledDefaultGridSize,const FPCGStackContext & InStackContext,const TArray<FPCGGraphTask> & InCompiledTasks,TArray<uint32> & InOutTaskGenerationGridSize)
```

[Разбор связанной реализации](symbols-0569.md#sym-568125)

Комментарий исходника

```
Returns the execution grid for the given task.
```

<a id="sym-568174"></a>

## FPCGGraphCompiler::CreateGridLinkages

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 126 · prototype

```
void FPCGGraphCompiler::CreateGridLinkages(UPCGGraph * InGraph,uint32 InGenerationGrid,TArray<uint32> & TaskGenerationGrid,TArray<FPCGGraphTask> & InOutCompiledTasks,const FPCGStackContext & InStackContext,bool bIsCooking)
```

[Разбор связанной реализации](symbols-0569.md#sym-568124)

Комментарий исходника

```
Create linkage tasks for edges that cross from large grid to small grid tasks.
```

<a id="sym-568175"></a>

## FPCGGraphCompiler::CalculateStaticallyActiveRecursive

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 135 · prototype

```
bool FPCGGraphCompiler::CalculateStaticallyActiveRecursive(FPCGTaskId InTaskId,const TArray<FPCGGraphTask> & InCompiledTasks,TMap<FPCGTaskId,bool> & InTaskIdToActiveFlag)
```

[Разбор связанной реализации](symbols-0569.md#sym-568126)

Комментарий исходника

```
Discovers whether task is on a statically active branch (and needs to be passed to graph executor).
```

<a id="sym-568176"></a>

## FPCGGraphCompiler::CullTasksStaticInactive

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 138 · prototype

```
void FPCGGraphCompiler::CullTasksStaticInactive(TArray<FPCGGraphTask> & InOutCompiledTasks)
```

[Разбор связанной реализации](symbols-0569.md#sym-568127)

Комментарий исходника

```
Culls nodes that are inactive for e.g. missing required inputs or on a statically inactive branch.
```

<a id="sym-568177"></a>

## FPCGGraphCompiler::PostCullStackCleanup

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 141 · prototype

```
void FPCGGraphCompiler::PostCullStackCleanup(TArray<FPCGGraphTask> & InCompiledTasks,FPCGStackContext & InOutStackContext)
```

[Разбор связанной реализации](symbols-0569.md#sym-568132)

Комментарий исходника

```
Remove any stack frames that are not used by any task.
```

<a id="sym-568178"></a>

## FPCGGraphCompiler::CalculateDynamicActivePinDependencies

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompiler.h, строка 144 · prototype

```
void FPCGGraphCompiler::CalculateDynamicActivePinDependencies(FPCGTaskId InTaskId,TArray<FPCGGraphTask> & InOutCompiledTasks)
```

[Разбор связанной реализации](symbols-0569.md#sym-568133)

Комментарий исходника

```
Task will be active if *any* of the upstream pin IDs are active, or if the pin ID list is empty.
```

<a id="sym-568179"></a>

## PCGGraphCompilerGPU::ValidateNodeKernels

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 43 · function

```
void PCGGraphCompilerGPU::ValidateNodeKernels(const UPCGSettings * InNodeSettings,const TArray<UPCGComputeKernel * > & InNodeKernels,const TArray<FPCGKernelEdge> & InNodeKernelEdges)
```

AST · строки 43–96

```
45 Вызывает UE_CLOGF(InNodeKernels.IsEmpty(), LogPCG, Error, "PCG GPU compiler: Settings '%ls' did not emit any kernels, check implementation of UPCGSettings::CreateKernels().", *InNodeSettings->GetName())
46 Вызывает UE_CLOGF(InNodeKernels.Contains(nullptr), LogPCG, Error, "PCG GPU compiler: Settings '%ls' emitted one or more null kernels, check implementation of UPCGSettings::CreateKernels().", *InNodeSettings->GetName())
48 Объявляет — auto ValidateKernelPin = [InNodeSettings](const FPCGPinReference& Pin, bool bIsInputPin) { if (Pin.Kernel) { bool bPinFound = false; if (bIsInputPin) { TArray<FPCGPinProperties> Pins; Pin.Kernel->GetInputPins(Pins); bPinFound = Pins.ContainsByPredicate([InNodeSettings, &Pin](const FPCGPinProperties& Other) { return Other.Label == Pin.Label; }); } else { TArray<FPCGPinPropertiesGPU> Pins; Pin.Kernel->GetOutputPins(Pins); bPinFound = Pins.ContainsByPredicate([InNodeSettings, &Pin](const FPCGPinPropertiesGPU& Other) { return Other.Label == Pin.Label; }); } if (!bPinFound) { UE_LOGF(LogPCG, Error, "PCG GPU compiler: Settings '%ls' emitted a kernel edge connecting to %s pin '%ls' of kernel '%ls' which does not exist, check the kernel is returning this pin from Get%sPins().", *InNodeSettings->GetName(), bIsInputPin ? "input" : "output", *Pin.Label.ToString(), *Pin.Kernel->GetName(), bIsInputPin ? "Input" : "Output"); } } else { TArray<FPCGPinProperties> Pins = bIsInputPin ? InNodeSettings->InputPinProperties() : InNodeSettings->OutputPinProperties(); if (!Pins.ContainsByPredicate([InNodeSettings, &Pin](const FPCGPinProperties& Other) { return Other.Label == Pin.Label; })) { UE_LOGF(LogPCG, Error, "PCG GPU compiler: Settings '%ls' emitted a kernel edge connecting to external %s pin '%ls' of the node which does not exist, check the node really has this pin.", *InNodeSettings->GetName(), bIsInputPin ? "input" : "output", *Pin.Label.ToString()); } } };
91 Перебор — for (const FPCGKernelEdge& Edge : InNodeKernelEdges)
93   Вызывает ValidateKernelPin(Edge.UpstreamPin, /*bIsInputPin=*/!Edge.GetUpstreamKernel())
94   Вызывает ValidateKernelPin(Edge.DownstreamPin, /*bIsInputPin=*/!!Edge.GetDownstreamKernel())
```

<a id="sym-568180"></a>

## PCGGraphCompilerGPU::ValidateNodeKernels::__anone25bf2570102

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 49 · function

```
PCGGraphCompilerGPU::ValidateNodeKernels::__anone25bf2570102(const FPCGPinReference& Pin, bool bIsInputPin)
```

Лямбда AST · строки 49–89

```
48 Захват лямбды — [InNodeSettings]
50 Если (Pin.Kernel)
52   Объявляет — bool bPinFound = false;
54   Если (bIsInputPin)
56     Объявляет — TArray<FPCGPinProperties> Pins;
57     Вызывает Pin.Kernel->GetInputPins(Pins)
58     Записывает в bPinFound значение Pins.ContainsByPredicate([InNodeSettings, &Pin](const FPCGPinProperties& Other) { return Other.Label == Pin.Label; })
60   Иначе
62     Объявляет — TArray<FPCGPinPropertiesGPU> Pins;
63     Вызывает Pin.Kernel->GetOutputPins(Pins)
64     Записывает в bPinFound значение Pins.ContainsByPredicate([InNodeSettings, &Pin](const FPCGPinPropertiesGPU& Other) { return Other.Label == Pin.Label; })
67   Если (!bPinFound)
69     Вызывает UE_LOGF(LogPCG, Error, "PCG GPU compiler: Settings '%ls' emitted a kernel edge connecting to %s pin '%ls' of kernel '%ls' which does not exist, check the kernel is returning this pin from Get%sPins().", *InNodeSettings->GetName(), bIsInputPin ? "input" : "output", *Pin.Label.ToString(), *Pin.Kernel->GetName(), bIsInputPin ? "Input" : "Output")
77 Иначе
79   Объявляет — TArray<FPCGPinProperties> Pins = bIsInputPin ? InNodeSettings->InputPinProperties() : InNodeSettings->OutputPinProperties();
81   Если (!Pins.ContainsByPredicate([InNodeSettings, &Pin](const FPCGPinProperties& Other) { return Other.Label == Pin.Label; }))
83     Вызывает UE_LOGF(LogPCG, Error, "PCG GPU compiler: Settings '%ls' emitted a kernel edge connecting to external %s pin '%ls' of the node which does not exist, check the node really has this pin.", *InNodeSettings->GetName(), bIsInputPin ? "input" : "output", *Pin.Label.ToString())
```

<a id="sym-568181"></a>

## PCGGraphCompilerGPU::ValidateNodeKernels::__anone25bf2570102::__anone25bf2570202

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 58 · function

```
PCGGraphCompilerGPU::ValidateNodeKernels::__anone25bf2570102::__anone25bf2570202(const FPCGPinProperties& Other)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — [InNodeSettings, &Pin]
58 Возвращает Other.Label == Pin.Label
```

<a id="sym-568182"></a>

## PCGGraphCompilerGPU::ValidateNodeKernels::__anone25bf2570102::__anone25bf2570302

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 64 · function

```
PCGGraphCompilerGPU::ValidateNodeKernels::__anone25bf2570102::__anone25bf2570302(const FPCGPinPropertiesGPU& Other)
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — [InNodeSettings, &Pin]
64 Возвращает Other.Label == Pin.Label
```

<a id="sym-568183"></a>

## PCGGraphCompilerGPU::ValidateNodeKernels::__anone25bf2570102::__anone25bf2570402

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 81 · function

```
PCGGraphCompilerGPU::ValidateNodeKernels::__anone25bf2570102::__anone25bf2570402(const FPCGPinProperties& Other)
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — [InNodeSettings, &Pin]
81 Возвращает Other.Label == Pin.Label
```

<a id="sym-568184"></a>

## FPCGGraphCompilerGPU::LabelConnectedGPUNodeIslands

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 101 · function

```
void FPCGGraphCompilerGPU::LabelConnectedGPUNodeIslands(const TArray<FPCGGraphTask> & InCompiledTasks,const TSet<FPCGTaskId> & InGPUCompatibleTaskIds,const FTaskToSuccessors & InTaskSuccessors,const TMap<FPCGTaskId,UPCGComputeKernel * > & InTaskIdToKernel,TArray<uint32> & OutIslandIDs)
```

AST · строки 101–146

```
108 Вызывает OutIslandIDs.SetNumZeroed(InCompiledTasks.Num())
111 Объявляет — auto FloodFillIslandID = [&InCompiledTasks, &InTaskSuccessors, &InGPUCompatibleTaskIds, &OutIslandIDs, &InTaskIdToKernel](FPCGTaskId InTaskId, int InIslandID, FPCGTaskId InTraversedFromTaskId, auto&& RecursiveCall) -> void { check(InTaskId != InTraversedFromTaskId); OutIslandIDs[InTaskId] = InIslandID; for (const FPCGGraphTaskInput& Input : InCompiledTasks[InTaskId].Inputs) { if (Input.TaskId != InTraversedFromTaskId && OutIslandIDs[Input.TaskId] == 0 && InGPUCompatibleTaskIds.Contains(Input.TaskId)) { RecursiveCall(Input.TaskId, InIslandID, InTaskId, RecursiveCall); } } if (const TArray<FPCGTaskId>* Successors = InTaskSuccessors.Find(InTaskId)) { for (FPCGTaskId Successor : *Successors) { if (Successor != InTraversedFromTaskId && OutIslandIDs[Successor] == 0 && InGPUCompatibleTaskIds.Contains(Successor)) { RecursiveCall(Successor, InIslandID, InTaskId, RecursiveCall); } } } };
137 Перебор — for (FPCGTaskId GPUTaskId : InGPUCompatibleTaskIds)
139   Если (OutIslandIDs[GPUTaskId] == 0)
142     Объявляет — const uint32 IslandID = static_cast<uint32>(GPUTaskId);
143     Вызывает FloodFillIslandID(GPUTaskId, IslandID, InvalidPCGTaskId, FloodFillIslandID)
```

<a id="sym-568185"></a>

## FPCGGraphCompilerGPU::LabelConnectedGPUNodeIslands::__anone25bf2570502

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 112 · function

```
void FPCGGraphCompilerGPU::LabelConnectedGPUNodeIslands::__anone25bf2570502(FPCGTaskId InTaskId, int InIslandID, FPCGTaskId InTraversedFromTaskId, auto&& RecursiveCall)
```

Лямбда AST · строки 112–135

```
111 Захват лямбды — [&InCompiledTasks, &InTaskSuccessors, &InGPUCompatibleTaskIds, &OutIslandIDs, &InTaskIdToKernel]
113 Вызывает check(InTaskId != InTraversedFromTaskId)
115 Записывает в OutIslandIDs[InTaskId] значение InIslandID
117 Перебор — for (const FPCGGraphTaskInput& Input : InCompiledTasks[InTaskId].Inputs)
119   Если (Input.TaskId != InTraversedFromTaskId && OutIslandIDs[Input.TaskId] == 0 && InGPUCompatibleTaskIds.Contains(Input.TaskId))
121     Вызывает RecursiveCall(Input.TaskId, InIslandID, InTaskId, RecursiveCall)
125 Если (const TArray<FPCGTaskId>* Successors = InTaskSuccessors.Find(InTaskId))
127   Перебор — for (FPCGTaskId Successor : *Successors)
129     Если (Successor != InTraversedFromTaskId && OutIslandIDs[Successor] == 0 && InGPUCompatibleTaskIds.Contains(Successor))
131       Вызывает RecursiveCall(Successor, InIslandID, InTaskId, RecursiveCall)
```

<a id="sym-568186"></a>

## FPCGGraphCompilerGPU::CollectGPUNodeSubsets

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 148 · function

```
void FPCGGraphCompilerGPU::CollectGPUNodeSubsets(const TArray<FPCGGraphTask> & InCompiledTasks,const FTaskToSuccessors & InTaskSuccessors,const TSet<FPCGTaskId> & InGPUCompatibleTaskIds,const TMap<FPCGTaskId,UPCGComputeKernel * > & InTaskIdToKernel,TArray<TSet<FPCGTaskId>> & OutNodeSubsetsToConvertToCFGraph)
```

AST · строки 148–319

```
155 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCompilerGPU::CollectGPUNodeSubsets)
158 Объявляет — TArray<uint32> ConnectedGPUNodeIslandIDs;
159 Вызывает LabelConnectedGPUNodeIslands(InCompiledTasks, InGPUCompatibleTaskIds, InTaskSuccessors, InTaskIdToKernel, ConnectedGPUNodeIslandIDs)
162 Объявляет — uint32 NextIslandId = InCompiledTasks.Num();
165 Объявляет — TMap<TPair<FPCGTaskId, /*IslandId*/uint32>, /*bIsDependent*/bool> CPUNodeIsDependentOnIslandCached;
168 Вызывает FPCGGraphCompiler::VisitTasksInExecutionOrder( InCompiledTasks, InTaskSuccessors, [&InCompiledTasks, &InTaskSuccessors, &InGPUCompatibleTaskIds, &ConnectedGPUNodeIslandIDs, &InTaskIdToKernel, &NextIslandId, &CPUNodeIsDependentOnIslandCached](FPCGTaskId InTaskId) -> bool { auto PropagateIslandIDDownstream = [&InCompiledTasks, &InTaskSuccessors, &InGPUCompatibleTaskIds, &ConnectedGPUNodeIslandIDs](FPCGTaskId InTaskId, uint32 InOldIslandID, uint32 InNewIslandID, auto&& RecursiveCall) -> void { ConnectedGPUNodeIslandIDs[InTaskId] = InNewIslandID; if (const TArray<FPCGTaskId>* Successors = InTaskSuccessors.Find(InTaskId)) { for (FPCGTaskId Successor : *Successors) { if (ConnectedGPUNodeIslandIDs[Successor] == InOldIslandID && InGPUCompatibleTaskIds.Contains(Successor)) { RecursiveCall(Successor, InOldIslandID, InNewIslandID, RecursiveCall); } } } }; // GPU task. Split at edges if the kernel requests it. if (InGPUCompatibleTaskIds.Contains(InTaskId)) { UPCGComputeKernel* const* FoundKernel = InTaskIdToKernel.Find(InTaskId); UPCGComputeKernel* ProducerKernel = FoundKernel ? *FoundKernel : nullptr; if (ProducerKernel) { for (const FPCGGraphTaskInput& TaskInput : InCompiledTasks[InTaskId].Inputs) { if (!TaskInput.DownstreamPin.IsSet()) { continue; } if (ProducerKernel->SplitGraphAtInput(TaskInput.DownstreamPin->Label)) { // Don't need to split if the upstream task is already on a different GPU island. if (InGPUCompatibleTaskIds.Contains(TaskInput.TaskId)) { const uint32 UpstreamIslandId = ConnectedGPUNodeIslandIDs[TaskInput.TaskId]; if (ConnectedGPUNodeIslandIDs[InTaskId] == UpstreamIslandId) { // Propagate a new island ID to all downstream GPU tasks within the island. PropagateIslandIDDownstream(InTaskId, ConnectedGPUNodeIslandIDs[InTaskId], NextIslandId++, PropagateIslandIDDownstream); } } } } if (ProducerKernel->SplitGraphAtOutput()) { if (const TArray<FPCGTaskId>* Successors = InTaskSuccessors.Find(InTaskId)) { for (FPCGTaskId SuccessorTaskId : *Successors) { if (InGPUCompatibleTaskIds.Contains(SuccessorTaskId)) { const uint32 SuccessorIsland = ConnectedGPUNodeIslandIDs[SuccessorTaskId]; if (ConnectedGPUNodeIslandIDs[InTaskId] == SuccessorIsland) { // Propagate a new island ID to all downstream GPU tasks within the island. PropagateIslandIDDownstream(SuccessorTaskId, SuccessorIsland, NextIslandId++, PropagateIslandIDDownstream); } } } } } } } // Otherwise CPU task. For every CPU node that has one or more downstream GPU node connected, check for a GPU -> CPU -> GPU pattern where data flows // from a GPU node island to the CPU and then back to the same island. For such cases, we traverse the entire tree of GPU nodes that // are in the island and downstream of the CPU node and bump their island ID - splitting the island into a portion that is independent // of the CPU node and a portion that is dependent on it, so that we can read the data back to CPU, execute the CPU portion, then // re-upload to GPU. else if (const TArray<FPCGTaskId>* Successors = InTaskSuccessors.Find(InTaskId)) { for (FPCGTaskId SuccessorTaskId : *Successors) { if (!InGPUCompatibleTaskIds.Contains(SuccessorTaskId)) { continue; } const uint32 SuccessorIsland = ConnectedGPUNodeIslandIDs[SuccessorTaskId]; // Recursively check entire node tree upstream of this CPU node to see if it can be fed by any node in the GPU island. auto CPUNodeIsDependentOnIsland = [&InCompiledTasks, &InTaskSuccessors, &InGPUCompatibleTaskIds, &ConnectedGPUNodeIslandIDs, &CPUNodeIsDependentOnIslandCached](FPCGTaskId InTaskId, uint32 InIslandID, auto&& RecursiveCall) -> bool { if (bool* CachedValue = CPUNodeIsDependentOnIslandCached.Find({ InTaskId, InIslandID })) { return *CachedValue; } // Is this task is part of the specified island. bool bIsDependent = ConnectedGPUNodeIslandIDs[InTaskId] == InIslandID; if (!bIsDependent) { // Check upstream tasks recursively. for (const FPCGGraphTaskInput& Input : InCompiledTasks[InTaskId].Inputs) { if (RecursiveCall(Input.TaskId, InIslandID, RecursiveCall)) { bIsDependent = true; break; } } } CPUNodeIsDependentOnIslandCached.Add({ InTaskId, InIslandID }, bIsDependent); return bIsDependent; }; if (CPUNodeIsDependentOnIsland(InTaskId, SuccessorIsland, CPUNodeIsDependentOnIsland)) { // Propagate a new island ID to all downstream GPU tasks within the island. PropagateIslandIDDownstream(SuccessorTaskId, SuccessorIsland, NextIslandId++, PropagateIslandIDDownstream); } } } return true; })
298 Цикл — for (FPCGTaskId TaskId = 0; TaskId < InCompiledTasks.Num(); ++TaskId)
300   Если (ConnectedGPUNodeIslandIDs[TaskId] != 0)
302     Объявляет — TSet<FPCGTaskId> GPUNodeSubset;
304     Объявляет — const uint32 IslandId = ConnectedGPUNodeIslandIDs[TaskId];
306     Цикл — for (FPCGTaskId OtherTaskId = TaskId; OtherTaskId < InCompiledTasks.Num(); ++OtherTaskId)
308       Если (ConnectedGPUNodeIslandIDs[OtherTaskId] == IslandId)
310         Вызывает GPUNodeSubset.Add(OtherTaskId)
312         Записывает в ConnectedGPUNodeIslandIDs[OtherTaskId] значение 0
316     Вызывает OutNodeSubsetsToConvertToCFGraph.Add(MoveTemp(GPUNodeSubset))
```

<a id="sym-568187"></a>

## FPCGGraphCompilerGPU::CollectGPUNodeSubsets::__anone25bf2570602

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 172 · function

```
bool FPCGGraphCompilerGPU::CollectGPUNodeSubsets::__anone25bf2570602(FPCGTaskId InTaskId)
```

Лямбда AST · строки 172–295

```
171 Захват лямбды — [&InCompiledTasks, &InTaskSuccessors, &InGPUCompatibleTaskIds, &ConnectedGPUNodeIslandIDs, &InTaskIdToKernel, &NextIslandId, &CPUNodeIsDependentOnIslandCached]
173 Объявляет — auto PropagateIslandIDDownstream = [&InCompiledTasks, &InTaskSuccessors, &InGPUCompatibleTaskIds, &ConnectedGPUNodeIslandIDs](FPCGTaskId InTaskId, uint32 InOldIslandID, uint32 InNewIslandID, auto&& RecursiveCall) -> void { ConnectedGPUNodeIslandIDs[InTaskId] = InNewIslandID; if (const TArray<FPCGTaskId>* Successors = InTaskSuccessors.Find(InTaskId)) { for (FPCGTaskId Successor : *Successors) { if (ConnectedGPUNodeIslandIDs[Successor] == InOldIslandID && InGPUCompatibleTaskIds.Contains(Successor)) { RecursiveCall(Successor, InOldIslandID, InNewIslandID, RecursiveCall); } } } };
190 Если (InGPUCompatibleTaskIds.Contains(InTaskId))
192   Объявляет — UPCGComputeKernel* const* FoundKernel = InTaskIdToKernel.Find(InTaskId);
193   Объявляет — UPCGComputeKernel* ProducerKernel = FoundKernel ? *FoundKernel : nullptr;
195   Если (ProducerKernel)
197     Перебор — for (const FPCGGraphTaskInput& TaskInput : InCompiledTasks[InTaskId].Inputs)
199       Если (!TaskInput.DownstreamPin.IsSet())
201         Переходит к следующей итерации — continue;
204       Если (ProducerKernel->SplitGraphAtInput(TaskInput.DownstreamPin->Label))
207         Если (InGPUCompatibleTaskIds.Contains(TaskInput.TaskId))
209           Объявляет — const uint32 UpstreamIslandId = ConnectedGPUNodeIslandIDs[TaskInput.TaskId];
211           Если (ConnectedGPUNodeIslandIDs[InTaskId] == UpstreamIslandId)
214             Вызывает PropagateIslandIDDownstream(InTaskId, ConnectedGPUNodeIslandIDs[InTaskId], NextIslandId++, PropagateIslandIDDownstream)
220     Если (ProducerKernel->SplitGraphAtOutput())
222       Если (const TArray<FPCGTaskId>* Successors = InTaskSuccessors.Find(InTaskId))
224         Перебор — for (FPCGTaskId SuccessorTaskId : *Successors)
226           Если (InGPUCompatibleTaskIds.Contains(SuccessorTaskId))
228             Объявляет — const uint32 SuccessorIsland = ConnectedGPUNodeIslandIDs[SuccessorTaskId];
230             Если (ConnectedGPUNodeIslandIDs[InTaskId] == SuccessorIsland)
233               Вызывает PropagateIslandIDDownstream(SuccessorTaskId, SuccessorIsland, NextIslandId++, PropagateIslandIDDownstream)
246 Иначе
246   Если (const TArray<FPCGTaskId>* Successors = InTaskSuccessors.Find(InTaskId))
248     Перебор — for (FPCGTaskId SuccessorTaskId : *Successors)
250       Если (!InGPUCompatibleTaskIds.Contains(SuccessorTaskId))
252         Переходит к следующей итерации — continue;
255       Объявляет — const uint32 SuccessorIsland = ConnectedGPUNodeIslandIDs[SuccessorTaskId];
258       Объявляет — auto CPUNodeIsDependentOnIsland = [&InCompiledTasks, &InTaskSuccessors, &InGPUCompatibleTaskIds, &ConnectedGPUNodeIslandIDs, &CPUNodeIsDependentOnIslandCached](FPCGTaskId InTaskId, uint32 InIslandID, auto&& RecursiveCall) -> bool { if (bool* CachedValue = CPUNodeIsDependentOnIslandCached.Find({ InTaskId, InIslandID })) { return *CachedValue; } // Is this task is part of the specified island. bool bIsDependent = ConnectedGPUNodeIslandIDs[InTaskId] == InIslandID; if (!bIsDependent) { // Check upstream tasks recursively. for (const FPCGGraphTaskInput& Input : InCompiledTasks[InTaskId].Inputs) { if (RecursiveCall(Input.TaskId, InIslandID, RecursiveCall)) { bIsDependent = true; break; } } } CPUNodeIsDependentOnIslandCached.Add({ InTaskId, InIslandID }, bIsDependent); return bIsDependent; };
286       Если (CPUNodeIsDependentOnIsland(InTaskId, SuccessorIsland, CPUNodeIsDependentOnIsland))
289         Вызывает PropagateIslandIDDownstream(SuccessorTaskId, SuccessorIsland, NextIslandId++, PropagateIslandIDDownstream)
294 Возвращает true
```

<a id="sym-568188"></a>

## FPCGGraphCompilerGPU::CollectGPUNodeSubsets::__anone25bf2570602::__anone25bf2570702

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 174 · function

```
void FPCGGraphCompilerGPU::CollectGPUNodeSubsets::__anone25bf2570602::__anone25bf2570702(FPCGTaskId InTaskId, uint32 InOldIslandID, uint32 InNewIslandID, auto&& RecursiveCall)
```

Лямбда AST · строки 174–187

```
173 Захват лямбды — [&InCompiledTasks, &InTaskSuccessors, &InGPUCompatibleTaskIds, &ConnectedGPUNodeIslandIDs]
175 Записывает в ConnectedGPUNodeIslandIDs[InTaskId] значение InNewIslandID
177 Если (const TArray<FPCGTaskId>* Successors = InTaskSuccessors.Find(InTaskId))
179   Перебор — for (FPCGTaskId Successor : *Successors)
181     Если (ConnectedGPUNodeIslandIDs[Successor] == InOldIslandID && InGPUCompatibleTaskIds.Contains(Successor))
183       Вызывает RecursiveCall(Successor, InOldIslandID, InNewIslandID, RecursiveCall)
```

<a id="sym-568189"></a>

## FPCGGraphCompilerGPU::CollectGPUNodeSubsets::__anone25bf2570602::__anone25bf2570802

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 259 · function

```
bool FPCGGraphCompilerGPU::CollectGPUNodeSubsets::__anone25bf2570602::__anone25bf2570802(FPCGTaskId InTaskId, uint32 InIslandID, auto&& RecursiveCall)
```

Лямбда AST · строки 259–284

```
258 Захват лямбды — [&InCompiledTasks, &InTaskSuccessors, &InGPUCompatibleTaskIds, &ConnectedGPUNodeIslandIDs, &CPUNodeIsDependentOnIslandCached]
260 Если (bool* CachedValue = CPUNodeIsDependentOnIslandCached.Find({ InTaskId, InIslandID }))
262   Возвращает *CachedValue
266 Объявляет — bool bIsDependent = ConnectedGPUNodeIslandIDs[InTaskId] == InIslandID;
268 Если (!bIsDependent)
271   Перебор — for (const FPCGGraphTaskInput& Input : InCompiledTasks[InTaskId].Inputs)
273     Если (RecursiveCall(Input.TaskId, InIslandID, RecursiveCall))
275       Записывает в bIsDependent значение true
276       Выходит из ближайшего цикла или switch — break;
281 Вызывает CPUNodeIsDependentOnIslandCached.Add({ InTaskId, InIslandID }, bIsDependent)
283 Возвращает bIsDependent
```

<a id="sym-568190"></a>

## FPCGGraphCompilerGPU::ExpandGPUNodeKernelsToTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 321 · function

```
void FPCGGraphCompilerGPU::ExpandGPUNodeKernelsToTasks(FPCGGPUCompilationContext & InOutContext,TSet<FPCGTaskId> & InOutGPUCompatibleTaskIds,TArray<FPCGGraphTask> & InOutCompiledTasks,TMap<FPCGTaskId,UPCGComputeKernel * > & OutTaskIdToKernel)
```

AST · строки 321–626

```
327 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCompilerGPU::ExpandGPUNodeKernelsToTasks)
328 Объявляет — const int NumTasksBefore = InOutCompiledTasks.Num();
331 Объявляет — FTaskToSuccessors TaskSuccessors;
332 Вызывает TaskSuccessors.Reserve(InOutCompiledTasks.Num())
333 Цикл — for (FPCGTaskId TaskId = 0; TaskId < InOutCompiledTasks.Num(); ++TaskId)
335   Перебор — for (const FPCGGraphTaskInput& TaskInput : InOutCompiledTasks[TaskId].Inputs)
337     Если (InOutGPUCompatibleTaskIds.Contains(TaskInput.TaskId))
339       Вызывает TaskSuccessors.FindOrAdd(TaskInput.TaskId).AddUnique(TaskId)
345 Объявляет — TArray<UPCGComputeKernel*> NodeKernels;
346 Объявляет — TArray<FPCGKernelEdge> NodeKernelEdges;
347 Объявляет — TMap<const UPCGComputeKernel*, FPCGTaskId> KernelToTaskId;
348 Объявляет — TArray<FPCGPinProperties> KernelInputs;
349 Объявляет — TArray<FPCGPinPropertiesGPU> UpstreamKernelOutputs;
351 Вызывает KernelToTaskId.Reserve(InOutGPUCompatibleTaskIds.Num())
352 Вызывает OutTaskIdToKernel.Reserve(InOutGPUCompatibleTaskIds.Num())
355 Перебор — for (FPCGTaskId TaskId : InOutGPUCompatibleTaskIds)
357   Объявляет — const UPCGSettings* Settings = InOutCompiledTasks[TaskId].Node ? InOutCompiledTasks[TaskId].Node->GetSettings() : nullptr;
358   Если (!ensure(Settings))
360     Переходит к следующей итерации — continue;
363   Вызывает NodeKernels.Reset()
364   Вызывает NodeKernelEdges.Reset()
365   Вызывает Settings->CreateKernels(InOutContext, GetTransientPackage(), InOutCompiledTasks[TaskId].Node, NodeKernels, NodeKernelEdges)
367   Вызывает PCGGraphCompilerGPU::ValidateNodeKernels(Settings, NodeKernels, NodeKernelEdges)
369   Вызывает NodeKernels.Remove(nullptr)
371   Если (NodeKernels.IsEmpty())
373     Переходит к следующей итерации — continue;
376   Ветка препроцессора — #ifdef PCG_GPU_KERNEL_PROFILING
377     Если (NodeKernels.IsValidIndex(Settings->ProfileKernelIndex))
379       Вызывает NodeKernels[Settings->ProfileKernelIndex]->EnableRepeatDispatch()
384   Перебор — for (UPCGComputeKernel* NodeKernel : NodeKernels)
386     Перебор — for (const FPCGKernelOverridableParam& OverridableParam : NodeKernel->GetCachedOverridableParams())
388       Если (OverridableParam.bIsPropertyOverriddenByPin)
390         Вызывает NodeKernelEdges.Emplace(FPCGPinReference(OverridableParam.Label), FPCGPinReference(NodeKernel, OverridableParam.Label))
395   Если (NodeKernelEdges.IsEmpty())
397     Переходит к следующей итерации — continue;
400   Перебор — for (FPCGKernelEdge& KernelEdge : NodeKernelEdges)
402     Если (!KernelEdge.IsConnectedToNodeInput() && !KernelEdge.IsConnectedToNodeOutput())
404       Если (UPCGComputeKernel* UpstreamKernel = KernelEdge.GetUpstreamKernel())
406         Вызывает UpstreamKernel->AddInternalPin(KernelEdge.UpstreamPin.Label)
409       Если (UPCGComputeKernel* DownstreamKernel = KernelEdge.GetDownstreamKernel())
411         Вызывает DownstreamKernel->AddInternalPin(KernelEdge.DownstreamPin.Label)
416   Вызывает KernelToTaskId.Reset()
419   Цикл с условием — while (!NodeKernels.IsEmpty())
423     Объявляет — int ReadyKernelIndex = 0;
425     Цикл — for (int Index = 0; Index < NodeKernels.Num(); ++Index)
428       Объявляет — const FPCGKernelEdge* BlockingEdge = NodeKernelEdges.FindByPredicate([Index, &NodeKernels, &KernelToTaskId](const FPCGKernelEdge& InEdge) { const UPCGComputeKernel* UpstreamKernel = InEdge.UpstreamPin.Kernel; return InEdge.DownstreamPin.Kernel == NodeKernels[Index] && UpstreamKernel && !KernelToTaskId.Contains(UpstreamKernel); });
434       Если (!BlockingEdge)
437         Записывает в ReadyKernelIndex значение Index
438         Выходит из ближайшего цикла или switch — break;
442     Если (ReadyKernelIndex == INDEX_NONE)
444       Вызывает ensureMsgf(false, TEXT("Compilation did not make progress, %d kernels were not processed."), NodeKernels.Num())
445       Выходит из ближайшего цикла или switch — break;
448     Объявляет — UPCGComputeKernel* Kernel = NodeKernels[ReadyKernelIndex];
451     Объявляет — FPCGTaskId NewKernelTaskId = InOutCompiledTasks.Num();
453     Объявляет — FPCGGraphTask TaskCopy = InOutCompiledTasks[TaskId];
454     Записывает в TaskCopy.NodeId значение NewKernelTaskId
455     Вызывает TaskCopy.Inputs.Reset()
457     Объявляет — FPCGGraphTask& NewKernelTask = InOutCompiledTasks.Add_GetRef(MoveTemp(TaskCopy));
460     Вызывает KernelToTaskId.Add(Kernel, NewKernelTaskId)
461     Вызывает OutTaskIdToKernel.Add(NewKernelTaskId, Kernel)
464     Вызывает KernelInputs.Reset()
465     Вызывает Kernel->GetInputPinsAndOverridablePins(KernelInputs)
467     Если (Settings->bTriggerRenderCapture)
469       Обновляет Kernel->KernelFlags операцией |= с (int32)EComputeKernelFlags::TriggerRenderCapture
473     Перебор — for (const FPCGPinProperties& KernelInputProps : KernelInputs)
475       Объявляет — const FPCGKernelEdge* Edge = NodeKernelEdges.FindByPredicate([Kernel, &KernelInputProps](const FPCGKernelEdge& Edge) { return Edge.DownstreamPin.Kernel == Kernel && Edge.DownstreamPin.Label == KernelInputProps.Label; });
480       Если (!Edge)
482         Переходит к следующей итерации — continue;
485       Если (const UPCGComputeKernel* UpstreamKernel = Edge->UpstreamPin.Kernel)
487         Вызывает checkf(KernelToTaskId.Contains(UpstreamKernel), TEXT("Missing kernel '%s', was kernel emitted from CreateKernels()?"), *UpstreamKernel->GetName())
490         Объявляет — const FPCGTaskId UpstreamTaskId = KernelToTaskId[UpstreamKernel];
492         Объявляет — FPCGGraphTaskInput& TaskInput = NewKernelTask.Inputs.AddDefaulted_GetRef();
493         Записывает в TaskInput.TaskId значение UpstreamTaskId
494         Записывает в TaskInput.bProvideData значение true
495         Записывает в TaskInput.DownstreamPin значение KernelInputProps
498         Вызывает UpstreamKernelOutputs.Reset()
499         Вызывает UpstreamKernel->GetOutputPins(UpstreamKernelOutputs)
501         Объявляет — const FPCGPinPropertiesGPU* UpstreamOutput = UpstreamKernelOutputs.FindByPredicate([Edge](const FPCGPinPropertiesGPU& InUpstreamOutput) { return InUpstreamOutput.Label == Edge->UpstreamPin.Label; });
506         Если (ensure(UpstreamOutput))
508           Записывает в TaskInput.UpstreamPin значение *UpstreamOutput
512       Иначе
514         Вызывает check(Edge->IsConnectedToNodeInput())
515         Объявляет — const FName NodePinLabel = Edge->UpstreamPin.Label;
517         Объявляет — const FPCGGraphTaskInput* OriginalTaskInput = InOutCompiledTasks[TaskId].Inputs.FindByPredicate([NodePinLabel, &KernelInputProps](const FPCGGraphTaskInput& TaskInput) { return TaskInput.DownstreamPin && TaskInput.DownstreamPin->Label == NodePinLabel; });
522         Если (OriginalTaskInput)
525           Объявляет — FPCGGraphTaskInput& NewTaskInput = NewKernelTask.Inputs.Add_GetRef(*OriginalTaskInput);
529           Если (NewTaskInput.UpstreamPin)
531             Объявляет — const UPCGSettings* ProducerSettings = InOutCompiledTasks[NewTaskInput.TaskId].Node ? InOutCompiledTasks[NewTaskInput.TaskId].Node->GetSettings() : nullptr;
532             Объявляет — const UPCGPin* ProducerPin = InOutCompiledTasks[NewTaskInput.TaskId].Node ? InOutCompiledTasks[NewTaskInput.TaskId].Node->GetOutputPin(NewTaskInput.UpstreamPin->Label) : nullptr;
536             Если (ProducerSettings && ProducerPin)
538               Записывает в NewTaskInput.UpstreamPin->AllowedTypes значение ProducerSettings->GetCurrentPinTypesID(ProducerPin)
543           Записывает в NewTaskInput.DownstreamPin значение KernelInputProps
550     Перебор — for (const FPCGGraphTaskInput& OriginalInput : InOutCompiledTasks[TaskId].Inputs)
552       Если (!OriginalInput.bProvideData && OriginalInput.DownstreamPin.IsSet())
554         Вызывает NewKernelTask.Inputs.Add(OriginalInput)
558     Вызывает NodeKernels.RemoveAt(ReadyKernelIndex)
562   Если (const TArray<FPCGTaskId>* Successors = TaskSuccessors.Find(TaskId))
564     Перебор — for (FPCGTaskId SuccessorTaskId : *Successors)
566       Перебор — for (FPCGGraphTaskInput& Input : InOutCompiledTasks[SuccessorTaskId].Inputs)
568         Если (Input.TaskId == TaskId && Input.UpstreamPin)
571           Перебор — for (FPCGKernelEdge& Edge : NodeKernelEdges)
573             Если (Edge.IsConnectedToNodeOutput() && Edge.DownstreamPin.Label == Input.UpstreamPin->Label && ensure(Edge.UpstreamPin.Kernel))
575               Записывает в Input.TaskId значение KernelToTaskId[Edge.UpstreamPin.Kernel]
584 Объявляет — const int NumTasksAfter = InOutCompiledTasks.Num();
586 Объявляет — TArray<FPCGTaskId> OldIdToNewId;
589 Вызывает FPCGGraphCompiler::CullTasks( InOutCompiledTasks, /*bAddPassthroughWires=*/false, [&InOutGPUCompatibleTaskIds](const FPCGGraphTask& InTask) { return InOutGPUCompatibleTaskIds.Contains(InTask.NodeId); }, &OldIdToNewId)
598 Вызывает check(OldIdToNewId.Num() == NumTasksAfter)
602 Вызывает InOutGPUCompatibleTaskIds.Reset()
604 Цикл — for (FPCGTaskId OldGPUTaskId = NumTasksBefore; OldGPUTaskId < NumTasksAfter; ++OldGPUTaskId)
606   Объявляет — const FPCGTaskId RemappedId = OldIdToNewId[OldGPUTaskId];
607   Вызывает check(RemappedId != INDEX_NONE)
609   Вызывает InOutGPUCompatibleTaskIds.Add(RemappedId)
615 Объявляет — TMap<FPCGTaskId, UPCGComputeKernel*> TaskIdToKernelBeforeCull = MoveTemp(OutTaskIdToKernel);
616 Вызывает OutTaskIdToKernel.Reset()
618 Перебор — for (TPair<FPCGTaskId, UPCGComputeKernel*>& Entry : TaskIdToKernelBeforeCull)
620   Объявляет — const FPCGTaskId RemappedId = OldIdToNewId[Entry.Key];
621   Вызывает check(RemappedId != INDEX_NONE)
623   Вызывает OutTaskIdToKernel.Add(RemappedId, Entry.Value)
```

<a id="sym-568191"></a>

## FPCGGraphCompilerGPU::ExpandGPUNodeKernelsToTasks::__anone25bf2570902

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 429 · function

```
FPCGGraphCompilerGPU::ExpandGPUNodeKernelsToTasks::__anone25bf2570902(const FPCGKernelEdge& InEdge)
```

Лямбда AST · строки 429–432

```
428 Захват лямбды — [Index, &NodeKernels, &KernelToTaskId]
430 Объявляет — const UPCGComputeKernel* UpstreamKernel = InEdge.UpstreamPin.Kernel;
431 Возвращает InEdge.DownstreamPin.Kernel == NodeKernels[Index] && UpstreamKernel && !KernelToTaskId.Contains(UpstreamKernel)
```

<a id="sym-568192"></a>

## FPCGGraphCompilerGPU::ExpandGPUNodeKernelsToTasks::__anone25bf2570a02

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 476 · function

```
FPCGGraphCompilerGPU::ExpandGPUNodeKernelsToTasks::__anone25bf2570a02(const FPCGKernelEdge& Edge)
```

Лямбда AST · строки 476–478

```
475 Захват лямбды — [Kernel, &KernelInputProps]
477 Возвращает Edge.DownstreamPin.Kernel == Kernel && Edge.DownstreamPin.Label == KernelInputProps.Label
```

<a id="sym-568193"></a>

## FPCGGraphCompilerGPU::ExpandGPUNodeKernelsToTasks::__anone25bf2570b02

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 502 · function

```
FPCGGraphCompilerGPU::ExpandGPUNodeKernelsToTasks::__anone25bf2570b02(const FPCGPinPropertiesGPU& InUpstreamOutput)
```

Лямбда AST · строки 502–504

```
501 Захват лямбды — [Edge]
503 Возвращает InUpstreamOutput.Label == Edge->UpstreamPin.Label
```

<a id="sym-568194"></a>

## FPCGGraphCompilerGPU::ExpandGPUNodeKernelsToTasks::__anone25bf2570c02

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 518 · function

```
FPCGGraphCompilerGPU::ExpandGPUNodeKernelsToTasks::__anone25bf2570c02(const FPCGGraphTaskInput& TaskInput)
```

Лямбда AST · строки 518–520

```
517 Захват лямбды — [NodePinLabel, &KernelInputProps]
519 Возвращает TaskInput.DownstreamPin && TaskInput.DownstreamPin->Label == NodePinLabel
```

<a id="sym-568195"></a>

## FPCGGraphCompilerGPU::ExpandGPUNodeKernelsToTasks::__anone25bf2570d02

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 593 · function

```
FPCGGraphCompilerGPU::ExpandGPUNodeKernelsToTasks::__anone25bf2570d02(const FPCGGraphTask& InTask)
```

Лямбда AST · строки 593–595

```
592 Захват лямбды — [&InOutGPUCompatibleTaskIds]
594 Возвращает InOutGPUCompatibleTaskIds.Contains(InTask.NodeId)
```

<a id="sym-568196"></a>

## FPCGGraphCompilerGPU::CreateGatherTasksAtGPUInputs

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 628 · function

```
void FPCGGraphCompilerGPU::CreateGatherTasksAtGPUInputs(UPCGGraph * InGraph,const TSet<FPCGTaskId> & InGPUCompatibleTaskIds,TArray<FPCGGraphTask> & InOutCompiledTasks)
```

AST · строки 628–737

```
630 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCompilerGPU::CreateGatherTasksAtGPUInputs)
632 Операция — using FOriginalInputPinKey = TPair<FPCGTaskId /* Original GPU task */, FName /* Input pin label */>;
635 Объявляет — TSet<FOriginalInputPinKey> EncounteredInputPins;
636 Объявляет — TMap<FOriginalInputPinKey, FPCGTaskId /* Gather task */> InputPinToGatherTask;
639 Перебор — for (FPCGTaskId GPUTaskId : InGPUCompatibleTaskIds)
641   Вызывает EncounteredInputPins.Empty(EncounteredInputPins.Num())
642   Вызывает InputPinToGatherTask.Empty(InputPinToGatherTask.Num())
646   Цикл — for (int InputIndex = 0; InputIndex < InOutCompiledTasks[GPUTaskId].Inputs.Num(); ++InputIndex)
649     Объявляет — auto CurrentInput = [&InOutCompiledTasks, InputIndex, GPUTaskId]() -> FPCGGraphTaskInput& { return InOutCompiledTasks[GPUTaskId].Inputs[InputIndex]; };
654     Если (!CurrentInput().DownstreamPin.IsSet())
656       Переходит к следующей итерации — continue;
659     Объявляет — const FOriginalInputPinKey PinKey = { GPUTaskId, CurrentInput().DownstreamPin->Label };
662     Если (const FPCGTaskId* GatherTaskId = InputPinToGatherTask.Find(PinKey))
664       Переходит к следующей итерации — continue;
668     Если (!EncounteredInputPins.Contains(PinKey))
670       Вызывает EncounteredInputPins.Add(PinKey)
671       Переходит к следующей итерации — continue;
677     Объявляет — const FPCGTaskId GatherTaskId = InOutCompiledTasks.Num();
678     Объявляет — FPCGGraphTask& GatherTask = InOutCompiledTasks.Emplace_GetRef();
679     Записывает в GatherTask.NodeId значение GatherTaskId
680     Записывает в GatherTask.ParentId значение InOutCompiledTasks[GPUTaskId].ParentId
681     Записывает в GatherTask.ElementSource значение EPCGElementSource::Gather
683     Вызывает InputPinToGatherTask.Add(PinKey, GatherTaskId)
686   Вызывает EncounteredInputPins.Empty(EncounteredInputPins.Num())
689   Цикл — for (int InputIndex = 0; InputIndex < InOutCompiledTasks[GPUTaskId].Inputs.Num(); ++InputIndex)
692     Объявляет — auto CurrentGPUTaskInput = [&InOutCompiledTasks, InputIndex, GPUTaskId]() -> FPCGGraphTaskInput& { return InOutCompiledTasks[GPUTaskId].Inputs[InputIndex]; };
697     Если (!CurrentGPUTaskInput().DownstreamPin)
699       Переходит к следующей итерации — continue;
702     Объявляет — const FOriginalInputPinKey PinKey = { GPUTaskId, CurrentGPUTaskInput().DownstreamPin->Label };
704     Если (const FPCGTaskId* GatherTaskId = InputPinToGatherTask.Find(PinKey))
708       Объявляет — FPCGGraphTaskInput& GatherTaskInput = InOutCompiledTasks[*GatherTaskId].Inputs.Add_GetRef(CurrentGPUTaskInput());
709       Если (GatherTaskInput.DownstreamPin)
711         Записывает в GatherTaskInput.DownstreamPin->Label значение PCGPinConstants::DefaultInputLabel
715       Если (!EncounteredInputPins.Contains(PinKey))
718         Вызывает EncounteredInputPins.Add(PinKey)
720         Записывает в CurrentGPUTaskInput().TaskId значение *GatherTaskId
723         Если (CurrentGPUTaskInput().UpstreamPin)
725           Записывает в CurrentGPUTaskInput().UpstreamPin->Label значение PCGPinConstants::DefaultOutputLabel
728       Иначе
731         Вызывает InOutCompiledTasks[GPUTaskId].Inputs.RemoveAt(InputIndex)
732         Операция — --InputIndex
```

<a id="sym-568197"></a>

## FPCGGraphCompilerGPU::CreateGatherTasksAtGPUInputs::__anone25bf2570e02

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 650 · function

```
FPCGGraphTaskInput & FPCGGraphCompilerGPU::CreateGatherTasksAtGPUInputs::__anone25bf2570e02()
```

Лямбда AST · строки 650–652

```
649 Захват лямбды — [&InOutCompiledTasks, InputIndex, GPUTaskId]
651 Возвращает InOutCompiledTasks[GPUTaskId].Inputs[InputIndex]
```

<a id="sym-568198"></a>

## FPCGGraphCompilerGPU::CreateGatherTasksAtGPUInputs::__anone25bf2570f02

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 693 · function

```
FPCGGraphTaskInput & FPCGGraphCompilerGPU::CreateGatherTasksAtGPUInputs::__anone25bf2570f02()
```

Лямбда AST · строки 693–695

```
692 Захват лямбды — [&InOutCompiledTasks, InputIndex, GPUTaskId]
694 Возвращает InOutCompiledTasks[GPUTaskId].Inputs[InputIndex]
```

<a id="sym-568199"></a>

## FPCGGraphCompilerGPU::SetupVirtualPins

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 739 · function

```
void FPCGGraphCompilerGPU::SetupVirtualPins(const TSet<FPCGTaskId> & InCollapsedTasks,const TArray<FPCGGraphTask> & InCompiledTasks,const FTaskToSuccessors & InTaskSuccessors,const TMap<FPCGTaskId,UPCGComputeKernel * > & InTaskIdToKernel,FOriginalToVirtualPin & OutOriginalToVirtualPin)
```

AST · строки 739–790

```
746 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCompilerGPU::SetupVirtualPins)
749 Объявляет — int InputCount = 0;
750 Объявляет — int OutputCount = 0;
753 Перебор — for (FPCGTaskId GPUTaskId : InCollapsedTasks)
756   Перебор — for (const FPCGGraphTaskInput& Input : InCompiledTasks[GPUTaskId].Inputs)
758     Если (InCollapsedTasks.Contains(Input.TaskId))
760       Переходит к следующей итерации — continue;
764     Если (Input.DownstreamPin.IsSet())
766       Объявляет — const FName VirtualLabel = *FString::Format(TEXT("{0}-VirtualIn{1}"), { Input.DownstreamPin->Label.ToString(), InputCount++ });
767       Объявляет — const bool bIsInputPin = true;
768       Вызывает OutOriginalToVirtualPin.Add({ GPUTaskId, Input.DownstreamPin->Label, bIsInputPin }, VirtualLabel)
774   Если (const UPCGComputeKernel* const* FoundKernel = InTaskIdToKernel.Find(GPUTaskId); ensure(FoundKernel && *FoundKernel))
776     Объявляет — TArray<FPCGPinPropertiesGPU> OutputPins;
777     Вызывает (*FoundKernel)->GetOutputPins(OutputPins)
779     Перебор — for (const FPCGPinPropertiesGPU& PinProps : OutputPins)
781       Объявляет — const FNodePin PinKey = { GPUTaskId, PinProps.Label, /*Pin is input*/false };
782       Если (!OutOriginalToVirtualPin.Contains(PinKey))
784         Объявляет — const FName VirtualLabel = *FString::Format(TEXT("{0}-VirtualOut{1}"), { PinProps.Label.ToString(), OutputCount++ });
785         Вызывает OutOriginalToVirtualPin.Add(PinKey, VirtualLabel)
```

<a id="sym-568200"></a>

## FPCGGraphCompilerGPU::WireComputeGraphTask

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 792 · function

```
void FPCGGraphCompilerGPU::WireComputeGraphTask(FPCGTaskId InGPUGraphTaskId,const TSet<FPCGTaskId> & InCollapsedTasks,TArray<FPCGGraphTask> & InOutCompiledTasks,const FTaskToSuccessors & InTaskSuccessors,const FOriginalToVirtualPin & InOriginalToVirtualPin)
```

AST · строки 792–880

```
799 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCompilerGPU::WireComputeGraphTask)
801 Объявляет — FPCGGraphTask& GPUGraphTask = InOutCompiledTasks[InGPUGraphTaskId];
804 Перебор — for (FPCGTaskId GPUTaskId : InCollapsedTasks)
807   Перебор — for (const FPCGGraphTaskInput& Input : InOutCompiledTasks[GPUTaskId].Inputs)
809     Если (InCollapsedTasks.Contains(Input.TaskId))
811       Переходит к следующей итерации — continue;
814     Объявляет — FPCGGraphTaskInput& AddedInput = GPUGraphTask.Inputs.Add_GetRef(Input);
817     Если (AddedInput.DownstreamPin.IsSet())
820       Объявляет — const FName* VirtualPinLabel = InOriginalToVirtualPin.Find({ GPUTaskId, AddedInput.DownstreamPin->Label, /*bIsInputPin=*/true });
822       Если (ensure(VirtualPinLabel))
824         Записывает в AddedInput.DownstreamPin->Label значение *VirtualPinLabel
829   Если (!InTaskSuccessors.Contains(GPUTaskId))
831     Переходит к следующей итерации — continue;
835   Перебор — for (FPCGTaskId Successor : InTaskSuccessors[GPUTaskId])
837     Если (InCollapsedTasks.Contains(Successor))
839       Переходит к следующей итерации — continue;
843     Объявляет — FPCGGraphTask& DownstreamCPUNode = InOutCompiledTasks[Successor];
848     Объявляет — TArray<FPCGGraphTaskInput> NewInputs;
849     Перебор — for (FPCGGraphTaskInput& ExistingInput : DownstreamCPUNode.Inputs)
851       Вызывает NewInputs.Add(MoveTemp(ExistingInput))
854       Если (ExistingInput.TaskId != GPUTaskId)
856         Переходит к следующей итерации — continue;
860       Объявляет — FPCGGraphTaskInput NewInput = NewInputs.Last();
861       Записывает в NewInput.TaskId значение InGPUGraphTaskId
863       Если (NewInput.UpstreamPin.IsSet())
866         Объявляет — const FName* VirtualPinLabel = InOriginalToVirtualPin.Find({ GPUTaskId, NewInput.UpstreamPin->Label, /*Pin is input*/false });
868         Если (ensure(VirtualPinLabel))
870           Записывает в NewInput.UpstreamPin->Label значение *VirtualPinLabel
874       Вызывает NewInputs.Add(MoveTemp(NewInput))
877     Записывает в DownstreamCPUNode.Inputs значение MoveTemp(NewInputs)
```

<a id="sym-568201"></a>

## FPCGGraphCompilerGPU::BuildComputeGraphTask

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 882 · function

```
void FPCGGraphCompilerGPU::BuildComputeGraphTask(FPCGGPUCompilationContext & InOutContext,FPCGTaskId InGPUGraphTaskId,UPCGGraph * InGraph,uint32 InGridSize,uint32 InComputeGraphIndex,const TSet<FPCGTaskId> & InCollapsedTasks,const TArray<FPCGTaskId> & InComputeElementTasks,const FTaskToSuccessors & InTaskSuccessors,TArray<FPCGGraphTask> & InOutCompiledTasks,const FOriginalToVirtualPin & InOriginalToVirtualPin,TMap<FPCGTaskId,UPCGComputeKernel * > & InTaskIdToKernel)
```

AST · строки 882–959

```
895 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCompilerGPU::BuildComputeGraphTask)
897 Вызывает check(InGraph)
899 Объявляет — FPCGGraphCompiler& GraphCompiler = InOutContext.GetGraphCompiler();
900 Объявляет — UPCGComputeGraph* ComputeGraph = GraphCompiler.GetComputeGraph(InGraph, InGridSize, InComputeGraphIndex);
907 Если (!ComputeGraph)
914   Объявляет — UObject* ComputeGraphOuter = InOutContext.GetGraphCompiler().IsCooking() ? InGraph : Cast<UObject>(GetTransientPackage());
915   Объявляет — const FName GraphName = MakeUniqueObjectName(ComputeGraphOuter, UPCGComputeGraph::StaticClass(), InGraph->GetFName());
916   Записывает в ComputeGraph значение InOutContext.NewObject_AnyThread<UPCGComputeGraph>(ComputeGraphOuter, GraphName)
917   Вызывает InOutContext.SetStaticAttributeTable(&ComputeGraph->GetStaticAttributeTable())
921   Вызывает ComputeGraph->Bindings.Add(UPCGDataBinding::StaticClass())
923   Вызывает BuildComputeGraphStaticData(InOutCompiledTasks, InCollapsedTasks, InTaskIdToKernel, ComputeGraph)
925   Объявляет — FPinToDataInterface OutputPinDataInterfaces;
927   Вызывает CreateDataInterfaces(InOutContext, InOutCompiledTasks, InCollapsedTasks, InComputeElementTasks, InTaskSuccessors, InOriginalToVirtualPin, InTaskIdToKernel, ComputeGraph, OutputPinDataInterfaces)
929   Вызывает CompileComputeGraph(InOutContext, InOutCompiledTasks, InCollapsedTasks, InComputeElementTasks, InTaskSuccessors, InOriginalToVirtualPin, OutputPinDataInterfaces, InTaskIdToKernel, ComputeGraph)
933   Вызывает ComputeGraph->StringTable.RemoveAllSwap([](const FString& InString) { return InString.IsEmpty(); })
935   Перебор — for (FPCGTaskId TaskId : InCollapsedTasks)
938     Вызывает InTaskIdToKernel[TaskId]->Rename(nullptr, ComputeGraph)
942   Вызывает InOutContext.SetStaticAttributeTable(nullptr)
945 Объявляет — const int32 ComputeGraphIndex = InOutContext.AddCompiledComputeGraph(ComputeGraph);
946 Вызывает ensure(ComputeGraphIndex == InComputeGraphIndex)
948 Если (GraphCompiler.IsCooking())
950   Объявляет — TObjectPtr<UPCGComputeGraphSettings> Settings = NewObject<UPCGComputeGraphSettings>(InGraph);
951   Записывает в Settings->ComputeGraphIndex значение ComputeGraphIndex
952   Записывает в InOutCompiledTasks[InGPUGraphTaskId].ElementSource значение EPCGElementSource::FromCookedSettings
953   Записывает в InOutCompiledTasks[InGPUGraphTaskId].CookedSettings значение Settings
955 Иначе
957   Записывает в InOutCompiledTasks[InGPUGraphTaskId].Element значение MakeShared<FPCGComputeGraphElement>(ComputeGraphIndex)
```

<a id="sym-568202"></a>

## FPCGGraphCompilerGPU::BuildComputeGraphTask::__anone25bf2571002

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 933 · function

```
FPCGGraphCompilerGPU::BuildComputeGraphTask::__anone25bf2571002(const FString& InString)
```

Лямбда AST · строки 933–933

```
933 Захват лямбды — []
933 Возвращает InString.IsEmpty()
```

<a id="sym-568203"></a>

## FPCGGraphCompilerGPU::BuildComputeGraphStaticData

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 961 · function

```
void FPCGGraphCompilerGPU::BuildComputeGraphStaticData(const TArray<FPCGGraphTask> & InCompiledTasks,const TSet<FPCGTaskId> & InCollapsedTasks,const TMap<FPCGTaskId,UPCGComputeKernel * > & InTaskIdToKernel,UPCGComputeGraph * InOutComputeGraph)
```

AST · строки 961–993

```
967 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCompilerGPU::BuildComputeGraphStaticData)
969 Перебор — for (FPCGTaskId TaskId : InCollapsedTasks)
971   Если (const UPCGComputeKernel* Kernel = InTaskIdToKernel[TaskId]; ensure(Kernel))
974     Объявляет — TArray<FPCGKernelAttributeKey> AttributeKeys;
975     Вызывает Kernel->GetKernelAttributeKeys(AttributeKeys)
977     Перебор — for (const FPCGKernelAttributeKey& Key : AttributeKeys)
979       Если (InOutComputeGraph->StaticAttributeTable.AddAttribute(Key) == INDEX_NONE)
981         Вызывает UE_LOGFMT(LogPCG, Error, "FPCGGraphCompilerGPU: Static attribute table exceeded maximum size ({Maximum}), use the 'Dump Data Descriptions' setting on the GPU node(s) to list attributes that are present.", PCGDataCollectionPackingConstants::MAX_NUM_CUSTOM_ATTRS)
983         Выходит из ближайшего цикла или switch — break;
988     Вызывает Kernel->AddStaticCreatedStrings(InOutComputeGraph->StringTable)
992 Вызывает ensure(InOutComputeGraph->StaticAttributeTable.Num() <= PCGDataCollectionPackingConstants::MAX_NUM_CUSTOM_ATTRS)
```

<a id="sym-568204"></a>

## FPCGGraphCompilerGPU::CreateDataInterfaces

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 995 · function

```
void FPCGGraphCompilerGPU::CreateDataInterfaces(FPCGGPUCompilationContext & InOutContext,const TArray<FPCGGraphTask> & InCompiledTasks,const TSet<FPCGTaskId> & InCollapsedTasks,const TArray<FPCGTaskId> & InComputeElementTasks,const FTaskToSuccessors & InTaskSuccessors,const FOriginalToVirtualPin & InOriginalToVirtualPin,const TMap<FPCGTaskId,UPCGComputeKernel * > & InTaskIdToKernel,UPCGComputeGraph * InOutComputeGraph,FPinToDataInterface & InOutPinToDataInterface)
```

AST · строки 995–1263

```
1006 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCompilerGPU::CreateDataInterfaces)
1010 Объявляет — auto CreateOutputDataInterface = [&InOutContext, &InCollapsedTasks, &InCompiledTasks, &InTaskIdToKernel, InOutComputeGraph](FPCGTaskId InProducerTaskId, bool bRequiresExport, const FPCGPinProperties& InOutputPinProperties) -> UPCGComputeDataInterface* { TRACE_CPUPROFILER_EVENT_SCOPE(CreateDataInterface); // The kernel that produced this data, if any (otherwise could be CPU node or a node from a different compute graph). const UPCGComputeKernel* ProducerKernel = nullptr; if (UPCGComputeKernel* const* FoundKernel = InTaskIdToKernel.Find(InProducerTaskId)) { ProducerKernel = *FoundKernel; } const UPCGSettings* ProducerSettings = nullptr; if (InCompiledTasks[InProducerTaskId].Node) { ProducerSettings = InCompiledTasks[InProducerTaskId].Node->GetSettings(); } else if (InCompiledTasks[InProducerTaskId].Element && InCompiledTasks[InProducerTaskId].Element->IsGridLinkage()) { // Special case - edges that cross grids without an explicit grid size node have a special grid linkage element. In this case // look up the producer settings from the link. This enables the data upload indicator to be displayed on the producer. const PCGGraphExecutor::FPCGGridLinkageElement& LinkElement = static_cast<const PCGGraphExecutor::FPCGGridLinkageElement&>(*InCompiledTasks[InProducerTaskId].Element); const UPCGPin* UpstreamPin = LinkElement.GetUpstreamPin(); const UPCGNode* Node = UpstreamPin ? UpstreamPin->Node.Get() : nullptr; ProducerSettings = Node ? Node->GetSettings() : nullptr; } FPCGPinProperties PinProperties = InOutputPinProperties; PCGComputeHelpers::FCreateDataInterfaceParams Params; Params.Context = &InOutContext; Params.PinProperties = &PinProperties; Params.ProducerKernel = ProducerKernel; Params.ObjectOuter = InOutComputeGraph; Params.bProducedByCPU = !InCollapsedTasks.Contains(InProducerTaskId); Params.bRequiresExport = bRequiresExport; Params.NodeForDebug = InCompiledTasks[InProducerTaskId].Node; UPCGComputeDataInterface* DataInterface = nullptr; if (ProducerKernel) { // Allow kernel to decide which DI should be created. DataInterface = ProducerKernel->CreateOutputPinDataInterface(Params); } else { // Use default logic for DI creation. DataInterface = PCGComputeHelpers::CreateOutputPinDataInterface(Params); } if (DataInterface) { DataInterface->SetProducerKernel(ProducerKernel); DataInterface->SetProducerSettings(ProducerSettings); DataInterface->SetOutputPin(PinProperties.Label); DataInterface->SetProducedByCPU(Params.bProducedByCPU); } return DataInterface; };
1073 Перебор — for (FPCGTaskId TaskId : InCollapsedTasks)
1075   Объявляет — TArray<FPCGPinProperties> OutputPinsProperties;
1079   Объявляет — const UPCGComputeKernel* TaskKernel = nullptr;
1080   Если (UPCGComputeKernel* const* FoundKernel = InTaskIdToKernel.Find(TaskId))
1082     Записывает в TaskKernel значение *FoundKernel
1085   Если (TaskKernel)
1088     Объявляет — TArray<FPCGPinPropertiesGPU> OutputPins;
1089     Вызывает TaskKernel->GetOutputPins(OutputPins)
1091     Перебор — for (const FPCGPinPropertiesGPU& Pin : OutputPins)
1093       Вызывает OutputPinsProperties.Add(Pin)
1096   Иначе
1096     Если (const UPCGSettings* Settings = InCompiledTasks[TaskId].Node ? InCompiledTasks[TaskId].Node->GetSettings() : nullptr)
1099       Записывает в OutputPinsProperties значение Settings->AllOutputPinProperties()
1103   Перебор — for (const FPCGPinProperties& OutputPinProperties : OutputPinsProperties)
1105     Если (OutputPinProperties.Label == NAME_None)
1107       Переходит к следующей итерации — continue;
1110     Если (InOutPinToDataInterface.Contains({ TaskId, OutputPinProperties.Label }))
1112       Переходит к следующей итерации — continue;
1116     Объявляет — bool bRequiresExport = false;
1117     Если (const TArray<FPCGTaskId>* Successors = InTaskSuccessors.Find(TaskId))
1119       Перебор — for (FPCGTaskId Successor : *Successors)
1121         Перебор — for (const FPCGGraphTaskInput& Input : InCompiledTasks[Successor].Inputs)
1123           Если (Input.TaskId == TaskId && Input.UpstreamPin && Input.UpstreamPin->Label == OutputPinProperties.Label && !InCollapsedTasks.Contains(Successor))
1125             Записывает в bRequiresExport значение true
1126             Выходит из ближайшего цикла или switch — break;
1132     Если (UPCGComputeDataInterface* OutputDI = CreateOutputDataInterface(TaskId, bRequiresExport, OutputPinProperties))
1135       Объявляет — const FName* VirtualPinLabel = InOriginalToVirtualPin.Find({ TaskId, OutputPinProperties.Label, /*bIsInputPin*/false });
1136       Вызывает OutputDI->SetOutputPin(OutputPinProperties.Label, VirtualPinLabel)
1138       Вызывает InOutComputeGraph->DataInterfaces.Add(OutputDI)
1140       Вызывает InOutPinToDataInterface.Add({ TaskId, OutputPinProperties.Label }, OutputDI)
1143       Если (const TArray<FPCGTaskId>* Successors = InTaskSuccessors.Find(TaskId))
1145         Перебор — for (FPCGTaskId Successor : *Successors)
1147           Перебор — for (const FPCGGraphTaskInput& Input : InCompiledTasks[Successor].Inputs)
1149             Если (Input.TaskId == TaskId && Input.UpstreamPin && Input.DownstreamPin)
1152               Объявляет — const FName* VirtualInputPinLabel = InOriginalToVirtualPin.Find({ TaskId, Input.DownstreamPin->Label, /*bIsInputPin=*/true });
1153               Вызывает OutputDI->AddDownstreamInputPin(Input.DownstreamPin->Label, VirtualInputPinLabel)
1162   Перебор — for (const FPCGGraphTaskInput& Input : InCompiledTasks[TaskId].Inputs)
1165     Если (InCollapsedTasks.Contains(Input.TaskId) || InComputeElementTasks.Contains(Input.TaskId))
1167       Переходит к следующей итерации — continue;
1170     Если (!Input.DownstreamPin.IsSet())
1172       Переходит к следующей итерации — continue;
1175     Если (!Input.UpstreamPin.IsSet())
1177       Переходит к следующей итерации — continue;
1180     Если (TaskKernel && !TaskKernel->UploadInputPinDataToGPU(Input.DownstreamPin->Label))
1182       Вызывает UE_LOGF(LogPCG, Verbose, "Kernel '%ls' input pin '%ls' does not require data on GPU, skipped creating data interface.", *TaskKernel->GetName(), *Input.DownstreamPin->Label.ToString())
1183       Переходит к следующей итерации — continue;
1186     Объявляет — UPCGComputeDataInterface* OutputDI = nullptr;
1188     Если (UPCGComputeDataInterface** FoundOutputDI = InOutPinToDataInterface.Find({ Input.TaskId, Input.UpstreamPin->Label }))
1190       Записывает в OutputDI значение *FoundOutputDI
1192     Иначе
1192       Если (UPCGComputeDataInterface* NewOutputDI = CreateOutputDataInterface(Input.TaskId, /*bRequiresExport=*/false, *Input.UpstreamPin))
1194         Записывает в OutputDI значение NewOutputDI
1197         Объявляет — const FName* VirtualPinLabel = InOriginalToVirtualPin.Find({ Input.TaskId, Input.UpstreamPin->Label, /*bIsInputPin*/false });
1198         Вызывает OutputDI->SetOutputPin(Input.UpstreamPin->Label, VirtualPinLabel)
1200         Вызывает InOutComputeGraph->DataInterfaces.Add(OutputDI)
1202         Вызывает InOutPinToDataInterface.Add({ Input.TaskId, Input.UpstreamPin->Label }, OutputDI)
1205     Если (OutputDI)
1208       Объявляет — const FName* VirtualPinLabel = InOriginalToVirtualPin.Find({ TaskId, Input.DownstreamPin->Label, /*bIsInputPin=*/true });
1209       Вызывает OutputDI->AddDownstreamInputPin(Input.DownstreamPin->Label, VirtualPinLabel)
1218 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ResolveDataInterfaceLegacy)
1220 Объявляет — auto IsKernelLegacy = [&InTaskIdToKernel](FPCGTaskId TaskId) -> bool { const UPCGComputeKernel* const* FoundKernel = InTaskIdToKernel.Find(TaskId); if (!FoundKernel || !*FoundKernel) { return false; } const UPCGCustomHLSLSettings* CustomHLSLSettings = Cast<UPCGCustomHLSLSettings>((*FoundKernel)->GetSettings()); return CustomHLSLSettings && CustomHLSLSettings->GetUseLegacyDataCollectionAPI(); };
1231 Перебор — for (const TPair<TPair<FPCGTaskId, FName>, UPCGComputeDataInterface*>& PinAndDataInterface : InOutPinToDataInterface)
1233   Объявляет — UPCGDataCollectionDataInterface* DataCollectionDI = Cast<UPCGDataCollectionDataInterface>(PinAndDataInterface.Value);
1234   Если (!DataCollectionDI)
1236     Переходит к следующей итерации — continue;
1239   Объявляет — const FPCGTaskId ProducerTaskId = PinAndDataInterface.Key.Key;
1240   Объявляет — const FName ProducerPinLabel = PinAndDataInterface.Key.Value;
1242   Объявляет — bool bAnyConsumerLegacy = false;
1245   Цикл — for (FPCGTaskId TaskId = 0; !bAnyConsumerLegacy && TaskId < (FPCGTaskId)InCompiledTasks.Num(); ++TaskId)
1247     Перебор — for (const FPCGGraphTaskInput& TaskInput : InCompiledTasks[TaskId].Inputs)
1249       Если (TaskInput.TaskId == ProducerTaskId && TaskInput.UpstreamPin.IsSet() && TaskInput.UpstreamPin.GetValue().Label == ProducerPinLabel && IsKernelLegacy(TaskId))
1254         Записывает в bAnyConsumerLegacy значение true
1255         Выходит из ближайшего цикла или switch — break;
1260   Записывает в DataCollectionDI->bLegacyAllowSettersOnInputs значение bAnyConsumerLegacy
```

<a id="sym-568205"></a>

## FPCGGraphCompilerGPU::CreateDataInterfaces::__anone25bf2571102

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 1011 · function

```
UPCGComputeDataInterface * FPCGGraphCompilerGPU::CreateDataInterfaces::__anone25bf2571102(FPCGTaskId InProducerTaskId, bool bRequiresExport, const FPCGPinProperties& InOutputPinProperties)
```

Лямбда AST · строки 1011–1070

```
1010 Захват лямбды — [&InOutContext, &InCollapsedTasks, &InCompiledTasks, &InTaskIdToKernel, InOutComputeGraph]
1012 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateDataInterface)
1015 Объявляет — const UPCGComputeKernel* ProducerKernel = nullptr;
1016 Если (UPCGComputeKernel* const* FoundKernel = InTaskIdToKernel.Find(InProducerTaskId))
1018   Записывает в ProducerKernel значение *FoundKernel
1021 Объявляет — const UPCGSettings* ProducerSettings = nullptr;
1023 Если (InCompiledTasks[InProducerTaskId].Node)
1025   Записывает в ProducerSettings значение InCompiledTasks[InProducerTaskId].Node->GetSettings()
1027 Иначе
1027   Если (InCompiledTasks[InProducerTaskId].Element && InCompiledTasks[InProducerTaskId].Element->IsGridLinkage())
1031     Объявляет — const PCGGraphExecutor::FPCGGridLinkageElement& LinkElement = static_cast<const PCGGraphExecutor::FPCGGridLinkageElement&>(*InCompiledTasks[InProducerTaskId].Element);
1032     Объявляет — const UPCGPin* UpstreamPin = LinkElement.GetUpstreamPin();
1033     Объявляет — const UPCGNode* Node = UpstreamPin ? UpstreamPin->Node.Get() : nullptr;
1034     Записывает в ProducerSettings значение Node ? Node->GetSettings() : nullptr
1037 Объявляет — FPCGPinProperties PinProperties = InOutputPinProperties;
1039 Объявляет — PCGComputeHelpers::FCreateDataInterfaceParams Params;
1040 Записывает в Params.Context значение &InOutContext
1041 Записывает в Params.PinProperties значение &PinProperties
1042 Записывает в Params.ProducerKernel значение ProducerKernel
1043 Записывает в Params.ObjectOuter значение InOutComputeGraph
1044 Записывает в Params.bProducedByCPU значение !InCollapsedTasks.Contains(InProducerTaskId)
1045 Записывает в Params.bRequiresExport значение bRequiresExport
1046 Записывает в Params.NodeForDebug значение InCompiledTasks[InProducerTaskId].Node
1048 Объявляет — UPCGComputeDataInterface* DataInterface = nullptr;
1050 Если (ProducerKernel)
1053   Записывает в DataInterface значение ProducerKernel->CreateOutputPinDataInterface(Params)
1055 Иначе
1058   Записывает в DataInterface значение PCGComputeHelpers::CreateOutputPinDataInterface(Params)
1061 Если (DataInterface)
1063   Вызывает DataInterface->SetProducerKernel(ProducerKernel)
1064   Вызывает DataInterface->SetProducerSettings(ProducerSettings)
1065   Вызывает DataInterface->SetOutputPin(PinProperties.Label)
1066   Вызывает DataInterface->SetProducedByCPU(Params.bProducedByCPU)
1069 Возвращает DataInterface
```

<a id="sym-568206"></a>

## FPCGGraphCompilerGPU::CreateDataInterfaces::__anone25bf2571202

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 1221 · function

```
bool FPCGGraphCompilerGPU::CreateDataInterfaces::__anone25bf2571202(FPCGTaskId TaskId)
```

Лямбда AST · строки 1221–1229

```
1220 Захват лямбды — [&InTaskIdToKernel]
1222 Объявляет — const UPCGComputeKernel* const* FoundKernel = InTaskIdToKernel.Find(TaskId);
1223 Если (!FoundKernel || !*FoundKernel)
1225   Возвращает false
1227 Объявляет — const UPCGCustomHLSLSettings* CustomHLSLSettings = Cast<UPCGCustomHLSLSettings>((*FoundKernel)->GetSettings());
1228 Возвращает CustomHLSLSettings && CustomHLSLSettings->GetUseLegacyDataCollectionAPI()
```

<a id="sym-568207"></a>

## FPCGGraphCompilerGPU::CompileComputeGraph

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 1265 · function

```
void FPCGGraphCompilerGPU::CompileComputeGraph(FPCGGPUCompilationContext & InOutContext,const TArray<FPCGGraphTask> & InCompiledTasks,const TSet<FPCGTaskId> & InCollapsedTasks,const TArray<FPCGTaskId> & InComputeElementTasks,const FTaskToSuccessors & InTaskSuccessors,const FOriginalToVirtualPin & InOriginalToVirtualPin,const FPinToDataInterface & InOutputPinToDataInterface,const TMap<FPCGTaskId,UPCGComputeKernel * > & InTaskIdToKernel,UPCGComputeGraph * InOutComputeGraph)
```

AST · строки 1265–1892

```
1276 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCompilerGPU::CompileComputeGraph)
1278 Объявляет — TMap<const UComputeDataInterface*, TArray<FShaderFunctionDefinition>> DataInterfaceToInputs;
1279 Объявляет — TMap<const UComputeDataInterface*, TArray<FShaderFunctionDefinition>> DataInterfaceToOutputs;
1281 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CacheDataInterfaceInputOutputs)
1282 Перебор — for (const TPair<TPair</*Node task*/FPCGTaskId, /*Pin label*/FName>, UPCGComputeDataInterface*>& PinAndDataInterface : InOutputPinToDataInterface)
1285   Объявляет — TArray<FShaderFunctionDefinition>& InputDefinitions = DataInterfaceToInputs.FindOrAdd(PinAndDataInterface.Value);
1286   Вызывает InputDefinitions.Reserve(128)
1287   Вызывает PinAndDataInterface.Value->GetSupportedInputs(InputDefinitions)
1289   Объявляет — TArray<FShaderFunctionDefinition>& OutputDefinitions = DataInterfaceToOutputs.FindOrAdd(PinAndDataInterface.Value);
1290   Вызывает OutputDefinitions.Reserve(128)
1291   Вызывает PinAndDataInterface.Value->GetSupportedOutputs(OutputDefinitions)
1296 Объявляет — TSet<FPCGTaskId> RemainingTasks;
1297 Объявляет — TArray<FPCGTaskId> ReadyTasks;
1298 Вызывает RemainingTasks.Reserve(InCollapsedTasks.Num())
1299 Вызывает ReadyTasks.Reserve(InCollapsedTasks.Num())
1301 Перебор — for (FPCGTaskId TaskId : InCollapsedTasks)
1303   Объявляет — bool bTaskReady = true;
1304   Перебор — for (const FPCGGraphTaskInput& Input : InCompiledTasks[TaskId].Inputs)
1306     Если (InCollapsedTasks.Contains(Input.TaskId))
1308       Записывает в bTaskReady значение false
1309       Выходит из ближайшего цикла или switch — break;
1313   Если (bTaskReady)
1315     Вызывает ReadyTasks.Add(TaskId)
1317   Иначе
1319     Вызывает RemainingTasks.Add(TaskId)
1323 Цикл с условием — while (!ReadyTasks.IsEmpty())
1325   Объявляет — FPCGTaskId TaskId = ReadyTasks.Pop();
1328   Если (const TArray<FPCGTaskId>* Successors = InTaskSuccessors.Find(TaskId))
1330     Перебор — for (const FPCGTaskId Successor : *Successors)
1332       Если (!RemainingTasks.Contains(Successor))
1334         Переходит к следующей итерации — continue;
1337       Объявляет — bool bTaskReady = true;
1338       Перебор — for (const FPCGGraphTaskInput& Input : InCompiledTasks[Successor].Inputs)
1340         Если (RemainingTasks.Contains(Input.TaskId) || ReadyTasks.Contains(Input.TaskId))
1342           Записывает в bTaskReady значение false
1343           Выходит из ближайшего цикла или switch — break;
1347       Если (bTaskReady)
1349         Вызывает ReadyTasks.Add(Successor)
1350         Вызывает RemainingTasks.Remove(Successor)
1355   Объявляет — const UPCGNode* Node = InCompiledTasks[TaskId].Node;
1357   Объявляет — const UPCGSettings* Settings = Node ? Node->GetSettings() : nullptr;
1358   Вызывает check(Settings && Settings->bEnabled && Settings->ShouldExecuteOnGPU())
1360   Операция — struct FInterfaceBinding { const UComputeDataInterface* DataInterface = nullptr; int32 DataInterfaceBindingIndex = INDEX_NONE; FName Prefix = NAME_None; FName PinLabel = NAME_None; FString BindingFunctionName; }
1369   Операция — struct FKernelWithDataBindings { UPCGComputeKernel* Kernel = nullptr; TArray<FInterfaceBinding> InputDataBindings; TArray<FInterfaceBinding> OutputDataBindings; }
1376   Объявляет — FKernelWithDataBindings KernelWithBindings;
1378   Объявляет — const int32 KernelIndex = InOutComputeGraph->KernelInvocations.Num();
1379   Записывает в KernelWithBindings.Kernel значение InTaskIdToKernel[TaskId]
1380   Вызывает check(KernelWithBindings.Kernel)
1381   Вызывает KernelWithBindings.Kernel->SetKernelIndex(KernelIndex)
1383   Вызывает InOutComputeGraph->KernelInvocations.Add(KernelWithBindings.Kernel)
1385   Объявляет — TArray<FPCGPinPropertiesGPU> KernelOutputPinProperties;
1386   Вызывает KernelWithBindings.Kernel->GetOutputPins(KernelOutputPinProperties)
1388   Если (const UPCGStaticMeshSpawnerKernel* SMSpawnerKernel = Cast<UPCGStaticMeshSpawnerKernel>(KernelWithBindings.Kernel))
1390     Вызывает InOutComputeGraph->StaticMeshSpawners.Add(SMSpawnerKernel)
1395   Объявляет — auto GetDataLabels = [Kernel=KernelWithBindings.Kernel, InOutComputeGraph](const auto& PinProperties) { for (const FPCGPinProperties& PinProps : PinProperties) { TArray<FString> DataLabels; Kernel->GetDataLabels(PinProps.Label, DataLabels); if (!DataLabels.IsEmpty()) { FPCGPinDataLabels& PinDataLabels = InOutComputeGraph->StaticDataLabelsTable.FindOrAdd(Kernel->GetKernelIndex()); FPCGDataLabels& Labels = PinDataLabels.PinToDataLabels.Add(PinProps.Label); Labels.Labels = MoveTemp(DataLabels); } } };
1411   Объявляет — TArray<FPCGPinProperties> InputPinProperties;
1412   Вызывает KernelWithBindings.Kernel->GetInputPins(InputPinProperties)
1413   Вызывает GetDataLabels(InputPinProperties)
1415   Вызывает GetDataLabels(KernelOutputPinProperties)
1418   Операция — struct FDataInterfaceInfo { FDataInterfaceInfo(int InIndex, FName InPrefix, FName InPinLabel) : Index(InIndex) , Prefix(InPrefix) , PinLabel(InPinLabel) {} int Index = INDEX_NONE; FName Prefix = NAME_None; FName PinLabel = NAME_None; }
1431   Объявляет — TArray<FDataInterfaceInfo> InputDataInterfaces;
1432   Объявляет — TArray<FDataInterfaceInfo> OutputDataInterfaces;
1433   Вызывает InputDataInterfaces.Reserve(8)
1434   Вызывает OutputDataInterfaces.Reserve(8)
1436   Объявляет — TMap</*OriginalPinLabel*/FName, /*VirtualPinLabel*/FName, TInlineSetAllocator<8>> OriginalToVirtualInputPin;
1438   Объявляет — auto CreateDataResolverDataInterface = [&InOutContext, Kernel = KernelWithBindings.Kernel, InOutComputeGraph](TArray<FDataInterfaceInfo>& InOutDataInterfaces, FName PinLabel, bool bIsInput) { // Add data label resolver DI if this pin uses any data labels. const FPCGPinDataLabels* PinDataLabels = InOutComputeGraph->GetStaticDataLabelsTable().Find(Kernel->GetKernelIndex()); const FPCGDataLabels* DataLabels = PinDataLabels ? PinDataLabels->PinToDataLabels.Find(PinLabel) : nullptr; if (DataLabels && !DataLabels->Labels.IsEmpty()) { UPCGDataLabelResolverDataInterface* Resolver = InOutContext.NewObject_AnyThread<UPCGDataLabelResolverDataInterface>(InOutComputeGraph); Resolver->Kernel = Kernel; Resolver->PinLabel = PinLabel; Resolver->bIsInput = bIsInput; const int ResolverIndex = InOutComputeGraph->DataInterfaces.Add(Resolver); InOutDataInterfaces.Emplace(ResolverIndex, FName(*PCGComputeHelpers::GetDataLabelResolverName(PinLabel)), /*PinLabel=*/NAME_None); } };
1457   Перебор — for (const FPCGGraphTaskInput& Input : InCompiledTasks[TaskId].Inputs)
1462     Объявляет — const bool bValidInput = InCollapsedTasks.Contains(Input.TaskId) || !InComputeElementTasks.Contains(Input.TaskId);
1463     Если (!bValidInput)
1465       Переходит к следующей итерации — continue;
1468     Если (!Input.UpstreamPin || !Input.DownstreamPin)
1472       Переходит к следующей итерации — continue;
1476     Если (const FName* VirtualPin = InOriginalToVirtualPin.Find(FNodePin(TaskId, Input.DownstreamPin->Label, /*IsInput*/true)))
1478       Вызывает InOutComputeGraph->KernelPinToVirtualPinLabel.Add(FPCGKernelPin(KernelIndex, Input.DownstreamPin->Label, /*bInIsInput=*/true), *VirtualPin)
1479       Записывает в InOutComputeGraph->VirtualInputPinToType.FindOrAdd(*VirtualPin) значение Input.DownstreamPin->AllowedTypes
1480       Вызывает OriginalToVirtualInputPin.Add(Input.DownstreamPin->Label, *VirtualPin)
1483     Объявляет — UPCGComputeDataInterface* const* FoundDI = InOutputPinToDataInterface.Find({ Input.TaskId, Input.UpstreamPin->Label });
1484     Если (!FoundDI || !*FoundDI)
1486       Вызывает UE_LOGFMT(LogPCG, Verbose, "No data interface associated with pin '{Label}', expected if the pin opted out of creating one.", Input.UpstreamPin->Label)
1487       Переходит к следующей итерации — continue;
1490     Объявляет — const int Index = InOutComputeGraph->DataInterfaces.Find(*FoundDI);
1491     Если (Index == INDEX_NONE)
1493       Вызывает ensure(false)
1494       Переходит к следующей итерации — continue;
1497     Вызывает InputDataInterfaces.Emplace(Index, /*Prefix=*/Input.DownstreamPin->Label, /*PinLabel=*/Input.DownstreamPin->Label)
1499     Вызывает CreateDataResolverDataInterface(InputDataInterfaces, Input.DownstreamPin->Label, /*bIsInput=*/true)
1503   Перебор — for (const FPCGPinPropertiesGPU& OutputPinProperties : KernelOutputPinProperties)
1505     Если (OutputPinProperties.Label == NAME_None)
1507       Переходит к следующей итерации — continue;
1510     Объявляет — UPCGComputeDataInterface* const* FoundDI = InOutputPinToDataInterface.Find({ TaskId, OutputPinProperties.Label });
1511     Если (!FoundDI || !*FoundDI)
1513       Вызывает UE_LOGFMT(LogPCG, Verbose, "No data interface associated with pin '{Label}', expected if the pin opted out of creating one.", OutputPinProperties.Label)
1514       Переходит к следующей итерации — continue;
1517     Объявляет — const int Index = InOutComputeGraph->DataInterfaces.Find(*FoundDI);
1518     Если (Index == INDEX_NONE)
1520       Вызывает ensure(false)
1521       Переходит к следующей итерации — continue;
1524     Вызывает OutputDataInterfaces.Emplace(Index, /*Prefix=*/OutputPinProperties.Label, /*PinLabel=*/OutputPinProperties.Label)
1525     Вызывает CreateDataResolverDataInterface(OutputDataInterfaces, OutputPinProperties.Label, /*bIsInput=*/false)
1530   Объявляет — UPCGCustomKernelDataInterface* KernelDI = InOutContext.NewObject_AnyThread<UPCGCustomKernelDataInterface>(InOutComputeGraph);
1531   Вызывает KernelDI->SetSettings(Settings)
1532   Записывает в KernelDI->Kernel значение KernelWithBindings.Kernel
1534   Объявляет — const int32 KernelDIIndex = InOutComputeGraph->DataInterfaces.Num();
1535   Вызывает InOutComputeGraph->DataInterfaces.Add(KernelDI)
1538   Вызывает InputDataInterfaces.Emplace(KernelDIIndex, /*Prefix=*/NAME_None, /*PinLabel=*/NAME_None)
1543   Объявляет — TArray<TObjectPtr<UComputeDataInterface>> AdditionalInputDIs, AdditionalOutputDIs;
1544   Вызывает KernelWithBindings.Kernel->CreateAdditionalInputDataInterfaces(InOutContext, InOutComputeGraph, AdditionalInputDIs)
1545   Вызывает KernelWithBindings.Kernel->CreateKernelParamsDataInterface(InOutContext, InOutComputeGraph, AdditionalInputDIs)
1546   Вызывает KernelWithBindings.Kernel->CreateAdditionalOutputDataInterfaces(InOutContext, InOutComputeGraph, AdditionalOutputDIs)
1548   Объявляет — auto AddAdditionalDataInterface = [InOutComputeGraph](TObjectPtr<UComputeDataInterface> DataInterface) -> int32 { if (ensure(DataInterface)) { const int32 DataInterfaceIndex = InOutComputeGraph->DataInterfaces.Num(); InOutComputeGraph->DataInterfaces.Add(DataInterface); return DataInterfaceIndex; } return static_cast<int32>(INDEX_NONE); };
1561   Перебор — for (TObjectPtr<UComputeDataInterface> DataInterface : AdditionalInputDIs)
1564     Объявляет — const int32 DataInterfaceIndex = AddAdditionalDataInterface(DataInterface);
1566     Если (DataInterfaceIndex != INDEX_NONE)
1568       Вызывает InputDataInterfaces.Emplace(DataInterfaceIndex, /*Prefix=*/NAME_None, /*PinLabel=*/NAME_None)
1572   Перебор — for (TObjectPtr<UComputeDataInterface> DataInterface : AdditionalOutputDIs)
1575     Объявляет — const int32 DataInterfaceIndex = AddAdditionalDataInterface(DataInterface);
1577     Если (DataInterfaceIndex != INDEX_NONE)
1579       Вызывает OutputDataInterfaces.Emplace(DataInterfaceIndex, /*Prefix=*/NAME_None, /*PinLabel=*/NAME_None)
1585   Если (Settings->bPrintShaderDebugValues)
1587     Объявляет — UPCGDebugDataInterface* DebugDI = InOutContext.NewObject_AnyThread<UPCGDebugDataInterface>(InOutComputeGraph);
1588     Вызывает DebugDI->SetDebugBufferSize(Settings->DebugBufferSize)
1589     Вызывает DebugDI->SetProducerSettings(Settings)
1590     Вызывает DebugDI->SetProducerKernel(KernelWithBindings.Kernel)
1592     Объявляет — const int32 DebugDIIndex = InOutComputeGraph->DataInterfaces.Num();
1593     Вызывает InOutComputeGraph->DataInterfaces.Add(DebugDI)
1596     Вызывает OutputDataInterfaces.Emplace(DebugDIIndex, /*Prefix=*/NAME_None, /*PinLabel=*/NAME_None)
1599   Обновляет InOutComputeGraph->bLogDataDescriptions операцией |= с Settings->bDumpDataDescriptions
1600   Обновляет InOutComputeGraph->bBreakDebugger операцией |= с Settings->bBreakDebugger
1603   Вызывает InOutComputeGraph->DataInterfaceToBinding.SetNumZeroed(InOutComputeGraph->DataInterfaces.Num())
1605   Вызывает InOutComputeGraph->KernelToNode.Add(Node)
1607   Объявляет — auto SetupAllInputBindings = [&KernelWithBindings, InOutComputeGraph, &DataInterfaceToInputs](const FDataInterfaceInfo& InDataInterfaceInfo) { const UComputeDataInterface* DataInterface = InOutComputeGraph->DataInterfaces[InDataInterfaceInfo.Index]; check(DataInterface); TArray<FShaderFunctionDefinition>* FunctionsFromCache = DataInterfaceToInputs.Find(DataInterface); TArray<FShaderFunctionDefinition> RetrievedFunctions; // Used as local storage if we need to retrieve the functions here. if (!FunctionsFromCache) { RetrievedFunctions.Reserve(128); DataInterface->GetSupportedInputs(RetrievedFunctions); } TArray<FShaderFunctionDefinition>& Functions = FunctionsFromCache ? *FunctionsFromCache : RetrievedFunctions; for (int FuncIndex = 0; FuncIndex < Functions.Num(); ++FuncIndex) { FInterfaceBinding& Binding = KernelWithBindings.InputDataBindings.Emplace_GetRef(); Binding.DataInterface = DataInterface; Binding.Prefix = InDataInterfaceInfo.Prefix; Binding.PinLabel = InDataInterfaceInfo.PinLabel; Binding.BindingFunctionName = Functions[FuncIndex].Name; Binding.DataInterfaceBindingIndex = FuncIndex; } if (!FunctionsFromCache) { // Augment the DI function cache with any additional data interfaces created for the current task. DataInterfaceToInputs.Add(DataInterface, MoveTemp(RetrievedFunctions)); } };
1639   Объявляет — auto SetupAllOutputBindings = [&KernelWithBindings, InOutComputeGraph, &DataInterfaceToOutputs](const FDataInterfaceInfo& InDataInterfaceInfo) { const UComputeDataInterface* DataInterface = InOutComputeGraph->DataInterfaces[InDataInterfaceInfo.Index]; check(DataInterface); TArray<FShaderFunctionDefinition>* FunctionsFromCache = DataInterfaceToOutputs.Find(DataInterface); TArray<FShaderFunctionDefinition> RetrievedFunctions; // Used as local storage if we need to retrieve the functions here. if (!FunctionsFromCache) { RetrievedFunctions.Reserve(128); DataInterface->GetSupportedOutputs(RetrievedFunctions); } TArray<FShaderFunctionDefinition>& Functions = FunctionsFromCache ? *FunctionsFromCache : RetrievedFunctions; for (int FuncIndex = 0; FuncIndex < Functions.Num(); ++FuncIndex) { FInterfaceBinding& Binding = KernelWithBindings.OutputDataBindings.Emplace_GetRef(); Binding.DataInterface = DataInterface; Binding.Prefix = InDataInterfaceInfo.Prefix; Binding.PinLabel = InDataInterfaceInfo.PinLabel; Binding.BindingFunctionName = Functions[FuncIndex].Name; Binding.DataInterfaceBindingIndex = FuncIndex; } if (!FunctionsFromCache) { // Augment the DI function cache with any additional data interfaces created for the current task. DataInterfaceToOutputs.Add(DataInterface, MoveTemp(RetrievedFunctions)); } };
1672   Перебор — for (const FDataInterfaceInfo& DataInterfaceInfo : InputDataInterfaces)
1674     Вызывает SetupAllInputBindings(DataInterfaceInfo)
1677   Перебор — for (const FDataInterfaceInfo& DataInterfaceInfo : OutputDataInterfaces)
1679     Вызывает SetupAllOutputBindings(DataInterfaceInfo)
1683   Объявляет — UPCGComputeKernelSource* KernelSource = InOutContext.NewObject_AnyThread<UPCGComputeKernelSource>(KernelWithBindings.Kernel);
1684   Записывает в KernelWithBindings.Kernel->KernelSource значение KernelSource
1687   Записывает в KernelSource->EntryPoint значение KernelWithBindings.Kernel->GetEntryPoint()
1688   Записывает в KernelSource->GroupSize значение FIntVector(PCGComputeConstants::THREAD_GROUP_SIZE, 1, 1)
1691   Объявляет — FString Source = TEXT("#include \"/Engine/Private/ComputeShaderUtils.ush\"\n\n");
1694   Перебор — for (const FPCGSettingsOverridableParam& OverridableParam : Settings->OverridableParams())
1696     Если (OverridableParam.bSupportsGPU)
1698       Объявляет — const FPCGKernelOverridableParamTypeInfo& TypeInfo = FPCGKernelOverridableParamTypeInfo::Get(OverridableParam.UnderlyingType);
1699       Объявляет — const FString ParamLabel = OverridableParam.Label.ToString();
1701       Если (!OverridableParam.bRequiresGPUReadback && Settings->IsPropertyOverriddenByPin(OverridableParam.PropertiesNames))
1703         Обновляет Source операцией += с FString::Format(TEXT( "{1} {0}_GetOverridableValue()\n" "{\n" "	return {0}_GetFirstAttributeAs{2}();\n" "}\n" "\n"), { ParamLabel, TypeInfo.HLSLType, TypeInfo.AccessorSuffix })
1710       Иначе
1712         Обновляет Source операцией += с FString::Format(TEXT( "{1} {0}_GetOverridableValue()\n" "{\n" "	return Get{0}Internal();\n" "}\n" "\n"), { ParamLabel, TypeInfo.HLSLType })
1722   Обновляет Source операцией += с KernelWithBindings.Kernel->GetCookedSource(InOutContext)
1723   Вызывает KernelSource->SetSource(MoveTemp(Source))
1724   Вызывает KernelWithBindings.Kernel->GatherAdditionalSources(KernelSource->AdditionalSources)
1726   Если (Settings->bDumpCookedHLSL)
1728     Вызывает UE_LOGF(LogPCG, Log, "Cooked HLSL (%ls - %ls):\n%ls\n", *Settings->GetName(), *KernelWithBindings.Kernel->GetName(), *KernelSource->GetSource())
1731   Ветка препроцессора — #if PCG_KERNEL_LOGGING_ENABLED
1732     Если (PCGGraphCompilerGPU::CVarEnableDebugging.GetValueOnAnyThread())
1734       Вызывает UE_LOGF(LogPCG, Display, "\n### STATIC METADATA ATTRIBUTE TABLE ###")
1735       Вызывает InOutComputeGraph->StaticAttributeTable.DebugLog()
1740   Перебор — for (FInterfaceBinding& Binding : KernelWithBindings.InputDataBindings)
1742     Объявляет — TArray<FShaderFunctionDefinition>& Functions = DataInterfaceToInputs.FindChecked(Binding.DataInterface);
1743     Вызывает check(Functions.IsValidIndex(Binding.DataInterfaceBindingIndex))
1745     Объявляет — FShaderFunctionDefinition FuncDef = Functions[Binding.DataInterfaceBindingIndex];
1746     Перебор — for (FShaderParamTypeDefinition& ParamType : FuncDef.ParamTypes)
1749       Вызывает ParamType.ResetTypeDeclaration()
1752     Вызывает KernelSource->ExternalInputs.Emplace(FuncDef)
1755   Перебор — for (FInterfaceBinding& Binding : KernelWithBindings.OutputDataBindings)
1757     Объявляет — TArray<FShaderFunctionDefinition>& Functions = DataInterfaceToOutputs.FindChecked(Binding.DataInterface);
1758     Вызывает check(Functions.IsValidIndex(Binding.DataInterfaceBindingIndex))
1760     Объявляет — FShaderFunctionDefinition FuncDef = Functions[Binding.DataInterfaceBindingIndex];
1761     Перебор — for (FShaderParamTypeDefinition& ParamType : FuncDef.ParamTypes)
1764       Вызывает ParamType.ResetTypeDeclaration()
1767     Вызывает KernelSource->ExternalOutputs.Emplace(FuncDef)
1771   Объявляет — auto AddAllEdgesForKernel = [&KernelWithBindings, InOutComputeGraph, &OriginalToVirtualInputPin, &DataInterfaceToInputs, &DataInterfaceToOutputs](int32 InKernelIndex, bool bInEdgesAreInputs) { TRACE_CPUPROFILER_EVENT_SCOPE(AddAllEdgesForKernel); TArray<FInterfaceBinding>& Bindings = bInEdgesAreInputs ? KernelWithBindings.InputDataBindings : KernelWithBindings.OutputDataBindings; InOutComputeGraph->GraphEdges.Reserve(InOutComputeGraph->GraphEdges.Num() + Bindings.Num()); // Add all graph edges for bindings, which means include all functions that the data interfaces expose. for (int KernelBindingIndex = 0; KernelBindingIndex < Bindings.Num(); ++KernelBindingIndex) { FInterfaceBinding& Binding = Bindings[KernelBindingIndex]; // Edge in compute graph is more correlated with a binding (it more describes a kernel input or output rather than a connection // between two kernels) so we use "binding" terminology. const int32 GraphBindingIndex = InOutComputeGraph->GraphEdges.Num(); FComputeGraphEdge& Edge = InOutComputeGraph->GraphEdges.AddDefaulted_GetRef(); Edge.KernelIndex = InKernelIndex; Edge.KernelBindingIndex = KernelBindingIndex; Edge.DataInterfaceIndex = InOutComputeGraph->DataInterfaces.IndexOfByPredicate([&Binding](const UComputeDataInterface* In) { return Binding.DataInterface == In; }); check(Edge.DataInterfaceIndex != INDEX_NONE); Edge.DataInterfaceBindingIndex = Binding.DataInterfaceBindingIndex; Edge.bKernelInput = bInEdgesAreInputs; UComputeDataInterface* DataInterface = InOutComputeGraph->DataInterfaces[Edge.DataInterfaceIndex]; check(DataInterface); if (Binding.Prefix != NAME_None) { TArray<FShaderFunctionDefinition>& DataInterfaceFunctions = bInEdgesAreInputs ? DataInterfaceToInputs.FindChecked(DataInterface) : DataInterfaceToOutputs.FindChecked(DataInterface); // Strip the "_PCG_SRV" / "_PCG_UAV" suffix from the function name so the user-facing wrap name is direction-agnostic (e.g. In_Load / Out_Load, regardless of which underlying body is bound). // The full suffixed name is still used by the shim to resolve the underlying body in the .ush. FString PublicFuncName = DataInterfaceFunctions[Edge.DataInterfaceBindingIndex].Name; PCGComputeHelpers::StripSRVUAVSuffix(PublicFuncName); Edge.BindingFunctionNameOverride = FString::Format( TEXT("{0}_{1}"), { PCGComputeHelpers::SanitizePinLabelForHLSL(Binding.Prefix), PublicFuncName } ); } if (Binding.PinLabel != NAME_None) { // A binding corresponds to a single API within a data interface, like GetNumData() for example. There are multiple bindings // per PCG graph edge and we only need to create our mappings for the first binding. if (Edge.DataInterfaceBindingIndex == 0) { const FPCGKernelPin KernelPin(InKernelIndex, Binding.PinLabel, bInEdgesAreInputs); InOutComputeGraph->KernelBindingToPinLabel.Add(GraphBindingIndex, Binding.PinLabel); if (!InOutComputeGraph->KernelPinToFirstBinding.Contains(KernelPin)) { InOutComputeGraph->KernelPinToFirstBinding.Add(KernelPin, GraphBindingIndex); } if (const FName* VirtualPin = bInEdgesAreInputs ? OriginalToVirtualInputPin.Find(Binding.PinLabel) : nullptr) { InOutComputeGraph->CPUDataBindingToVirtualPinLabel.Add(GraphBindingIndex, *VirtualPin); } UPCGComputeDataInterface* PCGDataInterface = Cast<UPCGComputeDataInterface>(DataInterface); if (PCGDataInterface && PCGDataInterface->GetGraphBindingIndex() == INDEX_NONE) { PCGDataInterface->SetGraphBindingIndex(GraphBindingIndex); } } } } };
1842   Вызывает AddAllEdgesForKernel(KernelIndex, /*bInEdgesAreInputs=*/true)
1843   Вызывает AddAllEdgesForKernel(KernelIndex, /*bInEdgesAreInputs=*/false)
1846 Вызывает ensureMsgf(RemainingTasks.IsEmpty(), TEXT("PCG GPU graph compiler did not consume all tasks, %d/%d remaining."), RemainingTasks.Num(), InCollapsedTasks.Num())
1850 Цикл — for (int32 DownstreamEdgeIndex = 0; DownstreamEdgeIndex < InOutComputeGraph->GraphEdges.Num(); ++DownstreamEdgeIndex)
1852   Объявляет — const FComputeGraphEdge& DownstreamEdge = InOutComputeGraph->GraphEdges[DownstreamEdgeIndex];
1853   Объявляет — const bool bFirstEdgeOfDI = DownstreamEdge.DataInterfaceBindingIndex == 0;
1856   Если (DownstreamEdge.bKernelInput && bFirstEdgeOfDI)
1859     Цикл — for (int32 UpstreamEdgeIndex = 0; UpstreamEdgeIndex < InOutComputeGraph->GraphEdges.Num(); ++UpstreamEdgeIndex)
1861       Объявляет — const FComputeGraphEdge& UpstreamEdge = InOutComputeGraph->GraphEdges[UpstreamEdgeIndex];
1862       Объявляет — const bool bFirstEdgeOfUpstreamDI = UpstreamEdge.DataInterfaceBindingIndex == 0;
1864       Если (bFirstEdgeOfUpstreamDI && UpstreamEdge.KernelIndex != DownstreamEdge.KernelIndex && UpstreamEdge.DataInterfaceIndex == DownstreamEdge.DataInterfaceIndex && !UpstreamEdge.bKernelInput)
1866         Ветка препроцессора — #if PCG_DATA_DESCRIPTION_LOGGING
1867           Вызывает UE_LOGF(LogPCG, Warning, "Connecting edge %d %ls (KBD: %d) to edge %d %ls (KBD: %d)", DownstreamEdge.KernelIndex, *DownstreamEdge.BindingFunctionNameOverride, DownstreamEdgeIndex, UpstreamEdge.KernelIndex, *UpstreamEdge.BindingFunctionNameOverride, UpstreamEdge.KernelBindingIndex)
1875           Вызывает UE_LOGF(LogPCG, Warning, "\tUpstream is kernel %d, DI '%ls', edge index %d ('%ls')", UpstreamEdge.KernelIndex, *InOutComputeGraph->DataInterfaces[UpstreamEdge.DataInterfaceIndex]->GetName(), UpstreamEdgeIndex, *InOutComputeGraph->GraphEdges[UpstreamEdge.KernelBindingIndex].BindingFunctionNameOverride)
1880           Вызывает UE_LOGF(LogPCG, Warning, "\tDownstream is kernel %d, DI '%ls', edge index %d ('%ls')", DownstreamEdge.KernelIndex, *InOutComputeGraph->DataInterfaces[DownstreamEdge.DataInterfaceIndex]->GetName(), DownstreamEdgeIndex, *InOutComputeGraph->GraphEdges[DownstreamEdge.KernelBindingIndex].BindingFunctionNameOverride)
1887         Вызывает InOutComputeGraph->DownstreamToUpstreamBinding.Add(DownstreamEdgeIndex, UpstreamEdgeIndex)
```

<a id="sym-568208"></a>

## FPCGGraphCompilerGPU::CompileComputeGraph::__anone25bf2571302

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 1396 · function

```
FPCGGraphCompilerGPU::CompileComputeGraph::__anone25bf2571302(const auto& PinProperties)
```

Лямбда AST · строки 1396–1409

```
1395 Захват лямбды — [Kernel=KernelWithBindings.Kernel, InOutComputeGraph]
1397 Перебор — for (const FPCGPinProperties& PinProps : PinProperties)
1399   Объявляет — TArray<FString> DataLabels;
1400   Вызывает Kernel->GetDataLabels(PinProps.Label, DataLabels)
1402   Если (!DataLabels.IsEmpty())
1404     Объявляет — FPCGPinDataLabels& PinDataLabels = InOutComputeGraph->StaticDataLabelsTable.FindOrAdd(Kernel->GetKernelIndex());
1405     Объявляет — FPCGDataLabels& Labels = PinDataLabels.PinToDataLabels.Add(PinProps.Label);
1406     Записывает в Labels.Labels значение MoveTemp(DataLabels)
```

<a id="sym-568209"></a>

## FPCGGraphCompilerGPU::CompileComputeGraph::FDataInterfaceInfo::FDataInterfaceInfo

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 1420 · function

```
FPCGGraphCompilerGPU::CompileComputeGraph::FDataInterfaceInfo::FDataInterfaceInfo(int InIndex,FName InPrefix,FName InPinLabel)
```

AST · строки 1420–1424

```
1421 Инициализирует — : Index(InIndex) , Prefix(InPrefix) , PinLabel(InPinLabel)
1424 Пустое тело функции.
```

<a id="sym-568210"></a>

## FPCGGraphCompilerGPU::CompileComputeGraph::__anone25bf2571402

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 1439 · function

```
FPCGGraphCompilerGPU::CompileComputeGraph::__anone25bf2571402(TArray<FDataInterfaceInfo>& InOutDataInterfaces, FName PinLabel, bool bIsInput)
```

Лямбда AST · строки 1439–1454

```
1438 Захват лямбды — [&InOutContext, Kernel = KernelWithBindings.Kernel, InOutComputeGraph]
1441 Объявляет — const FPCGPinDataLabels* PinDataLabels = InOutComputeGraph->GetStaticDataLabelsTable().Find(Kernel->GetKernelIndex());
1442 Объявляет — const FPCGDataLabels* DataLabels = PinDataLabels ? PinDataLabels->PinToDataLabels.Find(PinLabel) : nullptr;
1444 Если (DataLabels && !DataLabels->Labels.IsEmpty())
1446   Объявляет — UPCGDataLabelResolverDataInterface* Resolver = InOutContext.NewObject_AnyThread<UPCGDataLabelResolverDataInterface>(InOutComputeGraph);
1447   Записывает в Resolver->Kernel значение Kernel
1448   Записывает в Resolver->PinLabel значение PinLabel
1449   Записывает в Resolver->bIsInput значение bIsInput
1451   Объявляет — const int ResolverIndex = InOutComputeGraph->DataInterfaces.Add(Resolver);
1452   Вызывает InOutDataInterfaces.Emplace(ResolverIndex, FName(*PCGComputeHelpers::GetDataLabelResolverName(PinLabel)), /*PinLabel=*/NAME_None)
```

<a id="sym-568211"></a>

## FPCGGraphCompilerGPU::CompileComputeGraph::__anone25bf2571502

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 1549 · function

```
int32 FPCGGraphCompilerGPU::CompileComputeGraph::__anone25bf2571502(TObjectPtr<UComputeDataInterface> DataInterface)
```

Лямбда AST · строки 1549–1559

```
1548 Захват лямбды — [InOutComputeGraph]
1550 Если (ensure(DataInterface))
1552   Объявляет — const int32 DataInterfaceIndex = InOutComputeGraph->DataInterfaces.Num();
1553   Вызывает InOutComputeGraph->DataInterfaces.Add(DataInterface)
1555   Возвращает DataInterfaceIndex
1558 Возвращает static_cast<int32>(INDEX_NONE)
```

<a id="sym-568212"></a>

## FPCGGraphCompilerGPU::CompileComputeGraph::__anone25bf2571602

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 1608 · function

```
FPCGGraphCompilerGPU::CompileComputeGraph::__anone25bf2571602(const FDataInterfaceInfo& InDataInterfaceInfo)
```

Лямбда AST · строки 1608–1637

```
1607 Захват лямбды — [&KernelWithBindings, InOutComputeGraph, &DataInterfaceToInputs]
1609 Объявляет — const UComputeDataInterface* DataInterface = InOutComputeGraph->DataInterfaces[InDataInterfaceInfo.Index];
1610 Вызывает check(DataInterface)
1612 Объявляет — TArray<FShaderFunctionDefinition>* FunctionsFromCache = DataInterfaceToInputs.Find(DataInterface);
1613 Объявляет — TArray<FShaderFunctionDefinition> RetrievedFunctions;
1614 Если (!FunctionsFromCache)
1616   Вызывает RetrievedFunctions.Reserve(128)
1617   Вызывает DataInterface->GetSupportedInputs(RetrievedFunctions)
1620 Объявляет — TArray<FShaderFunctionDefinition>& Functions = FunctionsFromCache ? *FunctionsFromCache : RetrievedFunctions;
1622 Цикл — for (int FuncIndex = 0; FuncIndex < Functions.Num(); ++FuncIndex)
1624   Объявляет — FInterfaceBinding& Binding = KernelWithBindings.InputDataBindings.Emplace_GetRef();
1625   Записывает в Binding.DataInterface значение DataInterface
1626   Записывает в Binding.Prefix значение InDataInterfaceInfo.Prefix
1627   Записывает в Binding.PinLabel значение InDataInterfaceInfo.PinLabel
1628   Записывает в Binding.BindingFunctionName значение Functions[FuncIndex].Name
1629   Записывает в Binding.DataInterfaceBindingIndex значение FuncIndex
1632 Если (!FunctionsFromCache)
1635   Вызывает DataInterfaceToInputs.Add(DataInterface, MoveTemp(RetrievedFunctions))
```

<a id="sym-568213"></a>

## FPCGGraphCompilerGPU::CompileComputeGraph::__anone25bf2571702

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 1640 · function

```
FPCGGraphCompilerGPU::CompileComputeGraph::__anone25bf2571702(const FDataInterfaceInfo& InDataInterfaceInfo)
```

Лямбда AST · строки 1640–1669

```
1639 Захват лямбды — [&KernelWithBindings, InOutComputeGraph, &DataInterfaceToOutputs]
1641 Объявляет — const UComputeDataInterface* DataInterface = InOutComputeGraph->DataInterfaces[InDataInterfaceInfo.Index];
1642 Вызывает check(DataInterface)
1644 Объявляет — TArray<FShaderFunctionDefinition>* FunctionsFromCache = DataInterfaceToOutputs.Find(DataInterface);
1645 Объявляет — TArray<FShaderFunctionDefinition> RetrievedFunctions;
1646 Если (!FunctionsFromCache)
1648   Вызывает RetrievedFunctions.Reserve(128)
1649   Вызывает DataInterface->GetSupportedOutputs(RetrievedFunctions)
1652 Объявляет — TArray<FShaderFunctionDefinition>& Functions = FunctionsFromCache ? *FunctionsFromCache : RetrievedFunctions;
1654 Цикл — for (int FuncIndex = 0; FuncIndex < Functions.Num(); ++FuncIndex)
1656   Объявляет — FInterfaceBinding& Binding = KernelWithBindings.OutputDataBindings.Emplace_GetRef();
1657   Записывает в Binding.DataInterface значение DataInterface
1658   Записывает в Binding.Prefix значение InDataInterfaceInfo.Prefix
1659   Записывает в Binding.PinLabel значение InDataInterfaceInfo.PinLabel
1660   Записывает в Binding.BindingFunctionName значение Functions[FuncIndex].Name
1661   Записывает в Binding.DataInterfaceBindingIndex значение FuncIndex
1664 Если (!FunctionsFromCache)
1667   Вызывает DataInterfaceToOutputs.Add(DataInterface, MoveTemp(RetrievedFunctions))
```

<a id="sym-568214"></a>

## FPCGGraphCompilerGPU::CompileComputeGraph::__anone25bf2571802

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 1772 · function

```
FPCGGraphCompilerGPU::CompileComputeGraph::__anone25bf2571802(int32 InKernelIndex, bool bInEdgesAreInputs)
```

Лямбда AST · строки 1772–1840

```
1771 Захват лямбды — [&KernelWithBindings, InOutComputeGraph, &OriginalToVirtualInputPin, &DataInterfaceToInputs, &DataInterfaceToOutputs]
1773 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddAllEdgesForKernel)
1774 Объявляет — TArray<FInterfaceBinding>& Bindings = bInEdgesAreInputs ? KernelWithBindings.InputDataBindings : KernelWithBindings.OutputDataBindings;
1775 Вызывает InOutComputeGraph->GraphEdges.Reserve(InOutComputeGraph->GraphEdges.Num() + Bindings.Num())
1778 Цикл — for (int KernelBindingIndex = 0; KernelBindingIndex < Bindings.Num(); ++KernelBindingIndex)
1780   Объявляет — FInterfaceBinding& Binding = Bindings[KernelBindingIndex];
1784   Объявляет — const int32 GraphBindingIndex = InOutComputeGraph->GraphEdges.Num();
1785   Объявляет — FComputeGraphEdge& Edge = InOutComputeGraph->GraphEdges.AddDefaulted_GetRef();
1787   Записывает в Edge.KernelIndex значение InKernelIndex
1788   Записывает в Edge.KernelBindingIndex значение KernelBindingIndex
1789   Записывает в Edge.DataInterfaceIndex значение InOutComputeGraph->DataInterfaces.IndexOfByPredicate([&Binding](const UComputeDataInterface* In) { return Binding.DataInterface == In; })
1790   Вызывает check(Edge.DataInterfaceIndex != INDEX_NONE)
1791   Записывает в Edge.DataInterfaceBindingIndex значение Binding.DataInterfaceBindingIndex
1792   Записывает в Edge.bKernelInput значение bInEdgesAreInputs
1794   Объявляет — UComputeDataInterface* DataInterface = InOutComputeGraph->DataInterfaces[Edge.DataInterfaceIndex];
1795   Вызывает check(DataInterface)
1797   Если (Binding.Prefix != NAME_None)
1799     Объявляет — TArray<FShaderFunctionDefinition>& DataInterfaceFunctions = bInEdgesAreInputs ? DataInterfaceToInputs.FindChecked(DataInterface) : DataInterfaceToOutputs.FindChecked(DataInterface);
1803     Объявляет — FString PublicFuncName = DataInterfaceFunctions[Edge.DataInterfaceBindingIndex].Name;
1804     Вызывает PCGComputeHelpers::StripSRVUAVSuffix(PublicFuncName)
1806     Записывает в Edge.BindingFunctionNameOverride значение FString::Format( TEXT("{0}_{1}"), { PCGComputeHelpers::SanitizePinLabelForHLSL(Binding.Prefix), PublicFuncName } )
1812   Если (Binding.PinLabel != NAME_None)
1816     Если (Edge.DataInterfaceBindingIndex == 0)
1818       Объявляет — const FPCGKernelPin KernelPin(InKernelIndex, Binding.PinLabel, bInEdgesAreInputs);
1820       Вызывает InOutComputeGraph->KernelBindingToPinLabel.Add(GraphBindingIndex, Binding.PinLabel)
1822       Если (!InOutComputeGraph->KernelPinToFirstBinding.Contains(KernelPin))
1824         Вызывает InOutComputeGraph->KernelPinToFirstBinding.Add(KernelPin, GraphBindingIndex)
1827       Если (const FName* VirtualPin = bInEdgesAreInputs ? OriginalToVirtualInputPin.Find(Binding.PinLabel) : nullptr)
1829         Вызывает InOutComputeGraph->CPUDataBindingToVirtualPinLabel.Add(GraphBindingIndex, *VirtualPin)
1832       Объявляет — UPCGComputeDataInterface* PCGDataInterface = Cast<UPCGComputeDataInterface>(DataInterface);
1833       Если (PCGDataInterface && PCGDataInterface->GetGraphBindingIndex() == INDEX_NONE)
1835         Вызывает PCGDataInterface->SetGraphBindingIndex(GraphBindingIndex)
```

<a id="sym-568215"></a>

## FPCGGraphCompilerGPU::CompileComputeGraph::__anone25bf2571802::__anone25bf2571902

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 1789 · function

```
FPCGGraphCompilerGPU::CompileComputeGraph::__anone25bf2571802::__anone25bf2571902(const UComputeDataInterface* In)
```

Лямбда AST · строки 1789–1789

```
1789 Захват лямбды — [&Binding]
1789 Возвращает Binding.DataInterface == In
```

<a id="sym-568216"></a>

## FPCGGraphCompilerGPU::CreateGPUNodes

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 1894 · function

```
void FPCGGraphCompilerGPU::CreateGPUNodes(FPCGGraphCompiler & InOutCompiler,UPCGGraph * InGraph,uint32 InGridSize,TArray<FPCGGraphTask> & InOutCompiledTasks)
```

AST · строки 1894–2036

```
1896 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphCompilerGPU::CreateGPUNodes)
1898 Если (!InGraph)
1900   Вызывает ensure(false)
1901   Завершает вызов без значения
1904 Объявляет — FPCGGPUCompilationContext Context(InOutCompiler);
1906 Объявляет — TSet<FPCGTaskId> GPUCompatibleTaskIds;
1907 Вызывает GPUCompatibleTaskIds.Reserve(InOutCompiledTasks.Num())
1908 Цикл — for (FPCGTaskId TaskId = 0; TaskId < InOutCompiledTasks.Num(); ++TaskId)
1910   Объявляет — const UPCGNode* Node = InOutCompiledTasks[TaskId].Node;
1911   Объявляет — const UPCGSettings* Settings = Node ? Node->GetSettings() : nullptr;
1912   Если (Settings && Settings->ShouldExecuteOnGPU() && Settings->bEnabled)
1914     Вызывает GPUCompatibleTaskIds.Add(TaskId)
1918 Если (GPUCompatibleTaskIds.IsEmpty())
1921   Завершает вызов без значения
1926 Вызывает CreateGatherTasksAtGPUInputs(InGraph, GPUCompatibleTaskIds, InOutCompiledTasks)
1928 Объявляет — TMap<FPCGTaskId, UPCGComputeKernel*> TaskIdToKernel;
1931 Вызывает ExpandGPUNodeKernelsToTasks(Context, GPUCompatibleTaskIds, InOutCompiledTasks, TaskIdToKernel)
1933 Объявляет — FTaskToSuccessors TaskSuccessors;
1934 Вызывает TaskSuccessors.Reserve(InOutCompiledTasks.Num())
1935 Цикл — for (FPCGTaskId TaskId = 0; TaskId < InOutCompiledTasks.Num(); ++TaskId)
1937   Цикл — for (int InputIndex = 0; InputIndex < InOutCompiledTasks[TaskId].Inputs.Num(); ++InputIndex)
1941     Вызывает TaskSuccessors.FindOrAdd(InOutCompiledTasks[TaskId].Inputs[InputIndex].TaskId).AddUnique(TaskId)
1945 Объявляет — TArray<TSet<FPCGTaskId>> NodeSubsetsToConvertToCFGraph;
1946 Вызывает CollectGPUNodeSubsets(InOutCompiledTasks, TaskSuccessors, GPUCompatibleTaskIds, TaskIdToKernel, NodeSubsetsToConvertToCFGraph)
1948 Объявляет — const uint32 NumComputeGraphs = NodeSubsetsToConvertToCFGraph.Num();
1953 Объявляет — TArray<FOriginalToVirtualPin> OriginalToVirtualPin;
1954 Вызывает OriginalToVirtualPin.SetNum(NumComputeGraphs)
1957 Цикл — for (uint32 ComputeGraphIndex = 0; ComputeGraphIndex < NumComputeGraphs; ++ComputeGraphIndex)
1959   Вызывает SetupVirtualPins(NodeSubsetsToConvertToCFGraph[ComputeGraphIndex], InOutCompiledTasks, TaskSuccessors, TaskIdToKernel, OriginalToVirtualPin[ComputeGraphIndex])
1962 Объявляет — TArray<FPCGTaskId> ComputeElementTasks;
1965 Цикл — for (uint32 ComputeGraphIndex = 0; ComputeGraphIndex < NumComputeGraphs; ++ComputeGraphIndex)
1967   Объявляет — TSet<FPCGTaskId>& NodeSubsetToConvertToCFGraph = NodeSubsetsToConvertToCFGraph[ComputeGraphIndex];
1969   Если (NodeSubsetToConvertToCFGraph.IsEmpty())
1971     Вызывает ensure(false)
1972     Переходит к следующей итерации — continue;
1976   Объявляет — const FPCGTaskId ComputeGraphTaskId = InOutCompiledTasks.Num();
1977   Вызывает ComputeElementTasks.Add(ComputeGraphTaskId)
1978   Объявляет — FPCGGraphTask& ComputeGraphTask = InOutCompiledTasks.Emplace_GetRef();
1979   Записывает в ComputeGraphTask.NodeId значение ComputeGraphTaskId
1982   Если (auto It = NodeSubsetToConvertToCFGraph.CreateConstIterator(); It)
1984     Объявляет — FPCGTaskId GPUTaskId = *It;
1985     Записывает в ComputeGraphTask.ParentId значение InOutCompiledTasks[GPUTaskId].ParentId
1986     Записывает в ComputeGraphTask.StackIndex значение InOutCompiledTasks[GPUTaskId].StackIndex
1990   Вызывает WireComputeGraphTask( ComputeGraphTaskId, NodeSubsetToConvertToCFGraph, InOutCompiledTasks, TaskSuccessors, OriginalToVirtualPin[ComputeGraphIndex])
1998   Вызывает BuildComputeGraphTask( Context, ComputeGraphTaskId, InGraph, InGridSize, ComputeGraphIndex, NodeSubsetToConvertToCFGraph, ComputeElementTasks, TaskSuccessors, InOutCompiledTasks, OriginalToVirtualPin[ComputeGraphIndex], TaskIdToKernel)
2013 Объявляет — PCG::TUniqueScopeLock WriteLock(InOutCompiler.GetCache().GraphToTaskMapLock);
2014 Объявляет — TMap<uint32, TArray<TObjectPtr<UPCGComputeGraph>>>& GridSizeToComputeGraphs = InOutCompiler.GetCache().TopGraphToComputeGraphMap.FindOrAdd(InGraph);
2015 Объявляет — TArray<TObjectPtr<UPCGComputeGraph>>& ComputeGraphs = GridSizeToComputeGraphs.FindOrAdd(InGridSize);
2019 Записывает в ComputeGraphs значение MoveTemp(Context.GetCompiledComputeGraphs())
2020 Вызывает ensure(ComputeGraphs.Num() == NumComputeGraphs)
2024 Вызывает FPCGGraphCompiler::CullTasks(InOutCompiledTasks, /*bAddPassthroughWires=*/false, [&NodeSubsetsToConvertToCFGraph](const FPCGGraphTask& InTask) { for (TSet<FPCGTaskId>& NodeSubsetToConvertToCFGraph : NodeSubsetsToConvertToCFGraph) { if (NodeSubsetToConvertToCFGraph.Contains(InTask.NodeId)) { return true; } } return false; })
```

<a id="sym-568217"></a>

## FPCGGraphCompilerGPU::CreateGPUNodes::__anone25bf2571a02

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.cpp, строка 2025 · function

```
FPCGGraphCompilerGPU::CreateGPUNodes::__anone25bf2571a02(const FPCGGraphTask& InTask)
```

Лямбда AST · строки 2025–2035

```
2024 Захват лямбды — [&NodeSubsetsToConvertToCFGraph]
2026 Перебор — for (TSet<FPCGTaskId>& NodeSubsetToConvertToCFGraph : NodeSubsetsToConvertToCFGraph)
2028   Если (NodeSubsetToConvertToCFGraph.Contains(InTask.NodeId))
2030     Возвращает true
2034 Возвращает false
```

<a id="sym-568218"></a>

## FPCGGraphCompilerGPU::CreateGPUNodes

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.h, строка 20 · prototype

```
void FPCGGraphCompilerGPU::CreateGPUNodes(FPCGGraphCompiler & InOutCompiler,UPCGGraph * InGraph,uint32 InGridSize,TArray<FPCGGraphTask> & InOutCompiledTasks)
```

[Разбор связанной реализации](symbols-0569.md#sym-568216)

Комментарий исходника

```
Finds connected subgraphs of GPU - enabled nodes that can be dispatched together and replaces each one with a compute graph.
```

<a id="sym-568219"></a>

## FPCGGraphCompilerGPU::LabelConnectedGPUNodeIslands

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.h, строка 30 · prototype

```
void FPCGGraphCompilerGPU::LabelConnectedGPUNodeIslands(const TArray<FPCGGraphTask> & InCompiledTasks,const TSet<FPCGTaskId> & InGPUCompatibleTaskIds,const FTaskToSuccessors & InTaskSuccessors,const TMap<FPCGTaskId,UPCGComputeKernel * > & InTaskIdToKernel,TArray<uint32> & OutIslandIDs)
```

[Разбор связанной реализации](symbols-0569.md#sym-568184)

Комментарий исходника

```
Identifies connected sets of GPU nodes, giving each a non - zero ID value.
```

<a id="sym-568220"></a>

## FPCGGraphCompilerGPU::CollectGPUNodeSubsets

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.h, строка 38 · prototype

```
void FPCGGraphCompilerGPU::CollectGPUNodeSubsets(const TArray<FPCGGraphTask> & InCompiledTasks,const FTaskToSuccessors & InTaskSuccessors,const TSet<FPCGTaskId> & InGPUCompatibleTaskIds,const TMap<FPCGTaskId,UPCGComputeKernel * > & InTaskIdToKernel,TArray<TSet<FPCGTaskId>> & OutNodeSubsetsToConvertToCFGraph)
```

[Разбор связанной реализации](symbols-0569.md#sym-568186)

Комментарий исходника

```
Outputs sets of task IDs, where each set is GPU nodes that can be compiled into a compute graph and dispatched together.
```

<a id="sym-568221"></a>

## FPCGGraphCompilerGPU::ExpandGPUNodeKernelsToTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.h, строка 46 · prototype

```
void FPCGGraphCompilerGPU::ExpandGPUNodeKernelsToTasks(FPCGGPUCompilationContext & InOutContext,TSet<FPCGTaskId> & InOutGPUCompatibleTaskIds,TArray<FPCGGraphTask> & InOutCompiledTasks,TMap<FPCGTaskId,UPCGComputeKernel * > & OutTaskIdToKernel)
```

[Разбор связанной реализации](symbols-0569.md#sym-568190)

Комментарий исходника

```
Create a separate task for each GPU kernel emitted by each GPU node.
```

<a id="sym-568222"></a>

## FPCGGraphCompilerGPU::CreateGatherTasksAtGPUInputs

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.h, строка 55 · prototype

```
void FPCGGraphCompilerGPU::CreateGatherTasksAtGPUInputs(UPCGGraph * InGraph,const TSet<FPCGTaskId> & InGPUCompatibleTaskIds,TArray<FPCGGraphTask> & InOutCompiledTasks)
```

[Разбор связанной реализации](symbols-0569.md#sym-568196)

Комментарий исходника

```
For GPU node inputs that have multiple incident edges, bundle them into a single edge. This is to avoid an inefficient
gather operation on the GPU, and allows data interfaces to pick their data from the compute graph element input data collection
using unique virtual input pin labels.
```

<a id="sym-568223"></a>

## FPCGGraphCompilerGPU::SetupVirtualPins

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.h, строка 59 · prototype

```
void FPCGGraphCompilerGPU::SetupVirtualPins(const TSet<FPCGTaskId> & InCollapsedTasks,const TArray<FPCGGraphTask> & InCompiledTasks,const TMap<FPCGTaskId,TArray<FPCGTaskId>> & InTaskSuccessors,const TMap<FPCGTaskId,UPCGComputeKernel * > & InTaskIdToKernel,FOriginalToVirtualPin & OutOriginalToVirtualPin)
```

Комментарий исходника

```
The compute graph element does not have a node or pins, so create maps of unique "virtual pins" that will allow us to marshal
data properly from an input data collection at execution time.
```

<a id="sym-568224"></a>

## FPCGGraphCompilerGPU::WireComputeGraphTask

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.h, строка 67 · prototype

```
void FPCGGraphCompilerGPU::WireComputeGraphTask(FPCGTaskId InGPUGraphTaskId,const TSet<FPCGTaskId> & InCollapsedTasks,TArray<FPCGGraphTask> & InOutCompiledTasks,const TMap<FPCGTaskId,TArray<FPCGTaskId>> & InTaskSuccessors,const FOriginalToVirtualPin & InOriginalToVirtualPin)
```

Комментарий исходника

```
Wires in a compute graph task alongside each set of GPU compatible nodes. The tasks for each node will be culled later.
```

<a id="sym-568225"></a>

## FPCGGraphCompilerGPU::BuildComputeGraphTask

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.h, строка 75 · prototype

```
void FPCGGraphCompilerGPU::BuildComputeGraphTask(FPCGGPUCompilationContext & InOutContext,FPCGTaskId InGPUGraphTaskId,UPCGGraph * InGraph,uint32 InGridSize,uint32 InComputeGraphIndex,const TSet<FPCGTaskId> & InCollapsedTasks,const TArray<FPCGTaskId> & InComputeElementTasks,const FTaskToSuccessors & InTaskSuccessors,TArray<FPCGGraphTask> & InOutCompiledTasks,const FOriginalToVirtualPin & InOriginalToVirtualPin,TMap<FPCGTaskId,UPCGComputeKernel * > & InTaskIdToKernel)
```

[Разбор связанной реализации](symbols-0569.md#sym-568201)

Комментарий исходника

```
Creates compute graph with all resources and data interfaces and sets up the compute graph task.
```

<a id="sym-568226"></a>

## FPCGGraphCompilerGPU::BuildComputeGraphStaticData

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.h, строка 89 · prototype

```
void FPCGGraphCompilerGPU::BuildComputeGraphStaticData(const TArray<FPCGGraphTask> & InCompiledTasks,const TSet<FPCGTaskId> & InCollapsedTasks,const TMap<FPCGTaskId,UPCGComputeKernel * > & InTaskIdToKernel,UPCGComputeGraph * InOutComputeGraph)
```

[Разбор связанной реализации](symbols-0569.md#sym-568203)

Комментарий исходника

```
Collates data for the compute graph which is statically known.
```

<a id="sym-568227"></a>

## FPCGGraphCompilerGPU::CreateDataInterfaces

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.h, строка 96 · prototype

```
void FPCGGraphCompilerGPU::CreateDataInterfaces(FPCGGPUCompilationContext & InOutContext,const TArray<FPCGGraphTask> & InCompiledTasks,const TSet<FPCGTaskId> & InCollapsedTasks,const TArray<FPCGTaskId> & InComputeElementTasks,const FTaskToSuccessors & InTaskSuccessors,const FOriginalToVirtualPin & InOriginalToVirtualPin,const TMap<FPCGTaskId,UPCGComputeKernel * > & InTaskIdToKernel,UPCGComputeGraph * InOutComputeGraph,FPinToDataInterface & InOutPinToDataInterface)
```

[Разбор связанной реализации](symbols-0569.md#sym-568204)

Комментарий исходника

```
Creates and configures all data interfaces for the graph.
```

<a id="sym-568228"></a>

## FPCGGraphCompilerGPU::CompileComputeGraph

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphCompilerGPU.h, строка 108 · prototype

```
void FPCGGraphCompilerGPU::CompileComputeGraph(FPCGGPUCompilationContext & InOutContext,const TArray<FPCGGraphTask> & InCompiledTasks,const TSet<FPCGTaskId> & InCollapsedTasks,const TArray<FPCGTaskId> & InComputeElementTasks,const FTaskToSuccessors & InTaskSuccessors,const FOriginalToVirtualPin & InOriginalToVirtualPin,const FPinToDataInterface & InOutputPinToDataInterface,const TMap<FPCGTaskId,UPCGComputeKernel * > & InTaskIdToKernel,UPCGComputeGraph * InOutComputeGraph)
```

[Разбор связанной реализации](symbols-0569.md#sym-568207)

Комментарий исходника

```
Builds the compute graph from the input tasks and data interfaces.
```

<a id="sym-568229"></a>

## PCGGraphExecutor::__anon7f27a8bf0102

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 143 · function

```
PCGGraphExecutor::__anon7f27a8bf0102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 143–154

```
142 Захват лямбды — []
145 Вызывает UE_LOGF(LogPCG, Warning, "pcg.MaxConcurrentTasks is deprecated in 5.8. use pcg.Editor.MaxProcessingTasks or pcg.Runtime.MaxProcessingTasks instead.")
146 Вызывает check(InVariable)
147 Объявляет — int32 NewValue = 0;
148 Вызывает InVariable->GetValue(NewValue)
150 Вызывает CVarRuntimeMaxNumProcessingTasks->Set(NewValue, ECVF_SetByCode)
151 Ветка препроцессора — #if WITH_EDITOR
152   Вызывает CVarEditorMaxNumProcessingTasks->Set(NewValue, ECVF_SetByCode)
```

<a id="sym-568230"></a>

## PCGGraphExecutor::__anon7f27a8bf0202

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 161 · function

```
PCGGraphExecutor::__anon7f27a8bf0202(IConsoleVariable* InVariable)
```

Лямбда AST · строки 161–172

```
160 Захват лямбды — []
163 Вызывает UE_LOGF(LogPCG, Warning, "pcg.MaxPercentageOfThreadsToUse is deprecated in 5.8. use pcg.Editor.MaxPercentageOfThreadsToUse or pcg.Runtime.MaxPercentageOfThreadsToUse instead.")
164 Вызывает check(InVariable)
165 Объявляет — float NewValue = 0.f;
166 Вызывает InVariable->GetValue(NewValue)
168 Вызывает CVarRuntimeMaxPercentageOfThreadsToUse->Set(NewValue, ECVF_SetByCode)
169 Ветка препроцессора — #if WITH_EDITOR
170   Вызывает CVarEditorMaxPercentageOfThreadsToUse->Set(NewValue, ECVF_SetByCode)
```

<a id="sym-568231"></a>

## PCGGraphExecutor::__anon7f27a8bf0302

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 179 · function

```
PCGGraphExecutor::__anon7f27a8bf0302(IConsoleVariable* InVariable)
```

Лямбда AST · строки 179–190

```
178 Захват лямбды — []
181 Вызывает UE_LOGF(LogPCG, Warning, "pcg.MaxPercentageOfExecutingThreads is deprecated in 5.8. use pcg.Editor.MaxPercentageOfExecutingThreads or pcg.Runtime.MaxPercentageOfExecutingThreads instead.")
182 Вызывает check(InVariable)
183 Объявляет — float NewValue = 0.f;
184 Вызывает InVariable->GetValue(NewValue)
186 Вызывает CVarRuntimeMaxPercentageOfExecutingThreads->Set(NewValue, ECVF_SetByCode)
187 Ветка препроцессора — #if WITH_EDITOR
188   Вызывает CVarEditorMaxPercentageOfExecutingThreads->Set(NewValue, ECVF_SetByCode)
```

<a id="sym-568232"></a>

## PCGGraphExecutor::MigrateCVarsIfNeeded

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 195 · function

```
void PCGGraphExecutor::MigrateCVarsIfNeeded()
```

AST · строки 195–260

```
197 Объявляет — static bool bDone = false;
198 Если (bDone)
200   Завершает вызов без значения
202 Записывает в bDone значение true
204 Объявляет — auto SetFromIni = [](uint32 InFlags, uint32 InSetBy) { // Treat any of these as "user set in ini" (covers typical places users put CVars) return InSetBy == ECVF_SetBySystemSettingsIni || // [SystemSettings] sections in *Engine.ini InSetBy == ECVF_SetByConsoleVariablesIni || // ConsoleVariables.ini InSetBy == ECVF_SetByDeviceProfile || // DeviceProfiles.ini (InFlags & ECVF_CreatedFromIni) != 0; // Created by ini before registration };
214 Объявляет — const uint32 MaxNumTasks_Flags = CVarMaxNumTasks_DEPRECATED->GetFlags();
215 Объявляет — const uint32 MaxNumTasks_SetBy = (MaxNumTasks_Flags & ECVF_SetByMask);
217 Если (SetFromIni(MaxNumTasks_Flags, MaxNumTasks_SetBy))
219   Объявляет — const int32 Value = CVarMaxNumTasks_DEPRECATED->GetInt();
222   Вызывает CVarRuntimeMaxNumProcessingTasks->Set(Value, (EConsoleVariableFlags)MaxNumTasks_SetBy)
223   Вызывает CVarEditorMaxNumProcessingTasks->Set(Value, (EConsoleVariableFlags)MaxNumTasks_SetBy)
225   Вызывает UE_LOGF(LogPCG, Warning, "Cvar 'pcg.MaxConcurrentTasks' was set from ini but is deprecated in 5.8. Migrated value to pcg.Runtime.MaxProcessingTasks=%d, pcg.Editor.MaxProcessingTasks=%d (SetBy=0x%x).", Value, Value, MaxNumTasks_SetBy)
230 Объявляет — const uint32 MaxPercentage_Flags = CVarMaxPercentageOfThreadsToUse_DEPRECATED->GetFlags();
231 Объявляет — const uint32 MaxPercentage_SetBy = (MaxPercentage_Flags & ECVF_SetByMask);
233 Если (SetFromIni(MaxPercentage_Flags, MaxPercentage_SetBy))
235   Объявляет — const float Value = CVarMaxPercentageOfThreadsToUse_DEPRECATED->GetFloat();
238   Вызывает CVarRuntimeMaxPercentageOfThreadsToUse->Set(Value, (EConsoleVariableFlags)MaxPercentage_SetBy)
239   Вызывает CVarEditorMaxPercentageOfThreadsToUse->Set(Value, (EConsoleVariableFlags)MaxPercentage_SetBy)
241   Вызывает UE_LOGF(LogPCG, Warning, "Cvar 'pcg.MaxPercentageOfThreadsToUse' was set from ini but is deprecated in 5.8. Migrated value to pcg.Runtime.MaxPercentageOfThreadsToUse=%f, pcg.Editor.MaxPercentageOfThreadsToUse=%f (SetBy=0x%x).", Value, Value, MaxPercentage_SetBy)
246 Объявляет — const uint32 MaxExecutePercentage_Flags = CVarMaxPercentageOfExecutingThreads_DEPRECATED->GetFlags();
247 Объявляет — const uint32 MaxExecutePercentage_SetBy = (MaxExecutePercentage_Flags & ECVF_SetByMask);
249 Если (SetFromIni(MaxExecutePercentage_Flags, MaxExecutePercentage_SetBy))
251   Объявляет — const float Value = CVarMaxPercentageOfExecutingThreads_DEPRECATED->GetFloat();
254   Вызывает CVarRuntimeMaxPercentageOfExecutingThreads->Set(Value, (EConsoleVariableFlags)MaxExecutePercentage_SetBy)
255   Вызывает CVarEditorMaxPercentageOfExecutingThreads->Set(Value, (EConsoleVariableFlags)MaxExecutePercentage_SetBy)
257   Вызывает UE_LOGF(LogPCG, Warning, "Cvar 'pcg.MaxPercentageOfExecutingThreads' was set from ini but is deprecated in 5.8. Migrated value to pcg.Runtime.MaxPercentageOfExecutingThreads=%f, pcg.Editor.MaxPercentageOfExecutingThreads=%f (SetBy=0x%x).", Value, Value, MaxExecutePercentage_SetBy)
```

<a id="sym-568233"></a>

## PCGGraphExecutor::MigrateCVarsIfNeeded::__anon7f27a8bf0402

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 205 · function

```
PCGGraphExecutor::MigrateCVarsIfNeeded::__anon7f27a8bf0402(uint32 InFlags, uint32 InSetBy)
```

Лямбда AST · строки 205–211

```
204 Захват лямбды — []
207 Возвращает InSetBy == ECVF_SetBySystemSettingsIni || // [SystemSettings] sections in *Engine.ini InSetBy == ECVF_SetByConsoleVariablesIni || // ConsoleVariables.ini InSetBy == ECVF_SetByDeviceProfile || // DeviceProfiles.ini (InFlags & ECVF_CreatedFromIni) != 0
```

<a id="sym-568234"></a>

## PCGGraphExecutor::GCVarMigrationSink

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 263 · prototype

```
FAutoConsoleVariableSink PCGGraphExecutor::GCVarMigrationSink(FConsoleCommandDelegate::CreateStatic (& MigrateCVarsIfNeeded))
```

Комментарий исходника

```
Register a sink so this runs at the right time (after ini load / on first cvar change tick).
```

<a id="sym-568235"></a>

## PCGGraphExecutor::ClearAsyncFlags

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 289 · function

```
void PCGGraphExecutor::ClearAsyncFlags(TSet<TObjectPtr<UObject>> & AsyncObjects)
```

AST · строки 289–310

```
294 Перебор — for (TObjectPtr<UObject>& AsyncObject : AsyncObjects)
296   Если (ensure(AsyncObject->HasAnyInternalFlags(EInternalObjectFlags::Async)))
298     Вызывает AsyncObject->ClearInternalFlags(EInternalObjectFlags::Async)
299     Вызывает ForEachObjectWithOuter(AsyncObject, [&AsyncObjects](UObject* SubObject) { if (AsyncObjects.Contains(SubObject)) { return; } SubObject->ClearInternalFlags(EInternalObjectFlags::Async); }, EGetObjectsFlags::IncludeNestedObjects)
```

<a id="sym-568236"></a>

## PCGGraphExecutor::ClearAsyncFlags::__anon7f27a8bf0502

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 300 · function

```
PCGGraphExecutor::ClearAsyncFlags::__anon7f27a8bf0502(UObject* SubObject)
```

Лямбда AST · строки 300–307

```
299 Захват лямбды — [&AsyncObjects]
301 Если (AsyncObjects.Contains(SubObject))
303   Завершает вызов без значения
306 Вызывает SubObject->ClearInternalFlags(EInternalObjectFlags::Async)
```

<a id="sym-568237"></a>

## PCGGraphExecutor::InsertToActiveTaskArrayNoLock

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 313 · function

```
void PCGGraphExecutor::InsertToActiveTaskArrayNoLock(int32 Index,TArray<TSharedPtr<FPCGGraphActiveTask>> & ActiveTaskArray,TSharedPtr<FPCGGraphActiveTask> ActiveTask)
```

AST · строки 313–320

```
315 Вызывает ActiveTaskArray.Insert(ActiveTask, Index)
316 Цикл — for (int32 i = Index; i < ActiveTaskArray.Num(); ++i)
318   Записывает в ActiveTaskArray[i]->TaskIndex значение i
```

<a id="sym-568238"></a>

## PCGGraphExecutor::AddToActiveTaskArrayNoLock

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 323 · function

```
void PCGGraphExecutor::AddToActiveTaskArrayNoLock(TArray<TSharedPtr<FPCGGraphActiveTask>> & ActiveTaskArray,TSharedPtr<FPCGGraphActiveTask> ActiveTask)
```

AST · строки 323–327

```
325 Вызывает ActiveTaskArray.Add(ActiveTask)
326 Записывает в ActiveTask->TaskIndex значение ActiveTaskArray.Num() - 1
```

<a id="sym-568239"></a>

## PCGGraphExecutor::RemoveAtFromActiveTaskArrayNoLock

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 330 · function

```
void PCGGraphExecutor::RemoveAtFromActiveTaskArrayNoLock(TArray<TSharedPtr<FPCGGraphActiveTask>> & ActiveTaskArray,int32 Index)
```

AST · строки 330–341

```
332 Если (ActiveTaskArray.IsValidIndex(Index))
334   Вызывает ActiveTaskArray.RemoveAtSwap(Index, EAllowShrinking::No)
336   Если (ActiveTaskArray.IsValidIndex(Index))
338     Записывает в ActiveTaskArray[Index]->TaskIndex значение Index
```

<a id="sym-568240"></a>

## PCGGraphExecutor::GetCVarValueForWorld

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 344 · function

```
T PCGGraphExecutor::GetCVarValueForWorld(const UWorld * World,const TAutoConsoleVariable<T> & RuntimeValue,const TAutoConsoleVariable<T> & EditorValue)
```

AST · строки 344–354

```
346 Ветка препроцессора — #if WITH_EDITOR
347   Если (!World || !World->IsGameWorld())
349     Возвращает EditorValue.GetValueOnAnyThread()
353 Возвращает RuntimeValue.GetValueOnAnyThread()
```

<a id="sym-568241"></a>

## FPCGGraphExecutor::FPCGGraphExecutor

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 357 · function

```
FPCGGraphExecutor::FPCGGraphExecutor()
```

AST · строки 357–360

```
358 Инициализирует — : FPCGGraphExecutor(nullptr)
359 Пустое тело функции.
```

<a id="sym-568242"></a>

## FPCGGraphExecutor::FPCGGraphExecutor

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 362 · function

```
FPCGGraphExecutor::FPCGGraphExecutor(UWorld * InWorld)
```

AST · строки 362–367

```
363 Инициализирует — : GraphCache(InWorld && InWorld->IsGameWorld()) , World(InWorld)
366 Записывает в GameThreadHandler значение MakeShared<FGameThreadHandler>(this)
```

<a id="sym-568243"></a>

## FPCGGraphExecutor::~FPCGGraphExecutor

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 369 · function

```
FPCGGraphExecutor::~FPCGGraphExecutor()
```

AST · строки 369–385

```
371 Записывает в GameThreadHandler значение nullptr
375 Вызывает GraphCache.ClearCache()
377 Ветка препроцессора — #if WITH_EDITOR
379   Вызывает ClearAllTasks()
380   Вызывает ReleaseGenerationNotification()
384 Вызывает PostTaskExecuteConsumerThread.Reset()
```

<a id="sym-568244"></a>

## FPCGGraphExecutor::Compile

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 387 · function

```
void FPCGGraphExecutor::Compile(UPCGGraph * Graph)
```

Передаёт управление GraphCompiler.Compile с аргументами Graph. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает GraphCompiler.Compile(Graph)
```

<a id="sym-568245"></a>

## FPCGGraphExecutor::Schedule

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 392 · function

```
FPCGTaskId FPCGGraphExecutor::Schedule(IPCGGraphExecutionSource * ExecutionSource,const TArray<FPCGTaskId> & ExternalDependencies,const FPCGStack * InFromStack)
```

AST · строки 392–398

```
394 Вызывает check(ExecutionSource)
395 Объявляет — UPCGGraph* Graph = ExecutionSource->GetExecutionState().GetGraph();
397 Возвращает Schedule(Graph, ExecutionSource, GetPreGraphElement(), GetFetchInputElement(), ExternalDependencies, InFromStack, /*bAllowHierarchicalGeneration=*/true)
```

<a id="sym-568246"></a>

## FPCGGraphExecutor::Schedule

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 400 · function

```
FPCGTaskId FPCGGraphExecutor::Schedule(UPCGGraph * Graph,IPCGGraphExecutionSource * ExecutionSource,FPCGElementPtr PreGraphElement,FPCGElementPtr InputElement,const TArray<FPCGTaskId> & ExternalDependencies,const FPCGStack * InFromStack,bool bAllowHierarchicalGeneration)
```

AST · строки 400–410

```
409 Возвращает ScheduleGraph(FPCGScheduleGraphParams(Graph, ExecutionSource, PreGraphElement, InputElement, ExternalDependencies, InFromStack, bAllowHierarchicalGeneration))
```

<a id="sym-568247"></a>

## FPCGGraphExecutor::ScheduleGraph

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 412 · function

```
FPCGTaskId FPCGGraphExecutor::ScheduleGraph(const FPCGScheduleGraphParams & InParams)
```

AST · строки 412–532

```
414 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::ScheduleGraph)
415 Вызывает check(InParams.ExecutionSource)
417 Вызывает PCGGraphExecutionLogging::LogGraphSchedule(InParams.ExecutionSource, InParams.Graph)
419 Объявляет — FPCGTaskId ScheduledId = InvalidPCGTaskId;
421 Объявляет — uint32 GenerationGridSize = PCGHiGenGrid::UninitializedGridSize();
422 Если (InParams.bAllowHierarchicalGeneration && InParams.Graph->IsHierarchicalGenerationEnabled())
424   Объявляет — const IPCGGraphExecutionState& ExecutionState = InParams.ExecutionSource->GetExecutionState();
426   Если (ExecutionState.IsLocalSource() || ExecutionState.IsPartitioned())
428     Записывает в GenerationGridSize значение ExecutionState.GetGenerationGridSize()
433 Объявляет — TSharedPtr<FPCGStackContext> StackContextPtr = MakeShared<FPCGStackContext>();
434 Объявляет — TArray<FPCGGraphTask> CompiledTasks = GraphCompiler.GetCompiledTasks(InParams.Graph, GenerationGridSize, *StackContextPtr);
437 Если (InParams.FromStack)
439   Вызывает StackContextPtr->PrependParentStack(InParams.FromStack)
441 Иначе
443   Объявляет — FPCGStack ComponentStack;
444   Вызывает ComponentStack.PushFrame(Cast<UObject>(InParams.ExecutionSource))
445   Вызывает StackContextPtr->PrependParentStack(&ComponentStack)
448 Ветка препроцессора — #if WITH_EDITOR
449   Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
451     Вызывает PCGEditorModule->OnScheduleGraph(*StackContextPtr)
454   Если (IPCGBaseSubsystem* Subsystem = InParams.ExecutionSource->GetExecutionState().GetSubsystem())
456     Вызывает Subsystem->OnScheduleGraph(*StackContextPtr)
461 Перебор — for (FPCGGraphTask& Task : CompiledTasks)
463   Записывает в Task.ExecutionSource значение InParams.ExecutionSource
464   Записывает в Task.StackContext значение StackContextPtr
468 Если (CompiledTasks.Num() > 0)
470   Вызывает check(CompiledTasks[0].Node == InParams.Graph->GetInputNode())
472   Ветка препроцессора — #if WITH_EDITOR
473     Записывает в bAnyNonRuntimeGenComponentScheduled значение bAnyNonRuntimeGenComponentScheduled || !PCGHelpers::IsRuntimeGeneration(InParams.ExecutionSource)
477   Записывает в CompiledTasks[0].Element значение InParams.InputElement
479   Объявляет — PCG::TScopeLock ScopeLock(ScheduleLock);
481   Объявляет — FPCGGraphScheduleTask& ScheduledTask = ScheduledTasks.Emplace_GetRef();
482   Записывает в ScheduledTask.Tasks значение MoveTemp(CompiledTasks)
483   Записывает в ScheduledTask.ExecutionSource значение InParams.ExecutionSource
486   Вызывает FPCGGraphCompiler::OffsetNodeIds(ScheduledTask.Tasks, NextTaskId, InvalidPCGTaskId)
487   Обновляет NextTaskId операцией += с ScheduledTask.Tasks.Num()
488   Записывает в ScheduledId значение NextTaskId - 1
490   Объявляет — const FPCGTaskId GraphExecutionTaskId = InParams.FromStack ? InParams.FromStack->GetGraphExecutionTaskId() : ScheduledId;
491   Вызывает StackContextPtr->SetGraphExecutionTaskId(GraphExecutionTaskId)
495   Вызывает check(ScheduledTask.Tasks.Num() >= 2 && ScheduledTask.Tasks[ScheduledTask.Tasks.Num() - 2].Node == nullptr)
496   Объявляет — FPCGGraphTask& PreGraphTask = ScheduledTask.Tasks[ScheduledTask.Tasks.Num() - 2];
498   Если (InParams.PreGraphElement.IsValid())
500     Записывает в PreGraphTask.Element значение InParams.PreGraphElement
502   Иначе
502     Если (InParams.ExecutionSource->GetExecutionState().GetGraph() != InParams.Graph)
504       Объявляет — const UPCGGraphInterface* OverrideGraph = InParams.ExecutionSource->GetExecutionState().GetGraphInstance();
505       Если (!OverrideGraph)
507         Записывает в OverrideGraph значение InParams.ExecutionSource->GetExecutionState().GetGraph()
510       Если (OverrideGraph)
512         Записывает в PreGraphTask.Element значение MakeShared<FPCGPreGraphElement>(OverrideGraph)
516   Если (!PreGraphTask.Element)
518     Записывает в PreGraphTask.Element значение GetPreGraphElement()
521   Перебор — for (FPCGTaskId ExternalDependency : InParams.ExternalDependencies)
524     Вызывает PreGraphTask.Inputs.Emplace(ExternalDependency, /*InUpstreamPin=*/FPCGGraphTaskInput::NoPin, /*InDownstreamPin=*/FPCGGraphTaskInput::NoPin, /*bInProvideData=*/false)
527   Записывает в ScheduledTask.FirstTaskIndex значение ScheduledTask.Tasks.Num() - 2
528   Записывает в ScheduledTask.LastTaskIndex значение ScheduledTask.Tasks.Num() - 1
531 Возвращает ScheduledId
```

<a id="sym-568248"></a>

## FPCGGraphExecutor::Cancel

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 534 · function

```
TArray<IPCGGraphExecutionSource * > FPCGGraphExecutor::Cancel(IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 534–542

```
536 Объявляет — auto CancelIfSameExecutionSource = [InExecutionSource](TWeakInterfacePtr<IPCGGraphExecutionSource> ExecutionSource) { return ExecutionSource.IsValid() && InExecutionSource == ExecutionSource.Get(); };
541 Возвращает Cancel(CancelIfSameExecutionSource).Array()
```

<a id="sym-568249"></a>

## FPCGGraphExecutor::Cancel::__anon7f27a8bf0602

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 537 · function

```
FPCGGraphExecutor::Cancel::__anon7f27a8bf0602(TWeakInterfacePtr<IPCGGraphExecutionSource> ExecutionSource)
```

Лямбда AST · строки 537–539

```
536 Захват лямбды — [InExecutionSource]
538 Возвращает ExecutionSource.IsValid() && InExecutionSource == ExecutionSource.Get()
```

<a id="sym-568250"></a>

## FPCGGraphExecutor::Cancel

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 544 · function

```
TArray<IPCGGraphExecutionSource * > FPCGGraphExecutor::Cancel(UPCGGraph * InGraph)
```

AST · строки 544–552

```
546 Объявляет — auto CancelIfComponentUsesGraph = [InGraph](TWeakInterfacePtr<IPCGGraphExecutionSource> ExecutionSource) { return (ExecutionSource.IsValid() && ExecutionSource->GetExecutionState().GetGraph() == InGraph); };
551 Возвращает Cancel(CancelIfComponentUsesGraph).Array()
```

<a id="sym-568251"></a>

## FPCGGraphExecutor::Cancel::__anon7f27a8bf0702

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 547 · function

```
FPCGGraphExecutor::Cancel::__anon7f27a8bf0702(TWeakInterfacePtr<IPCGGraphExecutionSource> ExecutionSource)
```

Лямбда AST · строки 547–549

```
546 Захват лямбды — [InGraph]
548 Возвращает (ExecutionSource.IsValid() && ExecutionSource->GetExecutionState().GetGraph() == InGraph)
```

<a id="sym-568252"></a>

## FPCGGraphExecutor::CancelAll

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 554 · function

```
TArray<IPCGGraphExecutionSource * > FPCGGraphExecutor::CancelAll()
```

AST · строки 554–562

```
556 Объявляет — auto CancelAllGeneration = [](TWeakInterfacePtr<IPCGGraphExecutionSource> ExecutionSource) { return ExecutionSource.IsValid(); };
561 Возвращает Cancel(CancelAllGeneration).Array()
```

<a id="sym-568253"></a>

## FPCGGraphExecutor::CancelAll::__anon7f27a8bf0802

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 557 · function

```
FPCGGraphExecutor::CancelAll::__anon7f27a8bf0802(TWeakInterfacePtr<IPCGGraphExecutionSource> ExecutionSource)
```

Лямбда AST · строки 557–559

```
556 Захват лямбды — []
558 Возвращает ExecutionSource.IsValid()
```

<a id="sym-568254"></a>

## FPCGGraphExecutor::Cancel

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 564 · function

```
TSet<IPCGGraphExecutionSource * > FPCGGraphExecutor::Cancel(TFunctionRef<bool (TWeakInterfacePtr<IPCGGraphExecutionSource>)> CancelFilter)
```

AST с фрагментами · строки 564–837

```
566 Вызывает check(IsInGameThread())
567 Объявляет — TSet<IPCGGraphExecutionSource*> CancelledExecutionSources;
570 Записывает в SchedulingDisabled значение true
571 Операция — ON_SCOPE_EXIT { SchedulingDisabled = false; }
578 Объявляет — PCG::TScopeLock ScopeLock(ScheduleLock);
579 Перебор — for (const FPCGGraphScheduleTask& ScheduledTask : ScheduledTasks)
581   Если (CancelFilter(ScheduledTask.ExecutionSource))
583     Вызывает CancelledExecutionSources.Add(ScheduledTask.ExecutionSource.Get())
590 Объявляет — PCG::TScopeLock ScopeLock(LiveTasksLock);
591 Перебор — for (const FPCGGraphTask& Task : ReadyTasks)
593   Если (CancelFilter(Task.ExecutionSource))
595     Вызывает CancelledExecutionSources.Add(Task.ExecutionSource.Get())
599 Объявляет — auto GatherCancelledExecutionSourcesForActiveTasks = [&CancelFilter, &CancelledExecutionSources](const TArray<TSharedPtr<FPCGGraphActiveTask>>& InActiveTasks) { for (const TSharedPtr<FPCGGraphActiveTask>& Task : InActiveTasks) { if (Task->Context && CancelFilter(Task->Context->ExecutionSource)) { CancelledExecutionSources.Add(Task->Context->ExecutionSource.Get()); } } };
610 Вызывает GatherCancelledExecutionSourcesForActiveTasks(ActiveTasks)
611 Вызывает GatherCancelledExecutionSourcesForActiveTasks(ActiveTasksGameThreadOnly)
612 Вызывает GatherCancelledExecutionSourcesForActiveTasks(PausedTasks)
619 Вызывает ensure(CancelledExecutionSources.Remove(nullptr) == 0)
622 Если (CancelledExecutionSources.IsEmpty())
624   Возвращает CancelledExecutionSources
627 Вызывает PCGGraphExecutionLogging::LogExecutionSourceCancellation(CancelledExecutionSources)
629 Объявляет — auto TryAbortScheduledTasks = [](FPCGGraphScheduleTask& ScheduledTask) { if (ScheduledTask.bHasAbortCallbacks) { for (FPCGGraphTask& InternalTask : ScheduledTask.Tasks) { if (InternalTask.Element) { InternalTask.Element->Abort(InternalTask.Context); } } } };
643 Объявляет — TArray<FPCGTaskId> CancelledScheduledTasks;
645 Объявляет — bool bStableCancellationSet = false;
646 Цикл с условием — while (!bStableCancellationSet)
648   Записывает в bStableCancellationSet значение true
652   Объявляет — PCG::TScopeLock ScopeLock(ScheduleLock);
653   Цикл — for (int32 ScheduledTaskIndex = ScheduledTasks.Num() - 1; ScheduledTaskIndex >= 0; --ScheduledTaskIndex)
655     Объявляет — FPCGGraphScheduleTask& ScheduledTask = ScheduledTasks[ScheduledTaskIndex];
656     Если (CancelledExecutionSources.Contains(ScheduledTask.ExecutionSource.Get()))
658       Вызывает CancelledScheduledTasks.Add(ScheduledTask.Tasks[ScheduledTask.LastTaskIndex].NodeId)
660       Вызывает TryAbortScheduledTasks(ScheduledTask)
661       Вызывает ScheduledTasks.RemoveAtSwap(ScheduledTaskIndex)
666   Цикл — for (int32 CancelledTaskIdIndex = 0; CancelledTaskIdIndex < CancelledScheduledTasks.Num(); ++CancelledTaskIdIndex)
668     Объявляет — const FPCGTaskId EndTaskId = CancelledScheduledTasks[CancelledTaskIdIndex];
669     Цикл — for (int32 ScheduledTaskIndex = ScheduledTasks.Num() - 1; ScheduledTaskIndex >= 0; --ScheduledTaskIndex)
671       Объявляет — FPCGGraphScheduleTask& ScheduledTask = ScheduledTasks[ScheduledTaskIndex];
672       Объявляет — const bool bContainsDependency = Algo::AnyOf(ScheduledTask.Tasks[ScheduledTask.FirstTaskIndex].Inputs, [EndTaskId](const FPCGGraphTaskInput& Input) { return Input.TaskId == EndTaskId; });
674       Если (bContainsDependency)
676         Объявляет — IPCGGraphExecutionSource* TaskExecutionSource = ScheduledTask.ExecutionSource.Get();
677         Если (TaskExecutionSource && !CancelledExecutionSources.Contains(TaskExecutionSource))
679           Вызывает CancelledExecutionSources.Add(TaskExecutionSource)
680           Записывает в bStableCancellationSet значение false
683         Вызывает CancelledScheduledTasks.Add(ScheduledTask.Tasks[ScheduledTask.LastTaskIndex].NodeId)
685         Вызывает TryAbortScheduledTasks(ScheduledTask)
686         Вызывает ScheduledTasks.RemoveAtSwap(ScheduledTaskIndex)
691   Вызывает CancelledScheduledTasks.Reset()
696   Объявляет — TArray<TTuple<TSharedPtr<FPCGGraphActiveTask>, UE::Tasks::TTask<bool>>> CancelledActiveTasks;
698   Объявляет — auto CancelActiveTasks = [&CancelledExecutionSources, &CancelledActiveTasks](TArray<TSharedPtr<FPCGGraphActiveTask>>& InActiveTasks) { for (int32 ActiveTaskIndex = InActiveTasks.Num() - 1; ActiveTaskIndex >= 0; --ActiveTaskIndex) { TSharedPtr<FPCGGraphActiveTask> ActiveTask = InActiveTasks[ActiveTaskIndex]; if (ActiveTask->Context && CancelledExecutionSources.Contains(ActiveTask->Context->ExecutionSource.Get())) { // While we have lock Task can't complete, but we can't wait on this task with the lock neither so we capture it here // and are going to wait on it outside of the LiveTaskLock UE::Tasks::TTask<bool> TaskHandle = ActiveTask->ExecutingTask; ActiveTask->bWasCancelled = true; CancelledActiveTasks.Add({ ActiveTask, MoveTemp(TaskHandle) }); check(ActiveTask->TaskIndex == ActiveTaskIndex); PCGGraphExecutor::RemoveAtFromActiveTaskArrayNoLock(InActiveTasks, ActiveTaskIndex); ActiveTask->TaskIndex = INDEX_NONE; } } };
719   Объявляет — PCG::TScopeLock ScopeLock(LiveTasksLock);
720   Вызывает CancelActiveTasks(ActiveTasks)
721   Вызывает CancelActiveTasks(ActiveTasksGameThreadOnly)
724   Перебор — for (TTuple<TSharedPtr<FPCGGraphActiveTask>, UE::Tasks::TTask<bool>>& CancelledActiveTask : CancelledActiveTasks)
727     Объявляет — UE::Tasks::TTask<bool> TaskHandle = CancelledActiveTask.Get<UE::Tasks::TTask<bool>>();
728     Вызывает TaskHandle.Wait()
730     Объявляет — TSharedPtr<FPCGGraphActiveTask> ActiveTask = CancelledActiveTask.Get<TSharedPtr<FPCGGraphActiveTask>>();
731     Вызывает check(ActiveTask->Element)
735     Цикл с условием — while (PostTaskExecuteConsumerThread.IsValid() && ActiveTask->bIsExecutingTask)
738       Вызывает FPlatformProcess::YieldThread()
741     Вызывает ActiveTask->Element->Abort(ActiveTask->Context.Get())
743     Обновляет bStableCancellationSet операцией &= с !CancelNextTasks(ActiveTask->NodeId, CancelledExecutionSources)
749   Объявляет — TArray<FPCGGraphTask> CancelledReadyTasks;
751   Объявляет — PCG::TScopeLock ScopeLock(LiveTasksLock);
752   Цикл — for (int32 ReadyTaskIndex = ReadyTasks.Num() - 1; ReadyTaskIndex >= 0; --ReadyTaskIndex)
754     Объявляет — FPCGGraphTask& Task = ReadyTasks[ReadyTaskIndex];
756     Если (CancelledExecutionSources.Contains(Task.ExecutionSource.Get()))
758       Вызывает CancelledReadyTasks.Add(MoveTemp(Task))
759       Вызывает ReadyTasks.RemoveAtSwap(ReadyTaskIndex)
764   Перебор — for (FPCGGraphTask& CancelledReadyTask : CancelledReadyTasks)
766     Если (CancelledReadyTask.Element)
768       Вызывает CancelledReadyTask.Element->Abort(CancelledReadyTask.Context)
771     Объявляет — FPCGTaskId CancelledTaskId = CancelledReadyTask.NodeId;
772     Вызывает RemoveTaskFromInputSuccessors(CancelledTaskId, CancelledReadyTask.Inputs)
774     Вызывает FPCGContext::Release(CancelledReadyTask.Context)
775     Обновляет bStableCancellationSet операцией &= с !CancelNextTasks(CancelledTaskId, CancelledExecutionSources)
781   Объявляет — TArray<TSharedPtr<FPCGGraphActiveTask>> CancelledPausedTasks;
783   Объявляет — PCG::TScopeLock ScopeLock(LiveTasksLock);
784   Объявляет — PCG::TScopeLock PauseScopeLock(PausedTaskSuccessorsLock);
785   Цикл — for (int32 PausedTaskIndex = PausedTasks.Num() - 1; PausedTaskIndex >= 0; --PausedTaskIndex)
787     Объявляет — TSharedPtr<FPCGGraphActiveTask> Task = PausedTasks[PausedTaskIndex];
788     Если (Task->Context && CancelledExecutionSources.Contains(Task->Context->ExecutionSource.Get()))
790       Вызывает check(Task->TaskIndex == PausedTaskIndex)
791       Вызывает CancelledPausedTasks.Add(Task)
792       Вызывает PCGGraphExecutor::RemoveAtFromActiveTaskArrayNoLock(PausedTasks, PausedTaskIndex)
793       Записывает в Task->TaskIndex значение INDEX_NONE
795       Если (!Task->Context->DynamicDependencies.IsEmpty())
798         Перебор — for (FPCGTaskId DynamicDependency : Task->Context->DynamicDependencies)
800           Если (TArray<TSharedPtr<FPCGGraphActiveTask>>* Successors = PausedTaskSuccessors.Find(DynamicDependency))
802             Вызывает Successors->Remove(Task)
805             Если (Successors->IsEmpty())
807               Вызывает PausedTaskSuccessors.Remove(DynamicDependency)
811         Записывает в Task->Context->OutputData.bCancelExecution значение true
812         Вызывает Task->Context->DynamicDependencies.Empty()
818   Перебор — for (TSharedPtr<FPCGGraphActiveTask>& CancelledPausedTask : CancelledPausedTasks)
820     Вызывает check(CancelledPausedTask->Element)
821     Вызывает CancelledPausedTask->Element->Abort(CancelledPausedTask->Context.Get())
823     Объявляет — FPCGTaskId CancelledTaskId = CancelledPausedTask->NodeId;
824     Вызывает RemoveTaskFromInputSuccessors(CancelledTaskId, CancelledPausedTask->Inputs)
826     Обновляет bStableCancellationSet операцией &= с !CancelNextTasks(CancelledTaskId, CancelledExecutionSources)
832 Ветка препроцессора — #if WITH_EDITOR
833   Вызывает UpdateGenerationNotification()
836 Возвращает CancelledExecutionSources
```

<a id="sym-568255"></a>

## FPCGGraphExecutor::Cancel::__anon7f27a8bf0902

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 600 · function

```
FPCGGraphExecutor::Cancel::__anon7f27a8bf0902(const TArray<TSharedPtr<FPCGGraphActiveTask>>& InActiveTasks)
```

Лямбда AST · строки 600–608

```
599 Захват лямбды — [&CancelFilter, &CancelledExecutionSources]
601 Перебор — for (const TSharedPtr<FPCGGraphActiveTask>& Task : InActiveTasks)
603   Если (Task->Context && CancelFilter(Task->Context->ExecutionSource))
605     Вызывает CancelledExecutionSources.Add(Task->Context->ExecutionSource.Get())
```

<a id="sym-568256"></a>

## FPCGGraphExecutor::Cancel::__anon7f27a8bf0a02

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 630 · function

```
FPCGGraphExecutor::Cancel::__anon7f27a8bf0a02(FPCGGraphScheduleTask& ScheduledTask)
```

Лямбда AST · строки 630–641

```
629 Захват лямбды — []
631 Если (ScheduledTask.bHasAbortCallbacks)
633   Перебор — for (FPCGGraphTask& InternalTask : ScheduledTask.Tasks)
635     Если (InternalTask.Element)
637       Вызывает InternalTask.Element->Abort(InternalTask.Context)
```

<a id="sym-568257"></a>

## FPCGGraphExecutor::Cancel::__anon7f27a8bf0b02

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 672 · function

```
FPCGGraphExecutor::Cancel::__anon7f27a8bf0b02(const FPCGGraphTaskInput& Input)
```

Лямбда AST · строки 672–672

```
672 Захват лямбды — [EndTaskId]
672 Возвращает Input.TaskId == EndTaskId
```

<a id="sym-568258"></a>

## FPCGGraphExecutor::Cancel::__anon7f27a8bf0c02

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 699 · function

```
FPCGGraphExecutor::Cancel::__anon7f27a8bf0c02(TArray<TSharedPtr<FPCGGraphActiveTask>>& InActiveTasks)
```

Лямбда AST · строки 699–717

```
698 Захват лямбды — [&CancelledExecutionSources, &CancelledActiveTasks]
700 Цикл — for (int32 ActiveTaskIndex = InActiveTasks.Num() - 1; ActiveTaskIndex >= 0; --ActiveTaskIndex)
702   Объявляет — TSharedPtr<FPCGGraphActiveTask> ActiveTask = InActiveTasks[ActiveTaskIndex];
703   Если (ActiveTask->Context && CancelledExecutionSources.Contains(ActiveTask->Context->ExecutionSource.Get()))
707     Объявляет — UE::Tasks::TTask<bool> TaskHandle = ActiveTask->ExecutingTask;
708     Записывает в ActiveTask->bWasCancelled значение true
710     Вызывает CancelledActiveTasks.Add({ ActiveTask, MoveTemp(TaskHandle) })
712     Вызывает check(ActiveTask->TaskIndex == ActiveTaskIndex)
713     Вызывает PCGGraphExecutor::RemoveAtFromActiveTaskArrayNoLock(InActiveTasks, ActiveTaskIndex)
714     Записывает в ActiveTask->TaskIndex значение INDEX_NONE
```

<a id="sym-568259"></a>

## FPCGGraphExecutor::IsGraphCurrentlyExecuting

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 839 · function

```
bool FPCGGraphExecutor::IsGraphCurrentlyExecuting(const UPCGGraph * InGraph)
```

AST · строки 839–853

```
841 Объявляет — bool bAnyPresent = false;
844 Объявляет — auto CheckIfAnyGraphTasksPresent = [InGraph, &bAnyPresent](TWeakInterfacePtr<IPCGGraphExecutionSource> ExecutionSource) { bAnyPresent |= ExecutionSource.IsValid() && ExecutionSource->GetExecutionState().GetGraph() == InGraph; return false; };
850 Вызывает Cancel(CheckIfAnyGraphTasksPresent)
852 Возвращает bAnyPresent
```

<a id="sym-568260"></a>

## FPCGGraphExecutor::IsGraphCurrentlyExecuting::__anon7f27a8bf0d02

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 845 · function

```
FPCGGraphExecutor::IsGraphCurrentlyExecuting::__anon7f27a8bf0d02(TWeakInterfacePtr<IPCGGraphExecutionSource> ExecutionSource)
```

Лямбда AST · строки 845–848

```
844 Захват лямбды — [InGraph, &bAnyPresent]
846 Обновляет bAnyPresent операцией |= с ExecutionSource.IsValid() && ExecutionSource->GetExecutionState().GetGraph() == InGraph
847 Возвращает false
```

<a id="sym-568261"></a>

## FPCGGraphExecutor::IsAnyGraphCurrentlyExecuting

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 855 · function

```
bool FPCGGraphExecutor::IsAnyGraphCurrentlyExecuting() const
```

AST · строки 855–863

```
857 Если (GetNonScheduledRemainingTaskCount() > 0)
859   Возвращает true
862 Возвращает ScheduledTasks.Num() > 0
```

<a id="sym-568262"></a>

## FPCGGraphExecutor::GetNonScheduledRemainingTaskCount

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 865 · function

```
int32 FPCGGraphExecutor::GetNonScheduledRemainingTaskCount() const
```

AST · строки 865–868

```
867 Возвращает NewReadyTaskCount + Tasks.Num() + ReadyTasks.Num() + ActiveTasks.Num() + ActiveTasksGameThreadOnly.Num() + PausedTasks.Num()
```

<a id="sym-568263"></a>

## FPCGGraphExecutor::GetSubsystem

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 870 · function

```
IPCGBaseSubsystem * FPCGGraphExecutor::GetSubsystem() const
```

AST · строки 870–880

```
872 Если (World)
874   Возвращает UPCGSubsystem::GetInstance(World)
876 Иначе
878   Возвращает UPCGEngineSubsystem::Get()
```

<a id="sym-568264"></a>

## FPCGGraphExecutor::ScheduleGeneric

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 882 · function

```
FPCGTaskId FPCGGraphExecutor::ScheduleGeneric(const FPCGScheduleGenericParams & Params)
```

AST · строки 882–886

```
884 Возвращает ScheduleSingleElement(MakeShared<FPCGGenericElement>(Params.Operation, Params.AbortOperation, Params.bSupportBasePointDataInput, Params.bCanExecuteOnlyOnMainThread), !!Params.AbortOperation, Params.ExecutionSource, Params.ExecutionDependencies, Params.DataDependencies)
```

<a id="sym-568265"></a>

## FPCGGraphExecutor::ScheduleGeneric

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 888 · function

```
FPCGTaskId FPCGGraphExecutor::ScheduleGeneric(TFunction<bool ()> InOperation,IPCGGraphExecutionSource * InExecutionSource,const TArray<FPCGTaskId> & TaskExecutionDependencies)
```

AST · строки 888–895

```
890 Возвращает ScheduleGeneric( InOperation, TFunction<void()>(), InExecutionSource, TaskExecutionDependencies)
```

<a id="sym-568266"></a>

## FPCGGraphExecutor::ScheduleGeneric

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 897 · function

```
FPCGTaskId FPCGGraphExecutor::ScheduleGeneric(TFunction<bool ()> InOperation,TFunction<void ()> InAbortOperation,IPCGGraphExecutionSource * InExecutionSource,const TArray<FPCGTaskId> & TaskExecutionDependencies)
```

AST · строки 897–915

```
900 Возвращает ScheduleGenericWithContext( [Operation = MoveTemp(InOperation)](FPCGContext*) -> bool { return Operation && Operation(); }, [AbortOperation = MoveTemp(InAbortOperation)](FPCGContext*) { if(AbortOperation) { AbortOperation(); } }, InExecutionSource, TaskExecutionDependencies, /*TaskDataDependencies=*/{})
```

<a id="sym-568267"></a>

## FPCGGraphExecutor::ScheduleGeneric::__anon7f27a8bf0e02

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 902 · function

```
bool FPCGGraphExecutor::ScheduleGeneric::__anon7f27a8bf0e02(FPCGContext*)
```

Лямбда AST · строки 902–904

```
901 Захват лямбды — [Operation = MoveTemp(InOperation)]
903 Возвращает Operation && Operation()
```

<a id="sym-568268"></a>

## FPCGGraphExecutor::ScheduleGeneric::__anon7f27a8bf0f02

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 906 · function

```
FPCGGraphExecutor::ScheduleGeneric::__anon7f27a8bf0f02(FPCGContext*)
```

Лямбда AST · строки 906–911

```
905 Захват лямбды — [AbortOperation = MoveTemp(InAbortOperation)]
907 Если (AbortOperation)
909   Вызывает AbortOperation()
```

<a id="sym-568269"></a>

## FPCGGraphExecutor::ScheduleGeneric::__anon7f27a8bf1002

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 914 · function

```
FPCGGraphExecutor::ScheduleGeneric::__anon7f27a8bf1002(FPCGContext*)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-568269)

<a id="sym-568270"></a>

## FPCGGraphExecutor::ScheduleGenericWithContext

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 917 · function

```
FPCGTaskId FPCGGraphExecutor::ScheduleGenericWithContext(TFunction<bool (FPCGContext *)> InOperation,IPCGGraphExecutionSource * InExecutionSource,const TArray<FPCGTaskId> & TaskExecutionDependencies,const TArray<FPCGTaskId> & TaskDataDependencies,bool bSupportBasePointDataInput)
```

AST · строки 917–926

```
919 Возвращает ScheduleGenericWithContext( InOperation, TFunction<void(FPCGContext*)>(), InExecutionSource, TaskExecutionDependencies, TaskDataDependencies, bSupportBasePointDataInput)
```

<a id="sym-568271"></a>

## FPCGGraphExecutor::ScheduleGenericWithContext

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 928 · function

```
FPCGTaskId FPCGGraphExecutor::ScheduleGenericWithContext(TFunction<bool (FPCGContext *)> InOperation,TFunction<void (FPCGContext *)> InAbortOperation,IPCGGraphExecutionSource * InExecutionSource,const TArray<FPCGTaskId> & TaskExecutionDependencies,const TArray<FPCGTaskId> & TaskDataDependencies,bool bSupportBasePointDataInput)
```

AST · строки 928–932

```
930 Возвращает ScheduleSingleElement(MakeShared<FPCGGenericElement>(InOperation, InAbortOperation, bSupportBasePointDataInput), !!InAbortOperation, InExecutionSource, TaskExecutionDependencies, TaskDataDependencies)
```

<a id="sym-568272"></a>

## FPCGGraphExecutor::ScheduleSingleElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 934 · function

```
FPCGTaskId FPCGGraphExecutor::ScheduleSingleElement(TSharedRef<IPCGElement> Element,bool bHasAbortCallbacks,IPCGGraphExecutionSource * InExecutionSource,const TArray<FPCGTaskId> & TaskExecutionDependencies,const TArray<FPCGTaskId> & TaskDataDependencies)
```

AST · строки 934–972

```
936 Ветка препроцессора — #if WITH_EDITOR
937   Записывает в bAnyNonRuntimeGenComponentScheduled значение bAnyNonRuntimeGenComponentScheduled || !PCGHelpers::IsRuntimeGeneration(InExecutionSource)
941 Объявляет — FPCGGraphTask Task;
943 Перебор — for (FPCGTaskId TaskDependency : TaskExecutionDependencies)
945   Вызывает ensure(TaskDependency != InvalidPCGTaskId)
946   Вызывает Task.Inputs.Emplace(TaskDependency, /*InUpstreamPin=*/FPCGGraphTaskInput::NoPin, /*InDownstreamPin=*/FPCGGraphTaskInput::NoPin, /*bInProvideData=*/false)
949 Перебор — for (FPCGTaskId TaskDependency : TaskDataDependencies)
951   Вызывает ensure(TaskDependency != InvalidPCGTaskId)
953   Объявляет — FPCGGraphTaskInput& TaskInput = Task.Inputs.Emplace_GetRef(TaskDependency);
954   Записывает в TaskInput.bIsUsedMultipleTimes значение false
957 Записывает в Task.ExecutionSource значение InExecutionSource
958 Записывает в Task.Element значение Element
961 Объявляет — PCG::TScopeLock ScopeLock(ScheduleLock);
964 Записывает в Task.NodeId значение NextTaskId++
966 Объявляет — FPCGGraphScheduleTask& ScheduledTask = ScheduledTasks.Emplace_GetRef();
967 Вызывает ScheduledTask.Tasks.Add(Task)
968 Записывает в ScheduledTask.ExecutionSource значение InExecutionSource
969 Записывает в ScheduledTask.bHasAbortCallbacks значение bHasAbortCallbacks
971 Возвращает Task.NodeId
```

<a id="sym-568273"></a>

## FPCGGraphExecutor::MarkInputResults

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 974 · function

```
void FPCGGraphExecutor::MarkInputResults(TArrayView<const FPCGTaskId> InInputResults)
```

AST · строки 974–998

```
976 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::MarkInputResults)
977 Ветка препроцессора — #if WITH_EDITOR
978   Если (bDebugKeepIntermediateResults)
980     Завершает вызов без значения
984 Если (InInputResults.Num() > 0)
986   Объявляет — PCG::TUniqueScopeLock WriteLock(TaskOutputsLock);
987   Перебор — for (FPCGTaskId TaskId : InInputResults)
989     Объявляет — FOutputDataInfo& OutputDataInfo = TaskOutputs[TaskId];
990     Если (!OutputDataInfo.bNeedsManualClear && --OutputDataInfo.RemainingSuccessorCount == 0)
992       Вызывает OutputDataInfo.DataCollection.ClearUsage(EPCGDataUsage::GraphExecutorTaskOutput)
994       Вызывает TaskOutputs.Remove(TaskId)
```

<a id="sym-568274"></a>

## FPCGGraphExecutor::GetOutputData

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1000 · function

```
bool FPCGGraphExecutor::GetOutputData(FPCGTaskId TaskId,FPCGDataCollection & OutData)
```

AST · строки 1000–1014

```
1002 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::GetOutputData)
1003 Объявляет — PCG::TSharedScopeLock ReadLock(TaskOutputsLock);
1004 Если (FOutputDataInfo* OutputDataInfo = TaskOutputs.Find(TaskId))
1006   Вызывает ensure(!OutputDataInfo->bCulled)
1007   Записывает в OutData значение OutputDataInfo->DataCollection
1008   Возвращает true
1010 Иначе
1012   Возвращает false
```

<a id="sym-568275"></a>

## FPCGGraphExecutor::ClearOutputData

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1016 · function

```
void FPCGGraphExecutor::ClearOutputData(FPCGTaskId TaskId)
```

AST · строки 1016–1024

```
1018 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::ClearOutputData)
1019 Объявляет — PCG::TUniqueScopeLock WriteLock(TaskOutputsLock);
1020 Если (FOutputDataInfo* OutputDataInfo = TaskOutputs.Find(TaskId); OutputDataInfo && ensure(OutputDataInfo->bNeedsManualClear))
1022   Вызывает TaskOutputs.Remove(TaskId)
```

<a id="sym-568276"></a>

## FPCGGraphExecutor::CheckState

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1026 · function

```
void FPCGGraphExecutor::CheckState(bool bIsInGameThread)
```

AST · строки 1026–1074

```
1029 Если (!bIsInGameThread)
1031   Завершает вызов без значения
1035 Если (!ScheduledTasks.IsEmpty())
1037   Завершает вызов без значения
1041 Объявляет — const double TimeInSeconds = FPlatformTime::Seconds();
1042 Объявляет — const double ElapsedTimeSinceLastCheck = TimeInSeconds - LastSchedulingErrorCheck;
1043 Если (ElapsedTimeSinceLastCheck < 1.0)
1045   Завершает вызов без значения
1049 Объявляет — PCG::TScopeLock ScheduleScopeLock(ScheduleLock, /*bTryLock=*/ ElapsedTimeSinceLastCheck < 3.0);
1050 Если (!ScheduleScopeLock.IsLocked())
1052   Завершает вызов без значения
1055 Записывает в LastSchedulingErrorCheck значение TimeInSeconds
1058 Если (!ScheduledTasks.IsEmpty())
1060   Завершает вызов без значения
1063 Объявляет — PCG::TScopeLock ScopeLock(TasksLock);
1064 Объявляет — PCG::TScopeLock ChildScopeLock(LiveTasksLock);
1065 Объявляет — PCG::TScopeLock PausedLock(PausedTaskSuccessorsLock);
1066 Объявляет — PCG::TScopeLock CachingResultsScopeLock(CachingResultsLock);
1069 Если (CachingResultsForGC.Num() == 0 && ReadyTasks.Num() == 0 && ActiveTasks.Num() == 0 && ActiveTasksGameThreadOnly.Num() == 0 && PausedTasks.Num() == 0 && Tasks.Num() > 0)
1071   Вызывает UE_LOGF(LogPCG, Error, "PCG Graph executor error: tasks are in a deadlocked state. Will drop all tasks.")
1072   Вызывает ClearAllTasks()
```

<a id="sym-568277"></a>

## FPCGGraphExecutor::ProcessScheduledTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1076 · function

```
bool FPCGGraphExecutor::ProcessScheduledTasks(double EndTime)
```

AST · строки 1076–1177

```
1078 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::ProcessScheduledTasks)
1079 Объявляет — bool bProcessedNewTasks = false;
1080 Объявляет — const bool bIsInGameThread = IsInGameThread();
1081 Объявляет — FCachedResults CachedResults;
1085 Объявляет — PCG::TScopeLock ScopeLock(ScheduleLock, !bIsInGameThread);
1086 Если (ScopeLock.IsLocked())
1088   Если (ScheduledTasks.Num() > 0)
1090     Объявляет — int32 ScheduledTaskIndex = ScheduledTasks.Num() - 1;
1091     Цикл с условием — while (ScheduledTaskIndex >= 0)
1093       Объявляет — TArray<FPCGGraphTask, TInlineAllocator<16>> NewReadyTasks;
1095       Объявляет — PCG::TScopeLock ChildScopeLock(TasksLock);
1096       Объявляет — PCG::TSharedScopeLock ReadLock(TaskOutputsLock);
1099       Объявляет — const int32 MaxScheduledTasksPerBudgetCheck = 32;
1100       Объявляет — const int32 FirstScheduledTaskIndex = ScheduledTaskIndex;
1101       Цикл с условием — while (ScheduledTaskIndex >= 0 && (FirstScheduledTaskIndex - ScheduledTaskIndex) < MaxScheduledTasksPerBudgetCheck)
1103         Объявляет — FPCGGraphScheduleTask& ScheduledTask = ScheduledTasks[ScheduledTaskIndex];
1105         Вызывает check(ScheduledTask.Tasks.Num() > 0)
1107         Перебор — for (FPCGGraphTask& Task : ScheduledTask.Tasks)
1109           Объявляет — const FPCGTaskId TaskId = Task.NodeId;
1111           Объявляет — bool bPushToReady = true;
1113           Перебор — for (const FPCGGraphTaskInput& Input : Task.Inputs)
1115             Если (!TaskOutputs.Contains(Input.TaskId))
1117               Вызывает TaskSuccessors.FindOrAdd(Input.TaskId).Add(TaskId)
1118               Записывает в bPushToReady значение false
1124           Если (bPushToReady)
1126             Вызывает NewReadyTasks.Add(MoveTemp(Task))
1127             Операция — ++NewReadyTaskCount
1129           Иначе
1131             Вызывает Tasks.Add(TaskId, MoveTemp(Task))
1133           Записывает в bProcessedNewTasks значение true
1136         Операция — --ScheduledTaskIndex
1141       Если (NewReadyTasks.Num() > 0)
1143         Вызывает OnTaskInputsReady(NewReadyTasks, CachedResults, bIsInGameThread)
1144         Обновляет NewReadyTaskCount операцией -= с NewReadyTasks.Num()
1147       Если (FPlatformTime::Seconds() > EndTime)
1149         Выходит из ближайшего цикла или switch — break;
1153     Если (PCGGraphExecutionLogging::CullingLogEnabled())
1155       Объявляет — PCG::TScopeLock ChildScopeLock(TasksLock);
1156       Вызывает PCGGraphExecutionLogging::LogGraphPostSchedule(Tasks, TaskSuccessors)
1159     Если (ScheduledTaskIndex >= 0)
1162       Вызывает ScheduledTasks.SetNum(ScheduledTaskIndex + 1)
1164     Иначе
1166       Вызывает ScheduledTasks.Reset()
1172 Вызывает ProcessCachedResults(CachedResults)
1174 Вызывает CheckState(bIsInGameThread)
1176 Возвращает bProcessedNewTasks
```

<a id="sym-568278"></a>

## FPCGGraphExecutor::ExecuteTasksEnded

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1179 · function

```
void FPCGGraphExecutor::ExecuteTasksEnded()
```

AST · строки 1179–1242

```
1181 Если (!bNeedToExecuteTasksEnded)
1183   Завершает вызов без значения
1185 Записывает в bNeedToExecuteTasksEnded значение false
1191 Если (GetNonScheduledRemainingTaskCount() == 0)
1194   Объявляет — PCG::TScopeLock ScopeLock(ScheduleLock);
1195   Если (GetNonScheduledRemainingTaskCount() == 0)
1198     Объявляет — PCG::TScopeLock ScopeChildLock(TasksLock);
1199     Если (!ensure(TaskSuccessors.IsEmpty()))
1201       Вызывает TaskSuccessors.Reset()
1205     Вызывает ClearResults()
1207     Ветка препроцессора — #if WITH_EDITOR
1209       Вызывает UpdateGenerationNotification()
1212     Вызывает PCGGraphExecutionLogging::LogGraphExecuteFrameFinished()
1214     Ветка препроцессора — #if WITH_EDITOR
1216       Записывает в bAnyNonRuntimeGenComponentScheduled значение false
1222 Если (GraphCache.EnforceMemoryBudget() && GEngine)
1224   Ветка препроцессора — #if WITH_EDITOR
1225     Объявляет — const int CleanupMode = (World && World->IsGameWorld()) ? PCGGraphExecutor::CVarCacheCleanupBehavior.GetValueOnAnyThread() : PCGGraphExecutor::CVarCacheEditorCleanupBehavior.GetValueOnAnyThread();
1226     Ветка препроцессора — #else
1227       Объявляет — const int CleanupMode = PCGGraphExecutor::CVarCacheCleanupBehavior.GetValueOnAnyThread();
1229   Если (CleanupMode <= 0)
1233   Иначе
1233     Если (CleanupMode == 1)
1235       Вызывает GEngine->ForceGarbageCollection()
1237     Иначе
1239       Вызывает GEngine->ForceGarbageCollection(/*bFullPurge=*/true)
```

<a id="sym-568279"></a>

## FPCGGraphExecutor::PostTaskExecute

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1244 · function

```
void FPCGGraphExecutor::PostTaskExecute(TSharedPtr<FPCGGraphActiveTask> ActiveTaskPtr,bool bIsDone)
```

AST с фрагментами · строки 1244–1443

```
1246 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::PostTaskExecute)
1247 Вызывает check(ActiveTaskPtr)
1248 Объявляет — FPCGGraphActiveTask& ActiveTask = *ActiveTaskPtr;
1249 Вызывает check(ActiveTask.Context)
1250 Вызывает check(ActiveTask.bIsExecutingTask || ActiveTask.bWasCancelled)
1253 Если (ActiveTask.Context->bInputDataModified)
1255   Объявляет — PCG::TScopeLock ScopeLock(LiveTasksLock);
1257   Перебор — for (const FPCGTaggedData& Data : ActiveTask.Context->InputData.TaggedData)
1259     Если (Data.Data)
1261       Вызывает ActiveTask.ExecutingReferences.AddUnique(Data.Data)
1265   Записывает в ActiveTask.Context->bInputDataModified значение false
1268 Если (!bIsDone || !ActiveTask.Context->DynamicDependencies.IsEmpty())
1270   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::PostTaskExecute::NotDone)
1271   Объявляет — PCG::TScopeLock ScopeLock(LiveTasksLock);
1274   Если (!ActiveTaskPtr->bWasCancelled)
1276     Вызывает ActiveTask.StopExecuting()
1278     Объявляет — TArray<TSharedPtr<FPCGGraphActiveTask>>& ActiveTaskArrayToRemove = ActiveTask.bIsGameThreadOnly ? ActiveTasksGameThreadOnly : ActiveTasks;
1279     Объявляет — const int32 TaskRemoveIndex = ActiveTask.TaskIndex;
1280     Вызывает check(TaskRemoveIndex != INDEX_NONE && ActiveTaskArrayToRemove[TaskRemoveIndex] == ActiveTaskPtr)
1282     Объявляет — const bool bHasPausedDependencies = !ActiveTask.Context->DynamicDependencies.IsEmpty();
1286     Если (bHasPausedDependencies)
1288       Записывает в ActiveTask.Context->bIsPaused значение true
1292     Если (ActiveTask.Context->bIsPaused)
1294       Объявляет — bool bMoveFromActiveToPaused = !bHasPausedDependencies;
1299       Если (bHasPausedDependencies)
1301         Объявляет — PCG::TScopeLock PauseLock(PausedTaskSuccessorsLock);
1302         Объявляет — PCG::TSharedScopeLock ReadLock(TaskOutputsLock);
1303         Цикл — for (TSet<FPCGTaskId>::TIterator It = ActiveTask.Context->DynamicDependencies.CreateIterator(); It; ++It)
1305           Объявляет — FPCGTaskId DependencyId = *It;
1307           Если (!TaskOutputs.Contains(DependencyId))
1309             Вызывает PausedTaskSuccessors.FindOrAdd(DependencyId).Add(ActiveTaskPtr)
1310             Записывает в bMoveFromActiveToPaused значение true
1312           Иначе
1315             Вызывает It.RemoveCurrent()
1320       Если (bMoveFromActiveToPaused)
1322         Вызывает PCGGraphExecutor::AddToActiveTaskArrayNoLock(PausedTasks, ActiveTaskPtr)
1323         Вызывает PCGGraphExecutor::RemoveAtFromActiveTaskArrayNoLock(ActiveTaskArrayToRemove, TaskRemoveIndex)
1325       Иначе
1328         Записывает в ActiveTask.Context->bIsPaused значение false
1331     Иначе
1331       Если (ActiveTask.bIsGameThreadOnly != ActiveTask.CanExecuteOnlyOnMainThread())
1333         Записывает в ActiveTask.bIsGameThreadOnly значение !ActiveTask.bIsGameThreadOnly
1334         Объявляет — TArray<TSharedPtr<FPCGGraphActiveTask>>& ActiveTaskArrayToAdd = ActiveTask.bIsGameThreadOnly ? ActiveTasksGameThreadOnly : ActiveTasks;
1336         Вызывает PCGGraphExecutor::AddToActiveTaskArrayNoLock(ActiveTaskArrayToAdd, ActiveTaskPtr)
1337         Вызывает PCGGraphExecutor::RemoveAtFromActiveTaskArrayNoLock(ActiveTaskArrayToRemove, TaskRemoveIndex)
1342     Завершает вызов без значения
1346 Объявляет — const bool bTaskFullyExecuted = !ActiveTask.bWasCancelled && ActiveTask.Context->CurrentPhase == EPCGExecutionPhase::Done && ActiveTask.Context->DynamicDependencies.IsEmpty();
1348 Ветка препроцессора — #if WITH_EDITOR
1349   Объявляет — const bool bTaskWasBypassed = ActiveTask.bIsBypassed;
1350   Ветка препроцессора — #else
1351     Объявляет — const bool bTaskWasBypassed = false;
1354 Записывает в bNeedToExecuteTasksEnded значение true
1356 Объявляет — const UPCGSettingsInterface* ActiveTaskSettingsInterface = ActiveTask.Context->GetInputSettingsInterface();
1357 Объявляет — const uint64 InactivePinMask = ActiveTask.Context->OutputData.InactiveOutputPinBitmask;
1359 Если (InactivePinMask != 0 && ActiveTaskSettingsInterface)
1361   Объявляет — const UPCGSettings* ActiveTaskSettings = ActiveTaskSettingsInterface ? ActiveTaskSettingsInterface->GetSettings() : nullptr;
1364   Если (ActiveTaskSettings && ActiveTaskSettings->OutputPinsCanBeDeactivated())
1366     Вызывает CullInactiveDownstreamNodes(ActiveTask.NodeId, InactivePinMask)
1368     Ветка препроцессора — #if WITH_EDITOR
1369       Вызывает SendInactivePinNotification(ActiveTask.Context->Node, ActiveTask.StackContext->GetStack(ActiveTask.StackIndex), InactivePinMask)
1374 Если (bTaskWasBypassed || bTaskFullyExecuted)
1376   Ветка препроцессора — #if WITH_EDITOR
1378     Если (ActiveTaskSettingsInterface && ActiveTaskSettingsInterface->bDebug)
1383       Объявляет — PCG::TScopeLock ScopeLock(CollectGCReferenceTasksLock);
1384       Вызывает CollectGCReferenceTasks.Add(ActiveTaskPtr)
1387       Вызывает PCGHelpers::ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakHandler = GameThreadHandler->AsWeak(), ActiveTaskPtr]() { LLM_SCOPE_BYTAG(PCG); DebugDisplayTask(WeakHandler, ActiveTaskPtr); })
1396   Ветка препроцессора — #if PCG_PROFILING_ENABLED
1398     Ветка препроцессора — #if !WITH_EDITOR
1399       Если (PCGProfilingLog::IsEnabled())
1399         Операция — 
1402     Если (IPCGGraphExecutionSource* ExecutionSource = ActiveTask.Context->ExecutionSource.Get())
1404       Если (ActiveTask.StackIndex != INDEX_NONE)
1406         Объявляет — const FPCGStack* Stack = ActiveTask.StackContext->GetStack(ActiveTask.StackIndex);
1407         Вызывает ExecutionSource->GetExecutionState().GetInspection().StoreInspectionData(Stack, ActiveTask.Context->Node, &ActiveTask.Context->Timer, ActiveTask.Context->InputData, ActiveTask.Context->OutputData, /*bUsedCache=*/false)
1414   Объявляет — const bool bNeedsManualClear = (ActiveTask.Element == GraphCompiler.GetSharedTrivialPostGraphElement());
1417   Объявляет — FTaskResult NewResult{ ActiveTask.NodeId, &ActiveTask.Context->OutputData, bNeedsManualClear };
1418   Вызывает StoreResults(MakeArrayView(&NewResult, 1))
1421   Вызывает QueueNextTasks(MakeArrayView(&ActiveTask.NodeId, 1))
1426 Объявляет — PCG::TScopeLock ScopeLock(LiveTasksLock);
1427 Объявляет — TArray<TSharedPtr<FPCGGraphActiveTask>>& ActiveTaskArray = ActiveTask.bIsGameThreadOnly ? ActiveTasksGameThreadOnly : ActiveTasks;
1428 Объявляет — const int32 TaskIndex = ActiveTask.TaskIndex >= 0 ? ActiveTask.TaskIndex : ActiveTaskArray.Find(ActiveTaskPtr);
1429 Если (ActiveTaskArray.IsValidIndex(TaskIndex))
1431   Вызывает check(ActiveTaskArray[TaskIndex] == ActiveTaskPtr)
1433   Вызывает AddReleasedContextForGC(ActiveTaskArray[TaskIndex]->Context.Get())
1434   Вызывает PCGGraphExecutor::RemoveAtFromActiveTaskArrayNoLock(ActiveTaskArray, TaskIndex)
1438 Вызывает ActiveTask.StopExecuting()
1441 Записывает в bNeedToCheckPausedTasks значение true
```

<a id="sym-568280"></a>

## FPCGGraphExecutor::PostTaskExecute::__anon7f27a8bf1102

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1388 · function

```
FPCGGraphExecutor::PostTaskExecute::__anon7f27a8bf1102()
```

Лямбда AST · строки 1388–1392

```
1387 Захват лямбды — [WeakHandler = GameThreadHandler->AsWeak(), ActiveTaskPtr]
1389 Вызывает LLM_SCOPE_BYTAG(PCG)
1391 Вызывает DebugDisplayTask(WeakHandler, ActiveTaskPtr)
```

<a id="sym-568281"></a>

## FPCGGraphExecutor::OnTaskInputsReady

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1445 · function

```
void FPCGGraphExecutor::OnTaskInputsReady(TArrayView<FPCGGraphTask> InNewReadyTasks,FCachedResults & OutCachedResults,bool bIsInGameThread)
```

AST · строки 1445–1492

```
1447 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::OnTaskInputsReady)
1448 Объявляет — FTaskIds ResultsToMarkAsRead;
1449 Объявляет — TArray<FPCGGraphTask, TInlineAllocator<16>> UncachedReadyTasks;
1451 Перебор — for (FPCGGraphTask& Task : InNewReadyTasks)
1454   Объявляет — FTaskIds LocalResultsToMarkAsRead;
1455   Если (SetupTask(Task, LocalResultsToMarkAsRead))
1457     Вызывает check(Task.Element)
1459     Объявляет — FCachedResult* CachedResult = nullptr;
1462     Если (bIsInGameThread || !Task.CanExecuteOnlyOnMainThread())
1464       Вызывает PrepareForExecute(Task, CachedResult, /*bLiveTasksLockAlreadyLocked=*/false)
1467     Если (CachedResult)
1469       Вызывает check(CachedResult->TaskId != InvalidPCGTaskId)
1470       Вызывает OutCachedResults.Add(CachedResult)
1472     Иначе
1474       Вызывает UncachedReadyTasks.Emplace(MoveTemp(Task))
1479   Вызывает ResultsToMarkAsRead.Append(LocalResultsToMarkAsRead)
1482 Если (UncachedReadyTasks.Num() > 0)
1484   Объявляет — PCG::TScopeLock ChildScopeLock(LiveTasksLock);
1485   Вызывает ReadyTasks.Append(MoveTemp(UncachedReadyTasks))
1488 Если (ResultsToMarkAsRead.Num() > 0)
1490   Вызывает MarkInputResults(ResultsToMarkAsRead)
```

<a id="sym-568282"></a>

## FPCGGraphExecutor::SetupTask

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1494 · function

```
bool FPCGGraphExecutor::SetupTask(FPCGGraphTask & Task,FTaskIds & ResultsToMarkAsRead)
```

AST · строки 1494–1553

```
1496 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::SetupTask)
1497 Если (Task.bHasDoneSetup)
1499   Возвращает true
1502 Записывает в Task.bHasDoneSetup значение true
1505 Вызывает BuildTaskInput(Task, ResultsToMarkAsRead)
1508 Если (!Task.Element)
1511   Если (Task.ElementSource == EPCGElementSource::Trivial)
1513     Записывает в Task.Element значение GraphCompiler.GetSharedTrivialElement()
1515   Иначе
1515     Если (Task.ElementSource == EPCGElementSource::TrivialPostGraph)
1517       Записывает в Task.Element значение GraphCompiler.GetSharedTrivialPostGraphElement()
1519     Иначе
1519       Если (Task.ElementSource == EPCGElementSource::Gather)
1521         Записывает в Task.Element значение GraphCompiler.GetSharedGatherElement()
1523       Иначе
1523         Если (Task.ElementSource == EPCGElementSource::FromNode)
1526           Вызывает check(Task.Node)
1527           Объявляет — const UPCGSettings* Settings = Task.TaskInput.GetSettings(Task.Node->GetSettings());
1529           Если (Settings)
1531             Записывает в Task.Element значение Settings->GetElement()
1534         Иначе
1534           Если (Task.ElementSource == EPCGElementSource::FromCookedSettings)
1536             Вызывает check(Task.CookedSettings)
1537             Записывает в Task.Element значение Task.CookedSettings->GetElement()
1539           Иначе
1541             Вызывает checkNoEntry()
1546 Если (!Task.Element)
1548   Вызывает check(!Task.Context)
1549   Возвращает false
1552 Возвращает true
```

<a id="sym-568283"></a>

## FPCGGraphExecutor::PrepareForExecute

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1555 · function

```
void FPCGGraphExecutor::PrepareForExecute(FPCGGraphTask & Task,FCachedResult * & OutCachedResult,bool bLiveTasksLockAlreadyLocked)
```

AST с фрагментами · строки 1555–1692

```
1557 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::PrepareForExecute)
1558 Вызывает check(Task.bHasDoneSetup && !Task.bHasDonePrepareForExecute)
1561 Операция — ON_SCOPE_EXIT { Task.bHasDonePrepareForExecute = true; }
1566 Вызывает PCGGraphExecutionLogging::LogTaskExecute(Task)
1570 Объявляет — const UPCGSettingsInterface* TaskSettingsInterface = Task.TaskInput.GetSettingsInterface(Task.Node ? Task.Node->GetSettingsInterface() : nullptr);
1571 Объявляет — const UPCGSettings* TaskSettings = TaskSettingsInterface ? TaskSettingsInterface->GetSettings() : nullptr;
1574 Объявляет — FPCGGetFromCacheParams CacheParam;
1575 Объявляет — EPCGCachingStatus CacheStatus = EPCGCachingStatus::NotInCache;
1576 Объявляет — bool bResultAlreadyInCache = false;
1578 Объявляет — IPCGGraphExecutionSource* ExecutionSource = Task.ExecutionSource.Get();
1581 Если (GraphCache.IsEnabled() && (!ExecutionSource || ExecutionSource->GetExecutionState().IsCacheEnabled()))
1584   Если (Task.Element->BuildCacheParams(&GraphCache, Task.Node, Task.TaskInput, ExecutionSource, CacheParam))
1587     Если (CacheParam.Crc.IsValid())
1589       Объявляет — PCG::TScopeLock ScopeLock(CachingResultsLock);
1590       Объявляет — FCachedResult LocalCachedResult;
1591       Записывает в CacheStatus значение Task.Element->RetrieveResultsFromCache(&GraphCache, CacheParam, LocalCachedResult.Output)
1593       Записывает в bResultAlreadyInCache значение (CacheStatus == EPCGCachingStatus::Cached)
1594       Если (bResultAlreadyInCache)
1596         Вызывает check(!CachingResultsForGC.Contains(Task.NodeId))
1597         Объявляет — TUniquePtr<FCachedResult>& CachingResultPtr = CachingResultsForGC.Add(Task.NodeId, MakeUnique<FCachedResult>());
1598         Записывает в OutCachedResult значение CachingResultPtr.Get()
1599         Записывает в OutCachedResult->TaskId значение Task.NodeId
1600         Записывает в OutCachedResult->Output значение MoveTemp(LocalCachedResult.Output)
1606 Если (CacheStatus == EPCGCachingStatus::NotCacheable)
1608   Вызывает PCGGraphExecutionLogging::LogTaskExecuteCachingDisabled(Task)
1611 Ветка препроцессора — #if WITH_EDITOR
1612   Объявляет — const bool bNeedsToCreateActiveTask = !bResultAlreadyInCache || TaskSettingsInterface->bDebug;
1613   Ветка препроцессора — #else
1614     Объявляет — const bool bNeedsToCreateActiveTask = !bResultAlreadyInCache;
1617 Если (!bNeedsToCreateActiveTask)
1619   Вызывает check(OutCachedResult)
1620   Ветка препроцессора — #if PCG_PROFILING_ENABLED
1622     Ветка препроцессора — #if !WITH_EDITOR
1624       Если (PCGProfilingLog::IsEnabled())
1624         Операция — 
1627     Если (ExecutionSource)
1629       Если (Task.StackIndex != INDEX_NONE)
1631         Объявляет — const FPCGStack* Stack = Task.GetStack();
1632         Вызывает ExecutionSource->GetExecutionState().GetInspection().StoreInspectionData(Stack, Task.Node, nullptr, Task.TaskInput, OutCachedResult->Output, /*bUsedCache=*/true)
1638   Если (PCGGraphExecutor::CVarDynamicTaskCulling.GetValueOnAnyThread() && TaskSettings && TaskSettings->OutputPinsCanBeDeactivated() && OutCachedResult->Output.InactiveOutputPinBitmask != 0)
1640     Записывает в OutCachedResult->bDoDynamicTaskCulling значение true
1641     Записывает в OutCachedResult->Stack значение Task.GetStackHandle()
1642     Записывает в OutCachedResult->Node значение Task.Node
1646   Записывает в OutCachedResult->bIsPostGraphTask значение (Task.Element == GraphCompiler.GetSharedTrivialPostGraphElement())
1648   Записывает в bNeedToExecuteTasksEnded значение true
1650   Завершает вызов без значения
1654 Вызывает check(!Task.Context)
1657 Записывает в Task.Context значение Task.Element->Initialize(FPCGInitializeElementParams(&Task.TaskInput, ExecutionSource, Task.Node))
1658 Записывает в Task.Context->GraphExecutor значение this->AsWeak()
1664 Объявляет — const bool bSkipPostLoad = !IsInGameThread();
1665 Вызывает Task.Context->InitializeSettings(bSkipPostLoad)
1667 Записывает в Task.Context->TaskId значение Task.NodeId
1668 Записывает в Task.Context->CompiledTaskId значение Task.CompiledTaskId
1669 Записывает в Task.Context->DependenciesCrc значение CacheParam.Crc
1670 Записывает в Task.Context->StackHandle значение Task.GetStackHandle()
1671 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Task.Context->Stack = Task.GetStack();
1673 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Safe to remove async flags on CombineParams here PCGGraphExecutor::ClearAsyncFlags(Task.CombineParamsAsyncObjects);
1679 Ветка препроцессора — #if WITH_EDITOR
1680   Если (bResultAlreadyInCache)
1682     Вызывает check(OutCachedResult->TaskId != InvalidPCGTaskId)
1683     Записывает в Task.bIsBypassed значение true
1686     Объявляет — PCG::TScopeLock ScopeLock(CachingResultsLock);
1687     Записывает в Task.Context->OutputData значение MoveTemp(OutCachedResult->Output)
1688     Записывает в OutCachedResult значение nullptr
1689     Вызывает CachingResultsForGC.Remove(Task.NodeId)
```

<a id="sym-568284"></a>

## FPCGGraphExecutor::DebugDisplayTask

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1695 · function

```
void FPCGGraphExecutor::DebugDisplayTask(TWeakPtr<FPCGGraphExecutor::FGameThreadHandler> WeakHandler,TSharedPtr<FPCGGraphActiveTask> ActiveTaskPtr)
```

AST · строки 1695–1717

```
1697 Объявляет — TSharedPtr<FPCGGraphExecutor::FGameThreadHandler> Handler = WeakHandler.Pin();
1698 Если (!Handler)
1700   Завершает вызов без значения
1703 Если (!ActiveTaskPtr->Element->DebugDisplay(ActiveTaskPtr->Context.Get()))
1706   Вызывает FPCGModule::GetPCGModuleChecked().ExecuteNextTick([WeakHandler, ActiveTaskPtr]() { DebugDisplayTask(WeakHandler, ActiveTaskPtr); })
1711   Завершает вызов без значения
1715 Объявляет — PCG::TScopeLock ScopeLock(Handler->GetExecutor()->CollectGCReferenceTasksLock);
1716 Вызывает Handler->GetExecutor()->CollectGCReferenceTasks.Remove(ActiveTaskPtr)
```

<a id="sym-568285"></a>

## FPCGGraphExecutor::DebugDisplayTask::__anon7f27a8bf1202

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1707 · function

```
FPCGGraphExecutor::DebugDisplayTask::__anon7f27a8bf1202()
```

Лямбда AST · строки 1707–1709

```
1706 Захват лямбды — [WeakHandler, ActiveTaskPtr]
1708 Вызывает DebugDisplayTask(WeakHandler, ActiveTaskPtr)
```

<a id="sym-568286"></a>

## FPCGGraphExecutor::GetTickBudgetInSeconds

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1720 · function

```
double FPCGGraphExecutor::GetTickBudgetInSeconds() const
```

AST · строки 1720–1727

```
1722 Ветка препроцессора — #if WITH_EDITOR
1723   Возвращает PCGGraphExecutor::GetCVarValueForWorld(World, PCGGraphExecutor::CVarTimePerFrame, PCGGraphExecutor::CVarEditorTimePerFrame) / 1000.0
1724   Ветка препроцессора — #else
1725     Возвращает PCGGraphExecutor::CVarTimePerFrame.GetValueOnAnyThread() / 1000.0
```

<a id="sym-568287"></a>

## FPCGGraphExecutor::GetPostExecuteConsumerThreadBudgetInSeconds

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1729 · function

```
double FPCGGraphExecutor::GetPostExecuteConsumerThreadBudgetInSeconds() const
```

AST · строки 1729–1736

```
1731 Ветка препроцессора — #if WITH_EDITOR
1732   Возвращает PCGGraphExecutor::GetCVarValueForWorld(World, PCGGraphExecutor::CVarRuntimePostExecuteConsumerThreadTime, PCGGraphExecutor::CVarEditorPostExecuteConsumerThreadTime) / 1000.0
1733   Ветка препроцессора — #else
1734     Возвращает PCGGraphExecutor::CVarRuntimePostExecuteConsumerThreadTime.GetValueOnAnyThread() / 1000.0
```

<a id="sym-568288"></a>

## FPCGGraphExecutor::GetMaxNumProcessingTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1738 · function

```
int32 FPCGGraphExecutor::GetMaxNumProcessingTasks() const
```

AST · строки 1738–1745

```
1740 Ветка препроцессора — #if WITH_EDITOR
1741   Возвращает PCGGraphExecutor::GetCVarValueForWorld(World, PCGGraphExecutor::CVarRuntimeMaxNumProcessingTasks, PCGGraphExecutor::CVarEditorMaxNumProcessingTasks)
1742   Ветка препроцессора — #else
1743     Возвращает PCGGraphExecutor::CVarRuntimeMaxNumProcessingTasks.GetValueOnAnyThread()
```

<a id="sym-568289"></a>

## FPCGGraphExecutor::GetMaxPercentageOfThreadsToUse

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1747 · function

```
float FPCGGraphExecutor::GetMaxPercentageOfThreadsToUse() const
```

AST · строки 1747–1754

```
1749 Ветка препроцессора — #if WITH_EDITOR
1750   Возвращает PCGGraphExecutor::GetCVarValueForWorld(World, PCGGraphExecutor::CVarRuntimeMaxPercentageOfThreadsToUse, PCGGraphExecutor::CVarEditorMaxPercentageOfThreadsToUse)
1751   Ветка препроцессора — #else
1752     Возвращает PCGGraphExecutor::CVarRuntimeMaxPercentageOfThreadsToUse.GetValueOnAnyThread()
```

<a id="sym-568290"></a>

## FPCGGraphExecutor::GetMaxPercentageOfExecutingThreads

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1756 · function

```
float FPCGGraphExecutor::GetMaxPercentageOfExecutingThreads() const
```

AST · строки 1756–1763

```
1758 Ветка препроцессора — #if WITH_EDITOR
1759   Возвращает PCGGraphExecutor::GetCVarValueForWorld(World, PCGGraphExecutor::CVarRuntimeMaxPercentageOfExecutingThreads, PCGGraphExecutor::CVarEditorMaxPercentageOfExecutingThreads)
1760   Ветка препроцессора — #else
1761     Возвращает PCGGraphExecutor::CVarRuntimeMaxPercentageOfExecutingThreads.GetValueOnAnyThread()
```

<a id="sym-568291"></a>

## FPCGGraphExecutor::GetMaxExecutingThreads

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1765 · function

```
int32 FPCGGraphExecutor::GetMaxExecutingThreads() const
```

AST · строки 1765–1772

```
1767 Ветка препроцессора — #if WITH_EDITOR
1768   Возвращает PCGGraphExecutor::GetCVarValueForWorld(World, PCGGraphExecutor::CVarRuntimeMaxExecutingThreads, PCGGraphExecutor::CVarEditorMaxExecutingThreads)
1769   Ветка препроцессора — #else
1770     Возвращает PCGGraphExecutor::CVarRuntimeMaxExecutingThreads.GetValueOnAnyThread()
```

<a id="sym-568292"></a>

## FPCGGraphExecutor::IsPostExecuteConsumerThreadEnabled

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1774 · function

```
bool FPCGGraphExecutor::IsPostExecuteConsumerThreadEnabled() const
```

AST · строки 1774–1786

```
1776 Если (!FApp::ShouldUseThreadingForPerformance())
1778   Возвращает false
1781 Ветка препроцессора — #if WITH_EDITOR
1782   Возвращает PCGGraphExecutor::GetCVarValueForWorld(World, PCGGraphExecutor::CVarRuntimeEnablePostExecuteConsumerThread, PCGGraphExecutor::CVarEditorEnablePostExecuteConsumerThread)
1783   Ветка препроцессора — #else
1784     Возвращает PCGGraphExecutor::CVarRuntimeEnablePostExecuteConsumerThread.GetValueOnAnyThread()
```

<a id="sym-568293"></a>

## FPCGGraphExecutor::ProcessAsyncExecuteResult

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1788 · function

```
void FPCGGraphExecutor::ProcessAsyncExecuteResult(TSharedPtr<FPCGGraphActiveTask> Task,bool bIsDone,bool bIsPaused,double EndTime)
```

AST · строки 1788–1806

```
1790 Вызывает PostTaskExecute(Task, bIsDone)
1792 Если (bIsDone || bIsPaused)
1795   Если (bIsPaused)
1797     Вызывает ProcessScheduledTasks(EndTime)
1800   Если (FPlatformTime::Seconds() < EndTime)
1803     Вызывает ExecuteScheduling(EndTime, nullptr, /*bForceCheckPausedTasks=*/bIsPaused)
```

<a id="sym-568294"></a>

## FPCGGraphExecutor::FPostTaskExecuteConsumerThread::Run

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1808 · function

```
uint32 FPCGGraphExecutor::FPostTaskExecuteConsumerThread::Run()
```

Границы Ctags · строки 1808–1830

```
1810 Вызывает check(Owner)
1811 Цикл с условием — while (Event->Wait() && !bQuit)
1813   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::FPostTaskExecuteConsumerThread::Run)
1814   Объявляет — const double EndTime = FPlatformTime::Seconds() + Owner->GetPostExecuteConsumerThreadBudgetInSeconds();
1816   Объявляет — FPostTaskExecuteItem Item;
1817   Цикл с условием — while (Queue.Dequeue(Item))
1819     Вызывает Owner->ProcessAsyncExecuteResult(Item.Task, Item.bIsDone, Item.bIsPaused, EndTime)
1822     Если (FPlatformTime::Seconds() > EndTime)
1824       Вызывает FPlatformProcess::YieldThread()
1829 Возвращает 0
```

<a id="sym-568295"></a>

## FPCGGraphExecutor::FPostTaskExecuteConsumerThread::FPostTaskExecuteConsumerThread

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1832 · function

```
FPCGGraphExecutor::FPostTaskExecuteConsumerThread::FPostTaskExecuteConsumerThread(FPCGGraphExecutor * InOwner)
```

Границы Ctags · строки 1832–1836

```
1835 Записывает в Thread значение FRunnableThread::Create(this, TEXT("FPostTaskExecuteConsumerThread"))
```

<a id="sym-568296"></a>

## FPCGGraphExecutor::FPostTaskExecuteConsumerThread::~FPostTaskExecuteConsumerThread

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1838 · function

```
FPCGGraphExecutor::FPostTaskExecuteConsumerThread::~FPostTaskExecuteConsumerThread()
```

Границы Ctags · строки 1838–1845

```
1840 Записывает в bQuit значение true
1841 Вызывает Event->Trigger()
1842 Вызывает Thread->Kill(true)
1843 Операция — delete Thread
1844 Записывает в Thread значение nullptr
```

<a id="sym-568297"></a>

## FPCGGraphExecutor::StartPostExecuteConsumerThread

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1847 · function

```
void FPCGGraphExecutor::StartPostExecuteConsumerThread()
```

AST · строки 1847–1855

```
1849 Если (PostTaskExecuteConsumerThread.IsValid() || !IsPostExecuteConsumerThreadEnabled())
1851   Завершает вызов без значения
1854 Записывает в PostTaskExecuteConsumerThread значение MakeUnique<FPostTaskExecuteConsumerThread>(this)
```

<a id="sym-568298"></a>

## FPCGGraphExecutor::ExecuteScheduling

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 1857 · function

```
bool FPCGGraphExecutor::ExecuteScheduling(double EndTime,TSharedPtr<FPCGGraphActiveTask> * OutMainThreadTask,bool bForceCheckPausedTasks)
```

AST с фрагментами · строки 1857–2118

```
1860 Если (SchedulingDisabled)
1862   Возвращает false
1865 Объявляет — const float OutOfTickBudgetInSeconds = FMath::Max(1.0f, FPCGAsync::ConsoleVar::CVarAsyncOutOfTickBudgetInMilliseconds.GetValueOnAnyThread()) / 1000.f;
1866 Вызывает check(EndTime > 0.0)
1868 Объявляет — bool bStateChanged = false;
1869 Объявляет — const bool bIsInGameThread = IsInGameThread();
1870 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::ExecuteScheduling)
1872 Объявляет — const float MaxPercentageOfThreadsToUse = FMath::Clamp(GetMaxPercentageOfThreadsToUse(), 0.0f, 1.0f);
1875 Объявляет — const float MaxPercentageOfExecutingThreads = FMath::Clamp(GetMaxPercentageOfExecutingThreads(), 0.0f, 0.8f);
1878 Объявляет — const int32 MaxNumThreads = FApp::ShouldUseThreadingForPerformance() ? FMath::Max(0, (int32)(LowLevelTasks::FScheduler::Get().GetNumWorkers() * MaxPercentageOfThreadsToUse)) : 0;
1881 Объявляет — const int32 MaxExecutingThreadsPriorHardCap = PCGGraphExecutor::CVarGraphMultithreading.GetValueOnAnyThread() ? FMath::Max(0, (int32)(MaxNumThreads * MaxPercentageOfExecutingThreads)) : 0;
1884 Объявляет — const int32 MaxExecutingThreads = FMath::Min(MaxExecutingThreadsPriorHardCap, FMath::Max(0, GetMaxExecutingThreads()));
1887 Объявляет — const int32 MaxPCGAsyncThreads = FMath::Min(MaxNumThreads - MaxExecutingThreads, GetMaxNumProcessingTasks());
1889 Объявляет — FCachedResults CachedResults;
1891 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::ExecuteScheduling::ReadyTasks)
1892 Объявляет — const bool bTryLock = (OutMainThreadTask == nullptr);
1893 Объявляет — PCG::TScopeLock ScopeLock(LiveTasksLock, bTryLock);
1894 Если (ScopeLock.IsLocked())
1896   Если (bNeedToCheckPausedTasks || bForceCheckPausedTasks)
1898     Записывает в bNeedToCheckPausedTasks значение false
1901     Цикл — for (int32 PausedTaskIndex = PausedTasks.Num() - 1; PausedTaskIndex >= 0; --PausedTaskIndex)
1903       Объявляет — TSharedPtr<FPCGGraphActiveTask>& PausedTask = PausedTasks[PausedTaskIndex];
1906       Если (PausedTask->Context->bIsPaused)
1908         Переходит к следующей итерации — continue;
1911       Объявляет — const bool bIsGameThreadOnly = PausedTask->CanExecuteOnlyOnMainThread();
1913       Объявляет — TArray<TSharedPtr<FPCGGraphActiveTask>>& ActiveTaskArray = bIsGameThreadOnly ? ActiveTasksGameThreadOnly : ActiveTasks;
1914       Записывает в PausedTask->bIsGameThreadOnly значение bIsGameThreadOnly
1916       Вызывает PCGGraphExecutor::InsertToActiveTaskArrayNoLock(0, ActiveTaskArray, PausedTask)
1917       Вызывает PCGGraphExecutor::RemoveAtFromActiveTaskArrayNoLock(PausedTasks, PausedTaskIndex)
1918       Записывает в bStateChanged значение true
1920       Если (FPlatformTime::Seconds() > EndTime)
1923         Выходит из ближайшего цикла или switch — break;
1928   Цикл — for (int32 ReadyTaskIndex = ReadyTasks.Num() - 1; ReadyTaskIndex >= 0; --ReadyTaskIndex)
1930     Объявляет — FPCGGraphTask& Task = ReadyTasks[ReadyTaskIndex];
1931     Вызывает check(Task.bHasDoneSetup)
1933     Если (!Task.bHasDonePrepareForExecute)
1935       Если (!bIsInGameThread && Task.CanExecuteOnlyOnMainThread())
1937         Переходит к следующей итерации — continue;
1940       Объявляет — FCachedResult* CachedResult = nullptr;
1941       Вызывает PrepareForExecute(Task, CachedResult, /*bLiveTasksLockAlreadyLocked=*/true)
1942       Вызывает check(Task.bHasDonePrepareForExecute)
1944       Если (CachedResult)
1946         Ветка препроцессора — #if WITH_EDITOR
1947           Вызывает check(!Task.bIsBypassed)
1949         Вызывает check(CachedResult->TaskId != InvalidPCGTaskId)
1950         Вызывает CachedResults.Add(MoveTemp(CachedResult))
1951         Вызывает ReadyTasks.RemoveAtSwap(ReadyTaskIndex, EAllowShrinking::No)
1952         Записывает в bStateChanged значение true
1954         Если (FPlatformTime::Seconds() > EndTime)
1957           Выходит из ближайшего цикла или switch — break;
1959         Переходит к следующей итерации — continue;
1962       Вызывает check(Task.Context)
1966     Объявляет — const bool bIsGameThreadOnly = Task.CanExecuteOnlyOnMainThread();
1967     Объявляет — TArray<TSharedPtr<FPCGGraphActiveTask>>& ActiveTaskArray = bIsGameThreadOnly ? ActiveTasksGameThreadOnly : ActiveTasks;
1969     Объявляет — FPCGGraphActiveTask& ActiveTask = *ActiveTaskArray.Emplace_GetRef(MakeShared<FPCGGraphActiveTask>());
1970     Записывает в ActiveTask.TaskIndex значение ActiveTaskArray.Num() - 1
1971     Записывает в ActiveTask.bIsGameThreadOnly значение bIsGameThreadOnly
1972     Записывает в ActiveTask.Inputs значение MoveTemp(Task.Inputs)
1973     Записывает в ActiveTask.Element значение Task.Element
1974     Записывает в ActiveTask.NodeId значение Task.NodeId
1975     Записывает в ActiveTask.Context значение TUniquePtr<FPCGContext>(Task.Context)
1976     Записывает в ActiveTask.StackIndex значение Task.StackIndex
1977     Записывает в ActiveTask.StackContext значение Task.StackContext
1978     Ветка препроцессора — #if WITH_EDITOR
1979       Записывает в ActiveTask.bIsBypassed значение Task.bIsBypassed
1982     Вызывает ReadyTasks.RemoveAtSwap(ReadyTaskIndex, EAllowShrinking::No)
1983     Записывает в bStateChanged значение true
1985     Если (FPlatformTime::Seconds() > EndTime)
1988       Выходит из ближайшего цикла или switch — break;
1994 Вызывает ProcessCachedResults(CachedResults)
1998 Объявляет — PCG::TScopeLock ScopeLock(LiveTasksLock, !bIsInGameThread);
1999 Если (ScopeLock.IsLocked())
2001   Если (bIsInGameThread && OutMainThreadTask)
2003     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::Execute::SelectMainThreadTask)
2005     Если (!ActiveTasksGameThreadOnly.IsEmpty() || !ActiveTasks.IsEmpty())
2007       Объявляет — auto FindTaskToExecute = [](const TSharedPtr<FPCGGraphActiveTask>& InActiveTask) { return !InActiveTask->bIsExecutingTask && !InActiveTask->Context->bIsPaused; };
2012       Объявляет — TSharedPtr<FPCGGraphActiveTask>* FoundActiveTask = ActiveTasksGameThreadOnly.FindByPredicate(FindTaskToExecute);
2013       Если (!FoundActiveTask)
2015         Записывает в FoundActiveTask значение ActiveTasks.FindByPredicate(FindTaskToExecute)
2018       Если (FoundActiveTask)
2021         Объявляет — TSharedPtr<FPCGGraphActiveTask>& ActiveTask = *FoundActiveTask;
2024         Вызывает check (!ActiveTask->bIsExecutingTask && !ActiveTask->Context->bIsPaused) ActiveTask->StartExecuting()
2027         Записывает в ActiveTask->Context->AsyncState.NumAvailableTasks значение FMath::Max(1, MaxPCGAsyncThreads)
2028         Записывает в ActiveTask->Context->AsyncState.bIsRunningOnMainThread значение true
2029         Записывает в ActiveTask->Context->AsyncState.bIsRunningOutOfTick значение false
2030         Записывает в ActiveTask->Context->AsyncState.EndTime значение EndTime
2031         Записывает в *OutMainThreadTask значение ActiveTask
2032         Записывает в bStateChanged значение true
2038   Если (MaxExecutingThreads > 0 && (MaxExecutingThreads+1) > FPCGGraphActiveTask::NumExecuting)
2040     Объявляет — const double SchedulingBudgetInSeconds = GetTickBudgetInSeconds();
2042     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::ExecuteScheduling::LaunchTasks)
2043     Цикл — for (int32 ExecutionIndex = 0; ExecutionIndex < ActiveTasks.Num(); ++ExecutionIndex)
2045       Объявляет — TSharedPtr<FPCGGraphActiveTask>& ActiveTask = ActiveTasks[ExecutionIndex];
2047       Если ((MaxExecutingThreads+1) <= FPCGGraphActiveTask::NumExecuting)
2049         Выходит из ближайшего цикла или switch — break;
2053       Если (ActiveTask->bIsExecutingTask || ActiveTask->Context->bIsPaused)
2055         Переходит к следующей итерации — continue;
2059       Если (ActiveTask->CanExecuteOnlyOnMainThread())
2061         Переходит к следующей итерации — continue;
2063       Ветка препроцессора — #if WITH_EDITOR
2064         Если (!ActiveTask->bIsBypassed)
2064           Операция — 
2067       Вызывает check(ActiveTask->Context->DynamicDependencies.IsEmpty())
2068       Вызывает check(ActiveTask->Context->CurrentPhase <= EPCGExecutionPhase::Done)
2069       Вызывает check(MaxNumThreads > 0)
2070       Записывает в ActiveTask->Context->AsyncState.NumAvailableTasks значение FMath::Max(1, MaxPCGAsyncThreads)
2071       Записывает в ActiveTask->Context->AsyncState.EndTime значение EndTime
2072       Записывает в ActiveTask->Context->AsyncState.bIsRunningOnMainThread значение false
2075       Вызывает ActiveTask->StartExecuting()
2076       Записывает в ActiveTask->ExecutingTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, ActiveTask, SchedulingBudgetInSeconds]() -> bool { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::ExecuteAsyncTask); LLM_SCOPE_BYTAG(PCG); // Set Out Of tick budget time (minimum 1ms) const float OutOfTickBudgetInSeconds = FMath::Max(1.0f, FPCGAsync::ConsoleVar::CVarAsyncOutOfTickBudgetInMilliseconds.GetValueOnAnyThread()) / 1000.f; ActiveTask->Context->AsyncState.EndTime = FPlatformTime::Seconds() + OutOfTickBudgetInSeconds; const bool bIsDone = ActiveTask->bWasCancelled || ActiveTask->Element->Execute(ActiveTask->Context.Get()); const bool bIsPaused = ActiveTask->Context->bIsPaused; // If Scheduling is disabled it means we are cancelling tasks so in that case avoid using the consumer thread so that the Wait calls in Cancel // can rely on the task having been fully executed (PostTaskExecute included) if (!SchedulingDisabled && PostTaskExecuteConsumerThread.IsValid()) { PostTaskExecuteConsumerThread->Queue.Enqueue(ActiveTask, bIsDone, bIsPaused); PostTaskExecuteConsumerThread->Event->Trigger(); } else { const double EndTime = FPlatformTime::Seconds() + SchedulingBudgetInSeconds; ProcessAsyncExecuteResult(ActiveTask, bIsDone, bIsPaused, EndTime); } return bIsDone; })
2102       Записывает в bStateChanged значение true
2104       Если (FPlatformTime::Seconds() > EndTime)
2107         Выходит из ближайшего цикла или switch — break;
2115 Обновляет bStateChanged операцией |= с ProcessScheduledTasks(EndTime)
2117 Возвращает bStateChanged
```

<a id="sym-568299"></a>

## FPCGGraphExecutor::ExecuteScheduling::__anon7f27a8bf1302

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2008 · function

```
FPCGGraphExecutor::ExecuteScheduling::__anon7f27a8bf1302(const TSharedPtr<FPCGGraphActiveTask>& InActiveTask)
```

Лямбда AST · строки 2008–2010

```
2007 Захват лямбды — []
2009 Возвращает !InActiveTask->bIsExecutingTask && !InActiveTask->Context->bIsPaused
```

<a id="sym-568300"></a>

## FPCGGraphExecutor::ExecuteScheduling::__anon7f27a8bf1402

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2077 · function

```
bool FPCGGraphExecutor::ExecuteScheduling::__anon7f27a8bf1402()
```

Лямбда AST · строки 2077–2101

```
2076 Захват лямбды — [this, ActiveTask, SchedulingBudgetInSeconds]
2078 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::ExecuteAsyncTask)
2079 Вызывает LLM_SCOPE_BYTAG(PCG)
2082 Объявляет — const float OutOfTickBudgetInSeconds = FMath::Max(1.0f, FPCGAsync::ConsoleVar::CVarAsyncOutOfTickBudgetInMilliseconds.GetValueOnAnyThread()) / 1000.f;
2083 Записывает в ActiveTask->Context->AsyncState.EndTime значение FPlatformTime::Seconds() + OutOfTickBudgetInSeconds
2085 Объявляет — const bool bIsDone = ActiveTask->bWasCancelled || ActiveTask->Element->Execute(ActiveTask->Context.Get());
2086 Объявляет — const bool bIsPaused = ActiveTask->Context->bIsPaused;
2090 Если (!SchedulingDisabled && PostTaskExecuteConsumerThread.IsValid())
2092   Вызывает PostTaskExecuteConsumerThread->Queue.Enqueue(ActiveTask, bIsDone, bIsPaused)
2093   Вызывает PostTaskExecuteConsumerThread->Event->Trigger()
2095 Иначе
2097   Объявляет — const double EndTime = FPlatformTime::Seconds() + SchedulingBudgetInSeconds;
2098   Вызывает ProcessAsyncExecuteResult(ActiveTask, bIsDone, bIsPaused, EndTime)
2100 Возвращает bIsDone
```

<a id="sym-568301"></a>

## FPCGGraphExecutor::Execute

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2120 · function

```
void FPCGGraphExecutor::Execute()
```

AST · строки 2120–2124

```
2122 Объявляет — double EndTime = FPlatformTime::Seconds() + FPCGGraphExecutor::GetTickBudgetInSeconds();
2123 Вызывает Execute(EndTime)
```

<a id="sym-568302"></a>

## FPCGExcludeScopeFromTickBudget::FPCGExcludeScopeFromTickBudget

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2128 · function

```
FPCGExcludeScopeFromTickBudget::FPCGExcludeScopeFromTickBudget(double & InEndTime)
```

AST · строки 2128–2132

```
2129 Инициализирует — : EndTime(InEndTime)
2131 Записывает в StartTime значение FPlatformTime::Seconds()
```

<a id="sym-568303"></a>

## FPCGExcludeScopeFromTickBudget::~FPCGExcludeScopeFromTickBudget

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2134 · function

```
FPCGExcludeScopeFromTickBudget::~FPCGExcludeScopeFromTickBudget()
```

AST · строки 2134–2137

```
2136 Обновляет EndTime операцией += с FPlatformTime::Seconds() - StartTime
```

<a id="sym-568304"></a>

## FPCGGraphExecutor::Execute

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2187 · function

```
void FPCGGraphExecutor::Execute(double & InOutEndTime)
```

AST · строки 2187–2264

```
2189 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::Execute)
2192 Вызывает StartPostExecuteConsumerThread()
2194 Ветка препроцессора — #if WITH_EDITOR
2197   Объявляет — FPCGExcludeScopeFromTickBudget Exclusion(InOutEndTime);
2199   Объявляет — const bool bIsEditorWorld = !World || !World->IsGameWorld();
2201   Если (PCGSystemSwitches::CVarPausePCGExecution.GetValueOnAnyThread() || (bIsEditorWorld && GEditor && GEditor->IsTransactionActive() && PCGGraphExecutor::CVarPausePCGExecutionWhileTransactionActive.GetValueOnAnyThread()))
2203     Вызывает UpdateGenerationNotification()
2204     Завершает вызов без значения
2209 Объявляет — const double StartTime = FPlatformTime::Seconds();
2210 Объявляет — const double Budget = FMath::Max(0.0, InOutEndTime - StartTime);
2212 Объявляет — const double ProcessScheduledTasksBudgetPercentage = 0.3;
2213 Объявляет — const double ProcessScheduledTasksEndTime = StartTime + Budget * ProcessScheduledTasksBudgetPercentage;
2215 Вызывает ProcessScheduledTasks(ProcessScheduledTasksEndTime)
2217 Объявляет — const double ProcessScheduledTasksTime = FPlatformTime::Seconds() - StartTime;
2219 Ветка препроцессора — #if WITH_EDITOR
2221   Объявляет — FPCGExcludeScopeFromTickBudget Exclusion(InOutEndTime);
2223   Вызывает UpdateGenerationNotification()
2227 Объявляет — bool bContinueExecute = GetNonScheduledRemainingTaskCount() > 0;
2228 Объявляет — bool bFirstLoop = true;
2230 Ветка препроцессора — #if WITH_EDITOR
2231   Объявляет — const bool bOnWorldGenerationProcessBroadcasted = bContinueExecute && World && !World->IsGameWorld();
2232   Если (bOnWorldGenerationProcessBroadcasted)
2234     Вызывает FEditorDelegates::OnPreWorldGenerationProcess.Broadcast(World)
2238 Цикл с условием — while ((bFirstLoop || (FPlatformTime::Seconds() < InOutEndTime)) && bContinueExecute)
2240   Объявляет — TSharedPtr<FPCGGraphActiveTask> MainThreadTask;
2241   Записывает в bContinueExecute значение ExecuteScheduling(InOutEndTime, &MainThreadTask, /*bForceCheckPausedTasks=*/bFirstLoop)
2242   Записывает в bFirstLoop значение false
2244   Если (MainThreadTask)
2246     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::Execute::ExecuteMainThreadTask)
2247     Ветка препроцессора — #if WITH_EDITOR
2248       Объявляет — const bool bIsDone = (MainThreadTask->bIsBypassed || MainThreadTask->bWasCancelled || MainThreadTask->Element->Execute(MainThreadTask->Context.Get()));
2249       Ветка препроцессора — #else
2250         Объявляет — const bool bIsDone = (MainThreadTask->bWasCancelled || MainThreadTask->Element->Execute(MainThreadTask->Context.Get()));
2252     Вызывает PostTaskExecute(MainThreadTask, bIsDone)
2256 Вызывает ExecuteTasksEnded()
2258 Ветка препроцессора — #if WITH_EDITOR
2259   Если (bOnWorldGenerationProcessBroadcasted)
2261     Вызывает FEditorDelegates::OnPostWorldGenerationProcess.Broadcast(World)
```

<a id="sym-568305"></a>

## FPCGGraphExecutor::ClearAllTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2266 · function

```
void FPCGGraphExecutor::ClearAllTasks()
```

AST · строки 2266–2282

```
2268 Вызывает Tasks.Reset()
2269 Вызывает TaskSuccessors.Reset()
2272 Перебор — for (FPCGGraphTask& ReadyTask : ReadyTasks)
2274   Вызывает FPCGContext::Release(ReadyTask.Context)
2277 Вызывает ReadyTasks.Reset()
2278 Вызывает ActiveTasks.Reset()
2279 Вызывает ActiveTasksGameThreadOnly.Reset()
2280 Вызывает PausedTasks.Reset()
2281 Вызывает PausedTaskSuccessors.Reset()
```

<a id="sym-568306"></a>

## FPCGGraphExecutor::QueueNextTasksInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2284 · function

```
void FPCGGraphExecutor::QueueNextTasksInternal(TConstArrayView<FPCGTaskId> FinishedTasks,FCachedResults & OutCachedResults)
```

AST · строки 2284–2352

```
2286 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::QueueNextTasks)
2287 Объявляет — const bool bIsInGameThread = IsInGameThread();
2289 Объявляет — TSet<FPCGTaskId> Successors;
2290 Объявляет — TArray<FPCGGraphTask, TInlineAllocator<16>> NewReadyTasks;
2292 Объявляет — PCG::TScopeLock ScopeLock(TasksLock);
2293 Объявляет — PCG::TSharedScopeLock ReadLock(TaskOutputsLock);
2294 Перебор — for (FPCGTaskId FinishedTask : FinishedTasks)
2296   Если (TaskSuccessors.RemoveAndCopyValue(FinishedTask, Successors))
2298     Перебор — for (FPCGTaskId Successor : Successors)
2300       Объявляет — bool bAllPrerequisitesMet = true;
2303       Если (FPCGGraphTask* SuccessorTaskPtr = Tasks.Find(Successor))
2305         Объявляет — FPCGGraphTask& SuccessorTask = *SuccessorTaskPtr;
2307         Если (SuccessorTask.Inputs.Num() > 0)
2309           Перебор — for (const FPCGGraphTaskInput& Input : SuccessorTask.Inputs)
2311             Обновляет bAllPrerequisitesMet операцией &= с TaskOutputs.Contains(Input.TaskId)
2315         Если (bAllPrerequisitesMet)
2317           Вызывает NewReadyTasks.Add(MoveTemp(SuccessorTask))
2318           Операция — ++NewReadyTaskCount
2319           Вызывает Tasks.Remove(Successor)
2327 Если (NewReadyTasks.Num() > 0)
2329   Вызывает OnTaskInputsReady(NewReadyTasks, OutCachedResults, bIsInGameThread)
2330   Обновляет NewReadyTaskCount операцией -= с NewReadyTasks.Num()
2334 Объявляет — PCG::TScopeLock PauseScopeLock(PausedTaskSuccessorsLock);
2335 Перебор — for (FPCGTaskId FinishedTask : FinishedTasks)
2337   Объявляет — TArray<TSharedPtr<FPCGGraphActiveTask>> ActiveTaskSuccessors;
2339   Если (PausedTaskSuccessors.RemoveAndCopyValue(FinishedTask, ActiveTaskSuccessors))
2341     Перебор — for (const TSharedPtr<FPCGGraphActiveTask>& ActiveTask : ActiveTaskSuccessors)
2343       Вызывает ActiveTask->Context->DynamicDependencies.Remove(FinishedTask)
2344       Если (ActiveTask->Context->DynamicDependencies.IsEmpty())
2346         Записывает в ActiveTask->Context->bIsPaused значение false
```

<a id="sym-568307"></a>

## FPCGGraphExecutor::QueueNextTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2354 · function

```
void FPCGGraphExecutor::QueueNextTasks(TConstArrayView<FPCGTaskId> FinishedTasks)
```

AST · строки 2354–2363

```
2356 Объявляет — FCachedResults CachedResults;
2357 Вызывает QueueNextTasksInternal(FinishedTasks, CachedResults)
2359 Если (CachedResults.Num() > 0)
2361   Вызывает ProcessCachedResults(CachedResults)
```

<a id="sym-568308"></a>

## FPCGGraphExecutor::ProcessCachedResults

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2365 · function

```
void FPCGGraphExecutor::ProcessCachedResults(TConstArrayView<FCachedResult * > CachedResults)
```

AST · строки 2365–2386

```
2367 Если (CachedResults.IsEmpty())
2369   Завершает вызов без значения
2372 Объявляет — FTaskIds NextTasks;
2373 Вызывает ProcessCachedResultsInternal(CachedResults, NextTasks)
2375 Объявляет — FCachedResults NewCachedResults;
2376 Вызывает QueueNextTasksInternal(NextTasks, NewCachedResults)
2378 Цикл с условием — while (NewCachedResults.Num() > 0)
2380   Вызывает NextTasks.Reset()
2381   Вызывает ProcessCachedResultsInternal(NewCachedResults, NextTasks)
2383   Вызывает NewCachedResults.Reset()
2384   Вызывает QueueNextTasksInternal(NextTasks, NewCachedResults)
```

<a id="sym-568309"></a>

## FPCGGraphExecutor::ProcessCachedResultsInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2388 · function

```
void FPCGGraphExecutor::ProcessCachedResultsInternal(TConstArrayView<FCachedResult * > CachedResults,FTaskIds & OutNextTasks)
```

AST · строки 2388–2424

```
2390 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::ProcessCachedResults)
2392 Объявляет — TArray<FTaskResult, TInlineAllocator<16>> NewResults;
2394 Перебор — for (FCachedResult* CachedResult : CachedResults)
2396   Вызывает check(CachedResult)
2397   Если (CachedResult->bDoDynamicTaskCulling)
2399     Вызывает CullInactiveDownstreamNodes(CachedResult->TaskId, CachedResult->Output.InactiveOutputPinBitmask)
2400     Ветка препроцессора — #if WITH_EDITOR
2401       Вызывает SendInactivePinNotification(CachedResult->Node, CachedResult->Stack.GetStack(), CachedResult->Output.InactiveOutputPinBitmask)
2406   Вызывает NewResults.Add({ CachedResult->TaskId, &CachedResult->Output, CachedResult->bIsPostGraphTask })
2407   Вызывает OutNextTasks.Add(CachedResult->TaskId)
2410 Вызывает StoreResults(NewResults)
2412 Если (CachedResults.Num() > 0)
2414   Объявляет — PCG::TScopeLock ScopeLock(CachingResultsLock);
2415   Перебор — for (const FCachedResult* CachedResult : CachedResults)
2417     Вызывает check(CachingResultsForGC.Contains(CachedResult->TaskId))
2418     Вызывает CachingResultsForGC.Remove(CachedResult->TaskId)
2422   Записывает в bNeedToCheckPausedTasks значение true
```

<a id="sym-568310"></a>

## FPCGGraphExecutor::CancelNextTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2426 · function

```
bool FPCGGraphExecutor::CancelNextTasks(FPCGTaskId CancelledTask,TSet<IPCGGraphExecutionSource * > & OutCancelledExecutionSources)
```

AST · строки 2426–2501

```
2428 Вызывает check(IsInGameThread())
2430 Объявляет — bool bNewCancellations = false;
2432 Объявляет — TSet<FPCGTaskId> LocalSuccessors;
2434 Объявляет — PCG::TScopeLock ScopeLock(TasksLock);
2435 Если (TSet<FPCGTaskId>* Successors = TaskSuccessors.Find(CancelledTask))
2437   Записывает в LocalSuccessors значение MoveTemp(*Successors)
2438   Вызывает TaskSuccessors.Remove(CancelledTask)
2440   Перебор — for (FPCGTaskId Successor : LocalSuccessors)
2442     Если (FPCGGraphTask* Task = Tasks.Find(Successor))
2444       Если (!OutCancelledExecutionSources.Contains(Task->ExecutionSource.Get()))
2446         Вызывает OutCancelledExecutionSources.Add(Task->ExecutionSource.Get())
2447         Записывает в bNewCancellations значение true
2450       Если (Task->Element)
2452         Вызывает Task->Element->Abort(Task->Context)
2455       Вызывает RemoveTaskFromInputSuccessorsNoLock(Task->NodeId, Task->Inputs)
2456       Вызывает Tasks.Remove(Successor)
2462 Перебор — for (FPCGTaskId Successor : LocalSuccessors)
2464   Обновляет bNewCancellations операцией |= с CancelNextTasks(Successor, OutCancelledExecutionSources)
2468 Объявляет — PCG::TScopeLock PauseScopeLock(PausedTaskSuccessorsLock);
2470 Объявляет — TArray<TSharedPtr<FPCGGraphActiveTask>> ActiveTaskSuccessors;
2472 Если (PausedTaskSuccessors.RemoveAndCopyValue(CancelledTask, ActiveTaskSuccessors))
2474   Перебор — for (const TSharedPtr<FPCGGraphActiveTask>& ActiveTask : ActiveTaskSuccessors)
2476     Если (!OutCancelledExecutionSources.Contains(ActiveTask->Context->ExecutionSource.Get()))
2478       Вызывает OutCancelledExecutionSources.Add(ActiveTask->Context->ExecutionSource.Get())
2479       Записывает в bNewCancellations значение true
2489 Объявляет — PCG::TScopeLock ScopeLock(ScheduleLock);
2490 Перебор — for (FPCGGraphScheduleTask& ScheduledTask : ScheduledTasks)
2492   Если (!OutCancelledExecutionSources.Contains(ScheduledTask.ExecutionSource.Get()) && Algo::AnyOf(ScheduledTask.Tasks[ScheduledTask.FirstTaskIndex].Inputs, [CancelledTask](const FPCGGraphTaskInput& Input) { return Input.TaskId == CancelledTask; }))
2495     Вызывает OutCancelledExecutionSources.Add(ScheduledTask.ExecutionSource.Get())
2496     Записывает в bNewCancellations значение true
2500 Возвращает bNewCancellations
```

<a id="sym-568311"></a>

## FPCGGraphExecutor::CancelNextTasks::__anon7f27a8bf1502

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2493 · function

```
FPCGGraphExecutor::CancelNextTasks::__anon7f27a8bf1502(const FPCGGraphTaskInput& Input)
```

Лямбда AST · строки 2493–2493

```
2493 Захват лямбды — [CancelledTask]
2493 Возвращает Input.TaskId == CancelledTask
```

<a id="sym-568312"></a>

## FPCGGraphExecutor::RemoveTaskFromInputSuccessors

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2503 · function

```
void FPCGGraphExecutor::RemoveTaskFromInputSuccessors(FPCGTaskId CancelledTask,const TArray<FPCGGraphTaskInput> & CancelledTaskInputs)
```

AST · строки 2503–2507

```
2505 Объявляет — PCG::TScopeLock ScopeLock(TasksLock);
2506 Вызывает RemoveTaskFromInputSuccessorsNoLock(CancelledTask, CancelledTaskInputs)
```

<a id="sym-568313"></a>

## FPCGGraphExecutor::RemoveTaskFromInputSuccessorsNoLock

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2509 · function

```
void FPCGGraphExecutor::RemoveTaskFromInputSuccessorsNoLock(FPCGTaskId CancelledTask,const TArray<FPCGGraphTaskInput> & CancelledTaskInputs)
```

AST · строки 2509–2522

```
2511 Перебор — for (const FPCGGraphTaskInput& Input : CancelledTaskInputs)
2513   Если (TSet<FPCGTaskId>* Successors = TaskSuccessors.Find(Input.TaskId))
2515     Вызывает Successors->Remove(CancelledTask)
2516     Если (Successors->IsEmpty())
2518       Вызывает TaskSuccessors.Remove(Input.TaskId)
```

<a id="sym-568314"></a>

## FPCGGraphExecutor::BuildTaskInput

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2524 · function

```
void FPCGGraphExecutor::BuildTaskInput(FPCGGraphTask & Task,FTaskIds & ResultsToMarkAsRead)
```

AST · строки 2524–2654

```
2526 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::BuildTaskInput)
2528 Объявляет — auto LogDiscardedData = [&Task](const TOptional<FPCGPinProperties>& DownstreamPin) { #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING // Turn off eventual errors/warnings when the node is disabled, as this is irrelevant. const bool bNodeIsDisabled = (Task.Context && Task.Context->GetOriginalSettings<UPCGSettings>() && !Task.Context->GetOriginalSettings<UPCGSettings>()->bEnabled); if (bNodeIsDisabled) { return; } const FString Message = FString::Printf( TEXT("[%s] %s - BuildTaskInput - too many data items arriving on single data pin '%s', only first data item will be used"), Task.ExecutionSource.Get() ? *Task.ExecutionSource->GetExecutionState().GetDebugName() : TEXT("Missing Execution Source"), Task.Node ? *Task.Node->GetNodeTitle(EPCGNodeTitleType::ListView).ToString() : TEXT("MissingNode"), DownstreamPin.IsSet() ? *DownstreamPin.GetValue().Label.ToString() : TEXT("NoPin")); #if WITH_EDITOR Task.LogVisual(ELogVerbosity::Warning, FText::FromString(Message)); #endif // WITH_EDITOR UE_LOGF(LogPCG, Warning, "%ls", *Message); #endif };
2553 Объявляет — FPCGCrc Crc(1000033);
2557 Объявляет — constexpr uint32 DefaultHashForNoInputPin = 955333;
2558 Объявляет — constexpr uint32 DefaultHashForNoOutputPin = 999983;
2561 Объявляет — TArray<FPCGTaggedData, TInlineAllocator<16>> InputDataOnPin;
2562 Объявляет — TArray<FPCGCrc, TInlineAllocator<16>> InputDataCrcsOnPin;
2564 Если (Task.Inputs.Num() > 0)
2566   Объявляет — PCG::TSharedScopeLock ReadLock(TaskOutputsLock);
2567   Перебор — for (const FPCGGraphTaskInput& Input : Task.Inputs)
2569     Объявляет — const FOutputDataInfo& TaskOutput = TaskOutputs.FindChecked(Input.TaskId);
2571     Вызывает ResultsToMarkAsRead.AddUnique(Input.TaskId)
2574     Если (TaskOutput.bCulled)
2576       Переходит к следующей итерации — continue;
2580     Если (!Input.bProvideData || (Input.DownstreamPin.IsSet() && Input.DownstreamPin.GetValue().IsDatalessPin()))
2582       Переходит к следующей итерации — continue;
2585     Объявляет — const bool bAllowMultipleData = Input.DownstreamPin.IsSet() ? Input.DownstreamPin.GetValue().bAllowMultipleData : true;
2586     Объявляет — const uint32 InputPinLabelCrc = Input.DownstreamPin.IsSet() ? FCrc::StrCrc32(*Input.DownstreamPin.GetValue().Label.ToString()) : DefaultHashForNoOutputPin;
2589     Если (Input.DownstreamPin.IsSet() && !bAllowMultipleData && Task.TaskInput.GetInputCountByPin(Input.DownstreamPin.GetValue().Label) > 0)
2591       Вызывает LogDiscardedData(Input.DownstreamPin)
2592       Переходит к следующей итерации — continue;
2595     Объявляет — const FPCGDataCollection& InputCollection = TaskOutput.DataCollection;
2597     Обновляет Task.TaskInput.bCancelExecution операцией |= с InputCollection.bCancelExecution
2599     Объявляет — const int32 TaggedDataOffset = Task.TaskInput.TaggedData.Num();
2604     Если (Input.UpstreamPin.IsSet())
2606       Вызывает InputDataOnPin.Reset()
2607       Вызывает InputDataCrcsOnPin.Reset()
2608       Вызывает InputCollection.GetInputsAndCrcsByPin(Input.UpstreamPin.GetValue().Label, InputDataOnPin, InputDataCrcsOnPin)
2610       Если (!InputDataOnPin.IsEmpty())
2613         Вызывает check(InputDataCrcsOnPin.IsEmpty() || InputDataOnPin.Num() == InputDataCrcsOnPin.Num())
2615         Объявляет — const int NumberDataItemsToTake = bAllowMultipleData ? InputDataOnPin.Num() : 1;
2617         Вызывает Task.TaskInput.AddDataForPin( MakeArrayView(InputDataOnPin.GetData(), NumberDataItemsToTake), MakeArrayView(InputDataCrcsOnPin.GetData(), FMath::Min(NumberDataItemsToTake, InputDataCrcsOnPin.Num())), InputPinLabelCrc)
2622         Если (NumberDataItemsToTake < InputDataOnPin.Num())
2624           Вызывает LogDiscardedData(Input.DownstreamPin)
2628     Иначе
2630       Вызывает Task.TaskInput.AddData(InputCollection.TaggedData, InputCollection.DataCrcs)
2636     Если (Input.DownstreamPin.IsSet() || Input.bIsUsedMultipleTimes)
2638       Цикл — for (int32 TaggedDataIndex = TaggedDataOffset; TaggedDataIndex < Task.TaskInput.TaggedData.Num(); ++TaggedDataIndex)
2640         Объявляет — FPCGTaggedData& TaggedData = Task.TaskInput.TaggedData[TaggedDataIndex];
2641         Если (Input.DownstreamPin.IsSet())
2643           Записывает в TaggedData.Pin значение Input.DownstreamPin.GetValue().Label
2646         Обновляет TaggedData.bIsUsedMultipleTimes операцией |= с Input.bIsUsedMultipleTimes
2653 Вызывает CombineParams(Task)
```

<a id="sym-568315"></a>

## FPCGGraphExecutor::BuildTaskInput::__anon7f27a8bf1602

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2529 · function

```
FPCGGraphExecutor::BuildTaskInput::__anon7f27a8bf1602(const TOptional<FPCGPinProperties>& DownstreamPin)
```

Лямбда AST · строки 2529–2550

```
2528 Захват лямбды — [&Task]
2530 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING
2532   Объявляет — const bool bNodeIsDisabled = (Task.Context && Task.Context->GetOriginalSettings<UPCGSettings>() && !Task.Context->GetOriginalSettings<UPCGSettings>()->bEnabled);
2533   Если (bNodeIsDisabled)
2535     Завершает вызов без значения
2538   Объявляет — const FString Message = FString::Printf( TEXT("[%s] %s - BuildTaskInput - too many data items arriving on single data pin '%s', only first data item will be used"), Task.ExecutionSource.Get() ? *Task.ExecutionSource->GetExecutionState().GetDebugName() : TEXT("Missing Execution Source"), Task.Node ? *Task.Node->GetNodeTitle(EPCGNodeTitleType::ListView).ToString() : TEXT("MissingNode"), DownstreamPin.IsSet() ? *DownstreamPin.GetValue().Label.ToString() : TEXT("NoPin"));
2544   Ветка препроцессора — #if WITH_EDITOR
2545     Вызывает Task.LogVisual(ELogVerbosity::Warning, FText::FromString(Message))
2548   Вызывает UE_LOGF(LogPCG, Warning, "%ls", *Message)
```

<a id="sym-568316"></a>

## FPCGGraphExecutor::CombineParams

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2656 · function

```
void FPCGGraphExecutor::CombineParams(FPCGGraphTask & Task)
```

AST · строки 2656–2751

```
2658 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::CombineParams)
2660 Объявляет — TArray<FPCGTaggedData> AllParamsData = Task.TaskInput.GetParamsByPin(PCGPinConstants::DefaultParamsLabel);
2661 Если (AllParamsData.Num() > 1)
2663   Объявляет — UPCGParamData* CombinedParamData = nullptr;
2664   Объявляет — bool bSuccess = true;
2666   Перебор — for (const FPCGTaggedData& TaggedDatum : AllParamsData)
2668     Если (const UPCGParamData* ParamData = Cast<UPCGParamData>(TaggedDatum.Data))
2670       Если (!CombinedParamData)
2673         Объявляет — FPCGContext TempContext;
2674         Записывает в TempContext.AsyncState.bIsRunningOnMainThread значение IsInGameThread()
2676         Записывает в CombinedParamData значение ParamData->DuplicateData(&TempContext)
2678         Если (!TempContext.AsyncState.bIsRunningOnMainThread)
2680           Записывает в Task.CombineParamsAsyncObjects значение std::move(TempContext.AsyncObjects)
2683       Иначе
2685         Объявляет — PCGMetadataHelpers::FPCGCopyAllAttributesParams Params { .SourceData = ParamData, .TargetData = CombinedParamData };
2691         Обновляет bSuccess операцией &= с PCGMetadataHelpers::CopyAllAttributes(Params)
2696   Если (!bSuccess)
2698     Завершает вызов без значения
2701   Объявляет — const int32 NewNumberOfInputs = Task.TaskInput.TaggedData.Num() - AllParamsData.Num() + (CombinedParamData ? 1 : 0);
2702   Вызывает check(NewNumberOfInputs >= 0)
2704   Объявляет — TArray<FPCGTaggedData> TempTaggedData{};
2705   Объявляет — TArray<FPCGCrc> TempDataCrcs{};
2707   Вызывает TempTaggedData.Reserve(NewNumberOfInputs)
2709   Объявляет — bool bForwardCrcs = true;
2711   Если (!ensure(Task.TaskInput.TaggedData.Num() == Task.TaskInput.DataCrcs.Num()))
2713     Записывает в bForwardCrcs значение false
2714     Вызывает TempDataCrcs.SetNumZeroed(NewNumberOfInputs)
2716   Иначе
2718     Вызывает TempDataCrcs.Reserve(NewNumberOfInputs)
2721   Цикл — for (int32 i = 0; i < Task.TaskInput.TaggedData.Num(); ++i)
2723     Объявляет — FPCGTaggedData& TaggedData = Task.TaskInput.TaggedData[i];
2725     Если (TaggedData.Pin != PCGPinConstants::DefaultParamsLabel)
2727       Вызывает TempTaggedData.Add(MoveTemp(TaggedData))
2729       Если (bForwardCrcs)
2731         Вызывает TempDataCrcs.Add(MoveTemp(Task.TaskInput.DataCrcs[i]))
2736   Если (CombinedParamData)
2738     Объявляет — FPCGTaggedData CombineParams{};
2739     Записывает в CombineParams.Data значение CombinedParamData
2740     Записывает в CombineParams.Pin значение PCGPinConstants::DefaultParamsLabel
2741     Вызывает TempTaggedData.Add(CombineParams)
2742     Если (bForwardCrcs)
2744       Вызывает TempDataCrcs.Add(CombineParams.ComputeCrc(/*bFullDataCrc=*/true))
2748   Записывает в Task.TaskInput.TaggedData значение MoveTemp(TempTaggedData)
2749   Записывает в Task.TaskInput.DataCrcs значение MoveTemp(TempDataCrcs)
```

<a id="sym-568317"></a>

## FPCGGraphExecutor::StoreResults

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2753 · function

```
void FPCGGraphExecutor::StoreResults(TConstArrayView<FTaskResult> InResults)
```

AST · строки 2753–2786

```
2755 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::StoreResults)
2757 Объявляет — TArray<TPair<FPCGTaskId, FOutputDataInfo>, TInlineAllocator<16>> NewOutputs;
2760 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::StoreResults::Successors)
2761 Объявляет — PCG::TScopeLock ScopeLock(TasksLock);
2762 Перебор — for (const FTaskResult& Result : InResults)
2764   Объявляет — FOutputDataInfo OutputDataInfo;
2765   Вызывает check(Result.TaskOutput)
2766   Записывает в OutputDataInfo.DataCollection значение *Result.TaskOutput
2767   Записывает в OutputDataInfo.bNeedsManualClear значение Result.bNeedsManualClear
2768   Вызывает OutputDataInfo.DataCollection.MarkUsage(EPCGDataUsage::GraphExecutorTaskOutput)
2770   Если (TSet<FPCGTaskId>* Successors = TaskSuccessors.Find(Result.TaskId))
2772     Записывает в OutputDataInfo.RemainingSuccessorCount значение Successors->Num()
2775   Вызывает NewOutputs.Add({ Result.TaskId, MoveTemp(OutputDataInfo) })
2780 Объявляет — PCG::TUniqueScopeLock WriteLock(TaskOutputsLock);
2782 Перебор — for (auto& Pair : NewOutputs)
2784   Вызывает TaskOutputs.Add(Pair.Key, MoveTemp(Pair.Value))
```

<a id="sym-568318"></a>

## FPCGGraphExecutor::ClearResults

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2788 · function

```
void FPCGGraphExecutor::ClearResults()
```

AST · строки 2788–2815

```
2790 Ветка препроцессора — #if WITH_EDITOR
2791   Если (bDisableClearResults)
2793     Завершает вызов без значения
2799 Если (ScheduledTasks.IsEmpty())
2801   Записывает в NextTaskId значение 0
2803   Вызывает PerExecutionCache.Clear()
2807 Объявляет — PCG::TUniqueScopeLock WriteLock(TaskOutputsLock);
2809 Перебор — for (const TPair<FPCGTaskId, FOutputDataInfo>& TaskOutput : TaskOutputs)
2811   Вызывает TaskOutput.Value.DataCollection.ClearUsage(EPCGDataUsage::GraphExecutorTaskOutput)
2814 Вызывает TaskOutputs.Reset()
```

<a id="sym-568319"></a>

## FPCGGraphExecutor::GetPinIdsToDeactivate

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2817 · function

```
void FPCGGraphExecutor::GetPinIdsToDeactivate(FPCGTaskId TaskId,uint64 InactiveOutputPinBitmask,TArray<FPCGPinId> & InOutPinIds)
```

AST · строки 2817–2833

```
2819 Вызывает InOutPinIds.Reserve(InOutPinIds.Num() + FMath::CountBits64(InactiveOutputPinBitmask))
2821 Объявляет — int OutputPinIndex = 0;
2823 Цикл с условием — while (InactiveOutputPinBitmask != 0)
2825   Если (InactiveOutputPinBitmask & 1)
2827     Вызывает InOutPinIds.AddUnique(PCGPinIdHelpers::NodeIdAndPinIndexToPinId(TaskId, OutputPinIndex))
2830   Обновляет InactiveOutputPinBitmask операцией >>= с 1
2831   Операция — ++OutputPinIndex
```

<a id="sym-568320"></a>

## FPCGGraphExecutor::CullInactiveDownstreamNodes

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2835 · function

```
void FPCGGraphExecutor::CullInactiveDownstreamNodes(FPCGTaskId InCompletedTaskId,uint64 InInactiveOutputPinBitmask)
```

AST · строки 2835–2983

```
2837 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::CullInactiveDownstreamNodes)
2839 Объявляет — TArray<FPCGPinId> PinIdsToDeactivate;
2840 Вызывает GetPinIdsToDeactivate(InCompletedTaskId, InInactiveOutputPinBitmask, PinIdsToDeactivate)
2841 Вызывает check(!PinIdsToDeactivate.IsEmpty())
2843 Вызывает PCGGraphExecutionLogging::LogTaskCullingBegin(InCompletedTaskId, InInactiveOutputPinBitmask, PinIdsToDeactivate)
2845 Объявляет — TSet<FPCGTaskId> AllRemovedTasks;
2848 Объявляет — FTaskIds TasksToRemove;
2850 Если (PinIdsToDeactivate.Num() > 0)
2852   Объявляет — PCG::TScopeLock ScopeLock(TasksLock);
2853   Цикл с условием — while (!PinIdsToDeactivate.IsEmpty())
2855     Объявляет — const FPCGPinId PinId = PinIdsToDeactivate.Pop(EAllowShrinking::No);
2856     Объявляет — const FPCGTaskId PinTaskId = PCGPinIdHelpers::GetNodeIdFromPinId(PinId);
2858     Вызывает PCGGraphExecutionLogging::LogTaskCullingBeginLoop(PinTaskId, PCGPinIdHelpers::GetPinIndexFromPinId(PinId), PinIdsToDeactivate)
2859     Вызывает LogTaskStateNoLock()
2861     Объявляет — const TSet<FPCGTaskId>* Successors = TaskSuccessors.Find(PinTaskId);
2862     Если (!Successors)
2864       Переходит к следующей итерации — continue;
2867     Вызывает TasksToRemove.SetNum(0, EAllowShrinking::No)
2870     Перебор — for (const FPCGTaskId SuccessorTaskId : *Successors)
2874       Если (FPCGGraphTask* FoundTask = Tasks.Find(SuccessorTaskId))
2876         Объявляет — bool bDependencyExpressionBecameFalse;
2877         Вызывает FoundTask->PinDependency.DeactivatePin(PinId, bDependencyExpressionBecameFalse)
2879         Если (bDependencyExpressionBecameFalse)
2881           Вызывает TasksToRemove.AddUnique(SuccessorTaskId)
2884         Вызывает PCGGraphExecutionLogging::LogTaskCullingUpdatedPinDeps(SuccessorTaskId, FoundTask->PinDependency, bDependencyExpressionBecameFalse)
2889     Перебор — for (const FPCGTaskId RemovedTaskId : TasksToRemove)
2893       Объявляет — FPCGGraphTask& RemovedTask = Tasks[RemovedTaskId];
2895       Объявляет — const UPCGNode* Node = RemovedTask.Node;
2896       Объявляет — const int PinCount = Node ? Node->GetOutputPins().Num() : 0;
2901       Если (RemovedTask.IsGridLinkage())
2903         Объявляет — FPCGElementPtr ResolvedCookedElement;
2904         Объявляет — const IPCGElement* LinkageElement = RemovedTask.Element.Get();
2905         Если (!LinkageElement)
2907           Записывает в ResolvedCookedElement значение RemovedTask.CookedSettings->GetElement()
2908           Записывает в LinkageElement значение ResolvedCookedElement.Get()
2911         Если (ensure(LinkageElement && LinkageElement->IsGridLinkage()))
2913           Вызывает static_cast<const PCGGraphExecutor::FPCGGridLinkageElement*>(LinkageElement)->OnUpstreamLinkCulled(RemovedTask.ExecutionSource.Get())
2917       Если (PinCount > 0)
2920         Объявляет — const uint64 InactiveOutputPinBitmask = (1ULL << PinCount) - 1;
2923         Вызывает GetPinIdsToDeactivate(RemovedTaskId, InactiveOutputPinBitmask, PinIdsToDeactivate)
2925         Ветка препроцессора — #if WITH_EDITOR
2926           Вызывает SendInactivePinNotification(RemovedTask.Node, RemovedTask.GetStack(), InactiveOutputPinBitmask)
2931       Вызывает PinIdsToDeactivate.AddUnique(PCGPinIdHelpers::NodeIdToPinId(RemovedTaskId))
2934       Вызывает RemoveTaskFromInputSuccessorsNoLock(RemovedTaskId, RemovedTask.Inputs)
2937       Если (const TSet<FPCGTaskId>* SuccessorsOfRemovedTask = TaskSuccessors.Find(RemovedTaskId))
2939         Перебор — for (const FPCGTaskId SuccessorTaskId : *SuccessorsOfRemovedTask)
2941           Если (FPCGGraphTask* SuccessorTask = Tasks.Find(SuccessorTaskId))
2943             Цикл — for (int InputIndex = SuccessorTask->Inputs.Num() - 1; InputIndex >= 0; --InputIndex)
2945               Если (SuccessorTask->Inputs[InputIndex].TaskId == RemovedTaskId)
2947                 Вызывает SuccessorTask->Inputs.RemoveAtSwap(InputIndex, EAllowShrinking::No)
2957       Вызывает Tasks.Remove(RemovedTaskId)
2960     Вызывает AllRemovedTasks.Append(TasksToRemove)
2964 Если (AllRemovedTasks.Num() > 0)
2968   Объявляет — PCG::TUniqueScopeLock WriteLock(TaskOutputsLock);
2969   Перебор — for (const FPCGTaskId TaskId : AllRemovedTasks)
2971     Объявляет — FOutputDataInfo CullDataInfo;
2972     Записывает в CullDataInfo.RemainingSuccessorCount значение 0
2973     Записывает в CullDataInfo.bCulled значение true
2974     Вызывает TaskOutputs.Add(TaskId, MoveTemp(CullDataInfo))
2981   Вызывает QueueNextTasks(AllRemovedTasks.Array())
```

<a id="sym-568321"></a>

## FPCGGraphExecutor::SendInactivePinNotification

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2986 · function

```
void FPCGGraphExecutor::SendInactivePinNotification(const UPCGNode * InNode,const FPCGStack * InStack,uint64 InactiveOutputPinBitmask)
```

AST · строки 2986–2993

```
2988 Объявляет — const IPCGGraphExecutionSource* ExecutionSource = InStack ? InStack->GetRootSource() : nullptr;
2989 Если (ExecutionSource && InNode)
2991   Вызывает ExecutionSource->GetExecutionState().GetInspection().NotifyNodeDynamicInactivePins(InNode, InStack, InactiveOutputPinBitmask)
```

<a id="sym-568322"></a>

## FPCGGraphExecutor::AddReleasedContextForGC

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 2996 · function

```
void FPCGGraphExecutor::AddReleasedContextForGC(FPCGContext * InContext)
```

AST · строки 2996–3000

```
2998 Объявляет — PCG::TScopeLock ScopeLock(ReleasedContextLock);
2999 Вызывает ReleasedContextsForGC.Add(InContext)
```

<a id="sym-568323"></a>

## FPCGGraphExecutor::RemoveReleasedContextForGC

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3002 · function

```
void FPCGGraphExecutor::RemoveReleasedContextForGC(FPCGContext * InContext)
```

AST · строки 3002–3006

```
3004 Объявляет — PCG::TScopeLock ScopeLock(ReleasedContextLock);
3005 Вызывает ensure(ReleasedContextsForGC.Remove(InContext) > 0)
```

<a id="sym-568324"></a>

## FPCGGraphExecutor::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3008 · function

```
void FPCGGraphExecutor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 3008–3093

```
3010 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGraphExecutor::AddReferencedObjects)
3014 Объявляет — PCG::TSharedScopeLock ReadLock(TaskOutputsLock);
3015 Перебор — for (auto& OutputDataEntry : TaskOutputs)
3017   Вызывает OutputDataEntry.Value.DataCollection.AddReferences(Collector)
3022 Объявляет — PCG::TScopeLock ScopeLock(LiveTasksLock);
3023 Вызывает Algo::ForEach(ReadyTasks, [&Collector](auto& Task) { if (!Task.bHasDonePrepareForExecute) { check(!Task.Context); Task.TaskInput.AddReferences(Collector); } else if (Task.Context) { Task.Context->AddStructReferencedObjects(Collector); } })
3036 Объявляет — auto AddReferencesActiveTask = [&Collector](TSharedPtr<FPCGGraphActiveTask>& InActiveTask) { if (InActiveTask->bIsExecutingTask) { Collector.AddReferencedObjects(InActiveTask->ExecutingReferences); // @todo_pcg this is to allow referencing extra objects from the Context sub classes, should probably be part of the visiting pattern also if (InActiveTask->Context) { InActiveTask->Context->AddExtraStructReferencedObjects(Collector); } } else if (InActiveTask->Context) { InActiveTask->Context->AddStructReferencedObjects(Collector); } };
3053 Вызывает Algo::ForEach(ActiveTasks, AddReferencesActiveTask)
3054 Вызывает Algo::ForEach(ActiveTasksGameThreadOnly, AddReferencesActiveTask)
3055 Вызывает Algo::ForEach(PausedTasks, AddReferencesActiveTask)
3059 Объявляет — PCG::TScopeLock ScopeLock(CachingResultsLock);
3060 Вызывает Algo::ForEach(CachingResultsForGC, [&Collector](auto& CachingResult) { CachingResult.Value->Output.AddReferences(Collector); })
3069 Объявляет — PCG::TScopeLock ScopeLock(CollectGCReferenceTasksLock);
3070 Вызывает Algo::ForEach(CollectGCReferenceTasks, [&Collector](auto& Task) { if (Task->Context) { Task->Context->AddStructReferencedObjects(Collector); } })
3079 Вызывает PerExecutionCache.AddStructReferencedObjects(Collector)
3082 Объявляет — PCG::TScopeLock ScopeLock(ReleasedContextLock);
3083 Вызывает Algo::ForEach(ReleasedContextsForGC, [&Collector](FPCGContext* InContext) { if(ensure(InContext)) { InContext->AddStructReferencedObjects(Collector); } })
3092 Вызывает GraphCompiler.AddReferencedObjects(Collector)
```

<a id="sym-568325"></a>

## FPCGGraphExecutor::AddReferencedObjects::__anon7f27a8bf1702

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3024 · function

```
FPCGGraphExecutor::AddReferencedObjects::__anon7f27a8bf1702(auto& Task)
```

Лямбда AST · строки 3024–3034

```
3023 Захват лямбды — [&Collector]
3025 Если (!Task.bHasDonePrepareForExecute)
3027   Вызывает check(!Task.Context)
3028   Вызывает Task.TaskInput.AddReferences(Collector)
3030 Иначе
3030   Если (Task.Context)
3032     Вызывает Task.Context->AddStructReferencedObjects(Collector)
```

<a id="sym-568326"></a>

## FPCGGraphExecutor::AddReferencedObjects::__anon7f27a8bf1802

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3037 · function

```
FPCGGraphExecutor::AddReferencedObjects::__anon7f27a8bf1802(TSharedPtr<FPCGGraphActiveTask>& InActiveTask)
```

Лямбда AST · строки 3037–3051

```
3036 Захват лямбды — [&Collector]
3038 Если (InActiveTask->bIsExecutingTask)
3040   Вызывает Collector.AddReferencedObjects(InActiveTask->ExecutingReferences)
3042   Если (InActiveTask->Context)
3044     Вызывает InActiveTask->Context->AddExtraStructReferencedObjects(Collector)
3047 Иначе
3047   Если (InActiveTask->Context)
3049     Вызывает InActiveTask->Context->AddStructReferencedObjects(Collector)
```

<a id="sym-568327"></a>

## FPCGGraphExecutor::AddReferencedObjects::__anon7f27a8bf1902

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3061 · function

```
FPCGGraphExecutor::AddReferencedObjects::__anon7f27a8bf1902(auto& CachingResult)
```

Лямбда AST · строки 3061–3063

```
3060 Захват лямбды — [&Collector]
3062 Вызывает CachingResult.Value->Output.AddReferences(Collector)
```

<a id="sym-568328"></a>

## FPCGGraphExecutor::AddReferencedObjects::__anon7f27a8bf1a02

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3071 · function

```
FPCGGraphExecutor::AddReferencedObjects::__anon7f27a8bf1a02(auto& Task)
```

Лямбда AST · строки 3071–3076

```
3070 Захват лямбды — [&Collector]
3072 Если (Task->Context)
3074   Вызывает Task->Context->AddStructReferencedObjects(Collector)
```

<a id="sym-568329"></a>

## FPCGGraphExecutor::AddReferencedObjects::__anon7f27a8bf1b02

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3084 · function

```
FPCGGraphExecutor::AddReferencedObjects::__anon7f27a8bf1b02(FPCGContext* InContext)
```

Лямбда AST · строки 3084–3089

```
3083 Захват лямбды — [&Collector]
3085 Если (ensure(InContext))
3087   Вызывает InContext->AddStructReferencedObjects(Collector)
```

<a id="sym-568330"></a>

## FPCGGraphExecutor::GetFetchInputElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3095 · function

```
FPCGElementPtr FPCGGraphExecutor::GetFetchInputElement()
```

AST · строки 3095–3105

```
3097 Объявляет — PCG::TScopeLock Lock(DefaultElementsLock);
3099 Если (!FetchInputElementPtr)
3101   Записывает в FetchInputElementPtr значение MakeShared<FPCGFetchInputElement>()
3104 Возвращает FetchInputElementPtr
```

<a id="sym-568331"></a>

## FPCGGraphExecutor::GetPreGraphElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3107 · function

```
FPCGElementPtr FPCGGraphExecutor::GetPreGraphElement()
```

AST · строки 3107–3117

```
3109 Объявляет — PCG::TScopeLock Lock(DefaultElementsLock);
3111 Если (!PreGraphElementPtr)
3113   Записывает в PreGraphElementPtr значение MakeShared<FPCGPreGraphElement>()
3116 Возвращает PreGraphElementPtr
```

<a id="sym-568332"></a>

## FPCGGraphExecutor::LogTaskStateNoLock

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3119 · function

```
void FPCGGraphExecutor::LogTaskStateNoLock() const
```

AST · строки 3119–3128

```
3121 Ветка препроцессора — #if WITH_EDITOR
3122   Если (PCGGraphExecutionLogging::CullingLogEnabled())
3124     Вызывает UE_LOGF(LogPCG, Log, "\tDORMANT (FPCGGraphExecutor::Tasks):")
3125     Вызывает PCGGraphExecutionLogging::LogGraphTasks(Tasks, &TaskSuccessors)
```

<a id="sym-568333"></a>

## FPCGGraphExecutor::ScheduleDebugWithTaskCallback

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3132 · function

```
FPCGTaskId FPCGGraphExecutor::ScheduleDebugWithTaskCallback(UPCGComponent * InComponent,TFunction<void (FPCGTaskId,const UPCGNode *,const FPCGDataCollection &)> TaskCompleteCallback)
```

AST · строки 3132–3182

```
3134 Вызывает ensure(bDebugKeepIntermediateResults)
3136 Вызывает check(InComponent)
3137 Объявляет — FPCGTaskId FinalTaskID = Schedule(InComponent, {});
3138 Записывает в InComponent->CurrentGenerationTask значение FinalTaskID
3140 Объявляет — const bool bNonPartitionedComponent = !InComponent->IsLocalComponent() && !InComponent->IsPartitioned();
3141 Объявляет — const uint32 GenerationGridSize = bNonPartitionedComponent ? PCGHiGenGrid::UninitializedGridSize() : InComponent->GetGenerationGridSize();
3143 Объявляет — FPCGStackContext DummyStackContext;
3144 Объявляет — TArray<FPCGGraphTask> CompiledTasks = GraphCompiler.GetCompiledTasks(InComponent->GetGraph(), GenerationGridSize, DummyStackContext, /*bIsTopGraph=*/true);
3145 Вызывает CompiledTasks.Pop()
3148 Объявляет — TArray<FPCGTaskId> FinalDependencies;
3149 Вызывает FinalDependencies.Reserve(CompiledTasks.Num() + 1)
3150 Вызывает FinalDependencies.Add(FinalTaskID)
3152 Перебор — for (const FPCGGraphTask& CompiledTask : CompiledTasks)
3155   Объявляет — FPCGTaskId CaptureTaskId = ScheduleGeneric([this, TaskCompleteCallback, CompiledTask] { // If the task was dynamically culled it produced no output — skip the callback. { PCG::TSharedScopeLock ReadLock(TaskOutputsLock); const FOutputDataInfo* OutputDataInfo = TaskOutputs.Find(CompiledTask.NodeId); if (OutputDataInfo && OutputDataInfo->bCulled) { return true; } } FPCGDataCollection TaskOutputData; if (CompiledTask.Node && GetOutputData(CompiledTask.NodeId, TaskOutputData)) { TaskCompleteCallback(CompiledTask.NodeId, CompiledTask.Node, TaskOutputData); } return true; }, InComponent, {CompiledTask.NodeId});
3177   Вызывает FinalDependencies.Add(CaptureTaskId)
3181 Возвращает ScheduleGeneric([] { return true; }, InComponent, FinalDependencies)
```

<a id="sym-568334"></a>

## FPCGGraphExecutor::ScheduleDebugWithTaskCallback::__anon7f27a8bf1c02

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3156 · function

```
FPCGGraphExecutor::ScheduleDebugWithTaskCallback::__anon7f27a8bf1c02
```

Лямбда AST · строки 3156–3174

```
3155 Захват лямбды — [this, TaskCompleteCallback, CompiledTask]
3159 Объявляет — PCG::TSharedScopeLock ReadLock(TaskOutputsLock);
3160 Объявляет — const FOutputDataInfo* OutputDataInfo = TaskOutputs.Find(CompiledTask.NodeId);
3161 Если (OutputDataInfo && OutputDataInfo->bCulled)
3163   Возвращает true
3167 Объявляет — FPCGDataCollection TaskOutputData;
3168 Если (CompiledTask.Node && GetOutputData(CompiledTask.NodeId, TaskOutputData))
3170   Вызывает TaskCompleteCallback(CompiledTask.NodeId, CompiledTask.Node, TaskOutputData)
3173 Возвращает true
```

<a id="sym-568335"></a>

## FPCGGraphExecutor::ScheduleDebugWithTaskCallback::__anon7f27a8bf1d02

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3181 · function

```
FPCGGraphExecutor::ScheduleDebugWithTaskCallback::__anon7f27a8bf1d02
```

Лямбда AST · строки 3181–3181

```
3181 Захват лямбды — []
3181 Возвращает true
```

<a id="sym-568336"></a>

## FPCGGraphExecutor::NotifyGraphChanged

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3184 · function

```
void FPCGGraphExecutor::NotifyGraphChanged(UPCGGraph * InGraph,EPCGChangeType ChangeType)
```

Передаёт управление GraphCompiler.NotifyGraphChanged с аргументами InGraph, ChangeType. Сам вызов записан как отдельная инструкция.

AST · строки 3184–3187

```
3186 Вызывает GraphCompiler.NotifyGraphChanged(InGraph, ChangeType)
```

<a id="sym-568337"></a>

## FPCGGraphExecutor::UpdateGenerationNotification

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3189 · function

```
void FPCGGraphExecutor::UpdateGenerationNotification()
```

AST · строки 3189–3261

```
3192 Если (IsRunningCommandlet())
3194   Завершает вызов без значения
3198 Если (!bIsStandaloneGraphExecutor && (!World || (World->IsGameWorld() && GEditor && !GEditor->IsSimulateInEditorInProgress())))
3200   Завершает вызов без значения
3203 Объявляет — const int32 RemainingTaskNum = GetNonScheduledRemainingTaskCount();
3204 Объявляет — const bool bPaused = PCGSystemSwitches::CVarPausePCGExecution.GetValueOnAnyThread();
3205 Если (RemainingTaskNum == 0 || bPaused)
3208   Если (GenerationProgressLastTaskNum != 0)
3211     Записывает в GenerationProgressNotificationStartTime значение FPlatformTime::Seconds()
3214   Если (bPaused || (FPlatformTime::Seconds() - GenerationProgressNotificationStartTime) > PCGGraphExecutor::CVarEditorNotificationDelayInSeconds.GetValueOnAnyThread())
3216     Вызывает ReleaseGenerationNotification()
3218   Иначе
3218     Если (GenerationProgressNotification.IsValid())
3220       Вызывает GenerationProgressNotification.Pin()->Update(0)
3223   Записывает в GenerationProgressLastTaskNum значение 0
3224   Завершает вызов без значения
3228 Если (!GenerationProgressNotification.IsValid() && bAnyNonRuntimeGenComponentScheduled)
3231   Если (GenerationProgressLastTaskNum == 0)
3234     Записывает в GenerationProgressNotificationStartTime значение FPlatformTime::Seconds()
3237   Если ((FPlatformTime::Seconds() - GenerationProgressNotificationStartTime) > PCGGraphExecutor::CVarEditorNotificationDelayInSeconds.GetValueOnAnyThread())
3239     Записывает в GenerationProgressNotificationStartTime значение 0.0
3241     Объявляет — IPCGEditorModule* EditorModule = IPCGEditorModule::Get();
3242     Если (!EditorModule)
3244       Завершает вызов без значения
3247     Записывает в GenerationProgressNotification значение EditorModule->CreateProgressNotification(GetNotificationTextFormat(), /*bCanCancel=*/true)
3248     Если (GenerationProgressNotification.IsValid())
3250       Вызывает GenerationProgressNotification.Pin()->OnCancelTasks().AddRaw(this, &FPCGGraphExecutor::OnNotificationCancel)
3255 Если (GenerationProgressNotification.IsValid())
3257   Вызывает GenerationProgressNotification.Pin()->Update(RemainingTaskNum)
3260 Записывает в GenerationProgressLastTaskNum значение RemainingTaskNum
```

<a id="sym-568338"></a>

## FPCGGraphExecutor::ReleaseGenerationNotification

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3263 · function

```
void FPCGGraphExecutor::ReleaseGenerationNotification()
```

AST · строки 3263–3275

```
3265 Если (GenerationProgressNotification.IsValid())
3267   Вызывает GenerationProgressNotification.Pin()->OnCancelTasks().RemoveAll(this)
3268   Если (IPCGEditorModule* EditorModule = IPCGEditorModule::Get())
3270     Вызывает EditorModule->ReleaseProgressNotification(GenerationProgressNotification)
3272   Записывает в GenerationProgressNotification значение nullptr
3274 Записывает в GenerationProgressNotificationStartTime значение 0.0
```

<a id="sym-568339"></a>

## FPCGGraphExecutor::OnNotificationCancel

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3277 · function

```
void FPCGGraphExecutor::OnNotificationCancel()
```

AST · строки 3277–3285

```
3279 Вызывает ReleaseGenerationNotification()
3281 Если (IPCGBaseSubsystem* PCGSubsystem = GetSubsystem())
3283   Вызывает PCGSubsystem->CancelAllGeneration()
```

<a id="sym-568340"></a>

## FPCGGraphExecutor::GetNotificationTextFormat

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3287 · function

```
FTextFormat FPCGGraphExecutor::GetNotificationTextFormat()
```

AST · строки 3287–3290

```
3289 Возвращает NSLOCTEXT("PCG", "PCGGenerationNotificationFormat", "Executing PCG {0}|plural(one=Task,other=Tasks)")
```

<a id="sym-568341"></a>

## FPCGPreGraphElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3294 · function

```
bool FPCGPreGraphElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 3294–3338

```
3296 Вызывает check(Context)
3298 Вызывает check(IsInGameThread())
3299 Объявляет — const bool bIsValid = Context->ExecutionSource.IsValid();
3300 Объявляет — IPCGGraphExecutionSource* ExecutionSource = Context->ExecutionSource.Get();
3303 Если (!ExecutionSource)
3306   Записывает в Context->OutputData.bCancelExecution значение !bIsValid
3307   Возвращает true
3311 Вызывает PCG_EXECUTION_CACHE_VALIDATION_CREATE_SCOPE(ExecutionSource)
3312 Вызывает ExecutionSource->GetExecutionState().ExecutePreGraph(Context)
3316 Объявляет — const UPCGGraphInterface* Graph = GraphOverride.Get();
3318 Если (!Graph)
3320   Записывает в Graph значение ExecutionSource->GetExecutionState().GetGraphInstance()
3323 Если (!Graph)
3325   Записывает в Graph значение ExecutionSource->GetExecutionState().GetGraph()
3328 Если (const UPCGUserParametersData* UserParametersData = Graph ? Graph->ConstructUserParametersData(Context) : nullptr)
3330   Объявляет — FPCGTaggedData& TaggedData = Context->OutputData.TaggedData.Emplace_GetRef();
3331   Записывает в TaggedData.Data значение UserParametersData
3332   Вызывает TaggedData.Tags.Add(PCG::Private::UserParameterTagData)
3334   Записывает в TaggedData.bPinlessData значение true
3337 Возвращает true
```

<a id="sym-568342"></a>

## FPCGFetchInputElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3340 · function

```
bool FPCGFetchInputElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 3340–3434

```
3342 Вызывает check(Context)
3344 Записывает в Context->OutputData значение Context->InputData
3347 Объявляет — const bool bIsValid = Context->ExecutionSource.IsValid();
3348 Объявляет — UPCGComponent* Component = Cast<UPCGComponent>(Context->ExecutionSource.Get());
3351 Если (!Component)
3354   Записывает в Context->OutputData.bCancelExecution значение !bIsValid
3355   Возвращает true
3358 Ветка препроцессора — #if WITH_EDITOR
3359   Вызывает check(Component->IsGenerationInProgress())
3362 Вызывает check(Context->Node)
3365 Если (const UPCGGraph* Graph = Context->Node->GetGraph())
3367   Если (!Graph->HasDefaultConstructedInputs())
3369     Возвращает true
3373 Если (Context->Node->IsOutputPinConnected(PCGPinConstants::DefaultInputLabel))
3375   Если (UPCGData* PCGData = Component->GetPCGData())
3377     Объявляет — FPCGTaggedData& TaggedData = Context->OutputData.TaggedData.Emplace_GetRef();
3378     Записывает в TaggedData.Data значение PCGData
3379     Записывает в TaggedData.Pin значение PCGPinConstants::DefaultInputLabel
3383 Если (Context->Node->IsOutputPinConnected(PCGInputOutputConstants::DefaultInputLabel))
3385   Если (UPCGData* InputPCGData = Component->GetInputPCGData())
3387     Объявляет — FPCGTaggedData& TaggedData = Context->OutputData.TaggedData.Emplace_GetRef();
3388     Записывает в TaggedData.Data значение InputPCGData
3389     Записывает в TaggedData.Pin значение PCGInputOutputConstants::DefaultInputLabel
3393 Если (Context->Node->IsOutputPinConnected(PCGInputOutputConstants::DefaultActorLabel))
3395   Если (UPCGData* ActorPCGData = Component->GetActorPCGData())
3397     Объявляет — FPCGTaggedData& TaggedData = Context->OutputData.TaggedData.Emplace_GetRef();
3398     Записывает в TaggedData.Data значение ActorPCGData
3399     Записывает в TaggedData.Pin значение PCGInputOutputConstants::DefaultActorLabel
3403 Если (Context->Node->IsOutputPinConnected(PCGInputOutputConstants::DefaultLandscapeLabel))
3405   Если (UPCGData* LandscapePCGData = Component->GetLandscapePCGData())
3407     Объявляет — FPCGTaggedData& TaggedData = Context->OutputData.TaggedData.Emplace_GetRef();
3408     Записывает в TaggedData.Data значение LandscapePCGData
3409     Записывает в TaggedData.Pin значение PCGInputOutputConstants::DefaultLandscapeLabel
3413 Если (Context->Node->IsOutputPinConnected(PCGInputOutputConstants::DefaultLandscapeHeightLabel))
3415   Если (UPCGData* LandscapeHeightPCGData = Component->GetLandscapeHeightPCGData())
3417     Объявляет — FPCGTaggedData& TaggedData = Context->OutputData.TaggedData.Emplace_GetRef();
3418     Записывает в TaggedData.Data значение LandscapeHeightPCGData
3419     Записывает в TaggedData.Pin значение PCGInputOutputConstants::DefaultLandscapeHeightLabel
3423 Если (Context->Node->IsOutputPinConnected(PCGInputOutputConstants::DefaultOriginalActorLabel))
3425   Если (UPCGData* OriginalActorPCGData = Component->GetOriginalActorPCGData())
3427     Объявляет — FPCGTaggedData& TaggedData = Context->OutputData.TaggedData.Emplace_GetRef();
3428     Записывает в TaggedData.Data значение OriginalActorPCGData
3429     Записывает в TaggedData.Pin значение PCGInputOutputConstants::DefaultOriginalActorLabel
3433 Возвращает true
```

<a id="sym-568343"></a>

## FPCGPreGraphElement::FPCGPreGraphElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3436 · function

```
FPCGPreGraphElement::FPCGPreGraphElement(const UPCGGraphInterface * InGraphOverride)
```

AST · строки 3436–3439

```
3437 Инициализирует — : GraphOverride(InGraphOverride)
3438 Пустое тело функции.
```

<a id="sym-568344"></a>

## FPCGGenericElement::FPCGGenericElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3441 · function

```
FPCGGenericElement::FPCGGenericElement(TFunction<bool (FPCGContext *)> InOperation,const FContextAllocator & InContextAllocator)
```

AST · строки 3441–3445

```
3442 Инициализирует — : Operation(InOperation) , ContextAllocator(InContextAllocator)
3444 Пустое тело функции.
```

<a id="sym-568345"></a>

## FPCGGenericElement::FPCGGenericElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3447 · function

```
FPCGGenericElement::FPCGGenericElement(TFunction<bool (FPCGContext *)> InOperation,TFunction<void (FPCGContext *)> InAbortOperation,const FContextAllocator & InContextAllocator)
```

AST · строки 3447–3452

```
3448 Инициализирует — : Operation(InOperation) , AbortOperation(InAbortOperation) , ContextAllocator(InContextAllocator)
3451 Пустое тело функции.
```

<a id="sym-568346"></a>

## FPCGGenericElement::FPCGGenericElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3454 · function

```
FPCGGenericElement::FPCGGenericElement(TFunction<bool (FPCGContext *)> InOperation,TFunction<void (FPCGContext *)> InAbortOperation,bool bInSupportBasePointDataInput,const FContextAllocator & InContextAllocator)
```

AST · строки 3454–3460

```
3455 Инициализирует — : Operation(InOperation) , AbortOperation(InAbortOperation) , bSupportBasePointDataInput(bInSupportBasePointDataInput) , ContextAllocator(InContextAllocator)
3459 Пустое тело функции.
```

<a id="sym-568347"></a>

## FPCGGenericElement::FPCGGenericElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3462 · function

```
FPCGGenericElement::FPCGGenericElement(TFunction<bool (FPCGContext *)> InOperation,TFunction<void (FPCGContext *)> InAbortOperation,bool bInSupportBasePointDataInput,bool bInCanExecuteOnlyOnMainThread,const FContextAllocator & InContextAllocator)
```

AST · строки 3462–3469

```
3463 Инициализирует — : Operation(InOperation) , AbortOperation(InAbortOperation) , bSupportBasePointDataInput(bInSupportBasePointDataInput) , bCanExecuteOnlyOnMainThread(bInCanExecuteOnlyOnMainThread) , ContextAllocator(InContextAllocator)
3468 Пустое тело функции.
```

<a id="sym-568348"></a>

## FPCGGenericElement::Initialize

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3471 · function

```
FPCGContext * FPCGGenericElement::Initialize(const FPCGInitializeElementParams & InParams)
```

AST · строки 3471–3478

```
3473 Вызывает check(ContextAllocator)
3474 Объявляет — FPCGContext* Context = ContextAllocator(InParams);
3475 Вызывает Context->InitFromParams(InParams)
3477 Возвращает Context
```

<a id="sym-568349"></a>

## FPCGGenericElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3480 · function

```
bool FPCGGenericElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 3480–3484

```
3482 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGenericElement::Execute)
3483 Возвращает Operation && Operation(Context)
```

<a id="sym-568350"></a>

## FPCGGenericElement::AbortInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3486 · function

```
void FPCGGenericElement::AbortInternal(FPCGContext * Context) const
```

AST · строки 3486–3493

```
3488 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGenericElement::Abort)
3489 Если (AbortOperation)
3491   Вызывает AbortOperation(Context)
```

<a id="sym-568351"></a>

## PCGGraphExecutor::FPCGGridLinkageElement::operator ==

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3498 · function

```
bool PCGGraphExecutor::FPCGGridLinkageElement::operator ==(const FPCGGridLinkageElement & Other) const
```

AST · строки 3498–3501

```
3500 Возвращает FromGrid == Other.FromGrid && ToGrid == Other.ToGrid && ResourceKey == Other.ResourceKey
```

<a id="sym-568352"></a>

## PCGGraphExecutor::FPCGGridLinkageElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3504 · function

```
bool PCGGraphExecutor::FPCGGridLinkageElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Возвращает результат PCGSystemSwitches::CVarPassGPUDataThroughGridLinks.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3504–3507

```
3506 Возвращает PCGSystemSwitches::CVarPassGPUDataThroughGridLinks.GetValueOnAnyThread()
```

<a id="sym-568353"></a>

## PCGGraphExecutor::FPCGGridLinkageElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3509 · function

```
bool PCGGraphExecutor::FPCGGridLinkageElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 3509–3521

```
3511 Вызывает check(InContext)
3512 Объявляет — FPCGGridLinkageContext* Context = static_cast<FPCGGridLinkageContext*>(InContext);
3514 Возвращает ExecuteGridLinkage( GenerationGrid, FromGrid, ToGrid, ResourceKey, UpstreamPinLabel, Context)
```

<a id="sym-568354"></a>

## PCGGraphExecutor::ExecuteGridLinkage

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3523 · function

```
bool PCGGraphExecutor::ExecuteGridLinkage(uint32 InGenerationGrid,uint32 InFromGrid,uint32 InToGrid,const FString & InResourceKey,FName InUpstreamPinLabel,FPCGGridLinkageContext * InContext)
```

AST · строки 3523–3692

```
3531 Вызывает check(InContext)
3532 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGGraphExecutor::ExecuteGridLinkage)
3534 Объявляет — const IPCGGraphExecutionSource* ExecutionSource = InContext->ExecutionSource.Get();
3535 Если (!ExecutionSource)
3538   Возвращает true
3541 Объявляет — const IPCGGraphExecutionState& ExecutionState = InContext->ExecutionSource->GetExecutionState();
3544 Если (!ExecutionState.GetGraph()->IsHierarchicalGenerationEnabled() || !ensure(PCGHiGenGrid::IsValidGridSize(InFromGrid) || InFromGrid == PCGHiGenGrid::UnboundedGridSize()))
3547   Записывает в InContext->OutputData значение InContext->InputData
3548   Возвращает true
3552 Если (InFromGrid < InToGrid)
3554   Ветка препроцессора — #if WITH_EDITOR
3555     Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
3559       Если (InToGrid == PCGHiGenGrid::UnboundedGridSize())
3561         Вызывает PCGEditorModule->GetNodeVisualLogsMutable().Log( *InContext->GetStack(), ELogVerbosity::Error, FText::Format( NSLOCTEXT("PCGGraphCompiler", "InvalidLinkageToUnbounded", "Could not read data across grid levels - cannot read from grid size {0} to Unbounded domain."), InFromGrid, InToGrid))
3569       Иначе
3571         Вызывает PCGEditorModule->GetNodeVisualLogsMutable().Log( *InContext->GetStack(), ELogVerbosity::Error, FText::Format( NSLOCTEXT("PCGGraphCompiler", "InvalidLinkageInvalidGridSizes", "Could not read data across grid levels - origin grid size {0} must be greater than destination grid size {1}. Graph default grid size may need increasing."), InFromGrid, InToGrid))
3582   Возвращает true
3585 Если (InFromGrid == InGenerationGrid && InFromGrid != InToGrid)
3587   Объявляет — FPCGDataCollection Data;
3590   Записывает в Data.TaggedData значение InContext->InputData.GetInputsByPin(InUpstreamPinLabel)
3592   Вызывает PCGGraphExecutionLogging::LogGridLinkageTaskExecuteStore(InContext, InGenerationGrid, InFromGrid, InToGrid, InResourceKey, Data.TaggedData.Num())
3594   Вызывает ExecutionState.StoreOutputDataForPin(InResourceKey, Data)
3596 Иначе
3596   Если (InToGrid == InGenerationGrid && InFromGrid != InToGrid)
3598     Вызывает PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieve(InContext, InGenerationGrid, InFromGrid, InToGrid, InResourceKey)
3600     Объявляет — IPCGGraphExecutionSource* ExecSourceWithData = nullptr;
3602     Если (InFromGrid == PCGHiGenGrid::UnboundedGridSize())
3604       Записывает в ExecSourceWithData значение ExecutionState.GetOriginalSource()
3606     Иначе
3606       Если (const IPCGGraphExecutionSource* OriginalSource = ExecutionState.GetOriginalSource())
3608         Объявляет — const FPCGGridDescriptor GridDescriptor = OriginalSource->GetExecutionState().GetGridDescriptor(InFromGrid);
3611         Объявляет — const FIntVector CellCoords = UPCGActorHelpers::GetCellCoord(ExecutionState.GetTransform().GetLocation(), GridDescriptor.GetGridSize(), GridDescriptor.Is2DGrid());
3613         Записывает в ExecSourceWithData значение ExecutionState.GetLocalSource(GridDescriptor, CellCoords)
3616     Если (!ExecSourceWithData)
3621       Вызывает PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveNoLocalSource(InContext, InResourceKey)
3622       Возвращает true
3626     Если (const FPCGDataCollection* Data = ExecSourceWithData->GetExecutionState().RetrieveOutputDataForPin(InResourceKey))
3628       Вызывает PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveSuccess(InContext, ExecSourceWithData, InResourceKey, Data->TaggedData.Num())
3629       Записывает в InContext->OutputData значение *Data
3634       Перебор — for (FPCGTaggedData& TaggedData : InContext->OutputData.TaggedData)
3636         Записывает в TaggedData.Pin значение InUpstreamPinLabel
3639       Возвращает true
3644     Если (ExecSourceWithData->GetExecutionState().IsGenerating())
3646       Вызывает PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveWaitOnScheduledGraph(InContext, ExecSourceWithData, InResourceKey)
3650       Записывает в InContext->bIsPaused значение true
3653       Объявляет — FPCGTaskId GenerationTask = ExecSourceWithData->GetExecutionState().GetGenerationTaskId();
3654       Если (ensure(GenerationTask != InvalidPCGTaskId))
3656         Вызывает InContext->DynamicDependencies.Add(GenerationTask)
3659       Возвращает false
3663     Если (!InContext->bScheduledGraph)
3665       Вызывает PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveScheduleGraph(InContext, ExecSourceWithData, InResourceKey)
3668       Объявляет — IPCGGraphExecutionState::FGenerateParams Params;
3669       Записывает в Params.bEvenIfAlreadyGenerated значение true
3670       Объявляет — const FPCGTaskId GraphTaskId = ExecSourceWithData->GetExecutionState().Generate(Params);
3673       Вызывает InContext->DynamicDependencies.Add(GraphTaskId)
3674       Записывает в InContext->bScheduledGraph значение true
3675       Записывает в InContext->bIsPaused значение true
3676       Возвращает false
3678     Иначе
3681       Вызывает PCGGraphExecutionLogging::LogGridLinkageTaskExecuteRetrieveNoData(InContext, ExecSourceWithData, InResourceKey)
3682       Возвращает true
3685   Иначе
3688     Записывает в InContext->OutputData значение InContext->InputData
3691 Возвращает true
```

<a id="sym-568355"></a>

## PCGGraphExecutor::FPCGGridLinkageElement::OnUpstreamLinkCulled

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3694 · function

```
void PCGGraphExecutor::FPCGGridLinkageElement::OnUpstreamLinkCulled(IPCGGraphExecutionSource * InExecutionSource) const
```

AST · строки 3694–3717

```
3696 Если (!InExecutionSource)
3698   Завершает вызов без значения
3701 Объявляет — const IPCGGraphExecutionState& ExecutionState = InExecutionSource->GetExecutionState();
3704 Если (!ExecutionState.GetGraph()->IsHierarchicalGenerationEnabled() || !ensure(PCGHiGenGrid::IsValidGridSize(FromGrid) || FromGrid == PCGHiGenGrid::UnboundedGridSize()))
3707   Завершает вызов без значения
3710 Если (FromGrid == GenerationGrid && FromGrid != ToGrid)
3712   Объявляет — FPCGDataCollection EmptyData;
3713   Вызывает PCGGraphExecutionLogging::LogGridLinkageTaskStoreNullDataOnCulled(InExecutionSource, GenerationGrid, FromGrid, ToGrid, ResourceKey)
3715   Вызывает ExecutionState.StoreOutputDataForPin(ResourceKey, EmptyData)
```

<a id="sym-568356"></a>

## UPCGGridLinkageSettings::UPCGGridLinkageSettings

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3720 · function

```
UPCGGridLinkageSettings::UPCGGridLinkageSettings()
```

AST · строки 3720–3725

```
3722 Ветка препроцессора — #if WITH_EDITOR
3723   Записывает в bExposeToLibrary значение false
```

<a id="sym-568357"></a>

## UPCGGridLinkageSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.cpp, строка 3727 · function

```
FPCGElementPtr UPCGGridLinkageSettings::CreateElement() const
```

AST · строки 3727–3736

```
3729 Объявляет — const UPCGPin* ResolvedUpstreamPin = nullptr;
3731 Объявляет — FGCScopeGuard Guard;
3732 Записывает в ResolvedUpstreamPin значение UpstreamPin.Get()
3735 Возвращает MakeShared<PCGGraphExecutor::FPCGGridLinkageElement>(FromGrid, ToGrid, GenerationGrid, ResourceKey, ResolvedUpstreamPin)
```

<a id="sym-568358"></a>

## PCGGraphExecutor::ClearAsyncFlags

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 43 · prototype

```
void PCGGraphExecutor::ClearAsyncFlags(TSet<TObjectPtr<UObject>> & AsyncObjects)
```

[Разбор связанной реализации](symbols-0569.md#sym-568235)

<a id="sym-568359"></a>

## FPCGGraphExecutor::FPCGGraphExecutor

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 50 · prototype

```
FPCGGraphExecutor::FPCGGraphExecutor()
```

[Разбор связанной реализации](symbols-0569.md#sym-568241)

Комментарий исходника

```
Default constructor used by unittests
```

<a id="sym-568360"></a>

## FPCGGraphExecutor::FPCGGraphExecutor

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 51 · prototype

```
FPCGGraphExecutor::FPCGGraphExecutor(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0569.md#sym-568242)

<a id="sym-568361"></a>

## FPCGGraphExecutor::~FPCGGraphExecutor

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 52 · prototype

```
FPCGGraphExecutor::~FPCGGraphExecutor()
```

[Разбор связанной реализации](symbols-0569.md#sym-568243)

<a id="sym-568362"></a>

## FPCGGraphExecutor::Compile

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 55 · prototype

```
void FPCGGraphExecutor::Compile(UPCGGraph * InGraph)
```

[Разбор связанной реализации](symbols-0569.md#sym-568244)

Комментарий исходника

```
Compile (and cache) a graph for later use. This call is threadsafe
```

<a id="sym-568363"></a>

## FPCGGraphExecutor::Schedule

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 58 · prototype

```
FPCGTaskId FPCGGraphExecutor::Schedule(IPCGGraphExecutionSource * InExecutionSource,const TArray<FPCGTaskId> & TaskDependency=TArray<FPCGTaskId> (),const FPCGStack * InFromStack=nullptr)
```

[Разбор связанной реализации](symbols-0569.md#sym-568245)

Комментарий исходника

```
Schedules the execution of a given graph with specified inputs. This call is threadsafe
```

<a id="sym-568364"></a>

## FPCGGraphExecutor::ScheduleGraph

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 61 · prototype

```
FPCGTaskId FPCGGraphExecutor::ScheduleGraph(const FPCGScheduleGraphParams & InParams)
```

[Разбор связанной реализации](symbols-0569.md#sym-568247)

Комментарий исходника

```
Schedules the execution of a given graph with specified inputs. This call is threadsafe
```

<a id="sym-568365"></a>

## FPCGGraphExecutor::Schedule

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 63 · prototype

```
FPCGTaskId FPCGGraphExecutor::Schedule(UPCGGraph * Graph,IPCGGraphExecutionSource * InExecutionSource,FPCGElementPtr PreGraphElement,FPCGElementPtr InputElement,const TArray<FPCGTaskId> & TaskDependency,const FPCGStack * InFromStack,bool bAllowHierarchicalGeneration)
```

[Разбор связанной реализации](symbols-0569.md#sym-568246)

<a id="sym-568366"></a>

## FPCGGraphExecutor::Cancel

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 73 · prototype

```
TArray<IPCGGraphExecutionSource * > FPCGGraphExecutor::Cancel(IPCGGraphExecutionSource * InExecutionSource)
```

[Разбор связанной реализации](symbols-0569.md#sym-568248)

Комментарий исходника

```
Cancels all tasks originating from the given component
```

<a id="sym-568367"></a>

## FPCGGraphExecutor::Cancel

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 76 · prototype

```
TArray<IPCGGraphExecutionSource * > FPCGGraphExecutor::Cancel(UPCGGraph * InGraph)
```

[Разбор связанной реализации](symbols-0569.md#sym-568250)

Комментарий исходника

```
Cancels all tasks running a given graph
```

<a id="sym-568368"></a>

## FPCGGraphExecutor::CancelAll

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 79 · prototype

```
TArray<IPCGGraphExecutionSource * > FPCGGraphExecutor::CancelAll()
```

[Разбор связанной реализации](symbols-0569.md#sym-568252)

Комментарий исходника

```
Cancels all tasks
```

<a id="sym-568369"></a>

## FPCGGraphExecutor::IsGraphCurrentlyExecuting

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 82 · prototype

```
bool FPCGGraphExecutor::IsGraphCurrentlyExecuting(const UPCGGraph * InGraph)
```

[Разбор связанной реализации](symbols-0569.md#sym-568259)

Комментарий исходника

```
Returns true if any task is scheduled or executing for the given graph.
```

<a id="sym-568370"></a>

## FPCGGraphExecutor::IsAnyGraphCurrentlyExecuting

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 85 · prototype

```
bool FPCGGraphExecutor::IsAnyGraphCurrentlyExecuting() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568261)

Комментарий исходника

```
Returns true if any task is scheduled or executing for any graph
```

<a id="sym-568371"></a>

## FPCGGraphExecutor::ScheduleGeneric

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 88 · prototype

```
FPCGTaskId FPCGGraphExecutor::ScheduleGeneric(const FPCGScheduleGenericParams & Params)
```

[Разбор связанной реализации](symbols-0569.md#sym-568264)

Комментарий исходника

```
General job scheduling
```

<a id="sym-568372"></a>

## FPCGGraphExecutor::ScheduleGeneric

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 91 · prototype

```
FPCGTaskId FPCGGraphExecutor::ScheduleGeneric(TFunction<bool ()> InOperation,IPCGGraphExecutionSource * InExecutionSource,const TArray<FPCGTaskId> & TaskExecutionDependencies)
```

[Разбор связанной реализации](symbols-0569.md#sym-568265)

Комментарий исходника

```
Back compatibility function. Use ScheduleGenericWithContext or ScheduleGeneric taking a FPCGScheduleGenericParams
```

<a id="sym-568373"></a>

## FPCGGraphExecutor::ScheduleGeneric

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 92 · prototype

```
FPCGTaskId FPCGGraphExecutor::ScheduleGeneric(TFunction<bool ()> InOperation,TFunction<void ()> InAbortOperation,IPCGGraphExecutionSource * InExecutionSource,const TArray<FPCGTaskId> & TaskExecutionDependencies)
```

[Разбор связанной реализации](symbols-0569.md#sym-568266)

<a id="sym-568374"></a>

## FPCGGraphExecutor::ScheduleGenericWithContext

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 102 · prototype

```
FPCGTaskId FPCGGraphExecutor::ScheduleGenericWithContext(TFunction<bool (FPCGContext *)> InOperation,IPCGGraphExecutionSource * InExecutionSource,const TArray<FPCGTaskId> & TaskExecutionDependencies,const TArray<FPCGTaskId> & TaskDataDependencies,bool bSupportBasePointDataInput=false)
```

[Разбор связанной реализации](symbols-0569.md#sym-568270)

Комментарий исходника

```
General job scheduling
 @param InOperation:                Callback that takes a Context as argument and returns true if the task is done, false otherwise
 @param InExecutionSource:          Execution source associated with this task. Can be null.
 @param TaskExecutionDependencies:  Task will wait on these tasks to execute and won't take their output data as input.
 @param TaskDataDependencies:       Task will wait on these tasks to execute and will take their output data as input.
 @param bSupportBasePointDataInput: When true, generic element will not convert input to UPCGPointData, this is false by default to preserver backward compatibility.
```

<a id="sym-568375"></a>

## FPCGGraphExecutor::ScheduleGenericWithContext

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 112 · prototype

```
FPCGTaskId FPCGGraphExecutor::ScheduleGenericWithContext(TFunction<bool (FPCGContext *)> InOperation,TFunction<void (FPCGContext *)> InAbortOperation,IPCGGraphExecutionSource * InExecutionSource,const TArray<FPCGTaskId> & TaskExecutionDependencies,const TArray<FPCGTaskId> & TaskDataDependencies,bool bSupportBasePointDataInput=false)
```

[Разбор связанной реализации](symbols-0569.md#sym-568271)

Комментарий исходника

```
General job scheduling
 @param InOperation:                Callback that takes a Context as argument and returns true if the task is done, false otherwise
 @param InAbortOperation:           Callback that is called if the task is aborted (cancelled) before fully executed.
 @param InExecutionSource:          Execution source associated with this task. Can be null.
 @param TaskExecutionDependencies:  Task will wait on these tasks to execute and won't take their output data as input.
 @param TaskDataDependencies:       Task will wait on these tasks to execute and will take their output data as input.
 @param bSupportBasePointDataInput: When true, generic element will not convert input to UPCGPointData, this is false by default to preserver backward compatibility.
```

<a id="sym-568376"></a>

## FPCGGraphExecutor::GetOutputData

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 115 · prototype

```
bool FPCGGraphExecutor::GetOutputData(FPCGTaskId InTaskId,FPCGDataCollection & OutData)
```

[Разбор связанной реализации](symbols-0569.md#sym-568274)

Комментарий исходника

```
Gets data in the output results. Returns false if data is not ready.
```

<a id="sym-568377"></a>

## FPCGGraphExecutor::ClearOutputData

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 118 · prototype

```
void FPCGGraphExecutor::ClearOutputData(FPCGTaskId InTaskId)
```

[Разбор связанной реализации](symbols-0569.md#sym-568275)

Комментарий исходника

```
Clear output data
```

<a id="sym-568378"></a>

## FPCGGraphExecutor::GetCompiler

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 121 · function

```
FPCGGraphCompiler * FPCGGraphExecutor::GetCompiler()
```

Применяет унарный оператор & к GraphCompiler и возвращает результат.

AST · строки 121–121

```
121 Возвращает &GraphCompiler
```

<a id="sym-568379"></a>

## FPCGGraphExecutor::GetCompiler

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 124 · function

```
const FPCGGraphCompiler * FPCGGraphExecutor::GetCompiler() const
```

Применяет унарный оператор & к GraphCompiler и возвращает результат.

AST · строки 124–124

```
124 Возвращает &GraphCompiler
```

<a id="sym-568380"></a>

## FPCGGraphExecutor::ScheduleDebugWithTaskCallback

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 128 · prototype

```
FPCGTaskId FPCGGraphExecutor::ScheduleDebugWithTaskCallback(UPCGComponent * InComponent,TFunction<void (FPCGTaskId,const UPCGNode *,const FPCGDataCollection &)> TaskCompleteCallback)
```

[Разбор связанной реализации](symbols-0569.md#sym-568333)

Комментарий исходника

```
Experimental & Internal - Visits all intermediate results for all tasks. Requires SetKeepIntermediateResults to be called before hand.
```

<a id="sym-568381"></a>

## FPCGGraphExecutor::SetKeepIntermediateResults

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 131 · function

```
void FPCGGraphExecutor::SetKeepIntermediateResults(bool bInKeepIntermediateResults)
```

Выполняет присваивание bDebugKeepIntermediateResults из bInKeepIntermediateResults. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–131

```
131 Записывает в bDebugKeepIntermediateResults значение bInKeepIntermediateResults
```

<a id="sym-568382"></a>

## FPCGGraphExecutor::NotifyGraphChanged

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 134 · prototype

```
void FPCGGraphExecutor::NotifyGraphChanged(UPCGGraph * InGraph,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0569.md#sym-568336)

Комментарий исходника

```
Notify compiler that graph has changed so it'll be removed from the cache
```

<a id="sym-568383"></a>

## FPCGGraphExecutor::GetGraphCacheEntryCount

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 137 · function

```
uint32 FPCGGraphExecutor::GetGraphCacheEntryCount(IPCGElement * InElement) const
```

Возвращает результат GraphCache.GetGraphCacheEntryCount с аргументами InElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает GraphCache.GetGraphCacheEntryCount(InElement)
```

<a id="sym-568384"></a>

## FPCGGraphExecutor::Execute

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 141 · prototype

```
void FPCGGraphExecutor::Execute()
```

[Разбор связанной реализации](symbols-0569.md#sym-568301)

Комментарий исходника

```
"Tick" of the graph executor. This call is NOT THREADSAFE
```

<a id="sym-568385"></a>

## FPCGGraphExecutor::Execute

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 142 · prototype

```
void FPCGGraphExecutor::Execute(double & InOutEndTime)
```

[Разбор связанной реализации](symbols-0569.md#sym-568304)

<a id="sym-568386"></a>

## FPCGGraphExecutor::GetCache

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 145 · function

```
FPCGGraphCache & FPCGGraphExecutor::GetCache()
```

Границы Ctags · строки 145–145

```
145 Возвращает GraphCache
```

<a id="sym-568387"></a>

## FPCGGraphExecutor::IsGraphCacheDebuggingEnabled

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 148 · function

```
bool FPCGGraphExecutor::IsGraphCacheDebuggingEnabled() const
```

Возвращает результат GraphCache.IsDebuggingEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает GraphCache.IsDebuggingEnabled()
```

<a id="sym-568388"></a>

## FPCGGraphExecutor::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 151 · prototype

```
void FPCGGraphExecutor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0569.md#sym-568324)

Комментарий исходника

```
~Begin FGCObject interface
```

<a id="sym-568389"></a>

## FPCGGraphExecutor::GetReferencerName

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 152 · function

```
FString FPCGGraphExecutor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPCGGraphExecutor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает TEXT("FPCGGraphExecutor")
```

<a id="sym-568390"></a>

## FPCGGraphExecutor::AddReleasedContextForGC

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 155 · prototype

```
void FPCGGraphExecutor::AddReleasedContextForGC(FPCGContext * InContext)
```

[Разбор связанной реализации](symbols-0569.md#sym-568322)

<a id="sym-568391"></a>

## FPCGGraphExecutor::RemoveReleasedContextForGC

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 156 · prototype

```
void FPCGGraphExecutor::RemoveReleasedContextForGC(FPCGContext * InContext)
```

[Разбор связанной реализации](symbols-0569.md#sym-568323)

<a id="sym-568392"></a>

## FPCGGraphExecutor::GetSubsystem

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 163 · prototype

```
IPCGBaseSubsystem * FPCGGraphExecutor::GetSubsystem() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568263)

<a id="sym-568393"></a>

## FPCGGraphExecutor::GetTickBudgetInSeconds

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 167 · prototype

```
double FPCGGraphExecutor::GetTickBudgetInSeconds() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568286)

<a id="sym-568394"></a>

## FPCGGraphExecutor::GetMaxNumProcessingTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 168 · prototype

```
int32 FPCGGraphExecutor::GetMaxNumProcessingTasks() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568288)

<a id="sym-568395"></a>

## FPCGGraphExecutor::GetMaxPercentageOfThreadsToUse

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 169 · prototype

```
float FPCGGraphExecutor::GetMaxPercentageOfThreadsToUse() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568289)

<a id="sym-568396"></a>

## FPCGGraphExecutor::GetMaxPercentageOfExecutingThreads

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 170 · prototype

```
float FPCGGraphExecutor::GetMaxPercentageOfExecutingThreads() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568290)

<a id="sym-568397"></a>

## FPCGGraphExecutor::GetMaxExecutingThreads

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 171 · prototype

```
int32 FPCGGraphExecutor::GetMaxExecutingThreads() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568291)

<a id="sym-568398"></a>

## FPCGGraphExecutor::IsPostExecuteConsumerThreadEnabled

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 172 · prototype

```
bool FPCGGraphExecutor::IsPostExecuteConsumerThreadEnabled() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568292)

<a id="sym-568399"></a>

## FPCGGraphExecutor::GetPostExecuteConsumerThreadBudgetInSeconds

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 173 · prototype

```
double FPCGGraphExecutor::GetPostExecuteConsumerThreadBudgetInSeconds() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568287)

<a id="sym-568400"></a>

## FPCGGraphExecutor::FGameThreadHandler::FGameThreadHandler

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 189 · function

```
FPCGGraphExecutor::FGameThreadHandler::FGameThreadHandler(FPCGGraphExecutor * InExecutor)
```

AST · строки 189–190

```
190 Инициализирует — : Executor(InExecutor)
190 Пустое тело функции.
```

<a id="sym-568401"></a>

## FPCGGraphExecutor::FGameThreadHandler::GetExecutor

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 192 · function

```
FPCGGraphExecutor * FPCGGraphExecutor::FGameThreadHandler::GetExecutor()
```

AST · строки 192–192

```
192 Возвращает Executor
```

<a id="sym-568402"></a>

## FPCGGraphExecutor::ScheduleSingleElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 198 · prototype

```
FPCGTaskId FPCGGraphExecutor::ScheduleSingleElement(TSharedRef<IPCGElement> Element,bool bHasAbortCallbacks,IPCGGraphExecutionSource * InExecutionSource,const TArray<FPCGTaskId> & TaskExecutionDependencies,const TArray<FPCGTaskId> & TaskDataDependencies)
```

[Разбор связанной реализации](symbols-0569.md#sym-568272)

<a id="sym-568403"></a>

## FPCGGraphExecutor::ProcessAsyncExecuteResult

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 201 · prototype

```
void FPCGGraphExecutor::ProcessAsyncExecuteResult(TSharedPtr<FPCGGraphActiveTask> Task,bool bIsDone,bool bIsPaused,double EndTime)
```

[Разбор связанной реализации](symbols-0569.md#sym-568293)

<a id="sym-568404"></a>

## FPCGGraphExecutor::StartPostExecuteConsumerThread

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 202 · prototype

```
void FPCGGraphExecutor::StartPostExecuteConsumerThread()
```

[Разбор связанной реализации](symbols-0569.md#sym-568297)

<a id="sym-568405"></a>

## FPCGGraphExecutor::PostTaskExecute

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 203 · prototype

```
void FPCGGraphExecutor::PostTaskExecute(TSharedPtr<FPCGGraphActiveTask> ActiveTask,bool bIsDone)
```

[Разбор связанной реализации](symbols-0569.md#sym-568279)

<a id="sym-568406"></a>

## FPCGGraphExecutor::ProcessScheduledTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 204 · prototype

```
bool FPCGGraphExecutor::ProcessScheduledTasks(double EndTime)
```

[Разбор связанной реализации](symbols-0569.md#sym-568277)

<a id="sym-568407"></a>

## FPCGGraphExecutor::ExecuteTasksEnded

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 205 · prototype

```
void FPCGGraphExecutor::ExecuteTasksEnded()
```

[Разбор связанной реализации](symbols-0569.md#sym-568278)

<a id="sym-568408"></a>

## FPCGGraphExecutor::ExecuteScheduling

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 206 · prototype

```
bool FPCGGraphExecutor::ExecuteScheduling(double EndTime,TSharedPtr<FPCGGraphActiveTask> * OutMainThreadTask=nullptr,bool bForceCheckPausedTasks=false)
```

[Разбор связанной реализации](symbols-0569.md#sym-568298)

<a id="sym-568409"></a>

## FPCGGraphExecutor::CheckState

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 207 · prototype

```
void FPCGGraphExecutor::CheckState(bool bIsInGameThread)
```

[Разбор связанной реализации](symbols-0569.md#sym-568276)

<a id="sym-568410"></a>

## FPCGGraphExecutor::Cancel

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 209 · prototype

```
TSet<IPCGGraphExecutionSource * > FPCGGraphExecutor::Cancel(TFunctionRef<bool (TWeakInterfacePtr<IPCGGraphExecutionSource>)> CancelFilter)
```

[Разбор связанной реализации](symbols-0569.md#sym-568254)

<a id="sym-568411"></a>

## FPCGGraphExecutor::ClearAllTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 210 · prototype

```
void FPCGGraphExecutor::ClearAllTasks()
```

[Разбор связанной реализации](symbols-0569.md#sym-568305)

<a id="sym-568412"></a>

## FPCGGraphExecutor::QueueNextTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 215 · prototype

```
void FPCGGraphExecutor::QueueNextTasks(TConstArrayView<FPCGTaskId> FinishedTasks)
```

[Разбор связанной реализации](symbols-0569.md#sym-568307)

<a id="sym-568413"></a>

## FPCGGraphExecutor::QueueNextTasksInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 216 · prototype

```
void FPCGGraphExecutor::QueueNextTasksInternal(TConstArrayView<FPCGTaskId> FinishedTasks,FCachedResults & OutCachedResults)
```

[Разбор связанной реализации](symbols-0569.md#sym-568306)

<a id="sym-568414"></a>

## FPCGGraphExecutor::CancelNextTasks

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 218 · prototype

```
bool FPCGGraphExecutor::CancelNextTasks(FPCGTaskId CancelledTask,TSet<IPCGGraphExecutionSource * > & OutCancelledExecutionSources)
```

[Разбор связанной реализации](symbols-0569.md#sym-568310)

<a id="sym-568415"></a>

## FPCGGraphExecutor::RemoveTaskFromInputSuccessors

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 219 · prototype

```
void FPCGGraphExecutor::RemoveTaskFromInputSuccessors(FPCGTaskId CancelledTask,const TArray<FPCGGraphTaskInput> & CancelledTaskInputs)
```

[Разбор связанной реализации](symbols-0569.md#sym-568312)

<a id="sym-568416"></a>

## FPCGGraphExecutor::RemoveTaskFromInputSuccessorsNoLock

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 220 · prototype

```
void FPCGGraphExecutor::RemoveTaskFromInputSuccessorsNoLock(FPCGTaskId CancelledTask,const TArray<FPCGGraphTaskInput> & CancelledTaskInputs)
```

[Разбор связанной реализации](symbols-0569.md#sym-568313)

<a id="sym-568417"></a>

## FPCGGraphExecutor::OnTaskInputsReady

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 223 · prototype

```
void FPCGGraphExecutor::OnTaskInputsReady(TArrayView<FPCGGraphTask> InNewReadyTasks,FCachedResults & OutCachedResults,bool bIsInGameThread)
```

[Разбор связанной реализации](symbols-0569.md#sym-568281)

Комментарий исходника

```
Called from QueueNextTasks/ProcessScheduledTasks will try and setup/prepare task for execution
```

<a id="sym-568418"></a>

## FPCGGraphExecutor::SetupTask

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 226 · prototype

```
bool FPCGGraphExecutor::SetupTask(FPCGGraphTask & Task,FTaskIds & ResultsToMarkAsRead)
```

[Разбор связанной реализации](symbols-0569.md#sym-568282)

Комментарий исходника

```
SetupTask will call BuildTaskInput and assign a IPCGElement to the FPCGGraphTask
```

<a id="sym-568419"></a>

## FPCGGraphExecutor::BuildTaskInput

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 227 · prototype

```
void FPCGGraphExecutor::BuildTaskInput(FPCGGraphTask & Task,FTaskIds & ResultsToMarkAsRead)
```

[Разбор связанной реализации](symbols-0569.md#sym-568314)

<a id="sym-568420"></a>

## FPCGGraphExecutor::PrepareForExecute

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 229 · prototype

```
void FPCGGraphExecutor::PrepareForExecute(FPCGGraphTask & Task,FCachedResult * & OutCachedResult,bool bLiveTasksLockAlreadyLocked)
```

[Разбор связанной реализации](symbols-0569.md#sym-568283)

Комментарий исходника

```
Will check the cache for existing result or create and initialize the FPCGContext to the task
```

<a id="sym-568421"></a>

## FPCGGraphExecutor::DebugDisplayTask

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 232 · prototype

```
void FPCGGraphExecutor::DebugDisplayTask(TWeakPtr<FGameThreadHandler> GameThreadHandler,TSharedPtr<FPCGGraphActiveTask> ActiveTaskPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-568422"></a>

## FPCGGraphExecutor::ProcessCachedResults

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 236 · prototype

```
void FPCGGraphExecutor::ProcessCachedResults(TConstArrayView<FCachedResult * > CachedResults)
```

[Разбор связанной реализации](symbols-0569.md#sym-568308)

Комментарий исходника

```
Store cache results and Queue next tasks
```

<a id="sym-568423"></a>

## FPCGGraphExecutor::ProcessCachedResultsInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 237 · prototype

```
void FPCGGraphExecutor::ProcessCachedResultsInternal(TConstArrayView<FCachedResult * > CachedResults,FTaskIds & OutNextTasks)
```

[Разбор связанной реализации](symbols-0569.md#sym-568309)

<a id="sym-568424"></a>

## FPCGGraphExecutor::CombineParams

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 240 · prototype

```
void FPCGGraphExecutor::CombineParams(FPCGGraphTask & Task)
```

[Разбор связанной реализации](symbols-0569.md#sym-568316)

Комментарий исходника

```
Combine all param data on the Overrides pin into a single output, if needed.
```

<a id="sym-568425"></a>

## FPCGGraphExecutor::StoreResults

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 249 · prototype

```
void FPCGGraphExecutor::StoreResults(TConstArrayView<FTaskResult> Results)
```

[Разбор связанной реализации](symbols-0569.md#sym-568317)

<a id="sym-568426"></a>

## FPCGGraphExecutor::ClearResults

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 250 · prototype

```
void FPCGGraphExecutor::ClearResults()
```

[Разбор связанной реализации](symbols-0569.md#sym-568318)

<a id="sym-568427"></a>

## FPCGGraphExecutor::MarkInputResults

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 251 · prototype

```
void FPCGGraphExecutor::MarkInputResults(TArrayView<const FPCGTaskId> InInputResults)
```

[Разбор связанной реализации](symbols-0569.md#sym-568273)

<a id="sym-568428"></a>

## FPCGGraphExecutor::CullInactiveDownstreamNodes

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 254 · prototype

```
void FPCGGraphExecutor::CullInactiveDownstreamNodes(FPCGTaskId CompletedTaskId,uint64 InInactiveOutputPinBitmask)
```

[Разбор связанной реализации](symbols-0569.md#sym-568320)

Комментарий исходника

```
If the completed task has one or more deactivated pins, delete any downstream tasks that are inactive as a result.
```

<a id="sym-568429"></a>

## FPCGGraphExecutor::GetPinIdsToDeactivate

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 257 · prototype

```
void FPCGGraphExecutor::GetPinIdsToDeactivate(FPCGTaskId TaskId,uint64 InactiveOutputPinBitmask,TArray<FPCGPinId> & InOutPinIds)
```

[Разбор связанной реализации](symbols-0569.md#sym-568319)

Комментарий исходника

```
Builds an array of all deactivated unique pin IDs.
```

<a id="sym-568430"></a>

## FPCGGraphExecutor::GetFetchInputElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 259 · prototype

```
FPCGElementPtr FPCGGraphExecutor::GetFetchInputElement()
```

[Разбор связанной реализации](symbols-0569.md#sym-568330)

<a id="sym-568431"></a>

## FPCGGraphExecutor::GetPreGraphElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 260 · prototype

```
FPCGElementPtr FPCGGraphExecutor::GetPreGraphElement()
```

[Разбор связанной реализации](symbols-0569.md#sym-568331)

<a id="sym-568432"></a>

## FPCGGraphExecutor::LogTaskStateNoLock

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 262 · prototype

```
void FPCGGraphExecutor::LogTaskStateNoLock() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568332)

<a id="sym-568433"></a>

## FPCGGraphExecutor::GetNonScheduledRemainingTaskCount

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 264 · prototype

```
int32 FPCGGraphExecutor::GetNonScheduledRemainingTaskCount() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568262)

<a id="sym-568434"></a>

## FPCGGraphExecutor::SendInactivePinNotification

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 268 · prototype

```
void FPCGGraphExecutor::SendInactivePinNotification(const UPCGNode * InNode,const FPCGStack * InStack,uint64 InactiveOutputPinBitmask)
```

[Разбор связанной реализации](symbols-0569.md#sym-568321)

Комментарий исходника

```
Notify the component that the given pins were deactivated during execution.
```

<a id="sym-568435"></a>

## FPCGGraphExecutor::UpdateGenerationNotification

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 270 · prototype

```
void FPCGGraphExecutor::UpdateGenerationNotification()
```

[Разбор связанной реализации](symbols-0569.md#sym-568337)

<a id="sym-568436"></a>

## FPCGGraphExecutor::ReleaseGenerationNotification

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 271 · prototype

```
void FPCGGraphExecutor::ReleaseGenerationNotification()
```

[Разбор связанной реализации](symbols-0569.md#sym-568338)

<a id="sym-568437"></a>

## FPCGGraphExecutor::OnNotificationCancel

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 272 · prototype

```
void FPCGGraphExecutor::OnNotificationCancel()
```

[Разбор связанной реализации](symbols-0569.md#sym-568339)

<a id="sym-568438"></a>

## FPCGGraphExecutor::GetNotificationTextFormat

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 273 · prototype

```
FTextFormat FPCGGraphExecutor::GetNotificationTextFormat()
```

[Разбор связанной реализации](symbols-0569.md#sym-568340)

<a id="sym-568439"></a>

## FPCGGraphExecutor::SetDisableClearResults

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 275 · function

```
void FPCGGraphExecutor::SetDisableClearResults(bool bInDisableClearResults)
```

Выполняет присваивание bDisableClearResults из bInDisableClearResults. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 275–275

```
275 Записывает в bDisableClearResults значение bInDisableClearResults
```

<a id="sym-568440"></a>

## FPCGGraphExecutor::FPostTaskExecuteConsumerThread::FPostTaskExecuteConsumerThread

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 372 · prototype

```
FPCGGraphExecutor::FPostTaskExecuteConsumerThread::FPostTaskExecuteConsumerThread(FPCGGraphExecutor * InOwner)
```

[Разбор связанной реализации](symbols-0569.md#sym-568295)

<a id="sym-568441"></a>

## FPCGGraphExecutor::FPostTaskExecuteConsumerThread::~FPostTaskExecuteConsumerThread

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 373 · prototype

```
FPCGGraphExecutor::FPostTaskExecuteConsumerThread::~FPostTaskExecuteConsumerThread()
```

[Разбор связанной реализации](symbols-0569.md#sym-568296)

<a id="sym-568442"></a>

## FPCGGraphExecutor::FPostTaskExecuteConsumerThread::Run

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 375 · prototype

```
uint32 FPCGGraphExecutor::FPostTaskExecuteConsumerThread::Run()
```

[Разбор связанной реализации](symbols-0569.md#sym-568294)

<a id="sym-568443"></a>

## FPCGFetchInputElement::IsCacheable

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 403 · function

```
bool FPCGFetchInputElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 403–403

```
403 Возвращает false
```

<a id="sym-568444"></a>

## FPCGFetchInputElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 404 · function

```
bool FPCGFetchInputElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 404–404

```
404 Возвращает true
```

<a id="sym-568445"></a>

## FPCGFetchInputElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 407 · prototype

```
bool FPCGFetchInputElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568342)

<a id="sym-568446"></a>

## FPCGFetchInputElement::IsPassthrough

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 408 · function

```
bool FPCGFetchInputElement::IsPassthrough(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 408–408

```
408 Возвращает true
```

<a id="sym-568447"></a>

## FPCGFetchInputElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 409 · function

```
bool FPCGFetchInputElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 409–409

```
409 Возвращает true
```

<a id="sym-568448"></a>

## FPCGFetchInputElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 410 · function

```
bool FPCGFetchInputElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 410–410

```
410 Возвращает true
```

<a id="sym-568449"></a>

## FPCGPreGraphElement::FPCGPreGraphElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 423 · prototype

```
FPCGPreGraphElement::FPCGPreGraphElement(const UPCGGraphInterface * InGraphOverride=nullptr)
```

[Разбор связанной реализации](symbols-0569.md#sym-568343)

<a id="sym-568450"></a>

## FPCGPreGraphElement::IsCacheable

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 425 · function

```
bool FPCGPreGraphElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 425–425

```
425 Возвращает false
```

<a id="sym-568451"></a>

## FPCGPreGraphElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 426 · function

```
bool FPCGPreGraphElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 426–426

```
426 Возвращает true
```

<a id="sym-568452"></a>

## FPCGPreGraphElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 428 · prototype

```
bool FPCGPreGraphElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568341)

<a id="sym-568453"></a>

## FPCGPreGraphElement::IsPassthrough

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 429 · function

```
bool FPCGPreGraphElement::IsPassthrough(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 429–429

```
429 Возвращает true
```

<a id="sym-568454"></a>

## FPCGPreGraphElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 430 · function

```
bool FPCGPreGraphElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 430–430

```
430 Возвращает true
```

<a id="sym-568455"></a>

## FPCGPreGraphElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 431 · function

```
bool FPCGPreGraphElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 431–431

```
431 Возвращает true
```

<a id="sym-568456"></a>

## FPCGGenericElement::__anon3e6996240102

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 445 · function

```
FPCGGenericElement::__anon3e6996240102(const FPCGInitializeElementParams&)
```

Лямбда AST · строки 445–447

```
444 Захват лямбды — []
446 Возвращает new FPCGContext()
```

<a id="sym-568457"></a>

## FPCGGenericElement::FPCGGenericElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 442 · prototype

```
FPCGGenericElement::FPCGGenericElement(TFunction<bool (FPCGContext *)> InOperation,const FContextAllocator & InContextAllocator=(FContextAllocator)[](const FPCGInitializeElementParams &){})
```

[Разбор связанной реализации](symbols-0569.md#sym-568344)

<a id="sym-568458"></a>

## FPCGGenericElement::__anon3e6996240202

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 453 · function

```
FPCGGenericElement::__anon3e6996240202(const FPCGInitializeElementParams&)
```

Лямбда AST · строки 453–455

```
452 Захват лямбды — []
454 Возвращает new FPCGContext()
```

<a id="sym-568459"></a>

## FPCGGenericElement::FPCGGenericElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 449 · prototype

```
FPCGGenericElement::FPCGGenericElement(TFunction<bool (FPCGContext *)> InOperation,TFunction<void (FPCGContext *)> InAbortOperation,const FContextAllocator & InContextAllocator=(FContextAllocator)[](const FPCGInitializeElementParams &){})
```

[Разбор связанной реализации](symbols-0569.md#sym-568345)

<a id="sym-568460"></a>

## FPCGGenericElement::__anon3e6996240302

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 462 · function

```
FPCGGenericElement::__anon3e6996240302(const FPCGInitializeElementParams&)
```

Лямбда AST · строки 462–464

```
461 Захват лямбды — []
463 Возвращает new FPCGContext()
```

<a id="sym-568461"></a>

## FPCGGenericElement::FPCGGenericElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 457 · prototype

```
FPCGGenericElement::FPCGGenericElement(TFunction<bool (FPCGContext *)> InOperation,TFunction<void (FPCGContext *)> InAbortOperation,bool bInSupportBasePointDataInput,const FContextAllocator & InContextAllocator=(FContextAllocator)[](const FPCGInitializeElementParams &){})
```

[Разбор связанной реализации](symbols-0569.md#sym-568346)

<a id="sym-568462"></a>

## FPCGGenericElement::__anon3e6996240402

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 472 · function

```
FPCGGenericElement::__anon3e6996240402(const FPCGInitializeElementParams&)
```

Лямбда AST · строки 472–474

```
471 Захват лямбды — []
473 Возвращает new FPCGContext()
```

<a id="sym-568463"></a>

## FPCGGenericElement::FPCGGenericElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 466 · prototype

```
FPCGGenericElement::FPCGGenericElement(TFunction<bool (FPCGContext *)> InOperation,TFunction<void (FPCGContext *)> InAbortOperation,bool bInSupportBasePointDataInput,bool bInCanExecuteOnlyOnMainThread,const FContextAllocator & InContextAllocator=(FContextAllocator)[](const FPCGInitializeElementParams &){})
```

[Разбор связанной реализации](symbols-0569.md#sym-568347)

<a id="sym-568464"></a>

## FPCGGenericElement::Initialize

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 476 · prototype

```
FPCGContext * FPCGGenericElement::Initialize(const FPCGInitializeElementParams & InParams)
```

[Разбор связанной реализации](symbols-0569.md#sym-568348)

<a id="sym-568465"></a>

## FPCGGenericElement::IsCacheable

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 478 · function

```
bool FPCGGenericElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 478–478

```
478 Возвращает false
```

<a id="sym-568466"></a>

## FPCGGenericElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 479 · function

```
bool FPCGGenericElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

AST · строки 479–479

```
479 Возвращает bCanExecuteOnlyOnMainThread
```

<a id="sym-568467"></a>

## FPCGGenericElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 484 · prototype

```
bool FPCGGenericElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568349)

Комментарий исходника

```
Important note: generic elements must always be run on the main thread
as most of these will impact the editor in some way (loading, unloading, saving)
```

<a id="sym-568468"></a>

## FPCGGenericElement::AbortInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 485 · prototype

```
void FPCGGenericElement::AbortInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568350)

<a id="sym-568469"></a>

## FPCGGenericElement::IsCancellable

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 486 · function

```
bool FPCGGenericElement::IsCancellable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 486–486

```
486 Возвращает false
```

<a id="sym-568470"></a>

## FPCGGenericElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 487 · function

```
bool FPCGGenericElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

AST · строки 487–487

```
487 Возвращает bSupportBasePointDataInput
```

<a id="sym-568471"></a>

## FPCGGenericElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 488 · function

```
bool FPCGGenericElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 488–488

```
488 Возвращает true
```

<a id="sym-568472"></a>

## FPCGGenericElement::ShouldLog

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 491 · function

```
bool FPCGGenericElement::ShouldLog() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 491–491

```
491 Возвращает false
```

<a id="sym-568473"></a>

## PCGGraphExecutor::FPCGGridLinkageElement::FPCGGridLinkageElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 517 · function

```
PCGGraphExecutor::FPCGGridLinkageElement::FPCGGridLinkageElement(uint32 InFromGrid,uint32 InToGrid,uint32 InGenerationGrid,const FString & InResourceKey,const UPCGPin * InUpstreamPin)
```

AST · строки 517–528

```
518 Инициализирует — : FromGrid(InFromGrid) , ToGrid(InToGrid) , GenerationGrid(InGenerationGrid) , ResourceKey(InResourceKey)
523 Если (IsValid(InUpstreamPin))
525   Записывает в UpstreamPin значение TWeakObjectPtr(InUpstreamPin)
526   Записывает в UpstreamPinLabel значение InUpstreamPin->Properties.Label
```

<a id="sym-568474"></a>

## PCGGraphExecutor::FPCGGridLinkageElement::IsGridLinkage

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 532 · function

```
bool PCGGraphExecutor::FPCGGridLinkageElement::IsGridLinkage() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 532–532

```
532 Возвращает true
```

<a id="sym-568475"></a>

## PCGGraphExecutor::FPCGGridLinkageElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 533 · prototype

```
bool PCGGraphExecutor::FPCGGridLinkageElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568353)

<a id="sym-568476"></a>

## PCGGraphExecutor::FPCGGridLinkageElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 535 · function

```
bool PCGGraphExecutor::FPCGGridLinkageElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 535–535

```
535 Возвращает true
```

<a id="sym-568477"></a>

## PCGGraphExecutor::FPCGGridLinkageElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 538 · prototype

```
bool PCGGraphExecutor::FPCGGridLinkageElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568352)

<a id="sym-568478"></a>

## PCGGraphExecutor::FPCGGridLinkageElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 539 · function

```
bool PCGGraphExecutor::FPCGGridLinkageElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 539–539

```
539 Возвращает true
```

<a id="sym-568479"></a>

## PCGGraphExecutor::FPCGGridLinkageElement::OnUpstreamLinkCulled

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 543 · prototype

```
void PCGGraphExecutor::FPCGGridLinkageElement::OnUpstreamLinkCulled(IPCGGraphExecutionSource * InSource) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568355)

<a id="sym-568480"></a>

## PCGGraphExecutor::FPCGGridLinkageElement::GetUpstreamPin

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 545 · function

```
const UPCGPin * PCGGraphExecutor::FPCGGridLinkageElement::GetUpstreamPin() const
```

Возвращает результат UpstreamPin.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–545

```
545 Возвращает UpstreamPin.Get()
```

<a id="sym-568481"></a>

## PCGGraphExecutor::FPCGGridLinkageElement::GetFromGridSize

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 546 · function

```
uint32 PCGGraphExecutor::FPCGGridLinkageElement::GetFromGridSize() const
```

AST · строки 546–546

```
546 Возвращает FromGrid
```

<a id="sym-568482"></a>

## PCGGraphExecutor::FPCGGridLinkageElement::GetToGridSize

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 547 · function

```
uint32 PCGGraphExecutor::FPCGGridLinkageElement::GetToGridSize() const
```

AST · строки 547–547

```
547 Возвращает ToGrid
```

<a id="sym-568483"></a>

## PCGGraphExecutor::FPCGGridLinkageElement::operator ==

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 551 · prototype

```
bool PCGGraphExecutor::FPCGGridLinkageElement::operator ==(const FPCGGridLinkageElement & Other) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568351)

Комментарий исходника

```
Return true if the grid sizes & path match.
```

<a id="sym-568484"></a>

## PCGGraphExecutor::ExecuteGridLinkage

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 567 · prototype

```
bool PCGGraphExecutor::ExecuteGridLinkage(uint32 InGenerationGridSize,uint32 InFromGridSize,uint32 InToGridSize,const FString & InResourceKey,FName InUpstreamPinLabel,FPCGGridLinkageContext * InContext)
```

[Разбор связанной реализации](symbols-0569.md#sym-568354)

Комментарий исходника

```
Compares InFromGrid and InToGrid and performs data storage/retrieval as necessary to marshal data across execution grids.
```

<a id="sym-568485"></a>

## UPCGGridLinkageSettings::UPCGGridLinkageSettings

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 582 · prototype

```
UPCGGridLinkageSettings::UPCGGridLinkageSettings()
```

[Разбор связанной реализации](symbols-0569.md#sym-568356)

<a id="sym-568486"></a>

## UPCGGridLinkageSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphExecutor.h, строка 585 · prototype

```
FPCGElementPtr UPCGGridLinkageSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568357)

<a id="sym-568487"></a>

## FPCGPerExecutionCache::Clear

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphPerExecutionCache.cpp, строка 9 · function

```
void FPCGPerExecutionCache::Clear()
```

AST · строки 9–13

```
11 Объявляет — PCG::TUniqueScopeLock WriteLock(Lock);
12 Вызывает Entries.Empty()
```

<a id="sym-568488"></a>

## FPCGPerExecutionCache::AddStructReferencedObjects

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphPerExecutionCache.cpp, строка 15 · function

```
void FPCGPerExecutionCache::AddStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 15–22

```
17 Объявляет — PCG::TSharedScopeLock ReadLock(Lock, !Lock.IsLockedByCurrentThread());
18 Цикл — for (TMap<FPCGTaskId, FPCGPerExecutionCacheEntry>::TIterator It = Entries.CreateIterator(); It; ++It)
20   Вызывает It.Value().AddStructReferencedObjects(Collector)
```

<a id="sym-568489"></a>

## FPCGPerExecutionCacheEntry::AddStructReferencedObjects

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphPerExecutionCache.cpp, строка 24 · function

```
void FPCGPerExecutionCacheEntry::AddStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 24–33

```
26 Перебор — for (auto& [Id, StructData] : Data)
28   Если (StructData.IsValid())
30     Вызывает StructData.GetMutable().AddStructReferencedObjects(Collector)
```

<a id="sym-568490"></a>

## FPCGPerExecutionCachePCGData::AddStructReferencedObjects

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphPerExecutionCache.cpp, строка 35 · function

```
void FPCGPerExecutionCachePCGData::AddStructReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает Collector.AddReferencedObject(Data)
```

<a id="sym-568491"></a>

## FPCGGraphTask::GetStack

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.cpp, строка 17 · function

```
const FPCGStack * FPCGGraphTask::GetStack() const
```

AST · строки 17–20

```
19 Возвращает (StackContext && StackIndex != INDEX_NONE) ? StackContext->GetStack(StackIndex) : nullptr
```

<a id="sym-568492"></a>

## FPCGGraphTask::GetStackHandle

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.cpp, строка 22 · function

```
FPCGStackHandle FPCGGraphTask::GetStackHandle() const
```

Возвращает результат FPCGStackHandle с аргументами StackContext, StackIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FPCGStackHandle(StackContext, StackIndex)
```

<a id="sym-568493"></a>

## FPCGGraphTask::GetGraphExecutionTaskId

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.cpp, строка 27 · function

```
FPCGTaskId FPCGGraphTask::GetGraphExecutionTaskId() const
```

AST · строки 27–30

```
29 Возвращает StackContext ? StackContext->GetGraphExecutionTaskId() : InvalidPCGTaskId
```

<a id="sym-568494"></a>

## FPCGGraphTask::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.cpp, строка 32 · function

```
bool FPCGGraphTask::CanExecuteOnlyOnMainThread() const
```

AST · строки 32–35

```
34 Возвращает (Element && Element->CanExecuteOnlyOnMainThread(Context)) || (Context && Context->CanExecuteOnlyOnMainThread())
```

<a id="sym-568495"></a>

## FPCGGraphTask::IsGridLinkage

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.cpp, строка 37 · function

```
bool FPCGGraphTask::IsGridLinkage() const
```

AST · строки 37–47

```
41 Если (Element && Element->IsGridLinkage())
43   Возвращает true
46 Возвращает Cast<UPCGGridLinkageSettings>(CookedSettings) != nullptr
```

<a id="sym-568496"></a>

## FPCGGraphTask::IsComputeGraphElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.cpp, строка 49 · function

```
bool FPCGGraphTask::IsComputeGraphElement() const
```

AST · строки 49–61

```
53 Ветка препроцессора — #if WITH_EDITOR
54   Если (Element && Element->IsComputeGraphElement())
56     Возвращает true
60 Возвращает Cast<UPCGComputeGraphSettings>(CookedSettings) != nullptr
```

<a id="sym-568497"></a>

## FPCGGraphTask::LogVisual

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.cpp, строка 64 · function

```
void FPCGGraphTask::LogVisual(ELogVerbosity::Type InVerbosity,const FText & InMessage) const
```

AST · строки 64–73

```
66 Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
68   Объявляет — const FPCGStack* TaskStack = GetStack();
69   Объявляет — FPCGStack StackWithNode = TaskStack ? FPCGStack(*TaskStack) : FPCGStack();
70   Вызывает StackWithNode.PushFrame(Node)
71   Вызывает PCGEditorModule->GetNodeVisualLogsMutable().Log(StackWithNode, InVerbosity, InMessage)
```

<a id="sym-568498"></a>

## FPCGGraphTaskInput::operator ==

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.cpp, строка 75 · function

```
bool FPCGGraphTaskInput::operator ==(const FPCGGraphTaskInput & Other) const
```

AST · строки 75–81

```
77 Возвращает (TaskId == Other.TaskId) && (UpstreamPin == Other.UpstreamPin) && (DownstreamPin == Other.DownstreamPin) && (bProvideData == Other.bProvideData)
```

<a id="sym-568499"></a>

## FPCGGraphTask::IsApproximatelyEqual

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.cpp, строка 83 · function

```
bool FPCGGraphTask::IsApproximatelyEqual(const FPCGGraphTask & Other) const
```

AST с фрагментами · строки 83–119

```
86 Объявляет — bool bElementsMatch = (Element == Other.Element);
87 Если (!bElementsMatch && Element && Other.Element)
89   Если (IsGridLinkage() && Other.IsGridLinkage())
91     Объявляет — const PCGGraphExecutor::FPCGGridLinkageElement& LinkageElement = static_cast<const PCGGraphExecutor::FPCGGridLinkageElement&>(*Element);
92     Объявляет — const PCGGraphExecutor::FPCGGridLinkageElement& OtherLinkageElement = static_cast<const PCGGraphExecutor::FPCGGridLinkageElement&>(*Other.Element);
93     Записывает в bElementsMatch значение (LinkageElement == OtherLinkageElement)
95   Иначе
95     Если (IsComputeGraphElement() && Other.IsComputeGraphElement())
97       Объявляет — const FPCGComputeGraphElement& ComputeGraphElement = static_cast<const FPCGComputeGraphElement&>(*Element);
98       Объявляет — const FPCGComputeGraphElement& OtherComputeGraphElement = static_cast<const FPCGComputeGraphElement&>(*Other.Element);
99       Записывает в bElementsMatch значение (ComputeGraphElement == OtherComputeGraphElement)
101     Иначе
103       Вызывает ensureMsgf(false, TEXT("Graph compilation emitted an element type that is not a trivial element or a grid linkage element. Element comparison will fail. ") TEXT("Equivalence operator needs to be implemented for this new element."))
108 Возвращает (Inputs == Other.Inputs) && (Node == Other.Node) && (ExecutionSource == Other.ExecutionSource) && bElementsMatch && (Context == Other.Context) && (NodeId == Other.NodeId) && (CompiledTaskId == Other.CompiledTaskId) && (ParentId == Other.ParentId) && (PinDependency == Other.PinDependency) && (StackIndex == Other.StackIndex) && (StackContext == Other.StackContext)
```

<a id="sym-568500"></a>

## FPCGGraphTask::PrepareForCook

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.cpp, строка 121 · function

```
void FPCGGraphTask::PrepareForCook()
```

AST · строки 121–128

```
123 Если (ElementSource == EPCGElementSource::FromNode)
125   Вызывает check(Node)
126   Записывает в NodePtr значение Node
```

<a id="sym-568501"></a>

## FPCGGraphTask::LoadCookedData

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.cpp, строка 130 · function

```
void FPCGGraphTask::LoadCookedData()
```

AST · строки 130–138

```
132 Если (ElementSource == EPCGElementSource::FromNode)
134   Объявляет — FGCScopeGuard Guard;
135   Вызывает check(NodePtr.Get())
136   Записывает в Node значение NodePtr.Get()
```

<a id="sym-568502"></a>

## FPCGGraphActiveTask::~FPCGGraphActiveTask

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.cpp, строка 141 · function

```
FPCGGraphActiveTask::~FPCGGraphActiveTask()
```

AST · строки 141–154

```
143 Если (Context)
145   Вызывает PCGHelpers::ExecuteOnGameThread(UE_SOURCE_LOCATION, [ContextPtr = Context.Release()]() { LLM_SCOPE_BYTAG(PCG); PCGGraphExecutor::ClearAsyncFlags(ContextPtr->AsyncObjects); FPCGContext::Release(ContextPtr); })
```

<a id="sym-568503"></a>

## FPCGGraphActiveTask::~FPCGGraphActiveTask::__anon4df90de30102

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.cpp, строка 146 · function

```
FPCGGraphActiveTask::~FPCGGraphActiveTask::__anon4df90de30102()
```

Лямбда AST · строки 146–152

```
145 Захват лямбды — [ContextPtr = Context.Release()]
147 Вызывает LLM_SCOPE_BYTAG(PCG)
149 Вызывает PCGGraphExecutor::ClearAsyncFlags(ContextPtr->AsyncObjects)
151 Вызывает FPCGContext::Release(ContextPtr)
```

<a id="sym-568504"></a>

## FPCGGraphActiveTask::StartExecuting

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.cpp, строка 156 · function

```
void FPCGGraphActiveTask::StartExecuting()
```

AST · строки 156–193

```
158 Вызывает check(!bIsExecutingTask)
159 Операция — ++NumExecuting
161 Объявляет — auto GatherReferences = [this](const FPCGDataCollection& Collection) { for (const FPCGTaggedData& TaggedInputData : Collection.TaggedData) { if (TaggedInputData.Data) { ExecutingReferences.Add(TaggedInputData.Data); } } };
175 Вызывает ExecutingReferences.Reserve(Context->InputData.TaggedData.Num() + Context->OutputData.TaggedData.Num() + 1)
176 Вызывает GatherReferences(Context->InputData)
177 Вызывает GatherReferences(Context->OutputData)
180 Перебор — for (TPair<FPCGDataCollection, FPCGDataCollection>& CachedInputToOutput : Context->CachedInputToOutputInternalResults)
182   Вызывает GatherReferences(CachedInputToOutput.Key)
183   Вызывает GatherReferences(CachedInputToOutput.Value)
186 Если (Context->SettingsWithOverride)
188   Вызывает ExecutingReferences.Add(Context->SettingsWithOverride)
192 Записывает в bIsExecutingTask значение true
```

<a id="sym-568505"></a>

## FPCGGraphActiveTask::StartExecuting::__anon4df90de30202

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.cpp, строка 162 · function

```
FPCGGraphActiveTask::StartExecuting::__anon4df90de30202(const FPCGDataCollection& Collection)
```

Лямбда AST · строки 162–170

```
161 Захват лямбды — [this]
163 Перебор — for (const FPCGTaggedData& TaggedInputData : Collection.TaggedData)
165   Если (TaggedInputData.Data)
167     Вызывает ExecutingReferences.Add(TaggedInputData.Data)
```

<a id="sym-568506"></a>

## FPCGGraphActiveTask::StopExecuting

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.cpp, строка 195 · function

```
void FPCGGraphActiveTask::StopExecuting()
```

AST · строки 195–205

```
197 Если (bIsExecutingTask)
199   Записывает в bIsExecutingTask значение false
200   Записывает в ExecutingTask значение {}
201   Операция — --NumExecuting
203   Вызывает ExecutingReferences.Empty()
```

<a id="sym-568507"></a>

## FPCGGraphActiveTask::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.cpp, строка 207 · function

```
bool FPCGGraphActiveTask::CanExecuteOnlyOnMainThread() const
```

AST · строки 207–210

```
209 Возвращает (Element && Element->CanExecuteOnlyOnMainThread(Context.Get())) || (Context && Context->CanExecuteOnlyOnMainThread())
```

<a id="sym-568508"></a>

## FPCGGraphTaskInput::FPCGGraphTaskInput

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 43 · prototype

```
FPCGGraphTaskInput::FPCGGraphTaskInput()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-568509"></a>

## FPCGGraphTaskInput::FPCGGraphTaskInput

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 45 · function

```
FPCGGraphTaskInput::FPCGGraphTaskInput(FPCGTaskId InTaskId,const TOptional<FPCGPinProperties> & InUpstreamPin=NoPin,const TOptional<FPCGPinProperties> & InDownstreamPin=NoPin,bool bInProvideData=true)
```

AST · строки 45–51

```
46 Инициализирует — : TaskId(InTaskId) , UpstreamPin(InUpstreamPin) , DownstreamPin(InDownstreamPin) , bProvideData(bInProvideData)
50 Пустое тело функции.
```

<a id="sym-568510"></a>

## FPCGGraphTaskInput::operator ==

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 54 · prototype

```
bool FPCGGraphTaskInput::operator ==(const FPCGGraphTaskInput & Other) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568498)

<a id="sym-568511"></a>

## FPCGGraphTask::IsApproximatelyEqual

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 86 · prototype

```
bool FPCGGraphTask::IsApproximatelyEqual(const FPCGGraphTask & Other) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568499)

Комментарий исходника

```
Approximate equivalence. Does not deeply check node settings, nor does it do a deep comparison of the element.
```

<a id="sym-568512"></a>

## FPCGGraphTask::LogVisual

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 89 · prototype

```
void FPCGGraphTask::LogVisual(ELogVerbosity::Type InVerbosity,const FText & InMessage) const
```

[Разбор связанной реализации](symbols-0569.md#sym-568497)

Комментарий исходника

```
Because we might not already have a context, but still want to attach some logs to the node, use this utility function
```

<a id="sym-568513"></a>

## FPCGGraphTask::PrepareForCook

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 91 · prototype

```
void FPCGGraphTask::PrepareForCook()
```

[Разбор связанной реализации](symbols-0569.md#sym-568500)

<a id="sym-568514"></a>

## FPCGGraphTask::GetStack

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 96 · prototype

```
const FPCGStack * FPCGGraphTask::GetStack() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568491)

<a id="sym-568515"></a>

## FPCGGraphTask::GetStackHandle

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 97 · prototype

```
FPCGStackHandle FPCGGraphTask::GetStackHandle() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568492)

<a id="sym-568516"></a>

## FPCGGraphTask::GetGraphExecutionTaskId

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 98 · prototype

```
FPCGTaskId FPCGGraphTask::GetGraphExecutionTaskId() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568493)

<a id="sym-568517"></a>

## FPCGGraphTask::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 99 · prototype

```
bool FPCGGraphTask::CanExecuteOnlyOnMainThread() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568494)

<a id="sym-568518"></a>

## FPCGGraphTask::IsGridLinkage

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 102 · prototype

```
bool FPCGGraphTask::IsGridLinkage() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568495)

Комментарий исходника

```
Whether this task marshals data across hi-gen grids.
```

<a id="sym-568519"></a>

## FPCGGraphTask::IsComputeGraphElement

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 105 · prototype

```
bool FPCGGraphTask::IsComputeGraphElement() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568496)

Комментарий исходника

```
Whether this task dispatches a compute graph.
```

<a id="sym-568520"></a>

## FPCGGraphActiveTask::FPCGGraphActiveTask

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 184 · prototype

```
FPCGGraphActiveTask::FPCGGraphActiveTask()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-568521"></a>

## FPCGGraphActiveTask::~FPCGGraphActiveTask

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 185 · prototype

```
FPCGGraphActiveTask::~FPCGGraphActiveTask()
```

[Разбор связанной реализации](symbols-0569.md#sym-568502)

<a id="sym-568522"></a>

## FPCGGraphActiveTask::FPCGGraphActiveTask

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 187 · prototype

```
FPCGGraphActiveTask::FPCGGraphActiveTask(const FPCGGraphActiveTask &)
```

Явное объявление · строки 187–187

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-568523"></a>

## FPCGGraphActiveTask::operator =

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 188 · prototype

```
FPCGGraphActiveTask & FPCGGraphActiveTask::operator =(const FPCGGraphActiveTask &)
```

Явное объявление · строки 188–188

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-568524"></a>

## FPCGGraphActiveTask::FPCGGraphActiveTask

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 190 · prototype

```
FPCGGraphActiveTask::FPCGGraphActiveTask(FPCGGraphActiveTask &&)
```

Явное объявление · строки 190–190

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-568525"></a>

## FPCGGraphActiveTask::operator =

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 191 · prototype

```
FPCGGraphActiveTask & FPCGGraphActiveTask::operator =(FPCGGraphActiveTask &&)
```

Явное объявление · строки 191–191

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-568526"></a>

## FPCGGraphActiveTask::StartExecuting

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 193 · prototype

```
void FPCGGraphActiveTask::StartExecuting()
```

[Разбор связанной реализации](symbols-0569.md#sym-568504)

<a id="sym-568527"></a>

## FPCGGraphActiveTask::StopExecuting

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 194 · prototype

```
void FPCGGraphActiveTask::StopExecuting()
```

[Разбор связанной реализации](symbols-0569.md#sym-568506)

<a id="sym-568528"></a>

## FPCGGraphActiveTask::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Private/Graph/PCGGraphTask.h, строка 195 · prototype

```
bool FPCGGraphActiveTask::CanExecuteOnlyOnMainThread() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568507)

<a id="sym-568529"></a>

## FPCGPinDependencyExpression::AddPinDependency

Plugins/PCG/Source/PCG/Private/Graph/PCGPinDependencyExpression.cpp, строка 7 · function

```
void FPCGPinDependencyExpression::AddPinDependency(FPCGPinId PinId)
```

AST · строки 7–11

```
9 Вызывает check(PinId != ConjunctionMarker && PinId != RemovedTermMarker)
10 Вызывает Expression.Add(PinId)
```

<a id="sym-568530"></a>

## FPCGPinDependencyExpression::AddConjunction

Plugins/PCG/Source/PCG/Private/Graph/PCGPinDependencyExpression.cpp, строка 13 · function

```
void FPCGPinDependencyExpression::AddConjunction()
```

Передаёт управление Expression.Add с аргументами ConjunctionMarker. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Expression.Add(ConjunctionMarker)
```

<a id="sym-568531"></a>

## FPCGPinDependencyExpression::AppendUsingConjunction

Plugins/PCG/Source/PCG/Private/Graph/PCGPinDependencyExpression.cpp, строка 18 · function

```
void FPCGPinDependencyExpression::AppendUsingConjunction(const FPCGPinDependencyExpression & Other)
```

AST · строки 18–32

```
20 Если (Other.Expression.IsEmpty())
22   Завершает вызов без значения
26 Если (!Expression.IsEmpty())
28   Вызывает AddConjunction()
31 Вызывает Expression.Append(Other.Expression)
```

<a id="sym-568532"></a>

## FPCGPinDependencyExpression::DeactivatePin

Plugins/PCG/Source/PCG/Private/Graph/PCGPinDependencyExpression.cpp, строка 34 · function

```
void FPCGPinDependencyExpression::DeactivatePin(FPCGPinId PinId,bool & bOutExpressionBecameFalse)
```

AST · строки 34–87

```
36 Записывает в bOutExpressionBecameFalse значение false
38 Цикл — for (int I = 0; I < Expression.Num(); ++I)
40   Если (Expression[I] == PinId)
44     Записывает в Expression[I] значение RemovedTermMarker
47     Объявляет — bool bNoTermsOnLeft = true;
48     Цикл — for (int J = I - 1; J >= 0; --J)
51       Если (Expression[J] == ConjunctionMarker)
53         Выходит из ближайшего цикла или switch — break;
56       Если (Expression[J] != RemovedTermMarker)
58         Записывает в bNoTermsOnLeft значение false
59         Выходит из ближайшего цикла или switch — break;
63     Объявляет — bool bNoTermsOnRight = true;
64     Цикл — for (int J = I + 1; J < Expression.Num(); ++J)
67       Если (Expression[J] == ConjunctionMarker)
69         Выходит из ближайшего цикла или switch — break;
72       Если (Expression[J] != RemovedTermMarker)
74         Записывает в bNoTermsOnRight значение false
75         Выходит из ближайшего цикла или switch — break;
79     Если (bNoTermsOnLeft && bNoTermsOnRight)
83       Записывает в bOutExpressionBecameFalse значение true
```

<a id="sym-568533"></a>

## FPCGPinDependencyExpression::OffsetNodeIds

Plugins/PCG/Source/PCG/Private/Graph/PCGPinDependencyExpression.cpp, строка 89 · function

```
void FPCGPinDependencyExpression::OffsetNodeIds(uint64 NodeIdOffset)
```

AST · строки 89–98

```
91 Перебор — for (FPCGPinId& PinId : Expression)
93   Если (PinId != ConjunctionMarker)
95     Записывает в PinId значение PCGPinIdHelpers::OffsetNodeIdInPinId(PinId, NodeIdOffset)
```

<a id="sym-568534"></a>

## FPCGPinDependencyExpression::ToString

Plugins/PCG/Source/PCG/Private/Graph/PCGPinDependencyExpression.cpp, строка 102 · function

```
FString FPCGPinDependencyExpression::ToString() const
```

AST с фрагментами · строки 102–153

```
104 Объявляет — FString ExpressionString;
106 Объявляет — bool InDisjunction = false;
108 Цикл — for (int I = 0; I < Expression.Num(); ++I)
110   Если (Expression[I] == ConjunctionMarker)
112     Обновляет ExpressionString операцией += с TEXT(" && ")
114     Если (InDisjunction)
116       Обновляет ExpressionString операцией += с TEXT(")")
117       Записывает в InDisjunction значение false
120   Иначе
122     Если (InDisjunction)
124       Обновляет ExpressionString операцией += с TEXT(" || ")
126     Иначе
128       Обновляет ExpressionString операцией += с TEXT("(")
131     Если (Expression[I] == RemovedTermMarker)
133       Обновляет ExpressionString операцией += с TEXT(".")
135     Иначе
138       Объявляет — const FPCGTaskId NodeId = PCGPinIdHelpers::GetNodeIdFromPinId(Expression[I]);
139       Объявляет — const uint64 PinIndex = PCGPinIdHelpers::GetPinIndexFromPinId(Expression[I]);
140       Обновляет ExpressionString операцией += с FString::Printf(TEXT("%" UINT64_FMT "_%" UINT64_FMT), NodeId, PinIndex)
143     Записывает в InDisjunction значение true
147 Если (InDisjunction)
149   Обновляет ExpressionString операцией += с TEXT(")")
152 Возвращает ExpressionString
```

<a id="sym-568535"></a>

## FPCGPinDependencyExpression::AddPinDependency

Plugins/PCG/Source/PCG/Private/Graph/PCGPinDependencyExpression.h, строка 24 · prototype

```
void FPCGPinDependencyExpression::AddPinDependency(FPCGPinId PinId)
```

[Разбор связанной реализации](symbols-0569.md#sym-568529)

Комментарий исходника

```
Expression building. Appends a pin ID to the current disjunction.
```

<a id="sym-568536"></a>

## FPCGPinDependencyExpression::AddConjunction

Plugins/PCG/Source/PCG/Private/Graph/PCGPinDependencyExpression.h, строка 27 · prototype

```
void FPCGPinDependencyExpression::AddConjunction()
```

[Разбор связанной реализации](symbols-0569.md#sym-568530)

Комментарий исходника

```
Expression building. Add a boolean && to the expression.
```

<a id="sym-568537"></a>

## FPCGPinDependencyExpression::AppendUsingConjunction

Plugins/PCG/Source/PCG/Private/Graph/PCGPinDependencyExpression.h, строка 30 · prototype

```
void FPCGPinDependencyExpression::AppendUsingConjunction(const FPCGPinDependencyExpression & Other)
```

[Разбор связанной реализации](symbols-0569.md#sym-568531)

Комментарий исходника

```
Expression building. Append the given expression using a conjunction, result will be Expression && Other.Expression.
```

<a id="sym-568538"></a>

## FPCGPinDependencyExpression::DeactivatePin

Plugins/PCG/Source/PCG/Private/Graph/PCGPinDependencyExpression.h, строка 35 · prototype

```
void FPCGPinDependencyExpression::DeactivatePin(FPCGPinId PinId,bool & bOutExpressionBecameFalse)
```

[Разбор связанной реализации](symbols-0569.md#sym-568532)

Комментарий исходника

```
Expression evaluation. Deactivating a pin is done by removing it from the expression. If any disjunction collapses
then the expression becomes false and the task can be culled.
```

<a id="sym-568539"></a>

## FPCGPinDependencyExpression::OffsetNodeIds

Plugins/PCG/Source/PCG/Private/Graph/PCGPinDependencyExpression.h, строка 38 · prototype

```
void FPCGPinDependencyExpression::OffsetNodeIds(uint64 NodeIdOffset)
```

[Разбор связанной реализации](symbols-0569.md#sym-568533)

Комментарий исходника

```
Applies given node ID offset to all pin IDs in expression (pin ID is combination of node ID and pin index).
```

<a id="sym-568540"></a>

## FPCGPinDependencyExpression::operator ==

Plugins/PCG/Source/PCG/Private/Graph/PCGPinDependencyExpression.h, строка 40 · function

```
bool FPCGPinDependencyExpression::operator ==(const FPCGPinDependencyExpression & Other) const
```

AST · строки 40–40

```
40 Возвращает (Expression == Other.Expression)
```

<a id="sym-568541"></a>

## FPCGPinDependencyExpression::ToString

Plugins/PCG/Source/PCG/Private/Graph/PCGPinDependencyExpression.h, строка 43 · prototype

```
FString FPCGPinDependencyExpression::ToString() const
```

[Разбор связанной реализации](symbols-0569.md#sym-568534)

<a id="sym-568542"></a>

## FPCGSourceDataStorageKey::FPCGSourceDataStorageKey

Plugins/PCG/Source/PCG/Private/Graph/PCGSourceDataContainer.cpp, строка 13 · function

```
FPCGSourceDataStorageKey::FPCGSourceDataStorageKey(const FName InLabel,const uint64 InHash)
```

AST · строки 13–13

```
13 Инициализирует — : Label(InLabel), Hash(InHash)
13 Пустое тело функции.
```

<a id="sym-568543"></a>

## FPCGSourceDataContainer::FPCGSourceDataContainer

Plugins/PCG/Source/PCG/Private/Graph/PCGSourceDataContainer.cpp, строка 15 · function

```
FPCGSourceDataContainer::FPCGSourceDataContainer(const FPCGSourceDataContainer & Other)
```

AST · строки 15–18

```
17 Записывает в *this значение Other
```

<a id="sym-568544"></a>

## FPCGSourceDataContainer::FPCGSourceDataContainer

Plugins/PCG/Source/PCG/Private/Graph/PCGSourceDataContainer.cpp, строка 20 · function

```
FPCGSourceDataContainer::FPCGSourceDataContainer(FPCGSourceDataContainer && Other)
```

AST · строки 20–23

```
22 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-568545"></a>

## FPCGSourceDataContainer::operator =

Plugins/PCG/Source/PCG/Private/Graph/PCGSourceDataContainer.cpp, строка 25 · function

```
FPCGSourceDataContainer & FPCGSourceDataContainer::operator =(FPCGSourceDataContainer && Other)
```

Границы Ctags · строки 25–36

```
27 Если (this != &Other)
29   Записывает в DataStorage значение MoveTemp(Other.DataStorage)
30   Записывает в DirtyGeneration значение Other.DirtyGeneration
31   Вызывает bAutoDirty.Store(Other.bAutoDirty.Load())
32   Записывает в Other.DirtyGeneration значение 0
33   Вызывает Other.bAutoDirty.Store(false)
35 Возвращает *this
```

<a id="sym-568546"></a>

## FPCGSourceDataContainer::Serialize

Plugins/PCG/Source/PCG/Private/Graph/PCGSourceDataContainer.cpp, строка 38 · function

```
bool FPCGSourceDataContainer::Serialize(FArchive & Ar)
```

AST · строки 38–98

```
40 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
42 Операция — Ar << DirtyGeneration
44 Объявляет — int32 NumEntries = DataStorage.Num();
45 Операция — Ar << NumEntries
48 Если (Ar.IsLoading())
50   Если (!ensure(NumEntries >= 0))
52     Возвращает false
55   Вызывает DataStorage.Empty(NumEntries)
57   Цикл — for (int32 Index = 0; Index < NumEntries; ++Index)
59     Объявляет — FPCGSourceDataStorageKey Key;
61     Операция — Ar << Key.Label
62     Операция — Ar << Key.Hash
65     Объявляет — FInstancedStruct InstancedValue;
66     Вызывает InstancedValue.Serialize(Ar)
68     Если (Ar.IsError())
70       Вызывает DataStorage.Empty()
71       Возвращает false
74     Если (InstancedValue.IsValid())
76       Объявляет — FPCGSourceDataStorageValue Value;
77       Записывает в Value.Data значение FSharedStruct::Make(InstancedValue.GetScriptStruct(), InstancedValue.GetMemory())
78       Вызывает DataStorage.Add(Key, MoveTemp(Value))
83 Иначе
83   Если (Ar.IsSaving())
85     Перебор — for (auto& [Key, Value] : DataStorage)
87       Операция — Ar << Key.Label
88       Операция — Ar << Key.Hash
91       Объявляет — FInstancedStruct InstancedValue;
92       Вызывает InstancedValue.InitializeAs(Value.Data.GetScriptStruct(), Value.Data.GetMemory())
93       Вызывает InstancedValue.Serialize(Ar)
97 Возвращает true
```

<a id="sym-568547"></a>

## FPCGSourceDataContainer::AddStructReferencedObjects

Plugins/PCG/Source/PCG/Private/Graph/PCGSourceDataContainer.cpp, строка 100 · function

```
void FPCGSourceDataContainer::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

AST · строки 100–107

```
103 Перебор — for (const auto& [Key, Value] : DataStorage)
105   Вызывает Value.Data.AddStructReferencedObjects(Collector)
```

<a id="sym-568548"></a>

## FPCGSourceDataContainer::operator =

Plugins/PCG/Source/PCG/Private/Graph/PCGSourceDataContainer.cpp, строка 109 · function

```
FPCGSourceDataContainer & FPCGSourceDataContainer::operator =(const FPCGSourceDataContainer & Other)
```

Границы Ctags · строки 109–131

```
111 Если (this != &Other)
113   Вызывает bAutoDirty.Store(Other.bAutoDirty.Load())
114   Записывает в DirtyGeneration значение Other.DirtyGeneration
117   Вызывает DataStorage.Empty(Other.DataStorage.Num())
118   Перебор — for (const auto& [Key, Value] : Other.DataStorage)
120     Объявляет — FPCGSourceDataStorageValue NewValue;
121     Если (Value.Data.IsValid())
123       Записывает в NewValue.Data значение FSharedStruct::Make(Value.Data.GetScriptStruct(), Value.Data.GetMemory())
126     Вызывает DataStorage.Add(Key, MoveTemp(NewValue))
130 Возвращает *this
```

<a id="sym-568549"></a>

## FPCGSourceDataContainer::Remove

Plugins/PCG/Source/PCG/Private/Graph/PCGSourceDataContainer.cpp, строка 134 · function

```
bool FPCGSourceDataContainer::Remove(const FPCGSourceDataStorageKey & DataKey)
```

AST · строки 134–147

```
136 Объявляет — PCG::TUniqueScopeLock Lock(DataStorageLock);
138 Объявляет — const int32 NumRemovedItems = DataStorage.Remove(DataKey);
139 Объявляет — const bool bWasRemoved = NumRemovedItems > 0;
141 Если (bWasRemoved && bAutoDirty)
143   Операция — ++DirtyGeneration
146 Возвращает bWasRemoved
```

<a id="sym-568550"></a>

## FPCGSourceDataContainer::MarkDirty

Plugins/PCG/Source/PCG/Private/Graph/PCGSourceDataContainer.cpp, строка 149 · function

```
void FPCGSourceDataContainer::MarkDirty()
```

AST · строки 149–153

```
151 Объявляет — PCG::TUniqueScopeLock Lock(DataStorageLock);
152 Операция — ++DirtyGeneration
```

<a id="sym-568551"></a>

## FPCGSourceDataContainer::SetShouldAutoDirty

Plugins/PCG/Source/PCG/Private/Graph/PCGSourceDataContainer.cpp, строка 155 · function

```
void FPCGSourceDataContainer::SetShouldAutoDirty(const bool bShouldAutoDirty)
```

AST · строки 155–159

```
157 Объявляет — PCG::TUniqueScopeLock Lock(DataStorageLock);
158 Записывает в bAutoDirty значение bShouldAutoDirty
```

<a id="sym-568552"></a>

## FPCGSourceDataContainer::Empty

Plugins/PCG/Source/PCG/Private/Graph/PCGSourceDataContainer.cpp, строка 161 · function

```
void FPCGSourceDataContainer::Empty()
```

AST · строки 161–165

```
163 Вызывает DataStorage.Empty()
164 Записывает в DirtyGeneration значение 0
```

<a id="sym-568553"></a>

## FPCGSourceDataContainer::GetDirtyGeneration

Plugins/PCG/Source/PCG/Private/Graph/PCGSourceDataContainer.cpp, строка 168 · function

```
uint32 FPCGSourceDataContainer::GetDirtyGeneration() const
```

AST · строки 168–174

```
170 Ветка препроцессора — #if WITH_EDITOR
171   Объявляет — PCG::TSharedScopeLock Lock(DataStorageLock);
173 Возвращает DirtyGeneration
```

<a id="sym-568554"></a>

## FPCGSourceDataContainer::Num

Plugins/PCG/Source/PCG/Private/Graph/PCGSourceDataContainer.cpp, строка 176 · function

```
int32 FPCGSourceDataContainer::Num() const
```

Возвращает результат DataStorage.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает DataStorage.Num()
```

<a id="sym-568555"></a>

## FPCGSourceDataContainer::IsEmpty

Plugins/PCG/Source/PCG/Private/Graph/PCGSourceDataContainer.cpp, строка 181 · function

```
bool FPCGSourceDataContainer::IsEmpty() const
```

Возвращает результат DataStorage.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает DataStorage.IsEmpty()
```

<a id="sym-568556"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Private/Graph/PCGSourceDataContainer.cpp, строка 186 · function

```
uint32 GetTypeHash(const FPCGSourceDataStorageKey & Key)
```

AST · строки 186–189

```
188 Возвращает HashCombine(GetTypeHash(Key.Label), GetTypeHash(Key.Hash))
```

<a id="sym-568557"></a>

## FPCGStackFrame::PostSerialize

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 18 · function

```
void FPCGStackFrame::PostSerialize(const FArchive & Ar)
```

AST · строки 18–24

```
20 Если (Ar.IsLoading())
22   Вызывает ComputeHash()
```

<a id="sym-568558"></a>

## FPCGStackFrame::ComputeHash

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 26 · function

```
void FPCGStackFrame::ComputeHash()
```

AST · строки 26–36

```
28 Если (Object.IsNull())
30   Записывает в Hash значение GetTypeHash(LoopIndex)
32 Иначе
34   Записывает в Hash значение GetTypeHash(Object.ToString())
```

<a id="sym-568559"></a>

## FPCGStackContext::GetStack

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 38 · function

```
const FPCGStack * FPCGStackContext::GetStack(int32 InStackIndex) const
```

AST · строки 38–48

```
40 Если (ensure(Stacks.IsValidIndex(InStackIndex)))
42   Возвращает &Stacks[InStackIndex]
44 Иначе
46   Возвращает nullptr
```

<a id="sym-568560"></a>

## FPCGStack::PopFrame

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 50 · function

```
void FPCGStack::PopFrame()
```

AST · строки 50–56

```
52 Если (ensure(!StackFrames.IsEmpty()))
54   Вызывает StackFrames.Pop()
```

<a id="sym-568561"></a>

## FPCGStack::CreateStackFramePath

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 58 · function

```
bool FPCGStack::CreateStackFramePath(FString & OutString,const UPCGNode * InNode,const UPCGPin * InPin) const
```

AST · строки 58–127

```
61 Объявляет — TStringBuilderWithBuffer<TCHAR, 2048> StringBuilder;
63 Объявляет — auto AddPathSeparator = [&StringBuilder]() { if (StringBuilder.Len()) { StringBuilder << TEXT("/"); } };
71 Если (StackFrames.Num() > 0)
73   Объявляет — FGCScopeGuard Guard;
74   Перебор — for (const FPCGStackFrame& Frame : StackFrames)
76     Если (const UObject* Object = Frame.GetObject_NoGuard())
78       Вызывает AddPathSeparator()
80       Если (!Object)
83         Возвращает false
86       Если (Object->Implements<UPCGGraphExecutionSource>())
88         Операция — StringBuilder << TEXT("EXECUTION SOURCE:") << Object->GetFullName()
90       Иначе
90         Если (Object->IsA<UPCGGraph>())
92           Операция — StringBuilder << TEXT("GRAPH:") << Object->GetFullName()
94         Иначе
94           Если (Object->IsA<UPCGNode>())
96             Операция — StringBuilder << TEXT("NODE:") << Object->GetFName()
98           Иначе
101             Вызывает ensure(false)
102             Операция — StringBuilder << TEXT("UNRECOGNIZED:") << Object->GetFullName()
105     Иначе
105       Если (Frame.LoopIndex != -1)
107         Вызывает AddPathSeparator()
108         Операция — StringBuilder << TEXT("LOOP:") << FString::FromInt(Frame.LoopIndex)
113 Если (InNode)
115   Вызывает AddPathSeparator()
116   Операция — StringBuilder << TEXT("NODE:") << InNode->GetFName().ToString()
118   Если (InPin)
120     Вызывает AddPathSeparator()
121     Операция — StringBuilder << TEXT("PIN:") << InPin->GetFName().ToString()
125 Записывает в OutString значение StringBuilder
126 Возвращает true
```

<a id="sym-568562"></a>

## FPCGStack::CreateStackFramePath::__anon433d1ab90102

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 64 · function

```
FPCGStack::CreateStackFramePath::__anon433d1ab90102()
```

Лямбда AST · строки 64–69

```
63 Захват лямбды — [&StringBuilder]
65 Если (StringBuilder.Len())
67   Операция — StringBuilder << TEXT("/")
```

<a id="sym-568563"></a>

## FPCGStack::GetNumGraphLevels

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 129 · function

```
uint32 FPCGStack::GetNumGraphLevels() const
```

AST · строки 129–145

```
131 Объявляет — uint32 GraphCount = 0;
132 Если (StackFrames.Num() > 0)
134   Объявляет — FGCScopeGuard Guard;
135   Перебор — for (const FPCGStackFrame& Frame : StackFrames)
137     Если (const UObject* FrameObject = Frame.GetObject_NoGuard<UPCGGraph>())
139       Операция — ++GraphCount
144 Возвращает GraphCount
```

<a id="sym-568564"></a>

## FPCGStack::BeginsWith

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 147 · function

```
bool FPCGStack::BeginsWith(const FPCGStack & Other) const
```

AST · строки 147–169

```
149 Если (Other.GetStackFrames().Num() > GetStackFrames().Num())
151   Возвращает false
154 Цикл — for (int32 StackIndex = 0; StackIndex < Other.GetStackFrames().Num(); ++StackIndex)
157   Если (GetTypeHash(Other.GetStackFrames()[StackIndex]) != GetTypeHash(GetStackFrames()[StackIndex]))
159     Возвращает false
162   Если (Other.GetStackFrames()[StackIndex] != GetStackFrames()[StackIndex])
164     Возвращает false
168 Возвращает true
```

<a id="sym-568565"></a>

## FPCGStack::GetRootComponent

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 171 · function

```
const UPCGComponent * FPCGStack::GetRootComponent() const
```

AST · строки 171–174

```
173 Возвращает StackFrames.IsEmpty() ? nullptr : StackFrames[0].GetObject_AnyThread<UPCGComponent>()
```

<a id="sym-568566"></a>

## FPCGStack::GetRootSource

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 176 · function

```
const IPCGGraphExecutionSource * FPCGStack::GetRootSource() const
```

AST · строки 176–179

```
178 Возвращает StackFrames.IsEmpty() ? nullptr : StackFrames[0].GetObject_AnyThread<IPCGGraphExecutionSource>()
```

<a id="sym-568567"></a>

## FPCGStack::GetRootGraph

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 181 · function

```
const UPCGGraph * FPCGStack::GetRootGraph(int32 * OutRootFrameIndex) const
```

AST · строки 181–201

```
183 Если (GetStackFrames().Num() > 0)
185   Объявляет — FGCScopeGuard Guard;
186   Цикл — for (int StackIndex = 0; StackIndex < GetStackFrames().Num(); ++StackIndex)
188     Если (const UPCGGraph* Graph = StackFrames[StackIndex].GetObject_NoGuard<UPCGGraph>())
190       Если (OutRootFrameIndex)
192         Записывает в *OutRootFrameIndex значение StackIndex
195       Возвращает Graph
200 Возвращает nullptr
```

<a id="sym-568568"></a>

## FPCGStack::GetGraphForCurrentFrame

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 203 · function

```
const UPCGGraph * FPCGStack::GetGraphForCurrentFrame() const
```

AST · строки 203–218

```
205 Если (GetStackFrames().Num() > 0)
207   Объявляет — FGCScopeGuard Guard;
208   Цикл — for (int StackIndex = GetStackFrames().Num() - 1; StackIndex >= 0; --StackIndex)
210     Если (const UPCGGraph* Graph = StackFrames[StackIndex].GetObject_AnyThread<UPCGGraph>())
212       Возвращает Graph
217 Возвращает nullptr
```

<a id="sym-568569"></a>

## FPCGStack::GetNearestDynamicSubgraphForCurrentFrame

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 220 · function

```
const UPCGGraph * FPCGStack::GetNearestDynamicSubgraphForCurrentFrame() const
```

AST · строки 220–233

```
224 Цикл — for (int StackIndex = GetStackFrames().Num() - 1; StackIndex >= 2; --StackIndex)
226   Если (StackFrames[StackIndex - 1].IsLoopIndexFrame())
228     Возвращает StackFrames[StackIndex].GetObject_AnyThread<UPCGGraph>()
232 Возвращает nullptr
```

<a id="sym-568570"></a>

## FPCGStack::GetNearestNonInlinedGraphForCurrentFrame

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 235 · function

```
const UPCGGraph * FPCGStack::GetNearestNonInlinedGraphForCurrentFrame() const
```

AST · строки 235–239

```
237 Объявляет — const UPCGGraph* NearestDynamicSubgraph = GetNearestDynamicSubgraphForCurrentFrame();
238 Возвращает NearestDynamicSubgraph ? NearestDynamicSubgraph : GetRootGraph()
```

<a id="sym-568571"></a>

## FPCGStack::GetCurrentFrameNode

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 241 · function

```
const UPCGNode * FPCGStack::GetCurrentFrameNode() const
```

AST · строки 241–244

```
243 Возвращает StackFrames.IsEmpty() ? nullptr : StackFrames.Last().GetObject_AnyThread<UPCGNode>()
```

<a id="sym-568572"></a>

## FPCGStack::GetNodeForCurrentFrame

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 246 · function

```
const UPCGNode * FPCGStack::GetNodeForCurrentFrame() const
```

AST · строки 246–261

```
248 Если (GetStackFrames().Num() > 0)
250   Объявляет — FGCScopeGuard Guard;
251   Цикл — for (int StackIndex = GetStackFrames().Num() - 1; StackIndex >= 0; --StackIndex)
253     Если (const UPCGNode* Node = StackFrames[StackIndex].GetObject_AnyThread<UPCGNode>())
255       Возвращает Node
260 Возвращает nullptr
```

<a id="sym-568573"></a>

## FPCGStack::HasObject

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 263 · function

```
bool FPCGStack::HasObject(const UObject * InObject) const
```

AST · строки 263–275

```
265 Если (GetStackFrames().IsEmpty())
267   Возвращает false
270 Объявляет — FGCScopeGuard Guard;
271 Возвращает !!Algo::FindByPredicate(StackFrames, [InObject](const FPCGStackFrame& Frame) { return Frame.GetObject_NoGuard() == InObject; })
```

<a id="sym-568574"></a>

## FPCGStack::HasObject::__anon433d1ab90202

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 272 · function

```
FPCGStack::HasObject::__anon433d1ab90202(const FPCGStackFrame& Frame)
```

Лямбда AST · строки 272–274

```
271 Захват лямбды — [InObject]
273 Возвращает Frame.GetObject_NoGuard() == InObject
```

<a id="sym-568575"></a>

## FPCGStack::operator ==

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 277 · function

```
bool FPCGStack::operator ==(const FPCGStack & Other) const
```

AST · строки 277–294

```
280 Если (StackFrames.Num() != Other.StackFrames.Num())
282   Возвращает false
285 Цикл — for (int32 i = 0; i < StackFrames.Num(); i++)
287   Если (StackFrames[i] != Other.StackFrames[i])
289     Возвращает false
293 Возвращает true
```

<a id="sym-568576"></a>

## FPCGStack::GetCrc

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 296 · function

```
FPCGCrc FPCGStack::GetCrc() const
```

AST · строки 296–315

```
298 Объявляет — FArchiveCrc32 Ar;
300 Перебор — for (const FPCGStackFrame& StackFrame : StackFrames)
302   Если (!StackFrame.Object.IsNull())
304     Объявляет — TSoftObjectPtr<const UObject> SoftObjectPtr = StackFrame.Object;
305     Операция — Ar << SoftObjectPtr
307   Иначе
309     Объявляет — int32 LoopIndex = StackFrame.LoopIndex;
310     Операция — Ar << LoopIndex
314 Возвращает FPCGCrc(Ar.GetCrc())
```

<a id="sym-568577"></a>

## FPCGStackContext::FPCGStackContext

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 317 · function

```
FPCGStackContext::FPCGStackContext(const FPCGStackContext & InStackContext,const FPCGStack & InCommonParentStack)
```

AST · строки 317–334

```
319 Объявляет — const TArray<FPCGStackFrame>& ParentFrames = InCommonParentStack.StackFrames;
320 Объявляет — const int ParentStackFrameCount = ParentFrames.Num();
322 Объявляет — const TArray<FPCGStack>& InStacks = InStackContext.Stacks;
324 Вызывает Stacks.SetNum(InStacks.Num())
325 Цикл — for(int StackIndex = 0; StackIndex < Stacks.Num(); ++StackIndex)
327   Объявляет — FPCGStack& Stack = Stacks[StackIndex];
328   Объявляет — const FPCGStack& InStack = InStacks[StackIndex];
330   Вызывает Stack.StackFrames.Reserve(InStack.StackFrames.Num() + ParentStackFrameCount)
331   Вызывает Stack.StackFrames.Append(ParentFrames)
332   Вызывает Stack.StackFrames.Append(InStack.StackFrames)
```

<a id="sym-568578"></a>

## FPCGStackContext::PushFrame

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 336 · function

```
int32 FPCGStackContext::PushFrame(const UObject * InFrameObject)
```

AST · строки 336–361

```
338 Если (CurrentStackIndex == INDEX_NONE)
341   Объявляет — FPCGStack& Stack = Stacks.Emplace_GetRef();
342   Вызывает Stack.PushFrame(InFrameObject)
343   Записывает в CurrentStackIndex значение 0
345 Иначе
347   Если (!ensure(Stacks.IsValidIndex(CurrentStackIndex)))
349     Возвращает INDEX_NONE
355   Объявляет — FPCGStack CurrentStack = Stacks[CurrentStackIndex];
356   Вызывает CurrentStack.PushFrame(FPCGStackFrame(InFrameObject))
357   Записывает в CurrentStackIndex значение Stacks.AddUnique(MoveTemp(CurrentStack))
360 Возвращает CurrentStackIndex
```

<a id="sym-568579"></a>

## FPCGStackContext::PopFrame

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 363 · function

```
int32 FPCGStackContext::PopFrame()
```

AST · строки 363–392

```
365 Если (!ensure(Stacks.IsValidIndex(CurrentStackIndex)))
367   Возвращает INDEX_NONE
371 Записывает в CurrentStackIndex значение Stacks.IndexOfByPredicate([&CurrentStack = Stacks[CurrentStackIndex]](const FPCGStack& OtherStack) { const int32 RequiredFrameCount = CurrentStack.StackFrames.Num() - 1; if (OtherStack.StackFrames.Num() != RequiredFrameCount) { return false; } for (int32 i = 0; i < RequiredFrameCount; ++i) { if (OtherStack.StackFrames[i] != CurrentStack.StackFrames[i]) { return false; } } return true; })
389 Вызывает ensure(CurrentStackIndex != INDEX_NONE)
391 Возвращает CurrentStackIndex
```

<a id="sym-568580"></a>

## FPCGStackContext::PopFrame::__anon433d1ab90302

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 372 · function

```
FPCGStackContext::PopFrame::__anon433d1ab90302(const FPCGStack& OtherStack)
```

Лямбда AST · строки 372–388

```
371 Захват лямбды — [&CurrentStack = Stacks[CurrentStackIndex]]
373 Объявляет — const int32 RequiredFrameCount = CurrentStack.StackFrames.Num() - 1;
374 Если (OtherStack.StackFrames.Num() != RequiredFrameCount)
376   Возвращает false
379 Цикл — for (int32 i = 0; i < RequiredFrameCount; ++i)
381   Если (OtherStack.StackFrames[i] != CurrentStack.StackFrames[i])
383     Возвращает false
387 Возвращает true
```

<a id="sym-568581"></a>

## FPCGStackContext::AppendStacks

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 394 · function

```
void FPCGStackContext::AppendStacks(const FPCGStackContext & InStacks)
```

AST · строки 394–410

```
396 Если (!ensure(Stacks.IsValidIndex(CurrentStackIndex)))
398   Завершает вызов без значения
401 Перебор — for (const FPCGStack& SubgraphStack : InStacks.Stacks)
403   Объявляет — FPCGStack& NewStack = Stacks.Emplace_GetRef();
404   Записывает в NewStack.GraphExecutionTaskId значение GraphExecutionTaskId
405   Вызывает NewStack.StackFrames.Reserve(Stacks[CurrentStackIndex].StackFrames.Num() + SubgraphStack.StackFrames.Num())
407   Вызывает NewStack.StackFrames.Append(Stacks[CurrentStackIndex].StackFrames)
408   Вызывает NewStack.StackFrames.Append(SubgraphStack.StackFrames)
```

<a id="sym-568582"></a>

## FPCGStackContext::PrependParentStack

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 412 · function

```
void FPCGStackContext::PrependParentStack(const FPCGStack * InParentStack)
```

AST · строки 412–423

```
414 Если (!InParentStack || InParentStack->StackFrames.IsEmpty())
416   Завершает вызов без значения
419 Перебор — for (FPCGStack& Stack : Stacks)
421   Вызывает Stack.StackFrames.Insert(InParentStack->StackFrames, 0)
```

<a id="sym-568583"></a>

## FPCGStackContext::operator ==

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 425 · function

```
bool FPCGStackContext::operator ==(const FPCGStackContext & Other) const
```

AST · строки 425–428

```
427 Возвращает (CurrentStackIndex == Other.CurrentStackIndex) && (Stacks == Other.Stacks)
```

<a id="sym-568584"></a>

## FPCGStackContext::SetGraphExecutionTaskId

Plugins/PCG/Source/PCG/Private/Graph/PCGStackContext.cpp, строка 430 · function

```
void FPCGStackContext::SetGraphExecutionTaskId(FPCGTaskId InGraphExecutionTaskId)
```

AST · строки 430–439

```
432 Вызывает check(GraphExecutionTaskId == InvalidPCGTaskId)
433 Записывает в GraphExecutionTaskId значение InGraphExecutionTaskId
435 Перебор — for (FPCGStack& Stack : Stacks)
437   Записывает в Stack.GraphExecutionTaskId значение GraphExecutionTaskId
```

<a id="sym-568585"></a>

## FPCGExecutionSourceRef::FPCGExecutionSourceRef

Plugins/PCG/Source/PCG/Private/Grid/PCGExecutionSourceOctree.cpp, строка 8 · function

```
FPCGExecutionSourceRef::FPCGExecutionSourceRef(IPCGGraphExecutionSource * InExecutionSource,const FPCGExecutionSourceOctreeIDSharedRef & InIdShared)
```

AST · строки 8–12

```
9 Инициализирует — : IdShared(InIdShared)
11 Вызывает SetExecutionSource(InExecutionSource)
```

<a id="sym-568586"></a>

## FPCGExecutionSourceRef::SetExecutionSource

Plugins/PCG/Source/PCG/Private/Grid/PCGExecutionSourceOctree.cpp, строка 14 · function

```
void FPCGExecutionSourceRef::SetExecutionSource(IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 14–20

```
16 Записывает в ExecutionSource значение InExecutionSource
17 Записывает в IdShared->WeakExecutionSource значение CastChecked<UObject>(InExecutionSource)
19 Вызывает UpdateBounds()
```

<a id="sym-568587"></a>

## FPCGExecutionSourceRef::IsExecutionSourceValid

Plugins/PCG/Source/PCG/Private/Grid/PCGExecutionSourceOctree.cpp, строка 22 · function

```
bool FPCGExecutionSourceRef::IsExecutionSourceValid() const
```

Возвращает результат IdShared->WeakExecutionSource.IsValid с аргументами /*bEvenIfPendingKill=*/true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–26

```
25 Возвращает IdShared->WeakExecutionSource.IsValid(/*bEvenIfPendingKill=*/true)
```

<a id="sym-568588"></a>

## FPCGExecutionSourceRef::UpdateBounds

Plugins/PCG/Source/PCG/Private/Grid/PCGExecutionSourceOctree.cpp, строка 28 · function

```
void FPCGExecutionSourceRef::UpdateBounds()
```

AST · строки 28–33

```
30 Вызывает check(ExecutionSource)
32 Записывает в Bounds значение ExecutionSource->GetExecutionState().GetBounds()
```

<a id="sym-568589"></a>

## FPCGExecutionSourceOctreeAndMap::FPCGExecutionSourceOctreeAndMap

Plugins/PCG/Source/PCG/Private/Grid/PCGExecutionSourceOctree.cpp, строка 35 · function

```
FPCGExecutionSourceOctreeAndMap::FPCGExecutionSourceOctreeAndMap(const FVector & InOrigin,FVector::FReal InExtent)
```

AST · строки 35–38

```
36 Инициализирует — : Octree(InOrigin, InExtent)
37 Пустое тело функции.
```

<a id="sym-568590"></a>

## FPCGExecutionSourceOctreeAndMap::Reset

Plugins/PCG/Source/PCG/Private/Grid/PCGExecutionSourceOctree.cpp, строка 40 · function

```
void FPCGExecutionSourceOctreeAndMap::Reset(const FVector & InOrigin,FVector::FReal InExtent)
```

AST · строки 40–45

```
42 Объявляет — UE::TWriteScopeLock WriteLock(Lock);
43 Записывает в Octree значение FPCGExecutionSourceOctree(InOrigin, InExtent)
44 Вызывает ExecutionSourceToIdMap.Empty()
```

<a id="sym-568591"></a>

## FPCGExecutionSourceOctreeAndMap::Contains

Plugins/PCG/Source/PCG/Private/Grid/PCGExecutionSourceOctree.cpp, строка 47 · function

```
bool FPCGExecutionSourceOctreeAndMap::Contains(const IPCGGraphExecutionSource * InExecutionSource) const
```

AST · строки 47–52

```
49 Объявляет — UE::TReadScopeLock ReadLock(Lock);
51 Возвращает ExecutionSourceToIdMap.Find(InExecutionSource) != nullptr
```

<a id="sym-568592"></a>

## FPCGExecutionSourceOctreeAndMap::GetBounds

Plugins/PCG/Source/PCG/Private/Grid/PCGExecutionSourceOctree.cpp, строка 54 · function

```
FBox FPCGExecutionSourceOctreeAndMap::GetBounds(const IPCGGraphExecutionSource * InExecutionSource) const
```

AST · строки 54–66

```
56 Объявляет — FBox Bounds(EForceInit::ForceInit);
58 Объявляет — UE::TReadScopeLock ReadLock(Lock);
59 Если (const FPCGExecutionSourceOctreeIDSharedRef* ElementIdPtr = ExecutionSourceToIdMap.Find(InExecutionSource))
61   Объявляет — const FPCGExecutionSourceRef& ExecutionSourceRef = Octree.GetElementById((*ElementIdPtr)->Id);
62   Записывает в Bounds значение ExecutionSourceRef.Bounds.GetBox()
65 Возвращает Bounds
```

<a id="sym-568593"></a>

## FPCGExecutionSourceOctreeAndMap::AddOrUpdateExecutionSource

Plugins/PCG/Source/PCG/Private/Grid/PCGExecutionSourceOctree.cpp, строка 68 · function

```
void FPCGExecutionSourceOctreeAndMap::AddOrUpdateExecutionSource(IPCGGraphExecutionSource * InExecutionSource,FBox & OutBounds,bool & bOutExecutionSourceHasChanged,bool & bOutExecutionSourceWasAdded)
```

AST · строки 68–129

```
70 Записывает в bOutExecutionSourceHasChanged значение false
71 Записывает в bOutExecutionSourceWasAdded значение false
73 Объявляет — UE::TWriteScopeLock WriteLock(Lock);
75 Объявляет — FPCGExecutionSourceOctreeIDSharedRef* ElementIdPtr = ExecutionSourceToIdMap.Find(InExecutionSource);
77 Если (!ElementIdPtr)
80   Объявляет — FPCGExecutionSourceOctreeIDSharedRef IdShared = MakeShared<FPCGExecutionSourceOctreeID>();
81   Объявляет — FPCGExecutionSourceRef ExecutionSourceRef(InExecutionSource, IdShared);
82   Записывает в OutBounds значение ExecutionSourceRef.Bounds.GetBox()
83   Вызывает check(OutBounds.IsValid)
89   Объявляет — FBox LastGeneratedBounds = InExecutionSource->GetExecutionState().GetGeneratedBounds();
90   Если (InExecutionSource->GetExecutionState().IsGenerated() && !LastGeneratedBounds.Equals(OutBounds))
92     Записывает в OutBounds значение LastGeneratedBounds
93     Записывает в ExecutionSourceRef.Bounds значение OutBounds
96   Вызывает Octree.AddElement(ExecutionSourceRef)
98   Записывает в bOutExecutionSourceHasChanged значение true
99   Записывает в bOutExecutionSourceWasAdded значение true
103   Вызывает ExecutionSourceToIdMap.Add(InExecutionSource, MoveTemp(IdShared))
105 Иначе
110   Объявляет — FPCGExecutionSourceRef ExecutionSourceRef = Octree.GetElementById((*ElementIdPtr)->Id);
111   Объявляет — FBox PreviousBounds = ExecutionSourceRef.Bounds.GetBox();
115   Объявляет — const bool bWasStale = !ExecutionSourceRef.IsExecutionSourceValid();
116   Вызывает ExecutionSourceRef.SetExecutionSource(InExecutionSource)
118   Записывает в OutBounds значение ExecutionSourceRef.Bounds.GetBox()
119   Вызывает check(OutBounds.IsValid)
122   Если (bWasStale || !PreviousBounds.Equals(OutBounds))
124     Вызывает Octree.RemoveElement((*ElementIdPtr)->Id)
125     Вызывает Octree.AddElement(ExecutionSourceRef)
126     Записывает в bOutExecutionSourceHasChanged значение true
```

<a id="sym-568594"></a>

## FPCGExecutionSourceOctreeAndMap::RemapExecutionSource

Plugins/PCG/Source/PCG/Private/Grid/PCGExecutionSourceOctree.cpp, строка 131 · function

```
bool FPCGExecutionSourceOctreeAndMap::RemapExecutionSource(const IPCGGraphExecutionSource * InOldExecutionSource,IPCGGraphExecutionSource * InNewExecutionSource,bool & bOutBoundsHasChanged)
```

AST · строки 131–171

```
133 Записывает в bOutBoundsHasChanged значение false
136 Если (!Contains(InOldExecutionSource))
138   Возвращает false
143 Объявляет — UE::TWriteScopeLock WriteLock(Lock);
145 Объявляет — FPCGExecutionSourceOctreeIDSharedRef* ElementIdPtr = ExecutionSourceToIdMap.Find(InOldExecutionSource);
147 Если (!ElementIdPtr)
150   Возвращает false
153 Объявляет — FPCGExecutionSourceOctreeIDSharedRef ElementId = *ElementIdPtr;
155 Объявляет — FPCGExecutionSourceRef ExecutionSourceRef = Octree.GetElementById(ElementId->Id);
156 Объявляет — FBox PreviousBounds = ExecutionSourceRef.Bounds.GetBox();
157 Вызывает ExecutionSourceRef.SetExecutionSource(InNewExecutionSource)
158 Объявляет — FBox Bounds = ExecutionSourceRef.Bounds.GetBox();
159 Вызывает check(Bounds.IsValid)
162 Записывает в bOutBoundsHasChanged значение !Bounds.Equals(PreviousBounds)
164 Вызывает Octree.RemoveElement((*ElementIdPtr)->Id)
165 Вызывает Octree.AddElement(ExecutionSourceRef)
166 Вызывает ExecutionSourceToIdMap.Remove(InOldExecutionSource)
167 Вызывает ExecutionSourceToIdMap.Add(InNewExecutionSource, MoveTemp(ElementId))
170 Возвращает true
```

<a id="sym-568595"></a>

## FPCGExecutionSourceOctreeAndMap::RemoveExecutionSource

Plugins/PCG/Source/PCG/Private/Grid/PCGExecutionSourceOctree.cpp, строка 173 · function

```
bool FPCGExecutionSourceOctreeAndMap::RemoveExecutionSource(IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 173–188

```
175 Объявляет — UE::TWriteScopeLock WriteLock(Lock);
177 Объявляет — FPCGExecutionSourceOctreeIDSharedRef* ElementIdPtr = ExecutionSourceToIdMap.Find(InExecutionSource);
179 Если (!ElementIdPtr)
181   Возвращает false
184 Вызывает Octree.RemoveElement((*ElementIdPtr)->Id)
185 Вызывает ExecutionSourceToIdMap.Remove(InExecutionSource)
187 Возвращает true
```

<a id="sym-568596"></a>

## FPCGExecutionSourceOctreeAndMap::GetAllExecutionSources

Plugins/PCG/Source/PCG/Private/Grid/PCGExecutionSourceOctree.cpp, строка 190 · function

```
TSet<IPCGGraphExecutionSource * > FPCGExecutionSourceOctreeAndMap::GetAllExecutionSources() const
```

AST · строки 190–206

```
192 Объявляет — UE::TReadScopeLock ReadLock(Lock);
194 Объявляет — TSet<IPCGGraphExecutionSource*> ExecutionSources;
195 Вызывает ExecutionSources.Reserve(ExecutionSourceToIdMap.Num())
197 Перебор — for (const TPair<IPCGGraphExecutionSource*, FPCGExecutionSourceOctreeIDSharedRef>& ExecutionSourceAndId : ExecutionSourceToIdMap)
199   Если (ExecutionSourceAndId.Value->WeakExecutionSource.IsValid(/*bEvenIfPendingKill=*/true))
201     Вызывает ExecutionSources.Add(ExecutionSourceAndId.Key)
205 Возвращает ExecutionSources
```

<a id="sym-568597"></a>

## PCGGridDescriptor::Serialize

Plugins/PCG/Source/PCG/Private/Grid/PCGGridDescriptor.cpp, строка 16 · function

```
void PCGGridDescriptor::Serialize(FArchive & Ar,const TArray<TSoftObjectPtr<UDataLayerAsset>> & InDataLayerAssets,TSoftObjectPtr<UHLODLayer> InHLODLayer)
```

AST · строки 16–29

```
18 Перебор — for (const TSoftObjectPtr<UDataLayerAsset>& DataLayerAsset : InDataLayerAssets)
20   Объявляет — FString DataLayerAssetString = DataLayerAsset.ToString();
21   Операция — Ar << DataLayerAssetString
24 Если (!InHLODLayer.IsNull())
26   Объявляет — FString HLODAssetString = InHLODLayer.ToString();
27   Операция — Ar << HLODAssetString
```

<a id="sym-568598"></a>

## FPCGGridDescriptor::operator ==

Plugins/PCG/Source/PCG/Private/Grid/PCGGridDescriptor.cpp, строка 32 · function

```
bool FPCGGridDescriptor::operator ==(const FPCGGridDescriptor & Other) const
```

AST · строки 32–45

```
35 Если (GridSize == Other.GridSize && bIs2DGrid == Other.bIs2DGrid && bIsRuntime == Other.bIsRuntime && RuntimeHash == Other.RuntimeHash)
37   Ветка препроцессора — #if WITH_EDITORONLY_DATA
38     Возвращает DataLayerAssets == Other.DataLayerAssets && HLODLayer == Other.HLODLayer
39     Ветка препроцессора — #else
40       Возвращает true
44 Возвращает false
```

<a id="sym-568599"></a>

## FPCGGridDescriptor::ComputeHash

Plugins/PCG/Source/PCG/Private/Grid/PCGGridDescriptor.cpp, строка 47 · function

```
uint32 FPCGGridDescriptor::ComputeHash() const
```

AST · строки 47–61

```
50 Объявляет — FArchiveCrc32 Ar(RuntimeHash);
51 Объявляет — FPCGGridDescriptor* NonConstThis = const_cast<FPCGGridDescriptor*>(this);
53 Операция — Ar << NonConstThis->GridSize << NonConstThis->bIs2DGrid << NonConstThis->bIsRuntime
55 Ветка препроцессора — #if WITH_EDITORONLY_DATA
57   Вызывает PCGGridDescriptor::Serialize(Ar, DataLayerAssets, HLODLayer)
60 Возвращает Ar.GetCrc()
```

<a id="sym-568600"></a>

## FPCGGridDescriptor::GetRuntimeHash

Plugins/PCG/Source/PCG/Private/Grid/PCGGridDescriptor.cpp, строка 64 · function

```
uint32 FPCGGridDescriptor::GetRuntimeHash() const
```

AST · строки 64–74

```
66 Если (DataLayerAssets.IsEmpty())
68   Возвращает 0
71 Объявляет — FArchiveCrc32 Ar;
72 Вызывает PCGGridDescriptor::Serialize(Ar, DataLayerAssets, HLODLayer)
73 Возвращает Ar.GetCrc()
```

<a id="sym-568601"></a>

## FPCGGridDescriptor::SetDataLayerAssets

Plugins/PCG/Source/PCG/Private/Grid/PCGGridDescriptor.cpp, строка 76 · function

```
FPCGGridDescriptor & FPCGGridDescriptor::SetDataLayerAssets(const TArray<TSoftObjectPtr<UDataLayerAsset>> & InDataLayerAssets)
```

Границы Ctags · строки 76–82

```
78 Вызывает check(!Hash.IsSet())
79 Записывает в DataLayerAssets значение InDataLayerAssets
80 Вызывает DataLayerAssets.Sort([](const TSoftObjectPtr<UDataLayerAsset>& A, const TSoftObjectPtr<UDataLayerAsset>& B) { return A.ToString() < B.ToString(); })
81 Возвращает *this
```

<a id="sym-568602"></a>

## FPCGGridDescriptor::SetDataLayerAssets::__anon1a6085570102

Plugins/PCG/Source/PCG/Private/Grid/PCGGridDescriptor.cpp, строка 80 · function

```
FPCGGridDescriptor::SetDataLayerAssets::__anon1a6085570102(const TSoftObjectPtr<UDataLayerAsset>& A, const TSoftObjectPtr<UDataLayerAsset>& B)
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — []
80 Возвращает A.ToString() < B.ToString()
```

<a id="sym-568603"></a>

## FPCGGridDescriptor::SetDataLayerAssets

Plugins/PCG/Source/PCG/Private/Grid/PCGGridDescriptor.cpp, строка 84 · function

```
FPCGGridDescriptor & FPCGGridDescriptor::SetDataLayerAssets(const TArray<const UDataLayerAsset * > & InDataLayerAssets)
```

Границы Ctags · строки 84–89

```
86 Объявляет — TArray<TSoftObjectPtr<UDataLayerAsset>> DataLayerAssetPtrs;
87 Вызывает Algo::Transform(InDataLayerAssets, DataLayerAssetPtrs, [](const UDataLayerAsset* DataLayerAsset) { return TSoftObjectPtr<UDataLayerAsset>(const_cast<UDataLayerAsset*>(DataLayerAsset)); })
88 Возвращает SetDataLayerAssets(DataLayerAssetPtrs)
```

<a id="sym-568604"></a>

## FPCGGridDescriptor::SetDataLayerAssets::__anon1a6085570202

Plugins/PCG/Source/PCG/Private/Grid/PCGGridDescriptor.cpp, строка 87 · function

```
FPCGGridDescriptor::SetDataLayerAssets::__anon1a6085570202(const UDataLayerAsset* DataLayerAsset)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — []
87 Возвращает TSoftObjectPtr<UDataLayerAsset>(const_cast<UDataLayerAsset*>(DataLayerAsset))
```

<a id="sym-568605"></a>

## FPCGGridDescriptor::GetDataLayerAssets

Plugins/PCG/Source/PCG/Private/Grid/PCGGridDescriptor.cpp, строка 91 · function

```
void FPCGGridDescriptor::GetDataLayerAssets(TArray<TSoftObjectPtr<UDataLayerAsset>> & OutDataLayerAssets,const UExternalDataLayerAsset * & OutExternalDataLayerAsset) const
```

AST · строки 91–111

```
93 Вызывает OutDataLayerAssets.Empty()
94 Записывает в OutExternalDataLayerAsset значение nullptr
96 Перебор — for (const TSoftObjectPtr<UDataLayerAsset>& DataLayerAssetPtr : DataLayerAssets)
98   Если (UDataLayerAsset* ResolvedAsset = DataLayerAssetPtr.Get())
100     Если (UExternalDataLayerAsset* ExternalDataLayerAsset = Cast<UExternalDataLayerAsset>(ResolvedAsset))
102       Вызывает check(!OutExternalDataLayerAsset)
103       Записывает в OutExternalDataLayerAsset значение ExternalDataLayerAsset
105     Иначе
107       Вызывает OutDataLayerAssets.Add(DataLayerAssetPtr)
```

<a id="sym-568606"></a>

## FPCGGridDescriptor::GetPartitionActorName

Plugins/PCG/Source/PCG/Private/Grid/PCGGridDescriptor.cpp, строка 114 · function

```
FString FPCGGridDescriptor::GetPartitionActorName(const FIntVector & GridCoords) const
```

AST · строки 114–153

```
116 Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> ActorNameBuilder;
118 Если (IsRuntime())
120   Обновляет ActorNameBuilder операцией += с TEXT("PCGRuntimePartitionGridActor_")
122 Иначе
124   Обновляет ActorNameBuilder операцией += с TEXT("PCGPartitionGridActor_")
127 Обновляет ActorNameBuilder операцией += с FString::Printf(TEXT("%d_"), GetGridSize())
129 Если (Is2DGrid())
131   Обновляет ActorNameBuilder операцией += с FString::Printf(TEXT("%d_%d"), GridCoords.X, GridCoords.Y)
133 Иначе
135   Обновляет ActorNameBuilder операцией += с FString::Printf(TEXT("%d_%d_%d"), GridCoords.X, GridCoords.Y, GridCoords.Z)
138 Ветка препроцессора — #if WITH_EDITORONLY_DATA
141   Объявляет — FArchiveCrc32 Ar;
142   Вызывает PCGGridDescriptor::Serialize(Ar, DataLayerAssets, HLODLayer)
144   Объявляет — uint32 NameHash = Ar.GetCrc();
145   Если (NameHash != 0)
147     Обновляет ActorNameBuilder операцией += с FString::Printf(TEXT("_%X"), NameHash)
152 Возвращает ActorNameBuilder.ToString()
```

<a id="sym-568607"></a>

## FPCGGridCellDescriptor::operator ==

Plugins/PCG/Source/PCG/Private/Grid/PCGGridDescriptor.cpp, строка 155 · function

```
bool FPCGGridCellDescriptor::operator ==(const FPCGGridCellDescriptor & InOther) const
```

AST · строки 155–158

```
157 Возвращает Descriptor == InOther.Descriptor && GridCoords == InOther.GridCoords
```

<a id="sym-568608"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Private/Grid/PCGGridDescriptor.cpp, строка 160 · function

```
uint32 GetTypeHash(const FPCGGridCellDescriptor & In)
```

AST · строки 160–163

```
162 Возвращает HashCombine(GetTypeHash(In.Descriptor), GetTypeHash(In.GridCoords))
```

<a id="sym-568609"></a>

## PCGLandscapeCache::CalcSafeIndices

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 39 · function

```
FSafeIndices PCGLandscapeCache::CalcSafeIndices(FVector2D LocalPoint,int32 Stride)
```

AST · строки 39–60

```
41 Вызывает check(Stride != 0)
43 Объявляет — const FVector2D ClampedLocalPoint = LocalPoint.ClampAxes(0.0, FVector2D::FReal(Stride-1));
45 Объявляет — FSafeIndices Result;
46 Объявляет — const int32 CellX0 = FMath::FloorToInt(ClampedLocalPoint.X);
47 Объявляет — const int32 CellY0 = FMath::FloorToInt(ClampedLocalPoint.Y);
48 Объявляет — const int32 CellX1 = FMath::Min(CellX0+1, Stride-1);
49 Объявляет — const int32 CellY1 = FMath::Min(CellY0+1, Stride-1);
51 Записывает в Result.X0Y0 значение CellX0 + CellY0 * Stride
52 Записывает в Result.X1Y0 значение CellX1 + CellY0 * Stride
53 Записывает в Result.X0Y1 значение CellX0 + CellY1 * Stride
54 Записывает в Result.X1Y1 значение CellX1 + CellY1 * Stride
56 Записывает в Result.XFraction значение FMath::Fractional(ClampedLocalPoint.X)
57 Записывает в Result.YFraction значение FMath::Fractional(ClampedLocalPoint.Y)
59 Возвращает Result
```

<a id="sym-568610"></a>

## PCGLandscapeCache::GetCoordinates

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 62 · function

```
FIntPoint PCGLandscapeCache::GetCoordinates(const ULandscapeComponent * LandscapeComponent)
```

AST · строки 62–66

```
64 Вызывает check(LandscapeComponent && LandscapeComponent->ComponentSizeQuads != 0)
65 Возвращает FIntPoint(LandscapeComponent->SectionBaseX / LandscapeComponent->ComponentSizeQuads, LandscapeComponent->SectionBaseY / LandscapeComponent->ComponentSizeQuads)
```

<a id="sym-568611"></a>

## FPCGLandscapeCacheEntry::CreateCacheEntry

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 70 · function

```
TSharedPtr<FPCGLandscapeCacheEntry> FPCGLandscapeCacheEntry::CreateCacheEntry(ULandscapeInfo * LandscapeInfo,ULandscapeComponent * InComponent)
```

AST · строки 70–145

```
72 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGLandscapeCacheEntry::CreateCacheEntry)
74 Если (!IsInGameThread() && !IsInParallelGameThread())
76   Возвращает nullptr
79 Объявляет — FLandscapeComponentDataInterface CDI(InComponent, 0, /*bWorkInEditingLayer=*/false);
82 Если (CDI.GetRawHeightData() == nullptr)
84   Возвращает nullptr
88 Объявляет — const int32 Stride = InComponent->ComponentSizeQuads + 1;
90 Если (Stride <= 0)
92   Возвращает nullptr
95 Объявляет — TSharedPtr<FPCGLandscapeCacheEntry> Result = MakeShared<FPCGLandscapeCacheEntry>();
97 Записывает в Result->PointHalfSize значение InComponent->GetComponentTransform().GetScale3D() * 0.5
98 Записывает в Result->Stride значение Stride
102 Объявляет — FVector WorldPos;
103 Объявляет — FVector WorldTangentX;
104 Объявляет — FVector WorldTangentY;
105 Объявляет — FVector WorldTangentZ;
107 Объявляет — const int32 NumVertices = FMath::Square(Stride);
109 Вызывает Result->PositionsAndNormals.Reserve(2 * NumVertices)
111 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GetWorldPositionTangents)
112 Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
114   Вызывает CDI.GetWorldPositionTangents(Index, WorldPos, WorldTangentX, WorldTangentY, WorldTangentZ)
115   Вызывает Result->PositionsAndNormals.Add(WorldPos)
116   Вызывает Result->PositionsAndNormals.Add(WorldTangentZ)
122 Объявляет — TArray<uint8> LayerCache;
123 Перебор — for (const FLandscapeInfoLayerSettings& Layer : LandscapeInfo->Layers)
125   Объявляет — ULandscapeLayerInfoObject* LayerInfo = Layer.LayerInfoObj;
126   Если (!LayerInfo)
128     Переходит к следующей итерации — continue;
131   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GetWeightmapTextureData)
132   Если (CDI.GetWeightmapTextureData(LayerInfo, LayerCache, /*bUseEditingLayer=*/false, /*bRemoveSubsectionDuplicates=*/true))
134     Вызывает Result->LayerDataNames.Add(Layer.LayerName)
135     Вызывает Result->LayerData.Emplace(MoveTemp(LayerCache))
138   Вызывает LayerCache.Reset()
142 Записывает в Result->bDataLoaded значение true
144 Возвращает Result
```

<a id="sym-568612"></a>

## FPCGLandscapeCacheEntry::GetPoint

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 148 · function

```
void FPCGLandscapeCacheEntry::GetPoint(int32 PointIndex,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 148–185

```
151 Вызывает check(bDataLoaded && PointIndex >= 0 && 2 * PointIndex < PositionsAndNormals.Num())
153 Объявляет — const FVector& Position = PositionsAndNormals[2 * PointIndex];
154 Объявляет — const FVector& Normal = PositionsAndNormals[2 * PointIndex + 1];
156 Объявляет — FVector TangentX;
157 Объявляет — FVector TangentY;
158 Записывает в TangentX значение FVector(Normal.Z, 0.f, -Normal.X)
159 Записывает в TangentY значение Normal ^ TangentX
161 Объявляет — const float Density = 1;
162 Объявляет — const int32 Seed = 1 + PointIndex;
164 Операция — new(&OutPoint) FPCGPoint(FTransform(TangentX.GetSafeNormal(), TangentY.GetSafeNormal(), Normal.GetSafeNormal(), Position), Density, Seed)
165 Записывает в OutPoint.BoundsMin значение -PointHalfSize
166 Записывает в OutPoint.BoundsMax значение PointHalfSize
168 Если (OutMetadata && !LayerData.IsEmpty())
170   Вызывает check(LayerData.Num() == LayerDataNames.Num())
171   Записывает в OutPoint.MetadataEntry значение OutMetadata->AddEntry()
173   Цикл — for(int32 LayerIndex = 0; LayerIndex < LayerData.Num(); ++LayerIndex)
175     Объявляет — const FName& CurrentLayerName = LayerDataNames[LayerIndex];
176     Объявляет — const TArray<uint8>& CurrentLayerData = LayerData[LayerIndex];
178     Если (FPCGMetadataAttributeBase* Attribute = OutMetadata->GetMutableAttribute(CurrentLayerName))
180       Вызывает check(Attribute->GetTypeId() == PCG::Private::MetadataTypes<float>::Id)
181       Вызывает static_cast<FPCGMetadataAttribute<float>*>(Attribute)->SetValue(OutPoint.MetadataEntry, (float)CurrentLayerData[PointIndex] / 255.0f)
```

<a id="sym-568613"></a>

## FPCGLandscapeCacheEntry::GetPointHeightOnly

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 187 · function

```
void FPCGLandscapeCacheEntry::GetPointHeightOnly(int32 PointIndex,FPCGPoint & OutPoint) const
```

AST · строки 187–200

```
190 Вызывает check(bDataLoaded && PointIndex >= 0 && 2 * PointIndex < PositionsAndNormals.Num())
192 Объявляет — const FVector& Position = PositionsAndNormals[2 * PointIndex];
194 Объявляет — const float Density = 1;
195 Объявляет — const int32 Seed = 1 + PointIndex;
197 Операция — new(&OutPoint) FPCGPoint(FTransform(Position), Density, Seed)
198 Записывает в OutPoint.BoundsMin значение -PointHalfSize
199 Записывает в OutPoint.BoundsMax значение PointHalfSize
```

<a id="sym-568614"></a>

## FPCGLandscapeCacheEntry::GetInterpolatedLayerWeights

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 202 · function

```
void FPCGLandscapeCacheEntry::GetInterpolatedLayerWeights(const FVector2D & LocalPoint,TArray<FPCGLandscapeLayerWeight> & OutLayerWeights) const
```

AST · строки 202–230

```
204 Вызывает OutLayerWeights.SetNum(LayerData.Num())
206 Если (!bDataLoaded)
208   Завершает вызов без значения
211 Объявляет — const PCGLandscapeCache::FSafeIndices Indices = PCGLandscapeCache::CalcSafeIndices(LocalPoint, Stride);
213 Если (!LayerData.IsEmpty())
215   Вызывает check(LayerData.Num() == LayerDataNames.Num())
217   Цикл — for(int32 LayerIndex = 0; LayerIndex < LayerData.Num(); ++LayerIndex)
219     Объявляет — FPCGLandscapeLayerWeight& OutLayer = OutLayerWeights[LayerIndex];
220     Записывает в OutLayer.Name значение LayerDataNames[LayerIndex]
222     Объявляет — const TArray<uint8>& CurrentLayerData = LayerData[LayerIndex];
224     Объявляет — const float Y0Data = FMath::Lerp((float)CurrentLayerData[Indices.X0Y0] / 255.0f, (float)CurrentLayerData[Indices.X1Y0] / 255.0f, Indices.XFraction);
225     Объявляет — const float Y1Data = FMath::Lerp((float)CurrentLayerData[Indices.X0Y1] / 255.0f, (float)CurrentLayerData[Indices.X1Y1] / 255.0f, Indices.XFraction);
227     Записывает в OutLayer.Weight значение FMath::Lerp(Y0Data, Y1Data, Indices.YFraction)
```

<a id="sym-568615"></a>

## FPCGLandscapeCacheEntry::GetInterpolatedPointInternal

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 232 · function

```
void FPCGLandscapeCacheEntry::GetInterpolatedPointInternal(const PCGLandscapeCache::FSafeIndices & Indices,FPCGPoint & OutPoint,bool bHeightOnly) const
```

AST · строки 232–274

```
234 Вызывает check(bDataLoaded)
235 Вызывает check(2 * Indices.X1Y1 < PositionsAndNormals.Num())
237 Объявляет — const FVector& PositionX0Y0 = PositionsAndNormals[2 * Indices.X0Y0];
238 Объявляет — const FVector& PositionX1Y0 = PositionsAndNormals[2 * Indices.X1Y0];
239 Объявляет — const FVector& PositionX0Y1 = PositionsAndNormals[2 * Indices.X0Y1];
240 Объявляет — const FVector& PositionX1Y1 = PositionsAndNormals[2 * Indices.X1Y1];
242 Объявляет — const FVector LerpPositionY0 = FMath::Lerp(PositionX0Y0, PositionX1Y0, Indices.XFraction);
243 Объявляет — const FVector LerpPositionY1 = FMath::Lerp(PositionX0Y1, PositionX1Y1, Indices.XFraction);
244 Объявляет — const FVector Position = FMath::Lerp(LerpPositionY0, LerpPositionY1, Indices.YFraction);
246 Объявляет — const int32 Seed = UPCGBlueprintHelpers::ComputeSeedFromPosition(Position);
247 Объявляет — const float Density = 1;
249 Если (bHeightOnly)
251   Операция — new(&OutPoint) FPCGPoint(FTransform(Position), Density, Seed)
253 Иначе
255   Объявляет — const FVector& NormalX0Y0 = PositionsAndNormals[2 * Indices.X0Y0 + 1];
256   Объявляет — const FVector& NormalX1Y0 = PositionsAndNormals[2 * Indices.X1Y0 + 1];
257   Объявляет — const FVector& NormalX0Y1 = PositionsAndNormals[2 * Indices.X0Y1 + 1];
258   Объявляет — const FVector& NormalX1Y1 = PositionsAndNormals[2 * Indices.X1Y1 + 1];
260   Объявляет — const FVector LerpNormalY0 = FMath::Lerp(NormalX0Y0.GetSafeNormal(), NormalX1Y0.GetSafeNormal(), Indices.XFraction).GetSafeNormal();
261   Объявляет — const FVector LerpNormalY1 = FMath::Lerp(NormalX0Y1.GetSafeNormal(), NormalX1Y1.GetSafeNormal(), Indices.XFraction).GetSafeNormal();
262   Объявляет — const FVector Normal = FMath::Lerp(LerpNormalY0, LerpNormalY1, Indices.YFraction);
264   Объявляет — FVector TangentX;
265   Объявляет — FVector TangentY;
266   Записывает в TangentX значение FVector(Normal.Z, 0.f, -Normal.X)
267   Записывает в TangentY значение Normal ^ TangentX
269   Операция — new(&OutPoint) FPCGPoint(FTransform(TangentX.GetSafeNormal(), TangentY.GetSafeNormal(), Normal.GetSafeNormal(), Position), Density, Seed)
272 Записывает в OutPoint.BoundsMin значение -PointHalfSize
273 Записывает в OutPoint.BoundsMax значение PointHalfSize
```

<a id="sym-568616"></a>

## FPCGLandscapeCacheEntry::GetInterpolatedPointMetadataInternal

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 276 · function

```
void FPCGLandscapeCacheEntry::GetInterpolatedPointMetadataInternal(const PCGLandscapeCache::FSafeIndices & Indices,int64 & OutMetadataEntry,UPCGMetadata * OutMetadata) const
```

AST · строки 276–300

```
278 Если (bDataLoaded && OutMetadata && !LayerData.IsEmpty())
280   Вызывает OutMetadata->InitializeOnSet(OutMetadataEntry)
282   Вызывает check(LayerData.Num() == LayerDataNames.Num())
284   Цикл — for (int32 LayerIndex = 0; LayerIndex < LayerData.Num(); ++LayerIndex)
286     Объявляет — const FName& CurrentLayerName = LayerDataNames[LayerIndex];
287     Объявляет — const TArray<uint8>& CurrentLayerData = LayerData[LayerIndex];
288     Вызывает check(Indices.X1Y1 < CurrentLayerData.Num())
290     Если (FPCGMetadataAttribute<float>* Attribute = OutMetadata->FindOrCreateAttribute<float>(CurrentLayerName))
292       Объявляет — const float Y0Data = FMath::Lerp((float)CurrentLayerData[Indices.X0Y0] / 255.0f, (float)CurrentLayerData[Indices.X1Y0] / 255.0f, Indices.XFraction);
293       Объявляет — const float Y1Data = FMath::Lerp((float)CurrentLayerData[Indices.X0Y1] / 255.0f, (float)CurrentLayerData[Indices.X1Y1] / 255.0f, Indices.XFraction);
294       Объявляет — const float Data = FMath::Lerp(Y0Data, Y1Data, Indices.YFraction);
296       Вызывает Attribute->SetValue(OutMetadataEntry, Data)
```

<a id="sym-568617"></a>

## FPCGLandscapeCacheEntry::GetInterpolatedPoint

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 302 · function

```
void FPCGLandscapeCacheEntry::GetInterpolatedPoint(const FVector2D & LocalPoint,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 302–308

```
304 Вызывает check (bDataLoaded)
305 Объявляет — const PCGLandscapeCache::FSafeIndices Indices = PCGLandscapeCache::CalcSafeIndices(LocalPoint, Stride);
306 Вызывает GetInterpolatedPointInternal(Indices, OutPoint)
307 Вызывает GetInterpolatedPointMetadataInternal(Indices, OutPoint.MetadataEntry, OutMetadata)
```

<a id="sym-568618"></a>

## FPCGLandscapeCacheEntry::GetInterpolatedPointMetadataOnly

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 310 · function

```
void FPCGLandscapeCacheEntry::GetInterpolatedPointMetadataOnly(const FVector2D & LocalPoint,int64 & OutMetadataEntry,UPCGMetadata * OutMetadata) const
```

AST · строки 310–315

```
312 Вызывает check(bDataLoaded)
313 Объявляет — const PCGLandscapeCache::FSafeIndices Indices = PCGLandscapeCache::CalcSafeIndices(LocalPoint, Stride);
314 Вызывает GetInterpolatedPointMetadataInternal(Indices, OutMetadataEntry, OutMetadata)
```

<a id="sym-568619"></a>

## FPCGLandscapeCacheEntry::GetInterpolatedPointHeightOnly

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 317 · function

```
void FPCGLandscapeCacheEntry::GetInterpolatedPointHeightOnly(const FVector2D & LocalPoint,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 317–323

```
319 Вызывает check(bDataLoaded)
320 Объявляет — const PCGLandscapeCache::FSafeIndices Indices = PCGLandscapeCache::CalcSafeIndices(LocalPoint, Stride);
321 Вызывает GetInterpolatedPointInternal(Indices, OutPoint, /*bHeightOnly=*/true)
322 Вызывает GetInterpolatedPointMetadataInternal(Indices, OutPoint.MetadataEntry, OutMetadata)
```

<a id="sym-568620"></a>

## FPCGLandscapeCacheEntry::TouchAndLoad

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 325 · function

```
bool FPCGLandscapeCacheEntry::TouchAndLoad(int32 InTouch) const
```

AST · строки 325–339

```
327 Записывает в Touch значение InTouch
329 Если (!bDataLoaded)
331   Объявляет — PCG::TScopeLock ScopeDataLock(DataLock);
332   Если (!bDataLoaded)
334     Возвращает SerializeFromBulkData()
338 Возвращает false
```

<a id="sym-568621"></a>

## FPCGLandscapeCacheEntry::Unload

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 341 · function

```
void FPCGLandscapeCacheEntry::Unload()
```

AST · строки 341–350

```
343 Вызывает check(bDataLoaded)
344 Вызывает PositionsAndNormals.Reset()
345 Вызывает PositionsAndNormals.Shrink()
346 Вызывает LayerData.Reset()
347 Вызывает LayerData.Shrink()
348 Записывает в bDataLoaded значение false
349 Записывает в Touch значение 0
```

<a id="sym-568622"></a>

## FPCGLandscapeCacheEntry::GetMemorySize

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 352 · function

```
int32 FPCGLandscapeCacheEntry::GetMemorySize() const
```

AST · строки 352–361

```
354 Объявляет — int32 MemSize = PositionsAndNormals.GetAllocatedSize();
355 Перебор — for (const TArray<uint8>& Layer : LayerData)
357   Обновляет MemSize операцией += с Layer.GetAllocatedSize()
360 Возвращает MemSize
```

<a id="sym-568623"></a>

## FPCGLandscapeCacheEntry::SerializeToBulkData

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 363 · function

```
void FPCGLandscapeCacheEntry::SerializeToBulkData(EPCGLandscapeCacheSerializationContents SerializationContents)
```

AST · строки 363–406

```
365 Объявляет — const bool bSerializeEverything = SerializationContents == EPCGLandscapeCacheSerializationContents::SerializeAll;
366 Объявляет — const bool bShouldSerializePositionAndNormals = (bSerializeEverything || SerializationContents == EPCGLandscapeCacheSerializationContents::SerializeOnlyPositionsAndNormals);
367 Объявляет — const bool bShouldSerializeLayerData = (bSerializeEverything || SerializationContents == EPCGLandscapeCacheSerializationContents::SerializeOnlyLayerData);
370 Объявляет — TArray<FVector> PositionsAndNormalsTemp;
371 Объявляет — TArray<TArray<uint8>> LayerDataTemp;
372 Объявляет — TArray<FVector>& SerializePositionsAndNormals = bShouldSerializePositionAndNormals ? PositionsAndNormals : PositionsAndNormalsTemp;
373 Объявляет — TArray<TArray<uint8>>& SerializeLayerData = bShouldSerializeLayerData ? LayerData : LayerDataTemp;
377 Вызывает BulkData.Lock(LOCK_READ_WRITE)
379 Объявляет — int32 NumBytes = 0;
381 Обновляет NumBytes операцией += с sizeof(int32) + SerializePositionsAndNormals.Num() * SerializePositionsAndNormals.GetTypeSize()
384 Обновляет NumBytes операцией += с sizeof(int32)
385 Перебор — for (TArray<uint8>& CurrentLayerData : SerializeLayerData)
388   Обновляет NumBytes операцией += с sizeof(int32) + CurrentLayerData.Num() * CurrentLayerData.GetTypeSize()
391 Объявляет — uint8* Dest = (uint8*)BulkData.Realloc(NumBytes);
392 Объявляет — FBufferWriter Ar(Dest, NumBytes);
393 Вызывает Ar.SetIsPersistent(true)
395 Операция — Ar << SerializePositionsAndNormals
397 Объявляет — int32 LayerDataCount = SerializeLayerData.Num();
398 Операция — Ar << LayerDataCount
400 Перебор — for (TArray<uint8>& CurrentLayerData : SerializeLayerData)
402   Операция — Ar << CurrentLayerData
405 Вызывает BulkData.Unlock()
```

<a id="sym-568624"></a>

## FPCGLandscapeCacheEntry::SerializeFromBulkData

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 408 · function

```
bool FPCGLandscapeCacheEntry::SerializeFromBulkData() const
```

AST · строки 408–447

```
410 Вызывает check(!bDataLoaded)
413 Если (!OwningCache.IsValid())
415   Возвращает false
418 Вызывает LLM_SCOPE_BYNAME(TEXT("PCGLandscape"))
421 Объявляет — uint8* Data = nullptr;
422 Вызывает BulkData.GetCopy((void**)&Data)
423 Объявляет — int32 DataSize = BulkData.GetBulkDataSize();
425 Если (!Data)
427   Вызывает UE_LOGF(LogPCG, Error, "Unable to load Landscape Cache Entry bulk data")
428   Возвращает false
431 Объявляет — FBufferReader Ar(Data, DataSize, /*bInFreeOnClose=*/true, /*bIsPersistent=*/true);
433 Операция — Ar << PositionsAndNormals
435 Объявляет — int32 LayerCount = 0;
436 Операция — Ar << LayerCount
438 Вызывает LayerData.SetNum(LayerCount)
440 Цикл — for (int32 LayerIndex = 0; LayerIndex < LayerCount; ++LayerIndex)
442   Операция — Ar << LayerData[LayerIndex]
445 Записывает в bDataLoaded значение true
446 Возвращает true
```

<a id="sym-568625"></a>

## FPCGLandscapeCacheEntry::Serialize

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 449 · function

```
void FPCGLandscapeCacheEntry::Serialize(FArchive & Archive,UObject * Owner,int32 Index,EPCGLandscapeCacheSerializationContents SerializeContents)
```

AST · строки 449–476

```
451 Вызывает LLM_SCOPE_BYTAG(PCG)
454 Если (Archive.IsCooking() && SerializeContents != EPCGLandscapeCacheSerializationContents::SerializeAll && !bDataLoaded)
456   Вызывает SerializeFromBulkData()
463 Если (bDataLoaded && Archive.IsSaving())
465   Вызывает SerializeToBulkData(SerializeContents)
468 Операция — Archive << PointHalfSize
469 Операция — Archive << Stride
470 Операция — Archive << LayerDataNames
474 Вызывает BulkData.SetBulkDataFlags(BULKDATA_Force_NOT_InlinePayload)
475 Вызывает BulkData.Serialize(Archive, Owner, Index)
```

<a id="sym-568626"></a>

## UPCGLandscapeCache::BeginDestroy

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 478 · function

```
void UPCGLandscapeCache::BeginDestroy()
```

AST · строки 478–486

```
480 Вызывает ClearCache()
481 Ветка препроцессора — #if WITH_EDITOR
482   Вызывает TeardownLandscapeCallbacks()
485 Вызывает Super::BeginDestroy()
```

<a id="sym-568627"></a>

## UPCGLandscapeCache::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 489 · function

```
void UPCGLandscapeCache::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 489–498

```
491 Если (PropertyChangedEvent.Property && PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UPCGLandscapeCache, SerializationMode))
494   Записывает в bLoggedNoCacheError значение false
497 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-568628"></a>

## UPCGLandscapeCache::Serialize

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 502 · function

```
void UPCGLandscapeCache::Serialize(FArchive & Archive)
```

AST · строки 502–566

```
504 Вызывает LLM_SCOPE_BYTAG(PCG)
505 Вызывает Archive.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
507 Если (Archive.IsLoading() && Archive.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::PCGLandscapeCacheDefaultSerializationChanged)
510   Записывает в SerializationMode значение EPCGLandscapeCacheSerializationMode::SerializeOnlyAtCook
513 Вызывает Super::Serialize(Archive)
515 Объявляет — const bool bShouldSerializeEntries = (Archive.IsSaving() && (SerializationMode == EPCGLandscapeCacheSerializationMode::AlwaysSerialize || (SerializationMode == EPCGLandscapeCacheSerializationMode::SerializeOnlyAtCook && Archive.IsCooking())));
518 Объявляет — EPCGLandscapeCacheSerializationContents SerializedContents = Archive.IsCooking() ? CookedSerializedContents : EPCGLandscapeCacheSerializationContents::SerializeAll;
523 Вызывает Archive.UsingCustomVersion(FPCGCustomVersion::GUID)
525 Объявляет — int32 DataVersion = FPCGCustomVersion::LatestVersion;
526 Если (Archive.IsLoading())
528   Записывает в DataVersion значение Archive.CustomVer(FPCGCustomVersion::GUID)
532 Объявляет — int32 NumEntries = ((Archive.IsLoading() || !bShouldSerializeEntries) ? 0 : CachedData.Num());
533 Операция — Archive << NumEntries
535 Если (Archive.IsLoading())
537   Вызывает CachedData.Reserve(NumEntries)
539   Цикл — for (int32 EntryIndex = 0; EntryIndex < NumEntries; ++EntryIndex)
541     Объявляет — TPair<FGuid, FIntPoint> Key;
542     Операция — Archive << Key
544     Объявляет — TSharedPtr<FPCGLandscapeCacheEntry> Entry = MakeShared<FPCGLandscapeCacheEntry>();
545     Записывает в Entry->OwningCache значение this
546     Вызывает Entry->Serialize(Archive, this, EntryIndex, SerializedContents)
548     Объявляет — CacheMapKey MapKey(Key.Key, Key.Value, nullptr);
549     Вызывает CachedData.Add(MapKey, MoveTemp(Entry))
552   Ветка препроцессора — #if WITH_EDITOR
553     Записывает в CacheEntryCount значение CachedData.Num()
556 Иначе
556   Если (bShouldSerializeEntries)
558     Объявляет — int32 EntryIndex = 0;
559     Перебор — for (auto& CacheEntry : CachedData)
561       Объявляет — TPair<FGuid, FIntPoint> Key(CacheEntry.Key.LandscapeGuid, CacheEntry.Key.Coordinate);
562       Операция — Archive << Key
563       Вызывает CacheEntry.Value->Serialize(Archive, this, EntryIndex++, SerializedContents)
```

<a id="sym-568629"></a>

## UPCGLandscapeCache::Initialize

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 568 · function

```
void UPCGLandscapeCache::Initialize()
```

AST · строки 568–580

```
570 Если (!bInitialized && GetWorld())
572   Ветка препроцессора — #if WITH_EDITOR
573     Вызывает SetupLandscapeCallbacks()
574     Вызывает CacheLayerNames()
576   Вызывает UpdateCacheWorldKeys()
577   Записывает в bInitialized значение true
```

<a id="sym-568630"></a>

## UPCGLandscapeCache::UpdateCacheWorldKeys

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 582 · function

```
void UPCGLandscapeCache::UpdateCacheWorldKeys()
```

AST · строки 582–607

```
584 Вызывает check(IsInGameThread())
586 Объявляет — AActor* HintActor = Cast<AActor>(GetOuter());
587 Если (!HintActor)
589   Завершает вызов без значения
592 Объявляет — TMap<CacheMapKey, TSharedPtr<FPCGLandscapeCacheEntry>> UpdatedCachedData;
593 Вызывает UpdatedCachedData.Reserve(CachedData.Num())
595 Перебор — for (const TPair<CacheMapKey, TSharedPtr<FPCGLandscapeCacheEntry>>& CacheEntry : CachedData)
597   Объявляет — CacheMapKey Key = CacheEntry.Key;
598   Если (Key.WorldKey == FObjectKey())
600     Записывает в Key значение CacheMapKey(Key.LandscapeGuid, Key.Coordinate, HintActor)
603   Вызывает UpdatedCachedData.Add(Key, CacheEntry.Value)
606 Записывает в CachedData значение MoveTemp(UpdatedCachedData)
```

<a id="sym-568631"></a>

## UPCGLandscapeCache::Tick

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 609 · function

```
void UPCGLandscapeCache::Tick(float DeltaSeconds)
```

AST · строки 609–666

```
611 Вызывает Initialize()
613 Ветка препроцессора — #if !WITH_EDITOR
620   Обновляет TimeSinceLastCleanupInSeconds операцией += с DeltaSeconds
622   Если (TimeSinceLastCleanupInSeconds >= CVarLandscapeCacheGCFrequency.GetValueOnAnyThread())
624     Записывает в TimeSinceLastCleanupInSeconds значение 0
626     Объявляет — const int32 MemoryThresholdInBytes = CVarLandscapeCacheSizeThreshold.GetValueOnAnyThread() * 1024 * 1024;
628     Если (CacheMemorySize > MemoryThresholdInBytes)
630       Объявляет — TArray<TSharedPtr<FPCGLandscapeCacheEntry>> LoadedEntries;
631       Перебор — for(TPair<CacheMapKey, TSharedPtr<FPCGLandscapeCacheEntry>>& CacheEntry : CachedData)
633         Если (CacheEntry.Value->bDataLoaded)
635           Вызывает LoadedEntries.Add(CacheEntry.Value)
639       Вызывает Algo::Sort(LoadedEntries, [](const TSharedPtr<FPCGLandscapeCacheEntry>& A, const TSharedPtr<FPCGLandscapeCacheEntry>& B) { return A->Touch < B->Touch; })
645       Объявляет — int32 EntryIndex = 0;
646       Объявляет — int32 HighestTouchUnloaded = 0;
647       Цикл с условием — while(EntryIndex < LoadedEntries.Num() && CacheMemorySize > MemoryThresholdInBytes)
649         Обновляет CacheMemorySize операцией -= с LoadedEntries[EntryIndex]->GetMemorySize()
650         Записывает в HighestTouchUnloaded значение LoadedEntries[EntryIndex]->Touch
651         Вызывает LoadedEntries[EntryIndex]->Unload()
652         Вызывает check(LoadedEntries[EntryIndex]->GetMemorySize()==0)
653         Операция — ++EntryIndex
657       Цикл с условием — while (EntryIndex < LoadedEntries.Num())
659         Обновляет LoadedEntries[EntryIndex++]->Touch операцией -= с HighestTouchUnloaded
662       Обновляет CacheTouch операцией -= с HighestTouchUnloaded
```

<a id="sym-568632"></a>

## UPCGLandscapeCache::Tick::__anon4f4b0e910102

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 640 · function

```
UPCGLandscapeCache::Tick::__anon4f4b0e910102(const TSharedPtr<FPCGLandscapeCacheEntry>& A, const TSharedPtr<FPCGLandscapeCacheEntry>& B)
```

Лямбда AST · строки 640–642

```
639 Захват лямбды — []
641 Возвращает A->Touch < B->Touch
```

<a id="sym-568633"></a>

## UPCGLandscapeCache::PrimeCache

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 668 · function

```
void UPCGLandscapeCache::PrimeCache()
```

AST · строки 668–744

```
670 Ветка препроцессора — #if WITH_EDITOR
671   Объявляет — UWorld* World = GetWorld();
673   Если (!World)
675     Завершает вызов без значения
679   Объявляет — TArray<TTuple<ULandscapeInfo*, ULandscapeComponent*, CacheMapKey>> CacheEntriesToBuild;
681   Цикл — for (auto It = ULandscapeInfoMap::GetLandscapeInfoMap(World).Map.CreateIterator(); It; ++It)
683     Объявляет — ULandscapeInfo* LandscapeInfo = It.Value();
684     Если (IsValid(LandscapeInfo))
687       Вызывает LandscapeInfo->ForEachLandscapeProxy([this, LandscapeInfo, &CacheEntriesToBuild](ALandscapeProxy* LandscapeProxy) { check(LandscapeProxy); Landscapes.Add(LandscapeProxy); const FGuid LandscapeGuid = LandscapeProxy->GetOriginalLandscapeGuid(); for (ULandscapeComponent* LandscapeComponent : LandscapeProxy->LandscapeComponents) { if (!LandscapeComponent) { continue; } CacheMapKey ComponentKey(LandscapeGuid, PCGLandscapeCache::GetCoordinates(LandscapeComponent), Cast<AActor>(GetOuter())); if (!CachedData.Contains(ComponentKey)) { CacheEntriesToBuild.Emplace(LandscapeInfo, LandscapeComponent, ComponentKey); } } return true; })
712   Объявляет — TArray<TSharedPtr<FPCGLandscapeCacheEntry>> NewEntries;
713   Вызывает NewEntries.SetNum(CacheEntriesToBuild.Num())
715   Вызывает ParallelFor(CacheEntriesToBuild.Num(), [this, &CacheEntriesToBuild, &NewEntries](int32 EntryIndex) { LLM_SCOPE_BYTAG(PCG); FTaskTagScope Scope(ETaskTag::EParallelGameThread); const TTuple<ULandscapeInfo*, ULandscapeComponent*, CacheMapKey>& CacheEntryInfo = CacheEntriesToBuild[EntryIndex]; NewEntries[EntryIndex] = FPCGLandscapeCacheEntry::CreateCacheEntry(CacheEntryInfo.Get<0>(), CacheEntryInfo.Get<1>()); if (NewEntries[EntryIndex]) { NewEntries[EntryIndex]->OwningCache = this; } })
727   Если (SerializationMode != EPCGLandscapeCacheSerializationMode::NeverSerialize)
729     Вызывает Modify()
733   Цикл — for (int32 EntryIndex = 0; EntryIndex < CacheEntriesToBuild.Num(); ++EntryIndex)
735     Если (NewEntries[EntryIndex])
737       Вызывает CachedData.Add(CacheEntriesToBuild[EntryIndex].Get<2>(), MoveTemp(NewEntries[EntryIndex]))
741   Записывает в CacheEntryCount значение CachedData.Num()
742   Вызывает CacheLayerNames()
```

<a id="sym-568634"></a>

## UPCGLandscapeCache::PrimeCache::__anon4f4b0e910202

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 688 · function

```
UPCGLandscapeCache::PrimeCache::__anon4f4b0e910202(ALandscapeProxy* LandscapeProxy)
```

Лямбда AST · строки 688–707

```
687 Захват лямбды — [this, LandscapeInfo, &CacheEntriesToBuild]
689 Вызывает check(LandscapeProxy)
690 Вызывает Landscapes.Add(LandscapeProxy)
691 Объявляет — const FGuid LandscapeGuid = LandscapeProxy->GetOriginalLandscapeGuid();
693 Перебор — for (ULandscapeComponent* LandscapeComponent : LandscapeProxy->LandscapeComponents)
695   Если (!LandscapeComponent)
697     Переходит к следующей итерации — continue;
700   Объявляет — CacheMapKey ComponentKey(LandscapeGuid, PCGLandscapeCache::GetCoordinates(LandscapeComponent), Cast<AActor>(GetOuter()));
701   Если (!CachedData.Contains(ComponentKey))
703     Вызывает CacheEntriesToBuild.Emplace(LandscapeInfo, LandscapeComponent, ComponentKey)
706 Возвращает true
```

<a id="sym-568635"></a>

## UPCGLandscapeCache::PrimeCache::__anon4f4b0e910302

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 716 · function

```
UPCGLandscapeCache::PrimeCache::__anon4f4b0e910302(int32 EntryIndex)
```

Лямбда AST · строки 716–725

```
715 Захват лямбды — [this, &CacheEntriesToBuild, &NewEntries]
717 Вызывает LLM_SCOPE_BYTAG(PCG)
718 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelGameThread);
719 Объявляет — const TTuple<ULandscapeInfo*, ULandscapeComponent*, CacheMapKey>& CacheEntryInfo = CacheEntriesToBuild[EntryIndex];
720 Записывает в NewEntries[EntryIndex] значение FPCGLandscapeCacheEntry::CreateCacheEntry(CacheEntryInfo.Get<0>(), CacheEntryInfo.Get<1>())
721 Если (NewEntries[EntryIndex])
723   Записывает в NewEntries[EntryIndex]->OwningCache значение this
```

<a id="sym-568636"></a>

## UPCGLandscapeCache::ClearCache

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 746 · function

```
void UPCGLandscapeCache::ClearCache()
```

AST · строки 746–758

```
748 Если (SerializationMode != EPCGLandscapeCacheSerializationMode::NeverSerialize)
750   Вызывает Modify()
753 Вызывает CachedData.Reset()
754 Вызывает CachedLayerNames.Reset()
755 Ветка препроцессора — #if WITH_EDITOR
756   Записывает в CacheEntryCount значение 0
```

<a id="sym-568637"></a>

## UPCGLandscapeCache::TakeOwnership

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 760 · function

```
void UPCGLandscapeCache::TakeOwnership(UPCGLandscapeCache * InLandscapeCache)
```

AST · строки 760–798

```
762 Если (SerializationMode != EPCGLandscapeCacheSerializationMode::NeverSerialize)
764   Вызывает Modify(/*bAlwaysMarkDirty=*/false)
767 Вызывает InLandscapeCache->UpdateCacheWorldKeys()
768 Объявляет — bool bShouldDirty = false;
770 Перебор — for (TPair<CacheMapKey, TSharedPtr<FPCGLandscapeCacheEntry>>& CacheEntryPair : InLandscapeCache->CachedData)
772   Если (CacheEntryPair.Value && !CachedData.Contains(CacheEntryPair.Key))
774     Записывает в CacheEntryPair.Value->OwningCache значение this
775     Вызывает CachedData.Emplace(CacheEntryPair.Key, MoveTemp(CacheEntryPair.Value))
776     Записывает в CacheEntryPair.Value значение TSharedPtr<FPCGLandscapeCacheEntry>{}
777     Записывает в bShouldDirty значение true
781 Перебор — for (FName LayerName : InLandscapeCache->CachedLayerNames)
783   Объявляет — bool bLayerWasAlreadyPresent = false;
784   Вызывает CachedLayerNames.Add(LayerName, &bLayerWasAlreadyPresent)
785   Обновляет bShouldDirty операцией |= с !bLayerWasAlreadyPresent
788 Вызывает InLandscapeCache->ClearCache()
790 Ветка препроцессора — #if WITH_EDITOR
791   Записывает в CacheEntryCount значение CachedData.Num()
794 Если (bShouldDirty && SerializationMode != EPCGLandscapeCacheSerializationMode::NeverSerialize)
796   Вызывает MarkPackageDirty()
```

<a id="sym-568638"></a>

## UPCGLandscapeCache::AreCacheEntriesReady

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 800 · function

```
bool UPCGLandscapeCache::AreCacheEntriesReady(const ULandscapeInfo * InLandscapeInfo,const FIntPoint & InMinComponentKey,const FIntPoint & InMaxComponentKey)
```

AST · строки 800–826

```
802 Объявляет — ALandscapeProxy* LandscapeProxy = InLandscapeInfo->GetLandscapeProxy();
803 Цикл — for (int32 ComponentKeyX = InMinComponentKey.X; ComponentKeyX <= InMaxComponentKey.X; ++ComponentKeyX)
805   Цикл — for (int32 ComponentKeyY = InMinComponentKey.Y; ComponentKeyY <= InMaxComponentKey.Y; ++ComponentKeyY)
807     Объявляет — const FIntPoint ComponentKey(ComponentKeyX, ComponentKeyY);
809     Объявляет — bool bOutIsValidEntry = false;
810     Объявляет — const TSharedPtr<const FPCGLandscapeCacheEntry> CacheEntry = GetCacheEntryInternal(InLandscapeInfo, ComponentKey, LandscapeProxy, /*bAllowLoadOrCreate=*/false, bOutIsValidEntry);
812     Если (!bOutIsValidEntry)
814       Переходит к следующей итерации — continue;
818     Если (!CacheEntry || !CacheEntry->bDataLoaded)
820       Возвращает false
825 Возвращает true
```

<a id="sym-568639"></a>

## UPCGLandscapeCache::PrimeCache

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 828 · function

```
void UPCGLandscapeCache::PrimeCache(const ULandscapeInfo * InLandscapeInfo,const FIntPoint & InMinComponentKey,const FIntPoint & InMaxComponentKey)
```

AST · строки 828–838

```
830 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGLandscapeData::PrimeCache)
831 Цикл — for (int32 ComponentKeyX = InMinComponentKey.X; ComponentKeyX <= InMaxComponentKey.X; ++ComponentKeyX)
833   Цикл — for (int32 ComponentKeyY = InMinComponentKey.Y; ComponentKeyY <= InMaxComponentKey.Y; ++ComponentKeyY)
835     Вызывает GetCacheEntry(InLandscapeInfo, FIntPoint(ComponentKeyX, ComponentKeyY))
```

<a id="sym-568640"></a>

## UPCGLandscapeCache::GetCacheEntry

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 840 · function

```
TSharedPtr<const FPCGLandscapeCacheEntry> UPCGLandscapeCache::GetCacheEntry(const ULandscapeInfo * InLandscapeInfo,const FIntPoint & InComponentKey,ALandscapeProxy * InLandscapeProxy,bool bInAllowLoadOrCreate)
```

AST · строки 840–850

```
842 Объявляет — bool bOutIsValidEntry = false;
844 Если (!InLandscapeInfo)
846   Возвращает nullptr
849 Возвращает GetCacheEntryInternal(InLandscapeInfo, InComponentKey, InLandscapeProxy, bInAllowLoadOrCreate, bOutIsValidEntry)
```

<a id="sym-568641"></a>

## UPCGLandscapeCache::GetCacheEntryInternal

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 852 · function

```
TSharedPtr<const FPCGLandscapeCacheEntry> UPCGLandscapeCache::GetCacheEntryInternal(const ULandscapeInfo * InLandscapeInfo,const FIntPoint & InComponentKey,ALandscapeProxy * InLandscapeProxy,bool bInAllowLoadOrCreate,bool & bOutIsValidEntry)
```

AST · строки 852–870

```
855 Записывает в bOutIsValidEntry значение false
857 Ветка препроцессора — #if WITH_EDITOR
859   Возвращает GetOrCreateCacheEntryInternal(InLandscapeInfo, InComponentKey, bInAllowLoadOrCreate, bOutIsValidEntry)
860   Ветка препроцессора — #else
861     Объявляет — ALandscapeProxy* LandscapeProxy = InLandscapeProxy ? InLandscapeProxy : InLandscapeInfo->GetLandscapeProxy();
862     Объявляет — const FGuid LandscapeGuid = LandscapeProxy ? LandscapeProxy->GetOriginalLandscapeGuid() : FGuid();
863     Объявляет — TSharedPtr<const FPCGLandscapeCacheEntry> CacheEntry = GetCacheEntryInternal(LandscapeProxy, LandscapeGuid, InComponentKey, bInAllowLoadOrCreate);
866     Записывает в bOutIsValidEntry значение CacheEntry.IsValid()
868     Возвращает CacheEntry
```

<a id="sym-568642"></a>

## UPCGLandscapeCache::GetOrCreateCacheEntryInternal

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 874 · function

```
TSharedPtr<const FPCGLandscapeCacheEntry> UPCGLandscapeCache::GetOrCreateCacheEntryInternal(const ULandscapeInfo * InLandscapeInfo,const FIntPoint & InComponentKey,bool bInAllowLoadOrCreate,bool & bOutIsValidEntry)
```

AST · строки 874–936

```
876 Записывает в bOutIsValidEntry значение false
878 Объявляет — ULandscapeComponent* LandscapeComponent = InLandscapeInfo->XYtoComponentMap.FindRef(InComponentKey);
879 Если (!LandscapeComponent)
881   Возвращает nullptr
884 Если (SerializationMode == EPCGLandscapeCacheSerializationMode::NeverSerialize && PCGHelpers::IsRuntimeOrPIE())
886   Если (!bLoggedNoCacheError)
888     Вызывает PCGLog::Landscape::LogLandscapeCacheNotAvailableError()
889     Записывает в bLoggedNoCacheError значение true
892   Возвращает nullptr
896 Записывает в bOutIsValidEntry значение true
898 Объявляет — const FGuid LandscapeGuid = (LandscapeComponent->GetLandscapeProxy() ? LandscapeComponent->GetLandscapeProxy()->GetOriginalLandscapeGuid() : FGuid());
899 Объявляет — TSharedPtr<const FPCGLandscapeCacheEntry> CacheEntry = GetCacheEntryInternal(LandscapeComponent->GetLandscapeProxy(), LandscapeGuid, InComponentKey, bInAllowLoadOrCreate);
900 Если (CacheEntry || !bInAllowLoadOrCreate)
902   Возвращает CacheEntry
905 Объявляет — PCG::TUniqueScopeLock WriteLock(CacheLock);
906 Объявляет — CacheMapKey ComponentKey(LandscapeGuid, InComponentKey, LandscapeComponent->GetOwner());
907 Если (const TSharedPtr<FPCGLandscapeCacheEntry>* FoundEntry = CachedData.Find(ComponentKey))
909   Записывает в CacheEntry значение *FoundEntry
911 Иначе
913   Вызывает check(LandscapeComponent->SectionBaseX / LandscapeComponent->ComponentSizeQuads == ComponentKey.Coordinate.X && LandscapeComponent->SectionBaseY / LandscapeComponent->ComponentSizeQuads == ComponentKey.Coordinate.Y)
914   Если (TSharedPtr<FPCGLandscapeCacheEntry> NewEntry = FPCGLandscapeCacheEntry::CreateCacheEntry(LandscapeComponent->GetLandscapeInfo(), LandscapeComponent))
916     Записывает в NewEntry->OwningCache значение this
917     Записывает в CacheEntry значение NewEntry
918     Вызывает CachedData.Add(ComponentKey, NewEntry)
919     Операция — ++CacheEntryCount
923 Если (CacheEntry)
925   Если (CacheEntry->TouchAndLoad(CacheTouch++))
927     Обновляет CacheMemorySize операцией += с CacheEntry->GetMemorySize()
929   Иначе
929     Если (!CacheEntry->bDataLoaded)
931       Записывает в CacheEntry значение nullptr
935 Возвращает CacheEntry
```

<a id="sym-568643"></a>

## UPCGLandscapeCache::GetCacheEntryInternal

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 939 · function

```
TSharedPtr<const FPCGLandscapeCacheEntry> UPCGLandscapeCache::GetCacheEntryInternal(AActor * HintActor,const FGuid & LandscapeGuid,const FIntPoint & ComponentCoordinate,bool bInAllowLoad)
```

AST · строки 939–973

```
941 Объявляет — TSharedPtr<const FPCGLandscapeCacheEntry> CacheEntry = nullptr;
942 Объявляет — CacheMapKey ComponentKey(LandscapeGuid, ComponentCoordinate, HintActor);
945 Ветка препроцессора — #if WITH_EDITOR
946   Объявляет — PCG::TSharedScopeLock ReadLock(CacheLock);
947   Ветка препроцессора — #else
948     Если (!bLoggedNoCacheError && CachedData.IsEmpty())
950       Вызывает UE_LOGF(LogPCG, Error, "PCG Landscape cache is empty; it probably was never serialized. Check the landscape cache object on the PCG World Actor.")
951       Записывает в bLoggedNoCacheError значение true
954 Если (const TSharedPtr<FPCGLandscapeCacheEntry>* FoundEntry = CachedData.Find(ComponentKey))
956   Записывает в CacheEntry значение *FoundEntry
960 Если (CacheEntry && bInAllowLoad)
962   Если (CacheEntry->TouchAndLoad(CacheTouch++))
964     Обновляет CacheMemorySize операцией += с CacheEntry->GetMemorySize()
966   Иначе
966     Если (!CacheEntry->bDataLoaded)
968       Записывает в CacheEntry значение nullptr
972 Возвращает CacheEntry
```

<a id="sym-568644"></a>

## UPCGLandscapeCache::GetLayerNames

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 975 · function

```
TArray<FName> UPCGLandscapeCache::GetLayerNames(ALandscapeProxy * Landscape)
```

AST · строки 975–981

```
977 Ветка препроцессора — #if WITH_EDITOR
978   Объявляет — PCG::TSharedScopeLock ReadLock(CacheLock);
980 Возвращает CachedLayerNames.Array()
```

<a id="sym-568645"></a>

## UPCGLandscapeCache::SampleMetadataOnPoint

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 983 · function

```
void UPCGLandscapeCache::SampleMetadataOnPoint(ALandscapeProxy * Landscape,const FTransform & InTransform,int64 & OutMetadataEntry,UPCGMetadata * OutMetadata)
```

AST · строки 983–1010

```
985 Если (!Landscape || !Landscape->GetWorld() || !OutMetadata || CachedLayerNames.IsEmpty())
987   Завершает вызов без значения
990 Объявляет — ULandscapeInfo* LandscapeInfo = Landscape->GetLandscapeInfo();
991 Если (!LandscapeInfo)
993   Вызывает UE_LOGF(LogPCG, Warning, "Unable to get landscape layer weights because the landscape info is not available (landscape not registered yet?")
994   Завершает вызов без значения
997 Объявляет — const FTransform LandscapeTransform = Landscape->LandscapeActorToWorld();
998 Объявляет — const FVector LocalPoint = LandscapeTransform.InverseTransformPosition(InTransform.GetLocation());
999 Объявляет — const FIntPoint ComponentMapKey(FMath::FloorToInt(LocalPoint.X / LandscapeInfo->ComponentSizeQuads), FMath::FloorToInt(LocalPoint.Y / LandscapeInfo->ComponentSizeQuads));
1001 Объявляет — TSharedPtr<const FPCGLandscapeCacheEntry> CacheEntry = GetCacheEntry(LandscapeInfo, ComponentMapKey, Landscape);
1003 Если (!CacheEntry || CacheEntry->LayerData.IsEmpty())
1005   Завершает вызов без значения
1008 Объявляет — const FVector2D ComponentLocalPoint(LocalPoint.X - ComponentMapKey.X * LandscapeInfo->ComponentSizeQuads, LocalPoint.Y - ComponentMapKey.Y * LandscapeInfo->ComponentSizeQuads);
1009 Вызывает CacheEntry->GetInterpolatedPointMetadataOnly(ComponentLocalPoint, OutMetadataEntry, OutMetadata)
```

<a id="sym-568646"></a>

## UPCGLandscapeCache::SetupLandscapeCallbacks

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 1013 · function

```
void UPCGLandscapeCache::SetupLandscapeCallbacks()
```

AST · строки 1013–1053

```
1016 Вызывает TeardownLandscapeCallbacks()
1018 Объявляет — UWorld* World = GetWorld();
1019 Если (!World)
1021   Завершает вызов без значения
1025 Объявляет — TArray<AActor*> FoundLandscapes;
1026 Вызывает UGameplayStatics::GetAllActorsOfClass(World, ALandscapeProxy::StaticClass(), FoundLandscapes)
1028 Перебор — for (AActor* FoundLandscape : FoundLandscapes)
1030   Объявляет — ALandscapeProxy* Landscape = CastChecked<ALandscapeProxy>(FoundLandscape);
1032   Вызывает Landscapes.Add(Landscape)
1035 Если (ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>())
1037   Вызывает LandscapeSubsystem->OnLandscapeProxyComponentDataChanged().AddUObject(this, &UPCGLandscapeCache::OnLandscapeChanged)
1041 Если (GEngine)
1043   Вызывает GEngine->OnActorMoved().AddUObject(this, &UPCGLandscapeCache::OnLandscapeMoved)
1044   Вызывает GEngine->OnLevelActorAdded().AddUObject(this, &UPCGLandscapeCache::OnLandscapeAdded)
1045   Вызывает GEngine->OnLevelActorDeleted().AddUObject(this, &UPCGLandscapeCache::OnLandscapeDeleted)
1049 Если (!World->IsPlayInEditor() && World->IsPartitionedWorld() && World->PersistentLevel)
1051   Вызывает World->PersistentLevel->OnLoadedActorAddedToLevelEvent.AddUObject(this, &UPCGLandscapeCache::OnLandscapeLoaded)
```

<a id="sym-568647"></a>

## UPCGLandscapeCache::TeardownLandscapeCallbacks

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 1055 · function

```
void UPCGLandscapeCache::TeardownLandscapeCallbacks()
```

AST · строки 1055–1076

```
1057 Если (GEngine)
1059   Вызывает GEngine->OnActorMoved().RemoveAll(this)
1060   Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
1061   Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
1064 Если (UWorld* World = GetWorld())
1066   Если (ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>())
1068     Вызывает LandscapeSubsystem->OnLandscapeProxyComponentDataChanged().RemoveAll(this)
1071   Если (!World->IsPlayInEditor() && World->IsPartitionedWorld() && World->PersistentLevel)
1073     Вызывает World->PersistentLevel->OnLoadedActorAddedToLevelEvent.RemoveAll(this)
```

<a id="sym-568648"></a>

## UPCGLandscapeCache::OnLandscapeChanged

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 1078 · function

```
void UPCGLandscapeCache::OnLandscapeChanged(ALandscapeProxy * InLandscape,const FLandscapeProxyComponentDataChangedParams & InChangeParams)
```

AST · строки 1078–1102

```
1080 Если (!Landscapes.Contains(InLandscape))
1082   Завершает вызов без значения
1085 Объявляет — PCG::TUniqueScopeLock WriteLock(CacheLock);
1088 Вызывает InChangeParams.ForEachComponent([this, InLandscape](const ULandscapeComponent* LandscapeComponent) { if (LandscapeComponent) { const CacheMapKey ComponentKey(InLandscape->GetOriginalLandscapeGuid(), PCGLandscapeCache::GetCoordinates(LandscapeComponent), InLandscape); if (CachedData.Remove(ComponentKey) > 0) { --CacheEntryCount; } } })
1101 Вызывает CacheLayerNames(InLandscape)
```

<a id="sym-568649"></a>

## UPCGLandscapeCache::OnLandscapeChanged::__anon4f4b0e910402

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 1089 · function

```
UPCGLandscapeCache::OnLandscapeChanged::__anon4f4b0e910402(const ULandscapeComponent* LandscapeComponent)
```

Лямбда AST · строки 1089–1099

```
1088 Захват лямбды — [this, InLandscape]
1090 Если (LandscapeComponent)
1092   Объявляет — const CacheMapKey ComponentKey(InLandscape->GetOriginalLandscapeGuid(), PCGLandscapeCache::GetCoordinates(LandscapeComponent), InLandscape);
1094   Если (CachedData.Remove(ComponentKey) > 0)
1096     Операция — --CacheEntryCount
```

<a id="sym-568650"></a>

## UPCGLandscapeCache::OnLandscapeMoved

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 1104 · function

```
void UPCGLandscapeCache::OnLandscapeMoved(AActor * InActor)
```

AST · строки 1104–1118

```
1106 Объявляет — ALandscapeProxy* Landscape = Cast<ALandscapeProxy>(InActor);
1107 Если (!Landscape || !Landscapes.Contains(Landscape))
1109   Завершает вызов без значения
1112 Объявляет — PCG::TUniqueScopeLock WriteLock(CacheLock);
1115 Вызывает RemoveComponentFromCache_Unsafe(Landscape)
1117 Вызывает CacheLayerNames(Landscape)
```

<a id="sym-568651"></a>

## UPCGLandscapeCache::OnLandscapeDeleted

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 1120 · function

```
void UPCGLandscapeCache::OnLandscapeDeleted(AActor * Actor)
```

AST · строки 1120–1133

```
1122 Объявляет — ALandscapeProxy* LandscapeProxy = Cast<ALandscapeProxy>(Actor);
1123 Если (!LandscapeProxy || !Landscapes.Contains(LandscapeProxy))
1125   Завершает вызов без значения
1128 Объявляет — PCG::TUniqueScopeLock WriteLock(CacheLock);
1130 Вызывает RemoveComponentFromCache_Unsafe(LandscapeProxy)
1132 Вызывает Landscapes.Remove(LandscapeProxy)
```

<a id="sym-568652"></a>

## UPCGLandscapeCache::OnLandscapeLoaded

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 1135 · function

```
void UPCGLandscapeCache::OnLandscapeLoaded(AActor & Actor)
```

Передаёт управление OnLandscapeAdded с аргументами &Actor. Сам вызов записан как отдельная инструкция.

AST · строки 1135–1138

```
1137 Вызывает OnLandscapeAdded(&Actor)
```

<a id="sym-568653"></a>

## UPCGLandscapeCache::OnLandscapeAdded

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 1140 · function

```
void UPCGLandscapeCache::OnLandscapeAdded(AActor * Actor)
```

AST · строки 1140–1148

```
1142 Если (ALandscapeProxy* LandscapeProxy = Cast<ALandscapeProxy>(Actor))
1144   Вызывает Landscapes.Add(LandscapeProxy)
```

<a id="sym-568654"></a>

## UPCGLandscapeCache::CacheLayerNames

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 1150 · function

```
void UPCGLandscapeCache::CacheLayerNames()
```

AST · строки 1150–1161

```
1152 Вызывает CachedLayerNames.Reset()
1154 Перебор — for (TWeakObjectPtr<ALandscapeProxy> Landscape : Landscapes)
1156   Если (Landscape.Get())
1158     Вызывает CacheLayerNames(Landscape.Get())
```

<a id="sym-568655"></a>

## UPCGLandscapeCache::RemoveComponentFromCache_Unsafe

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 1163 · function

```
void UPCGLandscapeCache::RemoveComponentFromCache_Unsafe(const ALandscapeProxy * LandscapeProxy)
```

AST · строки 1163–1177

```
1165 Вызывает check(LandscapeProxy)
1166 Вызывает LandscapeProxy->ForEachComponent<ULandscapeComponent>(/*bIncludeFromChildActors=*/false, [this, LandscapeProxy](const ULandscapeComponent* LandscapeComponent) { if (LandscapeComponent) { const CacheMapKey ComponentKey(LandscapeProxy->GetOriginalLandscapeGuid(), PCGLandscapeCache::GetCoordinates(LandscapeComponent), LandscapeProxy); if (CachedData.Remove(ComponentKey) > 0) { --CacheEntryCount; } } })
```

<a id="sym-568656"></a>

## UPCGLandscapeCache::RemoveComponentFromCache_Unsafe::__anon4f4b0e910502

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 1167 · function

```
UPCGLandscapeCache::RemoveComponentFromCache_Unsafe::__anon4f4b0e910502(const ULandscapeComponent* LandscapeComponent)
```

Лямбда AST · строки 1167–1176

```
1166 Захват лямбды — [this, LandscapeProxy]
1168 Если (LandscapeComponent)
1170   Объявляет — const CacheMapKey ComponentKey(LandscapeProxy->GetOriginalLandscapeGuid(), PCGLandscapeCache::GetCoordinates(LandscapeComponent), LandscapeProxy);
1171   Если (CachedData.Remove(ComponentKey) > 0)
1173     Операция — --CacheEntryCount
```

<a id="sym-568657"></a>

## UPCGLandscapeCache::CacheLayerNames

Plugins/PCG/Source/PCG/Private/Grid/PCGLandscapeCache.cpp, строка 1179 · function

```
void UPCGLandscapeCache::CacheLayerNames(ALandscapeProxy * InLandscape)
```

AST · строки 1179–1196

```
1181 Вызывает check(InLandscape)
1183 Если (ULandscapeInfo* LandscapeInfo = InLandscape->GetLandscapeInfo())
1185   Перебор — for (const FLandscapeInfoLayerSettings& Layer : LandscapeInfo->Layers)
1187     Объявляет — ULandscapeLayerInfoObject* LayerInfo = Layer.LayerInfoObj;
1188     Если (!LayerInfo)
1190       Переходит к следующей итерации — continue;
1193     Вызывает CachedLayerNames.Add(Layer.LayerName)
```

<a id="sym-568658"></a>

## APCGPartitionActor::APCGPartitionActor

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 26 · function

```
APCGPartitionActor::APCGPartitionActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–48

```
27 Инициализирует — : Super(ObjectInitializer)
29 Записывает в PCGGridSize значение InvalidPCGGridSizeValue
31 Ветка препроцессора — #if WITH_EDITORONLY_DATA
32   Записывает в bActorLabelEditable значение false
35 Ветка препроцессора — #if WITH_EDITOR
37   Записывает в BoundsComponent значение ObjectInitializer.CreateEditorOnlyDefaultSubobject<UBoxComponent>(this, TEXT("BoundsComponent"))
38   Если (BoundsComponent)
40     Вызывает BoundsComponent->SetCollisionObjectType(ECC_WorldStatic)
41     Вызывает BoundsComponent->SetCollisionResponseToAllChannels(ECR_Ignore)
42     Вызывает BoundsComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
43     Вызывает BoundsComponent->SetGenerateOverlapEvents(false)
44     Вызывает BoundsComponent->SetupAttachment(GetRootComponent())
45     Записывает в BoundsComponent->bDrawOnlyIfSelected значение true
```

<a id="sym-568659"></a>

## APCGPartitionActor::PostLoad

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 50 · function

```
void APCGPartitionActor::PostLoad()
```

AST · строки 50–91

```
52 Вызывает Super::PostLoad()
55 Если (PCGGridSize == InvalidPCGGridSizeValue)
57   Записывает в PCGGridSize значение APCGWorldActor::DefaultPartitionGridSize
60 Ветка препроцессора — #if WITH_EDITOR
61   Если (GetGridSize() != PCGGridSize)
63     Вызывает SetGridSize(PCGGridSize)
67 Ветка препроцессора — #if WITH_EDITORONLY_DATA
69   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::PCGGridDescriptor)
71     Записывает в bRequiresUse2DGridFixup значение true
77 Цикл с условием — while (LocalToOriginal.Contains(nullptr))
79   Вызывает LocalToOriginal.Remove(nullptr)
83 Перебор — for (UPCGComponent* LocalComponent : GetAllLocalPCGComponents())
85   Вызывает LocalComponent->MarkAsLocalComponent()
86   Вызывает LocalComponent->SetGenerationGridSize(PCGGridSize)
87   Вызывает LocalComponent->ConditionalPostLoad()
90 Записывает в bWasPostCreatedLoaded значение true
```

<a id="sym-568660"></a>

## APCGPartitionActor::BeginDestroy

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 93 · function

```
void APCGPartitionActor::BeginDestroy()
```

AST · строки 93–98

```
95 Вызывает UnregisterPCG()
97 Вызывает Super::BeginDestroy()
```

<a id="sym-568661"></a>

## APCGPartitionActor::Serialize

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 100 · function

```
void APCGPartitionActor::Serialize(FArchive & Ar)
```

AST · строки 100–171

```
102 Вызывает LLM_SCOPE_BYTAG(PCG)
104 Ветка препроцессора — #if WITH_EDITOR
105   Объявляет — TMap<TObjectPtr<UPCGComponent>, TSoftObjectPtr<UPCGComponent>> LocalToOriginalCopy;
106   Объявляет — TMap<TObjectPtr<UPCGComponent>, TSoftObjectPtr<UPCGComponent>> Transients;
107   Объявляет — TSet<TObjectPtr<UPCGComponent>> AddedLoadedPreviewKeys;
109   Если (Ar.IsSaving())
113     Записывает в LocalToOriginalCopy значение MoveTemp(LocalToOriginal)
115     Вызывает LocalToOriginal.Reset()
116     Перебор — for (const auto& It : LocalToOriginalCopy)
118       Если (!ensure(It.Key))
120         Переходит к следующей итерации — continue;
123       Если (!It.Key->HasAnyFlags(RF_Transient))
125         Вызывает LocalToOriginal.Add(It)
127       Иначе
129         Вызывает Transients.Add(It)
136     Перебор — for (const auto& It : LoadedPreviewComponents)
138       Если (UPCGComponent* OriginalComponent = It.Value.Get())
140         Если (OriginalComponent->GetSerializedEditingMode() == EPCGEditorDirtyMode::LoadAsPreview && OriginalComponent->GetEditingMode() == EPCGEditorDirtyMode::Preview)
142           Если (ensure(!LocalToOriginal.Contains(It.Key)))
144             Вызывает LocalToOriginal.Add(It)
145             Вызывает AddedLoadedPreviewKeys.Add(It.Key)
153 Вызывает Super::Serialize(Ar)
155 Ветка препроцессора — #if WITH_EDITOR
156   Если (Ar.IsSaving())
159     Перебор — for (const TObjectPtr<UPCGComponent>& Key : AddedLoadedPreviewKeys)
161       Вызывает LocalToOriginal.Remove(Key)
165     Перебор — for (const auto& It : Transients)
167       Вызывает LocalToOriginal.Add(It)
```

<a id="sym-568662"></a>

## APCGPartitionActor::PostRegisterAllComponents

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 173 · function

```
void APCGPartitionActor::PostRegisterAllComponents()
```

AST · строки 173–188

```
175 Вызывает Super::PostRegisterAllComponents()
177 Ветка препроцессора — #if WITH_EDITOR
178   Вызывает UpdateBoundsComponentExtents()
181 Вызывает RebuildOriginalToLocal()
184 Если (PCGGridSize != InvalidPCGGridSizeValue && !IsRuntimeGenerated())
186   Вызывает RegisterPCG()
```

<a id="sym-568663"></a>

## APCGPartitionActor::RebuildOriginalToLocal

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 190 · function

```
void APCGPartitionActor::RebuildOriginalToLocal()
```

AST · строки 190–202

```
193 Вызывает OriginalToLocal.Reset()
194 Вызывает OriginalToLocal.Reserve(LocalToOriginal.Num())
195 Перебор — for (const auto& It : LocalToOriginal)
197   Если (UPCGComponent* OriginalComponent = It.Value.Get())
199     Вызывает OriginalToLocal.Add(OriginalComponent, It.Key)
```

<a id="sym-568664"></a>

## APCGPartitionActor::PostUnregisterAllComponents

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 204 · function

```
void APCGPartitionActor::PostUnregisterAllComponents()
```

AST · строки 204–209

```
206 Вызывает UnregisterPCG()
208 Вызывает Super::PostUnregisterAllComponents()
```

<a id="sym-568665"></a>

## APCGPartitionActor::BeginPlay

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 211 · function

```
void APCGPartitionActor::BeginPlay()
```

AST · строки 211–245

```
214 Если (!IsRuntimeGenerated() && !HasAnyFlags(RF_Transient))
217   Перебор — for (auto& It : OriginalToLocal)
219     Объявляет — UPCGComponent* OriginalComponent = It.Key.ResolveObjectPtr();
220     Объявляет — UPCGComponent* LocalComponent = It.Value;
221     Если (OriginalComponent && LocalComponent)
224       Если (OriginalComponent->GenerationTrigger == EPCGComponentGenerationTrigger::GenerateOnDemand && OriginalComponent->IsGeneratedOffline())
226         Записывает в LocalComponent->GenerationTrigger значение OriginalComponent->GenerationTrigger
227         Вызывает UE_CLOGF(!LocalComponent->bGenerated, LogPCG, Warning, "PartitionActor '%ls' has a Local component '%ls' which should have been generated offline", *GetName(), *LocalComponent->GetName())
231       Иначе
231         Если ((OriginalComponent->bGenerated || OriginalComponent->IsGenerating()) && ensure(!OriginalComponent->IsManagedByRuntimeGenSystem()))
233           Записывает в LocalComponent->GenerationTrigger значение EPCGComponentGenerationTrigger::GenerateOnLoad
236         Иначе
238           Записывает в LocalComponent->GenerationTrigger значение OriginalComponent->GenerationTrigger
244 Вызывает Super::BeginPlay()
```

<a id="sym-568666"></a>

## APCGPartitionActor::EndPlay

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 247 · function

```
void APCGPartitionActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 247–262

```
250 Если (IsRuntimeGenerated())
252   Объявляет — TMap<TObjectKey<UPCGComponent>, TObjectPtr<UPCGComponent>> OriginalToLocalCopy(OriginalToLocal);
253   Перебор — for (const TTuple<TObjectKey<UPCGComponent>, TObjectPtr<UPCGComponent>>& OriginalToLocalItem : OriginalToLocalCopy)
255     Вызывает RemoveGraphInstance(OriginalToLocalItem.Key.ResolveObjectPtrEvenIfGarbage())
259 Вызывает UnregisterPCG()
261 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-568667"></a>

## APCGPartitionActor::GetDefaultGridSize

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 265 · function

```
uint32 APCGPartitionActor::GetDefaultGridSize(UWorld * InWorld) const
```

AST · строки 265–274

```
267 Если (APCGWorldActor* PCGActor = PCGHelpers::GetPCGWorldActor(InWorld))
269   Возвращает PCGActor->PartitionGridSize
272 Вызывает UE_LOGF(LogPCG, Error, "[APCGPartitionActor::InternalGetDefaultGridSize] PCG World Actor was null. Returning default value")
273 Возвращает APCGWorldActor::DefaultPartitionGridSize
```

<a id="sym-568668"></a>

## APCGPartitionActor::CreateClassActorDesc

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 276 · function

```
TUniquePtr<class FWorldPartitionActorDesc> APCGPartitionActor::CreateClassActorDesc() const
```

AST · строки 276–279

```
278 Возвращает TUniquePtr<FWorldPartitionActorDesc>(new FPCGPartitionActorDesc())
```

<a id="sym-568669"></a>

## APCGPartitionActor::IsUserManaged

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 281 · function

```
bool APCGPartitionActor::IsUserManaged() const
```

AST · строки 281–290

```
284 Если (IsInvalidForPCG())
286   Возвращает true
289 Возвращает Super::IsUserManaged()
```

<a id="sym-568670"></a>

## APCGPartitionActor::UpdateUse2DGridIfNeeded

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 292 · function

```
void APCGPartitionActor::UpdateUse2DGridIfNeeded(bool bInUse2DGrid)
```

AST · строки 292–299

```
294 Если (bRequiresUse2DGridFixup)
296   Записывает в bUse2DGrid значение bInUse2DGrid
297   Записывает в bRequiresUse2DGridFixup значение false
```

<a id="sym-568671"></a>

## APCGPartitionActor::SetInvalidForPCG

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 301 · function

```
void APCGPartitionActor::SetInvalidForPCG()
```

AST · строки 301–308

```
303 Если (!bIsInvalidForPCG)
305   Записывает в bIsInvalidForPCG значение true
306   Вызывает SetActorLabel(TEXT("TO_DELETE_") + GetActorLabel())
```

<a id="sym-568672"></a>

## APCGPartitionActor::GetOriginalComponentSoftObjectPtr

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 310 · function

```
TSoftObjectPtr<UPCGComponent> APCGPartitionActor::GetOriginalComponentSoftObjectPtr(UPCGComponent * LocalComponent) const
```

AST · строки 310–314

```
312 Объявляет — const TSoftObjectPtr<UPCGComponent>* OriginalComponent = LocalToOriginal.Find(LocalComponent);
313 Возвращает OriginalComponent ? *OriginalComponent : TSoftObjectPtr<UPCGComponent>()
```

<a id="sym-568673"></a>

## APCGPartitionActor::GetFixedBounds

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 317 · function

```
FBox APCGPartitionActor::GetFixedBounds() const
```

AST · строки 317–331

```
319 Объявляет — const FVector Center = GetActorLocation();
320 Объявляет — const FVector::FReal HalfGridSize = PCGGridSize / 2.0;
322 Объявляет — FVector Extent(HalfGridSize, HalfGridSize, HalfGridSize);
325 Если (bUse2DGrid)
327   Записывает в Extent.Z значение HALF_WORLD_MAX1
330 Возвращает FBox(Center - Extent, Center + Extent)
```

<a id="sym-568674"></a>

## APCGPartitionActor::GetGridCoord

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 333 · function

```
FIntVector APCGPartitionActor::GetGridCoord() const
```

AST · строки 333–337

```
335 Объявляет — const FVector Center = GetActorLocation();
336 Возвращает UPCGActorHelpers::GetCellCoord(Center, PCGGridSize, bUse2DGrid)
```

<a id="sym-568675"></a>

## APCGPartitionActor::GetGridDescriptor

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 339 · function

```
FPCGGridDescriptor APCGPartitionActor::GetGridDescriptor() const
```

AST · строки 339–366

```
341 Объявляет — FPCGGridDescriptor GridDescriptor = FPCGGridDescriptor() .SetGridSize(GetPCGGridSize()) .SetIs2DGrid(bUse2DGrid) .SetIsRuntime(IsRuntimeGenerated());
348 Если (!IsRuntimeGenerated())
350   Ветка препроцессора — #if WITH_EDITORONLY_DATA
351     Если (GetWorld() && GetWorld()->IsPlayInEditor())
353       Вызывает GridDescriptor.SetRuntimeHash(RuntimeGridDescriptorHash)
355     Иначе
357       Вызывает GridDescriptor.SetDataLayerAssets(GetDataLayerAssets())
358       Вызывает GridDescriptor.SetHLODLayer(GetHLODLayer())
360     Ветка препроцессора — #else
361       Вызывает GridDescriptor.SetRuntimeHash(RuntimeGridDescriptorHash)
365 Возвращает GridDescriptor
```

<a id="sym-568676"></a>

## APCGPartitionActor::Teleport

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 368 · function

```
bool APCGPartitionActor::Teleport(const FVector & NewLocation)
```

AST · строки 368–380

```
371 Вызывает ensureMsgf(bIsRuntimeGenerated, TEXT("Teleporting a non-RuntimeGenerated partition actor '%s'."), *GetActorNameOrLabel())
372 Вызывает ensureMsgf(LocalToOriginal.IsEmpty(), TEXT("Teleporting partition actor '%s' with %d entries in LocalToOriginal."), *GetActorNameOrLabel(), LocalToOriginal.Num())
373 Вызывает ensureMsgf(OriginalToLocal.IsEmpty(), TEXT("Teleporting partition actor '%s' with %d entries in OriginalToLocal (stale derived map)."), *GetActorNameOrLabel(), OriginalToLocal.Num())
375 Вызывает RootComponent->SetMobility(EComponentMobility::Movable)
376 Объявляет — bool bResult = Super::SetActorLocation(NewLocation, /*bSweep=*/false, nullptr, ETeleportType::TeleportPhysics);
377 Вызывает RootComponent->SetMobility(EComponentMobility::Static)
379 Возвращает bResult
```

<a id="sym-568677"></a>

## APCGPartitionActor::RegisterPCG

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 382 · function

```
void APCGPartitionActor::RegisterPCG()
```

AST · строки 382–392

```
384 Если (UPCGSubsystem* Subsystem = GetSubsystem())
386   Если (!bIsRegistered)
388     Вызывает Subsystem->RegisterPartitionActor(this)
389     Записывает в bIsRegistered значение true
```

<a id="sym-568678"></a>

## APCGPartitionActor::UnregisterPCG

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 394 · function

```
void APCGPartitionActor::UnregisterPCG()
```

AST · строки 394–404

```
396 Если (UPCGSubsystem* Subsystem = GetSubsystem())
398   Если (bIsRegistered)
400     Вызывает Subsystem->UnregisterPartitionActor(this)
401     Записывает в bIsRegistered значение false
```

<a id="sym-568679"></a>

## APCGPartitionActor::GetActorBounds

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 406 · function

```
void APCGPartitionActor::GetActorBounds(bool bOnlyCollidingComponents,FVector & Origin,FVector & BoxExtent,bool bIncludeFromChildActors) const
```

AST · строки 406–414

```
408 Вызывает Super::GetActorBounds(bOnlyCollidingComponents, Origin, BoxExtent, bIncludeFromChildActors)
411 Объявляет — FBox Bounds(Origin - BoxExtent, Origin + BoxExtent);
412 Обновляет Bounds операцией += с GetFixedBounds()
413 Вызывает Bounds.GetCenterAndExtents(Origin, BoxExtent)
```

<a id="sym-568680"></a>

## APCGPartitionActor::GetLocalComponent

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 416 · function

```
UPCGComponent * APCGPartitionActor::GetLocalComponent(const UPCGComponent * OriginalComponent) const
```

Возвращает результат GetLocalComponent с аргументами OriginalComponent, /*bRebuildMappingOnNullEntries=*/true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–419

```
418 Возвращает GetLocalComponent(OriginalComponent, /*bRebuildMappingOnNullEntries=*/true)
```

<a id="sym-568681"></a>

## APCGPartitionActor::GetLocalComponent

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 421 · function

```
UPCGComponent * APCGPartitionActor::GetLocalComponent(const UPCGComponent * OriginalComponent,bool bRebuildMappingOnNullEntries) const
```

AST · строки 421–450

```
423 Если (const TObjectPtr<UPCGComponent>* LocalComponent = OriginalToLocal.Find(OriginalComponent))
425   Возвращает *LocalComponent
427 Иначе
427   Если (bRebuildMappingOnNullEntries)
429     Объявляет — bool bNeedsRebuild = OriginalToLocal.Num() != LocalToOriginal.Num();
430     Если (!bNeedsRebuild)
432       Перебор — for (const auto& OriginalToLocalItem : OriginalToLocal)
434         Если (!OriginalToLocalItem.Key.ResolveObjectPtr())
436           Записывает в bNeedsRebuild значение true
437           Выходит из ближайшего цикла или switch — break;
442     Если (bNeedsRebuild)
444       Вызывает const_cast<APCGPartitionActor*>(this)->RebuildOriginalToLocal()
445       Возвращает GetLocalComponent(OriginalComponent, /*bRebuildMappingOnNullEntries=*/false)
449 Возвращает nullptr
```

<a id="sym-568682"></a>

## APCGPartitionActor::GetOriginalComponent

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 452 · function

```
UPCGComponent * APCGPartitionActor::GetOriginalComponent(const UPCGComponent * LocalComponent) const
```

AST · строки 452–456

```
454 Объявляет — const TSoftObjectPtr<UPCGComponent>* OriginalComponent = LocalToOriginal.Find(LocalComponent);
455 Возвращает OriginalComponent ? (*OriginalComponent).Get() : nullptr
```

<a id="sym-568683"></a>

## APCGPartitionActor::CleanupDeadGraphInstances

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 459 · function

```
void APCGPartitionActor::CleanupDeadGraphInstances(bool bRemoveNonNullOnly)
```

Передаёт управление CleanupDeadGraphInstancesInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 459–462

```
461 Вызывает CleanupDeadGraphInstancesInternal()
```

<a id="sym-568684"></a>

## APCGPartitionActor::CleanupDeadGraphInstancesInternal

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 464 · function

```
bool APCGPartitionActor::CleanupDeadGraphInstancesInternal(bool bCleanupTest,TArray<UPCGComponent * > * OutRemovedLocalComponents)
```

AST · строки 464–544

```
466 Объявляет — bool bModified = false;
469 Объявляет — TSet<TObjectKey<UPCGComponent>> DeadOriginalInstances;
470 Перебор — for (const auto& OriginalToLocalItem : OriginalToLocal)
472   Если (!OriginalToLocalItem.Value)
474     Вызывает DeadOriginalInstances.Add(OriginalToLocalItem.Key)
478 Если (!DeadOriginalInstances.IsEmpty())
480   Записывает в bModified значение true
482   Если (!bCleanupTest)
484     Вызывает Modify()
486     Перебор — for (const TObjectKey<UPCGComponent>& DeadInstance : DeadOriginalInstances)
488       Вызывает OriginalToLocal.Remove(DeadInstance)
491     Вызывает LocalToOriginal.Remove(nullptr)
496 Объявляет — TSet<TObjectPtr<UPCGComponent>> DeadLocalInstances;
497 Перебор — for (const auto& LocalToOriginalItem : LocalToOriginal)
499   Если (IsValid(LocalToOriginalItem.Key) && !LocalToOriginalItem.Value.IsValid())
501     Вызывает DeadLocalInstances.Add(LocalToOriginalItem.Key)
505 Если (!DeadLocalInstances.IsEmpty())
507   Записывает в bModified значение true
509   Если (bCleanupTest)
511     Если (OutRemovedLocalComponents)
513       Вызывает OutRemovedLocalComponents->Append(DeadLocalInstances.Array())
516     Возвращает true
519   Вызывает Modify()
521   Перебор — for (const TObjectPtr<UPCGComponent>& DeadInstance : DeadLocalInstances)
523     Вызывает LocalToOriginal.Remove(DeadInstance)
525     Если (DeadInstance)
527       Вызывает DeadInstance->CleanupLocalImmediate(/*bRemoveComponents=*/true)
528       Вызывает DeadInstance->DestroyComponent()
533   Цикл — for (auto It = OriginalToLocal.CreateIterator(); It; ++It)
535     Объявляет — UPCGComponent* ResolvedKey = It.Key().ResolveObjectPtr();
536     Если (!ResolvedKey || !IsValid(ResolvedKey))
538       Вызывает It.RemoveCurrent()
543 Возвращает bModified
```

<a id="sym-568685"></a>

## APCGPartitionActor::AddGraphInstance

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 546 · function

```
void APCGPartitionActor::AddGraphInstance(UPCGComponent * OriginalComponent)
```

AST · строки 546–586

```
548 Если (!OriginalComponent)
550   Завершает вызов без значения
555 Объявляет — UPCGComponent* LocalComponent = GetLocalComponent(OriginalComponent);
557 Если (LocalComponent)
560   Вызывает LocalComponent->SetEditingMode(OriginalComponent->GetEditingMode(), OriginalComponent->GetSerializedEditingMode())
561   Вызывает LocalComponent->SetPropertiesFromOriginal(OriginalComponent)
562   Вызывает LocalComponent->MarkAsLocalComponent()
563   Вызывает LocalComponent->SetGenerationGridSize(PCGGridSize)
564   Завершает вызов без значения
567 Вызывает Modify(!OriginalComponent->IsInPreviewMode())
570 Записывает в LocalComponent значение NewObject<UPCGComponent>(this, NAME_None, OriginalComponent->IsInPreviewMode() ? RF_Transient | RF_NonPIEDuplicateTransient : RF_NoFlags)
571 Вызывает LocalComponent->MarkAsLocalComponent()
572 Вызывает LocalComponent->SetGenerationGridSize(PCGGridSize)
575 Вызывает OriginalToLocal.Emplace(OriginalComponent, LocalComponent)
576 Вызывает LocalToOriginal.Emplace(LocalComponent, OriginalComponent)
579 Вызывает LocalComponent->SetEditingMode(/*InEditingMode=*/OriginalComponent->GetEditingMode(), /*InSerializedEditingMode=*/OriginalComponent->GetEditingMode())
580 Вызывает LocalComponent->SetPropertiesFromOriginal(OriginalComponent)
582 Вызывает LocalComponent->RegisterComponent()
585 Вызывает AddInstanceComponent(LocalComponent)
```

<a id="sym-568686"></a>

## APCGPartitionActor::RemapGraphInstance

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 588 · function

```
void APCGPartitionActor::RemapGraphInstance(const UPCGComponent * OldOriginalComponent,UPCGComponent * NewOriginalComponent)
```

AST · строки 588–623

```
590 Вызывает check(OldOriginalComponent && NewOriginalComponent)
592 Объявляет — UPCGComponent* LocalComponent = GetLocalComponent(OldOriginalComponent);
594 Если (!LocalComponent)
596   Завершает вызов без значения
601 Объявляет — const bool bIsLoading = OldOriginalComponent->HasAnyFlags(RF_WasLoaded);
603 Если (!bIsLoading)
605   Вызывает Modify(!LocalComponent->IsInPreviewMode())
608 Вызывает OriginalToLocal.Remove(OldOriginalComponent)
609 Вызывает LocalToOriginal.Remove(LocalComponent)
611 Вызывает LocalComponent->SetEditingMode(NewOriginalComponent->GetEditingMode(), NewOriginalComponent->GetSerializedEditingMode())
612 Вызывает LocalComponent->SetPropertiesFromOriginal(NewOriginalComponent)
613 Вызывает OriginalToLocal.Emplace(NewOriginalComponent, LocalComponent)
614 Вызывает LocalToOriginal.Emplace(LocalComponent, NewOriginalComponent)
616 Ветка препроцессора — #if WITH_EDITOR
618   Если (!bIsLoading)
620     Вызывает LocalComponent->DirtyGenerated(EPCGComponentDirtyFlag::Actor)
```

<a id="sym-568687"></a>

## APCGPartitionActor::RemapLocalComponent

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 625 · function

```
void APCGPartitionActor::RemapLocalComponent(UPCGComponent * OldLocalComponent,UPCGComponent * NewLocalComponent)
```

AST · строки 625–639

```
627 Вызывает check(OldLocalComponent && NewLocalComponent)
631 Объявляет — TSoftObjectPtr<UPCGComponent> OriginalComponent;
632 Если (!LocalToOriginal.RemoveAndCopyValue(OldLocalComponent, OriginalComponent))
634   Завершает вызов без значения
637 Вызывает LocalToOriginal.Emplace(NewLocalComponent, OriginalComponent)
638 Вызывает RebuildOriginalToLocal()
```

<a id="sym-568688"></a>

## APCGPartitionActor::RemoveGraphInstance

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 641 · function

```
bool APCGPartitionActor::RemoveGraphInstance(UPCGComponent * OriginalComponent)
```

AST · строки 641–695

```
643 Объявляет — UPCGComponent* LocalComponent = GetLocalComponent(OriginalComponent);
645 Если (!LocalComponent)
649   Вызывает CleanupDeadGraphInstancesInternal()
650   Возвращает false
653 Ветка препроцессора — #if !WITH_EDITOR
663   Если (OriginalComponent && !OriginalComponent->IsManagedByRuntimeGenSystem() && OriginalComponent->IsGeneratedOffline())
665     Объявляет — const AActor* OriginalActor = OriginalComponent->GetOwner();
666     Вызывает UE_LOGF(LogPCG, Log, "Original component on actor '%ls' got unloaded but Partition actor '%ls' will not cleanup since it was generated offline. " "If it needs to be cleaned up, call Cleanup on the original component first.", OriginalActor ? *OriginalActor->GetName() : TEXT("UNKNOWN"), *GetName())
668     Возвращает false
672 Вызывает Modify(!LocalComponent->IsInPreviewMode())
675 Вызывает LocalComponent->CancelGeneration()
677 Вызывает OriginalToLocal.Remove(OriginalComponent)
678 Вызывает LocalToOriginal.Remove(LocalComponent)
681 Вызывает LocalComponent->CleanupLocalImmediate(/*bRemoveComponents=*/true)
684 Если (LocalComponent->GetEditingMode() == EPCGEditorDirtyMode::Preview && LocalComponent->GetSerializedEditingMode() == EPCGEditorDirtyMode::LoadAsPreview)
686   Вызывает LocalComponent->UnregisterComponent()
687   Вызывает LoadedPreviewComponents.Emplace(LocalComponent, OriginalComponent)
689 Иначе
691   Вызывает LocalComponent->DestroyComponent()
694 Возвращает OriginalToLocal.IsEmpty() && LoadedPreviewComponents.IsEmpty()
```

<a id="sym-568689"></a>

## APCGPartitionActor::RemoveLocalComponent

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 697 · function

```
void APCGPartitionActor::RemoveLocalComponent(UPCGComponent * LocalComponent)
```

AST · строки 697–708

```
699 Если (!LocalComponent)
701   Завершает вызов без значения
704 Объявляет — UPCGComponent* OriginalComponent = GetOriginalComponent(LocalComponent);
706 Вызывает LocalToOriginal.Remove(LocalComponent)
707 Вызывает OriginalToLocal.Remove(OriginalComponent)
```

<a id="sym-568690"></a>

## APCGPartitionActor::GetSceneOutlinerParent

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 711 · function

```
AActor * APCGPartitionActor::GetSceneOutlinerParent() const
```

AST · строки 711–724

```
713 Объявляет — APCGWorldActor* PCGWorldActor = PCGHelpers::FindPCGWorldActor(GetWorld());
714 Объявляет — ULevel* Level = GetLevel();
716 Если (Level && Level->IsPersistentLevel() && PCGWorldActor)
718   Возвращает PCGWorldActor
720 Иначе
722   Возвращает Super::GetSceneOutlinerParent()
```

<a id="sym-568691"></a>

## APCGPartitionActor::CanEditChange

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 726 · function

```
bool APCGPartitionActor::CanEditChange(const FProperty * InProperty) const
```

AST · строки 726–739

```
728 Если (!Super::CanEditChange(InProperty))
730   Возвращает false
733 Если (InProperty && InProperty->GetFName() == AActor::GetHLODLayerPropertyName())
735   Возвращает false
738 Возвращает true
```

<a id="sym-568692"></a>

## APCGPartitionActor::IsSelectable

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 741 · function

```
bool APCGPartitionActor::IsSelectable() const
```

AST · строки 741–744

```
743 Возвращает IPCGEditorModule::Get() ? IPCGEditorModule::Get()->CanSelectPartitionActors() : true
```

<a id="sym-568693"></a>

## APCGPartitionActor::PostCreation

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 747 · function

```
void APCGPartitionActor::PostCreation(const FPCGGridDescriptor & GridDescriptor)
```

AST · строки 747–779

```
749 Записывает в PCGGridSize значение GridDescriptor.GetGridSize()
750 Записывает в bUse2DGrid значение GridDescriptor.Is2DGrid()
752 Ветка препроцессора — #if WITH_EDITOR
753   Если (!GetWorld()->IsGameWorld() && !GridDescriptor.IsRuntime())
756     Объявляет — TArray<TSoftObjectPtr<UDataLayerAsset>> DescriptorDataLayerAssets;
757     Объявляет — const UExternalDataLayerAsset* DescriptorExternalDataLayerAsset = nullptr;
758     Вызывает GridDescriptor.GetDataLayerAssets(DescriptorDataLayerAssets, DescriptorExternalDataLayerAsset)
761     Вызывает ensure(ExternalDataLayerAsset == DescriptorExternalDataLayerAsset)
763     Записывает в DataLayerAssets значение DescriptorDataLayerAssets
765     Вызывает SetHLODLayer(GridDescriptor.GetHLODLayer().LoadSynchronous())
769   Записывает в RuntimeGridDescriptorHash значение GridDescriptor.GetRuntimeHash()
770   Вызывает SetGridSize(PCGGridSize)
771   Вызывает UpdateBoundsComponentExtents()
773   Вызывает ensure(GetGridDescriptor() == GridDescriptor)
776 Вызывает RegisterPCG()
778 Записывает в bWasPostCreatedLoaded значение true
```

<a id="sym-568694"></a>

## APCGPartitionActor::IsSafeForDeletion

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 781 · function

```
bool APCGPartitionActor::IsSafeForDeletion() const
```

AST · строки 781–793

```
783 Вызывает ensure(IsInGameThread())
784 Перебор — for (const TObjectPtr<UPCGComponent>& PCGComponent : GetAllOriginalPCGComponents())
786   Если (PCGComponent && (PCGComponent->IsGenerating() || PCGComponent->IsCleaningUp()))
788     Возвращает false
792 Возвращает true
```

<a id="sym-568695"></a>

## APCGPartitionActor::HasLocalPCGComponents

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 795 · function

```
bool APCGPartitionActor::HasLocalPCGComponents() const
```

AST · строки 795–798

```
797 Возвращает !LocalToOriginal.IsEmpty()
```

<a id="sym-568696"></a>

## APCGPartitionActor::GetAllLocalPCGComponents

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 800 · function

```
TSet<TObjectPtr<UPCGComponent>> APCGPartitionActor::GetAllLocalPCGComponents() const
```

AST · строки 800–806

```
802 Объявляет — TSet<TObjectPtr<UPCGComponent>> ResultComponents;
803 Вызывает LocalToOriginal.GetKeys(ResultComponents)
805 Возвращает ResultComponents
```

<a id="sym-568697"></a>

## APCGPartitionActor::GetAllOriginalPCGComponents

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 808 · function

```
TSet<TObjectPtr<UPCGComponent>> APCGPartitionActor::GetAllOriginalPCGComponents() const
```

AST · строки 808–820

```
810 Объявляет — TSet<TObjectPtr<UPCGComponent>> ResultComponents;
811 Перебор — for(const TPair<TObjectKey<UPCGComponent>, TObjectPtr<UPCGComponent>>& OriginalPair : OriginalToLocal)
813   Если (UPCGComponent* OriginalComponent = OriginalPair.Key.ResolveObjectPtr())
815     Вызывает ResultComponents.Add(OriginalComponent)
819 Возвращает ResultComponents
```

<a id="sym-568698"></a>

## APCGPartitionActor::GetSubsystem

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 822 · function

```
UPCGSubsystem * APCGPartitionActor::GetSubsystem() const
```

AST · строки 822–825

```
824 Возвращает UPCGSubsystem::GetInstance(GetWorld())
```

<a id="sym-568699"></a>

## APCGPartitionActor::ChangeTransientState

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 828 · function

```
bool APCGPartitionActor::ChangeTransientState(UPCGComponent * OriginalComponent,EPCGEditorDirtyMode EditingMode)
```

AST · строки 828–865

```
830 Вызывает check(OriginalComponent)
833 Если (UPCGComponent* LocalComponent = GetLocalComponent(OriginalComponent))
835   Вызывает LocalComponent->SetEditingMode(/*CurrentEditingMode=*/EditingMode, /*SerializedEditingMode=*/EditingMode)
836   Вызывает LocalComponent->ChangeTransientState(EditingMode)
840 Если (EditingMode != EPCGEditorDirtyMode::Preview)
842   Объявляет — TArray<UPCGComponent*> LocalComponentsToDelete;
844   Перебор — for (const auto& LoadedPreviewLocalToOriginal : LoadedPreviewComponents)
846     Если (LoadedPreviewLocalToOriginal.Value == OriginalComponent)
848       Вызывает LocalComponentsToDelete.Add(LoadedPreviewLocalToOriginal.Key)
853   Вызывает Modify(!LocalComponentsToDelete.IsEmpty())
855   Перебор — for (UPCGComponent* LocalComponent : LocalComponentsToDelete)
857     Вызывает LoadedPreviewComponents.Remove(LocalComponent)
858     Вызывает LocalComponent->ChangeTransientState(EditingMode)
859     Вызывает LocalComponent->CleanupLocalImmediate(/*bRemoveComponents=*/true)
860     Вызывает LocalComponent->DestroyComponent()
864 Возвращает OriginalToLocal.IsEmpty() && LoadedPreviewComponents.IsEmpty()
```

<a id="sym-568700"></a>

## APCGPartitionActor::UpdateBoundsComponentExtents

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 867 · function

```
void APCGPartitionActor::UpdateBoundsComponentExtents()
```

AST · строки 867–874

```
870 Если (BoundsComponent && !bUse2DGrid)
872   Вызывает BoundsComponent->SetBoxExtent(GetFixedBounds().GetExtent())
```

<a id="sym-568701"></a>

## APCGPartitionActor::GetPCGPartitionActorName

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 877 · function

```
FString APCGPartitionActor::GetPCGPartitionActorName(uint32 GridSize,const FIntVector & GridCoords,bool bRuntimeGenerated)
```

AST · строки 877–883

```
879 Объявляет — FPCGGridDescriptor GridDescriptor = FPCGGridDescriptor() .SetGridSize(GridSize) .SetIsRuntime(bRuntimeGenerated);
882 Возвращает GetPCGPartitionActorName(GridDescriptor, GridCoords)
```

<a id="sym-568702"></a>

## APCGPartitionActor::GetPCGPartitionActorName

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActor.cpp, строка 885 · function

```
FString APCGPartitionActor::GetPCGPartitionActorName(const FPCGGridDescriptor & GridDescriptor,const FIntVector & GridCoords)
```

Возвращает результат GridDescriptor.GetPartitionActorName с аргументами GridCoords. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 885–888

```
887 Возвращает GridDescriptor.GetPartitionActorName(GridCoords)
```

<a id="sym-568703"></a>

## FPCGPartitionActorDesc::Init

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActorDesc.cpp, строка 13 · function

```
void FPCGPartitionActorDesc::Init(const AActor * InActor)
```

AST · строки 13–19

```
15 Вызывает FPartitionActorDesc::Init(InActor)
17 Объявляет — const APCGPartitionActor* PartitionActor = CastChecked<APCGPartitionActor>(InActor);
18 Записывает в bUse2DGrid значение PartitionActor->IsUsing2DGrid()
```

<a id="sym-568704"></a>

## FPCGPartitionActorDesc::GetGridDescriptor

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActorDesc.cpp, строка 21 · function

```
FPCGGridDescriptor FPCGPartitionActorDesc::GetGridDescriptor(const FWorldPartitionActorDescInstance * InActorDescInstance) const
```

AST · строки 21–40

```
23 Вызывает check(InActorDescInstance)
24 Объявляет — FPCGGridDescriptor GridDescriptor = FPCGGridDescriptor() .SetGridSize(GridSize) .SetIs2DGrid(bUse2DGrid) .SetIsRuntime(false) .SetHLODLayer(TSoftObjectPtr<UHLODLayer>(GetHLODLayer()));
30 Объявляет — TArray<TSoftObjectPtr<UDataLayerAsset>> DataLayerAssets;
33 Вызывает Algo::Transform(GetDataLayers(), DataLayerAssets, [](const FName& InDataLayerAsset) { return TSoftObjectPtr<UDataLayerAsset>(FSoftObjectPath(InDataLayerAsset.ToString())); })
37 Вызывает GridDescriptor.SetDataLayerAssets(DataLayerAssets)
39 Возвращает GridDescriptor
```

<a id="sym-568705"></a>

## FPCGPartitionActorDesc::GetGridDescriptor::__anone74cff840102

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActorDesc.cpp, строка 34 · function

```
FPCGPartitionActorDesc::GetGridDescriptor::__anone74cff840102(const FName& InDataLayerAsset)
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — []
35 Возвращает TSoftObjectPtr<UDataLayerAsset>(FSoftObjectPath(InDataLayerAsset.ToString()))
```

<a id="sym-568706"></a>

## FPCGPartitionActorDesc::GetGridCoord

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActorDesc.cpp, строка 42 · function

```
FIntVector FPCGPartitionActorDesc::GetGridCoord() const
```

Возвращает результат FIntVector с аргументами GridIndexX, GridIndexY, GridIndexZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает FIntVector(GridIndexX, GridIndexY, GridIndexZ)
```

<a id="sym-568707"></a>

## FPCGPartitionActorDesc::Serialize

Plugins/PCG/Source/PCG/Private/Grid/PCGPartitionActorDesc.cpp, строка 47 · function

```
void FPCGPartitionActorDesc::Serialize(FArchive & Ar)
```

AST · строки 47–98

```
49 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
50 Вызывает FPartitionActorDesc::Serialize(Ar)
52 Если (Ar.IsLoading())
54   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::PCGPartitionActorDesc)
63     Объявляет — const FString ActorNameStr = GetActorName().ToString();
64     Если (ActorNameStr.Contains("_UAID_"))
66       Объявляет — const FString ActorLabelStr = GetActorLabel().ToString();
67       Объявляет — TArray<FString> Tokens;
68       Вызывает ActorLabelStr.ParseIntoArray(Tokens, TEXT("_"))
69       Если (Tokens[0] == TEXT("PCGPartitionActor") && Tokens.Num() == 5)
71         Вызывает TTypeFromString<uint32>::FromString(GridSize, *Tokens[1])
72         Вызывает TTypeFromString<int64>::FromString(GridIndexX, *Tokens[2])
73         Вызывает TTypeFromString<int64>::FromString(GridIndexY, *Tokens[3])
74         Вызывает TTypeFromString<int64>::FromString(GridIndexZ, *Tokens[4])
76       Иначе
78         Записывает в bInvalid значение true
84   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::PCGGridDescriptor)
86     Записывает в bRequiresUse2DGridFixup значение true
90 Если (!bIsDefaultActorDesc)
93   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::PCGGridDescriptor)
95     Операция — Ar << bUse2DGrid
```

<a id="sym-568708"></a>

## FPCGGraphHashContext::FPCGGraphHashContext

Plugins/PCG/Source/PCG/Private/Hash/PCGGraphHashContext.cpp, строка 12 · function

```
FPCGGraphHashContext::FPCGGraphHashContext(UPCGGraphInterface * InGraph)
```

AST · строки 12–18

```
13 Инициализирует — : FPCGObjectHashContext(InGraph)
15 Вызывает check(InGraph)
16 Вызывает InGraph->OnGraphChangedDelegate.AddRaw(this, &FPCGGraphHashContext::OnGraphChanged)
17 Вызывает AddHashPolicy(new FPCGObjectHashPolicyPCGNoHash())
```

<a id="sym-568709"></a>

## FPCGGraphHashContext::~FPCGGraphHashContext

Plugins/PCG/Source/PCG/Private/Hash/PCGGraphHashContext.cpp, строка 20 · function

```
FPCGGraphHashContext::~FPCGGraphHashContext()
```

AST · строки 20–26

```
22 Если (UPCGGraphInterface* Graph = GetObject<UPCGGraphInterface>())
24   Вызывает Graph->OnGraphChangedDelegate.RemoveAll(this)
```

<a id="sym-568710"></a>

## FPCGGraphHashContext::OnGraphChanged

Plugins/PCG/Source/PCG/Private/Hash/PCGGraphHashContext.cpp, строка 28 · function

```
void FPCGGraphHashContext::OnGraphChanged(UPCGGraphInterface * InGraph,EPCGChangeType ChangeType)
```

AST · строки 28–33

```
30 Вызывает ensure(InGraph == GetObject<UPCGGraphInterface>())
32 Вызывает OnChanged().Execute()
```

<a id="sym-568711"></a>

## FPCGGraphHashContext::MakeInstance

Plugins/PCG/Source/PCG/Private/Hash/PCGGraphHashContext.cpp, строка 35 · function

```
FPCGObjectHashContext * FPCGGraphHashContext::MakeInstance(UObject * InObject)
```

AST · строки 35–38

```
37 Возвращает new FPCGGraphHashContext(CastChecked<UPCGGraphInterface>(InObject))
```

<a id="sym-568712"></a>

## PCGObjectHash::__anon01297b0b0102

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 41 · function

```
PCGObjectHash::__anon01297b0b0102(const TArray<FString>& InArgs)
```

Лямбда AST · строки 41–68

```
40 Захват лямбды — []
42 Если (InArgs.Num() < 1)
44   Вызывает UE_LOGF(LogPCG, Warning, "%ls : Requires at least 1 argument. First argument should be the object path.", *GCalculatePCGObjectHashCommandName)
45   Завершает вызов без значения
48 Объявляет — TArray<FString> Args(InArgs);
49 Объявляет — FString ObjectPath;
50 Вызывает Args.HeapPop(ObjectPath)
51 Объявляет — FSoftObjectPath SoftObjectPath(ObjectPath);
53 Объявляет — UObject* ResolvedObject = SoftObjectPath.TryLoad();
54 Если (!ResolvedObject)
56   Вызывает UE_LOGF(LogPCG, Warning, "%ls : Could not find object: '%ls'", *GCalculatePCGObjectHashCommandName, *SoftObjectPath.ToString())
57   Завершает вызов без значения
60 Если (FPCGObjectHash* Hash = FPCGModule::GetPCGModuleChecked().GetConstObjectHashFactory().GetOrCreateObjectHash(ResolvedObject))
62   Вызывает Hash->GetHash(/*bInVerbose=*/true)
64 Иначе
66   Вызывает UE_LOGF(LogPCG, Warning, "%ls : Unsupported object: '%ls'", *GCalculatePCGObjectHashCommandName, *SoftObjectPath.ToString())
```

<a id="sym-568713"></a>

## PCGObjectHash::FPCGObjectHashAnnotation::IsDefault

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 72 · function

```
bool PCGObjectHash::FPCGObjectHashAnnotation::IsDefault() const
```

Результат определяет оператор == для левого операнда Ptr и правого операнда nullptr.

AST · строки 72–75

```
74 Возвращает Ptr == nullptr
```

<a id="sym-568714"></a>

## PCGObjectHash::FPCGObjectHashArchive::Hash

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 88 · function

```
FPCGObjectHash::FHash PCGObjectHash::FPCGObjectHashArchive::Hash(const FPCGObjectHashContext * InContext,TSet<UObject * > & OutObjectReferences,bool bInVerbose,int32 InLevel)
```

AST с фрагментами · строки 88–100

```
90 Вызывает check(InContext)
91 Если (!InContext->IsValid())
93   Возвращает FPCGObjectHash::FHash()
96 Объявляет — FPCGObjectHashArchive Ar(InContext, bInVerbose, InLevel);
97 Вызывает Ar.Compute()
98 Записывает в OutObjectReferences значение Ar.GetObjectReferences()
99 Возвращает Ar.GetHash()
```

<a id="sym-568715"></a>

## PCGObjectHash::FPCGObjectHashArchive::GetObjectReferences

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 102 · function

```
const TSet<UObject * > PCGObjectHash::FPCGObjectHashArchive::GetObjectReferences() const
```

AST · строки 102–105

```
104 Возвращает ObjectReferences
```

<a id="sym-568716"></a>

## PCGObjectHash::FPCGObjectHashArchive::GetHash

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 107 · function

```
FPCGObjectHash::FHash PCGObjectHash::FPCGObjectHashArchive::GetHash() const
```

AST · строки 107–110

```
109 Возвращает LocalHash
```

<a id="sym-568717"></a>

## PCGObjectHash::FPCGObjectHashArchive::FPCGObjectHashArchive

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 113 · function

```
PCGObjectHash::FPCGObjectHashArchive::FPCGObjectHashArchive(const FPCGObjectHashContext * InContext,bool bInVerbose,int32 InLevel)
```

AST · строки 113–124

```
114 Инициализирует — : Context(InContext), bVerbose(bInVerbose), Level(InLevel)
116 Вызывает check(Context && Context->IsValid())
118 Вызывает SetIsPersistent(false)
119 Вызывает SetIsSaving(true)
120 Вызывает SetIsLoading(false)
121 Вызывает SetFilterEditorOnly(false)
123 Записывает в ArShouldSkipBulkData значение true
```

<a id="sym-568718"></a>

## PCGObjectHash::FPCGObjectHashArchive::Compute

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 126 · function

```
void PCGObjectHash::FPCGObjectHashArchive::Compute()
```

AST · строки 126–146

```
128 Вызывает ObjectsToVisit.Reset()
129 Вызывает VisitedObjects.Reset()
130 Вызывает ObjectReferences.Reset()
132 Вызывает ObjectsToVisit.Add(Context->GetObject())
133 Цикл с условием — while (ObjectsToVisit.Num() > 0)
135   Объявляет — UObject* CurObj = ObjectsToVisit.Pop(EAllowShrinking::No);
136   Если (!VisitedObjects.Contains(CurObj))
138     Вызывает VisitedObjects.Add(CurObj)
140     Объявляет — TGuardValue<UObject*> Guard(CurrentObject, CurObj);
141     Вызывает CurObj->Serialize(*this)
145 Записывает в LocalHash значение Hasher.Finalize()
```

<a id="sym-568719"></a>

## PCGObjectHash::FPCGObjectHashArchive::ShouldSkipProperty

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 148 · function

```
bool PCGObjectHash::FPCGObjectHashArchive::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 148–158

```
150 Объявляет — const bool bShouldHashProperty = Context->ShouldHashProperty(CurrentObject, InProperty);
152 Если (!bShouldHashProperty && bVerbose && PCGObjectHash::CVarLogSkippedProperties.GetValueOnAnyThread())
154   Вызывает UE_LOGF(LogPCG, Log, "[PCGHash] %ls  Property skipped: '%ls' (Type: '%ls' - Object : '%ls')", FCString::Tab(Level), *InProperty->GetName(), *CurrentObject->GetClass()->GetName(), *CurrentObject->GetPathName())
157 Возвращает !bShouldHashProperty
```

<a id="sym-568720"></a>

## PCGObjectHash::FPCGObjectHashArchive::operator <<

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 161 · function

```
FArchive & PCGObjectHash::FPCGObjectHashArchive::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 161–179

```
163 Если (int32* IndexPtr = SoftReferenceIndices.Find(Value))
165   Операция — *this << *IndexPtr
167 Иначе
169   Объявляет — int32 VisitingIndex = SoftReferenceIndices.Num();
170   Вызывает SoftReferenceIndices.Add(Value, VisitingIndex)
173   Операция — *this << VisitingIndex
175   Вызывает SerializeSoftObjectPath(*this, Value)
178 Возвращает *this
```

<a id="sym-568721"></a>

## PCGObjectHash::FPCGObjectHashArchive::operator <<

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 181 · function

```
FArchive & PCGObjectHash::FPCGObjectHashArchive::operator <<(UObject * & InObjectReference)
```

Границы Ctags · строки 181–231

```
183 Если (InObjectReference != nullptr)
185   Объявляет — int32* VisitedIndex = ObjectIndices.Find(InObjectReference);
188   Если (!VisitedIndex)
191     Объявляет — int32 VisitingIndex = ObjectIndices.Num();
192     Вызывает ObjectIndices.Add(InObjectReference, VisitingIndex)
195     Операция — *this << VisitingIndex
198     Если (FPCGObjectHash* ObjectReferenceHash = FPCGModule::GetPCGModuleChecked().GetConstObjectHashFactory().GetOrCreateObjectHash(InObjectReference))
200       Вызывает VisitedObjects.Add(InObjectReference)
202       Вызывает ObjectReferences.Add(InObjectReference)
204     Иначе
204       Если (InObjectReference->IsIn(Context->GetObject()) && Context->ShouldHashSubObject(InObjectReference))
207         Вызывает ObjectsToVisit.Add(InObjectReference)
209       Иначе
211         Вызывает VisitedObjects.Add(InObjectReference)
214         Объявляет — FString ObjectReferencePath = InObjectReference->GetPathName();
215         Операция — *this << ObjectReferencePath
217         Если (CVarLogSkippedObjects.GetValueOnAnyThread() && bVerbose)
219           Вызывает UE_LOGF(LogPCG, Log, "[PCGHash] %ls  Object skipped: '%ls' (Type: '%ls')", FCString::Tab(Level), *InObjectReference->GetPathName(), *InObjectReference->GetClass()->GetName())
223   Иначе
226     Операция — *this << *VisitedIndex
230 Возвращает *this
```

<a id="sym-568722"></a>

## PCGObjectHash::FPCGObjectHashArchive::operator <<

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 233 · function

```
FArchive & PCGObjectHash::FPCGObjectHashArchive::operator <<(FLazyObjectPtr & Value)
```

Границы Ctags · строки 233–238

```
236 Вызывает check(0)
237 Возвращает *this
```

<a id="sym-568723"></a>

## PCGObjectHash::FPCGObjectHashArchive::operator <<

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 240 · function

```
FArchive & PCGObjectHash::FPCGObjectHashArchive::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 240–245

```
243 Вызывает check(0)
244 Возвращает *this
```

<a id="sym-568724"></a>

## PCGObjectHash::FPCGObjectHashArchive::Serialize

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 247 · function

```
void PCGObjectHash::FPCGObjectHashArchive::Serialize(void * Data,int64 Num)
```

AST · строки 247–250

```
249 Вызывает Hasher.Update((uint8*)Data, Num)
```

<a id="sym-568725"></a>

## PCGObjectHash::FPCGObjectHashArchive::operator <<

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 254 · function

```
FArchive & PCGObjectHash::FPCGObjectHashArchive::operator <<(class FName & Value)
```

Границы Ctags · строки 254–259

```
256 Объявляет — FString NameAsString = Value.ToString();
257 Операция — *this << NameAsString
258 Возвращает *this
```

<a id="sym-568726"></a>

## FPCGObjectHashContext::FPCGObjectHashContext

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 281 · function

```
FPCGObjectHashContext::FPCGObjectHashContext(UObject * InObject)
```

AST · строки 281–285

```
282 Инициализирует — : Object(InObject)
283 Пустое тело функции.
```

<a id="sym-568727"></a>

## FPCGObjectHashContext::~FPCGObjectHashContext

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 287 · function

```
FPCGObjectHashContext::~FPCGObjectHashContext()
```

AST · строки 287–293

```
289 Перебор — for (const IPCGObjectHashPolicy* Policy : HashPolicies)
291   Операция — delete Policy
```

<a id="sym-568728"></a>

## FPCGObjectHashContext::ShouldHashProperty

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 295 · function

```
bool FPCGObjectHashContext::ShouldHashProperty(const UObject * InObject,const FProperty * InProperty) const
```

AST · строки 295–311

```
297 Если (!ShouldHashTransientProperties() && InProperty->HasAnyPropertyFlags(CPF_Transient))
299   Возвращает false
302 Перебор — for (const IPCGObjectHashPolicy* Policy : HashPolicies)
304   Если (!Policy->ShouldHashProperty(InObject, InProperty))
306     Возвращает false
310 Возвращает ShouldHashPropertyInternal(InObject, InProperty)
```

<a id="sym-568729"></a>

## FPCGObjectHashContext::ShouldHashSubObject

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 313 · function

```
bool FPCGObjectHashContext::ShouldHashSubObject(const UObject * InObject) const
```

AST · строки 313–316

```
315 Возвращает InObject && ShouldHashSubObjectInternal(InObject)
```

<a id="sym-568730"></a>

## FPCGObjectHashPolicyPropertyMetaDataFilter::ShouldHashProperty

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 318 · function

```
bool FPCGObjectHashPolicyPropertyMetaDataFilter::ShouldHashProperty(const UObject * InObject,const FProperty * InProperty) const
```

AST · строки 318–321

```
320 Возвращает InProperty->HasMetaData(*MetaData) == bInclusionFilter
```

<a id="sym-568731"></a>

## FPCGObjectHash::FPCGObjectHash

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 323 · function

```
FPCGObjectHash::FPCGObjectHash(FPCGObjectHashContext * InContext)
```

AST · строки 323–327

```
324 Инициализирует — : Context(InContext)
326 Вызывает Context->OnChanged().BindRaw(this, &FPCGObjectHash::InvalidateHash)
```

<a id="sym-568732"></a>

## FPCGObjectHash::~FPCGObjectHash

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 329 · function

```
FPCGObjectHash::~FPCGObjectHash()
```

AST · строки 329–332

```
331 Операция — delete Context
```

<a id="sym-568733"></a>

## FPCGObjectHash::GetHash

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 334 · function

```
FPCGObjectHash::FHash FPCGObjectHash::GetHash(bool bInVerbose) const
```

Возвращает результат GetHashInternal с аргументами bInVerbose, /*InLevel=*/0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает GetHashInternal(bInVerbose, /*InLevel=*/0)
```

<a id="sym-568734"></a>

## FPCGObjectHash::GetHashInternal

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 339 · function

```
FPCGObjectHash::FHash FPCGObjectHash::GetHashInternal(bool bInVerbose,uint32 InLevel) const
```

AST · строки 339–394

```
341 Объявляет — FXxHash64Builder FinalHasher;
343 Объявляет — const bool bShouldLog = bInVerbose && (InLevel == 0 || PCGObjectHash::CVarLogDependencies.GetValueOnAnyThread());
344 Объявляет — const double StartHashTime = bShouldLog ? FPlatformTime::Seconds() : 0.0;
345 Если (bShouldLog)
347   Вызывает UE_LOGF(LogPCG, Log, "[PCGHash] %lsBegin Hash: Object: '%ls' (Type: '%ls')", FCString::Tab(InLevel), *Context->GetObject()->GetPathName(), *Context->GetObject()->GetClass()->GetName())
351 Если (!LocalHash.IsSet() || PCGObjectHash::CVarAlwaysHash.GetValueOnAnyThread())
353   Объявляет — TSet<UObject*> NewObjectReferences;
354   Записывает в LocalHash значение PCGObjectHash::FPCGObjectHashArchive::Hash(Context, NewObjectReferences, bInVerbose, InLevel)
357   Вызывает ObjectReferences.Empty(NewObjectReferences.Num())
358   Вызывает Algo::Transform(NewObjectReferences, ObjectReferences, [](UObject* InObject) { return TWeakObjectPtr(InObject); })
359   Вызывает ObjectReferences.Sort([](const TWeakObjectPtr<UObject>& A, const TWeakObjectPtr<UObject>& B) { return A->GetFName().LexicalLess(B->GetFName()); })
363 Если (ensure(LocalHash.IsSet()))
365   Объявляет — FPCGObjectHash::FHash& LocalHashValue = LocalHash.GetValue();
366   Вызывает FinalHasher.Update(&LocalHashValue.Hash, sizeof(LocalHashValue.Hash))
370 Перебор — for (TWeakObjectPtr<UObject> WeakObjectReference : ObjectReferences)
372   Объявляет — UObject* ObjectReference = WeakObjectReference.Get();
373   Если (!ObjectReference)
375     Переходит к следующей итерации — continue;
378   Если (FPCGObjectHash* ObjectReferenceHashPtr = FPCGModule::GetPCGModuleChecked().GetConstObjectHashFactory().GetOrCreateObjectHash(ObjectReference))
380     Объявляет — FPCGObjectHash::FHash ObjectReferenceHash = ObjectReferenceHashPtr->GetHashInternal(bInVerbose, InLevel + 1);
381     Вызывает FinalHasher.Update(&ObjectReferenceHash.Hash, sizeof(ObjectReferenceHash.Hash))
385 Объявляет — FPCGObjectHash::FHash FinalHash = FinalHasher.Finalize();
387 Если (bShouldLog)
389   Объявляет — const double HashTime = FPlatformTime::Seconds() - StartHashTime;
390   Вызывает UE_LOGF(LogPCG, Log, "[PCGHash] %lsEnd Hash: Object: '%ls' -> Hash: '%ls' took '%ls' seconds", FCString::Tab(InLevel), *Context->GetObject()->GetPathName(), *LexToString(FinalHash.Hash), *FText::AsNumber(HashTime).ToString())
393 Возвращает FinalHash
```

<a id="sym-568735"></a>

## FPCGObjectHash::GetHashInternal::__anon01297b0b0202

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 358 · function

```
FPCGObjectHash::GetHashInternal::__anon01297b0b0202(UObject* InObject)
```

Лямбда AST · строки 358–358

```
358 Захват лямбды — []
358 Возвращает TWeakObjectPtr(InObject)
```

<a id="sym-568736"></a>

## FPCGObjectHash::GetHashInternal::__anon01297b0b0302

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 359 · function

```
FPCGObjectHash::GetHashInternal::__anon01297b0b0302(const TWeakObjectPtr<UObject>& A, const TWeakObjectPtr<UObject>& B)
```

Лямбда AST · строки 359–359

```
359 Захват лямбды — []
359 Возвращает A->GetFName().LexicalLess(B->GetFName())
```

<a id="sym-568737"></a>

## FPCGObjectHashFactory::RegisterObjectHashContextFactory

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 396 · function

```
void FPCGObjectHashFactory::RegisterObjectHashContextFactory(UClass * InClass,FPCGOnCreateObjectHashContext InCreatePCGObjectHashContext)
```

AST · строки 396–400

```
398 Вызывает ensure(!CreateObjectHashContextPerClass.Contains(InClass->GetFName()))
399 Вызывает CreateObjectHashContextPerClass.FindOrAdd(InClass->GetFName(), InCreatePCGObjectHashContext)
```

<a id="sym-568738"></a>

## FPCGObjectHashFactory::GetOrCreateObjectHash

Plugins/PCG/Source/PCG/Private/Hash/PCGObjectHash.cpp, строка 402 · function

```
FPCGObjectHash * FPCGObjectHashFactory::GetOrCreateObjectHash(UObject * InObject) const
```

AST · строки 402–444

```
404 Если (!InObject)
406   Возвращает nullptr
411 Объявляет — PCGObjectHash::FPCGObjectHashAnnotation Annotation = PCGObjectHash::ObjectHashAnnotation.GetAnnotation(InObject);
412 Если (!Annotation.IsDefault())
414   Возвращает Annotation.Ptr.Get()
417 Объявляет — UClass* CurrentClass = InObject->GetClass();
418 Вызывает check(CurrentClass)
421 Цикл с условием — while (CurrentClass)
423   Если (const FPCGOnCreateObjectHashContext* Delegate = CreateObjectHashContextPerClass.Find(CurrentClass->GetFName()))
425     Объявляет — FPCGObjectHashContext* HashContext = Delegate->Execute(InObject);
426     Если (HashContext)
428       Объявляет — TSharedPtr<FPCGObjectHash> ObjectHash = MakeShared<FPCGObjectHash>(HashContext);
429       Объявляет — FPCGObjectHash* ObjectHashPtr = ObjectHash.Get();
432       Объявляет — PCGObjectHash::FPCGObjectHashAnnotation NewAnnotation;
433       Записывает в NewAnnotation.Ptr значение MoveTemp(ObjectHash)
434       Вызывает PCGObjectHash::ObjectHashAnnotation.AddAnnotation(InObject, MoveTemp(NewAnnotation))
436       Возвращает ObjectHashPtr
440   Записывает в CurrentClass значение CurrentClass->GetSuperClass()
443 Возвращает nullptr
```

<a id="sym-568739"></a>

## FPCGSettingsHashContext::FPCGSettingsHashContext

Plugins/PCG/Source/PCG/Private/Hash/PCGSettingsHashContext.cpp, строка 9 · function

```
FPCGSettingsHashContext::FPCGSettingsHashContext(UPCGSettingsInterface * InSettings)
```

AST · строки 9–14

```
10 Инициализирует — : FPCGObjectHashContext(InSettings)
12 Вызывает InSettings->OnSettingsChangedDelegate.AddRaw(this, &FPCGSettingsHashContext::OnSettingsChanged)
13 Вызывает AddHashPolicy(new FPCGSettingsHashPolicy())
```

<a id="sym-568740"></a>

## FPCGSettingsHashContext::~FPCGSettingsHashContext

Plugins/PCG/Source/PCG/Private/Hash/PCGSettingsHashContext.cpp, строка 16 · function

```
FPCGSettingsHashContext::~FPCGSettingsHashContext()
```

AST · строки 16–22

```
18 Если (UPCGSettingsInterface* Settings = GetObject<UPCGSettingsInterface>())
20   Вызывает Settings->OnSettingsChangedDelegate.RemoveAll(this)
```

<a id="sym-568741"></a>

## FPCGSettingsHashContext::MakeInstance

Plugins/PCG/Source/PCG/Private/Hash/PCGSettingsHashContext.cpp, строка 24 · function

```
FPCGObjectHashContext * FPCGSettingsHashContext::MakeInstance(UObject * InObject)
```

AST · строки 24–27

```
26 Возвращает new FPCGSettingsHashContext(CastChecked<UPCGSettings>(InObject))
```

<a id="sym-568742"></a>

## FPCGSettingsHashContext::OnSettingsChanged

Plugins/PCG/Source/PCG/Private/Hash/PCGSettingsHashContext.cpp, строка 29 · function

```
void FPCGSettingsHashContext::OnSettingsChanged(UPCGSettings * InSettings,EPCGChangeType ChangeType)
```

AST · строки 29–34

```
31 Вызывает ensure(InSettings == GetObject<UPCGSettings>())
33 Вызывает OnChanged().Execute()
```

<a id="sym-568743"></a>

## FPCGSettingsHashPolicy::ShouldHashProperty

Plugins/PCG/Source/PCG/Private/Hash/PCGSettingsHashContext.cpp, строка 36 · function

```
bool FPCGSettingsHashPolicy::ShouldHashProperty(const UObject * InObject,const FProperty * InProperty) const
```

AST · строки 36–46

```
39 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty);
40 Если (StructProperty && StructProperty->Struct && StructProperty->Struct->IsChildOf(FPCGDataCollection::StaticStruct()))
42   Возвращает false
45 Возвращает Super::ShouldHashProperty(InObject, InProperty)
```

<a id="sym-568744"></a>

## PCG::IO::Helpers::String::ToPrecisionString

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGIOHelpers.cpp, строка 20 · function

```
void PCG::IO::Helpers::String::ToPrecisionString(const double Value,const int32 Precision,FString & OutString)
```

AST · строки 20–23

```
22 Записывает в OutString значение FString::SanitizeFloat(Value, Precision)
```

<a id="sym-568745"></a>

## PCG::IO::Json::Private::DoubleArrayToJsonArray

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 23 · function

```
TSharedPtr<FJsonValueArray> PCG::IO::Json::Private::DoubleArrayToJsonArray(const TConstArrayView<double> ArrayView)
```

AST · строки 23–32

```
25 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonArray;
26 Перебор — for (double Value : ArrayView)
28   Вызывает JsonArray.Emplace(MakeShared<FJsonValueNumber>(Value))
31 Возвращает MakeShared<FJsonValueArray>(MoveTemp(JsonArray))
```

<a id="sym-568746"></a>

## PCG::IO::Json::Private::CreateAccessorCache

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 34 · function

```
Accessor::FCache PCG::IO::Json::Private::CreateAccessorCache(const UPCGData * Data,const TArray<FPCGAttributePropertySelector> & Selectors,const FPCGContext * Context=nullptr)
```

AST · строки 34–55

```
36 Вызывает check(Data)
37 Объявляет — Accessor::FCache AccessorCache;
39 Перебор — for (const FPCGAttributePropertySelector& Selector : Selectors)
41   Объявляет — Accessor::FCacheEntry Entry;
42   Записывает в Entry.Selector значение Selector
43   Записывает в Entry.Accessor значение PCGAttributeAccessorHelpers::CreateConstAccessor(Data, Entry.Selector)
44   Записывает в Entry.Keys значение PCGAttributeAccessorHelpers::CreateConstKeys(Data, Entry.Selector)
45   Если (!Entry.Accessor || !Entry.Keys)
47     Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(Entry.Selector, Context)
48     Переходит к следующей итерации — continue;
51   Вызывает AccessorCache.Emplace(MoveTemp(Entry))
54 Возвращает AccessorCache
```

<a id="sym-568747"></a>

## PCG::IO::Json::Private::AttributeToJsonValues

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 57 · function

```
TArray<TSharedPtr<FJsonValue>> PCG::IO::Json::Private::AttributeToJsonValues(const Accessor::FCacheEntry & Entry)
```

AST · строки 57–90

```
59 Вызывает check(Entry.Accessor.IsValid())
60 Возвращает PCGMetadataAttribute::CallbackWithRightType(Entry.Accessor->GetUnderlyingType(), [&Entry]<typename T>(const T&) { TArray<TSharedPtr<FJsonValue>> JsonValues; // For floating point values and containers (FVector, FRotator, FTransform, etc.), use the Json numerical to maintain precision. if constexpr (PCG::Private::MetadataTraits<T>::IsFloatingPoint) { TArray<T> Values; PCGAttributeAccessorHelpers::ExtractAllValues(Entry.Accessor.Get(), Entry.Keys.Get(), Values, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible); JsonValues.Reserve(Values.Num()); Algo::Transform(Values, JsonValues, [&Entry](const T& Value) { return Helpers::ConvertFloatingPointType(Value); }); } else // For everything else, automatically broadcast it to string { TArray<FString> Values; PCGAttributeAccessorHelpers::ExtractAllValues(Entry.Accessor.Get(), Entry.Keys.Get(), Values, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible); JsonValues.Reserve(Values.Num()); Algo::Transform(Values, JsonValues, [](const FString& OutValue) { return MakeShared<FJsonValueString>(OutValue); }); } return JsonValues; })
```

<a id="sym-568748"></a>

## PCG::IO::Json::Private::AttributeToJsonValues::__anon022f68330102

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 72 · function

```
PCG::IO::Json::Private::AttributeToJsonValues::__anon022f68330102(const T& Value)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [&Entry]
73 Возвращает Helpers::ConvertFloatingPointType(Value)
```

<a id="sym-568749"></a>

## PCG::IO::Json::Private::AttributeToJsonValues::__anon022f68330202

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 83 · function

```
PCG::IO::Json::Private::AttributeToJsonValues::__anon022f68330202(const FString& OutValue)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — []
84 Возвращает MakeShared<FJsonValueString>(OutValue)
```

<a id="sym-568750"></a>

## PCG::IO::Json::Private::BuildKeyValuesMap

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 92 · function

```
void PCG::IO::Json::Private::BuildKeyValuesMap(JsonKeyValuesMap & OutKeyValuesMap,const Accessor::FCache & AccessorCache)
```

AST · строки 92–106

```
94 Вызывает OutKeyValuesMap.Reset()
95 Вызывает OutKeyValuesMap.SetNum(AccessorCache.Num())
97 Цикл — for (int32 CacheIndex = 0; CacheIndex < AccessorCache.Num(); ++CacheIndex)
99   Объявляет — const Accessor::FCacheEntry& Entry = AccessorCache[CacheIndex];
100   Объявляет — FString& FieldName = OutKeyValuesMap[CacheIndex].Get<0>();
101   Записывает в FieldName значение Entry.Selector.ToString()
103   Объявляет — TArray<TSharedPtr<FJsonValue>>& SourceJsonValues = OutKeyValuesMap[CacheIndex].Get<1>();
104   Записывает в SourceJsonValues значение AttributeToJsonValues(Entry)
```

<a id="sym-568751"></a>

## PCG::IO::Json::Private::AppendSelectionByAttribute

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 108 · function

```
void PCG::IO::Json::Private::AppendSelectionByAttribute(const TSharedPtr<FJsonObject> & InOutJsonObject,JsonKeyValuesMap & InOutKeyValueMap)
```

AST · строки 108–116

```
110 Перебор — for (auto& KeyValuePair : InOutKeyValueMap)
112   Объявляет — const FString& Key = KeyValuePair.Get<0>();
113   Объявляет — TArray<TSharedPtr<FJsonValue>>& SourceValues = KeyValuePair.Get<1>();
114   Вызывает InOutJsonObject->SetArrayField(Key, MoveTemp(SourceValues))
```

<a id="sym-568752"></a>

## PCG::IO::Json::Private::AppendSelectionByElement

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 118 · function

```
void PCG::IO::Json::Private::AppendSelectionByElement(const TSharedPtr<FJsonObject> & InOutJsonObject,JsonKeyValuesMap & InOutKeyValueMap,const int32 NumElements)
```

AST · строки 118–153

```
120 Если (NumElements <= 0)
122   Завершает вызов без значения
125 Цикл — for (int32 ElementIndex = 0; ElementIndex < NumElements; ++ElementIndex)
127   Объявляет — TSharedPtr<FJsonObject> ElementJsonObject = MakeShared<FJsonObject>();
129   Перебор — for (auto& KeyValuePair : InOutKeyValueMap)
131     Объявляет — const FString& Key = KeyValuePair.Get<0>();
132     Объявляет — TArray<TSharedPtr<FJsonValue>>& JsonValues = KeyValuePair.Get<1>();
135     Если (!JsonValues.IsValidIndex(ElementIndex) || !(JsonValues[ElementIndex]->Type == EJson::Array || JsonValues[ElementIndex]->Type == EJson::Number || JsonValues[ElementIndex]->Type == EJson::String || JsonValues[ElementIndex]->Type == EJson::Object))
141       Переходит к следующей итерации — continue;
145     Вызывает ElementJsonObject->SetField(Key, MoveTemp(JsonValues[ElementIndex]))
148   Вызывает InOutJsonObject->SetObjectField(FString::Printf(TEXT("element_%d"), ElementIndex), MoveTemp(ElementJsonObject))
152 Вызывает InOutKeyValueMap.Empty()
```

<a id="sym-568753"></a>

## PCG::IO::Json::Private::ToJsonString

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 156 · function

```
FString PCG::IO::Json::Private::ToJsonString(const TSharedPtr<FJsonObject> & JsonObject)
```

AST · строки 156–167

```
158 Объявляет — FString OutputString;
159 Объявляет — const TSharedRef<TJsonWriter<CharType, PrintPolicy>> JsonWriter = TJsonWriterFactory<CharType, PrintPolicy>::Create(&OutputString);
160 Если (!FJsonSerializer::Serialize(JsonObject.ToSharedRef(), JsonWriter))
162   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("JsonSerializationError", "Serialization of Json data failed."))
163   Возвращает {}
166 Возвращает OutputString
```

<a id="sym-568754"></a>

## PCG::IO::Json::Helpers::ConvertFloatingPointType

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 172 · function

```
TSharedPtr<FJsonValue> PCG::IO::Json::Helpers::ConvertFloatingPointType(const FVector2D & Value)
```

Возвращает результат Private::DoubleArrayToJsonArray с аргументами {Value.X, Value.Y}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает Private::DoubleArrayToJsonArray({Value.X, Value.Y})
```

<a id="sym-568755"></a>

## PCG::IO::Json::Helpers::ConvertFloatingPointType

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 177 · function

```
TSharedPtr<FJsonValue> PCG::IO::Json::Helpers::ConvertFloatingPointType(const FVector & Value)
```

Возвращает результат Private::DoubleArrayToJsonArray с аргументами {Value.X, Value.Y, Value.Z}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает Private::DoubleArrayToJsonArray({Value.X, Value.Y, Value.Z})
```

<a id="sym-568756"></a>

## PCG::IO::Json::Helpers::ConvertFloatingPointType

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 182 · function

```
TSharedPtr<FJsonValue> PCG::IO::Json::Helpers::ConvertFloatingPointType(const FVector4 & Value)
```

Возвращает результат Private::DoubleArrayToJsonArray с аргументами {Value.X, Value.Y, Value.Z, Value.W}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает Private::DoubleArrayToJsonArray({Value.X, Value.Y, Value.Z, Value.W})
```

<a id="sym-568757"></a>

## PCG::IO::Json::Helpers::ConvertFloatingPointType

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 187 · function

```
TSharedPtr<FJsonValue> PCG::IO::Json::Helpers::ConvertFloatingPointType(const FQuat & Value)
```

Возвращает результат Private::DoubleArrayToJsonArray с аргументами {Value.X, Value.Y, Value.Z, Value.W}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает Private::DoubleArrayToJsonArray({Value.X, Value.Y, Value.Z, Value.W})
```

<a id="sym-568758"></a>

## PCG::IO::Json::Helpers::ConvertFloatingPointType

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 192 · function

```
TSharedPtr<FJsonValue> PCG::IO::Json::Helpers::ConvertFloatingPointType(const FRotator & Value)
```

Возвращает результат Private::DoubleArrayToJsonArray с аргументами {Value.Pitch, Value.Yaw, Value.Roll}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает Private::DoubleArrayToJsonArray({Value.Pitch, Value.Yaw, Value.Roll})
```

<a id="sym-568759"></a>

## PCG::IO::Json::Helpers::ConvertFloatingPointType

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 197 · function

```
TSharedPtr<FJsonValue> PCG::IO::Json::Helpers::ConvertFloatingPointType(const FTransform & Value)
```

AST · строки 197–205

```
199 Объявляет — TSharedPtr<FJsonObject> JsonTransformObject = MakeShared<FJsonObject>();
200 Вызывает JsonTransformObject->SetArrayField(TEXT("translation"), ConvertFloatingPointType(Value.GetTranslation())->AsArray())
201 Вызывает JsonTransformObject->SetArrayField(TEXT("rotation"), ConvertFloatingPointType(Value.GetRotation())->AsArray())
202 Вызывает JsonTransformObject->SetArrayField(TEXT("scale"), ConvertFloatingPointType(Value.GetScale3D())->AsArray())
204 Возвращает MakeShared<FJsonValueObject>(JsonTransformObject)
```

<a id="sym-568760"></a>

## PCG::IO::Json::Helpers::AppendHeader

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 207 · function

```
void PCG::IO::Json::Helpers::AppendHeader(const TSharedPtr<FJsonObject> & InOutJsonObject,int32 DataVersion,int32 CustomDataVersion)
```

Передаёт управление AppendVersionToHeader с аргументами InOutJsonObject, DataVersion. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает AppendVersionToHeader(InOutJsonObject, DataVersion)
```

<a id="sym-568761"></a>

## PCG::IO::Json::Helpers::AppendVersionToHeader

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 212 · function

```
void PCG::IO::Json::Helpers::AppendVersionToHeader(const TSharedPtr<FJsonObject> & InOutJsonObject,const int32 DataVersion)
```

AST · строки 212–218

```
214 Если (ensure(InOutJsonObject.IsValid()))
216   Вызывает InOutJsonObject->SetNumberField(Constants::DefaultDataVersionKey, DataVersion)
```

<a id="sym-568762"></a>

## PCG::IO::Json::Helpers::AppendSelectionByAttribute

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 220 · function

```
void PCG::IO::Json::Helpers::AppendSelectionByAttribute(TSharedPtr<FJsonObject> & InOutJsonObject,const UPCGData * InData,const TArray<FPCGAttributePropertySelector> & Selectors,const FPCGContext * InOptionalContext)
```

AST · строки 220–231

```
222 Если (!InOutJsonObject || !InData || Selectors.IsEmpty())
224   Завершает вызов без значения
227 Объявляет — const Accessor::FCache AccessorCache = Private::CreateAccessorCache(InData, Selectors, InOptionalContext);
228 Объявляет — JsonKeyValuesMap KeyValuesMap;
229 Вызывает Private::BuildKeyValuesMap(KeyValuesMap, AccessorCache)
230 Вызывает Private::AppendSelectionByAttribute(InOutJsonObject, KeyValuesMap)
```

<a id="sym-568763"></a>

## PCG::IO::Json::Helpers::AppendSelectionByElement

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 233 · function

```
void PCG::IO::Json::Helpers::AppendSelectionByElement(TSharedPtr<FJsonObject> & InOutJsonObject,const UPCGData * InData,const TArray<FPCGAttributePropertySelector> & Selectors,const FPCGContext * InOptionalContext)
```

AST · строки 233–269

```
235 Если (!InOutJsonObject || !InData || Selectors.IsEmpty())
237   Завершает вызов без значения
240 Объявляет — const Accessor::FCache AccessorCache = Private::CreateAccessorCache(InData, Selectors, InOptionalContext);
241 Объявляет — JsonKeyValuesMap KeyValuesMap;
242 Вызывает Private::BuildKeyValuesMap(KeyValuesMap, AccessorCache)
244 Объявляет — FPCGMetadataDomainID DomainID = InData->GetMetadataDomainIDFromSelector(Selectors[0]);
245 Объявляет — const FPCGAttributePropertySelector* MismatchedSelector = Algo::FindByPredicate(Selectors, [InData, &DomainID](const FPCGAttributePropertySelector& InSelector) { return InData->GetMetadataDomainIDFromSelector(InSelector) != DomainID; });
250 Если (MismatchedSelector)
252   Объявляет — FString Domain1 = Selectors[0].GetDomainString();
253   Записывает в Domain1 значение Domain1.IsEmpty() ? TEXT("Default") : Domain1
254   Объявляет — FString Domain2 = MismatchedSelector->GetDomainString();
255   Записывает в Domain2 значение Domain2.IsEmpty() ? TEXT("Default") : Domain2
257   Объявляет — const FText Warning = FText::Format( LOCTEXT("SelectorsFromMultipleDomains", "[Json] Could not append selection by element. All selectors must share the same domain: {0} vs {1}"), FText::FromString(Domain1), FText::FromString(Domain2));
263   Вызывает PCGLog::LogWarningOnGraph(Warning, InOptionalContext)
265   Завершает вызов без значения
268 Вызывает Private::AppendSelectionByElement(InOutJsonObject, KeyValuesMap, PCGHelpers::GetNumberOfElements(InData, DomainID))
```

<a id="sym-568764"></a>

## PCG::IO::Json::Helpers::AppendSelectionByElement::__anon022f68330302

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 246 · function

```
PCG::IO::Json::Helpers::AppendSelectionByElement::__anon022f68330302(const FPCGAttributePropertySelector& InSelector)
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — [InData, &DomainID]
247 Возвращает InData->GetMetadataDomainIDFromSelector(InSelector) != DomainID
```

<a id="sym-568765"></a>

## PCG::IO::Json::Helpers::ToJsonString

Plugins/PCG/Source/PCG/Private/Helpers/IO/PCGJsonHelpers.cpp, строка 271 · function

```
FString PCG::IO::Json::Helpers::ToJsonString(const TSharedPtr<FJsonObject> & JsonObject,const bool bPrettyJson)
```

AST · строки 271–276

```
273 Возвращает bPrettyJson ? Private::ToJsonString<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>(JsonObject) : Private::ToJsonString<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>(JsonObject)
```

<a id="sym-568766"></a>

## UPCGActorHelpers::GetOrCreateISMC

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 57 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UInstancedStaticMeshComponent * UPCGActorHelpers::GetOrCreateISMC(AActor * InTargetActor,UPCGComponent * InSourceComponent,uint64 SettingsUID,const FPCGISMCBuilderParameters & InParams)
```

AST · строки 57–60

```
59 Возвращает GetOrCreateISMC(InTargetActor, InSourceComponent, SettingsUID, FPCGISMComponentBuilderParams(InParams))
```

<a id="sym-568767"></a>

## UPCGActorHelpers::GetOrCreateManagedISMC

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 62 · function

```
UPCGManagedISMComponent * UPCGActorHelpers::GetOrCreateManagedISMC(AActor * InTargetActor,UPCGComponent * InSourceComponent,uint64 SettingsUID,const FPCGISMCBuilderParameters & InParams)
```

AST · строки 62–65

```
64 Возвращает GetOrCreateManagedISMC(InTargetActor, InSourceComponent, SettingsUID, FPCGISMComponentBuilderParams(InParams))
```

<a id="sym-568768"></a>

## UPCGActorHelpers::GetOrCreateISMC

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 69 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UInstancedStaticMeshComponent * UPCGActorHelpers::GetOrCreateISMC(AActor * InTargetActor,UPCGComponent * InSourceComponent,uint64 SettingsUID,const FPCGISMComponentBuilderParams & InParams)
```

Возвращает результат GetOrCreateISMC с аргументами InTargetActor, InSourceComponent, InParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает GetOrCreateISMC(InTargetActor, InSourceComponent, InParams)
```

<a id="sym-568769"></a>

## UPCGActorHelpers::GetOrCreateManagedISMC

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 75 · function

```
UPCGManagedISMComponent * UPCGActorHelpers::GetOrCreateManagedISMC(AActor * InTargetActor,UPCGComponent * InSourceComponent,uint64 SettingsUID,const FPCGISMComponentBuilderParams & InParams)
```

Возвращает результат GetOrCreateManagedISMC с аргументами InTargetActor, InSourceComponent, InParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает GetOrCreateManagedISMC(InTargetActor, InSourceComponent, InParams)
```

<a id="sym-568770"></a>

## UPCGActorHelpers::GetOrCreateISMC

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 80 · function

```
UInstancedStaticMeshComponent * UPCGActorHelpers::GetOrCreateISMC(AActor * InTargetActor,IPCGGraphExecutionSource * ExecutionSource,const FPCGISMComponentBuilderParams & InParams,FPCGContext * OptionalContext)
```

AST · строки 80–91

```
82 Объявляет — UPCGManagedISMComponent* MISMC = GetOrCreateManagedISMC(InTargetActor, ExecutionSource, InParams, OptionalContext);
83 Если (MISMC)
85   Возвращает MISMC->GetComponent()
87 Иначе
89   Возвращает nullptr
```

<a id="sym-568771"></a>

## UPCGActorHelpers::GetOrCreateManagedISMC

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 93 · function

```
UPCGManagedISMComponent * UPCGActorHelpers::GetOrCreateManagedISMC(AActor * InTargetActor,IPCGGraphExecutionSource * InExecutionSource,const FPCGISMComponentBuilderParams & InParams,FPCGContext * OptionalContext)
```

AST · строки 93–276

```
95 Вызывает check(InTargetActor && InExecutionSource)
97 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGActorHelpers::GetOrCreateManagedISMC)
99 Объявляет — UObject* ExecutionSourceObject = CastChecked<UObject>(InExecutionSource);
101 Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(InExecutionSource);
102 Если (!ContainerHelper.IsValid())
104   Возвращает nullptr
107 Объявляет — FISMComponentDescriptor Descriptor(InParams.Descriptor);
109 Объявляет — const UStaticMesh* StaticMesh = Descriptor.StaticMesh;
110 Если (!StaticMesh)
112   Возвращает nullptr
115 Объявляет — auto AddTagsToComponent = [ExecutionSourceObject, &InParams](UInstancedStaticMeshComponent* ISMC) { ISMC->ComponentTags.AddUnique(PCGHelpers::DefaultPCGTag); ISMC->ComponentTags.AddUnique(ExecutionSourceObject->GetFName()); for (FName ComponentTag : InParams.Descriptor.ComponentTags) { ISMC->ComponentTags.AddUnique(ComponentTag); } const TArray<FString> AdditionalComponentTags = PCGHelpers::GetStringArrayFromCommaSeparatedList(InParams.Descriptor.AdditionalCommaSeparatedTags); for (const FString& AdditionalComponentTag : AdditionalComponentTags) { ISMC->ComponentTags.AddUnique(FName(AdditionalComponentTag)); } };
134 Если (!Descriptor.ComponentClass)
136   Записывает в Descriptor.ComponentClass значение UHierarchicalInstancedStaticMeshComponent::StaticClass()
139 Если (InParams.bAllowDescriptorChanges)
143   Если (Descriptor.ComponentClass == UHierarchicalInstancedStaticMeshComponent::StaticClass())
146     Ветка препроцессора — #if WITH_EDITOR
147       Объявляет — const bool bMeshHasNaniteData = StaticMesh->IsNaniteEnabled();
148       Ветка препроцессора — #else
149         Объявляет — const bool bMeshHasNaniteData = StaticMesh->GetRenderData() && StaticMesh->GetRenderData()->HasValidNaniteData();
152     Если (bMeshHasNaniteData)
154       Записывает в Descriptor.ComponentClass значение UInstancedStaticMeshComponent::StaticClass()
160 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGActorHelpers::GetOrCreateManagedISMC::FindMatchingMISMC)
161 Объявляет — UPCGManagedISMComponent* MatchingResource = nullptr;
162 Если (InParams.SettingsCrc.IsValid())
165   Объявляет — const bool bTransient = InParams.bTransient || (InExecutionSource->GetExecutionState().IsInPreviewMode());
167   Вызывает ContainerHelper.ForEachManagedResource([&MatchingResource, &InParams, &InTargetActor, &Descriptor, bTransient](UPCGManagedResource* InResource) { // Early out if already found a match if (MatchingResource) { return; } if (UPCGManagedISMComponent* Resource = Cast<UPCGManagedISMComponent>(InResource)) { if (!Resource->GetSettingsCrc().IsValid() || Resource->GetSettingsCrc() != InParams.SettingsCrc || (InParams.DataCrc.IsValid() && Resource->GetDataCrc() != InParams.DataCrc) || !Resource->CanBeUsed()) { return; } if (UInstancedStaticMeshComponent* ISMC = Resource->GetComponent()) { if (IsValid(ISMC) && ISMC->GetOwner() == InTargetActor && ISMC->NumCustomDataFloats == InParams.NumCustomDataFloats && Resource->GetDescriptor() == Descriptor && ISMC->HasAnyFlags(RF_Transient) == bTransient && Algo::Compare(ISMC->GetDefaultCustomPrimitiveData().Data, InParams.CustomPrimitiveData, [](const float LHS, const float RHS) { return FMath::IsNearlyEqual(LHS, RHS); })) { MatchingResource = Resource; } } } })
200 Если (MatchingResource)
202   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGActorHelpers::GetOrCreateManagedISMC::MarkAsUsed)
203   Вызывает MatchingResource->MarkAsUsed()
205   Объявляет — UInstancedStaticMeshComponent* ISMC = Cast<UInstancedStaticMeshComponent>(MatchingResource->GeneratedComponent.Get());
206   Если (ensure(ISMC))
208     Вызывает ISMC->Modify(!InExecutionSource->GetExecutionState().IsInPreviewMode())
209     Вызывает AddTagsToComponent(ISMC)
212   Возвращает MatchingResource
217 Вызывает InTargetActor->Modify(!InExecutionSource->GetExecutionState().IsInPreviewMode())
219 Объявляет — FString ComponentName;
221 Если (Descriptor.ComponentClass == UHierarchicalInstancedStaticMeshComponent::StaticClass())
223   Записывает в ComponentName значение TEXT("HISM_")
225 Иначе
225   Если (Descriptor.ComponentClass == UInstancedStaticMeshComponent::StaticClass())
227     Записывает в ComponentName значение TEXT("ISM_")
230 Обновляет ComponentName операцией += с StaticMesh->GetName()
232 Объявляет — EObjectFlags ObjectFlags = (InExecutionSource->GetExecutionState().IsInPreviewMode() ? RF_Transient | RF_NonPIEDuplicateTransient : RF_NoFlags);
235 Если (InParams.bTransient)
237   Обновляет ObjectFlags операцией |= с RF_Transient
240 Объявляет — UInstancedStaticMeshComponent* ISMC = NewObject<UInstancedStaticMeshComponent>(InTargetActor, Descriptor.ComponentClass, MakeUniqueObjectName(InTargetActor, Descriptor.ComponentClass, FName(ComponentName)), ObjectFlags);
241 Вызывает Descriptor.InitComponent(ISMC)
242 Вызывает ISMC->SetNumCustomDataFloats(InParams.NumCustomDataFloats)
244 Вызывает ISMC->RegisterComponent()
245 Вызывает InTargetActor->AddInstanceComponent(ISMC)
247 Если (!ISMC->AttachToComponent(InTargetActor->GetRootComponent(), FAttachmentTransformRules(EAttachmentRule::KeepRelative, EAttachmentRule::KeepWorld, EAttachmentRule::KeepWorld, false)))
249   Вызывает PCGLog::Component::LogComponentAttachmentFailedWarning(OptionalContext)
252 Если (InParams.CustomPrimitiveData.Num() > FCustomPrimitiveData::NumCustomPrimitiveDataFloats)
254   Вызывает PCGLog::LogWarningOnGraph(FText::Format(NSLOCTEXT("PCGActorHelpers", "TooManyPrimitiveDataFloats", "Too many custom primitive data {0}, max is {1}. Will be truncated."), InParams.CustomPrimitiveData.Num(), FCustomPrimitiveData::NumCustomPrimitiveDataFloats), OptionalContext)
258 Вызывает ISMC->SetDefaultCustomPrimitiveDataFloatArray(0, InParams.CustomPrimitiveData)
261 Вызывает AddTagsToComponent(ISMC)
264 Объявляет — UPCGManagedISMComponent* Resource = NewObject<UPCGManagedISMComponent>(ExecutionSourceObject, NAME_None, InParams.bTransient ? RF_Transient : RF_NoFlags);
265 Вызывает Resource->SetComponent(ISMC)
266 Вызывает Resource->SetDescriptor(Descriptor)
267 Если (InTargetActor->GetRootComponent())
269   Вызывает Resource->SetRootLocation(InTargetActor->GetRootComponent()->GetComponentLocation())
272 Вызывает Resource->SetSettingsCrc(InParams.SettingsCrc)
273 Вызывает ContainerHelper.AddManagedResource(Resource)
275 Возвращает Resource
```

<a id="sym-568772"></a>

## UPCGActorHelpers::GetOrCreateManagedISMC::__anon1492baeb0102

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 116 · function

```
UPCGActorHelpers::GetOrCreateManagedISMC::__anon1492baeb0102(UInstancedStaticMeshComponent* ISMC)
```

Лямбда AST · строки 116–130

```
115 Захват лямбды — [ExecutionSourceObject, &InParams]
117 Вызывает ISMC->ComponentTags.AddUnique(PCGHelpers::DefaultPCGTag)
118 Вызывает ISMC->ComponentTags.AddUnique(ExecutionSourceObject->GetFName())
120 Перебор — for (FName ComponentTag : InParams.Descriptor.ComponentTags)
122   Вызывает ISMC->ComponentTags.AddUnique(ComponentTag)
125 Объявляет — const TArray<FString> AdditionalComponentTags = PCGHelpers::GetStringArrayFromCommaSeparatedList(InParams.Descriptor.AdditionalCommaSeparatedTags);
126 Перебор — for (const FString& AdditionalComponentTag : AdditionalComponentTags)
128   Вызывает ISMC->ComponentTags.AddUnique(FName(AdditionalComponentTag))
```

<a id="sym-568773"></a>

## UPCGActorHelpers::GetOrCreateManagedISMC::__anon1492baeb0202

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 168 · function

```
UPCGActorHelpers::GetOrCreateManagedISMC::__anon1492baeb0202(UPCGManagedResource* InResource)
```

Лямбда AST · строки 168–197

```
167 Захват лямбды — [&MatchingResource, &InParams, &InTargetActor, &Descriptor, bTransient]
170 Если (MatchingResource)
172   Завершает вызов без значения
175 Если (UPCGManagedISMComponent* Resource = Cast<UPCGManagedISMComponent>(InResource))
177   Если (!Resource->GetSettingsCrc().IsValid() || Resource->GetSettingsCrc() != InParams.SettingsCrc || (InParams.DataCrc.IsValid() && Resource->GetDataCrc() != InParams.DataCrc) || !Resource->CanBeUsed())
181     Завершает вызов без значения
184   Если (UInstancedStaticMeshComponent* ISMC = Resource->GetComponent())
186     Если (IsValid(ISMC) && ISMC->GetOwner() == InTargetActor && ISMC->NumCustomDataFloats == InParams.NumCustomDataFloats && Resource->GetDescriptor() == Descriptor && ISMC->HasAnyFlags(RF_Transient) == bTransient && Algo::Compare(ISMC->GetDefaultCustomPrimitiveData().Data, InParams.CustomPrimitiveData, [](const float LHS, const float RHS) { return FMath::IsNearlyEqual(LHS, RHS); }))
193       Записывает в MatchingResource значение Resource
```

<a id="sym-568774"></a>

## UPCGActorHelpers::GetOrCreateManagedISMC::__anon1492baeb0202::__anon1492baeb0302

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 191 · function

```
UPCGActorHelpers::GetOrCreateManagedISMC::__anon1492baeb0202::__anon1492baeb0302(const float LHS, const float RHS)
```

Лямбда AST · строки 191–191

```
191 Захват лямбды — []
191 Возвращает FMath::IsNearlyEqual(LHS, RHS)
```

<a id="sym-568775"></a>

## UPCGActorHelpers::GetOrCreateManagedABMC

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 278 · function

```
UPCGManagedISKMComponent * UPCGActorHelpers::GetOrCreateManagedABMC(AActor * InTargetActor,IPCGGraphExecutionSource * InExecutionSource,const FPCGSkinnedMeshComponentBuilderParams & InParams,FPCGContext * OptionalContext)
```

AST · строки 278–415

```
280 Вызывает check(InTargetActor && InExecutionSource)
282 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGActorHelpers::GetOrCreateManagedABMC)
284 Объявляет — UObject* ExecutionSourceObject = CastChecked<UObject>(InExecutionSource);
286 Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(InExecutionSource);
287 Если (!ContainerHelper.IsValid())
289   Возвращает nullptr
292 Объявляет — FSkinnedMeshComponentDescriptor Descriptor(InParams.Descriptor);
294 Объявляет — const USkinnedAsset* SkinnedAsset = Descriptor.SkinnedAsset;
295 Если (!SkinnedAsset)
297   Возвращает nullptr
300 Объявляет — auto AddTagsToComponent = [ExecutionSourceObject, &InParams](UInstancedSkinnedMeshComponent* ISKMC) { ISKMC->ComponentTags.AddUnique(PCGHelpers::DefaultPCGTag); ISKMC->ComponentTags.AddUnique(ExecutionSourceObject->GetFName()); for (const FName& ComponentTag : InParams.Descriptor.ComponentTags) { ISKMC->ComponentTags.AddUnique(ComponentTag); } const TArray<FString> AdditionalComponentTags = PCGHelpers::GetStringArrayFromCommaSeparatedList(InParams.Descriptor.AdditionalCommaSeparatedTags); for (const FString& AdditionalComponentTag : AdditionalComponentTags) { ISKMC->ComponentTags.AddUnique(FName(AdditionalComponentTag)); } };
317 Если (!Descriptor.ComponentClass)
319   Записывает в Descriptor.ComponentClass значение UInstancedSkinnedMeshComponent::StaticClass()
323 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGActorHelpers::GetOrCreateManagedABMC::FindMatchingMABMC)
324 Объявляет — UPCGManagedISKMComponent* MatchingResource = nullptr;
325 Если (InParams.SettingsCrc.IsValid())
327   Вызывает ContainerHelper.ForEachManagedResource([&MatchingResource, &InParams, &InTargetActor, &Descriptor](UPCGManagedResource* InResource) { // Early out if already found a match if (MatchingResource) { return; } if (UPCGManagedISKMComponent* Resource = Cast<UPCGManagedISKMComponent>(InResource)) { if (!Resource->GetSettingsCrc().IsValid() || Resource->GetSettingsCrc() != InParams.SettingsCrc || !Resource->CanBeUsed()) { return; } if (UInstancedSkinnedMeshComponent* ISKMC = Resource->GetComponent()) { if (IsValid(ISKMC) && ISKMC->GetOwner() == InTargetActor && ISKMC->GetNumCustomDataFloats() == InParams.NumCustomDataFloats && Resource->GetDescriptor() == Descriptor && ISKMC->HasAnyFlags(RF_Transient) == InParams.bTransient) { MatchingResource = Resource; } } } })
357 Если (MatchingResource)
359   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGActorHelpers::GetOrCreateManagedABMC::MarkAsUsed)
360   Вызывает MatchingResource->MarkAsUsed()
362   Объявляет — UInstancedSkinnedMeshComponent* ISKMC = Cast<UInstancedSkinnedMeshComponent>(MatchingResource->GeneratedComponent.Get());
363   Если (ensure(ISKMC))
365     Вызывает ISKMC->Modify(!InExecutionSource->GetExecutionState().IsInPreviewMode())
366     Вызывает AddTagsToComponent(ISKMC)
369   Возвращает MatchingResource
374 Вызывает InTargetActor->Modify(!InExecutionSource->GetExecutionState().IsInPreviewMode())
376 Объявляет — FString ComponentName = TEXT("ABM_") + SkinnedAsset->GetName();
378 Объявляет — EObjectFlags ObjectFlags = (InExecutionSource->GetExecutionState().IsInPreviewMode() ? RF_Transient | RF_NonPIEDuplicateTransient : RF_NoFlags);
381 Если (InParams.bTransient)
383   Обновляет ObjectFlags операцией |= с RF_Transient
386 Объявляет — UInstancedSkinnedMeshComponent* ISKMC = NewObject<UInstancedSkinnedMeshComponent>(InTargetActor, Descriptor.ComponentClass, MakeUniqueObjectName(InTargetActor, Descriptor.ComponentClass, FName(ComponentName)), ObjectFlags);
387 Вызывает Descriptor.InitComponent(ISKMC)
388 Вызывает ISKMC->SetNumCustomDataFloats(InParams.NumCustomDataFloats)
390 Вызывает ISKMC->RegisterComponent()
391 Вызывает InTargetActor->AddInstanceComponent(ISKMC)
393 Если (!ISKMC->AttachToComponent(InTargetActor->GetRootComponent(), FAttachmentTransformRules(EAttachmentRule::KeepRelative, EAttachmentRule::KeepWorld, EAttachmentRule::KeepWorld, false)))
395   Вызывает PCGLog::Component::LogComponentAttachmentFailedWarning(OptionalContext)
399 Вызывает AddTagsToComponent(ISKMC)
402 Объявляет — UPCGManagedISKMComponent* Resource = NewObject<UPCGManagedISKMComponent>(ExecutionSourceObject, NAME_None, InParams.bTransient ? RF_Transient : RF_NoFlags);
403 Вызывает Resource->SetComponent(ISKMC)
404 Вызывает Resource->SetDescriptor(Descriptor)
405 Если (InTargetActor->GetRootComponent())
407   Вызывает Resource->SetRootLocation(InTargetActor->GetRootComponent()->GetComponentLocation())
410 Вызывает Resource->SetSettingsCrc(InParams.SettingsCrc)
412 Вызывает ContainerHelper.AddManagedResource(Resource)
414 Возвращает Resource
```

<a id="sym-568776"></a>

## UPCGActorHelpers::GetOrCreateManagedABMC::__anon1492baeb0402

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 301 · function

```
UPCGActorHelpers::GetOrCreateManagedABMC::__anon1492baeb0402(UInstancedSkinnedMeshComponent* ISKMC)
```

Лямбда AST · строки 301–315

```
300 Захват лямбды — [ExecutionSourceObject, &InParams]
302 Вызывает ISKMC->ComponentTags.AddUnique(PCGHelpers::DefaultPCGTag)
303 Вызывает ISKMC->ComponentTags.AddUnique(ExecutionSourceObject->GetFName())
305 Перебор — for (const FName& ComponentTag : InParams.Descriptor.ComponentTags)
307   Вызывает ISKMC->ComponentTags.AddUnique(ComponentTag)
310 Объявляет — const TArray<FString> AdditionalComponentTags = PCGHelpers::GetStringArrayFromCommaSeparatedList(InParams.Descriptor.AdditionalCommaSeparatedTags);
311 Перебор — for (const FString& AdditionalComponentTag : AdditionalComponentTags)
313   Вызывает ISKMC->ComponentTags.AddUnique(FName(AdditionalComponentTag))
```

<a id="sym-568777"></a>

## UPCGActorHelpers::GetOrCreateManagedABMC::__anon1492baeb0502

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 328 · function

```
UPCGActorHelpers::GetOrCreateManagedABMC::__anon1492baeb0502(UPCGManagedResource* InResource)
```

Лямбда AST · строки 328–354

```
327 Захват лямбды — [&MatchingResource, &InParams, &InTargetActor, &Descriptor]
330 Если (MatchingResource)
332   Завершает вызов без значения
335 Если (UPCGManagedISKMComponent* Resource = Cast<UPCGManagedISKMComponent>(InResource))
337   Если (!Resource->GetSettingsCrc().IsValid() || Resource->GetSettingsCrc() != InParams.SettingsCrc || !Resource->CanBeUsed())
339     Завершает вызов без значения
342   Если (UInstancedSkinnedMeshComponent* ISKMC = Resource->GetComponent())
344     Если (IsValid(ISKMC) && ISKMC->GetOwner() == InTargetActor && ISKMC->GetNumCustomDataFloats() == InParams.NumCustomDataFloats && Resource->GetDescriptor() == Descriptor && ISKMC->HasAnyFlags(RF_Transient) == InParams.bTransient)
350       Записывает в MatchingResource значение Resource
```

<a id="sym-568778"></a>

## UPCGActorHelpers::GetOrCreateSplineMeshComponent

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 418 · function

```
USplineMeshComponent * UPCGActorHelpers::GetOrCreateSplineMeshComponent(AActor * InTargetActor,UPCGComponent * InSourceComponent,uint64 SettingsUID,const FPCGSplineMeshComponentBuilderParameters & InParams)
```

Возвращает результат GetOrCreateSplineMeshComponent с аргументами InTargetActor, InSourceComponent, InParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–421

```
420 Возвращает GetOrCreateSplineMeshComponent(InTargetActor, InSourceComponent, InParams)
```

<a id="sym-568779"></a>

## UPCGActorHelpers::GetOrCreateManagedSplineMeshComponent

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 425 · function

```
UPCGManagedSplineMeshComponent * UPCGActorHelpers::GetOrCreateManagedSplineMeshComponent(AActor * InTargetActor,UPCGComponent * InSourceComponent,uint64 SettingsUID,const FPCGSplineMeshComponentBuilderParameters & InParams)
```

Возвращает результат GetOrCreateManagedSplineMeshComponent с аргументами InTargetActor, InSourceComponent, InParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает GetOrCreateManagedSplineMeshComponent(InTargetActor, InSourceComponent, InParams)
```

<a id="sym-568780"></a>

## UPCGActorHelpers::GetOrCreateSplineMeshComponent

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 430 · function

```
USplineMeshComponent * UPCGActorHelpers::GetOrCreateSplineMeshComponent(AActor * InTargetActor,IPCGGraphExecutionSource * InExecutionSource,const FPCGSplineMeshComponentBuilderParameters & InParams,FPCGContext * OptionalContext)
```

AST · строки 430–441

```
432 Объявляет — UPCGManagedSplineMeshComponent* ManagedComponent = GetOrCreateManagedSplineMeshComponent(InTargetActor, InExecutionSource, InParams, OptionalContext);
433 Если (ManagedComponent)
435   Возвращает ManagedComponent->GetComponent()
437 Иначе
439   Возвращает nullptr
```

<a id="sym-568781"></a>

## UPCGActorHelpers::GetOrCreateManagedSplineMeshComponent

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 443 · function

```
UPCGManagedSplineMeshComponent * UPCGActorHelpers::GetOrCreateManagedSplineMeshComponent(AActor * InTargetActor,IPCGGraphExecutionSource * InExecutionSource,const FPCGSplineMeshComponentBuilderParameters & InParams,FPCGContext * OptionalContext)
```

AST · строки 443–589

```
445 Вызывает check(InTargetActor && InExecutionSource)
447 Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(InExecutionSource);
448 Если (!ContainerHelper.IsValid())
450   Возвращает nullptr
453 Объявляет — const UStaticMesh* StaticMesh = InParams.Descriptor.StaticMesh;
455 Если (!StaticMesh || !InParams.Descriptor.ComponentClass)
457   Возвращает nullptr
460 Объявляет — auto AttachToRoot = [InTargetActor, OptionalContext](USceneComponent* Component) { check(Component); USceneComponent* RootComponent = InTargetActor->GetRootComponent(); // Implementation note: since the data passed to the params here is in world space, // We need the transform on the spline mesh component to be the identity - in world space, because unlike the ISMs // where we can set the instances and specify the data is in world space, we can't do that here. FAttachmentTransformRules AttachmentRules(EAttachmentRule::KeepWorld, EAttachmentRule::KeepWorld, EAttachmentRule::KeepWorld, /*bInWeldSimulatedBodies=*/false); // If already attached, detach first. if (Component->GetAttachParent()) { Component->DetachFromComponent(FDetachmentTransformRules(AttachmentRules, /*bInCallModify=*/false)); } if (!Component->AttachToComponent(RootComponent, AttachmentRules)) { PCGLog::Component::LogComponentAttachmentFailedWarning(OptionalContext); } };
482 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGActorHelpers::GetOrCreateManagedSplineMeshComponent)
485 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGActorHelpers::GetOrCreateManagedSplineMeshComponent::FindMatchingManagedSplineMeshComponent)
487 Объявляет — UPCGManagedSplineMeshComponent* MatchingResource = nullptr;
488 Если (InParams.SettingsCrc.IsValid())
490   Вызывает ContainerHelper.ForEachManagedResource([&MatchingResource, &InParams, &InTargetActor](UPCGManagedResource* InResource) { // Early out if already found a match if (MatchingResource) { return; } if (UPCGManagedSplineMeshComponent* Resource = Cast<UPCGManagedSplineMeshComponent>(InResource)) { if (!Resource->GetSettingsCrc().IsValid() || Resource->GetSettingsCrc() != InParams.SettingsCrc || !Resource->CanBeUsed()) { return; } if (USplineMeshComponent* SplineMeshComponent = Resource->GetComponent()) { if (IsValid(SplineMeshComponent) && SplineMeshComponent->GetOwner() == InTargetActor && Resource->GetDescriptor() == InParams.Descriptor && Resource->GetSplineMeshParams() == InParams.SplineMeshParams) { MatchingResource = Resource; } } } })
519 Если (MatchingResource)
521   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGActorHelpers::GetOrCreateManagedSplineMeshComponent::MarkAsUsed)
522   Вызывает MatchingResource->MarkAsUsed()
524   Объявляет — USplineMeshComponent* SplineMeshComponent = MatchingResource->GetComponent();
525   Если (ensure(SplineMeshComponent))
527     Вызывает SplineMeshComponent->Modify(!InExecutionSource->GetExecutionState().IsInPreviewMode())
529     Объявляет — const USceneComponent* RootComponent = InTargetActor->GetRootComponent();
532     Если (SplineMeshComponent->GetAttachParent() != RootComponent || (RootComponent && SplineMeshComponent->Mobility != RootComponent->Mobility) || (SplineMeshComponent->Mobility != InParams.Descriptor.Mobility))
536       Записывает в SplineMeshComponent->Mobility значение InParams.Descriptor.Mobility
537       Вызывает AttachToRoot(SplineMeshComponent)
541   Возвращает MatchingResource
546 Вызывает InTargetActor->Modify(!InExecutionSource->GetExecutionState().IsInPreviewMode())
548 Объявляет — FString ComponentName = TEXT("PCGSplineMeshComponent_") + StaticMesh->GetName();
549 Объявляет — const EObjectFlags ObjectFlags = (InExecutionSource->GetExecutionState().IsInPreviewMode() ? RF_Transient | RF_NonPIEDuplicateTransient : RF_NoFlags);
550 Объявляет — USplineMeshComponent* SplineMeshComponent = InParams.Descriptor.CreateComponent(InTargetActor, MakeUniqueObjectName(InTargetActor, InParams.Descriptor.ComponentClass, FName(ComponentName)), ObjectFlags);
554 Объявляет — const FPCGSplineMeshParams& SplineMeshParams = InParams.SplineMeshParams;
555 Вызывает SplineMeshComponent->SetStartAndEnd(SplineMeshParams.StartPosition, SplineMeshParams.StartTangent, SplineMeshParams.EndPosition, SplineMeshParams.EndTangent)
556 Вызывает SplineMeshComponent->SetStartRollDegrees(SplineMeshParams.StartRollDegrees)
557 Вызывает SplineMeshComponent->SetEndRollDegrees(SplineMeshParams.EndRollDegrees)
558 Вызывает SplineMeshComponent->SetStartScale(SplineMeshParams.StartScale)
559 Вызывает SplineMeshComponent->SetEndScale(SplineMeshParams.EndScale)
560 Вызывает SplineMeshComponent->SetForwardAxis((ESplineMeshAxis::Type)SplineMeshParams.ForwardAxis)
561 Вызывает SplineMeshComponent->SetSplineUpDir(SplineMeshParams.SplineUpDir)
562 Вызывает SplineMeshComponent->SetStartOffset(SplineMeshParams.StartOffset)
563 Вызывает SplineMeshComponent->SetEndOffset(SplineMeshParams.EndOffset)
564 Записывает в SplineMeshComponent->SplineParams.NaniteClusterBoundsScale значение SplineMeshParams.NaniteClusterBoundsScale
565 Записывает в SplineMeshComponent->SplineBoundaryMin значение SplineMeshParams.SplineBoundaryMin
566 Записывает в SplineMeshComponent->SplineBoundaryMax значение SplineMeshParams.SplineBoundaryMax
567 Записывает в SplineMeshComponent->bSmoothInterpRollScale значение SplineMeshParams.bSmoothInterpRollScale
570 Вызывает SplineMeshComponent->RegisterComponent()
571 Вызывает InTargetActor->AddInstanceComponent(SplineMeshComponent)
573 Вызывает AttachToRoot(SplineMeshComponent)
575 Объявляет — UObject* ExecutionSourceObject = CastChecked<UObject>(InExecutionSource);
576 Вызывает SplineMeshComponent->ComponentTags.Add(ExecutionSourceObject->GetFName())
577 Вызывает SplineMeshComponent->ComponentTags.Add(PCGHelpers::DefaultPCGTag)
580 Объявляет — UPCGManagedSplineMeshComponent* Resource = NewObject<UPCGManagedSplineMeshComponent>(ExecutionSourceObject);
581 Вызывает Resource->SetComponent(SplineMeshComponent)
582 Вызывает Resource->SetDescriptor(InParams.Descriptor)
583 Вызывает Resource->SetSplineMeshParams(InParams.SplineMeshParams)
584 Вызывает Resource->SetSettingsCrc(InParams.SettingsCrc)
586 Вызывает ContainerHelper.AddManagedResource(Resource)
588 Возвращает Resource
```

<a id="sym-568782"></a>

## UPCGActorHelpers::GetOrCreateManagedSplineMeshComponent::__anon1492baeb0602

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 461 · function

```
UPCGActorHelpers::GetOrCreateManagedSplineMeshComponent::__anon1492baeb0602(USceneComponent* Component)
```

Лямбда AST · строки 461–480

```
460 Захват лямбды — [InTargetActor, OptionalContext]
462 Вызывает check(Component)
463 Объявляет — USceneComponent* RootComponent = InTargetActor->GetRootComponent();
468 Объявляет — FAttachmentTransformRules AttachmentRules(EAttachmentRule::KeepWorld, EAttachmentRule::KeepWorld, EAttachmentRule::KeepWorld, /*bInWeldSimulatedBodies=*/false);
471 Если (Component->GetAttachParent())
473   Вызывает Component->DetachFromComponent(FDetachmentTransformRules(AttachmentRules, /*bInCallModify=*/false))
476 Если (!Component->AttachToComponent(RootComponent, AttachmentRules))
478   Вызывает PCGLog::Component::LogComponentAttachmentFailedWarning(OptionalContext)
```

<a id="sym-568783"></a>

## UPCGActorHelpers::GetOrCreateManagedSplineMeshComponent::__anon1492baeb0702

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 491 · function

```
UPCGActorHelpers::GetOrCreateManagedSplineMeshComponent::__anon1492baeb0702(UPCGManagedResource* InResource)
```

Лямбда AST · строки 491–516

```
490 Захват лямбды — [&MatchingResource, &InParams, &InTargetActor]
493 Если (MatchingResource)
495   Завершает вызов без значения
498 Если (UPCGManagedSplineMeshComponent* Resource = Cast<UPCGManagedSplineMeshComponent>(InResource))
500   Если (!Resource->GetSettingsCrc().IsValid() || Resource->GetSettingsCrc() != InParams.SettingsCrc || !Resource->CanBeUsed())
502     Завершает вызов без значения
505   Если (USplineMeshComponent* SplineMeshComponent = Resource->GetComponent())
507     Если (IsValid(SplineMeshComponent) && SplineMeshComponent->GetOwner() == InTargetActor && Resource->GetDescriptor() == InParams.Descriptor && Resource->GetSplineMeshParams() == InParams.SplineMeshParams)
512       Записывает в MatchingResource значение Resource
```

<a id="sym-568784"></a>

## UPCGActorHelpers::DeleteActors

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 591 · function

```
bool UPCGActorHelpers::DeleteActors(UWorld * World,const TArray<TSoftObjectPtr<AActor>> & ActorsToDelete)
```

AST · строки 591–636

```
593 Если (!World || ActorsToDelete.Num() == 0)
595   Возвращает true
598 Ветка препроцессора — #if WITH_EDITOR
599   Если (IPCGEditorModule* EditorModule = IPCGEditorModule::Get())
601     Вызывает EditorModule->SetOutlinerUIRefreshDelay(UE::PCGActorHelpers::Local::OutlinerUIRefreshDelay)
605 Объявляет — TArray<AActor*> ActorsToDestroy;
606 Вызывает ActorsToDestroy.Reserve(ActorsToDelete.Num())
609 Перебор — for (const TSoftObjectPtr<AActor>& ManagedActor : ActorsToDelete)
612   Если (AActor* Actor = ManagedActor.Get(); Actor && Actor->GetWorld())
614     Вызывает ActorsToDestroy.Add(Actor)
618 Ветка препроцессора — #if WITH_EDITOR
619   Если (!ActorsToDestroy.IsEmpty())
622     Объявляет — FDeselectedActorsEvent DeselectedActorsEvent(ActorsToDestroy);
627 Перебор — for (AActor* ActorToDestroy : ActorsToDestroy)
629   Если (!ensure(World->DestroyActor(ActorToDestroy)))
631     Вызывает UE_LOGF(LogPCG, Warning, "Actor %ls failed to be destroyed.", *ActorToDestroy->GetPathName())
635 Возвращает true
```

<a id="sym-568785"></a>

## UPCGActorHelpers::ForEachActorInLevel

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 638 · function

```
void UPCGActorHelpers::ForEachActorInLevel(ULevel * Level,TSubclassOf<AActor> ActorClass,TFunctionRef<bool (AActor *)> Callback)
```

AST · строки 638–655

```
640 Если (!Level)
642   Завершает вызов без значения
645 Перебор — for (AActor* Actor : Level->Actors)
647   Если (Actor && Actor->IsA(ActorClass))
649     Если (!Callback(Actor))
651       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-568786"></a>

## UPCGActorHelpers::ForEachActorInWorld

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 657 · function

```
void UPCGActorHelpers::ForEachActorInWorld(UWorld * World,TSubclassOf<AActor> ActorClass,TFunctionRef<bool (AActor *)> Callback)
```

AST · строки 657–674

```
659 Если (!World)
661   Завершает вызов без значения
664 Цикл — for (TActorIterator<AActor> It(World, ActorClass); It; ++It)
666   Если (AActor* Actor = *It)
668     Если (!Callback(Actor))
670       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-568787"></a>

## UPCGActorHelpers::SpawnDefaultActor

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 676 · function

```
AActor * UPCGActorHelpers::SpawnDefaultActor(UWorld * World,ULevel * Level,TSubclassOf<AActor> ActorClass,FName BaseName,const FTransform & Transform,AActor * Parent)
```

AST · строки 676–687

```
678 Если (!World || !ActorClass)
680   Возвращает nullptr
683 Объявляет — FActorSpawnParameters SpawnParams;
684 Записывает в SpawnParams.Name значение MakeUniqueObjectName(Level ? Level : World->GetCurrentLevel(), ActorClass, BaseName)
686 Возвращает SpawnDefaultActor(World, Level, ActorClass, Transform, SpawnParams, Parent)
```

<a id="sym-568788"></a>

## UPCGActorHelpers::SpawnDefaultActor

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 689 · function

```
AActor * UPCGActorHelpers::SpawnDefaultActor(UWorld * World,ULevel * Level,TSubclassOf<AActor> ActorClass,const FTransform & Transform,const FActorSpawnParameters & InSpawnParams,AActor * Parent)
```

AST · строки 689–702

```
691 Объявляет — FActorSpawnParameters ActorSpawnParams(InSpawnParams);
692 Если (Level)
694   Записывает в ActorSpawnParams.OverrideLevel значение Level
697 Объявляет — FSpawnDefaultActorParams SpawnDefaultActorParams(World, ActorClass, Transform, ActorSpawnParams);
699 Записывает в SpawnDefaultActorParams.Parent значение Parent
701 Возвращает SpawnDefaultActor(SpawnDefaultActorParams)
```

<a id="sym-568789"></a>

## UPCGActorHelpers::SpawnDefaultActor

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 704 · function

```
AActor * UPCGActorHelpers::SpawnDefaultActor(const FSpawnDefaultActorParams & Params)
```

AST с фрагментами · строки 704–863

```
706 Если (!Params.World || !Params.ActorClass)
708   Возвращает nullptr
711 Объявляет — FActorSpawnParameters SpawnParams = Params.SpawnParams;
712 Если (!SpawnParams.OverrideLevel)
714   Записывает в SpawnParams.OverrideLevel значение Params.World->PersistentLevel
717 Если (PCGHelpers::IsRuntimeOrPIE() || Params.bIsPreviewActor)
719   Обновляет SpawnParams.ObjectFlags операцией |= с RF_Transient
722   Если (!Params.bIsRuntime)
724     Обновляет SpawnParams.ObjectFlags операцией |= с RF_NonPIEDuplicateTransient
728 Ветка препроцессора — #if WITH_EDITOR
730   Объявляет — FString DefaultLabel = SpawnParams.Name.IsNone() ? FString() : SpawnParams.Name.ToString();
734   Если (Params.bIsPreviewActor && !Params.bIsRuntime && SpawnParams.OverrideLevel->GetWorldPartition() && !Params.World->IsGameWorld())
737     Объявляет — FString ActorClassName = Params.ActorClass->GetName();
738     Если (Cast<UBlueprint>(Params.ActorClass->ClassGeneratedBy))
740       Вызывает ActorClassName.RemoveFromEnd(TEXT("_C"), ESearchCase::CaseSensitive)
743     Записывает в SpawnParams.Name значение FActorSpawnUtils::MakeUniqueActorName(SpawnParams.OverrideLevel, Params.ActorClass, *ActorClassName, /*bGloballyUniqueName*/true)
746     Если (DefaultLabel.IsEmpty())
748       Записывает в DefaultLabel значение ActorClassName
751     Записывает в SpawnParams.OverridePackage значение UPCGActorHelpers::CreatePreviewPackage(SpawnParams.OverrideLevel, SpawnParams.Name.ToString())
752     Если (SpawnParams.OverridePackage)
754       Записывает в SpawnParams.bCreateActorPackage значение false
758   Если (SpawnParams.InitialActorLabel.IsEmpty())
760     Записывает в SpawnParams.InitialActorLabel значение DefaultLabel
764   Обновляет SpawnParams.bCreateActorPackage операцией &= с !Params.bIsRuntime
767   Объявляет — const UExternalDataLayerInstance* ExternalDataLayerInstance = nullptr;
768   Объявляет — bool bPushedContext = false;
770   Если (!Params.World->IsGameWorld())
772     Перебор — for (const UDataLayerInstance* DataLayerInstance : Params.DataLayerInstances)
774       Если (const UExternalDataLayerInstance* Found = Cast<UExternalDataLayerInstance>(DataLayerInstance))
776         Записывает в ExternalDataLayerInstance значение Found
777         Выходит из ближайшего цикла или switch — break;
782     Вызывает UActorEditorContextSubsystem::Get()->PushContext()
783     Записывает в bPushedContext значение true
786   Операция — ON_SCOPE_EXIT { if (bPushedContext) { UActorEditorContextSubsystem::Get()->PopContext(); } }
795   Объявляет — FScopedOverrideSpawningLevelMountPointObject EDLScope(ExternalDataLayerInstance ? ExternalDataLayerInstance->GetExternalDataLayerAsset() : nullptr);
797   Если (IPCGEditorModule* EditorModule = IPCGEditorModule::Get())
799     Вызывает EditorModule->SetOutlinerUIRefreshDelay(UE::PCGActorHelpers::Local::OutlinerUIRefreshDelay)
803 Объявляет — AActor* NewActor = Params.World->SpawnActor(*Params.ActorClass, &Params.Transform, SpawnParams);
805 Если (!NewActor)
807   Возвращает nullptr
811 Вызывает NewActor->SetActorRelativeScale3D(Params.Transform.GetScale3D())
813 Ветка препроцессора — #if WITH_EDITOR
814   Если (!Params.World->IsGameWorld())
816     Вызывает NewActor->SetHLODLayer(Params.HLODLayer)
819     Перебор — for (const UDataLayerInstance* DataLayerInstance : Params.DataLayerInstances)
821       Если (DataLayerInstance != ExternalDataLayerInstance)
823         Вызывает DataLayerInstance->AddActor(NewActor)
828     Если (AVolume* NewVolume = Cast<AVolume>(NewActor))
830       Объявляет — UCubeBuilder* DefaultBrushBuilder = NewObject<UCubeBuilder>();
831       Вызывает UActorFactory::CreateBrushForVolumeActor(NewVolume, DefaultBrushBuilder)
836 Объявляет — USceneComponent* RootComponent = NewActor->GetRootComponent();
837 Если (!RootComponent)
839   Записывает в RootComponent значение NewObject<USceneComponent>(NewActor, USceneComponent::GetDefaultSceneRootVariableName(), RF_Transactional)
840   Вызывает RootComponent->SetWorldTransform(Params.Transform)
842   Вызывает NewActor->SetRootComponent(RootComponent)
843   Вызывает NewActor->AddInstanceComponent(RootComponent)
845   Вызывает RootComponent->RegisterComponent()
848 Если (Params.bForceStaticMobility)
850   Записывает в RootComponent->Mobility значение EComponentMobility::Static
853 Ветка препроцессора — #if WITH_EDITOR
854   Записывает в RootComponent->bVisualizeComponent значение true
857 Если (Params.Parent)
859   Вызывает NewActor->AttachToActor(Params.Parent, FAttachmentTransformRules::KeepWorldTransform)
862 Возвращает NewActor
```

<a id="sym-568790"></a>

## UPCGActorHelpers::CreatePreviewPackage

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 866 · function

```
UPackage * UPCGActorHelpers::CreatePreviewPackage(ULevel * InLevel,const FString & InActorName)
```

AST · строки 866–882

```
868 Вызывает check(InLevel)
869 Объявляет — TStringBuilderWithBuffer<TCHAR, NAME_SIZE> ActorPath;
870 Обновляет ActorPath операцией += с InLevel->GetPathName()
871 Обновляет ActorPath операцией += с TEXT(".Preview_")
872 Обновляет ActorPath операцией += с InActorName
874 Объявляет — UPackage* ActorPackage = ULevel::CreateActorPackage(InLevel->GetPackage(), InLevel->GetActorPackagingScheme(), ActorPath.ToString());
875 Если (ActorPackage)
878   Вызывает ActorPackage->SetDirtyFlag(false)
879   Вызывает ActorPackage->SetFlags(RF_Transient)
881 Возвращает ActorPackage
```

<a id="sym-568791"></a>

## UPCGActorHelpers::GetCellCoord

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 885 · function

```
FIntVector UPCGActorHelpers::GetCellCoord(FVector InPosition,uint32 InGridSize,bool bUse2DGrid)
```

AST · строки 885–897

```
887 Вызывает check(InGridSize > 0)
889 Объявляет — FVector Temp = InPosition / InGridSize;
892 Возвращает FIntVector( FMath::FloorToInt(Temp.X), FMath::FloorToInt(Temp.Y), bUse2DGrid ? 0 : FMath::FloorToInt(Temp.Z) )
```

<a id="sym-568792"></a>

## UPCGActorHelpers::GetCellCenter

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 899 · function

```
FVector UPCGActorHelpers::GetCellCenter(const FVector & InPosition,uint32 InGridSize,bool bUse2DGrid)
```

AST · строки 899–903

```
901 Объявляет — const FIntVector GridCoords = GetCellCoord(InPosition, InGridSize, bUse2DGrid);
902 Возвращает FVector(GridCoords.X + 0.5, GridCoords.Y + 0.5, GridCoords.Z + 0.5) * InGridSize
```

<a id="sym-568793"></a>

## UPCGActorHelpers::ComputeHashFromActorTagsAndReference

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 905 · function

```
int UPCGActorHelpers::ComputeHashFromActorTagsAndReference(const AActor * InActor,const bool bIncludeTags,const bool bIncludeActorReference)
```

AST · строки 905–927

```
907 Если (!InActor)
909   Возвращает 0
912 Объявляет — int Result = 0;
913 Если (bIncludeTags)
915   Перебор — for (const FName Tag : InActor->Tags)
917     Записывает в Result значение HashCombineFast(Result, GetTypeHash(Tag))
921 Если (bIncludeActorReference)
923   Записывает в Result значение HashCombineFast(Result, GetTypeHash(InActor->GetPathName()))
926 Возвращает Result
```

<a id="sym-568794"></a>

## UPCGActorHelpers::GetIsolatedActorsOriginatingFrom

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 929 · function

```
TArray<APCGIsolatedActor * > UPCGActorHelpers::GetIsolatedActorsOriginatingFrom(const AActor * InActor)
```

AST · строки 929–950

```
931 Объявляет — TArray<APCGIsolatedActor*> IsolatedActors;
933 Если (InActor)
935   Объявляет — TSoftObjectPtr<const AActor> ActorPtr(InActor);
937   Вызывает ForEachActorInWorld(InActor->GetWorld(), APCGIsolatedActor::StaticClass(), [&IsolatedActors, &ActorPtr](AActor* IsolatedActorCandidate) { APCGIsolatedActor* IsolatedActor = Cast<APCGIsolatedActor>(IsolatedActorCandidate); if (IsolatedActor && IsolatedActor->Origin == ActorPtr) { IsolatedActors.Add(IsolatedActor); } return true; })
949 Возвращает IsolatedActors
```

<a id="sym-568795"></a>

## UPCGActorHelpers::GetIsolatedActorsOriginatingFrom::__anon1492baeb0802

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 938 · function

```
UPCGActorHelpers::GetIsolatedActorsOriginatingFrom::__anon1492baeb0802(AActor* IsolatedActorCandidate)
```

Лямбда AST · строки 938–946

```
937 Захват лямбды — [&IsolatedActors, &ActorPtr]
939 Объявляет — APCGIsolatedActor* IsolatedActor = Cast<APCGIsolatedActor>(IsolatedActorCandidate);
940 Если (IsolatedActor && IsolatedActor->Origin == ActorPtr)
942   Вызывает IsolatedActors.Add(IsolatedActor)
945 Возвращает true
```

<a id="sym-568796"></a>

## UPCGActorHelpers::IsolateFromActor

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 952 · function

```
AActor * UPCGActorHelpers::IsolateFromActor(AActor * Actor,const TArray<FName> & RequiredTags)
```

AST · строки 952–961

```
954 Объявляет — FPCGMoveResourceParams Params { .TemplateTargetClass = APCGIsolatedActor::StaticClass(), .RequiredTags = RequiredTags };
960 Возвращает IsolateFromActor(Actor, Params)
```

<a id="sym-568797"></a>

## UPCGActorHelpers::IsolateFromActor

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 963 · function

```
AActor * UPCGActorHelpers::IsolateFromActor(AActor * Actor,const FPCGMoveResourceParams & InParams)
```

AST · строки 963–1056

```
965 Объявляет — UPCGComponent* PCGComponent = Actor ? Actor->GetComponentByClass<UPCGComponent>() : nullptr;
967 Если (!PCGComponent)
969   Возвращает nullptr
973 Объявляет — FPCGMoveResourceParams Params = InParams;
975 Если (!Params.TemplateTargetClass)
977   Записывает в Params.TemplateTargetClass значение APCGIsolatedActor::StaticClass()
980 Вызывает check(Params.TemplateTargetClass)
982 Объявляет — FPCGDataCollection TempCollection;
983 Объявляет — bool bMoveCollectionToIsolatedActor = !Params.TargetDataCollection && Params.TemplateTargetClass->IsChildOf(APCGIsolatedActor::StaticClass());
985 Если (bMoveCollectionToIsolatedActor)
987   Записывает в Params.TargetDataCollection значение &TempCollection
990 Объявляет — AActor* IsolatedActor = PCGComponent->ClearPCGLink(Params);
993 Если (APCGIsolatedActor* IsolatedPCGActor = Cast<APCGIsolatedActor>(IsolatedActor))
995   Записывает в IsolatedPCGActor->Origin значение Actor
998   Если (bMoveCollectionToIsolatedActor)
1000     Записывает в IsolatedPCGActor->Data значение MoveTemp(*Params.TargetDataCollection)
1004   Перебор — for (FPCGTaggedData& TaggedData : IsolatedPCGActor->Data.TaggedData)
1006     Вызывает TaggedData.Data->VisitDataNetwork([IsolatedPCGActor](const UPCGData* InData) { const_cast<UPCGData*>(InData)->Rename(nullptr, IsolatedPCGActor, REN_DontCreateRedirectors); })
1017 Если (IsolatedActor && IsolatedActor != Params.GetTarget<AActor>())
1019   Вызывает IsolatedActor->ForEachComponent(/*bIncludeFromChildActors=*/true, [](UActorComponent* Component) { Component->ComponentTags.Remove(PCGHelpers::DefaultPCGTag); })
1028 Иначе
1028   Если (AActor* TargetActor = Params.GetTarget<AActor>())
1030     Объявляет — TArray<UPCGComponent*> PCGComponents;
1031     Вызывает TargetActor->GetComponents<UPCGComponent>(PCGComponents)
1033     Вызывает TargetActor->ForEachComponent(/*bIncludeFromChildActors=*/true, [&PCGComponents](UActorComponent* Component) { if (Component->ComponentTags.Contains(PCGHelpers::DefaultPCGTag)) { bool bRemoveTag = true; const UObject* PtrOnComponent = Component; TArrayView<const UObject*> ViewOnComponent = MakeArrayView(&PtrOnComponent, 1); for (UPCGComponent* PCGComponent : PCGComponents) { bRemoveTag &= !PCGComponent->IsAnyObjectManagedByResource(ViewOnComponent); } if (bRemoveTag) { Component->ComponentTags.Remove(PCGHelpers::DefaultPCGTag); } } })
1055 Возвращает IsolatedActor
```

<a id="sym-568798"></a>

## UPCGActorHelpers::IsolateFromActor::__anon1492baeb0902

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 1007 · function

```
UPCGActorHelpers::IsolateFromActor::__anon1492baeb0902(const UPCGData* InData)
```

Лямбда AST · строки 1007–1009

```
1006 Захват лямбды — [IsolatedPCGActor]
1008 Вызывает const_cast<UPCGData*>(InData)->Rename(nullptr, IsolatedPCGActor, REN_DontCreateRedirectors)
```

<a id="sym-568799"></a>

## UPCGActorHelpers::IsolateFromActor::__anon1492baeb0a02

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 1020 · function

```
UPCGActorHelpers::IsolateFromActor::__anon1492baeb0a02(UActorComponent* Component)
```

Лямбда AST · строки 1020–1022

```
1019 Захват лямбды — []
1021 Вызывает Component->ComponentTags.Remove(PCGHelpers::DefaultPCGTag)
```

<a id="sym-568800"></a>

## UPCGActorHelpers::IsolateFromActor::__anon1492baeb0b02

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 1034 · function

```
UPCGActorHelpers::IsolateFromActor::__anon1492baeb0b02(UActorComponent* Component)
```

Лямбда AST · строки 1034–1052

```
1033 Захват лямбды — [&PCGComponents]
1035 Если (Component->ComponentTags.Contains(PCGHelpers::DefaultPCGTag))
1037   Объявляет — bool bRemoveTag = true;
1038   Объявляет — const UObject* PtrOnComponent = Component;
1040   Объявляет — TArrayView<const UObject*> ViewOnComponent = MakeArrayView(&PtrOnComponent, 1);
1042   Перебор — for (UPCGComponent* PCGComponent : PCGComponents)
1044     Обновляет bRemoveTag операцией &= с !PCGComponent->IsAnyObjectManagedByResource(ViewOnComponent)
1047   Если (bRemoveTag)
1049     Вызывает Component->ComponentTags.Remove(PCGHelpers::DefaultPCGTag)
```

<a id="sym-568801"></a>

## UPCGActorHelpers::GetExecutionSourcesFromSelectionKey

Plugins/PCG/Source/PCG/Private/Helpers/PCGActorHelpers.cpp, строка 1058 · function

```
TArray<IPCGGraphExecutionSource * > UPCGActorHelpers::GetExecutionSourcesFromSelectionKey(const FPCGGetExecutionSourcesFromSelectionKeyParams & InParams)
```

AST · строки 1058–1098

```
1060 Объявляет — const AActor* InActor = Cast<const AActor>(InParams.SelectionKey.GetObjectFromPath());
1062 Если (!InActor)
1064   Возвращает TArray<IPCGGraphExecutionSource*>()
1067 Объявляет — TArray<UActorComponent*, TInlineAllocator<64>> ActorComponents;
1069 Если (InParams.ActorFilter == EPCGActorFilter::Self || InParams.ActorFilter == EPCGActorFilter::Original)
1071   Вызывает InActor->GetComponents(UPCGComponent::StaticClass(), ActorComponents)
1073 Иначе
1073   Если (InParams.ActorFilter == EPCGActorFilter::Parent || (InParams.ActorFilter == EPCGActorFilter::Root && !InActor->GetParentActor()))
1075     Объявляет — TArray<AActor*> ActorsToCheck;
1076     Вызывает InActor->GetAllChildActors(ActorsToCheck, /*bIncludeDescendants=*/InParams.ActorFilter == EPCGActorFilter::Root)
1077     Вызывает ActorsToCheck.Add(const_cast<AActor*>(InActor))
1078     Объявляет — TArray<UActorComponent*, TInlineAllocator<64>> TempActorComponents;
1079     Перебор — for (AActor* Current : ActorsToCheck)
1082       Вызывает Current->GetComponents(UPCGComponent::StaticClass(), TempActorComponents)
1083       Вызывает ActorComponents.Append(TempActorComponents)
1087 Объявляет — TArray<IPCGGraphExecutionSource*> FoundExecutionSources;
1088 Вызывает FoundExecutionSources.Reserve(ActorComponents.Num())
1089 Перебор — for (UActorComponent* ActorComponent : ActorComponents)
1091   Если (IPCGGraphExecutionSource* ExecutionSource = Cast<IPCGGraphExecutionSource>(ActorComponent))
1093     Вызывает FoundExecutionSources.Add(ExecutionSource)
1097 Возвращает FoundExecutionSources
```

<a id="sym-568802"></a>

## FPCGAssetHelpers::GetGraphAssetRegistryData

Plugins/PCG/Source/PCG/Private/Helpers/PCGAssetHelpers.cpp, строка 14 · function

```
bool FPCGAssetHelpers::GetGraphAssetRegistryData(const FAssetData & AssetData,FPCGAssetHelpers::FGraphAssetOutput & Output)
```

AST · строки 14–82

```
16 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
21 Объявляет — auto GetRecursiveData = [&AssetRegistryModule, &Output](const FAssetData& InAssetData, auto&& Recurse) { if (InAssetData.IsInstanceOf<UPCGGraphInstance>()) { const FSoftObjectPath ParentGraph(InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, Graph))); if (ParentGraph.IsNull()) { return false; } if(Output.Category.IsEmpty()) { Output.Category = InAssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, bOverrideCategory)) ? InAssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, Category)) : FText(); } if(Output.Description.IsEmpty()) { Output.Description = InAssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, bOverrideDescription)) ? InAssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, Description)) : FText(); } // Asset data are not big so that should not be that big of a deal, but they are copied all the time. // If we ever have performances issues, might be good to have a cache. const FAssetData ParentAssetData = AssetRegistryModule.Get().GetAssetByObjectPath(ParentGraph); return ParentAssetData.IsValid() && Recurse(ParentAssetData, Recurse); } else { if (Output.Category.IsEmpty()) { Output.Category = InAssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGGraph, Category)); } if (Output.Description.IsEmpty()) { Output.Description = InAssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGGraph, Description)); } // Implementation note: pins are only present at the graph level if (UPCGGraph* Graph = Cast<UPCGGraph>(InAssetData.FastGetAsset(/*bLoad=*/false))) { Output.CachedPins = Graph->BuildCachedPins(); } else { FString TempString; InAssetData.GetTagValue<FString>(GET_MEMBER_NAME_CHECKED(UPCGGraph, CachedPins), TempString); if (!TempString.IsEmpty()) { FPCGAssetCachedPins::StaticStruct()->ImportText(*TempString, &Output.CachedPins, nullptr, 0, nullptr, FString{}); } } return true; } };
81 Возвращает GetRecursiveData(AssetData, GetRecursiveData)
```

<a id="sym-568803"></a>

## FPCGAssetHelpers::GetGraphAssetRegistryData::__anon55f9b9120102

Plugins/PCG/Source/PCG/Private/Helpers/PCGAssetHelpers.cpp, строка 22 · function

```
FPCGAssetHelpers::GetGraphAssetRegistryData::__anon55f9b9120102(const FAssetData& InAssetData, auto&& Recurse)
```

Лямбда AST · строки 22–79

```
21 Захват лямбды — [&AssetRegistryModule, &Output]
23 Если (InAssetData.IsInstanceOf<UPCGGraphInstance>())
25   Объявляет — const FSoftObjectPath ParentGraph(InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, Graph)));
26   Если (ParentGraph.IsNull())
28     Возвращает false
31   Если (Output.Category.IsEmpty())
33     Записывает в Output.Category значение InAssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, bOverrideCategory)) ? InAssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, Category)) : FText()
38   Если (Output.Description.IsEmpty())
40     Записывает в Output.Description значение InAssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, bOverrideDescription)) ? InAssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, Description)) : FText()
47   Объявляет — const FAssetData ParentAssetData = AssetRegistryModule.Get().GetAssetByObjectPath(ParentGraph);
48   Возвращает ParentAssetData.IsValid() && Recurse(ParentAssetData, Recurse)
50 Иначе
52   Если (Output.Category.IsEmpty())
54     Записывает в Output.Category значение InAssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGGraph, Category))
57   Если (Output.Description.IsEmpty())
59     Записывает в Output.Description значение InAssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGGraph, Description))
63   Если (UPCGGraph* Graph = Cast<UPCGGraph>(InAssetData.FastGetAsset(/*bLoad=*/false)))
65     Записывает в Output.CachedPins значение Graph->BuildCachedPins()
67   Иначе
69     Объявляет — FString TempString;
70     Вызывает InAssetData.GetTagValue<FString>(GET_MEMBER_NAME_CHECKED(UPCGGraph, CachedPins), TempString)
71     Если (!TempString.IsEmpty())
73       Вызывает FPCGAssetCachedPins::StaticStruct()->ImportText(*TempString, &Output.CachedPins, nullptr, 0, nullptr, FString{})
77   Возвращает true
```

<a id="sym-568804"></a>

## FPCGAssetHelpers::GetBlueprintAssetRegistryData

Plugins/PCG/Source/PCG/Private/Helpers/PCGAssetHelpers.cpp, строка 84 · function

```
bool FPCGAssetHelpers::GetBlueprintAssetRegistryData(const FAssetData & AssetData,FPCGAssetHelpers::FBlueprintAssetOutput & Output)
```

AST · строки 84–108

```
87 Записывает в Output.GeneratedClass значение FSoftClassPath(AssetData.GetTagValueRef<FString>(FBlueprintTags::GeneratedClassPath))
88 Записывает в Output.Category значение AssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGBlueprintBaseElement, Category))
89 Записывает в Output.Description значение AssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGBlueprintBaseElement, Description))
90 Записывает в Output.bOnlyExposePreconfiguredSettings значение AssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGBlueprintBaseElement, bOnlyExposePreconfiguredSettings))
91 Записывает в Output.bEnabledPreconfiguredSettings значение AssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGBlueprintBaseElement, bEnablePreconfiguredSettings))
93 Если (UPCGBlueprintBaseElement* BPElement = Cast<UPCGBlueprintBaseElement>(AssetData.FastGetAsset(/*bLoad=*/false)))
95   Записывает в Output.CachedPins значение BPElement->BuildCachedPins()
97 Иначе
99   Объявляет — FString TempString;
100   Вызывает AssetData.GetTagValue<FString>(GET_MEMBER_NAME_CHECKED(UPCGBlueprintBaseElement, CachedPins), TempString)
101   Если (!TempString.IsEmpty())
103     Вызывает FPCGAssetCachedPins::StaticStruct()->ImportText(*TempString, &Output.CachedPins, nullptr, 0, nullptr, FString{})
107 Возвращает true
```

<a id="sym-568805"></a>

## FPCGAssetHelpers::GetSettingsAssetRegistryData

Plugins/PCG/Source/PCG/Private/Helpers/PCGAssetHelpers.cpp, строка 110 · function

```
bool FPCGAssetHelpers::GetSettingsAssetRegistryData(const FAssetData & AssetData,FPCGAssetHelpers::FSettingsAssetOutput & Output)
```

AST · строки 110–165

```
112 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
116 Объявляет — auto ProcessSettings = [&AssetRegistryModule, &Output](const FAssetData& InAssetData) { if(InAssetData.IsInstanceOf<UPCGSettings>()) { Output.Category = InAssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGSettings, Category)); Output.Description = InAssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGSettings, Description)); // Asset is already loaded, we'll use the live values instead if (UPCGSettings* Settings = Cast<UPCGSettings>(InAssetData.FastGetAsset(/*bLoad=*/false))) { Output.CachedPins = Settings->BuildCachedPins(); } else { FString TempString; InAssetData.GetTagValue<FString>(GET_MEMBER_NAME_CHECKED(UPCGSettings, CachedPins), TempString); if (!TempString.IsEmpty()) { FPCGAssetCachedPins::StaticStruct()->ImportText(*TempString, &Output.CachedPins, nullptr, 0, nullptr, FString{}); } } return true; } else { return false; } };
146 Если (AssetData.IsInstanceOf<UPCGSettings>())
148   Возвращает ProcessSettings(AssetData)
150 Иначе
150   Если (AssetData.IsInstanceOf<UPCGSettingsInstance>())
152     Объявляет — const FSoftObjectPath OriginalSettingsPath(AssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UPCGSettingsInstance, Settings)));
153     Если (OriginalSettingsPath.IsNull())
155       Возвращает false
158     Объявляет — const FAssetData OriginalAssetData = AssetRegistryModule.Get().GetAssetByObjectPath(OriginalSettingsPath);
159     Возвращает OriginalAssetData.IsValid() && ProcessSettings(OriginalAssetData)
161   Иначе
163     Возвращает false
```

<a id="sym-568806"></a>

## FPCGAssetHelpers::GetSettingsAssetRegistryData::__anon55f9b9120202

Plugins/PCG/Source/PCG/Private/Helpers/PCGAssetHelpers.cpp, строка 117 · function

```
FPCGAssetHelpers::GetSettingsAssetRegistryData::__anon55f9b9120202(const FAssetData& InAssetData)
```

Лямбда AST · строки 117–144

```
116 Захват лямбды — [&AssetRegistryModule, &Output]
118 Если (InAssetData.IsInstanceOf<UPCGSettings>())
120   Записывает в Output.Category значение InAssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGSettings, Category))
121   Записывает в Output.Description значение InAssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGSettings, Description))
124   Если (UPCGSettings* Settings = Cast<UPCGSettings>(InAssetData.FastGetAsset(/*bLoad=*/false)))
126     Записывает в Output.CachedPins значение Settings->BuildCachedPins()
128   Иначе
130     Объявляет — FString TempString;
131     Вызывает InAssetData.GetTagValue<FString>(GET_MEMBER_NAME_CHECKED(UPCGSettings, CachedPins), TempString)
132     Если (!TempString.IsEmpty())
134       Вызывает FPCGAssetCachedPins::StaticStruct()->ImportText(*TempString, &Output.CachedPins, nullptr, 0, nullptr, FString{})
138   Возвращает true
140 Иначе
142   Возвращает false
```

<a id="sym-568807"></a>

## FPCGAsync::GetNumTasks

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 37 · function

```
int32 FPCGAsync::GetNumTasks(FPCGAsyncState * AsyncState,int32 InDefaultNumTasks)
```

AST · строки 37–49

```
41 Объявляет — int32 NumTasks = AsyncState ? FMath::Max(1, InDefaultNumTasks) : 1;
43 Если (AsyncState && AsyncState->NumAvailableTasks > 0)
45   Записывает в NumTasks значение FMath::Min(AsyncState->NumAvailableTasks, NumTasks)
48 Возвращает NumTasks
```

<a id="sym-568808"></a>

## FPCGAsync::PrivateAsyncPointProcessing

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 51 · function

```
void FPCGAsync::PrivateAsyncPointProcessing(FPCGAsyncState * AsyncState,int32 MinIterationsPerTask,int32 NumIterations,TArray<FPCGPoint> & OutPoints,const TFunction<int32 (int32,int32)> & IterationInnerLoop)
```

AST · строки 51–132

```
53 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::AsyncPointProcessing)
55 Вызывает check(MinIterationsPerTask > 0 && NumIterations >= 0)
56 Если (MinIterationsPerTask <= 0 || NumIterations <= 0)
58   Завершает вызов без значения
61 Объявляет — const int32 NumTasks = GetNumTasks(AsyncState, NumIterations / MinIterationsPerTask);
62 Объявляет — const int32 IterationsPerTask = NumIterations / NumTasks;
63 Объявляет — const int32 NumFutures = NumTasks - 1;
66 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::AsyncPointProcessing::AllocatingArray)
68 Вызывает OutPoints.SetNumUninitialized(NumIterations)
72 Объявляет — TArray<UE::Tasks::TTask<int32>> AsyncTasks;
73 Вызывает AsyncTasks.Reserve(NumFutures)
74 Объявляет — const bool bInitBPContext = (AsyncState && AsyncState->bIsCallingBlueprint);
77 Цикл — for (int32 TaskIndex = 0; TaskIndex < NumFutures; ++TaskIndex)
79   Объявляет — const int32 StartIndex = TaskIndex * IterationsPerTask;
80   Объявляет — const int32 EndIndex = StartIndex + IterationsPerTask;
82   Вызывает AsyncTasks.Emplace(UE::Tasks::Launch(UE_SOURCE_LOCATION, [&IterationInnerLoop, StartIndex, EndIndex, bInitBPContext]() { LLM_SCOPE_BYTAG(PCG); if (bInitBPContext) { GInitRunaway(); // Reset counter as threads can run multiple workloads and might not be properly reset. } return IterationInnerLoop(StartIndex, EndIndex); }))
96 Объявляет — int32 NumPointsWrittenOnThisThread = IterationInnerLoop(NumFutures * IterationsPerTask, NumIterations);
100 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::AsyncPointProcessing::WaitAndCollapseArray)
102 Объявляет — auto CollapsePoints = [&OutPoints](int32 RangeIndex, int32 StartPointsIndex, int32 NumPointsToCollapse) { // Move points from [StartsPointIndex, StartsPointIndex + NumberPointsAdded] to [RangeIndex, RangeIndex + NumberPointsAdded] if (StartPointsIndex != RangeIndex) { for (int32 MoveIndex = 0; MoveIndex < NumPointsToCollapse; ++MoveIndex) { OutPoints[RangeIndex + MoveIndex] = MoveTemp(OutPoints[StartPointsIndex + MoveIndex]); } } return RangeIndex + NumPointsToCollapse; };
116 Объявляет — int RangeIndex = 0;
117 Цикл — for (int32 AsyncIndex = 0; AsyncIndex < AsyncTasks.Num(); ++AsyncIndex)
119   Объявляет — const int32 StartPointsIndex = AsyncIndex * IterationsPerTask;
121   Объявляет — UE::Tasks::TTask<int32>& AsyncTask = AsyncTasks[AsyncIndex];
122   Вызывает AsyncTask.Wait()
123   Объявляет — const int32 NumberOfPointsAdded = AsyncTask.GetResult();
124   Записывает в RangeIndex значение CollapsePoints(RangeIndex, StartPointsIndex, NumberOfPointsAdded)
128 Записывает в RangeIndex значение CollapsePoints(RangeIndex, NumFutures * IterationsPerTask, NumPointsWrittenOnThisThread)
130 Вызывает OutPoints.SetNum(RangeIndex)
```

<a id="sym-568809"></a>

## FPCGAsync::PrivateAsyncPointProcessing::__anon57d71d7d0102

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 83 · function

```
FPCGAsync::PrivateAsyncPointProcessing::__anon57d71d7d0102()
```

Лямбда AST · строки 83–92

```
82 Захват лямбды — [&IterationInnerLoop, StartIndex, EndIndex, bInitBPContext]
84 Вызывает LLM_SCOPE_BYTAG(PCG)
86 Если (bInitBPContext)
88   Вызывает GInitRunaway()
91 Возвращает IterationInnerLoop(StartIndex, EndIndex)
```

<a id="sym-568810"></a>

## FPCGAsync::PrivateAsyncPointProcessing::__anon57d71d7d0202

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 103 · function

```
FPCGAsync::PrivateAsyncPointProcessing::__anon57d71d7d0202(int32 RangeIndex, int32 StartPointsIndex, int32 NumPointsToCollapse)
```

Лямбда AST · строки 103–114

```
102 Захват лямбды — [&OutPoints]
105 Если (StartPointsIndex != RangeIndex)
107   Цикл — for (int32 MoveIndex = 0; MoveIndex < NumPointsToCollapse; ++MoveIndex)
109     Записывает в OutPoints[RangeIndex + MoveIndex] значение MoveTemp(OutPoints[StartPointsIndex + MoveIndex])
113 Возвращает RangeIndex + NumPointsToCollapse
```

<a id="sym-568811"></a>

## FPCGAsync::PrivateAsyncPointProcessing

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 134 · function

```
void FPCGAsync::PrivateAsyncPointProcessing(FPCGAsyncState * AsyncState,int32 MinIterationsPerTask,int32 NumIterations,TArray<FPCGPoint> & OutPoints,const TFunction<bool (int32,FPCGPoint &)> & PointFunc)
```

AST · строки 134–153

```
136 Объявляет — auto IterationInnerLoop = [&PointFunc, &OutPoints](int32 StartIndex, int32 EndIndex) -> int32 { TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::AsyncPointProcessing::InnerLoop); int32 NumPointsWritten = 0; for (int32 Index = StartIndex; Index < EndIndex; ++Index) { if (PointFunc(Index, OutPoints[StartIndex + NumPointsWritten])) { ++NumPointsWritten; } } return NumPointsWritten; };
152 Вызывает PrivateAsyncPointProcessing(AsyncState, MinIterationsPerTask, NumIterations, OutPoints, IterationInnerLoop)
```

<a id="sym-568812"></a>

## FPCGAsync::PrivateAsyncPointProcessing::__anon57d71d7d0302

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 137 · function

```
int32 FPCGAsync::PrivateAsyncPointProcessing::__anon57d71d7d0302(int32 StartIndex, int32 EndIndex)
```

Лямбда AST · строки 137–150

```
136 Захват лямбды — [&PointFunc, &OutPoints]
138 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::AsyncPointProcessing::InnerLoop)
139 Объявляет — int32 NumPointsWritten = 0;
141 Цикл — for (int32 Index = StartIndex; Index < EndIndex; ++Index)
143   Если (PointFunc(Index, OutPoints[StartIndex + NumPointsWritten]))
145     Операция — ++NumPointsWritten
149 Возвращает NumPointsWritten
```

<a id="sym-568813"></a>

## FPCGAsync::PrivateAsyncMultiPointProcessing

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 155 · function

```
void FPCGAsync::PrivateAsyncMultiPointProcessing(FPCGAsyncState * AsyncState,int32 MinIterationsPerTask,int32 NumIterations,TArray<FPCGPoint> & OutPoints,const TFunction<TArray<FPCGPoint> (int32)> & PointFunc)
```

AST · строки 155–217

```
157 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::AsyncMultiPointProcessing)
158 Вызывает check(MinIterationsPerTask > 0 && NumIterations >= 0)
159 Если (MinIterationsPerTask <= 0 || NumIterations <= 0)
161   Завершает вызов без значения
164 Объявляет — const int32 NumTasks = GetNumTasks(AsyncState, NumIterations / MinIterationsPerTask);
165 Объявляет — const int32 IterationsPerTask = NumIterations / NumTasks;
166 Объявляет — const int32 NumFutures = NumTasks - 1;
168 Объявляет — auto IterationInnerLoop = [&PointFunc](int32 StartIndex, int32 EndIndex) -> TArray<FPCGPoint> { TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::AsyncMultiPointProcessing::InnerLoop); TArray<FPCGPoint> OutPoints; for (int32 Index = StartIndex; Index < EndIndex; ++Index) { OutPoints.Append(PointFunc(Index)); } return OutPoints; };
181 Объявляет — TArray<UE::Tasks::TTask<TArray<FPCGPoint>>> AsyncTasks;
182 Вызывает AsyncTasks.Reserve(NumFutures)
183 Объявляет — const bool bInitBPContext = (AsyncState && AsyncState->bIsCallingBlueprint);
186 Цикл — for (int32 TaskIndex = 0; TaskIndex < NumFutures; ++TaskIndex)
188   Объявляет — const int32 StartIndex = TaskIndex * IterationsPerTask;
189   Объявляет — const int32 EndIndex = StartIndex + IterationsPerTask;
191   Вызывает AsyncTasks.Emplace(UE::Tasks::Launch(UE_SOURCE_LOCATION, [&IterationInnerLoop, StartIndex, EndIndex, bInitBPContext]() -> TArray<FPCGPoint> { LLM_SCOPE_BYTAG(PCG); if (bInitBPContext) { GInitRunaway(); // Reset counter as threads can run multiple workloads and might not be properly reset. } return IterationInnerLoop(StartIndex, EndIndex); }))
204 Объявляет — TArray<FPCGPoint> PointsFromThisThread = IterationInnerLoop(NumFutures * IterationsPerTask, NumIterations);
208 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::AsyncMultiPointProcessing::WaitAndCollapseArray)
209 Перебор — for (UE::Tasks::TTask<TArray<FPCGPoint>>& AsyncTask : AsyncTasks)
211   Вызывает AsyncTask.Wait()
212   Вызывает OutPoints.Append(MoveTemp(AsyncTask.GetResult()))
215 Вызывает OutPoints.Append(MoveTemp(PointsFromThisThread))
```

<a id="sym-568814"></a>

## FPCGAsync::PrivateAsyncMultiPointProcessing::__anon57d71d7d0402

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 169 · function

```
TArray<FPCGPoint> FPCGAsync::PrivateAsyncMultiPointProcessing::__anon57d71d7d0402(int32 StartIndex, int32 EndIndex)
```

Лямбда AST · строки 169–179

```
168 Захват лямбды — [&PointFunc]
170 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::AsyncMultiPointProcessing::InnerLoop)
171 Объявляет — TArray<FPCGPoint> OutPoints;
173 Цикл — for (int32 Index = StartIndex; Index < EndIndex; ++Index)
175   Вызывает OutPoints.Append(PointFunc(Index))
178 Возвращает OutPoints
```

<a id="sym-568815"></a>

## FPCGAsync::PrivateAsyncMultiPointProcessing::__anon57d71d7d0502

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 192 · function

```
TArray<FPCGPoint> FPCGAsync::PrivateAsyncMultiPointProcessing::__anon57d71d7d0502()
```

Лямбда AST · строки 192–201

```
191 Захват лямбды — [&IterationInnerLoop, StartIndex, EndIndex, bInitBPContext]
193 Вызывает LLM_SCOPE_BYTAG(PCG)
195 Если (bInitBPContext)
197   Вызывает GInitRunaway()
200 Возвращает IterationInnerLoop(StartIndex, EndIndex)
```

<a id="sym-568816"></a>

## FPCGAsync::PrivateAsyncPointFilterProcessing

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 219 · function

```
void FPCGAsync::PrivateAsyncPointFilterProcessing(FPCGAsyncState * AsyncState,int32 MinIterationsPerTask,int32 NumIterations,TArray<FPCGPoint> & InFilterPoints,TArray<FPCGPoint> & OutFilterPoints,const TFunction<bool (int32,FPCGPoint &,FPCGPoint &)> & PointFunc)
```

AST · строки 219–347

```
221 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::AsyncPointFilterProcessing)
222 Вызывает check(MinIterationsPerTask > 0 && NumIterations >= 0)
223 Если (MinIterationsPerTask <= 0 || NumIterations <= 0)
225   Завершает вызов без значения
228 Объявляет — const int32 NumTasks = GetNumTasks(AsyncState, NumIterations / MinIterationsPerTask);
229 Объявляет — const int32 IterationsPerTask = NumIterations / NumTasks;
230 Объявляет — const int32 NumFutures = NumTasks - 1;
233 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::AsyncPointProcessing::AllocatingArray)
235 Вызывает InFilterPoints.SetNumUninitialized(NumIterations)
236 Вызывает OutFilterPoints.SetNumUninitialized(NumIterations)
239 Объявляет — auto IterationInnerLoop = [&PointFunc, &InFilterPoints, &OutFilterPoints](int32 StartIndex, int32 EndIndex) -> TPair<int32, int32> { TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::AsyncPointProcessing::InnerLoop); int32 NumPointsInWritten = 0; int32 NumPointsOutWritten = 0; for (int32 Index = StartIndex; Index < EndIndex; ++Index) { if (PointFunc(Index, InFilterPoints[StartIndex + NumPointsInWritten], OutFilterPoints[StartIndex + NumPointsOutWritten])) { ++NumPointsInWritten; } else { ++NumPointsOutWritten; } } return TPair<int32, int32>(NumPointsInWritten, NumPointsOutWritten); };
261 Объявляет — TArray<UE::Tasks::TTask<TPair<int32, int32>>> AsyncTasks;
262 Вызывает AsyncTasks.Reserve(NumFutures)
263 Объявляет — const bool bInitBPContext = (AsyncState && AsyncState->bIsCallingBlueprint);
266 Цикл — for (int32 TaskIndex = 0; TaskIndex < NumFutures; ++TaskIndex)
268   Объявляет — const int32 StartIndex = TaskIndex * IterationsPerTask;
269   Объявляет — const int32 EndIndex = StartIndex + IterationsPerTask;
271   Вызывает AsyncTasks.Emplace(UE::Tasks::Launch(UE_SOURCE_LOCATION, [&IterationInnerLoop, StartIndex, EndIndex, bInitBPContext]() -> TPair<int32, int32> { LLM_SCOPE_BYTAG(PCG); if (bInitBPContext) { GInitRunaway(); // Reset counter as threads can run multiple workloads and might not be properly reset. } return IterationInnerLoop(StartIndex, EndIndex); }))
285 Объявляет — TPair<int32, int32> NumPointsWrittenOnThisThread = IterationInnerLoop(NumFutures * IterationsPerTask, NumIterations);
289 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::AsyncPointFilterProcessing::WaitAndCollapseArray)
291 Объявляет — auto CollapsePoints = [&InFilterPoints, &OutFilterPoints](const TPair<int32, int32>& RangeIndices, int32 StartPointsIndex, const TPair<int32, int32>& NumberOfPointsAdded) -> TPair<int32, int32> { int32 InFilterRangeIndex = RangeIndices.Key; int32 OutFilterRangeIndex = RangeIndices.Value; // Move in-filter points { int NumInFilterPoints = NumberOfPointsAdded.Key; if (StartPointsIndex != InFilterRangeIndex) { for (int32 MoveIndex = 0; MoveIndex < NumInFilterPoints; ++MoveIndex) { InFilterPoints[InFilterRangeIndex + MoveIndex] = MoveTemp(InFilterPoints[StartPointsIndex + MoveIndex]); } } InFilterRangeIndex += NumInFilterPoints; } // Move out-filter points { int NumOutFilterPoints = NumberOfPointsAdded.Value; if (StartPointsIndex != OutFilterRangeIndex) { for (int32 MoveIndex = 0; MoveIndex < NumOutFilterPoints; ++MoveIndex) { OutFilterPoints[OutFilterRangeIndex + MoveIndex] = MoveTemp(OutFilterPoints[StartPointsIndex + MoveIndex]); } } OutFilterRangeIndex += NumOutFilterPoints; } return TPair<int32, int32>(InFilterRangeIndex, OutFilterRangeIndex); };
329 Объявляет — TPair<int32, int32> RangeIndices = TPair<int32, int32>(0, 0);
330 Цикл — for (int32 AsyncIndex = 0; AsyncIndex < AsyncTasks.Num(); ++AsyncIndex)
332   Объявляет — const int32 StartPointsIndex = AsyncIndex * IterationsPerTask;
334   Объявляет — UE::Tasks::TTask<TPair<int32, int32>>& AsyncTask = AsyncTasks[AsyncIndex];
335   Вызывает AsyncTask.Wait()
336   Объявляет — TPair<int32, int32> NumberOfPointsAdded = AsyncTask.GetResult();
338   Записывает в RangeIndices значение CollapsePoints(RangeIndices, StartPointsIndex, NumberOfPointsAdded)
342 Записывает в RangeIndices значение CollapsePoints(RangeIndices, NumFutures * IterationsPerTask, NumPointsWrittenOnThisThread)
344 Вызывает InFilterPoints.SetNum(RangeIndices.Key)
345 Вызывает OutFilterPoints.SetNum(RangeIndices.Value)
```

<a id="sym-568817"></a>

## FPCGAsync::PrivateAsyncPointFilterProcessing::__anon57d71d7d0602

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 240 · function

```
TPair<int32,int32> FPCGAsync::PrivateAsyncPointFilterProcessing::__anon57d71d7d0602(int32 StartIndex, int32 EndIndex)
```

Лямбда AST · строки 240–258

```
239 Захват лямбды — [&PointFunc, &InFilterPoints, &OutFilterPoints]
241 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::AsyncPointProcessing::InnerLoop)
242 Объявляет — int32 NumPointsInWritten = 0;
243 Объявляет — int32 NumPointsOutWritten = 0;
245 Цикл — for (int32 Index = StartIndex; Index < EndIndex; ++Index)
247   Если (PointFunc(Index, InFilterPoints[StartIndex + NumPointsInWritten], OutFilterPoints[StartIndex + NumPointsOutWritten]))
249     Операция — ++NumPointsInWritten
251   Иначе
253     Операция — ++NumPointsOutWritten
257 Возвращает TPair<int32, int32>(NumPointsInWritten, NumPointsOutWritten)
```

<a id="sym-568818"></a>

## FPCGAsync::PrivateAsyncPointFilterProcessing::__anon57d71d7d0702

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 272 · function

```
TPair<int32,int32> FPCGAsync::PrivateAsyncPointFilterProcessing::__anon57d71d7d0702()
```

Лямбда AST · строки 272–281

```
271 Захват лямбды — [&IterationInnerLoop, StartIndex, EndIndex, bInitBPContext]
273 Вызывает LLM_SCOPE_BYTAG(PCG)
275 Если (bInitBPContext)
277   Вызывает GInitRunaway()
280 Возвращает IterationInnerLoop(StartIndex, EndIndex)
```

<a id="sym-568819"></a>

## FPCGAsync::PrivateAsyncPointFilterProcessing::__anon57d71d7d0802

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 292 · function

```
TPair<int32,int32> FPCGAsync::PrivateAsyncPointFilterProcessing::__anon57d71d7d0802(const TPair<int32, int32>& RangeIndices, int32 StartPointsIndex, const TPair<int32, int32>& NumberOfPointsAdded)
```

Лямбда AST · строки 292–327

```
291 Захват лямбды — [&InFilterPoints, &OutFilterPoints]
293 Объявляет — int32 InFilterRangeIndex = RangeIndices.Key;
294 Объявляет — int32 OutFilterRangeIndex = RangeIndices.Value;
298 Объявляет — int NumInFilterPoints = NumberOfPointsAdded.Key;
300 Если (StartPointsIndex != InFilterRangeIndex)
302   Цикл — for (int32 MoveIndex = 0; MoveIndex < NumInFilterPoints; ++MoveIndex)
304     Записывает в InFilterPoints[InFilterRangeIndex + MoveIndex] значение MoveTemp(InFilterPoints[StartPointsIndex + MoveIndex])
308 Обновляет InFilterRangeIndex операцией += с NumInFilterPoints
313 Объявляет — int NumOutFilterPoints = NumberOfPointsAdded.Value;
315 Если (StartPointsIndex != OutFilterRangeIndex)
317   Цикл — for (int32 MoveIndex = 0; MoveIndex < NumOutFilterPoints; ++MoveIndex)
319     Записывает в OutFilterPoints[OutFilterRangeIndex + MoveIndex] значение MoveTemp(OutFilterPoints[StartPointsIndex + MoveIndex])
323 Обновляет OutFilterRangeIndex операцией += с NumOutFilterPoints
326 Возвращает TPair<int32, int32>(InFilterRangeIndex, OutFilterRangeIndex)
```

<a id="sym-568820"></a>

## FPCGAsync::AsyncPointProcessing

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 349 · function

```
void FPCGAsync::AsyncPointProcessing(FPCGContext * Context,int32 NumIterations,TArray<FPCGPoint> & OutPoints,const TFunction<bool (int32,FPCGPoint &)> & PointFunc)
```

AST · строки 349–364

```
351 Объявляет — const int32 MinIterationsPerTask = 256;
353 Если (Context && !Context->AsyncState.bIsRunningAsyncCall)
355   Записывает в Context->AsyncState.bIsRunningAsyncCall значение true
356   Вызывает PrivateAsyncPointProcessing(&Context->AsyncState, MinIterationsPerTask, NumIterations, OutPoints, PointFunc)
357   Записывает в Context->AsyncState.bIsRunningAsyncCall значение false
359 Иначе
362   Вызывает PrivateAsyncPointProcessing(nullptr, MinIterationsPerTask, NumIterations, OutPoints, PointFunc)
```

<a id="sym-568821"></a>

## FPCGAsync::AsyncPointProcessing

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 366 · function

```
void FPCGAsync::AsyncPointProcessing(FPCGContext * Context,const TArray<FPCGPoint> & InPoints,TArray<FPCGPoint> & OutPoints,const TFunction<bool (const FPCGPoint &,FPCGPoint &)> & PointFunc)
```

AST · строки 366–397

```
368 Объявляет — const int32 MinIterationsPerTask = 256;
370 Объявляет — auto IterationInnerLoop = [&PointFunc, &InPoints, &OutPoints](int32 StartIndex, int32 EndIndex) -> int32 { TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::AsyncPointProcessing::InnerLoop); int32 NumPointsWritten = 0; for (int32 Index = StartIndex; Index < EndIndex; ++Index) { if (PointFunc(InPoints[Index], OutPoints[StartIndex + NumPointsWritten])) { ++NumPointsWritten; } } return NumPointsWritten; };
386 Если (Context && !Context->AsyncState.bIsRunningAsyncCall)
388   Записывает в Context->AsyncState.bIsRunningAsyncCall значение true
389   Вызывает PrivateAsyncPointProcessing(&Context->AsyncState, MinIterationsPerTask, InPoints.Num(), OutPoints, IterationInnerLoop)
390   Записывает в Context->AsyncState.bIsRunningAsyncCall значение false
392 Иначе
395   Вызывает PrivateAsyncPointProcessing(nullptr, MinIterationsPerTask, InPoints.Num(), OutPoints, IterationInnerLoop)
```

<a id="sym-568822"></a>

## FPCGAsync::AsyncPointProcessing::__anon57d71d7d0902

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 371 · function

```
int32 FPCGAsync::AsyncPointProcessing::__anon57d71d7d0902(int32 StartIndex, int32 EndIndex)
```

Лямбда AST · строки 371–384

```
370 Захват лямбды — [&PointFunc, &InPoints, &OutPoints]
372 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IPCGElement::AsyncPointProcessing::InnerLoop)
373 Объявляет — int32 NumPointsWritten = 0;
375 Цикл — for (int32 Index = StartIndex; Index < EndIndex; ++Index)
377   Если (PointFunc(InPoints[Index], OutPoints[StartIndex + NumPointsWritten]))
379     Операция — ++NumPointsWritten
383 Возвращает NumPointsWritten
```

<a id="sym-568823"></a>

## FPCGAsync::AsyncPointFilterProcessing

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 399 · function

```
void FPCGAsync::AsyncPointFilterProcessing(FPCGContext * Context,int32 NumIterations,TArray<FPCGPoint> & InFilterPoints,TArray<FPCGPoint> & OutFilterPoints,const TFunction<bool (int32,FPCGPoint &,FPCGPoint &)> & PointFunc)
```

AST · строки 399–413

```
401 Объявляет — const int32 MinIterationsPerTask = 256;
402 Если (Context && !Context->AsyncState.bIsRunningAsyncCall)
404   Записывает в Context->AsyncState.bIsRunningAsyncCall значение true
405   Вызывает PrivateAsyncPointFilterProcessing(&Context->AsyncState, MinIterationsPerTask, NumIterations, InFilterPoints, OutFilterPoints, PointFunc)
406   Записывает в Context->AsyncState.bIsRunningAsyncCall значение false
408 Иначе
411   Вызывает PrivateAsyncPointFilterProcessing(nullptr, MinIterationsPerTask, NumIterations, InFilterPoints, OutFilterPoints, PointFunc)
```

<a id="sym-568824"></a>

## FPCGAsync::AsyncMultiPointProcessing

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 415 · function

```
void FPCGAsync::AsyncMultiPointProcessing(FPCGContext * Context,int32 NumIterations,TArray<FPCGPoint> & OutPoints,const TFunction<TArray<FPCGPoint> (int32)> & PointFunc)
```

AST · строки 415–429

```
417 Объявляет — const int32 MinIterationsPerTask = 256;
418 Если (Context && !Context->AsyncState.bIsRunningAsyncCall)
420   Записывает в Context->AsyncState.bIsRunningAsyncCall значение true
421   Вызывает PrivateAsyncMultiPointProcessing(&Context->AsyncState, MinIterationsPerTask, NumIterations, OutPoints, PointFunc)
422   Записывает в Context->AsyncState.bIsRunningAsyncCall значение false
424 Иначе
427   Вызывает PrivateAsyncMultiPointProcessing(nullptr, MinIterationsPerTask, NumIterations, OutPoints, PointFunc)
```

<a id="sym-568825"></a>

## FPCGAsync::Private::AsyncProcessing

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 431 · function

```
bool FPCGAsync::Private::AsyncProcessing(FPCGAsyncState & AsyncState,int32 NumIterations,TFunctionRef<void (void)> Initialize,TFunctionRef<int32 (int32,int32,int32)> IterationInnerLoop,TFunctionRef<void (int32,int32,int32)> MoveDataRange,TFunctionRef<void (int32)> Finished,const bool bInEnableTimeSlicing,const int32 InChunkSize,const bool bAllowChunkSizeOverride)
```

AST · строки 431–727

```
433 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGAsync::AsyncProcessing)
435 Объявляет — const int32 OverrideChunkSize = ConsoleVar::CVarAsyncOverrideChunkSize.GetValueOnAnyThread();
436 Объявляет — const int32 ChunkSize = bAllowChunkSizeOverride && OverrideChunkSize > 0 ? OverrideChunkSize : InChunkSize;
438 Объявляет — const bool bIsInGameThread = IsInGameThread();
439 Объявляет — const bool bEnableTimeSlicing = bInEnableTimeSlicing && ((bIsInGameThread && !ConsoleVar::CVarDisableAsyncTimeSlicingOnGameThread.GetValueOnAnyThread()) || (!bIsInGameThread && !ConsoleVar::CVarDisableAsyncTimeSlicing.GetValueOnAnyThread()));
441 Если (AsyncState.NumAvailableTasks == 0 || ChunkSize <= 0 || NumIterations <= 0)
444   Возвращает true
447 Объявляет — const int32 ChunksNumber = 1 + ((NumIterations - 1) / ChunkSize);
449 Если (AsyncState.CurrentChunkToCollapse >= ChunksNumber)
452   Возвращает true
455 Если (!AsyncState.bStarted)
457   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGAsync::Private::AsyncProcessing::Initialize)
459   Вызывает Initialize()
461   Записывает в AsyncState.bStarted значение true
462   Записывает в AsyncState.InitialNumIterations значение NumIterations
469   Объявляет — int32 NumTasks = ChunksNumber;
470   Если (AsyncState.NumAvailableTasks > 0)
472     Записывает в NumTasks значение FMath::Min(AsyncState.NumAvailableTasks, NumTasks)
475   Объявляет — const int32 IterationsPerTask = ChunksNumber / NumTasks;
478   Объявляет — const int32 ExtraChunkLimit = ChunksNumber - (IterationsPerTask * NumTasks);
481   Объявляет — const int32 NumFutures = NumTasks - 1;
482   Если (NumFutures != 0)
484     Объявляет — int32 Count = 0;
485     Вызывает AsyncState.TasksChunksStartEnd.Reserve(NumTasks)
486     Цикл — for (int32 i = 0; i < NumTasks; ++i)
488       Объявляет — const int32 NumChunkForThisTask = i < ExtraChunkLimit ? IterationsPerTask + 1 : IterationsPerTask;
489       Вызывает AsyncState.TasksChunksStartEnd.Emplace(Count, Count + NumChunkForThisTask)
490       Обновляет Count операцией += с NumChunkForThisTask
493     Вызывает check(Count == ChunksNumber)
496 Иначе
498   Если (!ensureMsgf(NumIterations == AsyncState.InitialNumIterations, TEXT("NumIterations (%d) mismatch with the initial number of iterations (%d).\n" "It might mean that a new processing is started while the previous one is not done.\n" "Validate on the calling site that if time slicing is enabled, it is waiting for this\n" "function to return true (done) before starting a new processing."), NumIterations, AsyncState.InitialNumIterations))
505     Вызывает AsyncState.Reset()
506     Возвращает true
510 Объявляет — const int32 NumFutures = FMath::Max(0, AsyncState.TasksChunksStartEnd.Num() - 1);
513 Операция — struct FSynchroStruct { // Atomic to indicate tasks to stop processing new chunks. std::atomic<bool> bQuit = false; // Queue for worker to indicate the current chunk that was processed and the number of elements written. // Threadsafe for MPSC: Multiple Producers (async tasks) and Single Consumer (collapsing task). TMpscQueue<TPair<int32, int32>> ChunkProcessedIndexAndNumElementsWrittenQueue; }
524 Объявляет — auto ShouldStop = [&AsyncState, bEnableTimeSlicing]() -> bool { return bEnableTimeSlicing && AsyncState.ShouldStop(); };
530 Если (NumFutures == 0)
533   Вызывает check(ChunksNumber > 0)
536   Тело цикла — do
538     Объявляет — const int32 StartReadIndex = AsyncState.CurrentChunkToCollapse * ChunkSize;
539     Объявляет — const int32 StartWriteIndex = AsyncState.AsyncCurrentWriteIndex;
540     Объявляет — const int32 Count = FMath::Min(ChunkSize, NumIterations - StartReadIndex);
542     Вызывает check(Count > 0)
544     Объявляет — int32 NumElementsWritten;
547     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGAsync::Private::AsyncProcessing::IterationInnerLoop)
549     Записывает в NumElementsWritten значение IterationInnerLoop(StartReadIndex, StartWriteIndex, Count)
552     Обновляет AsyncState.AsyncCurrentWriteIndex операцией += с NumElementsWritten
536   Условие продолжения — (++AsyncState.CurrentChunkToCollapse < ChunksNumber && !ShouldStop())
555 Иначе
559   Объявляет — FSynchroStruct SynchroStruct{};
562   Объявляет — TArray<UE::Tasks::TTask<void>> AsyncTasks;
563   Вызывает AsyncTasks.Reserve(NumFutures)
564   Объявляет — const bool bInitBPContext = AsyncState.bIsCallingBlueprint;
567   Объявляет — auto JobTask = [&IterationInnerLoop, &SynchroStruct, ChunkSize, NumIterations, bInitBPContext](const int32 CurrentChunkToProcess) { const int32 StartReadIndex = CurrentChunkToProcess * ChunkSize; // We write in the same "memory space" with the async task (in preallocated output array) and will be collapsed by the main thread. const int32 StartWriteIndex = StartReadIndex; const int32 Count = FMath::Min(ChunkSize, NumIterations - StartReadIndex); check(Count > 0); int32 NumElementsWritten; if (bInitBPContext) { GInitRunaway(); // Reset counter as threads can run multiple workloads and might not be properly reset. } { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGAsync::Private::AsyncProcessing::InnerLoop); NumElementsWritten = IterationInnerLoop(StartReadIndex, StartWriteIndex, Count); } SynchroStruct.ChunkProcessedIndexAndNumElementsWrittenQueue.Enqueue(CurrentChunkToProcess, NumElementsWritten); };
591   Объявляет — FPCGContext* CurrentContext = FPCGContext::GetContextForThread();
594   Цикл — for (int32 TaskIndex = 0; TaskIndex < NumFutures; ++TaskIndex)
596     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGAsync::Private::AsyncProcessing::StartingTasks)
598     Если (AsyncState.TasksChunksStartEnd[TaskIndex].Get<0>() == AsyncState.TasksChunksStartEnd[TaskIndex].Get<1>())
601       Переходит к следующей итерации — continue;
604     Вызывает AsyncTasks.Emplace(UE::Tasks::Launch(UE_SOURCE_LOCATION, [&JobTask, &SynchroStruct, &StartEnd = AsyncState.TasksChunksStartEnd[TaskIndex], CurrentContext]() -> void { LLM_SCOPE_BYTAG(PCG); FPCGContextScope ContextScope(CurrentContext); // Do at least one run, as we could fall into an infinite loop if we always have to stop before doing anything. // Quit if we have no more work to do or we were told to stop. do { JobTask(StartEnd.Get<0>()++); } while (!SynchroStruct.bQuit && StartEnd.Get<0>() != StartEnd.Get<1>()); }))
619   Объявляет — auto FlushQueue = [&SynchroStruct, &AsyncState]() { TPair<int32, int32> QueueItem; while (SynchroStruct.ChunkProcessedIndexAndNumElementsWrittenQueue.Dequeue(QueueItem)) { AsyncState.ChunkToNumElementsWrittenMap.Add(QueueItem); } };
631   Объявляет — bool bHasRunOnce = false;
632   Цикл с условием — while (true)
635     Если (bHasRunOnce && (ShouldStop() || SynchroStruct.bQuit))
637       Записывает в SynchroStruct.bQuit значение true
640       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGAsync::AsyncProcessing::Wait)
642       Вызывает UE::Tasks::Wait(AsyncTasks)
646       Вызывает FlushQueue()
649       Выходит из ближайшего цикла или switch — break;
652     Записывает в bHasRunOnce значение true
655     Вызывает FlushQueue()
658     Если (AsyncState.TasksChunksStartEnd.Last().Get<0>() != AsyncState.TasksChunksStartEnd.Last().Get<1>())
660       Вызывает JobTask(AsyncState.TasksChunksStartEnd.Last().Get<0>()++)
661       Переходит к следующей итерации — continue;
666     Объявляет — constexpr int32 NumCheckStop = 20;
667     Объявляет — int32 CheckStop = 0;
668     Цикл с условием — while (AsyncState.CurrentChunkToCollapse != ChunksNumber)
670       Если (++CheckStop == NumCheckStop)
672         Записывает в CheckStop значение 0
673         Если (ShouldStop())
675           Записывает в SynchroStruct.bQuit значение true
676           Выходит из ближайшего цикла или switch — break;
682       Объявляет — int32 NumberOfElementsWritten = 0;
683       Если (!AsyncState.ChunkToNumElementsWrittenMap.RemoveAndCopyValue(AsyncState.CurrentChunkToCollapse, NumberOfElementsWritten))
685         Вызывает FlushQueue()
686         Переходит к следующей итерации — continue;
689       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGAsync::AsyncProcessing::CollapsingNewData)
690       Объявляет — const int32 ReadStartIndexForCurrentChunkToCollapse = AsyncState.CurrentChunkToCollapse * ChunkSize;
691       Вызывает check(NumberOfElementsWritten <= ChunkSize)
695       Если (ReadStartIndexForCurrentChunkToCollapse == AsyncState.AsyncCurrentWriteIndex)
697         Обновляет AsyncState.AsyncCurrentWriteIndex операцией += с NumberOfElementsWritten
699       Иначе
702         Вызывает MoveDataRange(ReadStartIndexForCurrentChunkToCollapse, AsyncState.AsyncCurrentWriteIndex, NumberOfElementsWritten)
703         Обновляет AsyncState.AsyncCurrentWriteIndex операцией += с NumberOfElementsWritten
706       Операция — ++AsyncState.CurrentChunkToCollapse
710     Записывает в SynchroStruct.bQuit значение true
714 Объявляет — const bool bIsDone = AsyncState.CurrentChunkToCollapse == ChunksNumber;
716 Вызывает check(bIsDone || bEnableTimeSlicing)
718 Если (bIsDone)
720   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGAsync::Private::AsyncProcessing::Finished)
722   Вызывает Finished(AsyncState.AsyncCurrentWriteIndex)
723   Вызывает AsyncState.Reset()
726 Возвращает bIsDone
```

<a id="sym-568826"></a>

## FPCGAsync::Private::AsyncProcessing::__anon57d71d7d0a02

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 525 · function

```
bool FPCGAsync::Private::AsyncProcessing::__anon57d71d7d0a02()
```

Лямбда AST · строки 525–527

```
524 Захват лямбды — [&AsyncState, bEnableTimeSlicing]
526 Возвращает bEnableTimeSlicing && AsyncState.ShouldStop()
```

<a id="sym-568827"></a>

## FPCGAsync::Private::AsyncProcessing::__anon57d71d7d0b02

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 568 · function

```
FPCGAsync::Private::AsyncProcessing::__anon57d71d7d0b02(const int32 CurrentChunkToProcess)
```

Лямбда AST · строки 568–589

```
567 Захват лямбды — [&IterationInnerLoop, &SynchroStruct, ChunkSize, NumIterations, bInitBPContext]
569 Объявляет — const int32 StartReadIndex = CurrentChunkToProcess * ChunkSize;
571 Объявляет — const int32 StartWriteIndex = StartReadIndex;
572 Объявляет — const int32 Count = FMath::Min(ChunkSize, NumIterations - StartReadIndex);
574 Вызывает check(Count > 0)
575 Объявляет — int32 NumElementsWritten;
577 Если (bInitBPContext)
579   Вызывает GInitRunaway()
583 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGAsync::Private::AsyncProcessing::InnerLoop)
585 Записывает в NumElementsWritten значение IterationInnerLoop(StartReadIndex, StartWriteIndex, Count)
588 Вызывает SynchroStruct.ChunkProcessedIndexAndNumElementsWrittenQueue.Enqueue(CurrentChunkToProcess, NumElementsWritten)
```

<a id="sym-568828"></a>

## FPCGAsync::Private::AsyncProcessing::__anon57d71d7d0c02

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 605 · function

```
void FPCGAsync::Private::AsyncProcessing::__anon57d71d7d0c02()
```

Лямбда AST · строки 605–616

```
604 Захват лямбды — [&JobTask, &SynchroStruct, &StartEnd = AsyncState.TasksChunksStartEnd[TaskIndex], CurrentContext]
606 Вызывает LLM_SCOPE_BYTAG(PCG)
608 Объявляет — FPCGContextScope ContextScope(CurrentContext);
612 Тело цикла — do
614   Вызывает JobTask(StartEnd.Get<0>()++)
612 Условие продолжения — (!SynchroStruct.bQuit && StartEnd.Get<0>() != StartEnd.Get<1>())
```

<a id="sym-568829"></a>

## FPCGAsync::Private::AsyncProcessing::__anon57d71d7d0d02

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsync.cpp, строка 620 · function

```
FPCGAsync::Private::AsyncProcessing::__anon57d71d7d0d02()
```

Лямбда AST · строки 620–626

```
619 Захват лямбды — [&SynchroStruct, &AsyncState]
621 Объявляет — TPair<int32, int32> QueueItem;
622 Цикл с условием — while (SynchroStruct.ChunkProcessedIndexAndNumElementsWrittenQueue.Dequeue(QueueItem))
624   Вызывает AsyncState.ChunkToNumElementsWrittenMap.Add(QueueItem)
```

<a id="sym-568830"></a>

## FPCGAsyncState::ShouldStop

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsyncState.cpp, строка 7 · function

```
bool FPCGAsyncState::ShouldStop() const
```

AST · строки 7–10

```
9 Возвращает FPlatformTime::Seconds() > EndTime
```

<a id="sym-568831"></a>

## FPCGAsyncState::Reset

Plugins/PCG/Source/PCG/Private/Helpers/PCGAsyncState.cpp, строка 12 · function

```
void FPCGAsyncState::Reset()
```

AST · строки 12–21

```
14 Записывает в AsyncCurrentWriteIndex значение 0
15 Вызывает TasksChunksStartEnd.Reset()
16 Записывает в CurrentChunkToCollapse значение 0
17 Вызывает ChunkToNumElementsWrittenMap.Reset()
18 Записывает в InitialNumIterations значение 0
20 Записывает в bStarted значение false
```

<a id="sym-568832"></a>

## UPCGGenerateGraphAsync::GenerateGraphAsync

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 24 · function

```
UPCGGenerateGraphAsync * UPCGGenerateGraphAsync::GenerateGraphAsync(UPCGGraphInterface * InGraph,int32 InSeed)
```

AST · строки 24–34

```
26 Объявляет — UPCGGenerateGraphAsync* AsyncCall = NewObject<UPCGGenerateGraphAsync>();
28 Ветка препроцессора — #if WITH_EDITOR
29   Записывает в AsyncCall->Graph значение InGraph
30   Записывает в AsyncCall->Seed значение InSeed
33 Возвращает AsyncCall
```

<a id="sym-568833"></a>

## UPCGGenerateGraphAsync::Activate

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 36 · function

```
void UPCGGenerateGraphAsync::Activate()
```

AST с фрагментами · строки 36–52

```
38 Ветка препроцессора — #if WITH_EDITOR
39   Объявляет — FPCGGenerateGraphParams GenerateParams;
40   Записывает в GenerateParams.Graph значение Graph
41   Записывает в GenerateParams.Seed значение Seed
42   Вызывает GenerateParams.GenerationCallback.BindUObject(this, &UPCGGenerateGraphAsync::OnGenerationDone)
44   Если (UPCGEngineSubsystem* EngineSubsystem = UPCGEngineSubsystem::Get(); ensure(EngineSubsystem))
46     Вызывает EngineSubsystem->GenerateGraph(GenerateParams)
48   Ветка препроцессора — #else
49     Вызывает UE_LOGF(LogPCG, Error, "GenerateGraphAsync not supported in non editor builds.")
50     Вызывает OnGenerationDone(nullptr, EPCGGenerationStatus::Aborted)
```

<a id="sym-568834"></a>

## UPCGGenerateGraphAsync::OnGenerationDone

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 54 · function

```
void UPCGGenerateGraphAsync::OnGenerationDone(IPCGGraphExecutionSource * InExecutionSource,EPCGGenerationStatus InStatus)
```

AST · строки 54–59

```
56 Вызывает OnCompleted.Broadcast(InStatus)
58 Вызывает SetReadyToDestroy()
```

<a id="sym-568835"></a>

## UPCGBlueprintHelpers::ThrowBlueprintException

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 61 · function

```
void UPCGBlueprintHelpers::ThrowBlueprintException(const FText & ErrorMessage)
```

AST · строки 61–70

```
63 Вызывает PCGLog::LogErrorOnGraph(ErrorMessage)
65 Если (FFrame::GetThreadLocalTopStackFrame() && FFrame::GetThreadLocalTopStackFrame()->Object)
67   Объявляет — const FBlueprintExceptionInfo ExceptionInfo(EBlueprintExceptionType::FatalError, ErrorMessage);
68   Вызывает FBlueprintCoreDelegates::ThrowScriptException(FFrame::GetThreadLocalTopStackFrame()->Object, *FFrame::GetThreadLocalTopStackFrame(), ExceptionInfo)
```

<a id="sym-568836"></a>

## UPCGBlueprintHelpers::ComputeSeedFromPosition

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 72 · function

```
int UPCGBlueprintHelpers::ComputeSeedFromPosition(const FVector & InPosition)
```

Возвращает результат PCGHelpers::ComputeSeedFromPosition с аргументами InPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает PCGHelpers::ComputeSeedFromPosition(InPosition)
```

<a id="sym-568837"></a>

## UPCGBlueprintHelpers::SetSeedFromPosition

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 77 · function

```
void UPCGBlueprintHelpers::SetSeedFromPosition(FPCGPoint & InPoint)
```

AST · строки 77–80

```
79 Записывает в InPoint.Seed значение ComputeSeedFromPosition(InPoint.Transform.GetLocation())
```

<a id="sym-568838"></a>

## UPCGBlueprintHelpers::GetRandomStreamFromPoint

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 82 · function

```
FRandomStream UPCGBlueprintHelpers::GetRandomStreamFromPoint(const FPCGPoint & InPoint,const UPCGSettings * OptionalSettings,const UPCGComponent * OptionalComponent)
```

Возвращает результат PCGHelpers::GetRandomStreamFromSeed с аргументами InPoint.Seed, OptionalSettings, OptionalComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает PCGHelpers::GetRandomStreamFromSeed(InPoint.Seed, OptionalSettings, OptionalComponent)
```

<a id="sym-568839"></a>

## UPCGBlueprintHelpers::GetRandomStreamFromTwoPoints

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 87 · function

```
FRandomStream UPCGBlueprintHelpers::GetRandomStreamFromTwoPoints(const FPCGPoint & InPointA,const FPCGPoint & InPointB,const UPCGSettings * OptionalSettings,const UPCGComponent * OptionalComponent)
```

Возвращает результат PCGHelpers::GetRandomStreamFromTwoSeeds с аргументами InPointA.Seed, InPointB.Seed, OptionalSettings, OptionalComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает PCGHelpers::GetRandomStreamFromTwoSeeds(InPointA.Seed, InPointB.Seed, OptionalSettings, OptionalComponent)
```

<a id="sym-568840"></a>

## UPCGBlueprintHelpers::GetSettings

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 92 · function

```
const UPCGSettings * UPCGBlueprintHelpers::GetSettings(FPCGContext & Context)
```

AST · строки 92–95

```
94 Возвращает Context.GetInputSettings<UPCGSettings>()
```

<a id="sym-568841"></a>

## UPCGBlueprintHelpers::GetSettingsWithContext

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 97 · function

```
const UPCGSettings * UPCGBlueprintHelpers::GetSettingsWithContext(const FPCGBlueprintContextHandle & ContextHandle)
```

AST · строки 97–109

```
99 Если (TSharedPtr<FPCGContextHandle> NativeContextHandle = ContextHandle.Handle.Pin())
101   Если (FPCGContext* Context = NativeContextHandle->GetContext())
103     Возвращает GetSettings(*Context)
107 Вызывает UE_LOGF(LogPCG, Error, "UPCGBlueprintHelpers::GetSettingsWithContext : Invalid context handle")
108 Возвращает nullptr
```

<a id="sym-568842"></a>

## UPCGBlueprintHelpers::GetActorData

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 111 · function

```
UPCGData * UPCGBlueprintHelpers::GetActorData(FPCGContext & Context)
```

AST · строки 111–115

```
113 Объявляет — UPCGComponent* PCGComponent = GetComponent(Context);
114 Возвращает PCGComponent ? PCGComponent->GetActorPCGData() : nullptr
```

<a id="sym-568843"></a>

## UPCGBlueprintHelpers::GetActorDataWithContext

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 117 · function

```
UPCGData * UPCGBlueprintHelpers::GetActorDataWithContext(const FPCGBlueprintContextHandle & ContextHandle)
```

AST · строки 117–129

```
119 Если (TSharedPtr<FPCGContextHandle> NativeContextHandle = ContextHandle.Handle.Pin())
121   Если (FPCGContext* Context = NativeContextHandle->GetContext())
123     Возвращает GetActorData(*Context)
127 Вызывает UE_LOGF(LogPCG, Error, "UPCGBlueprintHelpers::GetActorDataWithContext : Invalid context handle")
128 Возвращает nullptr
```

<a id="sym-568844"></a>

## UPCGBlueprintHelpers::GetInputData

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 131 · function

```
UPCGData * UPCGBlueprintHelpers::GetInputData(FPCGContext & Context)
```

AST · строки 131–135

```
133 Объявляет — UPCGComponent* PCGComponent = GetComponent(Context);
134 Возвращает PCGComponent ? PCGComponent->GetInputPCGData() : nullptr
```

<a id="sym-568845"></a>

## UPCGBlueprintHelpers::GetInputDataWithContext

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 137 · function

```
UPCGData * UPCGBlueprintHelpers::GetInputDataWithContext(const FPCGBlueprintContextHandle & ContextHandle)
```

AST · строки 137–149

```
139 Если (TSharedPtr<FPCGContextHandle> NativeContextHandle = ContextHandle.Handle.Pin())
141   Если (FPCGContext* Context = NativeContextHandle->GetContext())
143     Возвращает GetInputData(*Context)
147 Вызывает UE_LOGF(LogPCG, Error, "UPCGBlueprintHelpers::GetInputDataWithContext : Invalid context handle")
148 Возвращает nullptr
```

<a id="sym-568846"></a>

## UPCGBlueprintHelpers::GetComponent

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 151 · function

```
UPCGComponent * UPCGBlueprintHelpers::GetComponent(FPCGContext & Context)
```

AST · строки 151–154

```
153 Возвращает Cast<UPCGComponent>(Context.ExecutionSource.Get())
```

<a id="sym-568847"></a>

## UPCGBlueprintHelpers::GetComponentWithContext

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 156 · function

```
UPCGComponent * UPCGBlueprintHelpers::GetComponentWithContext(const FPCGBlueprintContextHandle & ContextHandle)
```

AST · строки 156–168

```
158 Если (TSharedPtr<FPCGContextHandle> NativeContextHandle = ContextHandle.Handle.Pin())
160   Если (FPCGContext* Context = NativeContextHandle->GetContext())
162     Возвращает GetComponent(*Context)
166 Вызывает UE_LOGF(LogPCG, Error, "UPCGBlueprintHelpers::GetComponentWithContext : Invalid context handle")
167 Возвращает nullptr
```

<a id="sym-568848"></a>

## UPCGBlueprintHelpers::GetOriginalComponent

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 170 · function

```
UPCGComponent * UPCGBlueprintHelpers::GetOriginalComponent(FPCGContext & Context)
```

AST · строки 170–184

```
172 Объявляет — UPCGComponent* SourceComponent = Cast<UPCGComponent>(Context.ExecutionSource.Get());
173 Объявляет — APCGPartitionActor* PartitionActor = SourceComponent ? Cast<APCGPartitionActor>(SourceComponent->GetOwner()) : nullptr;
174 Объявляет — UPCGComponent* OriginalComponent = PartitionActor ? PartitionActor->GetOriginalComponent(SourceComponent) : nullptr;
176 Если (OriginalComponent)
178   Возвращает OriginalComponent
180 Иначе
182   Возвращает SourceComponent
```

<a id="sym-568849"></a>

## UPCGBlueprintHelpers::GetOriginalComponentWithContext

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 186 · function

```
UPCGComponent * UPCGBlueprintHelpers::GetOriginalComponentWithContext(const FPCGBlueprintContextHandle & ContextHandle)
```

AST · строки 186–198

```
188 Если (TSharedPtr<FPCGContextHandle> NativeContextHandle = ContextHandle.Handle.Pin())
190   Если (FPCGContext* Context = NativeContextHandle->GetContext())
192     Возвращает GetOriginalComponent(*Context)
196 Вызывает UE_LOGF(LogPCG, Error, "UPCGBlueprintHelpers::GetOriginalComponentWithContext : Invalid context handle")
197 Возвращает nullptr
```

<a id="sym-568850"></a>

## UPCGBlueprintHelpers::GetTargetActor

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 200 · function

```
AActor * UPCGBlueprintHelpers::GetTargetActor(FPCGContext & Context,UPCGSpatialData * SpatialData)
```

Возвращает результат Context.GetTargetActor с аргументами SpatialData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает Context.GetTargetActor(SpatialData)
```

<a id="sym-568851"></a>

## UPCGBlueprintHelpers::GetTargetActorWithContext

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 205 · function

```
AActor * UPCGBlueprintHelpers::GetTargetActorWithContext(const FPCGBlueprintContextHandle & ContextHandle,UPCGSpatialData * SpatialData)
```

AST · строки 205–217

```
207 Если (TSharedPtr<FPCGContextHandle> NativeContextHandle = ContextHandle.Handle.Pin())
209   Если (FPCGContext* Context = NativeContextHandle->GetContext())
211     Возвращает GetTargetActor(*Context, SpatialData)
215 Вызывает UE_LOGF(LogPCG, Error, "UPCGBlueprintHelpers::GetTargetActorWithContext : Invalid context handle")
216 Возвращает nullptr
```

<a id="sym-568852"></a>

## UPCGBlueprintHelpers::SetExtents

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 219 · function

```
void UPCGBlueprintHelpers::SetExtents(FPCGPoint & InPoint,const FVector & InExtents)
```

Передаёт управление InPoint.SetExtents с аргументами InExtents. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает InPoint.SetExtents(InExtents)
```

<a id="sym-568853"></a>

## UPCGBlueprintHelpers::GetExtents

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 224 · function

```
FVector UPCGBlueprintHelpers::GetExtents(const FPCGPoint & InPoint)
```

Возвращает результат InPoint.GetExtents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает InPoint.GetExtents()
```

<a id="sym-568854"></a>

## UPCGBlueprintHelpers::SetLocalCenter

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 229 · function

```
void UPCGBlueprintHelpers::SetLocalCenter(FPCGPoint & InPoint,const FVector & InLocalCenter)
```

Передаёт управление InPoint.SetLocalCenter с аргументами InLocalCenter. Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает InPoint.SetLocalCenter(InLocalCenter)
```

<a id="sym-568855"></a>

## UPCGBlueprintHelpers::GetLocalCenter

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 234 · function

```
FVector UPCGBlueprintHelpers::GetLocalCenter(const FPCGPoint & InPoint)
```

Возвращает результат InPoint.GetLocalCenter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает InPoint.GetLocalCenter()
```

<a id="sym-568856"></a>

## UPCGBlueprintHelpers::GetTransformedBounds

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 239 · function

```
FBox UPCGBlueprintHelpers::GetTransformedBounds(const FPCGPoint & InPoint)
```

AST · строки 239–242

```
241 Возвращает FBox(InPoint.BoundsMin, InPoint.BoundsMax).TransformBy(InPoint.Transform)
```

<a id="sym-568857"></a>

## UPCGBlueprintHelpers::GetActorBoundsPCG

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 244 · function

```
FBox UPCGBlueprintHelpers::GetActorBoundsPCG(AActor * InActor,bool bIgnorePCGCreatedComponents)
```

Возвращает результат PCGHelpers::GetActorBounds с аргументами InActor, bIgnorePCGCreatedComponents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает PCGHelpers::GetActorBounds(InActor, bIgnorePCGCreatedComponents)
```

<a id="sym-568858"></a>

## UPCGBlueprintHelpers::GetActorLocalBoundsPCG

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 249 · function

```
FBox UPCGBlueprintHelpers::GetActorLocalBoundsPCG(AActor * InActor,bool bIgnorePCGCreatedComponents)
```

Возвращает результат PCGHelpers::GetActorLocalBounds с аргументами InActor, bIgnorePCGCreatedComponents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает PCGHelpers::GetActorLocalBounds(InActor, bIgnorePCGCreatedComponents)
```

<a id="sym-568859"></a>

## UPCGBlueprintHelpers::CreatePCGDataFromActor

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 254 · function

```
UPCGData * UPCGBlueprintHelpers::CreatePCGDataFromActor(AActor * InActor,bool bParseActor)
```

Возвращает результат UPCGComponent::CreateActorPCGData с аргументами InActor, nullptr, bParseActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает UPCGComponent::CreateActorPCGData(InActor, nullptr, bParseActor)
```

<a id="sym-568860"></a>

## UPCGBlueprintHelpers::GetInterpolatedPCGLandscapeLayerWeights

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 259 · function

```
TArray<FPCGLandscapeLayerWeight> UPCGBlueprintHelpers::GetInterpolatedPCGLandscapeLayerWeights(UObject * WorldContextObject,const FVector & Location)
```

AST · строки 259–336

```
261 Объявляет — UWorld* World = WorldContextObject ? WorldContextObject->GetWorld() : nullptr;
262 Если (!World)
264   Возвращает {}
267 Объявляет — UPCGSubsystem* PCGSubSystem = UPCGSubsystem::GetInstance(World);
268 Если (!PCGSubSystem)
270   Возвращает {}
273 Объявляет — UPCGLandscapeCache* LandscapeCache = PCGSubSystem->GetLandscapeCache();
274 Если (!LandscapeCache)
276   Возвращает {}
279 Объявляет — FBox Bounds(&Location, 1);
280 Объявляет — TArray<TWeakObjectPtr<ALandscapeProxy>> Landscapes = PCGHelpers::GetLandscapeProxies(World, Bounds);
282 Если (Landscapes.IsEmpty())
284   Возвращает {}
287 Объявляет — FString FailureReason;
289 Перебор — for (TWeakObjectPtr<ALandscapeProxy> LandscapePtr : Landscapes)
291   Объявляет — ALandscapeProxy* Landscape = LandscapePtr.Get();
292   Если (!Landscape)
294     Переходит к следующей итерации — continue;
297   Объявляет — ULandscapeInfo* LandscapeInfo = Landscape->GetLandscapeInfo();
298   Если (!LandscapeInfo)
300     Записывает в FailureReason значение TEXT("Unable to get landscape layer weights because the landscape info is not available (landscape not registered yet?")
301     Переходит к следующей итерации — continue;
304   Объявляет — const FVector LocalPoint = Landscape->LandscapeActorToWorld().InverseTransformPosition(Location);
305   Объявляет — const FIntPoint ComponentMapKey(FMath::FloorToInt(LocalPoint.X / LandscapeInfo->ComponentSizeQuads), FMath::FloorToInt(LocalPoint.Y / LandscapeInfo->ComponentSizeQuads));
307   Объявляет — TSharedPtr<const FPCGLandscapeCacheEntry> CacheEntry = LandscapeCache->GetCacheEntry(LandscapeInfo, ComponentMapKey, Landscape);
309   Если (!CacheEntry)
311     Записывает в FailureReason значение TEXT("Unable to get landscape layer weights because the cache entry is not available.")
312     Переходит к следующей итерации — continue;
315   Объявляет — const FVector2D ComponentLocalPoint(LocalPoint.X - ComponentMapKey.X * LandscapeInfo->ComponentSizeQuads, LocalPoint.Y - ComponentMapKey.Y * LandscapeInfo->ComponentSizeQuads);
317   Объявляет — TArray<FPCGLandscapeLayerWeight> Result;
318   Вызывает CacheEntry->GetInterpolatedLayerWeights(ComponentLocalPoint, Result)
321   Вызывает CacheEntry.Reset()
323   Вызывает Result.Sort([](const FPCGLandscapeLayerWeight& Lhs, const FPCGLandscapeLayerWeight& Rhs) { return Lhs.Weight > Rhs.Weight; })
327   Возвращает Result
330 Если (!FailureReason.IsEmpty())
332   Вызывает UE_LOGF(LogPCG, Warning, "[%ls] %ls", *WorldContextObject->GetName(), *FailureReason)
335 Возвращает {}
```

<a id="sym-568861"></a>

## UPCGBlueprintHelpers::GetInterpolatedPCGLandscapeLayerWeights::__anon82b657c70102

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 323 · function

```
UPCGBlueprintHelpers::GetInterpolatedPCGLandscapeLayerWeights::__anon82b657c70102(const FPCGLandscapeLayerWeight& Lhs, const FPCGLandscapeLayerWeight& Rhs)
```

Лямбда AST · строки 323–325

```
323 Захват лямбды — []
324 Возвращает Lhs.Weight > Rhs.Weight
```

<a id="sym-568862"></a>

## UPCGBlueprintHelpers::GetTaskId

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 338 · function

```
int64 UPCGBlueprintHelpers::GetTaskId(FPCGContext & Context)
```

AST · строки 338–341

```
340 Возвращает static_cast<int64>(Context.TaskId)
```

<a id="sym-568863"></a>

## UPCGBlueprintHelpers::GetTaskIdWithContext

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 343 · function

```
int64 UPCGBlueprintHelpers::GetTaskIdWithContext(const FPCGBlueprintContextHandle & ContextHandle)
```

AST · строки 343–355

```
345 Если (TSharedPtr<FPCGContextHandle> NativeContextHandle = ContextHandle.Handle.Pin())
347   Если (FPCGContext* Context = NativeContextHandle->GetContext())
349     Возвращает GetTaskId(*Context)
353 Вызывает UE_LOGF(LogPCG, Error, "UPCGBlueprintHelpers::GetTaskIdWithContext : Invalid context handle")
354 Возвращает InvalidPCGTaskId
```

<a id="sym-568864"></a>

## UPCGBlueprintHelpers::FlushPCGCache

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 357 · function

```
bool UPCGBlueprintHelpers::FlushPCGCache()
```

AST · строки 357–368

```
359 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
361   Вызывает PCGSubsystem->FlushCache()
362   Возвращает true
364 Иначе
366   Возвращает false
```

<a id="sym-568865"></a>

## UPCGBlueprintHelpers::RefreshPCGRuntimeComponent

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 370 · function

```
void UPCGBlueprintHelpers::RefreshPCGRuntimeComponent(UPCGComponent * InComponent,const bool bFlushCache)
```

AST · строки 370–381

```
372 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
374   Если (bFlushCache)
376     Вызывает PCGSubsystem->FlushCache()
379   Вызывает PCGSubsystem->RefreshRuntimeGenExecutionSource(InComponent, EPCGChangeType::GenerationGrid)
```

<a id="sym-568866"></a>

## UPCGBlueprintHelpers::DuplicateData

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 383 · function

```
UPCGData * UPCGBlueprintHelpers::DuplicateData(const UPCGData * InData,FPCGContext & Context,bool bInitializeMetadata)
```

AST · строки 383–386

```
385 Возвращает InData ? InData->DuplicateData(&Context, bInitializeMetadata) : nullptr
```

<a id="sym-568867"></a>

## UPCGBlueprintHelpers::DuplicateDataWithContext

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 388 · function

```
UPCGData * UPCGBlueprintHelpers::DuplicateDataWithContext(const UPCGData * InData,const FPCGBlueprintContextHandle & ContextHandle,bool bInitializeMetadata)
```

AST · строки 388–400

```
390 Если (TSharedPtr<FPCGContextHandle> NativeContextHandle = ContextHandle.Handle.Pin())
392   Если (FPCGContext* Context = NativeContextHandle->GetContext())
394     Возвращает DuplicateData(InData, *Context, bInitializeMetadata)
398 Вызывает UE_LOGF(LogPCG, Error, "UPCGBlueprintHelpers::DuplicateDataWithContext : Invalid context handle")
399 Возвращает nullptr
```

<a id="sym-568868"></a>

## DEFINE_FUNCTION

Plugins/PCG/Source/PCG/Private/Helpers/PCGBlueprintHelpers.cpp, строка 402 · function

```
DEFINE_FUNCTION(UPCGBlueprintHelpers::execExtractStructureAsAttributeSet)
```

AST · строки 402–447

```
404 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
405 Объявляет — void* StructPtr = Stack.MostRecentPropertyAddress;
406 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
408 Вызывает P_GET_PROPERTY(FNameProperty, PropertyPath)
409 Вызывает P_GET_PROPERTY(FNameProperty, OutputAttributeName)
410 Вызывает P_GET_PROPERTY(FBoolProperty, bExtract)
411 Вызывает P_GET_PROPERTY(FBoolProperty, bStrictlySanitizeNames)
413 Операция — P_FINISH
415 Операция — P_NATIVE_BEGIN
417 Объявляет — UPCGParamData* Result = nullptr;
419 Объявляет — const bool bHasValidStructProp = StructProp && StructProp->Struct && StructPtr;
421 Объявляет — FPCGAttributePropertySelector InputSelector = FPCGAttributePropertySelector::CreateSelectorFromString<FPCGAttributePropertySelector>(PropertyPath.ToString());
423 Если (bHasValidStructProp)
425   Объявляет — PCGPropertyHelpers::FExtractorParameters Params(StructPtr, StructProp->Struct, InputSelector, OutputAttributeName, /*bInPropertyNeedsToBeVisible=*/true);
426   Если (bExtract)
428     Записывает в Params.StructExtractorBehavior значение EPCGStructExtractorBehavior::Extract
429     Записывает в Params.ObjectExtractorBehavior значение EPCGObjectExtractorBehavior::Extract
432   Записывает в Params.bStrictSanitizeOutputAttributeNames значение bStrictlySanitizeNames
433   Записывает в Result значение PCGPropertyHelpers::ExtractPropertyAsAttributeSet(Params)
434   Если (!Result)
436     Вызывает ThrowBlueprintException(NSLOCTEXT("PCGPropertyHelpers", "FailedToExtract", "Failed to extract the struct as a ParamData. Check the log for more information."))
439 Иначе
441   Вызывает ThrowBlueprintException(NSLOCTEXT("PCGPropertyHelpers", "InvalidStruct", "Parameter passed into \"Structure To Convert\" is not a Structure."))
444 Записывает в *static_cast<UPCGParamData**>(RESULT_PARAM) значение Result
446 Операция — P_NATIVE_END
```

<a id="sym-568869"></a>

## PCGConversion::Helpers::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 19 · function

```
FText PCGConversion::Helpers::GetDefaultNodeTitle(TSubclassOf<UPCGSettings> Class)
```

AST · строки 19–27

```
21 Если (IsValid(Class))
23   Возвращает CastChecked<UPCGSettings>(Class->GetDefaultObject(false))->GetDefaultNodeTitle()
26 Возвращает {}
```

<a id="sym-568870"></a>

## PCGConversion::Node::Helpers::RewireSingleEdge

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 33 · function

```
bool PCGConversion::Node::Helpers::RewireSingleEdge(UPCGEdge * Edge,UPCGPin * OldPin,UPCGPin * NewPin)
```

AST · строки 33–46

```
35 Если (!Edge || !OldPin || !NewPin || OldPin == NewPin)
37   Возвращает false
40 Объявляет — UPCGPin* OtherPin = Edge->InputPin == OldPin ? Edge->OutputPin : Edge->InputPin;
41 Вызывает check(OtherPin)
42 Вызывает OtherPin->BreakEdgeTo(OldPin)
43 Вызывает OtherPin->AddEdgeTo(NewPin)
45 Возвращает true
```

<a id="sym-568871"></a>

## PCGConversion::Node::Helpers::RewireAllEdges

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 48 · function

```
bool PCGConversion::Node::Helpers::RewireAllEdges(UPCGPin * OldPin,UPCGPin * NewPin)
```

AST · строки 48–61

```
50 Если (!OldPin || !NewPin || OldPin == NewPin)
52   Возвращает false
55 Цикл с условием — while (!OldPin->Edges.IsEmpty())
57   Вызывает RewireSingleEdge(OldPin->Edges[0], OldPin, NewPin)
60 Возвращает true
```

<a id="sym-568872"></a>

## FPCGConverterBase::FPCGConverterBase

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 65 · function

```
FPCGConverterBase::FPCGConverterBase(UPCGGraph * InOutGraph)
```

AST · строки 65–78

```
66 Инициализирует — : SourceGraph(InOutGraph)
68 Если (SourceGraph)
71   Обновляет CurrentStatus операцией |= с EPCGConversionStatus::InitializedGraph
73   Ветка препроцессора — #if WITH_EDITOR
74     Вызывает SourceGraph->DisableNotificationsForEditor()
75     Вызывает SourceGraph->Modify(/*bAlwaysMarkDirty=*/false)
```

<a id="sym-568873"></a>

## FPCGConverterBase::~FPCGConverterBase

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 80 · function

```
FPCGConverterBase::~FPCGConverterBase()
```

AST · строки 80–90

```
83 Ветка препроцессора — #if WITH_EDITOR
84   Если (bGraphIsDirty)
86     Вызывает SourceGraph->MarkPackageDirty()
88   Вызывает SourceGraph->EnableNotificationsForEditor()
```

<a id="sym-568874"></a>

## FPCGConverterBase::PrepareData

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 92 · function

```
void FPCGConverterBase::PrepareData()
```

AST · строки 92–101

```
94 Объявляет — bool bMarkGraphAsDirty = false;
95 Если (ExecutePrepareData(bMarkGraphAsDirty))
97   Обновляет bGraphIsDirty операцией |= с bMarkGraphAsDirty
99   Обновляет CurrentStatus операцией |= с EPCGConversionStatus::DataPrepared
```

<a id="sym-568875"></a>

## FPCGConverterBase::ApplyStructural

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 103 · function

```
void FPCGConverterBase::ApplyStructural()
```

AST · строки 103–111

```
105 Объявляет — bool bMarkGraphAsDirty = false;
106 Если (ExecuteApplyStructural(bMarkGraphAsDirty))
108   Обновляет bGraphIsDirty операцией |= с bMarkGraphAsDirty
109   Обновляет CurrentStatus операцией |= с EPCGConversionStatus::StructuralChangesApplied
```

<a id="sym-568876"></a>

## FPCGSingleNodeConverter::FPCGSingleNodeConverter

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 113 · function

```
FPCGSingleNodeConverter::FPCGSingleNodeConverter(UPCGNode * InNode,TSubclassOf<UPCGSettings> InTargetSettingsClass)
```

AST · строки 113–122

```
114 Инициализирует — : FPCGConverterBase(InNode ? InNode->GetGraph() : nullptr) , SourceNode(InNode) , TargetSettingsClass(InTargetSettingsClass)
118 Если (SourceNode && SourceNode->GetSettings())
120   Вызывает SetSourceInitialized()
```

<a id="sym-568877"></a>

## FPCGSingleNodeConverter::~FPCGSingleNodeConverter

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 124 · function

```
FPCGSingleNodeConverter::~FPCGSingleNodeConverter()
```

AST · строки 124–136

```
127 Если (!AreStructuralChangesApplied())
129   Если (SourceGraph && GeneratedNode)
131     Вызывает SourceGraph->RemoveNode(GeneratedNode)
134   Записывает в bGraphIsDirty значение false
```

<a id="sym-568878"></a>

## FPCGSingleNodeConverter::ExecutePrepareData

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 138 · function

```
bool FPCGSingleNodeConverter::ExecutePrepareData(bool & bOutMarkGraphAsDirty)
```

AST · строки 138–161

```
140 Если (ensure(IsValid()))
142   Записывает в GeneratedNode значение SourceGraph->AddNodeOfType(TargetSettingsClass, GeneratedSettings)
144   Если (GeneratedNode && GeneratedSettings)
146     Записывает в bOutMarkGraphAsDirty значение true
147     Если (SourceNode->HasAuthoredTitle())
149       Записывает в GeneratedNode->NodeTitle значение SourceNode->NodeTitle
151     Ветка препроцессора — #if WITH_EDITOR
152       Вызывает SourceNode->TransferEditorProperties(GeneratedNode)
154     Записывает в GeneratedSettings->bEnabled значение SourceNode->GetSettings()->bEnabled
156     Возвращает true
160 Возвращает false
```

<a id="sym-568879"></a>

## FPCGSingleNodeConverter::ExecuteApplyStructural

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 163 · function

```
bool FPCGSingleNodeConverter::ExecuteApplyStructural(bool & bOutMarkGraphAsDirty)
```

AST · строки 163–190

```
165 Если (!ensure(IsValid()))
167   Возвращает false
170 Объявляет — bool bResult = true;
173 Объявляет — const TArray<TObjectPtr<UPCGPin>>& SourceInputPins = SourceNode->GetInputPins();
174 Объявляет — const TArray<TObjectPtr<UPCGPin>>& GeneratedInputPins = GeneratedNode->GetInputPins();
175 Цикл — for (int32 InputIndex = 0; InputIndex < GeneratedInputPins.Num() && InputIndex < SourceInputPins.Num(); ++InputIndex)
177   Обновляет bResult операцией &= с PCGConversion::Node::Helpers::RewireAllEdges(SourceInputPins[InputIndex], GeneratedInputPins[InputIndex])
180 Объявляет — const TArray<TObjectPtr<UPCGPin>>& SourceOutputPins = SourceNode->GetOutputPins();
181 Объявляет — const TArray<TObjectPtr<UPCGPin>>& GeneratedOutputPins = GeneratedNode->GetOutputPins();
182 Цикл — for (int32 OutputIndex = 0; OutputIndex < GeneratedOutputPins.Num() && OutputIndex < SourceOutputPins.Num(); ++OutputIndex)
184   Обновляет bResult операцией &= с PCGConversion::Node::Helpers::RewireAllEdges(SourceOutputPins[OutputIndex], GeneratedOutputPins[OutputIndex])
187 Вызывает SourceGraph->RemoveNode(SourceNode)
189 Возвращает bResult
```

<a id="sym-568880"></a>

## FPCGSingleNodeConverter::Finalize

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 192 · function

```
void FPCGSingleNodeConverter::Finalize()
```

AST · строки 192–198

```
194 Если (ensure(IsValid()))
196   Вызывает GeneratedNode->UpdateAfterSettingsChangeDuringCreation()
```

<a id="sym-568881"></a>

## FPCGRerouteDeclarationConverter::FPCGRerouteDeclarationConverter

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 200 · function

```
FPCGRerouteDeclarationConverter::FPCGRerouteDeclarationConverter(UPCGNode * InNode,FName InNodeTitle)
```

AST · строки 200–203

```
201 Инициализирует — : FPCGSingleNodeConverter(InNode, UPCGRerouteSettings::StaticClass()) , RerouteNodeTitle(InNodeTitle)
203 Пустое тело функции.
```

<a id="sym-568882"></a>

## FPCGRerouteDeclarationConverter::ExecutePrepareData

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 205 · function

```
bool FPCGRerouteDeclarationConverter::ExecutePrepareData(bool & bOutMarkGraphAsDirty)
```

AST · строки 205–214

```
207 Если (FPCGSingleNodeConverter::ExecutePrepareData(bOutMarkGraphAsDirty))
209   Записывает в GeneratedNode->NodeTitle значение RerouteNodeTitle
210   Возвращает true
213 Возвращает false
```

<a id="sym-568883"></a>

## FPCGRerouteDeclarationConverter::ExecuteApplyStructural

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 216 · function

```
bool FPCGRerouteDeclarationConverter::ExecuteApplyStructural(bool & bOutMarkGraphAsDirty)
```

AST · строки 216–256

```
218 Если (!ensure(IsValid()))
220   Возвращает false
223 Объявляет — bool bResult = true;
224 Объявляет — const TArray<TObjectPtr<UPCGPin>>& SourceInputPins = SourceNode->GetInputPins();
225 Объявляет — const TArray<TObjectPtr<UPCGPin>>& GeneratedInputPins = GeneratedNode->GetInputPins();
226 Вызывает check(SourceInputPins.Num() == 1 && GeneratedInputPins.Num() == 1)
227 Обновляет bResult операцией &= с PCGConversion::Node::Helpers::RewireAllEdges(SourceInputPins[0], GeneratedInputPins[0])
229 Объявляет — const TArray<TObjectPtr<UPCGPin>>& GeneratedOutputPins = GeneratedNode->GetOutputPins();
230 Вызывает checkf(GeneratedOutputPins.Num() == 1, TEXT("%s"), TEXT("This class currently only supports converting reroute nodes."))
231 Если (UPCGNamedRerouteDeclarationSettings* SourceSettings = Cast<UPCGNamedRerouteDeclarationSettings>(SourceNode->GetSettings()))
233   Объявляет — const TArray<TObjectPtr<UPCGPin>>& SourceOutputPins = SourceNode->GetOutputPins();
234   Вызывает checkf(SourceOutputPins.Num() == 2, TEXT("%s"), TEXT("This class currently only supports converting reroute nodes."))
235   Обновляет bResult операцией &= с PCGConversion::Node::Helpers::RewireAllEdges(SourceOutputPins[0], GeneratedOutputPins[0])
237   Объявляет — const TArray<UPCGNode*> AllNodes = SourceGraph->GetNodes();
238   Перебор — for (UPCGNode* UsageNode : AllNodes)
240     Если (UsageNode)
242       Объявляет — const UPCGNamedRerouteUsageSettings* Settings = Cast<UPCGNamedRerouteUsageSettings>(UsageNode->GetSettings());
243       Если (Settings && Settings->Declaration == SourceSettings)
245         Вызывает check(UsageNode->GetOutputPins().Num() == 1)
246         Обновляет bResult операцией &= с PCGConversion::Node::Helpers::RewireAllEdges(UsageNode->GetOutputPins()[0], GeneratedOutputPins[0])
247         Вызывает SourceGraph->RemoveNode(UsageNode)
253 Вызывает SourceGraph->RemoveNode(SourceNode)
255 Возвращает bResult
```

<a id="sym-568884"></a>

## FPCGReroutePairNodeConverter::FPCGReroutePairNodeConverter

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 258 · function

```
FPCGReroutePairNodeConverter::FPCGReroutePairNodeConverter(UPCGNode * InRerouteNode,FName InNodeTitle)
```

AST · строки 258–267

```
259 Инициализирует — : FPCGConverterBase(InRerouteNode ? InRerouteNode->GetGraph() : nullptr) , SourceNode(InRerouteNode) , RerouteNodeTitle(InNodeTitle)
263 Если (SourceNode && SourceNode->GetSettings() && SourceNode->GetSettings()->IsA<UPCGRerouteSettings>())
265   Вызывает SetSourceInitialized()
```

<a id="sym-568885"></a>

## FPCGReroutePairNodeConverter::Finalize

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 269 · function

```
void FPCGReroutePairNodeConverter::Finalize()
```

AST · строки 269–285

```
271 Если (ensure(IsValid()))
273   Вызывает GeneratedDeclarationNode->UpdateAfterSettingsChangeDuringCreation()
275   Объявляет — TArray<UPCGNode*, TInlineAllocator<16>> UsageNodes;
276   Перебор — for (auto [DownstreamNode, UsageNode] : DownstreamToUsageNodeMapping)
278     Если (!UsageNodes.Contains(UsageNode))
280       Вызывает UsageNode->UpdateAfterSettingsChangeDuringCreation()
281       Вызывает UsageNodes.Add(UsageNode)
```

<a id="sym-568886"></a>

## FPCGReroutePairNodeConverter::IsValid

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 287 · function

```
bool FPCGReroutePairNodeConverter::IsValid()
```

AST · строки 287–303

```
289 Объявляет — bool bIsValid = SourceGraph != nullptr;
290 Если (!IsDataPrepared())
292   Возвращает bIsValid
295 Обновляет bIsValid операцией &= с GeneratedDeclarationNode != nullptr
297 Перебор — for (auto [DownstreamNode, UsageNode] : DownstreamToUsageNodeMapping)
299   Обновляет bIsValid операцией &= с (DownstreamNode != nullptr) && (UsageNode != nullptr)
302 Возвращает bIsValid
```

<a id="sym-568887"></a>

## FPCGReroutePairNodeConverter::ExecutePrepareData

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 305 · function

```
bool FPCGReroutePairNodeConverter::ExecutePrepareData(bool & bOutMarkGraphAsDirty)
```

AST · строки 305–359

```
307 Если (ensure(IsValid()))
309   Записывает в bOutMarkGraphAsDirty значение true
310   Записывает в GeneratedDeclarationNode значение SourceGraph->AddNodeOfType(UPCGNamedRerouteDeclarationSettings::StaticClass(), GeneratedDeclarationSettings)
311   Вызывает DownstreamToUsageNodeMapping.Empty()
313   Объявляет — const TArray<TObjectPtr<UPCGPin>>& SourceOutputPins = SourceNode->GetOutputPins();
314   Вызывает checkf(SourceOutputPins.Num() == 1, TEXT("%s"), TEXT("This class currently only supports converting reroute nodes."))
316   Объявляет — auto TransferProperties = [this](UPCGNode* Node, UPCGSettings* Settings) { if (Node && Settings) { #if WITH_EDITOR SourceNode->TransferEditorProperties(GeneratedDeclarationNode); #endif // WITH_EDITOR GeneratedDeclarationNode->NodeTitle = RerouteNodeTitle; GeneratedDeclarationSettings->bEnabled = SourceNode->GetSettings()->bEnabled; return true; } return false; };
332   Объявляет — bool bSuccess = TransferProperties(GeneratedDeclarationNode, GeneratedDeclarationSettings);
334   Перебор — for (const UPCGEdge* Edge : SourceOutputPins[0]->Edges)
336     Объявляет — const UPCGNode* DownstreamNode = Edge->OutputPin->Node;
337     Вызывает check(DownstreamNode)
338     Если (!DownstreamToUsageNodeMapping.Contains(DownstreamNode))
340       Объявляет — UPCGNode* UsageNode = SourceGraph->AddNodeOfType(UPCGNamedRerouteUsageSettings::StaticClass(), GeneratedUsageSettings.Emplace_GetRef());
341       Вызывает DownstreamToUsageNodeMapping.Add(DownstreamNode, UsageNode)
342       Обновляет bSuccess операцией &= с TransferProperties(UsageNode, GeneratedUsageSettings.Last())
343       Записывает в UsageNode->NodeTitle значение RerouteNodeTitle
344       Ветка препроцессора — #if WITH_EDITOR
347         Вызывает UsageNode->SetNodePosition(DownstreamNode->PositionX - 200, DownstreamNode->PositionY)
349       Объявляет — UPCGPin* DeclarationInvisiblePin = GeneratedDeclarationNode->GetOutputPin(PCGNamedRerouteConstants::InvisiblePinLabel);
350       Объявляет — UPCGPin* UsageInvisiblePin = UsageNode->GetInputPin(PCGPinConstants::DefaultInputLabel);
351       Вызывает DeclarationInvisiblePin->AddEdgeTo(UsageInvisiblePin)
355   Возвращает bSuccess
358 Возвращает false
```

<a id="sym-568888"></a>

## FPCGReroutePairNodeConverter::ExecutePrepareData::__anon90d01f450102

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 317 · function

```
FPCGReroutePairNodeConverter::ExecutePrepareData::__anon90d01f450102(UPCGNode* Node, UPCGSettings* Settings)
```

Лямбда AST · строки 317–330

```
316 Захват лямбды — [this]
318 Если (Node && Settings)
320   Ветка препроцессора — #if WITH_EDITOR
321     Вызывает SourceNode->TransferEditorProperties(GeneratedDeclarationNode)
323   Записывает в GeneratedDeclarationNode->NodeTitle значение RerouteNodeTitle
324   Записывает в GeneratedDeclarationSettings->bEnabled значение SourceNode->GetSettings()->bEnabled
326   Возвращает true
329 Возвращает false
```

<a id="sym-568889"></a>

## FPCGReroutePairNodeConverter::ExecuteApplyStructural

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.cpp, строка 361 · function

```
bool FPCGReroutePairNodeConverter::ExecuteApplyStructural(bool & bOutMarkGraphAsDirty)
```

AST с фрагментами · строки 361–397

```
363 Если (!ensure(IsValid()))
365   Возвращает false
368 Объявляет — bool bResult = true;
369 Объявляет — const TArray<TObjectPtr<UPCGPin>>& SourceInputPins = SourceNode->GetInputPins();
370 Объявляет — const TArray<TObjectPtr<UPCGPin>>& GeneratedInputPins = GeneratedDeclarationNode->GetInputPins();
371 Цикл — for (int32 InputIndex = 0; InputIndex < GeneratedInputPins.Num() && InputIndex < SourceInputPins.Num(); ++InputIndex)
373   Обновляет bResult операцией &= с PCGConversion::Node::Helpers::RewireAllEdges(SourceInputPins[InputIndex], GeneratedInputPins[InputIndex])
376 Если (!DownstreamToUsageNodeMapping.IsEmpty())
378   Объявляет — const TArray<TObjectPtr<UPCGPin>>& SourceOutputPins = SourceNode->GetOutputPins();
379   Вызывает checkf(SourceOutputPins.Num() == 1, TEXT("%s"), TEXT("This class currently only supports converting reroute nodes."))
380   Перебор — for (UPCGPin* Pin : SourceOutputPins)
382     Вызывает check(Pin)
383     Цикл — for (int32 EdgeIndex = 0; !Pin->Edges.IsEmpty(); ++EdgeIndex)
385       Операция — check(Pin->Edges[0] && Pin->Edges[0]->OutputPin && Pin->Edges[0]->OutputPin->Node) UPCGNode* UsageNode = DownstreamToUsageNodeMapping[Pin->Edges[0]->OutputPin->Node]
387       Вызывает check(UsageNode->GetOutputPins().Num() == 1)
388       Объявляет — UPCGPin* UsagePin = UsageNode->GetOutputPin(PCGPinConstants::DefaultOutputLabel);
389       Обновляет bResult операцией &= с PCGConversion::Node::Helpers::RewireSingleEdge(Pin->Edges[0], Pin, UsagePin)
394 Вызывает SourceGraph->RemoveNode(SourceNode)
396 Возвращает bResult
```

<a id="sym-568890"></a>

## PCGConversion::Helpers::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 25 · prototype

```
FText PCGConversion::Helpers::GetDefaultNodeTitle(TSubclassOf<UPCGSettings> Class)
```

[Разбор связанной реализации](symbols-0569.md#sym-568869)

Комментарий исходника

```
Helper to get the default node title from the settings class.
```

<a id="sym-568891"></a>

## ENUM_CLASS_FLAGS

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 41 · prototype

```
ENUM_CLASS_FLAGS(EPCGConversionStatus)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-568892"></a>

## FPCGConverterBase::FPCGConverterBase

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 46 · prototype

```
FPCGConverterBase::FPCGConverterBase(UPCGGraph * InOutGraph)
```

[Разбор связанной реализации](symbols-0569.md#sym-568872)

<a id="sym-568893"></a>

## FPCGConverterBase::~FPCGConverterBase

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 47 · prototype

```
FPCGConverterBase::~FPCGConverterBase()
```

[Разбор связанной реализации](symbols-0569.md#sym-568873)

<a id="sym-568894"></a>

## FPCGConverterBase::FPCGConverterBase

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 50 · prototype

```
FPCGConverterBase::FPCGConverterBase(const FPCGConverterBase &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-568895"></a>

## FPCGConverterBase::FPCGConverterBase

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 51 · prototype

```
FPCGConverterBase::FPCGConverterBase(FPCGConverterBase &&)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-568896"></a>

## FPCGConverterBase::operator =

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 52 · prototype

```
FPCGConverterBase & FPCGConverterBase::operator =(const FPCGConverterBase &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-568897"></a>

## FPCGConverterBase::operator =

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 53 · prototype

```
FPCGConverterBase & FPCGConverterBase::operator =(FPCGConverterBase &&)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-568898"></a>

## FPCGConverterBase::PrepareData

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 56 · prototype

```
void FPCGConverterBase::PrepareData()
```

[Разбор связанной реализации](symbols-0569.md#sym-568874)

Комментарий исходника

```
Create whatever new data must exist in the conversion, such as a new node.
```

<a id="sym-568899"></a>

## FPCGConverterBase::ApplyStructural

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 58 · prototype

```
void FPCGConverterBase::ApplyStructural()
```

[Разбор связанной реализации](symbols-0569.md#sym-568875)

Комментарий исходника

```
Apply structural changes to the graph.
```

<a id="sym-568900"></a>

## FPCGConverterBase::IsValid

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 61 · prototype

```
bool FPCGConverterBase::IsValid()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-568901"></a>

## FPCGConverterBase::GetCurrentStatus

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 64 · function

```
EPCGConversionStatus FPCGConverterBase::GetCurrentStatus() const
```

AST · строки 64–64

```
64 Возвращает CurrentStatus
```

<a id="sym-568902"></a>

## FPCGConverterBase::GetGraph

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 67 · function

```
UPCGGraph * FPCGConverterBase::GetGraph() const
```

AST · строки 67–67

```
67 Возвращает SourceGraph
```

<a id="sym-568903"></a>

## FPCGConverterBase::SetSourceInitialized

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 70 · function

```
void FPCGConverterBase::SetSourceInitialized()
```

AST · строки 70–70

```
70 Обновляет CurrentStatus операцией |= с EPCGConversionStatus::InitializedSource
```

<a id="sym-568904"></a>

## FPCGConverterBase::IsSourceInitialized

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 72 · function

```
bool FPCGConverterBase::IsSourceInitialized() const
```

AST · строки 72–72

```
72 Возвращает !!(CurrentStatus & EPCGConversionStatus::InitializedSource)
```

<a id="sym-568905"></a>

## FPCGConverterBase::IsGraphInitialized

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 73 · function

```
bool FPCGConverterBase::IsGraphInitialized() const
```

AST · строки 73–73

```
73 Возвращает !!(CurrentStatus & EPCGConversionStatus::InitializedGraph)
```

<a id="sym-568906"></a>

## FPCGConverterBase::IsDataPrepared

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 74 · function

```
bool FPCGConverterBase::IsDataPrepared() const
```

AST · строки 74–74

```
74 Возвращает !!(CurrentStatus & EPCGConversionStatus::DataPrepared)
```

<a id="sym-568907"></a>

## FPCGConverterBase::AreStructuralChangesApplied

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 75 · function

```
bool FPCGConverterBase::AreStructuralChangesApplied() const
```

AST · строки 75–75

```
75 Возвращает !!(CurrentStatus & EPCGConversionStatus::StructuralChangesApplied)
```

<a id="sym-568908"></a>

## FPCGConverterBase::IsComplete

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 78 · function

```
bool FPCGConverterBase::IsComplete() const
```

Результат определяет оператор == для левого операнда CurrentStatus и правого операнда EPCGConversionStatus::Complete.

AST · строки 78–78

```
78 Возвращает CurrentStatus == EPCGConversionStatus::Complete
```

<a id="sym-568909"></a>

## FPCGConverterBase::ExecutePrepareData

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 82 · function

```
bool FPCGConverterBase::ExecutePrepareData(bool & bOutMarkGraphAsDirty)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-568910"></a>

## FPCGConverterBase::ExecuteApplyStructural

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 84 · function

```
bool FPCGConverterBase::ExecuteApplyStructural(bool & bOutMarkGraphAsDirty)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–84

```
84 Возвращает true
```

<a id="sym-568911"></a>

## FPCGSingleNodeConverter::FPCGSingleNodeConverter

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 101 · prototype

```
FPCGSingleNodeConverter::FPCGSingleNodeConverter(UPCGNode * InNode,TSubclassOf<UPCGSettings> InTargetSettingsClass)
```

[Разбор связанной реализации](symbols-0569.md#sym-568876)

<a id="sym-568912"></a>

## FPCGSingleNodeConverter::~FPCGSingleNodeConverter

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 102 · prototype

```
FPCGSingleNodeConverter::~FPCGSingleNodeConverter()
```

[Разбор связанной реализации](symbols-0569.md#sym-568877)

<a id="sym-568913"></a>

## FPCGSingleNodeConverter::IsValid

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 106 · function

```
bool FPCGSingleNodeConverter::IsValid()
```

AST · строки 106–106

```
106 Возвращает SourceGraph && (GeneratedNode || !IsDataPrepared())
```

<a id="sym-568914"></a>

## FPCGSingleNodeConverter::Finalize

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 110 · prototype

```
void FPCGSingleNodeConverter::Finalize()
```

[Разбор связанной реализации](symbols-0569.md#sym-568880)

Комментарий исходника

```
Finalizes the node conversion.
```

<a id="sym-568915"></a>

## FPCGSingleNodeConverter::GetSourceNode

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 112 · function

```
UPCGNode * FPCGSingleNodeConverter::GetSourceNode() const
```

AST · строки 112–112

```
112 Возвращает SourceNode
```

<a id="sym-568916"></a>

## FPCGSingleNodeConverter::GetGeneratedNode

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 113 · function

```
UPCGNode * FPCGSingleNodeConverter::GetGeneratedNode() const
```

AST · строки 113–113

```
113 Возвращает GeneratedNode
```

<a id="sym-568917"></a>

## FPCGSingleNodeConverter::GetGeneratedSettings

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 114 · function

```
UPCGSettings * FPCGSingleNodeConverter::GetGeneratedSettings() const
```

AST · строки 114–114

```
114 Возвращает GeneratedSettings
```

<a id="sym-568918"></a>

## FPCGSingleNodeConverter::ExecutePrepareData

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 119 · prototype

```
bool FPCGSingleNodeConverter::ExecutePrepareData(bool & bOutMarkGraphAsDirty)
```

[Разбор связанной реализации](symbols-0569.md#sym-568878)

Комментарий исходника

```
Create the new node and settings.
```

<a id="sym-568919"></a>

## FPCGSingleNodeConverter::ExecuteApplyStructural

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 121 · prototype

```
bool FPCGSingleNodeConverter::ExecuteApplyStructural(bool & bOutMarkGraphAsDirty)
```

[Разбор связанной реализации](symbols-0569.md#sym-568879)

Комментарий исходника

```
Rewire the input and output pins.
```

<a id="sym-568920"></a>

## FPCGRerouteDeclarationConverter::FPCGRerouteDeclarationConverter

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 143 · prototype

```
FPCGRerouteDeclarationConverter::FPCGRerouteDeclarationConverter(UPCGNode * InNode,FName InNodeTitle)
```

[Разбор связанной реализации](symbols-0569.md#sym-568881)

<a id="sym-568921"></a>

## FPCGRerouteDeclarationConverter::ExecutePrepareData

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 147 · prototype

```
bool FPCGRerouteDeclarationConverter::ExecutePrepareData(bool & bOutMarkGraphAsDirty)
```

[Разбор связанной реализации](symbols-0569.md#sym-568882)

Комментарий исходника

```
Create the new node and settings.
```

<a id="sym-568922"></a>

## FPCGRerouteDeclarationConverter::ExecuteApplyStructural

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 149 · prototype

```
bool FPCGRerouteDeclarationConverter::ExecuteApplyStructural(bool & bOutMarkGraphAsDirty)
```

[Разбор связанной реализации](symbols-0569.md#sym-568883)

Комментарий исходника

```
Rewire the input and output pins.
```

<a id="sym-568923"></a>

## FPCGReroutePairNodeConverter::FPCGReroutePairNodeConverter

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 164 · prototype

```
FPCGReroutePairNodeConverter::FPCGReroutePairNodeConverter(UPCGNode * InRerouteNode,FName InNodeTitle)
```

[Разбор связанной реализации](symbols-0569.md#sym-568884)

<a id="sym-568924"></a>

## FPCGReroutePairNodeConverter::IsValid

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 168 · prototype

```
bool FPCGReroutePairNodeConverter::IsValid()
```

[Разбор связанной реализации](symbols-0569.md#sym-568886)

Комментарий исходника

```
The node conversion still has valid references.
```

<a id="sym-568925"></a>

## FPCGReroutePairNodeConverter::Finalize

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 172 · prototype

```
void FPCGReroutePairNodeConverter::Finalize()
```

[Разбор связанной реализации](symbols-0569.md#sym-568885)

Комментарий исходника

```
Finalizes the node conversion.
```

<a id="sym-568926"></a>

## FPCGReroutePairNodeConverter::GetSourceNode

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 174 · function

```
UPCGNode * FPCGReroutePairNodeConverter::GetSourceNode() const
```

AST · строки 174–174

```
174 Возвращает SourceNode
```

<a id="sym-568927"></a>

## FPCGReroutePairNodeConverter::GetGeneratedDeclarationNode

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 175 · function

```
UPCGNode * FPCGReroutePairNodeConverter::GetGeneratedDeclarationNode() const
```

AST · строки 175–175

```
175 Возвращает GeneratedDeclarationNode
```

<a id="sym-568928"></a>

## FPCGReroutePairNodeConverter::GetGeneratedDeclarationSettings

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 176 · function

```
UPCGSettings * FPCGReroutePairNodeConverter::GetGeneratedDeclarationSettings() const
```

AST · строки 176–176

```
176 Возвращает GeneratedDeclarationSettings
```

<a id="sym-568929"></a>

## FPCGReroutePairNodeConverter::GetDownstreamToUsageNodeMapping

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 177 · function

```
const TMap<const UPCGNode *,UPCGNode * > & FPCGReroutePairNodeConverter::GetDownstreamToUsageNodeMapping() const
```

Границы Ctags · строки 177–177

```
177 Возвращает DownstreamToUsageNodeMapping
```

<a id="sym-568930"></a>

## FPCGReroutePairNodeConverter::GetGeneratedUsageSettings

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 178 · function

```
const TArray<UPCGSettings * > & FPCGReroutePairNodeConverter::GetGeneratedUsageSettings() const
```

Границы Ctags · строки 178–178

```
178 Возвращает GeneratedUsageSettings
```

<a id="sym-568931"></a>

## FPCGReroutePairNodeConverter::ExecutePrepareData

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 183 · prototype

```
bool FPCGReroutePairNodeConverter::ExecutePrepareData(bool & bOutMarkGraphAsDirty)
```

[Разбор связанной реализации](symbols-0569.md#sym-568887)

Комментарий исходника

```
Create the new node and settings.
```

<a id="sym-568932"></a>

## FPCGReroutePairNodeConverter::ExecuteApplyStructural

Plugins/PCG/Source/PCG/Private/Helpers/PCGConversion.h, строка 185 · prototype

```
bool FPCGReroutePairNodeConverter::ExecuteApplyStructural(bool & bOutMarkGraphAsDirty)
```

[Разбор связанной реализации](symbols-0569.md#sym-568889)

Комментарий исходника

```
Rewire the input and output pins.
```

<a id="sym-568933"></a>

## PCGDataLayerHelpers::Private::GetDataLayerInstancesFromAssets

Plugins/PCG/Source/PCG/Private/Helpers/PCGDataLayerHelpers.cpp, строка 34 · function

```
TArray<const UDataLayerInstance * > PCGDataLayerHelpers::Private::GetDataLayerInstancesFromAssets(FPCGContext * Context,const TArray<TSoftObjectPtr<UDataLayerAsset>> & DataLayerAssets,UDataLayerManager * DataLayerManager)
```

AST · строки 34–62

```
36 Если (!DataLayerManager)
38   Возвращает {}
41 Объявляет — TArray<const UDataLayerInstance*> DataLayerInstances;
42 Перебор — for (const TSoftObjectPtr<UDataLayerAsset>& DataLayerAssetPtr : DataLayerAssets)
44   Если (UDataLayerAsset* DataLayerAsset = DataLayerAssetPtr.Get())
46     Если (const UDataLayerInstance* DataLayerInstance = DataLayerManager->GetDataLayerInstance(DataLayerAsset))
48       Вызывает DataLayerInstances.Add(DataLayerInstance)
50     Иначе
52       Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("NoDataLayerInstanceFound", "No DataLayerInstance using DataLayerAsset '{0}' found in World"), FText::FromString(DataLayerAssetPtr.ToString())), Context)
55   Иначе
57     Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("FailedToResolveDataLayerAsset", "Could not resolve DataLayerAsset '{0}', this probably means your World does not have a DataLayerInstance using it"), FText::FromString(DataLayerAssetPtr.ToString())), Context)
61 Возвращает DataLayerInstances
```

<a id="sym-568934"></a>

## PCGDataLayerHelpers::Private::GetDataLayerInstancesFromDataLayerReferences

Plugins/PCG/Source/PCG/Private/Helpers/PCGDataLayerHelpers.cpp, строка 64 · function

```
TArray<const UDataLayerInstance * > PCGDataLayerHelpers::Private::GetDataLayerInstancesFromDataLayerReferences(FPCGContext * Context,const FPCGDataLayerSettings & DataLayerSettings,ULevel * Level)
```

AST · строки 64–93

```
66 Объявляет — const TArray<FPCGTaggedData> DataLayersInputs = Context->InputData.GetInputsByPin(PCGDataLayerHelpers::Constants::DataLayerReferenceAttribute);
68 Если (DataLayersInputs.IsEmpty())
70   Возвращает {}
73 Объявляет — TSet<FSoftObjectPath> DataLayerSoftObjectPaths;
74 Перебор — for (const FPCGTaggedData& DataLayersInput : DataLayersInputs)
76   Если (!DataLayersInput.Data)
78     Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("DataLayersWrongType", "Data layers input is not of type attribute set."), Context)
79     Переходит к следующей итерации — continue;
82   Объявляет — TArray<FSoftObjectPath> SoftObjectPaths;
83   Если (PCGAttributeAccessorHelpers::ExtractAllValues(DataLayersInput.Data, DataLayerSettings.DataLayerReferenceAttribute, SoftObjectPaths, Context, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible, /*bQuiet=*/true))
85     Вызывает DataLayerSoftObjectPaths.Append(SoftObjectPaths)
89 Объявляет — TArray<TSoftObjectPtr<UDataLayerAsset>> DataLayerAssetPtrs;
90 Вызывает Algo::Transform(DataLayerSoftObjectPaths, DataLayerAssetPtrs, [](const FSoftObjectPath& DataLayerPath) { return TSoftObjectPtr<UDataLayerAsset>(DataLayerPath); })
92 Возвращает GetDataLayerInstancesFromAssets(Context, DataLayerAssetPtrs, UDataLayerManager::GetDataLayerManager(Level))
```

<a id="sym-568935"></a>

## PCGDataLayerHelpers::Private::GetDataLayerInstancesFromDataLayerReferences::__anon40b291e90102

Plugins/PCG/Source/PCG/Private/Helpers/PCGDataLayerHelpers.cpp, строка 90 · function

```
PCGDataLayerHelpers::Private::GetDataLayerInstancesFromDataLayerReferences::__anon40b291e90102(const FSoftObjectPath& DataLayerPath)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — []
90 Возвращает TSoftObjectPtr<UDataLayerAsset>(DataLayerPath)
```

<a id="sym-568936"></a>

## PCGDataLayerHelpers::Private::FilterDataLayerInstances

Plugins/PCG/Source/PCG/Private/Helpers/PCGDataLayerHelpers.cpp, строка 95 · function

```
void PCGDataLayerHelpers::Private::FilterDataLayerInstances(FPCGContext * Context,const FPCGDataLayerSettings & DataLayerSettings,TArray<const UDataLayerInstance * > & DataLayerInstances)
```

AST · строки 95–112

```
97 Объявляет — TArray<TSoftObjectPtr<UDataLayerAsset>> ExcludedDataLayerAssets = GetDataLayerAssetsFromInput(Context, PCGDataLayerHelpers::Constants::ExcludedDataLayersAttribute, DataLayerSettings.ExcludedDataLayers);
98 Объявляет — TArray<TSoftObjectPtr<UDataLayerAsset>> IncludedDataLayerAssets = GetDataLayerAssetsFromInput(Context, PCGDataLayerHelpers::Constants::IncludedDataLayersAttribute, DataLayerSettings.IncludedDataLayers);
100 Объявляет — int32 RemoveIndex = Algo::RemoveIf(DataLayerInstances, [&ExcludedDataLayerAssets, &IncludedDataLayerAssets](const UDataLayerInstance* DataLayerInstance) { if (const UDataLayerInstanceWithAsset* DataLayerInstanceWithAsset = Cast<UDataLayerInstanceWithAsset>(DataLayerInstance)) { return (!IncludedDataLayerAssets.IsEmpty() && !IncludedDataLayerAssets.Contains(DataLayerInstanceWithAsset->GetAsset())) || ExcludedDataLayerAssets.Contains(DataLayerInstanceWithAsset->GetAsset()); } return false; });
111 Вызывает DataLayerInstances.SetNum(RemoveIndex)
```

<a id="sym-568937"></a>

## PCGDataLayerHelpers::Private::FilterDataLayerInstances::__anon40b291e90202

Plugins/PCG/Source/PCG/Private/Helpers/PCGDataLayerHelpers.cpp, строка 101 · function

```
PCGDataLayerHelpers::Private::FilterDataLayerInstances::__anon40b291e90202(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 101–110

```
100 Захват лямбды — [&ExcludedDataLayerAssets, &IncludedDataLayerAssets]
102 Если (const UDataLayerInstanceWithAsset* DataLayerInstanceWithAsset = Cast<UDataLayerInstanceWithAsset>(DataLayerInstance))
104   Возвращает (!IncludedDataLayerAssets.IsEmpty() && !IncludedDataLayerAssets.Contains(DataLayerInstanceWithAsset->GetAsset())) || ExcludedDataLayerAssets.Contains(DataLayerInstanceWithAsset->GetAsset())
109 Возвращает false
```

<a id="sym-568938"></a>

## PCGDataLayerHelpers::Private::AddDataLayerInstances

Plugins/PCG/Source/PCG/Private/Helpers/PCGDataLayerHelpers.cpp, строка 114 · function

```
void PCGDataLayerHelpers::Private::AddDataLayerInstances(FPCGContext * Context,const FPCGDataLayerSettings & DataLayerSettings,ULevel * Level,TArray<const UDataLayerInstance * > & DataLayerInstances)
```

AST · строки 114–123

```
116 Объявляет — TArray<TSoftObjectPtr<UDataLayerAsset>> AddDataLayerAssets = GetDataLayerAssetsFromInput(Context, PCGDataLayerHelpers::Constants::AddDataLayersAttribute, DataLayerSettings.AddDataLayers);
117 Объявляет — TArray<const UDataLayerInstance*> AddDataLayerInstances = GetDataLayerInstancesFromAssets(Context, AddDataLayerAssets, UDataLayerManager::GetDataLayerManager(Level));
119 Перебор — for (const UDataLayerInstance* AddDataLayerInstance : AddDataLayerInstances)
121   Вызывает DataLayerInstances.AddUnique(AddDataLayerInstance)
```

<a id="sym-568939"></a>

## PCGDataLayerHelpers::GetDataLayerAssetsFromInput

Plugins/PCG/Source/PCG/Private/Helpers/PCGDataLayerHelpers.cpp, строка 126 · function

```
TArray<TSoftObjectPtr<UDataLayerAsset>> PCGDataLayerHelpers::GetDataLayerAssetsFromInput(FPCGContext * Context,FName InputPinName,const FPCGAttributePropertyInputSelector & InputSelector)
```

AST · строки 126–158

```
128 Объявляет — const TArray<FPCGTaggedData> DataLayerAssetsInputs = Context->InputData.GetInputsByPin(InputPinName);
130 Если (DataLayerAssetsInputs.IsEmpty())
132   Вызывает PCGLog::LogWarningOnGraph(NSLOCTEXT("PCGDataLayerHelpers", "NoDataLayerAssets", "No data was found on the data layer assets pin."), Context)
133   Возвращает {}
136 Объявляет — TSet<FSoftObjectPath> DataLayerSoftObjectPaths;
137 Перебор — for (const FPCGTaggedData& DataLayerAssetsInput : DataLayerAssetsInputs)
139   Если (!DataLayerAssetsInput.Data)
141     Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("DataLayerAssetsWrongType", "Data layer assets input is not of type attribute set."), Context)
142     Переходит к следующей итерации — continue;
145   Объявляет — TArray<FSoftObjectPath> SoftObjectPaths;
146   Если (!PCGAttributeAccessorHelpers::ExtractAllValues(DataLayerAssetsInput.Data, InputSelector, SoftObjectPaths, Context, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible, /*bQuiet=*/true))
148     Переходит к следующей итерации — continue;
151   Вызывает DataLayerSoftObjectPaths.Append(SoftObjectPaths)
154 Объявляет — TArray<TSoftObjectPtr<UDataLayerAsset>> ReturnValue;
155 Вызывает Algo::Transform(DataLayerSoftObjectPaths, ReturnValue, [](const FSoftObjectPath& AssetPath) { return TSoftObjectPtr<UDataLayerAsset>(AssetPath); })
157 Возвращает ReturnValue
```

<a id="sym-568940"></a>

## PCGDataLayerHelpers::GetDataLayerAssetsFromInput::__anon40b291e90302

Plugins/PCG/Source/PCG/Private/Helpers/PCGDataLayerHelpers.cpp, строка 155 · function

```
PCGDataLayerHelpers::GetDataLayerAssetsFromInput::__anon40b291e90302(const FSoftObjectPath& AssetPath)
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — []
155 Возвращает TSoftObjectPtr<UDataLayerAsset>(AssetPath)
```

<a id="sym-568941"></a>

## PCGDataLayerHelpers::GetDataLayerAssetsFromInput

Plugins/PCG/Source/PCG/Private/Helpers/PCGDataLayerHelpers.cpp, строка 160 · function

```
TArray<TSoftObjectPtr<UDataLayerAsset>> PCGDataLayerHelpers::GetDataLayerAssetsFromInput(FPCGContext * Context,FName InputPinName,const FPCGDataLayerReferenceSelector & DataLayerSelector)
```

AST · строки 160–168

```
162 Если (DataLayerSelector.bAsInput)
164   Возвращает GetDataLayerAssetsFromInput(Context, InputPinName, DataLayerSelector.Attribute)
167 Возвращает DataLayerSelector.DataLayers
```

<a id="sym-568942"></a>

## PCGDataLayerHelpers::GetDataLayerAssetsFromActorReferences

Plugins/PCG/Source/PCG/Private/Helpers/PCGDataLayerHelpers.cpp, строка 170 · function

```
TArray<FSoftObjectPath> PCGDataLayerHelpers::GetDataLayerAssetsFromActorReferences(FPCGContext * Context,const UPCGData * Data,const FPCGAttributePropertyInputSelector & ActorReferenceAttribute)
```

AST · строки 170–203

```
172 Вызывает check(Data)
174 Объявляет — TArray<FSoftObjectPath> ActorReferences;
175 Если (!PCGAttributeAccessorHelpers::ExtractAllValues<FSoftObjectPath>(Data, ActorReferenceAttribute, ActorReferences, Context, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible, /*bQuiet=*/true))
177   Возвращает {}
180 Объявляет — TSet<const UDataLayerAsset*> DataLayerAssets;
181 Перебор — for (const FSoftObjectPath& ActorSoftPath : ActorReferences)
183   Объявляет — AActor* Actor = Cast<AActor>(ActorSoftPath.ResolveObject());
184   Если (!Actor)
186     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("UnresolvedActor", "Could not resolve actor path '{0}'."), FText::FromString(ActorSoftPath.ToString())), Context)
187     Переходит к следующей итерации — continue;
190   Вызывает DataLayerAssets.Append(GetDatalayerAssetsForActor(Actor))
193 Объявляет — TArray<FSoftObjectPath> DataLayerSoftObjectPaths;
194 Вызывает Algo::Transform(DataLayerAssets, DataLayerSoftObjectPaths, [](const UDataLayerAsset* DataLayerAsset) { return FSoftObjectPath(const_cast<UDataLayerAsset*>(DataLayerAsset)); })
197 Вызывает DataLayerSoftObjectPaths.Sort([](const FSoftObjectPath& A, const FSoftObjectPath& B) { return A.LexicalLess(B); })
202 Возвращает DataLayerSoftObjectPaths
```

<a id="sym-568943"></a>

## PCGDataLayerHelpers::GetDataLayerAssetsFromActorReferences::__anon40b291e90402

Plugins/PCG/Source/PCG/Private/Helpers/PCGDataLayerHelpers.cpp, строка 194 · function

```
PCGDataLayerHelpers::GetDataLayerAssetsFromActorReferences::__anon40b291e90402(const UDataLayerAsset* DataLayerAsset)
```

Лямбда AST · строки 194–194

```
194 Захват лямбды — []
194 Возвращает FSoftObjectPath(const_cast<UDataLayerAsset*>(DataLayerAsset))
```

<a id="sym-568944"></a>

## PCGDataLayerHelpers::GetDataLayerAssetsFromActorReferences::__anon40b291e90502

Plugins/PCG/Source/PCG/Private/Helpers/PCGDataLayerHelpers.cpp, строка 198 · function

```
PCGDataLayerHelpers::GetDataLayerAssetsFromActorReferences::__anon40b291e90502(const FSoftObjectPath& A, const FSoftObjectPath& B)
```

Лямбда AST · строки 198–200

```
197 Захват лямбды — []
199 Возвращает A.LexicalLess(B)
```

<a id="sym-568945"></a>

## PCGDataLayerHelpers::GetDataLayerInstancesAndCrc

Plugins/PCG/Source/PCG/Private/Helpers/PCGDataLayerHelpers.cpp, строка 205 · function

```
TArray<const UDataLayerInstance * > PCGDataLayerHelpers::GetDataLayerInstancesAndCrc(FPCGContext * Context,const FPCGDataLayerSettings & DataLayerSettings,AActor * DefaultDataLayerSource,int32 & OutCrc)
```

AST · строки 205–243

```
207 Объявляет — TArray<const UDataLayerInstance*> DataLayerInstances;
209 Выбор ветви — switch (DataLayerSettings.DataLayerSourceType)
211   Ветка EPCGDataLayerSource::Self
213     Записывает в DataLayerInstances значение DefaultDataLayerSource->GetDataLayerInstancesForLevel()
214     Выходит из ближайшего цикла или switch — break;
216   Ветка EPCGDataLayerSource::DataLayerReferences
218     Записывает в DataLayerInstances значение Private::GetDataLayerInstancesFromDataLayerReferences(Context, DataLayerSettings, DefaultDataLayerSource->GetLevel())
219     Выходит из ближайшего цикла или switch — break;
223 Вызывает Private::FilterDataLayerInstances(Context, DataLayerSettings, DataLayerInstances)
225 Вызывает Private::AddDataLayerInstances(Context, DataLayerSettings, DefaultDataLayerSource->GetLevel(), DataLayerInstances)
228 Вызывает DataLayerInstances.Sort([](const UDataLayerInstance& A, const UDataLayerInstance& B) { return A.GetPathName() < B.GetPathName(); })
234 Объявляет — FArchiveCrc32 Ar;
235 Перебор — for (const UDataLayerInstance* DataLayerInstance : DataLayerInstances)
237   Объявляет — UDataLayerInstance* NonConstInstance = const_cast<UDataLayerInstance*>(DataLayerInstance);
238   Операция — Ar << NonConstInstance
240 Записывает в OutCrc значение Ar.GetCrc()
242 Возвращает DataLayerInstances
```

<a id="sym-568946"></a>

## PCGDataLayerHelpers::GetDataLayerInstancesAndCrc::__anon40b291e90602

Plugins/PCG/Source/PCG/Private/Helpers/PCGDataLayerHelpers.cpp, строка 229 · function

```
PCGDataLayerHelpers::GetDataLayerInstancesAndCrc::__anon40b291e90602(const UDataLayerInstance& A, const UDataLayerInstance& B)
```

Лямбда AST · строки 229–231

```
228 Захват лямбды — []
230 Возвращает A.GetPathName() < B.GetPathName()
```

<a id="sym-568947"></a>

## PCGDataLayerHelpers::GetDatalayerAssetsForActor

Plugins/PCG/Source/PCG/Private/Helpers/PCGDataLayerHelpers.cpp, строка 245 · function

```
TArray<const UDataLayerAsset * > PCGDataLayerHelpers::GetDatalayerAssetsForActor(AActor * InActor)
```

AST · строки 245–260

```
247 Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(InActor->GetWorld());
248 Объявляет — ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem ? LevelInstanceSubsystem->GetOwningLevelInstance(InActor->GetLevel()) : nullptr;
249 Если (AActor* LevelInstanceActor = Cast<AActor>(LevelInstance))
251   Объявляет — TSet<const UDataLayerAsset*> DataLayerAssets;
252   Вызывает DataLayerAssets.Append(LevelInstanceActor->GetDataLayerAssets(true))
253   Вызывает DataLayerAssets.Append(InActor->GetDataLayerAssets(false))
254   Возвращает DataLayerAssets.Array()
256 Иначе
258   Возвращает InActor->GetDataLayerAssets(true)
```

<a id="sym-568948"></a>

## FPCGDataLayerSettings::FPCGDataLayerSettings

Plugins/PCG/Source/PCG/Private/Helpers/PCGDataLayerHelpers.cpp, строка 265 · function

```
FPCGDataLayerSettings::FPCGDataLayerSettings()
```

AST · строки 265–271

```
267 Вызывает DataLayerReferenceAttribute.SetAttributeName(PCGDataLayerHelpers::Constants::DataLayerReferenceAttribute)
268 Вызывает IncludedDataLayers.Attribute.SetAttributeName(PCGDataLayerHelpers::Constants::IncludedDataLayersAttribute)
269 Вызывает ExcludedDataLayers.Attribute.SetAttributeName(PCGDataLayerHelpers::Constants::ExcludedDataLayersAttribute)
270 Вызывает AddDataLayers.Attribute.SetAttributeName(PCGDataLayerHelpers::Constants::AddDataLayersAttribute)
```

<a id="sym-568949"></a>

## FPCGDataLayerSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Helpers/PCGDataLayerHelpers.cpp, строка 273 · function

```
TArray<FPCGPinProperties> FPCGDataLayerSettings::InputPinProperties() const
```

AST · строки 273–302

```
275 Объявляет — TArray<FPCGPinProperties> PinProperties;
277 Если (DataLayerSourceType == EPCGDataLayerSource::DataLayerReferences)
279   Объявляет — FPCGPinProperties& IncludedDataLayersPin = PinProperties.Emplace_GetRef(PCGDataLayerHelpers::Constants::DataLayerReferenceAttribute, EPCGDataType::Param);
280   Вызывает IncludedDataLayersPin.SetRequiredPin()
283 Если (IncludedDataLayers.bAsInput)
285   Объявляет — FPCGPinProperties& IncludedDataLayersPin = PinProperties.Emplace_GetRef(PCGDataLayerHelpers::Constants::IncludedDataLayersAttribute, EPCGDataType::Param);
286   Вызывает IncludedDataLayersPin.SetRequiredPin()
289 Если (ExcludedDataLayers.bAsInput)
291   Объявляет — FPCGPinProperties& ExcludedDataLayersPin = PinProperties.Emplace_GetRef(PCGDataLayerHelpers::Constants::ExcludedDataLayersAttribute, EPCGDataType::Param);
292   Вызывает ExcludedDataLayersPin.SetRequiredPin()
295 Если (AddDataLayers.bAsInput)
297   Объявляет — FPCGPinProperties& AddDataLayersPin = PinProperties.Emplace_GetRef(PCGDataLayerHelpers::Constants::AddDataLayersAttribute, EPCGDataType::Param);
298   Вызывает AddDataLayersPin.SetRequiredPin()
301 Возвращает PinProperties
```

<a id="sym-568950"></a>

## FPCGDataLayerSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Private/Helpers/PCGDataLayerHelpers.cpp, строка 305 · function

```
EPCGChangeType FPCGDataLayerSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 305–316

```
307 Объявляет — EPCGChangeType ChangeType = EPCGChangeType::None;
309 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FPCGDataLayerReferenceSelector, bAsInput) || InPropertyName == GET_MEMBER_NAME_CHECKED(FPCGDataLayerSettings, DataLayerSourceType))
312   Обновляет ChangeType операцией |= с EPCGChangeType::Structural
315 Возвращает ChangeType
```

<a id="sym-568951"></a>

## FPCGDefaultValueContainer::CreateNewProperty

Plugins/PCG/Source/PCG/Private/Helpers/PCGDefaultValueContainer.cpp, строка 13 · function

```
const FProperty * FPCGDefaultValueContainer::CreateNewProperty(const FName PropertyName,const EPCGMetadataTypes Type)
```

AST · строки 13–35

```
15 Если (PropertyName == NAME_None || !PCGMetadataHelpers::MetadataTypeSupportsDefaultValues(Type))
17   Возвращает nullptr
20 Если (PropertyBag.FindPropertyDescByName(PropertyName))
22   Вызывает PropertyBag.RemovePropertyByName(PropertyName)
25 Объявляет — const FPropertyBagPropertyDesc PropertyDesc = PCGPropertyHelpers::CreatePropertyBagDescWithMetadataType(PropertyName, Type);
26 Вызывает PropertyBag.AddProperties({PropertyDesc})
27 Если (const FPropertyBagPropertyDesc* OutPropertyDesc = PropertyBag.FindPropertyDescByName(PropertyName))
29   Возвращает OutPropertyDesc->CachedProperty
31 Иначе
33   Возвращает nullptr
```

<a id="sym-568952"></a>

## FPCGDefaultValueContainer::FindProperty

Plugins/PCG/Source/PCG/Private/Helpers/PCGDefaultValueContainer.cpp, строка 37 · function

```
const FProperty * FPCGDefaultValueContainer::FindProperty(const FName PropertyName) const
```

AST · строки 37–41

```
39 Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = PropertyBag.FindPropertyDescByName(PropertyName);
40 Возвращает PropertyDesc ? PropertyDesc->CachedProperty : nullptr
```

<a id="sym-568953"></a>

## FPCGDefaultValueContainer::RemoveProperty

Plugins/PCG/Source/PCG/Private/Helpers/PCGDefaultValueContainer.cpp, строка 43 · function

```
void FPCGDefaultValueContainer::RemoveProperty(const FName PropertyName)
```

Передаёт управление PropertyBag.RemovePropertyByName с аргументами PropertyName. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает PropertyBag.RemovePropertyByName(PropertyName)
```

<a id="sym-568954"></a>

## FPCGDefaultValueContainer::GetCurrentPropertyType

Plugins/PCG/Source/PCG/Private/Helpers/PCGDefaultValueContainer.cpp, строка 48 · function

```
EPCGMetadataTypes FPCGDefaultValueContainer::GetCurrentPropertyType(const FName PropertyName) const
```

AST · строки 48–52

```
50 Объявляет — const FProperty* Property = FindProperty(PropertyName);
51 Возвращает Property ? PCGPropertyHelpers::GetMetadataTypeFromProperty(Property) : EPCGMetadataTypes::Unknown
```

<a id="sym-568955"></a>

## FPCGDefaultValueContainer::GetPropertyValueAsString

Plugins/PCG/Source/PCG/Private/Helpers/PCGDefaultValueContainer.cpp, строка 54 · function

```
FString FPCGDefaultValueContainer::GetPropertyValueAsString(const FName PropertyName) const
```

AST · строки 54–59

```
56 Объявляет — TValueOrError<FString, EPropertyBagResult> Result = PropertyBag.GetValueSerializedString(PropertyName);
58 Возвращает Result.HasValue() ? Result.GetValue() : FString(TEXT("Error"))
```

<a id="sym-568956"></a>

## FPCGDefaultValueContainer::CreateParamData

Plugins/PCG/Source/PCG/Private/Helpers/PCGDefaultValueContainer.cpp, строка 61 · function

```
const UPCGParamData * FPCGDefaultValueContainer::CreateParamData(FPCGContext * Context,const FName PropertyKey,const FName AttributeName) const
```

AST · строки 61–74

```
63 Если (const FProperty* PropertyPtr = FindProperty(PropertyKey))
65   Объявляет — const TObjectPtr<UPCGParamData> NewParamData = FPCGContext::NewObject_AnyThread<UPCGParamData>(Context);
66   Если (NewParamData->Metadata->CreateAttributeFromDataProperty(AttributeName, PropertyBag.GetValue().GetMemory(), PropertyPtr))
68     Вызывает NewParamData->Metadata->AddEntry()
69     Возвращает NewParamData
73 Возвращает nullptr
```

<a id="sym-568957"></a>

## FPCGDefaultValueContainer::SerializeCrc

Plugins/PCG/Source/PCG/Private/Helpers/PCGDefaultValueContainer.cpp, строка 76 · function

```
void FPCGDefaultValueContainer::SerializeCrc(FArchiveCrc32 & Crc32) const
```

AST · строки 76–80

```
79 Вызывает const_cast<FInstancedPropertyBag&>(PropertyBag).Serialize(Crc32)
```

<a id="sym-568958"></a>

## FPCGDefaultValueContainer::IsPropertyActivated

Plugins/PCG/Source/PCG/Private/Helpers/PCGDefaultValueContainer.cpp, строка 82 · function

```
bool FPCGDefaultValueContainer::IsPropertyActivated(const FName PropertyName) const
```

Возвращает результат ActivatedProperties.Contains с аргументами PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает ActivatedProperties.Contains(PropertyName)
```

<a id="sym-568959"></a>

## FPCGDefaultValueContainer::ConvertPropertyType

Plugins/PCG/Source/PCG/Private/Helpers/PCGDefaultValueContainer.cpp, строка 88 · function

```
const FProperty * FPCGDefaultValueContainer::ConvertPropertyType(const FName PropertyName,const EPCGMetadataTypes Type)
```

AST · строки 88–96

```
90 Если (!PCGMetadataHelpers::MetadataTypeSupportsDefaultValues(Type) || Type == GetCurrentPropertyType(PropertyName))
92   Возвращает nullptr
95 Возвращает CreateNewProperty(PropertyName, Type)
```

<a id="sym-568960"></a>

## FPCGDefaultValueContainer::SetPropertyValueFromString

Plugins/PCG/Source/PCG/Private/Helpers/PCGDefaultValueContainer.cpp, строка 98 · function

```
bool FPCGDefaultValueContainer::SetPropertyValueFromString(const FName PropertyName,const FString & ValueString)
```

AST · строки 98–108

```
100 Если (PropertyName == NAME_None)
102   Возвращает false
105 Вызывает SetPropertyActivated(PropertyName, /*bIsActive=*/true)
106 Объявляет — const EPropertyBagResult Result = PropertyBag.SetValueSerializedString(PropertyName, ValueString);
107 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-568961"></a>

## FPCGDefaultValueContainer::SetPropertyActivated

Plugins/PCG/Source/PCG/Private/Helpers/PCGDefaultValueContainer.cpp, строка 110 · function

```
bool FPCGDefaultValueContainer::SetPropertyActivated(const FName PropertyName,const bool bIsActivated)
```

AST · строки 110–129

```
112 Если ((PropertyName != NAME_None) && (bIsActivated != ActivatedProperties.Contains(PropertyName)))
114   Если (bIsActivated)
116     Вызывает ActivatedProperties.Add(PropertyName)
117     Возвращает true
119   Иначе
121     Вызывает ActivatedProperties.Remove(PropertyName)
122     Возвращает true
125 Иначе
127   Возвращает false
```

<a id="sym-568962"></a>

## FPCGDefaultValueContainer::Reset

Plugins/PCG/Source/PCG/Private/Helpers/PCGDefaultValueContainer.cpp, строка 131 · function

```
void FPCGDefaultValueContainer::Reset()
```

AST · строки 131–135

```
133 Вызывает ActivatedProperties.Reset()
134 Вызывает PropertyBag.Reset()
```

<a id="sym-568963"></a>

## FPCGDynamicTrackingHelper::EnableAndInitialize

Plugins/PCG/Source/PCG/Private/Helpers/PCGDynamicTrackingHelpers.cpp, строка 11 · function

```
void FPCGDynamicTrackingHelper::EnableAndInitialize(const FPCGContext * InContext,int32 OptionalNumElements)
```

AST · строки 11–23

```
13 Если (InContext && InContext->ExecutionSource.IsValid())
15   Объявляет — const UPCGSettings* Settings = InContext->GetOriginalSettings<UPCGSettings>();
16   Если (Settings && Settings->CanDynamicallyTrackKeys())
18     Записывает в CachedExecutionSource значение InContext->ExecutionSource
19     Записывает в bDynamicallyTracked значение true
20     Вызывает DynamicallyTrackedKeysAndCulling.Reserve(OptionalNumElements)
```

<a id="sym-568964"></a>

## FPCGDynamicTrackingHelper::AddToTracking

Plugins/PCG/Source/PCG/Private/Helpers/PCGDynamicTrackingHelpers.cpp, строка 25 · function

```
void FPCGDynamicTrackingHelper::AddToTracking(FPCGSelectionKey && InKey,bool bIsCulled)
```

AST · строки 25–31

```
27 Если (bDynamicallyTracked)
29   Вызывает DynamicallyTrackedKeysAndCulling.AddUnique(TPair<FPCGSelectionKey, bool>(std::forward<FPCGSelectionKey>(InKey), bIsCulled))
```

<a id="sym-568965"></a>

## FPCGDynamicTrackingHelper::Finalize

Plugins/PCG/Source/PCG/Private/Helpers/PCGDynamicTrackingHelpers.cpp, строка 33 · function

```
void FPCGDynamicTrackingHelper::Finalize(const FPCGContext * InContext)
```

AST · строки 33–42

```
35 Если (InContext && bDynamicallyTracked && CachedExecutionSource == InContext->ExecutionSource)
37   Если (IPCGGraphExecutionSource* ExecutionSource = CachedExecutionSource.Get())
39     Вызывает ExecutionSource->GetExecutionState().RegisterDynamicTracking(InContext->GetOriginalSettings<UPCGSettings>(), DynamicallyTrackedKeysAndCulling)
```

<a id="sym-568966"></a>

## FPCGDynamicTrackingHelper::AddSingleDynamicTrackingKey

Plugins/PCG/Source/PCG/Private/Helpers/PCGDynamicTrackingHelpers.cpp, строка 44 · function

```
void FPCGDynamicTrackingHelper::AddSingleDynamicTrackingKey(FPCGContext * InContext,FPCGSelectionKey && InKey,bool bIsCulled)
```

AST · строки 44–59

```
46 Если (InContext)
48   Если (IPCGGraphExecutionSource* ExecutionSource = InContext->ExecutionSource.Get())
50     Объявляет — const UPCGSettings* Settings = InContext->GetOriginalSettings<UPCGSettings>();
52     Если (Settings && Settings->CanDynamicallyTrackKeys())
54       Объявляет — TPair<FPCGSelectionKey, bool> NewPair(std::forward<FPCGSelectionKey>(InKey), bIsCulled);
55       Вызывает ExecutionSource->GetExecutionState().RegisterDynamicTracking(Settings, MakeArrayView(&NewPair, 1))
```

<a id="sym-568967"></a>

## FPCGDynamicTrackingHelper::AddSingleDynamicTrackingKey

Plugins/PCG/Source/PCG/Private/Helpers/PCGDynamicTrackingHelpers.cpp, строка 61 · function

```
void FPCGDynamicTrackingHelper::AddSingleDynamicTrackingKey(FPCGContext * InContext,const FPCGActorSelectorSettings & InSelector)
```

AST · строки 61–64

```
63 Вызывает AddSingleDynamicTrackingKey(InContext, FPCGSelectionKey(InSelector), InSelector.bMustOverlapSelf)
```

<a id="sym-568968"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 10 · function

```
TValueOrError<float,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

Возвращает результат PropertyBag.GetValueFloat с аргументами PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает PropertyBag.GetValueFloat(PropertyName)
```

<a id="sym-568969"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 14 · function

```
TValueOrError<double,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

Возвращает результат PropertyBag.GetValueDouble с аргументами PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает PropertyBag.GetValueDouble(PropertyName)
```

<a id="sym-568970"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 18 · function

```
TValueOrError<bool,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

Возвращает результат PropertyBag.GetValueBool с аргументами PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает PropertyBag.GetValueBool(PropertyName)
```

<a id="sym-568971"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 22 · function

```
TValueOrError<uint8,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

Возвращает результат PropertyBag.GetValueByte с аргументами PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает PropertyBag.GetValueByte(PropertyName)
```

<a id="sym-568972"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 26 · function

```
TValueOrError<int32,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

Возвращает результат PropertyBag.GetValueInt32 с аргументами PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает PropertyBag.GetValueInt32(PropertyName)
```

<a id="sym-568973"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 30 · function

```
TValueOrError<int64,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

Возвращает результат PropertyBag.GetValueInt64 с аргументами PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает PropertyBag.GetValueInt64(PropertyName)
```

<a id="sym-568974"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 34 · function

```
TValueOrError<FName,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

Возвращает результат PropertyBag.GetValueName с аргументами PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает PropertyBag.GetValueName(PropertyName)
```

<a id="sym-568975"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 38 · function

```
TValueOrError<FString,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

Возвращает результат PropertyBag.GetValueString с аргументами PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает PropertyBag.GetValueString(PropertyName)
```

<a id="sym-568976"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 42 · function

```
TValueOrError<FSoftObjectPath,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

AST · строки 42–57

```
44 Объявляет — TValueOrError<FSoftObjectPath, EPropertyBagResult> ValueOrError = PropertyBag.GetValueSoftPath(PropertyName);
47 Если (ValueOrError.HasError())
49   Объявляет — TValueOrError<FSoftObjectPath*, EPropertyBagResult> StructPtrOrError = PropertyBag.GetValueStruct<FSoftObjectPath>(PropertyName);
50   Если (!StructPtrOrError.HasError() && StructPtrOrError.GetValue())
52     Возвращает MakeValue(*StructPtrOrError.GetValue())
56 Возвращает ValueOrError
```

<a id="sym-568977"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 58 · function

```
TValueOrError<FSoftClassPath,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

AST · строки 58–79

```
60 Объявляет — TValueOrError<FSoftObjectPath, EPropertyBagResult> InitialResult = PropertyBag.GetValueSoftPath(PropertyName);
63 Если (InitialResult.HasError())
65   Объявляет — TValueOrError<FSoftClassPath*, EPropertyBagResult> StructPtrOrError = PropertyBag.GetValueStruct<FSoftClassPath>(PropertyName);
66   Если (!StructPtrOrError.HasError() && StructPtrOrError.GetValue())
68     Возвращает MakeValue(*StructPtrOrError.GetValue())
70   Иначе
72     Возвращает MakeError(InitialResult.GetError())
75 Иначе
77   Возвращает MakeValue(InitialResult.GetValue().ToString())
```

<a id="sym-568978"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 80 · function

```
TValueOrError<TSoftObjectPtr<UObject>,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

AST · строки 80–89

```
82 Объявляет — TValueOrError<FSoftObjectPath, EPropertyBagResult> InitialResult = PropertyBag.GetValueSoftPath(PropertyName);
83 Если (InitialResult.HasError())
85   Возвращает MakeError(InitialResult.GetError())
87 Объявляет — TValueOrError<TSoftObjectPtr<UObject>, EPropertyBagResult> FinalResult(MakeValue(TSoftObjectPtr<UObject>(InitialResult.GetValue())));
88 Возвращает FinalResult
```

<a id="sym-568979"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 90 · function

```
TValueOrError<TSoftClassPtr<UObject>,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

AST · строки 90–99

```
92 Объявляет — TValueOrError<FSoftObjectPath, EPropertyBagResult> InitialResult = PropertyBag.GetValueSoftPath(PropertyName);
93 Если (InitialResult.HasError())
95   Возвращает MakeError(InitialResult.GetError())
97 Объявляет — TValueOrError<TSoftClassPtr<UObject>, EPropertyBagResult> FinalResult(MakeValue(TSoftClassPtr<UObject>(InitialResult.GetValue())));
98 Возвращает FinalResult
```

<a id="sym-568980"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 100 · function

```
TValueOrError<UObject *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

AST · строки 100–103

```
102 Возвращает PropertyBag.GetValueObject<UObject>(PropertyName)
```

<a id="sym-568981"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 104 · function

```
TValueOrError<UClass *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

Возвращает результат PropertyBag.GetValueClass с аргументами PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает PropertyBag.GetValueClass(PropertyName)
```

<a id="sym-568982"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 108 · function

```
TValueOrError<FVector *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

AST · строки 108–111

```
110 Возвращает PropertyBag.GetValueStruct<FVector>(PropertyName)
```

<a id="sym-568983"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 112 · function

```
TValueOrError<FRotator *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

AST · строки 112–115

```
114 Возвращает PropertyBag.GetValueStruct<FRotator>(PropertyName)
```

<a id="sym-568984"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 116 · function

```
TValueOrError<FTransform *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

AST · строки 116–119

```
118 Возвращает PropertyBag.GetValueStruct<FTransform>(PropertyName)
```

<a id="sym-568985"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 120 · function

```
TValueOrError<FVector4 *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

AST · строки 120–123

```
122 Возвращает PropertyBag.GetValueStruct<FVector4>(PropertyName)
```

<a id="sym-568986"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 124 · function

```
TValueOrError<FVector2D *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

AST · строки 124–127

```
126 Возвращает PropertyBag.GetValueStruct<FVector2D>(PropertyName)
```

<a id="sym-568987"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 128 · function

```
TValueOrError<FQuat *,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName)
```

AST · строки 128–131

```
130 Возвращает PropertyBag.GetValueStruct<FQuat>(PropertyName)
```

<a id="sym-568988"></a>

## FPCGGraphParameterExtension::GetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 133 · function

```
TValueOrError<uint64,EPropertyBagResult> FPCGGraphParameterExtension::GetGraphParameter(const FInstancedPropertyBag & PropertyBag,const FName PropertyName,const UEnum * Enum)
```

AST · строки 133–143

```
136 Объявляет — TValueOrError<uint8, EPropertyBagResult> Result = Enum ? PropertyBag.GetValueEnum(PropertyName, Enum) : PropertyBag.GetValueByte(PropertyName);
137 Если (Result.HasError())
139   Возвращает MakeError(Result.GetError())
142 Возвращает MakeValue(static_cast<uint64>(Result.GetValue()))
```

<a id="sym-568989"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 148 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const float & Value)
```

Возвращает результат PropertyBag.SetValueFloat с аргументами PropertyName, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает PropertyBag.SetValueFloat(PropertyName, Value)
```

<a id="sym-568990"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 152 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const double & Value)
```

Возвращает результат PropertyBag.SetValueDouble с аргументами PropertyName, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает PropertyBag.SetValueDouble(PropertyName, Value)
```

<a id="sym-568991"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 156 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const bool & bValue)
```

Возвращает результат PropertyBag.SetValueBool с аргументами PropertyName, bValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает PropertyBag.SetValueBool(PropertyName, bValue)
```

<a id="sym-568992"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 160 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const uint8 & Value)
```

Возвращает результат PropertyBag.SetValueByte с аргументами PropertyName, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает PropertyBag.SetValueByte(PropertyName, Value)
```

<a id="sym-568993"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 164 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const int32 & Value)
```

Возвращает результат PropertyBag.SetValueInt32 с аргументами PropertyName, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает PropertyBag.SetValueInt32(PropertyName, Value)
```

<a id="sym-568994"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 168 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const int64 & Value)
```

Возвращает результат PropertyBag.SetValueInt64 с аргументами PropertyName, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает PropertyBag.SetValueInt64(PropertyName, Value)
```

<a id="sym-568995"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 172 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FName & Value)
```

Возвращает результат PropertyBag.SetValueName с аргументами PropertyName, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает PropertyBag.SetValueName(PropertyName, Value)
```

<a id="sym-568996"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 176 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FString & Value)
```

Возвращает результат PropertyBag.SetValueString с аргументами PropertyName, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает PropertyBag.SetValueString(PropertyName, Value)
```

<a id="sym-568997"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 180 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FSoftObjectPath & Value)
```

AST · строки 180–189

```
182 Объявляет — EPropertyBagResult OpResult = PropertyBag.SetValueSoftPath(PropertyName, Value);
183 Если (OpResult == EPropertyBagResult::TypeMismatch)
185   Записывает в OpResult значение PropertyBag.SetValueStruct(PropertyName, Value)
188 Возвращает OpResult
```

<a id="sym-568998"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 190 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const FSoftClassPath & Value)
```

AST · строки 190–199

```
192 Объявляет — EPropertyBagResult OpResult = PropertyBag.SetValueSoftPath(PropertyName, Value);
193 Если (OpResult == EPropertyBagResult::TypeMismatch)
195   Записывает в OpResult значение PropertyBag.SetValueStruct(PropertyName, Value)
198 Возвращает OpResult
```

<a id="sym-568999"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 200 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const TSoftObjectPtr<UObject> & Value)
```

AST · строки 200–203

```
202 Возвращает PropertyBag.SetValueSoftPath(PropertyName, Value.ToSoftObjectPath())
```

<a id="sym-569000"></a>

## FPCGGraphParameterExtension::SetGraphParameter

Plugins/PCG/Source/PCG/Private/Helpers/PCGGraphParameterExtension.cpp, строка 204 · function

```
EPropertyBagResult FPCGGraphParameterExtension::SetGraphParameter(FInstancedPropertyBag & PropertyBag,const FName PropertyName,const TSoftClassPtr<UObject> & Value)
```

AST · строки 204–207

```
206 Возвращает PropertyBag.SetValueSoftPath(PropertyName, Value.ToSoftObjectPath())
```


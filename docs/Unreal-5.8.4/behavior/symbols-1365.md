# Записи 1364001–1365000

[По модулям](README.md) · [Предыдущий том](symbols-1364.md) · [Следующий том](symbols-1366.md)

<a id="sym-1364001"></a>

## UWorldPartition::CheckForErrors

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingGeneration.cpp, строка 2908 · function

```
void UWorldPartition::CheckForErrors(IStreamingGenerationErrorHandler * ErrorHandler) const
```

AST · строки 2908–2916

```
2910 Объявляет — FCheckForErrorsParams Params = FCheckForErrorsParams() .SetErrorHandler(ErrorHandler) .SetActorDescContainerInstanceCollection(this) .SetEnableStreaming(IsStreamingEnabled());
2915 Вызывает CheckForErrors(Params)
```

<a id="sym-1364002"></a>

## UWorldPartition::CheckForErrors

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingGeneration.cpp, строка 2919 · function

```
void UWorldPartition::CheckForErrors(const FCheckForErrorsParams & InParams)
```

AST · строки 2919–2978

```
2921 Вызывает check(InParams.ErrorHandler)
2922 Вызывает check(InParams.ActorDescContainerInstanceCollection)
2925 Объявляет — TMap<FGuid, const UActorDescContainerInstance*> ActorGuidsToContainerInstanceMap;
2926 Вызывает InParams.ActorDescContainerInstanceCollection->ForEachActorDescContainerInstance([&ActorGuidsToContainerInstanceMap](const UActorDescContainerInstance* InContainerInstance) { for (UActorDescContainerInstance::TConstIterator<> Iterator(InContainerInstance); Iterator; ++Iterator) { check(!ActorGuidsToContainerInstanceMap.Contains(Iterator->GetGuid())); ActorGuidsToContainerInstanceMap.Add(Iterator->GetGuid(), InContainerInstance); } })
2939 Объявляет — auto ValidateCollection = [&InParams, &ActorGuidsToContainerInstanceMap](FStreamingGenerationContainerInstanceCollection& InCollection) { TErrorHandlerSelector<FStreamingGenerationLogErrorHandler> ErrorHandlerSelector(InParams.ErrorHandler); const UActorDescContainerInstance* BaseContainerInstance = InCollection.GetBaseContainerInstance(); const UWorldPartition* WorldPartition = BaseContainerInstance->GetOuterWorldPartition(); const TObjectPtr<UWorldPartitionRuntimeHash>& WorldPartitionRuntimeHash = WorldPartition ? WorldPartition->RuntimeHash : nullptr; FWorldPartitionStreamingGenerator::FWorldPartitionStreamingGeneratorParams StreamingGeneratorParams = FWorldPartitionStreamingGenerator::FWorldPartitionStreamingGeneratorParams() .SetWorldPartitionContext(WorldPartition) .SetHandleUnsavedActors(!!WorldPartition) .SetIsPIE(WorldPartition ? WorldPartition->bIsPIE : false) .SetIncludeStandaloneHLODActors(WorldPartition ? WorldPartition->IsMainWorldPartition() : false) .SetErrorHandler(ErrorHandlerSelector.Get()) .SetDefaultGrid(WorldPartitionRuntimeHash ? WorldPartitionRuntimeHash->GetDefaultGrid() : NAME_None) .SetIsValidGrid([WorldPartitionRuntimeHash](FName GridName, const UClass* ActorClass) { return WorldPartitionRuntimeHash ? WorldPartitionRuntimeHash->IsValidGrid(GridName, ActorClass) : true; }) .SetIsValidHLODLayer([WorldPartitionRuntimeHash](FName GridName, const FSoftObjectPath& HLODLayerPath) { return WorldPartitionRuntimeHash ? WorldPartitionRuntimeHash->IsValidHLODLayer(GridName, HLODLayerPath) : true; }) .SetEnableStreaming(InParams.bEnableStreaming) .SetActorGuidsToContainerInstanceMap(ActorGuidsToContainerInstanceMap); FWorldPartitionStreamingGenerator StreamingGenerator(StreamingGeneratorParams); StreamingGenerator.PreparationPhase(InCollection); };
2963 Объявляет — TArray<const UActorDescContainerInstance*> ContentBundleContainerInstances;
2964 Объявляет — TArray<const UActorDescContainerInstance*> BaseAndEDLContainerInstances;
2965 Вызывает ExtractContentBundleContainerInstances(InParams.ActorDescContainerInstanceCollection, ContentBundleContainerInstances, BaseAndEDLContainerInstances)
2967 Если (!BaseAndEDLContainerInstances.IsEmpty())
2969   Объявляет — FStreamingGenerationContainerInstanceCollection Collection(BaseAndEDLContainerInstances, FStreamingGenerationContainerInstanceCollection::ECollectionType::BaseAndEDLs);
2970   Вызывает ValidateCollection(Collection)
2973 Перебор — for (const UActorDescContainerInstance* ContentBundleContainer : ContentBundleContainerInstances)
2975   Объявляет — FStreamingGenerationContainerInstanceCollection Collection({ ContentBundleContainer }, FStreamingGenerationContainerInstanceCollection::ECollectionType::BaseAsContentBundle);
2976   Вызывает ValidateCollection(Collection)
```

<a id="sym-1364003"></a>

## UWorldPartition::CheckForErrors::__anon7017a8813702

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingGeneration.cpp, строка 2927 · function

```
UWorldPartition::CheckForErrors::__anon7017a8813702(const UActorDescContainerInstance* InContainerInstance)
```

Лямбда AST · строки 2927–2933

```
2926 Захват лямбды — [&ActorGuidsToContainerInstanceMap]
2928 Цикл — for (UActorDescContainerInstance::TConstIterator<> Iterator(InContainerInstance); Iterator; ++Iterator)
2930   Вызывает check(!ActorGuidsToContainerInstanceMap.Contains(Iterator->GetGuid()))
2931   Вызывает ActorGuidsToContainerInstanceMap.Add(Iterator->GetGuid(), InContainerInstance)
```

<a id="sym-1364004"></a>

## UWorldPartition::CheckForErrors::__anon7017a8813802

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingGeneration.cpp, строка 2940 · function

```
UWorldPartition::CheckForErrors::__anon7017a8813802(FStreamingGenerationContainerInstanceCollection& InCollection)
```

Лямбда AST · строки 2940–2960

```
2939 Захват лямбды — [&InParams, &ActorGuidsToContainerInstanceMap]
2941 Объявляет — TErrorHandlerSelector<FStreamingGenerationLogErrorHandler> ErrorHandlerSelector(InParams.ErrorHandler);
2942 Объявляет — const UActorDescContainerInstance* BaseContainerInstance = InCollection.GetBaseContainerInstance();
2943 Объявляет — const UWorldPartition* WorldPartition = BaseContainerInstance->GetOuterWorldPartition();
2944 Объявляет — const TObjectPtr<UWorldPartitionRuntimeHash>& WorldPartitionRuntimeHash = WorldPartition ? WorldPartition->RuntimeHash : nullptr;
2946 Объявляет — FWorldPartitionStreamingGenerator::FWorldPartitionStreamingGeneratorParams StreamingGeneratorParams = FWorldPartitionStreamingGenerator::FWorldPartitionStreamingGeneratorParams() .SetWorldPartitionContext(WorldPartition) .SetHandleUnsavedActors(!!WorldPartition) .SetIsPIE(WorldPartition ? WorldPartition->bIsPIE : false) .SetIncludeStandaloneHLODActors(WorldPartition ? WorldPartition->IsMainWorldPartition() : false) .SetErrorHandler(ErrorHandlerSelector.Get()) .SetDefaultGrid(WorldPartitionRuntimeHash ? WorldPartitionRuntimeHash->GetDefaultGrid() : NAME_None) .SetIsValidGrid([WorldPartitionRuntimeHash](FName GridName, const UClass* ActorClass) { return WorldPartitionRuntimeHash ? WorldPartitionRuntimeHash->IsValidGrid(GridName, ActorClass) : true; }) .SetIsValidHLODLayer([WorldPartitionRuntimeHash](FName GridName, const FSoftObjectPath& HLODLayerPath) { return WorldPartitionRuntimeHash ? WorldPartitionRuntimeHash->IsValidHLODLayer(GridName, HLODLayerPath) : true; }) .SetEnableStreaming(InParams.bEnableStreaming) .SetActorGuidsToContainerInstanceMap(ActorGuidsToContainerInstanceMap);
2958 Объявляет — FWorldPartitionStreamingGenerator StreamingGenerator(StreamingGeneratorParams);
2959 Вызывает StreamingGenerator.PreparationPhase(InCollection)
```

<a id="sym-1364005"></a>

## UWorldPartition::CheckForErrors::__anon7017a8813802::__anon7017a8813902

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingGeneration.cpp, строка 2953 · function

```
UWorldPartition::CheckForErrors::__anon7017a8813802::__anon7017a8813902(FName GridName, const UClass* ActorClass)
```

Лямбда AST · строки 2953–2953

```
2953 Захват лямбды — [WorldPartitionRuntimeHash]
2953 Возвращает WorldPartitionRuntimeHash ? WorldPartitionRuntimeHash->IsValidGrid(GridName, ActorClass) : true
```

<a id="sym-1364006"></a>

## UWorldPartition::CheckForErrors::__anon7017a8813802::__anon7017a8813a02

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingGeneration.cpp, строка 2954 · function

```
UWorldPartition::CheckForErrors::__anon7017a8813802::__anon7017a8813a02(FName GridName, const FSoftObjectPath& HLODLayerPath)
```

Лямбда AST · строки 2954–2954

```
2954 Захват лямбды — [WorldPartitionRuntimeHash]
2954 Возвращает WorldPartitionRuntimeHash ? WorldPartitionRuntimeHash->IsValidHLODLayer(GridName, HLODLayerPath) : true
```

<a id="sym-1364007"></a>

## IStreamingGenerationContext::FActorInstance::GetActorDescView

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingGenerationContext.cpp, строка 10 · function

```
const FStreamingGenerationActorDescView & IStreamingGenerationContext::FActorInstance::GetActorDescView() const
```

Возвращает результат ActorSetInstance->ActorSetContainerInstance->ActorDescViewMap->FindByGuidChecked с аргументами ActorGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10–13

```
12 Возвращает ActorSetInstance->ActorSetContainerInstance->ActorDescViewMap->FindByGuidChecked(ActorGuid)
```

<a id="sym-1364008"></a>

## IStreamingGenerationContext::FActorInstance::GetContainerID

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingGenerationContext.cpp, строка 15 · function

```
const FActorContainerID & IStreamingGenerationContext::FActorInstance::GetContainerID() const
```

Границы Ctags · строки 15–18

```
17 Возвращает ActorSetInstance->ContainerID
```

<a id="sym-1364009"></a>

## IStreamingGenerationContext::FActorInstance::GetTransform

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingGenerationContext.cpp, строка 20 · function

```
const FTransform & IStreamingGenerationContext::FActorInstance::GetTransform() const
```

Границы Ctags · строки 20–23

```
22 Возвращает ActorSetInstance->Transform
```

<a id="sym-1364010"></a>

## IStreamingGenerationContext::FActorInstance::GetBounds

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingGenerationContext.cpp, строка 25 · function

```
const FBox IStreamingGenerationContext::FActorInstance::GetBounds() const
```

Границы Ctags · строки 25–28

```
27 Возвращает ActorSetInstance->Bounds
```

<a id="sym-1364011"></a>

## IStreamingGenerationContext::FActorSetInstance::GetExternalDataLayerAsset

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingGenerationContext.cpp, строка 30 · function

```
const UExternalDataLayerAsset * IStreamingGenerationContext::FActorSetInstance::GetExternalDataLayerAsset() const
```

Границы Ctags · строки 30–39

```
32 Объявляет — auto IsAnExternalDataLayerPred = [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->IsA<UExternalDataLayerInstance>(); };
33 Если (const UDataLayerInstance* const* ExternalDataLayerInstance = DataLayers.FindByPredicate(IsAnExternalDataLayerPred))
35   Возвращает CastChecked<UExternalDataLayerInstance>(*ExternalDataLayerInstance)->GetExternalDataLayerAsset()
38 Возвращает nullptr
```

<a id="sym-1364012"></a>

## IStreamingGenerationContext::FActorSetInstance::GetExternalDataLayerAsset::__anon393216460102

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingGenerationContext.cpp, строка 32 · function

```
IStreamingGenerationContext::FActorSetInstance::GetExternalDataLayerAsset::__anon393216460102(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — []
32 Возвращает DataLayerInstance->IsA<UExternalDataLayerInstance>()
```

<a id="sym-1364013"></a>

## UWorldPartitionStreamingPolicy::UWorldPartitionStreamingPolicy

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 75 · function

```
UWorldPartitionStreamingPolicy::UWorldPartitionStreamingPolicy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 75–103

```
76 Инициализирует — : Super(ObjectInitializer) , WorldPartition(nullptr) , CurrentStreamingPerformance(EWorldPartitionStreamingPerformance::Good) , bCurrentBlockOnSlowStreaming(false) , bShouldMergeStreamingSourceInfo(false) , bCriticalPerformanceRequestedBlockTillOnWorld(false) , CriticalPerformanceBlockTillLevelStreamingCompletedEpoch(0) , ProcessedToLoadCells(0) , ProcessedToActivateCells(0) , ServerStreamingStateEpoch(INT_MIN) , ServerStreamingEnabledEpoch(INT_MIN) , UpdateStreamingHash(0) , UpdateStreamingSourcesHash(0) , UpdateStreamingStateCounter(0) , AsyncUpdateTaskState(EAsyncUpdateTaskState::None) , AsyncShouldSkipUpdateCounter(0) #if !UE_BUILD_SHIPPING , OnScreenMessageStartTime(0.0) , OnScreenMessageStreamingPerformance(EWorldPartitionStreamingPerformance::Good) , bOnScreenMessageShouldBlock(false)
98 Если (!IsTemplate())
100   Записывает в WorldPartition значение GetOuterUWorldPartition()
101   Вызывает check(WorldPartition)
```

<a id="sym-1364014"></a>

## UWorldPartitionStreamingPolicy::UpdateStreamingSources

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 105 · function

```
void UWorldPartitionStreamingPolicy::UpdateStreamingSources(bool bCanOptimizeUpdate)
```

AST · строки 105–130

```
107 Вызывает check(IsInGameThread())
109 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionStreamingPolicy::UpdateStreamingSources)
111 Если (!WorldPartition->CanStream())
113   Вызывает CurrentState.StreamingSources.Reset()
114   Записывает в UpdateStreamingSourcesHash значение 0
115   Завершает вызов без значения
118 Объявляет — const UWorldPartitionSubsystem* WorldPartitionSubsystem = GetWorld()->GetSubsystem<UWorldPartitionSubsystem>();
119 Объявляет — const uint32 NewUpdateStreamingSourcesHash = WorldPartitionSubsystem->GetStreamingSourcesHash();
120 Если (bCanOptimizeUpdate && (UpdateStreamingSourcesHash == NewUpdateStreamingSourcesHash))
123   Вызывает WorldPartitionSubsystem->UpdateStreamingSourcesVelocity(WorldPartition, CurrentState.StreamingSources)
124   Завершает вызов без значения
127 Вызывает CurrentState.StreamingSources.Reset()
128 Вызывает WorldPartitionSubsystem->GetStreamingSources(WorldPartition, CurrentState.StreamingSources)
129 Записывает в UpdateStreamingSourcesHash значение NewUpdateStreamingSourcesHash
```

<a id="sym-1364015"></a>

## UWorldPartitionStreamingPolicy::IsInBlockTillLevelStreamingCompleted

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 132 · function

```
bool UWorldPartitionStreamingPolicy::IsInBlockTillLevelStreamingCompleted(bool bIsCausedByBadStreamingPerformance) const
```

AST · строки 132–145

```
134 Вызывает check(IsInGameThread())
136 Объявляет — const UWorld* World = GetWorld();
137 Объявляет — const bool bIsInBlockTillLevelStreamingCompleted = World->GetIsInBlockTillLevelStreamingCompleted();
138 Если (bIsCausedByBadStreamingPerformance)
140   Возвращает bIsInBlockTillLevelStreamingCompleted && (CurrentStreamingPerformance != EWorldPartitionStreamingPerformance::Good) && (CriticalPerformanceBlockTillLevelStreamingCompletedEpoch == World->GetBlockTillLevelStreamingCompletedEpoch())
144 Возвращает bIsInBlockTillLevelStreamingCompleted
```

<a id="sym-1364016"></a>

## UWorldPartitionStreamingPolicy::ComputeServerStreamingEnabledEpoch

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 147 · function

```
int32 UWorldPartitionStreamingPolicy::ComputeServerStreamingEnabledEpoch() const
```

AST · строки 147–150

```
149 Возвращает WorldPartition->IsServer() ? (WorldPartition->IsServerStreamingEnabled() ? 1 : 0) : INT_MIN
```

<a id="sym-1364017"></a>

## UWorldPartitionStreamingPolicy::IsUpdateStreamingOptimEnabled

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 152 · function

```
bool UWorldPartitionStreamingPolicy::IsUpdateStreamingOptimEnabled()
```

AST · строки 152–157

```
154 Возвращает UWorldPartitionStreamingPolicy::IsUpdateOptimEnabled && ((FWorldPartitionStreamingSource::GetLocationQuantization() > 0) || (FWorldPartitionStreamingSource::GetRotationQuantization() > 0))
```

<a id="sym-1364018"></a>

## UWorldPartitionStreamingPolicy::ComputeUpdateStreamingHash

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 159 · function

```
uint32 UWorldPartitionStreamingPolicy::ComputeUpdateStreamingHash(bool bCanOptimizeUpdate) const
```

AST · строки 159–196

```
161 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionStreamingPolicy::ComputeUpdateStreamingHash)
162 Если (bCanOptimizeUpdate)
164   Объявляет — const bool bIsStreaming3D = WorldPartition->RuntimeHash && WorldPartition->RuntimeHash->IsStreaming3D();
167   Объявляет — FHashBuilder HashBuilder;
168   Если (WorldPartition->RuntimeHash)
170     Операция — HashBuilder << WorldPartition->RuntimeHash->ComputeUpdateStreamingHash()
171     Ветка препроцессора — #if !UE_BUILD_SHIPPING
172       Операция — HashBuilder << UWorldPartitionSubsystem::GetOverriddenLoadingRangesEpoch()
175   Операция — HashBuilder << ComputeServerStreamingEnabledEpoch()
176   Операция — HashBuilder << WorldPartition->GetStreamingStateEpoch()
177   Операция — HashBuilder << bIsStreaming3D
178   Перебор — for (const FWorldPartitionStreamingSource& Source : CurrentState.StreamingSources)
180     Операция — HashBuilder << Source.GetHash(bIsStreaming3D)
183   Если (WorldPartition->IsServer())
185     Операция — HashBuilder << GetWorld()->GetSubsystem<UWorldPartitionSubsystem>()->GetServerClientsVisibleLevelsHash()
188   Ветка препроцессора — #if WITH_EDITOR
189     Операция — HashBuilder << GetWorld()->GetSubsystem<UWorldPartitionSubsystem>()->GetDynamicLoadingRangeScales().LinearScale
192   Возвращает HashBuilder.GetHash()
195 Возвращает 0
```

<a id="sym-1364019"></a>

## UWorldPartitionStreamingPolicy::GetIntersectingCells

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 198 · function

```
bool UWorldPartitionStreamingPolicy::GetIntersectingCells(const TArray<FWorldPartitionStreamingQuerySource> & InSources,TArray<const IWorldPartitionCell * > & OutCells) const
```

AST · строки 198–240

```
200 Если (!WorldPartition || !WorldPartition->RuntimeHash)
202   Возвращает false
205 Объявляет — FWorldPartitionQueryCache QueryCache;
206 Объявляет — TSet<const UWorldPartitionRuntimeCell*> Cells;
207 Перебор — for (const FWorldPartitionStreamingQuerySource& Source : InSources)
209   Вызывает WorldPartition->RuntimeHash->ForEachStreamingCellsQuery(Source, [&Cells](const UWorldPartitionRuntimeCell* Cell) { Cells.Add(Cell); return true; }, &QueryCache)
216 Объявляет — TArray<const UWorldPartitionRuntimeCell*> SortedCells = Cells.Array();
217 Вызывает Algo::Sort(SortedCells, [&QueryCache](const UWorldPartitionRuntimeCell* CellA, const UWorldPartitionRuntimeCell* CellB) { int32 SortCompare = CellA->SortCompare(CellB); if (SortCompare == 0) { // Closest distance (lower value is higher prio) const double Diff = QueryCache.GetCellMinSquareDist(CellA) - QueryCache.GetCellMinSquareDist(CellB); if (FMath::IsNearlyZero(Diff)) { return CellA->GetLevelPackageName().LexicalLess(CellB->GetLevelPackageName()); } return Diff < 0; } return SortCompare < 0; })
234 Вызывает OutCells.Reserve(SortedCells.Num())
235 Перебор — for (const UWorldPartitionRuntimeCell* Cell : SortedCells)
237   Вызывает OutCells.Add(Cell)
239 Возвращает true
```

<a id="sym-1364020"></a>

## UWorldPartitionStreamingPolicy::GetIntersectingCells::__anonbe68ef450102

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 210 · function

```
UWorldPartitionStreamingPolicy::GetIntersectingCells::__anonbe68ef450102(const UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 210–213

```
209 Захват лямбды — [&Cells]
211 Вызывает Cells.Add(Cell)
212 Возвращает true
```

<a id="sym-1364021"></a>

## UWorldPartitionStreamingPolicy::GetIntersectingCells::__anonbe68ef450202

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 218 · function

```
UWorldPartitionStreamingPolicy::GetIntersectingCells::__anonbe68ef450202(const UWorldPartitionRuntimeCell* CellA, const UWorldPartitionRuntimeCell* CellB)
```

Лямбда AST · строки 218–232

```
217 Захват лямбды — [&QueryCache]
219 Объявляет — int32 SortCompare = CellA->SortCompare(CellB);
220 Если (SortCompare == 0)
223   Объявляет — const double Diff = QueryCache.GetCellMinSquareDist(CellA) - QueryCache.GetCellMinSquareDist(CellB);
224   Если (FMath::IsNearlyZero(Diff))
226     Возвращает CellA->GetLevelPackageName().LexicalLess(CellB->GetLevelPackageName())
229   Возвращает Diff < 0
231 Возвращает SortCompare < 0
```

<a id="sym-1364022"></a>

## UWorldPartitionStreamingPolicy::GetServerDisallowedStreamingOutDataLayers

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 242 · function

```
const TSet<FName> & UWorldPartitionStreamingPolicy::GetServerDisallowedStreamingOutDataLayers() const
```

Границы Ctags · строки 242–269

```
244 Если (!CachedServerDisallowStreamingOutDataLayers.IsSet())
246   Объявляет — TSet<FName> ServerDisallowStreamingOutDataLayers;
248   Если (!GServerDisallowStreamingOutDataLayersString.IsEmpty())
250     Объявляет — TArray<FString> AllDLAssetsStrings;
251     Вызывает GServerDisallowStreamingOutDataLayersString.ParseIntoArray(AllDLAssetsStrings, TEXT(","))
253     Если (const UDataLayerManager* DataLayerManager = WorldPartition->GetDataLayerManager())
255       Перебор — for (const FString& DataLayerAssetName : AllDLAssetsStrings)
257         Если (const UDataLayerInstance* DataLayerInstance = DataLayerManager->GetDataLayerInstanceFromAssetName(FName(DataLayerAssetName)))
259           Вызывает ServerDisallowStreamingOutDataLayers.Add(DataLayerInstance->GetFName())
265   Записывает в CachedServerDisallowStreamingOutDataLayers значение ServerDisallowStreamingOutDataLayers
268 Возвращает CachedServerDisallowStreamingOutDataLayers.GetValue()
```

<a id="sym-1364023"></a>

## UWorldPartitionStreamingPolicy::UpdateStreamingState

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 271 · function

```
void UWorldPartitionStreamingPolicy::UpdateStreamingState()
```

AST · строки 271–388

```
273 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionStreamingPolicy::UpdateStreamingState)
275 Операция — ++UpdateStreamingStateCounter
277 Объявляет — UWorld* World = GetWorld();
278 Вызывает check(World)
279 Вызывает check(World->IsGameWorld())
281 Объявляет — const bool bLastUpdateCompletedLoadingAndActivation = ((ProcessedToActivateCells + ProcessedToLoadCells) == (TargetState.ToActivateCells.Num() + TargetState.ToLoadCells.Num()));
283 Записывает в ProcessedToLoadCells значение 0
284 Записывает в ProcessedToActivateCells значение 0
285 Вызывает TargetState.Reset()
288 Если (WaitForAsyncUpdateStreamingState())
290   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionStreamingPolicy::UpdateTargetStateFromAsyncTask)
292   Вызывает check(AsyncUpdateStreamingStateTask.IsCompleted())
293   Вызывает PostUpdateStreamingStateInternal_GameThread(AsyncTaskTargetState)
297   Перебор — for (const UWorldPartitionRuntimeCell* Cell : AsyncTaskTargetState.ToActivateCells)
299     Если (!CurrentState.ActivatedCells.Contains(Cell))
301       Вызывает TargetState.ToActivateCells.Add(Cell)
304   Перебор — for (const UWorldPartitionRuntimeCell* Cell : AsyncTaskTargetState.ToLoadCells)
306     Если (!CurrentState.LoadedCells.Contains(Cell))
308       Вызывает TargetState.ToLoadCells.Add(Cell)
313   Вызывает check(AsyncUpdateTaskState == EAsyncUpdateTaskState::Started)
314   Записывает в AsyncUpdateTaskState значение EAsyncUpdateTaskState::None
315   Записывает в AsyncUpdateStreamingStateTask значение UE::Tasks::TTask<void>()
316   Вызывает AsyncTaskCurrentState.Reset()
317   Вызывает AsyncTaskTargetState.Reset()
320 Вызывает check(AsyncUpdateTaskState == EAsyncUpdateTaskState::None)
323 Если (bCriticalPerformanceRequestedBlockTillOnWorld && IsInBlockTillLevelStreamingCompleted())
325   Записывает в bCriticalPerformanceRequestedBlockTillOnWorld значение false
326   Записывает в CriticalPerformanceBlockTillLevelStreamingCompletedEpoch значение World->GetBlockTillLevelStreamingCompletedEpoch()
329 Объявляет — const bool bIsServer = WorldPartition->IsServer();
330 Объявляет — const bool bCanStream = WorldPartition->CanStream();
333 Если (bIsServer && bCanStream && bLastUpdateCompletedLoadingAndActivation && !WorldPartition->IsServerStreamingEnabled() && (ServerStreamingEnabledEpoch == ComputeServerStreamingEnabledEpoch()) && (ServerStreamingStateEpoch == WorldPartition->GetStreamingStateEpoch()))
340   Завершает вызов без значения
343 Объявляет — const bool bForceFrameUpdate = (UWorldPartitionStreamingPolicy::ForceUpdateFrameCount > 0) ? ((UpdateStreamingStateCounter % UWorldPartitionStreamingPolicy::ForceUpdateFrameCount) == 0) : false;
344 Объявляет — const bool bCanOptimizeUpdate = WorldPartition->RuntimeHash && bCanStream && !bForceFrameUpdate && // We guarantee to update every N frame to force some internal updates like UpdateStreamingPerformance IsUpdateStreamingOptimEnabled() && // Check CVars to see if optimization is enabled bLastUpdateCompletedLoadingAndActivation && // Don't optimize if last frame didn't process all cells to load/activate !IsInBlockTillLevelStreamingCompleted() && // Don't optimize when inside UWorld::BlockTillLevelStreamingCompleted CurrentState.ActivatedCells.GetPendingAddToWorldCells().IsEmpty();
354 Вызывает UpdateStreamingSources(bCanOptimizeUpdate)
357 Объявляет — const bool bIsDedicatedServer = (World->GetNetMode() == NM_DedicatedServer);
358 Объявляет — const bool bCanUpdateAsync = UWorldPartitionStreamingPolicy::IsAsyncUpdateStreamingStateEnabled && !bIsDedicatedServer && bCanStream && WorldPartition->IsInitialized() && !IsInBlockTillLevelStreamingCompleted();
361 Объявляет — const uint32 NewUpdateStreamingHash = ComputeUpdateStreamingHash(bCanOptimizeUpdate);
362 Объявляет — const bool bIsUpdateStreamingHashIdentical = NewUpdateStreamingHash && (UpdateStreamingHash == NewUpdateStreamingHash);
363 Записывает в AsyncShouldSkipUpdateCounter значение (bIsUpdateStreamingHashIdentical && bCanUpdateAsync) ? (AsyncShouldSkipUpdateCounter + 1) : 0
365 Объявляет — const bool bShouldSkipUpdate = bIsUpdateStreamingHashIdentical && (!bCanUpdateAsync || (AsyncShouldSkipUpdateCounter >= 2));
366 Если (bShouldSkipUpdate)
368   Завершает вызов без значения
372 Записывает в UpdateStreamingHash значение NewUpdateStreamingHash
375 Если (bCanUpdateAsync)
380   Записывает в AsyncUpdateTaskState значение EAsyncUpdateTaskState::Pending
382 Иначе
384   Вызывает TargetState.Reset()
385   Вызывает UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal(FUpdateStreamingStateParams(this, CurrentState), TargetState)
386   Вызывает PostUpdateStreamingStateInternal_GameThread(TargetState)
```

<a id="sym-1364024"></a>

## UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 390 · function

```
void UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal(const FUpdateStreamingStateParams & InParams,FWorldPartitionUpdateStreamingTargetState & OutTargetState)
```

AST с фрагментами · строки 390–692

```
392 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal)
394 Записывает в OutTargetState.bUpdateServerEpoch значение false
396 Вызывает check(InParams.FrameActivateCells.IsEmpty())
397 Вызывает check(InParams.FrameLoadCells.IsEmpty())
398 Вызывает check(InParams.FrameAnalysePerformanceCells.IsEmpty())
399 Вызывает check(OutTargetState.IsEmpty())
401 Объявляет — FWorldPartitionStreamingContext Context(InParams.DataLayersLogicOperator, InParams.GetWorldDataLayersEffectiveStates(), InParams.PolicyUpdateStreamingStateEpoch #if WITH_EDITOR , InParams.DynamicLoadingRangeScales #endif // WITH_EDITOR );
407 Операция — ON_SCOPE_EXIT { // Reset frame cells to avoid reallocation at every Update call InParams.FrameActivateCells.Reset()
411 Вызывает InParams.FrameLoadCells.Reset()
412 Вызывает InParams.FrameAnalysePerformanceCells.Reset()
```

<a id="sym-1364025"></a>

## UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal::__anonbe68ef450302

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 425 · function

```
UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal::__anonbe68ef450302(const UWorldPartitionRuntimeCell* Cell, EStreamingSourceTargetState SourceTargetState)
```

Лямбда AST · строки 425–438

```
424 Захват лямбды — [&InParams]
426 Выбор ветви — switch (SourceTargetState)
428   Ветка EStreamingSourceTargetState::Loaded
429     Вызывает InParams.FrameLoadCells.Add(Cell)
430     Выходит из ближайшего цикла или switch — break;
431   Ветка EStreamingSourceTargetState::Activated
432     Вызывает InParams.FrameActivateCells.Add(Cell)
433     Выходит из ближайшего цикла или switch — break;
434   Ветка default
435     Вызывает check(0)
437 Возвращает true
```

<a id="sym-1364026"></a>

## UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal::__anonbe68ef450402

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 452 · function

```
UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal::__anonbe68ef450402(const UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 452–454

```
451 Захват лямбды — [&InParams]
453 Возвращает !Cell->HasDataLayers() || !Cell->HasAnyDataLayer(InParams.ServerDisallowedStreamingOutDataLayers)
```

<a id="sym-1364027"></a>

## UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal::__anonbe68ef450502

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 457 · function

```
UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal::__anonbe68ef450502(const UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 457–493

```
456 Захват лямбды — [&InParams, &Context, CanServerDeactivateOrUnloadDataLayerCell]
459 Если (!CanServerDeactivateOrUnloadDataLayerCell(Cell))
462   Если (InParams.CurrentState.ActivatedCells.Contains(Cell))
464     Вызывает InParams.FrameActivateCells.Add(Cell)
465     Завершает вызов без значения
467   Иначе
471     Объявляет — const bool bIsAnActivatedDataLayerCell = Cell->HasDataLayers() && (Cell->GetCellEffectiveWantedState(Context) == EDataLayerRuntimeState::Activated);
472     Если (InParams.CurrentState.LoadedCells.Contains(Cell) && !bIsAnActivatedDataLayerCell)
474       Вызывает InParams.FrameLoadCells.Add(Cell)
475       Завершает вызов без значения
480 Выбор ветви — switch (Cell->GetCellEffectiveWantedState(Context))
482   Ветка EDataLayerRuntimeState::Loaded
483     Вызывает InParams.FrameLoadCells.Add(Cell)
484     Выходит из ближайшего цикла или switch — break;
485   Ветка EDataLayerRuntimeState::Activated
486     Вызывает InParams.FrameActivateCells.Add(Cell)
487     Выходит из ближайшего цикла или switch — break;
488   Ветка EDataLayerRuntimeState::Unloaded
489     Выходит из ближайшего цикла или switch — break;
490   Ветка default
491     Вызывает checkNoEntry()
```

<a id="sym-1364028"></a>

## UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal::__anonbe68ef450602

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 500 · function

```
UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal::__anonbe68ef450602(const UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 500–503

```
499 Захват лямбды — [&AddServerFrameCell]
501 Вызывает AddServerFrameCell(Cell)
502 Возвращает true
```

<a id="sym-1364029"></a>

## UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal::__anonbe68ef450702

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 523 · function

```
UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal::__anonbe68ef450702(const UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 523–538

```
522 Захват лямбды — [&InParams, &OutTargetState, &ServerClientsVisibleLevelNames]
524 Вызывает check(InParams.bIsServer)
525 Если (Cell->ShouldServerWaitForClientLevelVisibility())
527   Если (ULevel* Level = Cell->GetLevel())
529     Если (ServerClientsVisibleLevelNames.Contains(Level->GetPackage()->GetFName()))
531       Вызывает UE_CLOGF(OutTargetState.bUpdateServerEpoch, LogWorldPartition, Verbose, "Server epoch update delayed by client visibility")
532       Записывает в OutTargetState.bUpdateServerEpoch значение false
533       Возвращает true
537 Возвращает false
```

<a id="sym-1364030"></a>

## UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal::__anonbe68ef450802

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 541 · function

```
UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal::__anonbe68ef450802(const UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 541–543

```
540 Захват лямбды — []
542 Возвращает Cell->GetIsHLOD() && !UWorldPartitionHLODRuntimeSubsystem::IsHLODEnabled()
```

<a id="sym-1364031"></a>

## UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal::__anonbe68ef450902

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 546 · function

```
UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal::__anonbe68ef450902(const UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 546–549

```
545 Захват лямбды — [&InParams]
548 Возвращает !InParams.bIsServer && InParams.bIsBlockingCausedByBadStreamingPerformance && !Cell->GetBlockOnSlowLoading()
```

<a id="sym-1364032"></a>

## UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal::__anonbe68ef450a02

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 629 · function

```
UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal::__anonbe68ef450a02(const TSet<TObjectPtr<const UWorldPartitionRuntimeCell>>& InCells)
```

Лямбда AST · строки 629–640

```
628 Захват лямбды — [&InParams, &OutTargetState, ShouldWaitForClientVisibility]
630 Перебор — for (const UWorldPartitionRuntimeCell* Cell : InCells)
632   Если (!InParams.FrameActivateCells.Contains(Cell) && !InParams.FrameLoadCells.Contains(Cell))
634     Если (!InParams.bCanStream || !InParams.bIsServer || !ShouldWaitForClientVisibility(Cell))
636       Вызывает OutTargetState.ToUnloadCells.Add(Cell)
```

<a id="sym-1364033"></a>

## UWorldPartitionStreamingPolicy::PostUpdateStreamingStateInternal_GameThread

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 694 · function

```
void UWorldPartitionStreamingPolicy::PostUpdateStreamingStateInternal_GameThread(FWorldPartitionUpdateStreamingTargetState & InOutTargetState)
```

AST · строки 694–747

```
696 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionStreamingPolicy::PostUpdateStreamingStateInternal_GameThread)
698 Вызывает check(IsInGameThread())
701 Если (!InOutTargetState.ToUnloadCells.IsEmpty())
703   Вызывает SetCellsStateToUnloaded(InOutTargetState.ToUnloadCells)
704   Вызывает InOutTargetState.ToUnloadCells.Reset()
707 Объявляет — const bool bIsServer = WorldPartition->IsServer();
708 Вызывает check(bIsServer || InOutTargetState.ToDeactivateCells.IsEmpty())
709 Если (bIsServer)
711   Если (!InOutTargetState.ToDeactivateCells.IsEmpty())
719     Перебор — for (const UWorldPartitionRuntimeCell* ServerCellToDeactivate : InOutTargetState.ToDeactivateCells)
721       Объявляет — int32 DummyMaxCellToLoad = 0;
722       Вызывает SetCellStateToLoaded(ServerCellToDeactivate, DummyMaxCellToLoad)
724     Вызывает InOutTargetState.ToDeactivateCells.Reset()
728   Если (InOutTargetState.bUpdateServerEpoch)
730     Записывает в ServerStreamingStateEpoch значение WorldPartition->GetStreamingStateEpoch()
731     Записывает в ServerStreamingEnabledEpoch значение ComputeServerStreamingEnabledEpoch()
732     Вызывает UE_LOGF(LogWorldPartition, Verbose, "Server epoch updated")
734   Иначе
738     Записывает в UpdateStreamingHash значение 0
743 Вызывает UpdateStreamingPerformance(InOutTargetState.StreamingPerformance, InOutTargetState.bBlockOnSlowStreaming)
746 Вызывает UE_TRACE_WP_STREAMING_CONTAINER_PRIORITIES(GetWorld(), InOutTargetState.DeferredPriorityTraceData)
```

<a id="sym-1364034"></a>

## UWorldPartitionStreamingPolicy::OnPreChangeStreamingContent

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 749 · function

```
void UWorldPartitionStreamingPolicy::OnPreChangeStreamingContent()
```

Передаёт управление WaitForAsyncUpdateStreamingState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 749–752

```
751 Вызывает WaitForAsyncUpdateStreamingState()
```

<a id="sym-1364035"></a>

## UWorldPartitionStreamingPolicy::WaitForAsyncUpdateStreamingState

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 754 · function

```
bool UWorldPartitionStreamingPolicy::WaitForAsyncUpdateStreamingState()
```

AST · строки 754–769

```
756 Если (AsyncUpdateStreamingStateTask.IsValid())
758   Вызывает check(AsyncUpdateTaskState == EAsyncUpdateTaskState::Started)
760   Если (!AsyncUpdateStreamingStateTask.IsCompleted())
762     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_WorldPartitionStreamingPolicy_WaitForAsyncUpdateStreamingState)
763     Вызывает AsyncUpdateStreamingStateTask.Wait()
764     Вызывает check(AsyncUpdateStreamingStateTask.IsCompleted())
766   Возвращает true
768 Возвращает false
```

<a id="sym-1364036"></a>

## UWorldPartitionStreamingPolicy::OnStreamingStateUpdated

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 771 · function

```
void UWorldPartitionStreamingPolicy::OnStreamingStateUpdated()
```

AST · строки 771–817

```
773 Если (AsyncUpdateTaskState == EAsyncUpdateTaskState::Pending)
795   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionStreamingPolicy::OnStreamingStateUpdated)
798   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionStreamingPolicy::PrepareAsyncTaskPayloads)
799   Вызывает AsyncTaskCurrentState.CopyFrom(CurrentState)
800   Вызывает check(AsyncTaskTargetState.IsEmpty())
804   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionStreamingPolicy::CreateAndDispatchAsyncTasks)
805   Объявляет — FUpdateStreamingStateParams InputParams = FUpdateStreamingStateParams(this, AsyncTaskCurrentState).SetRequiredWorldDataLayersEffectiveStatesCopy(true);
806   Записывает в AsyncUpdateStreamingStateTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [InputParams = MoveTemp(InputParams), this]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_WorldPartitionStreamingPolicy_AsyncUpdateStreamingState); FGCScopeGuard GCGuard; UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal(InputParams, AsyncTaskTargetState); }, UE::Tasks::ETaskPriority::Normal)
814   Записывает в AsyncUpdateTaskState значение EAsyncUpdateTaskState::Started
```

<a id="sym-1364037"></a>

## UWorldPartitionStreamingPolicy::OnStreamingStateUpdated::__anonbe68ef450b02

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 807 · function

```
UWorldPartitionStreamingPolicy::OnStreamingStateUpdated::__anonbe68ef450b02()
```

Лямбда AST · строки 807–813

```
806 Захват лямбды — [InputParams = MoveTemp(InputParams), this]
808 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_WorldPartitionStreamingPolicy_AsyncUpdateStreamingState)
810 Объявляет — FGCScopeGuard GCGuard;
811 Вызывает UWorldPartitionStreamingPolicy::UpdateStreamingStateInternal(InputParams, AsyncTaskTargetState)
```

<a id="sym-1364038"></a>

## UWorldPartitionStreamingPolicy::UpdateDebugCellsStreamingPriority

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 820 · function

```
void UWorldPartitionStreamingPolicy::UpdateDebugCellsStreamingPriority(const TSet<const UWorldPartitionRuntimeCell * > & InActivateStreamingCells,const TSet<const UWorldPartitionRuntimeCell * > & InLoadStreamingCells,bool bInShouldMergeStreamingSourceInfo,TArray<TPair<FGuid,float>> * OutTraceData)
```

AST · строки 820–865

```
824 Объявляет — const bool bIsDebugStreamingPriorityShown = FWorldPartitionDebugHelper::IsRuntimeSpatialHashCellStreamingPriorityShown();
825 Если (bIsDebugStreamingPriorityShown || OutTraceData)
827   Объявляет — TArray<const UWorldPartitionRuntimeCell*> Cells = InActivateStreamingCells.Array();
828   Вызывает Cells.Append(InLoadStreamingCells.Array())
830   Если (bInShouldMergeStreamingSourceInfo)
832     Перебор — for (const UWorldPartitionRuntimeCell* Cell : Cells)
834       Вызывает Cell->MergeStreamingSourceInfo()
838   Если (Cells.Num() > 1)
840     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SortStreamingCellsByImportance)
841     Вызывает Algo::Sort(Cells, [](const UWorldPartitionRuntimeCell* CellA, const UWorldPartitionRuntimeCell* CellB) { return CellA->SortCompare(CellB) < 0; })
844   Объявляет — const int32 CellCount = Cells.Num();
845   Если (OutTraceData)
847     Вызывает OutTraceData->Reset()
848     Вызывает OutTraceData->Reserve(CellCount)
851   Объявляет — int32 CellPrio = 0;
852   Перебор — for (const UWorldPartitionRuntimeCell* SortedCell : Cells)
854     Объявляет — const float NormalizedPriority = float(CellPrio++) / CellCount;
855     Если (bIsDebugStreamingPriorityShown)
857       Вызывает const_cast<UWorldPartitionRuntimeCell*>(SortedCell)->SetDebugStreamingPriority(NormalizedPriority)
859     Если (OutTraceData)
861       Вызывает OutTraceData->Emplace(SortedCell->GetGuid(), NormalizedPriority)
```

<a id="sym-1364039"></a>

## UWorldPartitionStreamingPolicy::UpdateDebugCellsStreamingPriority::__anonbe68ef450c02

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 841 · function

```
UWorldPartitionStreamingPolicy::UpdateDebugCellsStreamingPriority::__anonbe68ef450c02(const UWorldPartitionRuntimeCell* CellA, const UWorldPartitionRuntimeCell* CellB)
```

Лямбда AST · строки 841–841

```
841 Захват лямбды — []
841 Возвращает CellA->SortCompare(CellB) < 0
```

<a id="sym-1364040"></a>

## UWorldPartitionStreamingPolicy::UpdateStreamingPerformance

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 868 · function

```
void UWorldPartitionStreamingPolicy::UpdateStreamingPerformance(EWorldPartitionStreamingPerformance NewStreamingPerformance,bool bBlockOnSlowStreaming)
```

AST · строки 868–924

```
870 Вызывает check(IsInGameThread())
872 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionStreamingPolicy::UpdateStreamingPerformance)
873 Объявляет — UWorld* World = GetWorld();
875 Если (CurrentStreamingPerformance >= EWorldPartitionStreamingPerformance::Critical && IsInBlockTillLevelStreamingCompleted())
877   Ветка препроцессора — #if !UE_BUILD_SHIPPING
878     Записывает в OnScreenMessageStartTime значение FPlatformTime::Seconds()
882 Если (WorldPartition->RuntimeHash)
884   Если (CurrentStreamingPerformance != NewStreamingPerformance)
886     Вызывает UE_LOGF(LogWorldPartition, Log, "Streaming performance changed: %ls -> %ls", *StaticEnum<EWorldPartitionStreamingPerformance>()->GetDisplayNameTextByValue((int64)CurrentStreamingPerformance).ToString(), *StaticEnum<EWorldPartitionStreamingPerformance>()->GetDisplayNameTextByValue((int64)NewStreamingPerformance).ToString())
890     Записывает в CurrentStreamingPerformance значение NewStreamingPerformance
892   Если (bCurrentBlockOnSlowStreaming != bBlockOnSlowStreaming)
894     Записывает в bCurrentBlockOnSlowStreaming значение bBlockOnSlowStreaming
898 Ветка препроцессора — #if !UE_BUILD_SHIPPING
899   Если (CurrentStreamingPerformance != EWorldPartitionStreamingPerformance::Good)
901     Если (bOnScreenMessageShouldBlock || GDisplayStreamingPerformanceForNonBlockingStreaming)
904       Записывает в OnScreenMessageStartTime значение FPlatformTime::Seconds()
905       Записывает в OnScreenMessageStreamingPerformance значение CurrentStreamingPerformance
906       Записывает в bOnScreenMessageShouldBlock значение bBlockOnSlowStreaming
911 Если (CurrentStreamingPerformance >= EWorldPartitionStreamingPerformance::Critical && bCurrentBlockOnSlowStreaming)
913   Объявляет — const bool bIsServer = WorldPartition->IsServer();
914   Объявляет — const bool bIsServerStreamingEnabled = WorldPartition->IsServerStreamingEnabled();
915   Объявляет — const bool bCanBlockOnSlowStreaming = GBlockOnSlowStreaming && (!bIsServer || bIsServerStreamingEnabled);
918   Если (bCanBlockOnSlowStreaming && !IsInBlockTillLevelStreamingCompleted())
920     Записывает в World->bRequestedBlockOnAsyncLoading значение true
921     Записывает в bCriticalPerformanceRequestedBlockTillOnWorld значение true
```

<a id="sym-1364041"></a>

## UWorldPartitionStreamingPolicy::GetOnScreenMessages

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 927 · function

```
void UWorldPartitionStreamingPolicy::GetOnScreenMessages(FCoreDelegates::FSeverityMessageMap & OutMessages)
```

AST · строки 927–952

```
930 Объявляет — double DisplayTime = FPlatformTime::Seconds() - OnScreenMessageStartTime;
931 Если (DisplayTime < 2.0)
933   Выбор ветви — switch (OnScreenMessageStreamingPerformance)
935     Ветка EWorldPartitionStreamingPerformance::Immediate
936       Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Error, FText::Format(LOCTEXT("WPStreamingImmediate", "[Immediate] WorldPartition Streaming Performance [Blocking:{0}]"), bOnScreenMessageShouldBlock ? LOCTEXT("True", "True") : LOCTEXT("False", "False")))
937       Выходит из ближайшего цикла или switch — break;
938     Ветка EWorldPartitionStreamingPerformance::Critical
939       Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Error, FText::Format(LOCTEXT("WPStreamingCritical", "[Critical] WorldPartition Streaming Performance [Blocking:{0}]"), bOnScreenMessageShouldBlock ? LOCTEXT("True", "True") : LOCTEXT("False", "False")))
940       Выходит из ближайшего цикла или switch — break;
941     Ветка EWorldPartitionStreamingPerformance::Slow
942       Вызывает OutMessages.Add(FCoreDelegates::EOnScreenMessageSeverity::Warning, FText::Format(LOCTEXT("WPStreamingWarning", "[Slow] WorldPartition Streaming Performance [Blocking:{0}]"), bOnScreenMessageShouldBlock ? LOCTEXT("True", "True") : LOCTEXT("False", "False")))
943       Выходит из ближайшего цикла или switch — break;
944     Ветка default
945       Выходит из ближайшего цикла или switch — break;
948 Иначе
950   Записывает в OnScreenMessageStreamingPerformance значение EWorldPartitionStreamingPerformance::Good
```

<a id="sym-1364042"></a>

## UWorldPartitionStreamingPolicy::GetCellsToUpdate

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 955 · function

```
void UWorldPartitionStreamingPolicy::GetCellsToUpdate(TArray<const UWorldPartitionRuntimeCell * > & OutToLoadCells,TArray<const UWorldPartitionRuntimeCell * > & OutToActivateCells)
```

AST · строки 955–961

```
957 Вызывает check(IsInGameThread())
959 Вызывает OutToLoadCells.Append(TargetState.ToLoadCells)
960 Вызывает OutToActivateCells.Append(TargetState.ToActivateCells)
```

<a id="sym-1364043"></a>

## UWorldPartitionStreamingPolicy::GetCellsToReprioritize

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 963 · function

```
void UWorldPartitionStreamingPolicy::GetCellsToReprioritize(TArray<const UWorldPartitionRuntimeCell * > & OutToReprioritizeLoadCells,TArray<const UWorldPartitionRuntimeCell * > & OutToReprioritizeActivateCells)
```

AST · строки 963–979

```
965 Вызывает check(IsInGameThread())
967 Перебор — for (const UWorldPartitionRuntimeCell* Cell : CurrentState.LoadedCells)
969   Если (!Cell->GetLevel())
971     Вызывает OutToReprioritizeLoadCells.Add(Cell)
975 Перебор — for (const UWorldPartitionRuntimeCell* Cell : CurrentState.ActivatedCells.GetPendingAddToWorldCells())
977   Вызывает OutToReprioritizeActivateCells.Add(Cell)
```

<a id="sym-1364044"></a>

## UWorldPartitionStreamingPolicy::SetCellStateToLoaded

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 981 · function

```
void UWorldPartitionStreamingPolicy::SetCellStateToLoaded(const UWorldPartitionRuntimeCell * InCell,int32 & InOutMaxCellsToLoad)
```

AST · строки 981–1011

```
983 Вызывает check(IsInGameThread())
985 Объявляет — bool bLoadCell = false;
986 Если (CurrentState.ActivatedCells.Contains(InCell))
988   Вызывает InCell->Deactivate()
989   Вызывает CurrentState.ActivatedCells.Remove(InCell)
990   Записывает в bLoadCell значение true
992 Иначе
992   Если (WorldPartition->IsStreamingInEnabled())
994     Если (InOutMaxCellsToLoad > 0)
996       Вызывает InCell->Load()
997       Записывает в bLoadCell значение true
998       Если (!InCell->IsAlwaysLoaded())
1000         Операция — --InOutMaxCellsToLoad
1005 Если (bLoadCell)
1007   Вызывает UE_LOGF(LogWorldPartition, Verbose, "UWorldPartitionStreamingPolicy::SetCellStateToLoaded %ls", *InCell->GetName())
1008   Вызывает CurrentState.LoadedCells.Add(InCell)
1009   Операция — ++ProcessedToLoadCells
```

<a id="sym-1364045"></a>

## UWorldPartitionStreamingPolicy::SetCellStateToActivated

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1013 · function

```
void UWorldPartitionStreamingPolicy::SetCellStateToActivated(const UWorldPartitionRuntimeCell * InCell,int32 & InOutMaxCellsToLoad)
```

AST · строки 1013–1044

```
1015 Вызывает check(IsInGameThread())
1017 Если (!WorldPartition->IsStreamingInEnabled())
1019   Завершает вызов без значения
1022 Объявляет — bool bActivateCell = false;
1023 Если (CurrentState.LoadedCells.Contains(InCell))
1025   Вызывает CurrentState.LoadedCells.Remove(InCell)
1026   Записывает в bActivateCell значение true
1028 Иначе
1028   Если (InOutMaxCellsToLoad > 0)
1030     Если (!InCell->IsAlwaysLoaded())
1032       Операция — --InOutMaxCellsToLoad
1034     Записывает в bActivateCell значение true
1037 Если (bActivateCell)
1039   Вызывает UE_LOGF(LogWorldPartition, Verbose, "UWorldPartitionStreamingPolicy::SetCellStateToActivated %ls", *InCell->GetName())
1040   Вызывает CurrentState.ActivatedCells.Add(InCell)
1041   Вызывает InCell->Activate()
1042   Операция — ++ProcessedToActivateCells
```

<a id="sym-1364046"></a>

## UWorldPartitionStreamingPolicy::SetCellsStateToUnloaded

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1046 · function

```
void UWorldPartitionStreamingPolicy::SetCellsStateToUnloaded(const TArray<TObjectPtr<const UWorldPartitionRuntimeCell>> & InToUnloadCells)
```

AST · строки 1046–1060

```
1048 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionStreamingPolicy::SetCellsStateToUnloaded)
1050 Перебор — for (const UWorldPartitionRuntimeCell* Cell : InToUnloadCells)
1052   Если (Cell->CanUnload())
1054     Вызывает UE_LOGF(LogWorldPartition, Verbose, "UWorldPartitionStreamingPolicy::UnloadCells %ls", *Cell->GetName())
1055     Вызывает Cell->Unload()
1056     Вызывает CurrentState.ActivatedCells.Remove(Cell)
1057     Вызывает CurrentState.LoadedCells.Remove(Cell)
```

<a id="sym-1364047"></a>

## UWorldPartitionStreamingPolicy::CanAddCellToWorld

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1062 · function

```
bool UWorldPartitionStreamingPolicy::CanAddCellToWorld(const UWorldPartitionRuntimeCell * InCell) const
```

AST · строки 1062–1083

```
1064 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionStreamingPolicy::CanAddCellToWorld)
1066 Вызывает check(InCell)
1067 Вызывает check(WorldPartition->IsInitialized())
1070 Если (WorldPartition->IsServer())
1072   Возвращает true
1076 Если (!IsInBlockTillLevelStreamingCompleted(/*bIsCausedByBadStreamingPerformance*/true))
1078   Возвращает true
1082 Возвращает InCell->GetBlockOnSlowLoading()
```

<a id="sym-1364048"></a>

## UWorldPartitionStreamingPolicy::IsStreamingCompleted

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1085 · function

```
bool UWorldPartitionStreamingPolicy::IsStreamingCompleted(const TArray<FWorldPartitionStreamingSource> * InStreamingSources) const
```

AST · строки 1085–1157

```
1087 Объявляет — const UWorld* World = GetWorld();
1088 Вызывает check(World)
1089 Вызывает check(World->IsGameWorld())
1090 Объявляет — const UDataLayerManager* DataLayerManager = WorldPartition->GetDataLayerManager();
1091 Объявляет — const bool bTestProvidedStreamingSource = !!InStreamingSources;
1095 Объявляет — const bool bExactState = false;
1100 Объявляет — TArray<FWorldPartitionStreamingQuerySource> QuerySources;
1101 Объявляет — FWorldPartitionStreamingQuerySource& QuerySource = QuerySources.Emplace_GetRef();
1102 Записывает в QuerySource.bSpatialQuery значение false
1103 Записывает в QuerySource.bDataLayersOnly значение false
1104 Записывает в QuerySource.DataLayers значение DataLayerManager->GetEffectiveActiveDataLayerNames().Array()
1105 Если (!IsStreamingCompleted(EWorldPartitionRuntimeCellState::Activated, QuerySources, bExactState))
1107   Возвращает false
1111 Если (!DataLayerManager->GetEffectiveLoadedDataLayerNames().IsEmpty())
1113   Записывает в QuerySource.bDataLayersOnly значение true
1114   Записывает в QuerySource.DataLayers значение DataLayerManager->GetEffectiveLoadedDataLayerNames().Array()
1115   Если (!IsStreamingCompleted(EWorldPartitionRuntimeCellState::Loaded, QuerySources, bExactState))
1117     Возвращает false
1124 Вызывает check(WorldPartition->RuntimeHash->bQueryNonSpatialCells)
1125 Объявляет — TGuardValue<bool> QueryNonSpatialCells(WorldPartition->RuntimeHash->bQueryNonSpatialCells, false);
1126 Объявляет — TArrayView<const FWorldPartitionStreamingSource> QueriedStreamingSources = bTestProvidedStreamingSource ? *InStreamingSources : CurrentState.StreamingSources;
1127 Перебор — for (const FWorldPartitionStreamingSource& StreamingSource : QueriedStreamingSources)
1130   Объявляет — TArray<FWorldPartitionStreamingQuerySource> QuerySources;
1131   Объявляет — FWorldPartitionStreamingQuerySource& QuerySource = QuerySources.Emplace_GetRef();
1132   Записывает в QuerySource.bSpatialQuery значение true
1133   Записывает в QuerySource.Location значение StreamingSource.Location
1134   Записывает в QuerySource.Rotation значение StreamingSource.Rotation
1135   Записывает в QuerySource.TargetBehavior значение StreamingSource.TargetBehavior
1136   Записывает в QuerySource.TargetGrids значение StreamingSource.TargetGrids
1137   Записывает в QuerySource.Shapes значение StreamingSource.Shapes
1138   Записывает в QuerySource.bUseGridLoadingRange значение true
1139   Записывает в QuerySource.Radius значение 0.f
1140   Записывает в QuerySource.bDataLayersOnly значение false
1142   Записывает в QuerySource.DataLayers значение DataLayerManager->GetEffectiveActiveDataLayerNames().Array()
1143   Если (StreamingSource.TargetState == EStreamingSourceTargetState::Loaded)
1145     Вызывает QuerySource.DataLayers.Append(DataLayerManager->GetEffectiveLoadedDataLayerNames().Array())
1149   Объявляет — const EWorldPartitionRuntimeCellState QueryState = (StreamingSource.TargetState == EStreamingSourceTargetState::Loaded) ? EWorldPartitionRuntimeCellState::Loaded : EWorldPartitionRuntimeCellState::Activated;
1150   Если (!IsStreamingCompleted(QueryState, QuerySources, bExactState))
1152     Возвращает false
1156 Возвращает true
```

<a id="sym-1364049"></a>

## UWorldPartitionStreamingPolicy::IsStreamingCompleted

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1159 · function

```
bool UWorldPartitionStreamingPolicy::IsStreamingCompleted(EWorldPartitionRuntimeCellState QueryState,const TArray<FWorldPartitionStreamingQuerySource> & QuerySources,bool bExactState) const
```

AST · строки 1159–1226

```
1161 Объявляет — const FWorldPartitionStreamingContext StreamingContext = FWorldPartitionStreamingContext::Create(GetTypedOuter<UWorld>());
1162 Объявляет — const UDataLayerManager* DataLayerManager = WorldPartition->GetDataLayerManager();
1163 Объявляет — const bool bIsHLODEnabled = UWorldPartitionHLODRuntimeSubsystem::IsHLODEnabled();
1165 Объявляет — bool bResult = true;
1166 Перебор — for (const FWorldPartitionStreamingQuerySource& QuerySource : QuerySources)
1169   Объявляет — bool bAreQueryDLsInTargetState = true;
1170   Перебор — for (const FName& QueryDataLayer : QuerySource.DataLayers)
1172     Объявляет — EDataLayerRuntimeState QueryDataLayerState = StreamingContext.GetDataLayerEffectiveRuntimeState(QueryDataLayer);
1173     Если ((QueryDataLayerState != QueryState) && (bExactState || QueryDataLayerState < QueryState))
1175       Записывает в bAreQueryDLsInTargetState значение false
1176       Выходит из ближайшего цикла или switch — break;
1180   Вызывает WorldPartition->RuntimeHash->ForEachStreamingCellsQuery(QuerySource, [QuerySource, QueryState, bExactState, bIsHLODEnabled, DataLayerManager, bAreQueryDLsInTargetState, &StreamingContext, &bResult](const UWorldPartitionRuntimeCell* Cell) { const EWorldPartitionRuntimeCellState CellState = Cell->GetCurrentState(); if (CellState != QueryState) { bool bSkipCell = false; // Don't consider HLOD cells if HLODs are disabled.
				if (!bIsHLODEnabled)
				{
					bSkipCell = Cell->GetIsHLOD();
				}

				// Don't consider Custom HLOD Placeholder cells as they have no level streaming object if (!bSkipCell && Cell->GetIsCustomHLODPlaceholderCell()) { bSkipCell = true; } if (!bSkipCell && Cell->HasDataLayers()) { if (!bAreQueryDLsInTargetState) { bResult = false; return false; } // Because we already validated that the queried data layers are in the proper effective state // if the cell wanted state is not in the proper queried state, it's because of unquerried cell data layer states. // In this case, we must ignore the cell. const EDataLayerRuntimeState CellWantedState = Cell->GetCellEffectiveWantedState(StreamingContext); bSkipCell = ((CellWantedState != QueryState) && (bExactState || CellWantedState < QueryState)); } if (!bSkipCell && (bExactState || CellState < QueryState)) { bResult = false; return false; } } return true; })
1225 Возвращает bResult
```

<a id="sym-1364050"></a>

## UWorldPartitionStreamingPolicy::IsStreamingCompleted::__anonbe68ef450d02

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1181 · function

```
UWorldPartitionStreamingPolicy::IsStreamingCompleted::__anonbe68ef450d02(const UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 1181–1223

```
1180 Захват лямбды — [QuerySource, QueryState, bExactState, bIsHLODEnabled, DataLayerManager, bAreQueryDLsInTargetState, &StreamingContext, &bResult]
1182 Объявляет — const EWorldPartitionRuntimeCellState CellState = Cell->GetCurrentState();
1184 Если (CellState != QueryState)
1186   Объявляет — bool bSkipCell = false;
1189   Если (!bIsHLODEnabled)
1191     Записывает в bSkipCell значение Cell->GetIsHLOD()
1195   Если (!bSkipCell && Cell->GetIsCustomHLODPlaceholderCell())
1197     Записывает в bSkipCell значение true
1200   Если (!bSkipCell && Cell->HasDataLayers())
1202     Если (!bAreQueryDLsInTargetState)
1204       Записывает в bResult значение false
1205       Возвращает false
1211     Объявляет — const EDataLayerRuntimeState CellWantedState = Cell->GetCellEffectiveWantedState(StreamingContext);
1212     Записывает в bSkipCell значение ((CellWantedState != QueryState) && (bExactState || CellWantedState < QueryState))
1215   Если (!bSkipCell && (bExactState || CellState < QueryState))
1217     Записывает в bResult значение false
1218     Возвращает false
1222 Возвращает true
```

<a id="sym-1364051"></a>

## UWorldPartitionStreamingPolicy::DrawRuntimeHash2D

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1228 · function

```
bool UWorldPartitionStreamingPolicy::DrawRuntimeHash2D(FWorldPartitionDraw2DContext & DrawContext)
```

AST · строки 1228–1235

```
1230 Если (CurrentState.StreamingSources.Num() > 0 && WorldPartition->RuntimeHash)
1232   Возвращает WorldPartition->RuntimeHash->Draw2D(DrawContext)
1234 Возвращает false
```

<a id="sym-1364052"></a>

## UWorldPartitionStreamingPolicy::DrawRuntimeHash3D

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1237 · function

```
void UWorldPartitionStreamingPolicy::DrawRuntimeHash3D()
```

AST · строки 1237–1243

```
1239 Если (WorldPartition->IsInitialized() && WorldPartition->RuntimeHash)
1241   Вызывает WorldPartition->RuntimeHash->Draw3D(CurrentState.StreamingSources)
```

<a id="sym-1364053"></a>

## UWorldPartitionStreamingPolicy::OnCellShown

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1245 · function

```
void UWorldPartitionStreamingPolicy::OnCellShown(const UWorldPartitionRuntimeCell * InCell)
```

Передаёт управление CurrentState.ActivatedCells.OnAddedToWorld с аргументами InCell. Сам вызов записан как отдельная инструкция.

AST · строки 1245–1248

```
1247 Вызывает CurrentState.ActivatedCells.OnAddedToWorld(InCell)
```

<a id="sym-1364054"></a>

## UWorldPartitionStreamingPolicy::OnCellHidden

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1250 · function

```
void UWorldPartitionStreamingPolicy::OnCellHidden(const UWorldPartitionRuntimeCell * InCell)
```

Передаёт управление CurrentState.ActivatedCells.OnRemovedFromWorld с аргументами InCell. Сам вызов записан как отдельная инструкция.

AST · строки 1250–1253

```
1252 Вызывает CurrentState.ActivatedCells.OnRemovedFromWorld(InCell)
```

<a id="sym-1364055"></a>

## FActivatedCells::Add

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1255 · function

```
void FActivatedCells::Add(const UWorldPartitionRuntimeCell * InCell)
```

AST · строки 1255–1262

```
1257 Вызывает Cells.Add(InCell)
1258 Если (!InCell->IsAlwaysLoaded())
1260   Вызывает PendingAddToWorldCells.Add(InCell)
```

<a id="sym-1364056"></a>

## FActivatedCells::Remove

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1264 · function

```
void FActivatedCells::Remove(const UWorldPartitionRuntimeCell * InCell)
```

AST · строки 1264–1268

```
1266 Вызывает Cells.Remove(InCell)
1267 Вызывает PendingAddToWorldCells.Remove(InCell)
```

<a id="sym-1364057"></a>

## FActivatedCells::Reset

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1270 · function

```
void FActivatedCells::Reset()
```

AST · строки 1270–1274

```
1272 Вызывает Cells.Reset()
1273 Вызывает PendingAddToWorldCells.Reset()
```

<a id="sym-1364058"></a>

## FActivatedCells::OnAddedToWorld

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1276 · function

```
void FActivatedCells::OnAddedToWorld(const UWorldPartitionRuntimeCell * InCell)
```

Передаёт управление PendingAddToWorldCells.Remove с аргументами InCell. Сам вызов записан как отдельная инструкция.

AST · строки 1276–1279

```
1278 Вызывает PendingAddToWorldCells.Remove(InCell)
```

<a id="sym-1364059"></a>

## FActivatedCells::OnRemovedFromWorld

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1281 · function

```
void FActivatedCells::OnRemovedFromWorld(const UWorldPartitionRuntimeCell * InCell)
```

AST · строки 1281–1290

```
1283 Если (Cells.Contains(InCell))
1285   Если (!InCell->IsAlwaysLoaded())
1287     Вызывает PendingAddToWorldCells.Add(InCell)
```

<a id="sym-1364060"></a>

## FWorldPartitionUpdateStreamingCurrentState::Reset

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1292 · function

```
void FWorldPartitionUpdateStreamingCurrentState::Reset()
```

AST · строки 1292–1297

```
1294 Вызывает StreamingSources.Reset()
1295 Вызывает LoadedCells.Reset()
1296 Вызывает ActivatedCells.Reset()
```

<a id="sym-1364061"></a>

## FWorldPartitionUpdateStreamingCurrentState::CopyFrom

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1299 · function

```
void FWorldPartitionUpdateStreamingCurrentState::CopyFrom(const FWorldPartitionUpdateStreamingCurrentState & InCurrentState)
```

AST · строки 1299–1304

```
1301 Записывает в StreamingSources значение InCurrentState.StreamingSources
1302 Записывает в LoadedCells значение InCurrentState.LoadedCells
1303 Записывает в ActivatedCells значение InCurrentState.ActivatedCells
```

<a id="sym-1364062"></a>

## FWorldPartitionUpdateStreamingTargetState::IsEmpty

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1306 · function

```
bool FWorldPartitionUpdateStreamingTargetState::IsEmpty() const
```

AST · строки 1306–1309

```
1308 Возвращает ToLoadCells.IsEmpty() && ToActivateCells.IsEmpty() && ToUnloadCells.IsEmpty() && ToDeactivateCells.IsEmpty()
```

<a id="sym-1364063"></a>

## FWorldPartitionUpdateStreamingTargetState::Reset

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1311 · function

```
void FWorldPartitionUpdateStreamingTargetState::Reset()
```

AST · строки 1311–1321

```
1313 Вызывает ToLoadCells.Reset()
1314 Вызывает ToActivateCells.Reset()
1315 Вызывает ToDeactivateCells.Reset()
1316 Вызывает ToUnloadCells.Reset()
1317 Записывает в StreamingPerformance значение EWorldPartitionStreamingPerformance::Good
1318 Ветка препроцессора — #if UE_TRACE_WORLD_STREAMING_PRIORITY_ENABLED
1319   Вызывает DeferredPriorityTraceData.Reset()
```

<a id="sym-1364064"></a>

## __anonbe68ef450e02

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1349 · function

```
__anonbe68ef450e02()
```

Лямбда AST · строки 1349–1352

```
1348 Захват лямбды — [InPolicy]
1350 Объявляет — const UWorldPartitionSubsystem* Subsystem = UWorld::GetSubsystem<UWorldPartitionSubsystem>(InPolicy->GetWorld());
1351 Возвращает (Subsystem) ? Subsystem->GetDynamicLoadingRangeScales() : FDynamicLoadingRangeScales{}
```

<a id="sym-1364065"></a>

## UWorldPartitionStreamingPolicy::FUpdateStreamingStateParams::FUpdateStreamingStateParams

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1323 · function

```
UWorldPartitionStreamingPolicy::FUpdateStreamingStateParams::FUpdateStreamingStateParams(UWorldPartitionStreamingPolicy * InPolicy,const FWorldPartitionUpdateStreamingCurrentState & InCurrentState)
```

Границы Ctags · строки 1323–1358

```
1356 Вызывает check(IsInGameThread())
1357 Вызывает check(World->IsGameWorld())
```

<a id="sym-1364066"></a>

## UWorldPartitionStreamingPolicy::FUpdateStreamingStateParams::SetRequiredWorldDataLayersEffectiveStatesCopy

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingPolicy.cpp, строка 1360 · function

```
UWorldPartitionStreamingPolicy::FUpdateStreamingStateParams & UWorldPartitionStreamingPolicy::FUpdateStreamingStateParams::SetRequiredWorldDataLayersEffectiveStatesCopy(bool bInRequiredEffectiveStatesCopy)
```

Границы Ctags · строки 1360–1372

```
1362 Вызывает check(IsInGameThread())
1363 Если (bInRequiredEffectiveStatesCopy)
1365   Записывает в WorldDataLayersEffectiveStatesCopy значение WorldDataLayersEffectiveStatesRef
1367 Иначе
1369   Вызывает WorldDataLayersEffectiveStatesCopy.Reset()
1371 Возвращает *this
```

<a id="sym-1364067"></a>

## FStreamingSourceShape::ToString

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingSource.cpp, строка 31 · function

```
FString FStreamingSourceShape::ToString() const
```

AST · строки 31–51

```
33 Объявляет — TStringBuilder<128> StringBuilder;
34 Если (bIsSector)
36   Обновляет StringBuilder операцией += с TEXT("IsSector ")
38 Если (bUseGridLoadingRange)
40   Обновляет StringBuilder операцией += с TEXT("UsesGridLoadingRange ")
41   Если (!FMath::IsNearlyEqual(LoadingRangeScale, 1.f))
43     Вызывает StringBuilder.Appendf(TEXT("Scale: %3.2f"), LoadingRangeScale)
46 Иначе
48   Вызывает StringBuilder.Appendf(TEXT("Radius: %d"), (int32)Radius)
50 Возвращает FString(StringBuilder)
```

<a id="sym-1364068"></a>

## FWorldPartitionStreamingSource::ToString

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingSource.cpp, строка 53 · function

```
FString FWorldPartitionStreamingSource::ToString() const
```

AST · строки 53–111

```
55 Объявляет — TStringBuilder<256> StringBuilder;
57 Объявляет — static EUnit SupportedUnits[] = { EUnit::CentimetersPerSecond, EUnit::MetersPerSecond, EUnit::KilometersPerHour, EUnit::MilesPerHour };
58 Объявляет — const EUnit VelocityUnitEnum = SupportedUnits[FMath::Min<int32>(DebugDisplaySpeedUnit, (sizeof(SupportedUnits) / sizeof((SupportedUnits)[0])) - 1)];
59 Объявляет — const int32 VelocityUnitValue = (int32)FUnitConversion::Convert(Velocity.Size(), EUnit::CentimetersPerSecond, VelocityUnitEnum);
60 Объявляет — const TCHAR* VelocityUnitStr = FUnitConversion::GetUnitDisplayString(VelocityUnitEnum);
62 Вызывает StringBuilder.Appendf( TEXT("Priority: %u | %s | %s | %s | Pos: X=%lld,Y=%lld,Z=%lld | Rot: %s | Vel: %d %s"), uint32{EnumToUnderlyingType(Priority)}, bRemote ? TEXT("Remote") : TEXT("Local"), GetStreamingSourceTargetStateName(TargetState), bBlockOnSlowLoading ? TEXT("Blocking") : TEXT("NonBlocking"), (int64)Location.X, (int64)Location.Y, (int64)Location.Z, *Rotation.ToCompactString(), VelocityUnitValue, VelocityUnitStr )
74 Если (bForce2D)
76   Обновляет StringBuilder операцией += с TEXT(" | Force2D")
79 Если (Shapes.Num())
81   Обновляет StringBuilder операцией += с TEXT(" | ")
82   Объявляет — int32 ShapeIndex = 0;
83   Перебор — for (const FStreamingSourceShape& Shape : Shapes)
85     Вызывает StringBuilder.Appendf(TEXT("Shape[%d]: %s "), ShapeIndex++, *Shape.ToString())
87   Вызывает StringBuilder.RemoveSuffix(1)
90 Если (ExtraRadius > 0.f)
92   Вызывает StringBuilder.Appendf(TEXT(" | Extra Radius: %d "), (int32)ExtraRadius)
95 Если (ExtraAngle > 0.f)
97   Вызывает StringBuilder.Appendf(TEXT(" | Extra Angle: %d "), (int32)ExtraAngle)
100 Если (TargetGrids.Num())
102   Вызывает StringBuilder.Appendf(TEXT(" | %s TargetGrids: "), (TargetBehavior == EStreamingSourceTargetBehavior::Include) ? TEXT("Included") : TEXT("Excluded"))
103   Перебор — for (const FName& TargetGrid : TargetGrids)
105     Вызывает StringBuilder.Appendf(TEXT("%s, "), *TargetGrid.ToString())
107   Вызывает StringBuilder.RemoveSuffix(2)
110 Возвращает FString(StringBuilder)
```

<a id="sym-1364069"></a>

## FWorldPartitionStreamingSource::UpdateHash

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingSource.cpp, строка 113 · function

```
void FWorldPartitionStreamingSource::UpdateHash()
```

AST · строки 113–179

```
116 Если (FVector::Dist(Location, QuantizedLocation) > LocationQuantization)
118   Записывает в QuantizedLocation значение Location
121 Если (Rotation.GetManhattanDistance(QuantizedRotation) > RotationQuantization)
123   Записывает в QuantizedRotation значение Rotation
126 Объявляет — FHashBuilder HashBuilder;
127 Объявляет — const uint8 ValuesMask = (bBlockOnSlowLoading ? 1 : 0) | (bUseVelocityContributionToCellsSorting ? 2 : 0) | (bReplay ? 4 : 0) | (bRemote ? 8 : 0) | (bForce2D ? 16 : 0);
128 Операция — HashBuilder << Name << TargetState << ValuesMask << Priority << TargetBehavior << TargetGrids << Shapes
130 Если (ExtraRadius > 0.f)
132   Операция — HashBuilder << ExtraRadius
135 Если (ExtraAngle > 0.f)
137   Операция — HashBuilder << ExtraAngle
140 Если (LocationQuantization > 0)
142   Операция — HashBuilder << FMath::FloorToInt(QuantizedLocation.X / LocationQuantization) << FMath::FloorToInt(QuantizedLocation.Y / LocationQuantization)
144 Иначе
146   Операция — HashBuilder << Location.X << Location.Y
149 Если (RotationQuantization > 0)
151   Операция — HashBuilder << FMath::FloorToInt(Rotation.Yaw / RotationQuantization)
153 Иначе
155   Операция — HashBuilder << Rotation.Yaw
158 Записывает в Hash2D значение HashBuilder.GetHash()
160 Если (LocationQuantization > 0)
162   Операция — HashBuilder << FMath::FloorToInt(QuantizedLocation.Z / LocationQuantization)
164 Иначе
166   Операция — HashBuilder << Location.Z
169 Если (RotationQuantization > 0)
171   Операция — HashBuilder << FMath::FloorToInt(QuantizedRotation.Pitch / RotationQuantization) << FMath::FloorToInt(QuantizedRotation.Roll / RotationQuantization)
173 Иначе
175   Операция — HashBuilder << QuantizedRotation.Pitch << QuantizedRotation.Roll
178 Записывает в Hash3D значение HashBuilder.GetHash()
```

<a id="sym-1364070"></a>

## FSphericalSector::BuildDebugMesh

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingSource.cpp, строка 181 · function

```
TArray<TPair<FVector,FVector>> FSphericalSector::BuildDebugMesh() const
```

AST · строки 181–224

```
183 Объявляет — TArray<TPair<FVector, FVector>> Segments;
184 Если (!IsValid())
186   Возвращает Segments
189 Объявляет — const int32 SegmentCount = FMath::Max(4, FMath::CeilToInt32(64 * (float)Angle / 360.f));
190 Объявляет — const FReal AngleStep = Angle / FReal(SegmentCount);
191 Объявляет — const FRotator ShapeRotation = FRotationMatrix::MakeFromX(Axis).Rotator();
192 Объявляет — const FVector ScaledAxis = FVector::ForwardVector * Radius;
193 Объявляет — const int32 RollCount = 16;
195 Вызывает Segments.Reserve(2 * (RollCount + 1) * (SegmentCount + 2))
196 Объявляет — int32 LastArcStartIndex = -1;
197 Цикл — for (int32 i = 0; i <= RollCount; ++i)
199   Объявляет — const float Roll = 180.f * i / float(RollCount);
200   Объявляет — const FTransform Transform(FRotator(0, 0, Roll) + ShapeRotation, Center);
201   Объявляет — FVector SegmentStart = Transform.TransformPosition(FRotator(0, -0.5f * Angle, 0).RotateVector(ScaledAxis));
202   Вызывает Segments.Emplace(Center, SegmentStart)
203   Объявляет — int32 CurrentArcStartIndex = Segments.Num();
205   Цикл — for (int32 j = 1; j <= SegmentCount; j++)
207     Объявляет — FVector SegmentEnd = Transform.TransformPosition(FRotator(0, -0.5f * Angle + (AngleStep * j), 0).RotateVector(ScaledAxis));
208     Вызывает Segments.Emplace(SegmentStart, SegmentEnd)
209     Записывает в SegmentStart значение SegmentEnd
211   Вызывает Segments.Emplace(Center, SegmentStart)
212   Если (i > 0)
215     Цикл — for (int32 j = 0; j < SegmentCount; j++)
217       Вызывает Segments.Emplace(Segments[LastArcStartIndex + j].Key, Segments[CurrentArcStartIndex + j].Key)
219     Вызывает Segments.Emplace(Segments[LastArcStartIndex + SegmentCount - 1].Value, Segments[CurrentArcStartIndex + SegmentCount - 1].Value)
221   Записывает в LastArcStartIndex значение CurrentArcStartIndex
223 Возвращает Segments
```

<a id="sym-1364071"></a>

## FSphericalSector::IntersectsBox

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingSource.cpp, строка 226 · function

```
bool FSphericalSector::IntersectsBox(const FBox2D & InBox) const
```

AST · строки 226–302

```
229 Объявляет — const FVector2D ClosestPoint = FVector2D::Max(InBox.Min, FVector2D::Min(FVector2D(Center), InBox.Max));
230 Если ((ClosestPoint - FVector2D(Center)).SizeSquared() > FMath::Square(Radius))
232   Возвращает false
235 Если (Angle < 360.0)
237   Объявляет — const FVector2D CenterToMinXMinY((FVector2D(InBox.Min.X, InBox.Min.Y) - FVector2D(Center)).GetSafeNormal());
238   Объявляет — const FVector2D CenterToMaxXMinY((FVector2D(InBox.Max.X, InBox.Min.Y) - FVector2D(Center)).GetSafeNormal());
239   Объявляет — const FVector2D CenterToMaxXMaxY((FVector2D(InBox.Max.X, InBox.Max.Y) - FVector2D(Center)).GetSafeNormal());
240   Объявляет — const FVector2D CenterToMinXMaxY((FVector2D(InBox.Min.X, InBox.Max.Y) - FVector2D(Center)).GetSafeNormal());
242   Если (Angle <= 180.0f)
244     Объявляет — const FVector2D::FReal SinHalfAngle = FMath::Sin(Angle * 0.5f * UE_PI / 180.0);
245     Объявляет — const FVector2D::FReal SinAngleMinXMinY = FVector2D::CrossProduct(FVector2D(Axis), CenterToMinXMinY);
246     Объявляет — const FVector2D::FReal SinAngleMaxXMinY = FVector2D::CrossProduct(FVector2D(Axis), CenterToMaxXMinY);
247     Объявляет — const FVector2D::FReal SinAngleMaxXMaxY = FVector2D::CrossProduct(FVector2D(Axis), CenterToMaxXMaxY);
248     Объявляет — const FVector2D::FReal SinAngleMinXMaxY = FVector2D::CrossProduct(FVector2D(Axis), CenterToMinXMaxY);
251     Если (SinAngleMinXMinY < -SinHalfAngle && SinAngleMaxXMinY < -SinHalfAngle && SinAngleMaxXMaxY < -SinHalfAngle && SinAngleMinXMaxY < -SinHalfAngle)
253       Возвращает false
257     Если (SinAngleMinXMinY > SinHalfAngle && SinAngleMaxXMinY > SinHalfAngle && SinAngleMaxXMaxY > SinHalfAngle && SinAngleMinXMaxY > SinHalfAngle)
259       Возвращает false
262     Объявляет — const FVector2D::FReal CosAngleMinXMinY = FVector2D::DotProduct(FVector2D(Axis), CenterToMinXMinY);
263     Объявляет — const FVector2D::FReal CosAngleMaxXMinY = FVector2D::DotProduct(FVector2D(Axis), CenterToMaxXMinY);
264     Объявляет — const FVector2D::FReal CosAngleMaxXMaxY = FVector2D::DotProduct(FVector2D(Axis), CenterToMaxXMaxY);
265     Объявляет — const FVector2D::FReal CosAngleMinXMaxY = FVector2D::DotProduct(FVector2D(Axis), CenterToMinXMaxY);
268     Если (CosAngleMinXMinY < 0 && CosAngleMaxXMinY < 0 && CosAngleMaxXMaxY < 0 && CosAngleMinXMaxY < 0)
270       Возвращает false
273   Иначе
275     Объявляет — const FVector2D::FReal CosAngleMinXMinY = FVector2D::DotProduct(FVector2D(Axis),CenterToMinXMinY);
276     Объявляет — const FVector2D::FReal CosAngleMaxXMinY = FVector2D::DotProduct(FVector2D(Axis),CenterToMaxXMinY);
277     Объявляет — const FVector2D::FReal CosAngleMaxXMaxY = FVector2D::DotProduct(FVector2D(Axis),CenterToMaxXMaxY);
278     Объявляет — const FVector2D::FReal CosAngleMinXMaxY = FVector2D::DotProduct(FVector2D(Axis),CenterToMinXMaxY);
281     Если (CosAngleMinXMinY >= 0 || CosAngleMaxXMinY >= 0 || CosAngleMaxXMaxY >= 0 || CosAngleMinXMaxY >= 0)
283       Возвращает true
286     Объявляет — const FVector2D::FReal InvInSinHalfAngle = FMath::Sin((360.0 - Angle) * 0.5 * UE_PI / 180.0);
287     Объявляет — const FVector2D::FReal InvSinAngleMinXMinY = FVector2D::CrossProduct(-FVector2D(Axis), CenterToMinXMinY);
288     Объявляет — const FVector2D::FReal InvSinAngleMaxXMinY = FVector2D::CrossProduct(-FVector2D(Axis), CenterToMaxXMinY);
289     Объявляет — const FVector2D::FReal InvSinAngleMaxXMaxY = FVector2D::CrossProduct(-FVector2D(Axis), CenterToMaxXMaxY);
290     Объявляет — const FVector2D::FReal InvSinAngleMinXMaxY = FVector2D::CrossProduct(-FVector2D(Axis), CenterToMinXMaxY);
293     Если (InvSinAngleMinXMinY > -InvInSinHalfAngle && InvSinAngleMaxXMinY > -InvInSinHalfAngle && InvSinAngleMaxXMaxY > -InvInSinHalfAngle && InvSinAngleMinXMaxY > -InvInSinHalfAngle && InvSinAngleMinXMinY < InvInSinHalfAngle && InvSinAngleMaxXMinY < InvInSinHalfAngle && InvSinAngleMaxXMaxY < InvInSinHalfAngle && InvSinAngleMinXMaxY < InvInSinHalfAngle)
296       Возвращает false
301 Возвращает true
```

<a id="sym-1364072"></a>

## FWorldPartitionStreamingTrace::GetStreamingContainerState

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingTrace.cpp, строка 13 · function

```
UE::WorldStreamingTrace::EStreamingContainerState FWorldPartitionStreamingTrace::GetStreamingContainerState(ELevelStreamingState InState)
```

AST · строки 13–41

```
15 Выбор ветви — switch (InState)
17   Ветка ELevelStreamingState::Removed
18   Ветка ELevelStreamingState::Unloaded
19   Ветка ELevelStreamingState::FailedToLoad
20     Возвращает UE::WorldStreamingTrace::EStreamingContainerState::Unloaded
22   Ветка ELevelStreamingState::Loading
23     Возвращает UE::WorldStreamingTrace::EStreamingContainerState::Loading
25   Ветка ELevelStreamingState::LoadedNotVisible
26     Возвращает UE::WorldStreamingTrace::EStreamingContainerState::Loaded
28   Ветка ELevelStreamingState::MakingVisible
29     Возвращает UE::WorldStreamingTrace::EStreamingContainerState::Activating
31   Ветка ELevelStreamingState::LoadedVisible
32     Возвращает UE::WorldStreamingTrace::EStreamingContainerState::Active
34   Ветка ELevelStreamingState::MakingInvisible
35     Возвращает UE::WorldStreamingTrace::EStreamingContainerState::Deactivating
37   Ветка default
38     Вызывает checkNoEntry()
39     Возвращает UE::WorldStreamingTrace::EStreamingContainerState::Unloaded
```

<a id="sym-1364073"></a>

## FWorldPartitionStreamingTrace::TraceStreamingStateChange

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingTrace.cpp, строка 43 · function

```
void FWorldPartitionStreamingTrace::TraceStreamingStateChange(const UWorld * InWorld,const ULevelStreaming * InStreamingLevel,ELevelStreamingState InState)
```

AST · строки 43–77

```
45 Если (!UE_TRACE_MINIMAL_CHANNELEXPR_IS_ENABLED(WorldStreamingChannel))
47   Завершает вызов без значения
50 Объявляет — UWorldStreamingTraceSubsystem* Subsystem = UWorld::GetSubsystem<UWorldStreamingTraceSubsystem>(InWorld);
51 Если (!Subsystem)
53   Завершает вызов без значения
56 Объявляет — const UWorldPartitionLevelStreamingDynamic* WPStreamingLevel = Cast<const UWorldPartitionLevelStreamingDynamic>(InStreamingLevel);
57 Если (!WPStreamingLevel)
59   Завершает вызов без значения
62 Объявляет — const UWorldPartitionRuntimeCell* RuntimeCell = WPStreamingLevel->GetWorldPartitionRuntimeCell();
63 Если (!RuntimeCell)
65   Завершает вызов без значения
68 Объявляет — const FGuid CellGuid = RuntimeCell->GetGuid();
69 Объявляет — const uint64 Id = FXxHash64::HashBuffer(&CellGuid, sizeof(FGuid)).Hash;
71 Если (!Subsystem->IsContainerDescribed(Id))
73   Вызывает EnsureContainerHierarchyDescribed(Subsystem, Id, RuntimeCell)
76 Вызывает Subsystem->TraceContainerStateChange(Id, GetStreamingContainerState(InState))
```

<a id="sym-1364074"></a>

## FWorldPartitionStreamingTrace::EnsureContainerHierarchyDescribed

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingTrace.cpp, строка 79 · function

```
void FWorldPartitionStreamingTrace::EnsureContainerHierarchyDescribed(UWorldStreamingTraceSubsystem * InSubsystem,uint64 InCellId,const UWorldPartitionRuntimeCell * InCell)
```

AST · строки 79–133

```
81 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWorldPartitionStreamingTrace::EnsureContainerHierarchyDescribed)
83 Если (!InCell->RuntimeCellData)
85   Вызывает UE_LOGF(LogWorldStreamingTrace, Log, "Cell '%ls' has no RuntimeCellData - skipping trace description", *InCell->GetDebugName())
86   Завершает вызов без значения
89 Объявляет — const UWorldPartitionRuntimeCellData* CellData = InCell->RuntimeCellData.Get();
91 Объявляет — const FString GridNameString = CellData->GridName.ToString();
92 Объявляет — const uint64 GridNameContainerId = FXxHash64::HashBuffer(*GridNameString, GridNameString.Len() * sizeof(TCHAR)).Hash;
93 Вызывает InSubsystem->EnsureContainerDescribed(GridNameContainerId, /*InParentId=*/0, GridNameString, FStringView(), FBox(ForceInit), {})
95 Объявляет — const FString LevelString = (CellData->HierarchicalLevel == MAX_int32) ? GridNameString + TEXT("_NonSpatial") : FString::Printf(TEXT("%s_L%d"), *GridNameString, CellData->HierarchicalLevel);
97 Объявляет — FXxHash64Builder LevelHashBuilder;
98 Вызывает LevelHashBuilder.Update(*GridNameString, GridNameString.Len() * sizeof(TCHAR))
99 Вызывает LevelHashBuilder.Update(&CellData->HierarchicalLevel, sizeof(CellData->HierarchicalLevel))
100 Объявляет — const uint64 LevelContainerId = LevelHashBuilder.Finalize().Hash;
101 Вызывает InSubsystem->EnsureContainerDescribed(LevelContainerId, GridNameContainerId, LevelString, FStringView(), FBox(ForceInit), {})
103 Объявляет — const uint64 ParentId = LevelContainerId;
105 Объявляет — TArray<uint64> Tags;
106 Если (!InCell->GetDataLayers().IsEmpty())
108   Объявляет — static const FString DataLayerTagName(TEXT("DataLayer"));
109   Объявляет — static const uint64 DataLayerGroupTagId = FXxHash64::HashBuffer(*DataLayerTagName, DataLayerTagName.Len() * sizeof(TCHAR)).Hash;
110   Вызывает InSubsystem->EnsureTagGroupDescribed(DataLayerGroupTagId, DataLayerTagName)
112   Объявляет — TArray<const UDataLayerInstance*> DataLayerInstances = InCell->GetDataLayerInstances();
113   Перебор — for (const UDataLayerInstance* DataLayerInstance : DataLayerInstances)
115     Объявляет — const FString TagName = DataLayerInstance->GetDataLayerShortName();
116     Объявляет — FXxHash64Builder Builder;
117     Вызывает Builder.Update(*DataLayerTagName, DataLayerTagName.Len() * sizeof(TCHAR))
118     Вызывает Builder.Update(TEXT(":"), sizeof(TCHAR))
119     Вызывает Builder.Update(*TagName, TagName.Len() * sizeof(TCHAR))
120     Объявляет — const uint64 TagId = Builder.Finalize().Hash;
121     Вызывает InSubsystem->EnsureTagDescribed(TagId, DataLayerGroupTagId, /*InParentId=*/0, TagName)
122     Вызывает Tags.Add(TagId)
126 Объявляет — const FName LevelPackageName = InCell->GetLevelPackageName();
127 Объявляет — const FString PackageNameString = LevelPackageName.IsNone() ? FString() : LevelPackageName.ToString();
128 Вызывает InSubsystem->EnsureContainerDescribed(InCellId, ParentId, InCell->GetDebugName(), PackageNameString, InCell->GetCellBounds(), Tags)
130 Ветка препроцессора — #if UE_TRACE_WORLD_STREAMING_DEPENDENCIES_ENABLED
131   Вызывает InSubsystem->TraceDependenciesForPackage(InCellId, LevelPackageName)
```

<a id="sym-1364075"></a>

## FWorldPartitionStreamingTrace::TraceStreamingSourceUpdate

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingTrace.cpp, строка 135 · function

```
void FWorldPartitionStreamingTrace::TraceStreamingSourceUpdate(const UWorld * InWorld,const FWorldPartitionStreamingSource & InStreamingSource)
```

AST · строки 135–154

```
137 Если (!UE_TRACE_MINIMAL_CHANNELEXPR_IS_ENABLED(WorldStreamingChannel))
139   Завершает вызов без значения
141 Объявляет — UWorldStreamingTraceSubsystem* Subsystem = UWorld::GetSubsystem<UWorldStreamingTraceSubsystem>(InWorld);
142 Если (!Subsystem)
144   Завершает вызов без значения
147 Объявляет — const uint64 SourceId = InStreamingSource.Name.ToUnstableInt();
148 Если (!Subsystem->IsStreamingSourceDescribed(SourceId))
150   Объявляет — const FString NameString = InStreamingSource.Name.ToString();
151   Вызывает Subsystem->EnsureStreamingSourceDescribed(SourceId, NameString)
153 Вызывает Subsystem->TraceStreamingSourceUpdate(SourceId, InStreamingSource.Location)
```

<a id="sym-1364076"></a>

## FWorldPartitionStreamingTrace::EndStreamingSourceUpdates

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingTrace.cpp, строка 156 · function

```
void FWorldPartitionStreamingTrace::EndStreamingSourceUpdates(const UWorld * InWorld)
```

AST · строки 156–166

```
158 Если (!UE_TRACE_MINIMAL_CHANNELEXPR_IS_ENABLED(WorldStreamingChannel))
160   Завершает вызов без значения
162 Если (UWorldStreamingTraceSubsystem* Subsystem = UWorld::GetSubsystem<UWorldStreamingTraceSubsystem>(InWorld))
164   Вызывает Subsystem->FlushInactiveStreamingSources()
```

<a id="sym-1364077"></a>

## FWorldPartitionStreamingTrace::TraceStreamingContainerPriorities

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionStreamingTrace.cpp, строка 169 · function

```
void FWorldPartitionStreamingTrace::TraceStreamingContainerPriorities(const UWorld * InWorld,TArrayView<const TPair<FGuid,float>> InCellPriorities)
```

AST · строки 169–202

```
171 Если (!UE_TRACE_MINIMAL_CHANNELEXPR_IS_ENABLED(WorldStreamingPriorityChannel))
173   Завершает вызов без значения
176 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWorldPartitionStreamingTrace::TraceStreamingContainerPriorities)
178 Если (InCellPriorities.IsEmpty())
180   Завершает вызов без значения
183 Объявляет — UWorldStreamingTraceSubsystem* Subsystem = UWorld::GetSubsystem<UWorldStreamingTraceSubsystem>(InWorld);
184 Если (!Subsystem)
186   Завершает вызов без значения
190 Объявляет — TArray<uint64> ContainerIds;
191 Объявляет — TArray<float> Priorities;
192 Вызывает ContainerIds.Reserve(InCellPriorities.Num())
193 Вызывает Priorities.Reserve(InCellPriorities.Num())
195 Перебор — for (const TPair<FGuid, float>& CellPriority : InCellPriorities)
197   Вызывает ContainerIds.Add(FXxHash64::HashBuffer(&CellPriority.Key, sizeof(FGuid)).Hash)
198   Вызывает Priorities.Add(CellPriority.Value)
201 Вызывает Subsystem->TraceContainerPriorityBatch(ContainerIds, Priorities)
```

<a id="sym-1364078"></a>

## __anonf8e01d5a0102

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 85 · function

```
__anonf8e01d5a0102(const TArray<FString>& Args)
```

Лямбда AST · строки 85–90

```
84 Захват лямбды — []
86 Если (Args.Num() == 1)
88   Записывает в GDrawWorldPartitionIndex значение FCString::Atoi(*Args[0])
```

<a id="sym-1364079"></a>

## __anonf8e01d5a0202

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 104 · function

```
__anonf8e01d5a0202
```

Лямбда AST · строки 104–104

```
104 Захват лямбды — []
104 Записывает в GDrawRuntimeHash3D значение !GDrawRuntimeHash3D
```

<a id="sym-1364080"></a>

## __anonf8e01d5a0302

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 110 · function

```
__anonf8e01d5a0302
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — []
110 Записывает в GDrawRuntimeHash2D значение !GDrawRuntimeHash2D
```

<a id="sym-1364081"></a>

## __anonf8e01d5a0402

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 116 · function

```
__anonf8e01d5a0402
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — []
116 Записывает в GDrawStreamingSources значение !GDrawStreamingSources
```

<a id="sym-1364082"></a>

## __anonf8e01d5a0502

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 122 · function

```
__anonf8e01d5a0502
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — []
122 Записывает в GDrawStreamingPerfs значение !GDrawStreamingPerfs
```

<a id="sym-1364083"></a>

## __anonf8e01d5a0602

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 128 · function

```
__anonf8e01d5a0602
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — []
128 Записывает в GDrawLegends значение !GDrawLegends
```

<a id="sym-1364084"></a>

## __anonf8e01d5a0702

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 134 · function

```
__anonf8e01d5a0702
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — []
134 Записывает в GDrawRuntimeCellsDetails значение !GDrawRuntimeCellsDetails
```

<a id="sym-1364085"></a>

## __anonf8e01d5a0802

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 140 · function

```
__anonf8e01d5a0802
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — []
140 Записывает в GDrawDataLayers значение !GDrawDataLayers
```

<a id="sym-1364086"></a>

## __anonf8e01d5a0902

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 146 · function

```
__anonf8e01d5a0902
```

Лямбда AST · строки 146–146

```
146 Захват лямбды — []
146 Записывает в GDrawDataLayersLoadTime значение !GDrawDataLayersLoadTime
```

<a id="sym-1364087"></a>

## __anonf8e01d5a0a02

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 168 · function

```
__anonf8e01d5a0a02(FOutputDevice& OutputDevice)
```

Лямбда AST · строки 168–180

```
167 Захват лямбды — []
169 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
171   Объявляет — UWorld* World = Context.World();
172   Если (World && World->IsGameWorld())
174     Если (const UWorldPartitionSubsystem* WorldPartitionSubsystem = World->GetSubsystem<UWorldPartitionSubsystem>())
176       Вызывает WorldPartitionSubsystem->DumpStreamingSources(OutputDevice)
```

<a id="sym-1364088"></a>

## __anonf8e01d5a0b02

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 187 · function

```
__anonf8e01d5a0b02(FOutputDevice& OutputDevice)
```

Лямбда AST · строки 187–199

```
186 Захват лямбды — []
188 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
190   Объявляет — UWorld* World = Context.World();
191   Если (World && World->IsGameWorld())
193     Если (const UWorldPartitionSubsystem* WorldPartitionSubsystem = World->GetSubsystem<UWorldPartitionSubsystem>())
195       Вызывает WorldPartitionSubsystem->DumpWorldPartitions(OutputDevice)
```

<a id="sym-1364089"></a>

## __anonf8e01d5a0c02

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 225 · function

```
__anonf8e01d5a0c02(const TArray<FString>& InArgs)
```

Лямбда AST · строки 225–256

```
224 Захват лямбды — []
226 Объявляет — FString ArgString = FString::Join(InArgs, TEXT(" "));
227 Объявляет — FName OverrideGridName;
228 Объявляет — int32 OverrideLoadingRange = -1;
229 Вызывает FParse::Value(*ArgString, TEXT("grid="), OverrideGridName)
230 Вызывает FParse::Value(*ArgString, TEXT("range="), OverrideLoadingRange)
232 Если (!OnWorldPartitionSubsystemDeinitializedFDelegateHandle.IsValid())
234   Записывает в OnWorldPartitionSubsystemDeinitializedFDelegateHandle значение UWorldPartitionSubsystem::OnWorldPartitionSubsystemDeinitialized.AddLambda([](UWorldPartitionSubsystem* InWorldPartitionSubsystem, UWorld* InWorld) { if (InWorld && InWorld->IsGameWorld()) { OverriddenLoadingRanges.Reset(); } })
243 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
245   Объявляет — UWorld* World = Context.World();
246   Если (World && World->IsGameWorld())
248     Если (UWorld::HasSubsystem<UWorldPartitionSubsystem>(World))
250       Вызывает FWorldPartitionHelpers::ServerExecConsoleCommand(World, GOverrideLoadingRangeCommandName, InArgs)
251       Вызывает UWorldPartitionSubsystem::SetOverrideLoadingRange(OverrideGridName, OverrideLoadingRange)
252       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1364090"></a>

## __anonf8e01d5a0c02::__anonf8e01d5a0d02

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 235 · function

```
__anonf8e01d5a0c02::__anonf8e01d5a0d02(UWorldPartitionSubsystem* InWorldPartitionSubsystem, UWorld* InWorld)
```

Лямбда AST · строки 235–240

```
234 Захват лямбды — []
236 Если (InWorld && InWorld->IsGameWorld())
238   Вызывает OverriddenLoadingRanges.Reset()
```

<a id="sym-1364091"></a>

## UWorldPartitionSubsystem::UWorldPartitionSubsystem

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 263 · function

```
UWorldPartitionSubsystem::UWorldPartitionSubsystem()
```

AST · строки 263–266

```
264 Инициализирует — : NumWorldPartitionServerStreamingEnabled(0) , ServerClientsVisibleLevelsHash(0)
266 Пустое тело функции.
```

<a id="sym-1364092"></a>

## UWorldPartitionSubsystem::GetWorldPartition

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 268 · function

```
UWorldPartition * UWorldPartitionSubsystem::GetWorldPartition()
```

AST · строки 268–271

```
270 Возвращает GetWorld()->GetWorldPartition()
```

<a id="sym-1364093"></a>

## UWorldPartitionSubsystem::GetWorldPartition

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 273 · function

```
const UWorldPartition * UWorldPartitionSubsystem::GetWorldPartition() const
```

AST · строки 273–276

```
275 Возвращает GetWorld()->GetWorldPartition()
```

<a id="sym-1364094"></a>

## UWorldPartitionSubsystem::GetWorldPartitionActorFilter

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 279 · function

```
FWorldPartitionActorFilter UWorldPartitionSubsystem::GetWorldPartitionActorFilter(const FString & InWorldPackage,EWorldPartitionActorFilterType InFilterTypes) const
```

AST · строки 279–283

```
281 Объявляет — TSet<FString> VisitedPackageStack;
282 Возвращает GetWorldPartitionActorFilterInternal(InWorldPackage, InFilterTypes, VisitedPackageStack)
```

<a id="sym-1364095"></a>

## UWorldPartitionSubsystem::GetWorldPartitionActorFilterInternal

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 286 · function

```
FWorldPartitionActorFilter UWorldPartitionSubsystem::GetWorldPartitionActorFilterInternal(const FString & InWorldPackage,EWorldPartitionActorFilterType InFilterTypes,TSet<FString> & InOutVisitedPackageStack) const
```

AST с фрагментами · строки 286–350

```
288 Если (InOutVisitedPackageStack.Contains(InWorldPackage))
290   Возвращает FWorldPartitionActorFilter(InWorldPackage)
293 Вызывает InOutVisitedPackageStack.Add(InWorldPackage)
297 Объявляет — UActorDescContainer* LevelContainer = UActorDescContainerSubsystem::GetChecked().RegisterContainer(UActorDescContainer::FInitializeParams{ *InWorldPackage });
298 Вызывает check(LevelContainer)
299 Операция — ON_SCOPE_EXIT{ UActorDescContainerSubsystem::GetChecked().UnregisterContainer(LevelContainer); }
302 Объявляет — TArray<const FWorldPartitionActorDesc*> ContainerActorDescs;
303 Объявляет — const FWorldDataLayersActorDesc* WorldDataLayersActorDesc = nullptr;
305 Цикл — for (FActorDescList::TConstIterator<> ActorDescIt(LevelContainer); ActorDescIt; ++ActorDescIt)
307   Если (ActorDescIt->GetActorNativeClass()->IsChildOf<AWorldDataLayers>())
309     Вызывает check(!WorldDataLayersActorDesc)
310     Записывает в WorldDataLayersActorDesc значение static_cast<const FWorldDataLayersActorDesc*>(*ActorDescIt)
312   Иначе
312     Если ((ActorDescIt->GetChildContainerFilterType() & InFilterTypes) != EWorldPartitionActorFilterType::None)
314       Вызывает ContainerActorDescs.Add(*ActorDescIt)
318 Объявляет — FWorldPartitionActorFilter Filter(InWorldPackage);
320 Если (WorldDataLayersActorDesc)
322   Перебор — for (const FDataLayerInstanceDesc& DataLayerInstanceDesc : WorldDataLayersActorDesc->GetDataLayerInstances())
325     Если (DataLayerInstanceDesc.SupportsActorFilters())
327       Вызывает Filter.DataLayerFilters.Add(FSoftObjectPath(DataLayerInstanceDesc.GetAssetPath().ToString()), FWorldPartitionActorFilter::FDataLayerFilter(DataLayerInstanceDesc.GetShortName(), DataLayerInstanceDesc.IsIncludedInActorFilterDefault()))
332 Перебор — for (const FWorldPartitionActorDesc* ContainerActorDesc : ContainerActorDescs)
335   Объявляет — FWorldPartitionActorFilter* ChildFilter = new FWorldPartitionActorFilter(GetWorldPartitionActorFilterInternal(ContainerActorDesc->GetChildContainerPackage().ToString(), InFilterTypes, InOutVisitedPackageStack));
336   Записывает в ChildFilter->DisplayName значение ContainerActorDesc->GetActorLabelOrName().ToString()
339   Если (const FWorldPartitionActorFilter* ContainerFilter = ContainerActorDesc->GetChildContainerFilter())
341     Вызывает ChildFilter->Override(*ContainerFilter)
344   Вызывает Filter.AddChildFilter(ContainerActorDesc->GetGuid(), ChildFilter)
347 Вызывает verify(InOutVisitedPackageStack.Remove(InWorldPackage))
349 Возвращает Filter
```

<a id="sym-1364096"></a>

## UWorldPartitionSubsystem::GetFilteredActorsPerContainer

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 352 · function

```
TMap<FActorContainerID,TSet<FGuid>> UWorldPartitionSubsystem::GetFilteredActorsPerContainer(const FActorContainerID & InContainerID,const FString & InWorldPackage,const FWorldPartitionActorFilter & InActorFilter,EWorldPartitionActorFilterType InFilterTypes)
```

AST · строки 352–459

```
354 Объявляет — TMap<FActorContainerID, TSet<FGuid>> FilteredActors;
356 Объявляет — FWorldPartitionActorFilter ContainerFilter = GetWorldPartitionActorFilter(InWorldPackage, InFilterTypes);
357 Вызывает ContainerFilter.Override(InActorFilter)
360 Объявляет — TMap<FActorContainerID, TMap<FSoftObjectPath, FWorldPartitionActorFilter::FDataLayerFilter>> DataLayerFiltersPerContainer;
361 Объявляет — TFunction<void(const FActorContainerID&, const FWorldPartitionActorFilter&)> ProcessFilter = [&DataLayerFiltersPerContainer, &ProcessFilter](const FActorContainerID& InContainerID, const FWorldPartitionActorFilter& InContainerFilter) { check(!DataLayerFiltersPerContainer.Contains(InContainerID)); TMap<FSoftObjectPath,FWorldPartitionActorFilter::FDataLayerFilter>& DataLayerFilters = DataLayerFiltersPerContainer.Add(InContainerID); for (auto& [AssetPath, DataLayerFilter] : InContainerFilter.DataLayerFilters) { DataLayerFilters.Add(AssetPath, DataLayerFilter); } for (auto& [ActorGuid, WorldPartitionActorFilter] : InContainerFilter.GetChildFilters()) { ProcessFilter(FActorContainerID(InContainerID, ActorGuid), *WorldPartitionActorFilter); } };
377 Вызывает ProcessFilter(InContainerID, ContainerFilter)
380 Объявляет — TMap<FName, UActorDescContainer*> RegisteredContainers;
382 Объявляет — TFunction<UActorDescContainer* (FName)> FindOrRegisterContainer = [this, &RegisteredContainers](FName ContainerPackage) { if (UActorDescContainer** FoundContainer = RegisteredContainers.Find(ContainerPackage)) { return *FoundContainer; } UActorDescContainer* RegisteredContainer = UActorDescContainerSubsystem::GetChecked().RegisterContainer(UActorDescContainer::FInitializeParams{ ContainerPackage }); RegisteredContainers.Add(ContainerPackage, RegisteredContainer); return RegisteredContainer; };
394 Объявляет — TFunction<void(const FActorContainerID&, const UActorDescContainer*, TSet<FName>&)> ProcessContainers = [&FindOrRegisterContainer, &DataLayerFiltersPerContainer, &FilteredActors, &ProcessContainers, &InFilterTypes](const FActorContainerID& InContainerID, const UActorDescContainer* InContainer, TSet<FName>& InOutVisitedPackageStack) { if(InOutVisitedPackageStack.Contains(InContainer->GetContainerPackage())) { return; } InOutVisitedPackageStack.Add(InContainer->GetContainerPackage()); const TMap<FSoftObjectPath, FWorldPartitionActorFilter::FDataLayerFilter>& DataLayerFilters = DataLayerFiltersPerContainer.FindChecked(InContainerID); for (FActorDescList::TConstIterator<> ActorDescIt(InContainer); ActorDescIt; ++ActorDescIt) { if (ActorDescIt->GetDataLayers().Num() > 0) { bool bExcluded = false; for (FName DataLayerName : ActorDescIt->GetDataLayers()) { FSoftObjectPath DataLayerAsset(DataLayerName.ToString()); if (const FWorldPartitionActorFilter::FDataLayerFilter* DataLayerFilter = DataLayerFilters.Find(DataLayerAsset)) { if (DataLayerFilter->bIncluded) { bExcluded = false; break; } else { bExcluded = true; } } } if (bExcluded) { FilteredActors.FindOrAdd(InContainerID).Add(ActorDescIt->GetGuid()); } } if ((ActorDescIt->GetChildContainerFilterType() & InFilterTypes) != EWorldPartitionActorFilterType::None) { if (const FWorldPartitionActorFilter* ChildFilter = ActorDescIt->GetChildContainerFilter()) { UActorDescContainer* ChildContainer = FindOrRegisterContainer(ActorDescIt->GetChildContainerPackage()); check(ChildContainer); ProcessContainers(FActorContainerID(InContainerID, ActorDescIt->GetGuid()), ChildContainer, InOutVisitedPackageStack); } } } verify(InOutVisitedPackageStack.Remove(InContainer->GetContainerPackage())); };
445 Объявляет — UActorDescContainer* Container = FindOrRegisterContainer(*InWorldPackage);
447 Объявляет — TSet<FName> VisitedPackageStack;
448 Вызывает ProcessContainers(InContainerID, Container, VisitedPackageStack)
449 Вызывает verify(VisitedPackageStack.IsEmpty())
452 Объявляет — UActorDescContainerSubsystem& ContainerSubsystem = UActorDescContainerSubsystem::GetChecked();
453 Перебор — for (auto& [Name, RegisteredContainer] : RegisteredContainers)
455   Вызывает ContainerSubsystem.UnregisterContainer(RegisteredContainer)
458 Возвращает FilteredActors
```

<a id="sym-1364097"></a>

## UWorldPartitionSubsystem::GetFilteredActorsPerContainer::__anonf8e01d5a0e02

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 362 · function

```
UWorldPartitionSubsystem::GetFilteredActorsPerContainer::__anonf8e01d5a0e02(const FActorContainerID& InContainerID, const FWorldPartitionActorFilter& InContainerFilter)
```

Лямбда AST · строки 362–375

```
361 Захват лямбды — [&DataLayerFiltersPerContainer, &ProcessFilter]
363 Вызывает check(!DataLayerFiltersPerContainer.Contains(InContainerID))
364 Объявляет — TMap<FSoftObjectPath,FWorldPartitionActorFilter::FDataLayerFilter>& DataLayerFilters = DataLayerFiltersPerContainer.Add(InContainerID);
366 Перебор — for (auto& [AssetPath, DataLayerFilter] : InContainerFilter.DataLayerFilters)
368   Вызывает DataLayerFilters.Add(AssetPath, DataLayerFilter)
371 Перебор — for (auto& [ActorGuid, WorldPartitionActorFilter] : InContainerFilter.GetChildFilters())
373   Вызывает ProcessFilter(FActorContainerID(InContainerID, ActorGuid), *WorldPartitionActorFilter)
```

<a id="sym-1364098"></a>

## UWorldPartitionSubsystem::GetFilteredActorsPerContainer::__anonf8e01d5a0f02

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 383 · function

```
UWorldPartitionSubsystem::GetFilteredActorsPerContainer::__anonf8e01d5a0f02(FName ContainerPackage)
```

Лямбда AST · строки 383–392

```
382 Захват лямбды — [this, &RegisteredContainers]
384 Если (UActorDescContainer** FoundContainer = RegisteredContainers.Find(ContainerPackage))
386   Возвращает *FoundContainer
389 Объявляет — UActorDescContainer* RegisteredContainer = UActorDescContainerSubsystem::GetChecked().RegisterContainer(UActorDescContainer::FInitializeParams{ ContainerPackage });
390 Вызывает RegisteredContainers.Add(ContainerPackage, RegisteredContainer)
391 Возвращает RegisteredContainer
```

<a id="sym-1364099"></a>

## UWorldPartitionSubsystem::GetFilteredActorsPerContainer::__anonf8e01d5a1002

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 395 · function

```
UWorldPartitionSubsystem::GetFilteredActorsPerContainer::__anonf8e01d5a1002(const FActorContainerID& InContainerID, const UActorDescContainer* InContainer, TSet<FName>& InOutVisitedPackageStack)
```

Лямбда AST · строки 395–443

```
394 Захват лямбды — [&FindOrRegisterContainer, &DataLayerFiltersPerContainer, &FilteredActors, &ProcessContainers, &InFilterTypes]
396 Если (InOutVisitedPackageStack.Contains(InContainer->GetContainerPackage()))
398   Завершает вызов без значения
400 Вызывает InOutVisitedPackageStack.Add(InContainer->GetContainerPackage())
402 Объявляет — const TMap<FSoftObjectPath, FWorldPartitionActorFilter::FDataLayerFilter>& DataLayerFilters = DataLayerFiltersPerContainer.FindChecked(InContainerID);
403 Цикл — for (FActorDescList::TConstIterator<> ActorDescIt(InContainer); ActorDescIt; ++ActorDescIt)
405   Если (ActorDescIt->GetDataLayers().Num() > 0)
407     Объявляет — bool bExcluded = false;
408     Перебор — for (FName DataLayerName : ActorDescIt->GetDataLayers())
410       Объявляет — FSoftObjectPath DataLayerAsset(DataLayerName.ToString());
411       Если (const FWorldPartitionActorFilter::FDataLayerFilter* DataLayerFilter = DataLayerFilters.Find(DataLayerAsset))
413         Если (DataLayerFilter->bIncluded)
415           Записывает в bExcluded значение false
416           Выходит из ближайшего цикла или switch — break;
418         Иначе
420           Записывает в bExcluded значение true
425     Если (bExcluded)
427       Вызывает FilteredActors.FindOrAdd(InContainerID).Add(ActorDescIt->GetGuid())
431   Если ((ActorDescIt->GetChildContainerFilterType() & InFilterTypes) != EWorldPartitionActorFilterType::None)
433     Если (const FWorldPartitionActorFilter* ChildFilter = ActorDescIt->GetChildContainerFilter())
435       Объявляет — UActorDescContainer* ChildContainer = FindOrRegisterContainer(ActorDescIt->GetChildContainerPackage());
436       Вызывает check(ChildContainer)
437       Вызывает ProcessContainers(FActorContainerID(InContainerID, ActorDescIt->GetGuid()), ChildContainer, InOutVisitedPackageStack)
442 Вызывает verify(InOutVisitedPackageStack.Remove(InContainer->GetContainerPackage()))
```

<a id="sym-1364100"></a>

## UWorldPartitionSubsystem::IsRunningConvertWorldPartitionCommandlet

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 462 · function

```
bool UWorldPartitionSubsystem::IsRunningConvertWorldPartitionCommandlet()
```

AST · строки 462–467

```
464 Объявляет — static UClass* WorldPartitionConvertCommandletClass = FindObject<UClass>(nullptr, TEXT("/Script/UnrealEd.WorldPartitionConvertCommandlet"), EFindObjectFlags::ExactClass);
465 Вызывает check(WorldPartitionConvertCommandletClass)
466 Возвращает GetRunningCommandletClass() && GetRunningCommandletClass()->IsChildOf(WorldPartitionConvertCommandletClass)
```

<a id="sym-1364101"></a>

## UWorldPartitionSubsystem::Initialize

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 471 · function

```
void UWorldPartitionSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 471–498

```
473 Вызывает Super::Initialize(Collection)
475 Ветка препроцессора — #if WITH_EDITOR
476   Записывает в bIsRunningConvertWorldPartitionCommandlet значение IsRunningConvertWorldPartitionCommandlet()
477   Если (bIsRunningConvertWorldPartitionCommandlet)
479     Завершает вызов без значения
483 Вызывает GetWorld()->OnWorldPartitionInitialized().AddUObject(this, &UWorldPartitionSubsystem::OnWorldPartitionInitialized)
484 Вызывает GetWorld()->OnWorldPartitionUninitialized().AddUObject(this, &UWorldPartitionSubsystem::OnWorldPartitionUninitialized)
485 Если (GetWorld()->IsGameWorld())
487   Ветка препроцессора — #if WITH_EDITOR
488     Вызывает FWorldDelegates::OnStartGameInstance.AddUObject(this, &UWorldPartitionSubsystem::OnStartGameInstance)
491   Вызывает FLevelStreamingDelegates::OnLevelBeginMakingVisible.AddUObject(this, &UWorldPartitionSubsystem::OnLevelBeginMakingVisible)
492   Вызывает FLevelStreamingDelegates::OnLevelBeginMakingInvisible.AddUObject(this, &UWorldPartitionSubsystem::OnLevelBeginMakingInvisible)
493   Вызывает FLevelStreamingDelegates::OnLevelStreamingTargetStateChanged.AddUObject(this, &UWorldPartitionSubsystem::OnLevelStreamingTargetStateChanged)
494   Вызывает FLevelStreamingDelegates::OnLevelStreamingStateChanged.AddUObject(this, &UWorldPartitionSubsystem::OnLevelStreamingStateChanged)
497 Вызывает OnWorldPartitionSubsystemInitialized.Broadcast(this, GetWorld())
```

<a id="sym-1364102"></a>

## UWorldPartitionSubsystem::Deinitialize

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 500 · function

```
void UWorldPartitionSubsystem::Deinitialize()
```

AST · строки 500–530

```
502 Ветка препроцессора — #if WITH_EDITOR
503   Если (bIsRunningConvertWorldPartitionCommandlet)
505     Вызывает Super::Deinitialize()
506     Завершает вызов без значения
510 Вызывает OnWorldPartitionSubsystemDeinitialized.Broadcast(this, GetWorld())
512 Вызывает GetWorld()->OnWorldPartitionInitialized().RemoveAll(this)
513 Вызывает GetWorld()->OnWorldPartitionUninitialized().RemoveAll(this)
514 Если (GetWorld()->IsGameWorld())
516   Вызывает FLevelStreamingDelegates::OnLevelBeginMakingVisible.RemoveAll(this)
517   Вызывает FLevelStreamingDelegates::OnLevelBeginMakingInvisible.RemoveAll(this)
518   Вызывает FLevelStreamingDelegates::OnLevelStreamingTargetStateChanged.RemoveAll(this)
519   Вызывает FLevelStreamingDelegates::OnLevelStreamingStateChanged.RemoveAll(this)
521   Ветка препроцессора — #if WITH_EDITOR
522     Вызывает FWorldDelegates::OnStartGameInstance.RemoveAll(this)
527 Вызывает check(!GetWorldPartition() || !GetWorldPartition()->IsInitialized())
529 Вызывает Super::Deinitialize()
```

<a id="sym-1364103"></a>

## UWorldPartitionSubsystem::DoesSupportWorldType

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 533 · function

```
bool UWorldPartitionSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

AST · строки 533–536

```
535 Возвращает Super::DoesSupportWorldType(WorldType) || WorldType == EWorldType::Inactive || WorldType == EWorldType::EditorPreview
```

<a id="sym-1364104"></a>

## UWorldPartitionSubsystem::ForEachWorldPartition

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 538 · function

```
void UWorldPartitionSubsystem::ForEachWorldPartition(TFunctionRef<bool (UWorldPartition *)> Func)
```

AST · строки 538–547

```
540 Перебор — for (UWorldPartition* WorldPartition : RegisteredWorldPartitions)
542   Если (!Func(WorldPartition))
544     Завершает вызов без значения
```

<a id="sym-1364105"></a>

## UWorldPartitionSubsystem::SetOverrideLoadingRange

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 550 · function

```
void UWorldPartitionSubsystem::SetOverrideLoadingRange(FName Name,int32 LoadingRange)
```

AST · строки 550–561

```
552 Если (LoadingRange >= 0)
554   Вызывает OverriddenLoadingRanges.Add(Name, LoadingRange)
556 Иначе
558   Вызывает OverriddenLoadingRanges.Remove(Name)
560 Операция — OverriddenLoadingRangesEpoch++
```

<a id="sym-1364106"></a>

## UWorldPartitionSubsystem::GetOverrideLoadingRange

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 563 · function

```
bool UWorldPartitionSubsystem::GetOverrideLoadingRange(FName Name,int32 & LoadingRange)
```

AST · строки 563–571

```
565 Если (int32* OverriddenLoadingRange = OverriddenLoadingRanges.Find(Name))
567   Записывает в LoadingRange значение *OverriddenLoadingRange
568   Возвращает true
570 Возвращает false
```

<a id="sym-1364107"></a>

## UWorldPartitionSubsystem::GetOverriddenLoadingRangesEpoch

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 573 · function

```
uint32 UWorldPartitionSubsystem::GetOverriddenLoadingRangesEpoch()
```

AST · строки 573–576

```
575 Возвращает OverriddenLoadingRangesEpoch
```

<a id="sym-1364108"></a>

## UWorldPartitionSubsystem::OnStartGameInstance

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 580 · function

```
void UWorldPartitionSubsystem::OnStartGameInstance(UGameInstance * GameInstance)
```

Передаёт управление InitDynamicLoadingRangeScale без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 580–583

```
582 Вызывает InitDynamicLoadingRangeScale()
```

<a id="sym-1364109"></a>

## UWorldPartitionSubsystem::OnWorldPartitionInitialized

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 586 · function

```
void UWorldPartitionSubsystem::OnWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

AST · строки 586–615

```
588 Если (RegisteredWorldPartitions.IsEmpty())
590   Записывает в DrawHandle значение UDebugDrawService::Register(TEXT("Game"), FDebugDrawDelegate::CreateUObject(this, &UWorldPartitionSubsystem::Draw))
593   Если (GetWorld()->IsGameWorld())
595     Записывает в LevelStreamingContinuouslyIncrementalGCWhileLevelsPendingPurge значение GLevelStreamingContinuouslyIncrementalGCWhileLevelsPendingPurge
596     Записывает в LevelStreamingContinuouslyIncrementalGCWhileActorsPendingPurge значение GLevelStreamingContinuouslyIncrementalGCWhileActorsPendingPurge
597     Записывает в LevelStreamingForceGCAfterLevelStreamedOut значение GLevelStreamingForceGCAfterLevelStreamedOut
599     Записывает в GLevelStreamingContinuouslyIncrementalGCWhileLevelsPendingPurge значение GLevelStreamingContinuouslyIncrementalGCWhileLevelsPendingPurgeForWP
600     Записывает в GLevelStreamingContinuouslyIncrementalGCWhileActorsPendingPurge значение GLevelStreamingContinuouslyIncrementalGCWhileActorsPendingPurgeForWP
601     Записывает в GLevelStreamingForceGCAfterLevelStreamedOut значение 0
605 Если (bHasBegunPlay)
607   Вызывает InWorldPartition->OnBeginPlay()
610 Вызывает check(!RegisteredWorldPartitions.Contains(InWorldPartition))
611 Вызывает RegisteredWorldPartitions.Add(InWorldPartition)
612 Вызывает IncrementalUpdateWorldPartitionsPendingAdd.Add(InWorldPartition)
613 Обновляет NumWorldPartitionServerStreamingEnabled операцией += с InWorldPartition->IsServerStreamingEnabled() ? 1 : 0
614 Вызывает check(NumWorldPartitionServerStreamingEnabled >= 0)
```

<a id="sym-1364110"></a>

## UWorldPartitionSubsystem::OnWorldPartitionUninitialized

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 617 · function

```
void UWorldPartitionSubsystem::OnWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

AST · строки 617–669

```
619 Вызывает check(RegisteredWorldPartitions.Contains(InWorldPartition))
620 Вызывает RegisteredWorldPartitions.Remove(InWorldPartition)
621 Вызывает IncrementalUpdateWorldPartitionsPendingAdd.Remove(InWorldPartition)
622 Вызывает IncrementalUpdateWorldPartitions.Remove(InWorldPartition)
623 Объявляет — const UWorld* OwningWorld = GetWorld();
624 Если (OwningWorld->IsGameWorld())
626   Объявляет — TOptional<TSet<TWeakObjectPtr<UWorldPartitionLevelStreamingDynamic>>*> PendingStreamingLevels;
627   Объявляет — auto GetPendingStreamingLevels = [this, InWorldPartition, &PendingStreamingLevels]() -> TSet<TWeakObjectPtr<UWorldPartitionLevelStreamingDynamic>>& { if (!PendingStreamingLevels.IsSet()) { PendingStreamingLevels = &WorldPartitionUninitializationPendingStreamingLevels.FindOrAdd(FSoftObjectPath(InWorldPartition)); } return *PendingStreamingLevels.GetValue(); };
636   Если (InWorldPartition->GetTypedOuter<UWorld>() != OwningWorld)
638     Объявляет — const FSoftObjectPath WorldPartition(InWorldPartition);
639     Перебор — for (ULevelStreaming* StreamingLevel : OwningWorld->GetStreamingLevels())
641       Объявляет — UWorldPartitionLevelStreamingDynamic* WorldPartitionStreamingLevel = Cast<UWorldPartitionLevelStreamingDynamic>(StreamingLevel);
642       Если (WorldPartitionStreamingLevel && (WorldPartitionStreamingLevel->GetOuterWorldPartition() == WorldPartition) && (WorldPartitionStreamingLevel->GetLevelStreamingState() != ELevelStreamingState::FailedToLoad))
646         Вызывает GetPendingStreamingLevels().Add(WorldPartitionStreamingLevel)
651 Обновляет NumWorldPartitionServerStreamingEnabled операцией -= с InWorldPartition->IsServerStreamingEnabled() ? 1 : 0
652 Вызывает check(NumWorldPartitionServerStreamingEnabled >= 0)
654 Если (RegisteredWorldPartitions.IsEmpty())
656   Если (GetWorld()->IsGameWorld())
658     Записывает в GLevelStreamingContinuouslyIncrementalGCWhileLevelsPendingPurge значение LevelStreamingContinuouslyIncrementalGCWhileLevelsPendingPurge
659     Записывает в GLevelStreamingContinuouslyIncrementalGCWhileActorsPendingPurge значение LevelStreamingContinuouslyIncrementalGCWhileActorsPendingPurge
660     Записывает в GLevelStreamingForceGCAfterLevelStreamedOut значение LevelStreamingForceGCAfterLevelStreamedOut
663   Если (DrawHandle.IsValid())
665     Вызывает UDebugDrawService::Unregister(DrawHandle)
666     Вызывает DrawHandle.Reset()
```

<a id="sym-1364111"></a>

## UWorldPartitionSubsystem::OnWorldPartitionUninitialized::__anonf8e01d5a1102

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 628 · function

```
TSet<TWeakObjectPtr<UWorldPartitionLevelStreamingDynamic>> & UWorldPartitionSubsystem::OnWorldPartitionUninitialized::__anonf8e01d5a1102()
```

Лямбда AST · строки 628–634

```
627 Захват лямбды — [this, InWorldPartition, &PendingStreamingLevels]
629 Если (!PendingStreamingLevels.IsSet())
631   Записывает в PendingStreamingLevels значение &WorldPartitionUninitializationPendingStreamingLevels.FindOrAdd(FSoftObjectPath(InWorldPartition))
633 Возвращает *PendingStreamingLevels.GetValue()
```

<a id="sym-1364112"></a>

## UWorldPartitionSubsystem::HasUninitializationPendingStreamingLevels

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 671 · function

```
bool UWorldPartitionSubsystem::HasUninitializationPendingStreamingLevels(const UWorldPartition * InWorldPartition) const
```

AST · строки 671–681

```
673 Если (const TSet<TWeakObjectPtr<UWorldPartitionLevelStreamingDynamic>>* PendingStreamingLevels = InWorldPartition ? WorldPartitionUninitializationPendingStreamingLevels.Find(FSoftObjectPath(InWorldPartition)) : nullptr)
675   Если (ensure(!PendingStreamingLevels->IsEmpty()))
677     Возвращает true
680 Возвращает false
```

<a id="sym-1364113"></a>

## IsLoadingOrPendingLoadStreamingLevel

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 683 · function

```
bool IsLoadingOrPendingLoadStreamingLevel(const ULevelStreaming * InStreamingLevel)
```

AST · строки 683–692

```
686 Если (InStreamingLevel && InStreamingLevel->IsA<UWorldPartitionLevelStreamingDynamic>())
688   Объявляет — const ELevelStreamingState CurrentState = InStreamingLevel->GetLevelStreamingState();
689   Возвращает ((CurrentState == ELevelStreamingState::Loading) || ((CurrentState == ELevelStreamingState::Removed || CurrentState == ELevelStreamingState::Unloaded) && InStreamingLevel->ShouldBeLoaded()))
691 Возвращает false
```

<a id="sym-1364114"></a>

## UWorldPartitionSubsystem::UpdateLoadingAndPendingLoadStreamingLevels

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 694 · function

```
void UWorldPartitionSubsystem::UpdateLoadingAndPendingLoadStreamingLevels(const ULevelStreaming * InStreamingLevel)
```

AST · строки 694–704

```
696 Если (IsLoadingOrPendingLoadStreamingLevel(InStreamingLevel))
698   Вызывает WorldPartitionLoadingAndPendingLoadStreamingLevels.Add(InStreamingLevel)
700 Иначе
702   Вызывает WorldPartitionLoadingAndPendingLoadStreamingLevels.Remove(InStreamingLevel)
```

<a id="sym-1364115"></a>

## UWorldPartitionSubsystem::OnLevelStreamingStateChanged

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 706 · function

```
void UWorldPartitionSubsystem::OnLevelStreamingStateChanged(UWorld * InWorld,const ULevelStreaming * InStreamingLevel,ULevel * LevelIfLoaded,ELevelStreamingState PreviousState,ELevelStreamingState NewState)
```

AST · строки 706–735

```
708 Если (InWorld != GetWorld())
710   Завершает вызов без значения
713 Вызывает UE_TRACE_WP_STREAMING_CONTAINER_STATE(InWorld, InStreamingLevel, NewState)
715 Вызывает UpdateLoadingAndPendingLoadStreamingLevels(InStreamingLevel)
717 Если ((NewState == ELevelStreamingState::Removed) || (NewState == ELevelStreamingState::FailedToLoad))
719   Если (const UWorldPartitionLevelStreamingDynamic* WorldPartitionStreamingLevel = Cast<const UWorldPartitionLevelStreamingDynamic>(InStreamingLevel))
721     Вызывает check(InWorld->IsGameWorld())
722     Объявляет — const FSoftObjectPath& WorldPartition = WorldPartitionStreamingLevel->GetOuterWorldPartition();
723     Если (TSet<TWeakObjectPtr<UWorldPartitionLevelStreamingDynamic>>* PendingStreamingLevels = WorldPartitionUninitializationPendingStreamingLevels.Find(WorldPartition))
725       Если (PendingStreamingLevels->Remove(WorldPartitionStreamingLevel))
727         Если (PendingStreamingLevels->IsEmpty())
729           Вызывает WorldPartitionUninitializationPendingStreamingLevels.Remove(WorldPartition)
```

<a id="sym-1364116"></a>

## UWorldPartitionSubsystem::OnLevelBeginMakingVisible

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 737 · function

```
void UWorldPartitionSubsystem::OnLevelBeginMakingVisible(UWorld * InWorld,const ULevelStreaming * InStreamingLevel,ULevel * InLoadedLevel)
```

AST · строки 737–749

```
739 Если ((InWorld != GetWorld()) || !GetWorld()->IsGameWorld())
741   Завершает вызов без значения
744 Если (UWorldPartition* WorldPartition = InLoadedLevel->GetWorldPartition())
746   Вызывает check(WorldPartition != InWorld->GetWorldPartition())
747   Вызывает WorldPartition->Initialize(InWorld, InStreamingLevel->LevelTransform)
```

<a id="sym-1364117"></a>

## UWorldPartitionSubsystem::OnLevelBeginMakingInvisible

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 751 · function

```
void UWorldPartitionSubsystem::OnLevelBeginMakingInvisible(UWorld * InWorld,const ULevelStreaming * InStreamingLevel,ULevel * InLoadedLevel)
```

AST · строки 751–765

```
753 Если ((InWorld != GetWorld()) || !GetWorld()->IsGameWorld())
755   Завершает вызов без значения
758 Если (UWorldPartition* WorldPartition = InLoadedLevel->GetWorldPartition())
760   Вызывает check(WorldPartition != InWorld->GetWorldPartition())
761   Вызывает check(WorldPartition->GetWorld() == GetWorld())
762   Вызывает check(InLoadedLevel == WorldPartition->GetTypedOuter<UWorld>()->PersistentLevel)
763   Вызывает WorldPartition->Uninitialize()
```

<a id="sym-1364118"></a>

## UWorldPartitionSubsystem::OnLevelStreamingTargetStateChanged

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 767 · function

```
void UWorldPartitionSubsystem::OnLevelStreamingTargetStateChanged(UWorld * InWorld,const ULevelStreaming * InStreamingLevel,ULevel * InLevelIfLoaded,ELevelStreamingState InCurrentState,ELevelStreamingTargetState InPrevTarget,ELevelStreamingTargetState InNewTarget)
```

AST · строки 767–786

```
769 Если (InWorld != GetWorld())
771   Завершает вызов без значения
774 Вызывает UpdateLoadingAndPendingLoadStreamingLevels(InStreamingLevel)
777 Если (InLevelIfLoaded && InNewTarget != ELevelStreamingTargetState::LoadedVisible)
779   Объявляет — UWorldPartition* WorldPartition = InLevelIfLoaded->GetTypedOuter<UWorld>()->GetWorldPartition();
780   Если (WorldPartition && WorldPartition->IsInitialized() && !WorldPartition->CanStream())
782     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionSubsystem::OnLevelStreamingTargetStateChanged)
783     Вызывает UWorldPartitionSubsystem::UpdateStreamingStateInternal(InWorld, WorldPartition)
```

<a id="sym-1364119"></a>

## UWorldPartitionSubsystem::RegisterStreamingSourceProvider

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 788 · function

```
void UWorldPartitionSubsystem::RegisterStreamingSourceProvider(IWorldPartitionStreamingSourceProvider * StreamingSource)
```

AST · строки 788–793

```
790 Объявляет — bool bIsAlreadyInSet = false;
791 Вызывает StreamingSourceProviders.Add(StreamingSource, &bIsAlreadyInSet)
792 Вызывает UE_CLOGF(bIsAlreadyInSet, LogWorldPartition, Warning, "Streaming source provider already registered.")
```

<a id="sym-1364120"></a>

## UWorldPartitionSubsystem::IsStreamingSourceProviderRegistered

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 795 · function

```
bool UWorldPartitionSubsystem::IsStreamingSourceProviderRegistered(IWorldPartitionStreamingSourceProvider * StreamingSource) const
```

Возвращает результат StreamingSourceProviders.Contains с аргументами StreamingSource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 795–798

```
797 Возвращает StreamingSourceProviders.Contains(StreamingSource)
```

<a id="sym-1364121"></a>

## UWorldPartitionSubsystem::UnregisterStreamingSourceProvider

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 800 · function

```
bool UWorldPartitionSubsystem::UnregisterStreamingSourceProvider(IWorldPartitionStreamingSourceProvider * StreamingSource)
```

AST · строки 800–803

```
802 Возвращает !!StreamingSourceProviders.Remove(StreamingSource)
```

<a id="sym-1364122"></a>

## UWorldPartitionSubsystem::GetStreamingSourceProviders

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 805 · function

```
TSet<IWorldPartitionStreamingSourceProvider * > UWorldPartitionSubsystem::GetStreamingSourceProviders() const
```

AST · строки 805–819

```
807 Объявляет — TSet<IWorldPartitionStreamingSourceProvider*> Result = StreamingSourceProviders;
808 Если (!Result.IsEmpty() && IsStreamingSourceProviderFiltered.IsBound())
810   Цикл — for (auto It = Result.CreateIterator(); It; ++It)
812     Если (IsStreamingSourceProviderFiltered.Execute(*It))
814       Вызывает It.RemoveCurrent()
818 Возвращает Result
```

<a id="sym-1364123"></a>

## UWorldPartitionSubsystem::Tick

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 821 · function

```
void UWorldPartitionSubsystem::Tick(float DeltaSeconds)
```

AST · строки 821–841

```
823 Вызывает Super::Tick(DeltaSeconds)
825 Перебор — for (UWorldPartition* RegisteredWorldPartition : RegisteredWorldPartitions)
827   Вызывает RegisteredWorldPartition->Tick(DeltaSeconds)
829   Если (GDrawRuntimeHash3D && CanDebugDraw())
831     Вызывает RegisteredWorldPartition->DrawRuntimeHash3D()
834   Ветка препроцессора — #if WITH_EDITOR
835     Если (!GetWorld()->IsGameWorld())
837       Вызывает RegisteredWorldPartition->DrawRuntimeHashPreview()
```

<a id="sym-1364124"></a>

## UWorldPartitionSubsystem::GetTickableTickType

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 843 · function

```
ETickableTickType UWorldPartitionSubsystem::GetTickableTickType() const
```

AST · строки 843–846

```
845 Возвращает IsTemplate() ? ETickableTickType::Never : ETickableTickType::Always
```

<a id="sym-1364125"></a>

## UWorldPartitionSubsystem::GetStatId

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 848 · function

```
TStatId UWorldPartitionSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UWorldPartitionSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 848–851

```
850 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UWorldPartitionSubsystem, STATGROUP_Tickables)
```

<a id="sym-1364126"></a>

## UWorldPartitionSubsystem::IsAllStreamingCompleted

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 853 · function

```
bool UWorldPartitionSubsystem::IsAllStreamingCompleted()
```

AST · строки 853–856

```
855 Возвращает const_cast<UWorldPartitionSubsystem*>(this)->IsStreamingCompleted()
```

<a id="sym-1364127"></a>

## UWorldPartitionSubsystem::IsStreamingCompleted

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 858 · function

```
bool UWorldPartitionSubsystem::IsStreamingCompleted(const IWorldPartitionStreamingSourceProvider * InStreamingSourceProvider) const
```

AST · строки 858–894

```
862 Объявляет — TArray<FWorldPartitionStreamingSource> WorldStreamingSources;
864 Если (InStreamingSourceProvider)
866   Если (!InStreamingSourceProvider->GetStreamingSources(WorldStreamingSources))
868     Возвращает true
872 Перебор — for (UWorldPartition* RegisteredWorldPartition : RegisteredWorldPartitions)
874   Объявляет — TArray<FWorldPartitionStreamingSource> LocalStreamingSources;
876   Если (InStreamingSourceProvider)
878     Объявляет — const FTransform WorldToLocal = RegisteredWorldPartition->GetInstanceTransform().Inverse();
880     Записывает в LocalStreamingSources значение WorldStreamingSources
881     Перебор — for (FWorldPartitionStreamingSource& StreamingSource : LocalStreamingSources)
883       Записывает в StreamingSource.Location значение WorldToLocal.TransformPosition(StreamingSource.Location)
884       Записывает в StreamingSource.Rotation значение WorldToLocal.TransformRotation(StreamingSource.Rotation.Quaternion()).Rotator()
888   Если (!RegisteredWorldPartition->IsStreamingCompleted(InStreamingSourceProvider ? &LocalStreamingSources : nullptr))
890     Возвращает false
893 Возвращает true
```

<a id="sym-1364128"></a>

## UWorldPartitionSubsystem::IsStreamingCompleted

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 896 · function

```
bool UWorldPartitionSubsystem::IsStreamingCompleted(EWorldPartitionRuntimeCellState QueryState,const TArray<FWorldPartitionStreamingQuerySource> & QuerySources,bool bExactState) const
```

AST · строки 896–916

```
898 Перебор — for (UWorldPartition* RegisteredWorldPartition : RegisteredWorldPartitions)
900   Объявляет — const FTransform WorldToLocal = RegisteredWorldPartition->GetInstanceTransform().Inverse();
902   Объявляет — TArray<FWorldPartitionStreamingQuerySource> LocalQuerySources = QuerySources;
903   Перебор — for (FWorldPartitionStreamingQuerySource& QuerySource : LocalQuerySources)
905     Записывает в QuerySource.Location значение WorldToLocal.TransformPosition(QuerySource.Location)
906     Записывает в QuerySource.Rotation значение WorldToLocal.TransformRotation(QuerySource.Rotation.Quaternion()).Rotator()
909   Если (!RegisteredWorldPartition->IsStreamingCompleted(QueryState, LocalQuerySources, bExactState))
911     Возвращает false
915 Возвращает true
```

<a id="sym-1364129"></a>

## UWorldPartitionSubsystem::DumpWorldPartitions

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 918 · function

```
void UWorldPartitionSubsystem::DumpWorldPartitions(FOutputDevice & OutputDevice) const
```

AST · строки 918–928

```
920 Если (RegisteredWorldPartitions.Num() > 0)
922   Вызывает OutputDevice.Logf(TEXT("Registered World Partitions for %s:"), *GetWorld()->GetPathName())
923   Объявляет — TArray<FString> WorldPartitions;
924   Вызывает Algo::ForEach(RegisteredWorldPartitions, [&WorldPartitions](const UWorldPartition* WorldPartition) { WorldPartitions.Add(WorldPartition->GetPathName()); })
925   Вызывает WorldPartitions.Sort()
926   Вызывает Algo::ForEach(WorldPartitions, [&OutputDevice](const FString& WorldPartition) { OutputDevice.Logf(TEXT("  - %s"), *WorldPartition); })
```

<a id="sym-1364130"></a>

## UWorldPartitionSubsystem::DumpWorldPartitions::__anonf8e01d5a1202

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 924 · function

```
UWorldPartitionSubsystem::DumpWorldPartitions::__anonf8e01d5a1202(const UWorldPartition* WorldPartition)
```

Лямбда AST · строки 924–924

```
924 Захват лямбды — [&WorldPartitions]
924 Вызывает WorldPartitions.Add(WorldPartition->GetPathName())
```

<a id="sym-1364131"></a>

## UWorldPartitionSubsystem::DumpWorldPartitions::__anonf8e01d5a1302

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 926 · function

```
UWorldPartitionSubsystem::DumpWorldPartitions::__anonf8e01d5a1302(const FString& WorldPartition)
```

Лямбда AST · строки 926–926

```
926 Захват лямбды — [&OutputDevice]
926 Вызывает OutputDevice.Logf(TEXT("  - %s"), *WorldPartition)
```

<a id="sym-1364132"></a>

## UWorldPartitionSubsystem::DumpStreamingSources

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 930 · function

```
void UWorldPartitionSubsystem::DumpStreamingSources(FOutputDevice & OutputDevice) const
```

AST · строки 930–940

```
932 Если (StreamingSources.Num() > 0)
934   Вызывает OutputDevice.Logf(TEXT("Streaming Sources for %s:"), *GetWorld()->GetPathName())
935   Перебор — for (const FWorldPartitionStreamingSource& StreamingSource : StreamingSources)
937     Вызывает OutputDevice.Logf(TEXT("  - %s: %s"), *StreamingSource.Name.ToString(), *StreamingSource.ToString())
```

<a id="sym-1364133"></a>

## UWorldPartitionSubsystem::IsServer

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 952 · function

```
bool UWorldPartitionSubsystem::IsServer(const UWorld * InWorld)
```

AST · строки 952–957

```
954 Объявляет — const ENetMode NetMode = InWorld->GetNetMode();
955 Объявляет — const bool bIsServer = (NetMode == NM_DedicatedServer || NetMode == NM_ListenServer);
956 Возвращает bIsServer
```

<a id="sym-1364134"></a>

## UWorldPartitionSubsystem::HasAnyWorldPartitionServerStreamingEnabled

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 959 · function

```
bool UWorldPartitionSubsystem::HasAnyWorldPartitionServerStreamingEnabled() const
```

AST · строки 959–962

```
961 Возвращает (NumWorldPartitionServerStreamingEnabled > 0)
```

<a id="sym-1364135"></a>

## UWorldPartitionSubsystem::UpdateServerClientsVisibleLevelNames

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 964 · function

```
void UWorldPartitionSubsystem::UpdateServerClientsVisibleLevelNames()
```

AST · строки 964–986

```
966 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionSubsystem::UpdateServerClientsVisibleLevelNames)
967 Объявляет — UWorld* World = GetWorld();
968 Если (IsServer(World))
970   Вызывает ServerClientsVisibleLevelNames.Reset()
971   Если (const UNetDriver* NetDriver = World->GetNetDriver())
973     Перебор — for (UNetConnection* Connection : NetDriver->ClientConnections)
975       Вызывает ServerClientsVisibleLevelNames.Add(Connection->GetClientWorldPackageName())
976       Вызывает ServerClientsVisibleLevelNames.Append(Connection->ClientVisibleLevelNames)
977       Вызывает ServerClientsVisibleLevelNames.Append(Connection->GetClientMakingVisibleLevelNames())
980   Объявляет — FHashBuilder HashBuilder;
981   Объявляет — TArray<FName> SortedServerClientsVisibleLevelNames = ServerClientsVisibleLevelNames.Array();
982   Вызывает SortedServerClientsVisibleLevelNames.Sort(FNameFastLess())
983   Операция — HashBuilder << SortedServerClientsVisibleLevelNames
984   Записывает в ServerClientsVisibleLevelsHash значение HashBuilder.GetHash()
```

<a id="sym-1364136"></a>

## UWorldPartitionSubsystem::UpdateStreamingSources

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 988 · function

```
void UWorldPartitionSubsystem::UpdateStreamingSources()
```

AST · строки 988–1106

```
990 Если (!GUpdateStreamingSources)
992   Завершает вызов без значения
995 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionSubsystem::UpdateStreamingSources)
997 Вызывает StreamingSources.Reset()
999 Объявляет — const UWorld* World = GetWorld();
1000 Объявляет — bool bIsUsingReplayStreamingSources = false;
1001 Если (AWorldPartitionReplay::IsPlaybackEnabled(World))
1003   Если (const UWorldPartition* WorldPartition = World->GetWorldPartition())
1005     Записывает в bIsUsingReplayStreamingSources значение WorldPartition->Replay->GetReplayStreamingSources(StreamingSources)
1009 Если (!bIsUsingReplayStreamingSources)
1011   Объявляет — const bool bIsServer = IsServer(World);
1012   Объявляет — const bool bServerStreamingEnabled = HasAnyWorldPartitionServerStreamingEnabled();
1013   Если (!bIsServer || bServerStreamingEnabled || AWorldPartitionReplay::IsRecordingEnabled(World))
1015     Объявляет — bool bAllowPlayerControllerStreamingSources = true;
1016     Ветка препроцессора — #if WITH_EDITOR
1017       Если (UWorldPartition::IsSimulating())
1020         Объявляет — const FVector ViewLocation = GCurrentLevelEditingViewportClient->GetViewLocation();
1021         Объявляет — const FRotator ViewRotation = GCurrentLevelEditingViewportClient->GetViewRotation();
1022         Вызывает StreamingSources.Add(FWorldPartitionStreamingSource(NAME_SIEStreamingSource, ViewLocation, ViewRotation, EStreamingSourceTargetState::Activated, /*bBlockOnSlowLoading=*/false, EStreamingSourcePriority::Default, false))
1023         Записывает в bAllowPlayerControllerStreamingSources значение false
1029     Вызывает SCOPE_CYCLE_COUNTER(STAT_WorldPartitionUpdateStreamingStateExternal)
1030     Вызывает CSV_SCOPED_TIMING_STAT(WorldPartition, GetStreamingSourceProviders)
1032     Объявляет — TArray<FWorldPartitionStreamingSource> ProviderStreamingSources;
1033     Перебор — for (IWorldPartitionStreamingSourceProvider* StreamingSourceProvider : GetStreamingSourceProviders())
1035       Если (bAllowPlayerControllerStreamingSources || !Cast<APlayerController>(StreamingSourceProvider->GetStreamingSourceOwner()))
1037         Вызывает ProviderStreamingSources.Reset()
1038         Если (StreamingSourceProvider->GetStreamingSources(ProviderStreamingSources))
1040           Перебор — for (FWorldPartitionStreamingSource& ProviderStreamingSource : ProviderStreamingSources)
1042             Вызывает StreamingSources.Add(MoveTemp(ProviderStreamingSource))
1055   Если (bIsServer && bServerStreamingEnabled)
1058     Объявляет — const int32 LocationQuantization = UWorldPartitionStreamingPolicy::IsUpdateStreamingOptimEnabled() && (FWorldPartitionStreamingSource::GetLocationQuantization() > 0.f) ? FWorldPartitionStreamingSource::GetLocationQuantization() : 0.f;
1059     Объявляет — const float ExtraRadius = FMath::Max<int32>(FMath::Max<int32>(GServerStreamingSourceMinimumExtraRadius, LocationQuantization * 2), 0);
1061     Объявляет — const int32 RotationQuantization = UWorldPartitionStreamingPolicy::IsUpdateStreamingOptimEnabled() && (FWorldPartitionStreamingSource::GetRotationQuantization() > 0.f) ? FWorldPartitionStreamingSource::GetRotationQuantization() : 0.f;
1062     Объявляет — const float ExtraAngle = FMath::Max<int32>(FMath::Max<int32>(GServerStreamingSourceMinimumExtraAngle, RotationQuantization * 2), 0);
1063     Перебор — for (FWorldPartitionStreamingSource& StreamingSource : StreamingSources)
1065       Объявляет — FSetStreamingSourceExtraRadius SetExtraRadius(StreamingSource, ExtraRadius);
1066       Объявляет — FSetStreamingSourceExtraAngle SetExtraAngle(StreamingSource, ExtraAngle);
1071 Перебор — for (auto& Pair : StreamingSourcesVelocity)
1073   Вызывает Pair.Value.Invalidate()
1076 Записывает в StreamingSourcesHash значение 0
1078 Объявляет — const double CurrentTime = World->GetTimeSeconds();
1079 Перебор — for (FWorldPartitionStreamingSource& StreamingSource : StreamingSources)
1082   Если (!StreamingSource.Name.IsNone())
1084     Объявляет — FStreamingSourceVelocity& SourceVelocity = StreamingSourcesVelocity.FindOrAdd(StreamingSource.Name, FStreamingSourceVelocity(StreamingSource.Name));
1085     Записывает в StreamingSource.Velocity значение SourceVelocity.GetAverageVelocity(StreamingSource.Location, CurrentTime)
1089   Вызывает StreamingSource.UpdateHash()
1091   Записывает в StreamingSourcesHash значение HashCombine(StreamingSourcesHash, StreamingSource.GetHash())
1093   Вызывает UE_TRACE_WP_STREAMING_SOURCE_STATE(World, StreamingSource)
1096 Вызывает UE_TRACE_WP_STREAMING_SOURCE_END_UPDATES(World)
1099 Цикл — for (auto It(StreamingSourcesVelocity.CreateIterator()); It; ++It)
1101   Если (!It.Value().IsValid())
1103     Вызывает It.RemoveCurrent()
```

<a id="sym-1364137"></a>

## UWorldPartitionSubsystem::GetStreamingSources

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1108 · function

```
void UWorldPartitionSubsystem::GetStreamingSources(const UWorldPartition * InWorldPartition,TArray<FWorldPartitionStreamingSource> & OutStreamingSources) const
```

AST · строки 1108–1139

```
1110 Объявляет — const bool bIsServer = InWorldPartition->IsServer();
1111 Объявляет — const bool bIsServerStreamingEnabled = InWorldPartition->IsServerStreamingEnabled();
1112 Объявляет — const bool bIncludeStreamingSources = (!bIsServer || bIsServerStreamingEnabled || AWorldPartitionReplay::IsRecordingEnabled(GetWorld()));
1114 Если (bIncludeStreamingSources)
1116   Вызывает OutStreamingSources.Append(StreamingSources)
1118 Ветка препроцессора — #if WITH_EDITOR
1119   Вложенное определение — else if (UWorldPartition::IsSimulating())
1129 Если (OutStreamingSources.Num() && InWorldPartition->HasInstanceTransform())
1131   Объявляет — const FTransform WorldToLocal = InWorldPartition->GetInstanceTransform().Inverse();
1132   Перебор — for (FWorldPartitionStreamingSource& StreamingSource : OutStreamingSources)
1134     Записывает в StreamingSource.Location значение WorldToLocal.TransformPosition(StreamingSource.Location)
1135     Записывает в StreamingSource.Rotation значение WorldToLocal.TransformRotation(StreamingSource.Rotation.Quaternion()).Rotator()
1136     Записывает в StreamingSource.Velocity значение WorldToLocal.TransformVector(StreamingSource.Velocity)
```

<a id="sym-1364138"></a>

## UWorldPartitionSubsystem::UpdateStreamingSourcesVelocity

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1141 · function

```
void UWorldPartitionSubsystem::UpdateStreamingSourcesVelocity(const UWorldPartition * InWorldPartition,TArray<FWorldPartitionStreamingSource> & InOutStreamingSources) const
```

AST · строки 1141–1155

```
1143 Если (InOutStreamingSources.Num())
1145   Объявляет — const FTransform WorldToLocal = InWorldPartition->GetInstanceTransform().Inverse();
1146   Перебор — for (FWorldPartitionStreamingSource& StreamingSourceToUpdate : InOutStreamingSources)
1149     Если (const FWorldPartitionStreamingSource* StreamingSource = StreamingSources.FindByPredicate([Name = StreamingSourceToUpdate.Name](const FWorldPartitionStreamingSource& Source) { return Source.Name == Name; }))
1151       Записывает в StreamingSourceToUpdate.Velocity значение WorldToLocal.TransformVector(StreamingSource->Velocity)
```

<a id="sym-1364139"></a>

## UWorldPartitionSubsystem::UpdateStreamingSourcesVelocity::__anonf8e01d5a1402

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1149 · function

```
UWorldPartitionSubsystem::UpdateStreamingSourcesVelocity::__anonf8e01d5a1402(const FWorldPartitionStreamingSource& Source)
```

Лямбда AST · строки 1149–1149

```
1149 Захват лямбды — [Name = StreamingSourceToUpdate.Name]
1149 Возвращает Source.Name == Name
```

<a id="sym-1364140"></a>

## UWorldPartitionSubsystem::OnWorldBeginPlay

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1157 · function

```
void UWorldPartitionSubsystem::OnWorldBeginPlay(UWorld & InWorld)
```

AST · строки 1157–1166

```
1159 Вызывает Super::OnWorldBeginPlay(InWorld)
1161 Записывает в bHasBegunPlay значение true
1162 Перебор — for (UWorldPartition* RegisteredWorldPartition : RegisteredWorldPartitions)
1164   Вызывает RegisteredWorldPartition->OnBeginPlay()
```

<a id="sym-1364141"></a>

## UWorldPartitionSubsystem::OnUpdateStreamingState

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1168 · function

```
void UWorldPartitionSubsystem::OnUpdateStreamingState()
```

AST · строки 1168–1173

```
1170 Вызывает SCOPE_CYCLE_COUNTER(STAT_WorldPartitionUpdateStreamingState)
1172 Вызывает UWorldPartitionSubsystem::UpdateStreamingStateInternal(GetWorld())
```

<a id="sym-1364142"></a>

## UWorldPartitionSubsystem::OnWorldComponentsUpdated

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1175 · function

```
void UWorldPartitionSubsystem::OnWorldComponentsUpdated(UWorld & World)
```

AST · строки 1175–1192

```
1177 Вызывает Super::OnWorldComponentsUpdated(World)
1179 Ветка препроцессора — #if WITH_EDITOR
1181   Если (IsRunningCookCommandlet())
1183     Перебор — for (AActor* Actor : World.PersistentLevel->Actors)
1185       Если (IsValid(Actor))
1187         Вызывает FWorldPartitionLevelHelper::ApplyConstructionScriptPropertyOverridesFromAnnotation(Actor)
```

<a id="sym-1364143"></a>

## UWorldPartitionSubsystem::IncrementalUpdateStreamingState

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1194 · function

```
bool UWorldPartitionSubsystem::IncrementalUpdateStreamingState()
```

AST · строки 1194–1229

```
1196 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionSubsystem::IncrementalUpdateStreamingState)
1197 Вызывает check(GUpdateStreamingStateTimeLimit > 0.f)
1200 Если (IncrementalUpdateWorldPartitions.IsEmpty())
1202   Вызывает IncrementalUpdateWorldPartitions.Append(RegisteredWorldPartitions)
1203   Вызывает IncrementalUpdateWorldPartitionsPendingAdd.Reset()
1206 Иначе
1206   Если (!IncrementalUpdateWorldPartitionsPendingAdd.IsEmpty())
1208     Вызывает IncrementalUpdateWorldPartitions.Append(IncrementalUpdateWorldPartitionsPendingAdd)
1209     Вызывает IncrementalUpdateWorldPartitionsPendingAdd.Reset()
1212 Объявляет — const double StartTime = FPlatformTime::Seconds();
1213 Цикл — for (auto It = IncrementalUpdateWorldPartitions.CreateIterator(); It; ++It)
1215   Объявляет — UWorldPartition* RegisteredWorldPartition = *It;
1216   Если (RegisteredWorldPartition->StreamingPolicy)
1218     Вызывает RegisteredWorldPartition->StreamingPolicy->UpdateStreamingState()
1220   Вызывает It.RemoveCurrent()
1222   Объявляет — const double DeltaTime = (FPlatformTime::Seconds() - StartTime) * 1000;
1223   Если (DeltaTime > GUpdateStreamingStateTimeLimit)
1225     Выходит из ближайшего цикла или switch — break;
1228 Возвращает IncrementalUpdateWorldPartitions.IsEmpty()
```

<a id="sym-1364144"></a>

## IsHighPriorityLoading

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1231 · function

```
bool IsHighPriorityLoading(const UWorld * InWorld)
```

AST · строки 1231–1236

```
1233 Объявляет — const AWorldSettings* WorldSettings = InWorld ? InWorld->GetWorldSettings(false, false) : nullptr;
1234 Объявляет — const bool bHighPriorityLoading = ensure(WorldSettings) ? (WorldSettings->bHighPriorityLoadingLocal || WorldSettings->bHighPriorityLoading) : false;
1235 Возвращает bHighPriorityLoading
```

<a id="sym-1364145"></a>

## UWorldPartitionSubsystem::UpdateStreamingStateInternal

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1238 · function

```
void UWorldPartitionSubsystem::UpdateStreamingStateInternal(const UWorld * InWorld,UWorldPartition * InWorldPartition)
```

AST с фрагментами · строки 1238–1439

```
1240 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionSubsystem::UpdateStreamingState)
1242 Объявляет — const UWorld* World = InWorld;
1243 Если (!World->IsGameWorld())
1245   Завершает вызов без значения
1249 Объявляет — UWorldPartitionSubsystem* WorldPartitionSubsystem = UWorld::GetSubsystem<UWorldPartitionSubsystem>(World);
1250 Вызывает check(WorldPartitionSubsystem || InWorldPartition)
1251 Если (!InWorldPartition && (WorldPartitionSubsystem == nullptr || WorldPartitionSubsystem->RegisteredWorldPartitions.IsEmpty()))
1253   Завершает вызов без значения
1256 Операция — ON_SCOPE_EXIT { if (WorldPartitionSubsystem) { WorldPartitionSubsystem->OnStreamingStateUpdated().Broadcast(); } }
1264 Объявляет — TArray<TObjectPtr<UWorldPartition>> RegisteredWorldPartitionsCopy;
1265 Объявляет — auto GetRegisteredWorldPartitionsCopy = [&RegisteredWorldPartitionsCopy, InWorldPartition, WorldPartitionSubsystem]() { if (RegisteredWorldPartitionsCopy.IsEmpty()) { // Make temp copy of array as UpdateStreamingState may FlushAsyncLoading, which may add a new world partition to RegisteredWorldPartitions while iterating RegisteredWorldPartitionsCopy = InWorldPartition ? TArray<TObjectPtr<UWorldPartition>>({ InWorldPartition }) : (WorldPartitionSubsystem) ? WorldPartitionSubsystem->RegisteredWorldPartitions : TArray<TObjectPtr<UWorldPartition>>{}; } return RegisteredWorldPartitionsCopy; };
1275 Если (WorldPartitionSubsystem)
1278   Вызывает WorldPartitionSubsystem->UpdateStreamingSources()
1280   Вызывает WorldPartitionSubsystem->UpdateServerClientsVisibleLevelNames()
1283 Объявляет — const bool bIsServer = IsServer(InWorld);
1284 Объявляет — const bool bServerStreamingEnabled = bIsServer && WorldPartitionSubsystem && WorldPartitionSubsystem->HasAnyWorldPartitionServerStreamingEnabled();
1285 Объявляет — const int32 WorldPartitionUpdateCount = InWorldPartition ? 1 : (WorldPartitionSubsystem) ? WorldPartitionSubsystem->RegisteredWorldPartitions.Num() : 0;
1287 Объявляет — const bool bIsInBlockTillLevelStreamingCompleted = InWorld->GetIsInBlockTillLevelStreamingCompleted();
1288 Объявляет — const bool bForceDisableIncrementalUpdate = IsHighPriorityLoading(InWorld) || !InWorld->bMatchStarted || InWorld->IsInSeamlessTravel() || bIsInBlockTillLevelStreamingCompleted;
1289 Объявляет — const bool bIncrementalUpdate = (GUpdateStreamingStateTimeLimit > 0.f) && (WorldPartitionUpdateCount > 1) && !bForceDisableIncrementalUpdate && (!bIsServer || bServerStreamingEnabled);
1294 Ветка препроцессора — #if WITH_EDITOR
1295   Если (WorldPartitionSubsystem)
1297     Вызывает WorldPartitionSubsystem->UpdateDynamicLoadingRangeScale()
1302 Если (bIncrementalUpdate)
1305   Если (WorldPartitionSubsystem && !WorldPartitionSubsystem->IncrementalUpdateStreamingState())
1307     Завершает вызов без значения
1310 Иначе
1312   Перебор — for (UWorldPartition* RegisteredWorldPartition : GetRegisteredWorldPartitionsCopy())
1314     Если (RegisteredWorldPartition->StreamingPolicy)
1316       Вызывает RegisteredWorldPartition->StreamingPolicy->UpdateStreamingState()
1322 Объявляет — TArray<const UWorldPartitionRuntimeCell*> ToLoadCells;
1323 Объявляет — TArray<const UWorldPartitionRuntimeCell*> ToActivateCells;
1324 Перебор — for (UWorldPartition* RegisteredWorldPartition : GetRegisteredWorldPartitionsCopy())
1326   Если (RegisteredWorldPartition->StreamingPolicy)
1328     Вызывает RegisteredWorldPartition->StreamingPolicy->GetCellsToUpdate(ToLoadCells, ToActivateCells)
1334 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SortStreamingCellsByImportance)
1335 Вызывает Algo::Sort(ToActivateCells, [](const UWorldPartitionRuntimeCell* CellA, const UWorldPartitionRuntimeCell* CellB) { return CellA->SortCompare(CellB) < 0; })
1336 Вызывает Algo::Sort(ToLoadCells, [](const UWorldPartitionRuntimeCell* CellA, const UWorldPartitionRuntimeCell* CellB) { return CellA->SortCompare(CellB) < 0; })
1340 Объявляет — int32 MaxCellsToLoad = MAX_int32;
1342 Если (WorldPartitionSubsystem)
1344   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GetMaxCellsToLoad)
1346   Если (!bIsServer && !bIsInBlockTillLevelStreamingCompleted && (GMaxLoadingStreamingCells > 0))
1348     Записывает в MaxCellsToLoad значение GMaxLoadingStreamingCells
1350     Цикл — for (auto It = WorldPartitionSubsystem->WorldPartitionLoadingAndPendingLoadStreamingLevels.CreateIterator(); It; ++It)
1352       Объявляет — const ULevelStreaming* InStreamingLevel = It->Get();
1353       Если (IsLoadingOrPendingLoadStreamingLevel(InStreamingLevel))
1355         Если (!--MaxCellsToLoad)
1357           Выходит из ближайшего цикла или switch — break;
1360       Иначе
1362         Вызывает It.RemoveCurrent()
1370 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ToActivateCells)
1372 Перебор — for (const UWorldPartitionRuntimeCell* Cell : ToActivateCells)
1374   Вызывает Cell->GetOuterWorld()->GetWorldPartition()->StreamingPolicy->SetCellStateToActivated(Cell, MaxCellsToLoad)
1379 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ToLoadCells)
1380 Перебор — for (const UWorldPartitionRuntimeCell* Cell : ToLoadCells)
1382   Вызывает Cell->GetOuterWorld()->GetWorldPartition()->StreamingPolicy->SetCellStateToLoaded(Cell, MaxCellsToLoad)
1387 Объявляет — TArray<const UWorldPartitionRuntimeCell*> PendingToLoadCells;
1388 Объявляет — TArray<const UWorldPartitionRuntimeCell*> PendingToActivateCells;
1390 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildPendingCells)
1391 Вызывает PendingToLoadCells.Reserve(ToLoadCells.Num())
1392 Вызывает PendingToActivateCells.Reserve(ToActivateCells.Num())
1393 Перебор — for (UWorldPartition* RegisteredWorldPartition : GetRegisteredWorldPartitionsCopy())
1395   Если (RegisteredWorldPartition->StreamingPolicy)
1397     Вызывает RegisteredWorldPartition->StreamingPolicy->GetCellsToReprioritize(PendingToLoadCells, PendingToActivateCells)
1403 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SortPendingCells)
1404 Вызывает Algo::Sort(PendingToLoadCells, [](const UWorldPartitionRuntimeCell* CellA, const UWorldPartitionRuntimeCell* CellB) { return CellA->SortCompare(CellB) < 0; })
1405 Вызывает Algo::Sort(PendingToActivateCells, [](const UWorldPartitionRuntimeCell* CellA, const UWorldPartitionRuntimeCell* CellB) { return CellA->SortCompare(CellB) < 0; })
1408 Объявляет — auto SetCellsStreamingPriority = [World](const TArray<const UWorldPartitionRuntimeCell*>& InCells, int32 InPriorityBias = 0) { const int32 MaxPrio = InCells.Num() + InPriorityBias; int32 SortedPriority = MaxPrio; if (World->HasAnyLevelMakingVisible()) { // Skip cells referencing current pending visible levels as their priority is already handled by UWorld::UpdateStreamingLevel for (const UWorldPartitionRuntimeCell* Cell : InCells) { if (const ULevel* Level = Cell->GetLevel(); Level && (Level->GetPendingVisibilityState() != ELevelPendingVisibilityState::MakingVisible)) { Cell->SetStreamingPriority(SortedPriority--); } } } else { for (const UWorldPartitionRuntimeCell* Cell : InCells) { Cell->SetStreamingPriority(SortedPriority--); } } };
1434 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetPendingCellsStreamingPriority)
1435 Вызывает SetCellsStreamingPriority(PendingToLoadCells)
1436 Вызывает SetCellsStreamingPriority(PendingToActivateCells, PendingToLoadCells.Num())
```

<a id="sym-1364146"></a>

## UWorldPartitionSubsystem::UpdateStreamingStateInternal::__anonf8e01d5a1502

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1266 · function

```
UWorldPartitionSubsystem::UpdateStreamingStateInternal::__anonf8e01d5a1502()
```

Лямбда AST · строки 1266–1273

```
1265 Захват лямбды — [&RegisteredWorldPartitionsCopy, InWorldPartition, WorldPartitionSubsystem]
1267 Если (RegisteredWorldPartitionsCopy.IsEmpty())
1270   Записывает в RegisteredWorldPartitionsCopy значение InWorldPartition ? TArray<TObjectPtr<UWorldPartition>>({ InWorldPartition }) : (WorldPartitionSubsystem) ? WorldPartitionSubsystem->RegisteredWorldPartitions : TArray<TObjectPtr<UWorldPartition>>{}
1272 Возвращает RegisteredWorldPartitionsCopy
```

<a id="sym-1364147"></a>

## UWorldPartitionSubsystem::UpdateStreamingStateInternal::__anonf8e01d5a1602

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1335 · function

```
UWorldPartitionSubsystem::UpdateStreamingStateInternal::__anonf8e01d5a1602(const UWorldPartitionRuntimeCell* CellA, const UWorldPartitionRuntimeCell* CellB)
```

Лямбда AST · строки 1335–1335

```
1335 Захват лямбды — []
1335 Возвращает CellA->SortCompare(CellB) < 0
```

<a id="sym-1364148"></a>

## UWorldPartitionSubsystem::UpdateStreamingStateInternal::__anonf8e01d5a1702

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1336 · function

```
UWorldPartitionSubsystem::UpdateStreamingStateInternal::__anonf8e01d5a1702(const UWorldPartitionRuntimeCell* CellA, const UWorldPartitionRuntimeCell* CellB)
```

Лямбда AST · строки 1336–1336

```
1336 Захват лямбды — []
1336 Возвращает CellA->SortCompare(CellB) < 0
```

<a id="sym-1364149"></a>

## UWorldPartitionSubsystem::UpdateStreamingStateInternal::__anonf8e01d5a1802

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1404 · function

```
UWorldPartitionSubsystem::UpdateStreamingStateInternal::__anonf8e01d5a1802(const UWorldPartitionRuntimeCell* CellA, const UWorldPartitionRuntimeCell* CellB)
```

Лямбда AST · строки 1404–1404

```
1404 Захват лямбды — []
1404 Возвращает CellA->SortCompare(CellB) < 0
```

<a id="sym-1364150"></a>

## UWorldPartitionSubsystem::UpdateStreamingStateInternal::__anonf8e01d5a1902

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1405 · function

```
UWorldPartitionSubsystem::UpdateStreamingStateInternal::__anonf8e01d5a1902(const UWorldPartitionRuntimeCell* CellA, const UWorldPartitionRuntimeCell* CellB)
```

Лямбда AST · строки 1405–1405

```
1405 Захват лямбды — []
1405 Возвращает CellA->SortCompare(CellB) < 0
```

<a id="sym-1364151"></a>

## UWorldPartitionSubsystem::UpdateStreamingStateInternal::__anonf8e01d5a1a02

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1409 · function

```
UWorldPartitionSubsystem::UpdateStreamingStateInternal::__anonf8e01d5a1a02(const TArray<const UWorldPartitionRuntimeCell*>& InCells, int32 InPriorityBias = 0)
```

Лямбда AST · строки 1409–1430

```
1408 Захват лямбды — [World]
1410 Объявляет — const int32 MaxPrio = InCells.Num() + InPriorityBias;
1411 Объявляет — int32 SortedPriority = MaxPrio;
1412 Если (World->HasAnyLevelMakingVisible())
1415   Перебор — for (const UWorldPartitionRuntimeCell* Cell : InCells)
1417     Если (const ULevel* Level = Cell->GetLevel(); Level && (Level->GetPendingVisibilityState() != ELevelPendingVisibilityState::MakingVisible))
1419       Вызывает Cell->SetStreamingPriority(SortedPriority--)
1423 Иначе
1425   Перебор — for (const UWorldPartitionRuntimeCell* Cell : InCells)
1427     Вызывает Cell->SetStreamingPriority(SortedPriority--)
```

<a id="sym-1364152"></a>

## UWorldPartitionSubsystem::CanDebugDraw

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1441 · function

```
bool UWorldPartitionSubsystem::CanDebugDraw() const
```

AST · строки 1441–1459

```
1443 Ветка препроцессора — #if WITH_EDITOR
1444   Объявляет — const ENetMode NetMode = GetWorld()->GetNetMode();
1445   Объявляет — const bool bIsDedicatedServer = (NetMode == NM_DedicatedServer);
1446   Объявляет — const bool bIsClient = (NetMode == NM_Client);
1447   Если ((bIsDedicatedServer && !UWorldPartition::DebugDedicatedServerStreaming) || (bIsClient && UWorldPartition::DebugDedicatedServerStreaming))
1450     Возвращает false
1453   Если (!bIsDedicatedServer && UWorldPartition::IsSimulating(false) && (!GEditor || (GetWorld() != GEditor->PlayWorld)))
1455     Возвращает false
1458 Возвращает GetWorld()->IsGameWorld()
```

<a id="sym-1364153"></a>

## UWorldPartitionSubsystem::Draw

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1461 · function

```
void UWorldPartitionSubsystem::Draw(UCanvas * Canvas,class APlayerController * PC)
```

AST · строки 1461–1694

```
1463 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionSubsystem::Draw)
1464 Если (!Canvas || !Canvas->SceneView)
1466   Завершает вызов без значения
1469 Если (!CanDebugDraw())
1471   Завершает вызов без значения
1474 Если ((GDrawWorldPartitionIndex >= 0) && !RegisteredWorldPartitions.IsValidIndex(GDrawWorldPartitionIndex))
1476   Завершает вызов без значения
1479 Ветка препроцессора — #if !WITH_STATE_STREAM // TODO: This needs to be fixed
1482   Если (!GetWorld()->IsNetMode(NM_DedicatedServer) && !UWorldPartition::IsSimulating(false) && (Canvas->SceneView->ViewActor == nullptr || Canvas->SceneView->ViewActor->GetWorld() != GetWorld()))
1485     Завершает вызов без значения
1491 Объявляет — const int32 WPDrawCount = (GDrawWorldPartitionIndex < 0) ? RegisteredWorldPartitions.Num() : 1;
1492 Объявляет — UWorldPartition* SingleWorldPartition = (WPDrawCount == 1) ? RegisteredWorldPartitions[FMath::Max(GDrawWorldPartitionIndex, 0)] : nullptr;
1494 Объявляет — const FVector2D CanvasTopLeftPadding(10.f, 10.f);
1495 Объявляет — FVector2D CurrentOffset(CanvasTopLeftPadding);
1497 Если (GDrawRuntimeHash2D)
1499   Объявляет — const float MaxScreenRatio = 0.75f;
1500   Объявляет — const FVector2D CanvasBottomRightPadding(10.f, 10.f);
1501   Объявляет — const FVector2D CanvasMinimumSize(100.f, 100.f);
1502   Объявляет — const FVector2D CanvasMaxScreenSize = FVector2D::Max(MaxScreenRatio*FVector2D(Canvas->ClipX, Canvas->ClipY) - CanvasBottomRightPadding - CurrentOffset, CanvasMinimumSize);
1503   Объявляет — const float DrawRuntimeHash2DScaleFactor = FMath::Clamp<float>(GDrawRuntimeHash2DScaleFactor, 0.1, 1);
1504   Объявляет — const FVector2D PartitionCanvasSize = FVector2D(CanvasMaxScreenSize.X, CanvasMaxScreenSize.Y) * DrawRuntimeHash2DScaleFactor;
1506   Объявляет — FBox2D WorldRegion(ForceInit);
1507   Вызывает WorldPartitionsDraw2DContext.SetNum(RegisteredWorldPartitions.Num(), EAllowShrinking::No)
1508   Вызывает Algo::ForEach(WorldPartitionsDraw2DContext, [&](FWorldPartitionDraw2DContext& Context) { if (const FBox2D& Bounds = Context.GetDesiredWorldBounds(); Bounds.bIsValid) { WorldRegion += Bounds; } })
1509   Если (!WorldRegion.bIsValid)
1512     Объявляет — const float DefaultWorldRegionExtent = 25600.f;
1513     Объявляет — FVector2D Extent = FVector2D(DefaultWorldRegionExtent);
1514     Объявляет — FVector2D Pos = FVector2D::ZeroVector;
1515     Перебор — for (const FWorldPartitionStreamingSource& Source : StreamingSources)
1517       Обновляет Pos операцией += с FVector2D(Source.Location.X, Source.Location.Y)
1519     Обновляет Pos операцией /= с StreamingSources.Num()
1520     Записывает в WorldRegion значение FBox2D(Pos - Extent, Pos + Extent)
1523   Объявляет — const FBox2D CanvasBox = FBox2D(CurrentOffset, CurrentOffset + PartitionCanvasSize);
1524   Вызывает Algo::ForEach(WorldPartitionsDraw2DContext, [&](FWorldPartitionDraw2DContext& Context) { Context.Initialize(CanvasBox, WorldRegion); })
1526   Объявляет — std::atomic<int32> LineCount;
1527   Объявляет — std::atomic<int32> BoxCount;
1528   Объявляет — bool bSucceeded = false;
1530   Вызывает ParallelFor(WPDrawCount, [&](int32 ProcessIndex) { UWorldPartition* CurrentWorldPartition = SingleWorldPartition ? SingleWorldPartition : RegisteredWorldPartitions[ProcessIndex].Get(); FWorldPartitionDraw2DContext& Context = WorldPartitionsDraw2DContext[ProcessIndex]; Context.SetIsDetailedMode(WPDrawCount == 1); Context.SetDrawGridBounds(ProcessIndex == (WPDrawCount-1)); Context.SetDrawGridAxis(ProcessIndex == (WPDrawCount-1)); if (CurrentWorldPartition->DrawRuntimeHash2D(Context)) { LineCount += Context.GetLineCount(); BoxCount += Context.GetBoxCount(); } })
1544   Если (WPDrawCount > 1)
1546     Объявляет — FWorldPartitionCanvasMultiLineText Text;
1547     Вызывает Text.Emplace(FString::Printf(TEXT("Showing %d world partitions"), WPDrawCount), FLinearColor::White)
1548     Объявляет — FWorldPartitionCanvasMultiLineTextItem Item(CanvasBox.Min, Text);
1549     Вызывает WorldPartitionsDraw2DContext[WPDrawCount - 1].PushDrawText(Item)
1552   Объявляет — int32 TotalLineCount = LineCount.load();
1553   Объявляет — int32 TotalBoxCount = BoxCount.load();
1554   Если (TotalLineCount + TotalBoxCount > 0)
1556     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionSubsystem::DrawAllCanvasItems)
1557     Объявляет — FWorldPartitionDraw2DCanvas WorldPartitionCanvas(Canvas);
1558     Вызывает WorldPartitionCanvas.PrepareDraw(TotalLineCount, TotalBoxCount)
1560     Объявляет — FBox2D MaxUsedBounds(ForceInit);
1561     Перебор — for (FWorldPartitionDraw2DContext& Context : WorldPartitionsDraw2DContext)
1563       Вызывает WorldPartitionCanvas.Draw(Context.GetCanvasItems())
1565       Если (Context.GetUsedCanvasBounds().bIsValid)
1567         Обновляет MaxUsedBounds операцией += с Context.GetUsedCanvasBounds()
1571     Записывает в CurrentOffset.X значение CanvasBottomRightPadding.X
1572     Обновляет CurrentOffset.Y операцией += с MaxUsedBounds.bIsValid ? MaxUsedBounds.Max.Y : CanvasBox.GetSize().Y
1576 Если (GDrawStreamingPerfs || GDrawRuntimeHash2D)
1578   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionSubsystem::DrawStreamingStatus)
1580   Объявляет — FString StatusText;
1581   Если (IsIncrementalPurgePending())
1581     Обновляет StatusText операцией += с TEXT("(Purging) ")
1582   Если (IsIncrementalUnhashPending())
1582     Обновляет StatusText операцией += с TEXT("(Unhashing) ")
1583   Если (IsAsyncLoading())
1583     Обновляет StatusText операцией += с TEXT("(AsyncLoading) ")
1584   Если (StatusText.IsEmpty())
1584     Записывает в StatusText значение TEXT("(Idle) ")
1585   Если (IsHighPriorityLoading(GetWorld()))
1585     Обновляет StatusText операцией += с TEXT("(HighPriorityLoading) ")
1587   Объявляет — FString DebugWorldText = FString::Printf(TEXT("(%s)"), *GetDebugStringForWorld(GetWorld()));
1588   Если (SingleWorldPartition && SingleWorldPartition->IsServer())
1590     Обновляет DebugWorldText операцией += с FString::Printf(TEXT(" (Server Streaming %s)"), SingleWorldPartition->IsServerStreamingEnabled() ? TEXT("Enabled") : TEXT("Disabled"))
1593   Объявляет — const FString Text = FString::Printf(TEXT("Streaming Status for %s: %s"), *DebugWorldText, *StatusText);
1594   Вызывает FWorldPartitionDebugHelper::DrawText(Canvas, Text, GEngine->GetSmallFont(), FColor::White, CurrentOffset)
1598   Объявляет — auto GetStreamingPerformance = [&]() { EWorldPartitionStreamingPerformance StreamingPerformance = SingleWorldPartition ? SingleWorldPartition->GetStreamingPerformance() : EWorldPartitionStreamingPerformance::Good; if (!SingleWorldPartition) { for (UWorldPartition* RegisteredWorldPartition : RegisteredWorldPartitions) { StreamingPerformance = FMath::Max(StreamingPerformance, RegisteredWorldPartition->GetStreamingPerformance()); if (StreamingPerformance == EWorldPartitionStreamingPerformance::Critical) { break; } } } return StreamingPerformance; };
1615   Объявляет — FString StatusText;
1616   Объявляет — EWorldPartitionStreamingPerformance StreamingPerformance = GetStreamingPerformance();
1617   Выбор ветви — switch (StreamingPerformance)
1619     Ветка EWorldPartitionStreamingPerformance::Good
1620       Записывает в StatusText значение TEXT("Good")
1621       Выходит из ближайшего цикла или switch — break;
1622     Ветка EWorldPartitionStreamingPerformance::Slow
1623       Записывает в StatusText значение TEXT("Slow")
1624       Выходит из ближайшего цикла или switch — break;
1625     Ветка EWorldPartitionStreamingPerformance::Critical
1626       Записывает в StatusText значение TEXT("Critical")
1627       Выходит из ближайшего цикла или switch — break;
1628     Ветка default
1629       Записывает в StatusText значение TEXT("Unknown")
1630       Выходит из ближайшего цикла или switch — break;
1632   Объявляет — const FString Text = FString::Printf(TEXT("Streaming Performance: %s (Blocking %s)"), *StatusText, GBlockOnSlowStreaming ? TEXT("Enabled") : TEXT("Disabled"));
1633   Вызывает FWorldPartitionDebugHelper::DrawText(Canvas, Text, GEngine->GetSmallFont(), FColor::White, CurrentOffset)
1637 Если (GDrawStreamingSources || GDrawRuntimeHash2D)
1639   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionSubsystem::DrawStreamingSources)
1641   Объявляет — const TArray<FWorldPartitionStreamingSource>& LocalStreamingSources = SingleWorldPartition ? SingleWorldPartition->GetStreamingSources() : StreamingSources;
1642   Если (LocalStreamingSources.Num() > 0)
1644     Объявляет — FString Title("Streaming Sources");
1645     Вызывает FWorldPartitionDebugHelper::DrawText(Canvas, Title, GEngine->GetSmallFont(), FColor::Yellow, CurrentOffset)
1647     Объявляет — FVector2D Pos = CurrentOffset;
1648     Объявляет — float MaxTextWidth = 0;
1649     Перебор — for (const FWorldPartitionStreamingSource& StreamingSource : LocalStreamingSources)
1651       Объявляет — FString StreamingSourceDisplay = StreamingSource.Name.ToString();
1652       Если (StreamingSource.bReplay)
1654         Обновляет StreamingSourceDisplay операцией += с TEXT(" (Replay)")
1656       Вызывает FWorldPartitionDebugHelper::DrawText(Canvas, StreamingSourceDisplay, GEngine->GetSmallFont(), StreamingSource.GetDebugColor(), Pos, &MaxTextWidth)
1658     Записывает в Pos значение CurrentOffset + FVector2D(MaxTextWidth + 10, 0.f)
1659     Перебор — for (const FWorldPartitionStreamingSource& StreamingSource : LocalStreamingSources)
1661       Вызывает FWorldPartitionDebugHelper::DrawText(Canvas, *StreamingSource.ToString(), GEngine->GetSmallFont(), FColor::White, Pos)
1663     Записывает в CurrentOffset.Y значение Pos.Y
1667 Если (GDrawLegends || GDrawRuntimeHash2D)
1670   Вызывает DrawStreamingStatusLegend(Canvas, CurrentOffset, SingleWorldPartition)
1673 Если (SingleWorldPartition)
1675   Если (GDrawDataLayers || GDrawDataLayersLoadTime || GDrawRuntimeHash2D)
1677     Если (UDataLayerManager* DataLayerManager = SingleWorldPartition->GetDataLayerManager())
1679       Вызывает DataLayerManager->DrawDataLayersStatus(Canvas, CurrentOffset)
1683   Объявляет — UContentBundleManager* ContentBundleManager = GetWorld()->ContentBundleManager;
1684   Если (ContentBundleManager && FWorldPartitionDebugHelper::CanDrawContentBundles() && GDrawRuntimeHash2D)
1686     Вызывает ContentBundleManager->DrawContentBundlesStatus(GetWorld(), Canvas, CurrentOffset)
1689   Если (GDrawRuntimeCellsDetails)
1691     Вызывает SingleWorldPartition->DrawRuntimeCellsDetails(Canvas, CurrentOffset)
```

<a id="sym-1364154"></a>

## UWorldPartitionSubsystem::Draw::__anonf8e01d5a1b02

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1508 · function

```
UWorldPartitionSubsystem::Draw::__anonf8e01d5a1b02(FWorldPartitionDraw2DContext& Context)
```

Лямбда AST · строки 1508–1508

```
1508 Захват лямбды — [&]
1508 Если (const FBox2D& Bounds = Context.GetDesiredWorldBounds(); Bounds.bIsValid)
1508   Обновляет WorldRegion операцией += с Bounds
```

<a id="sym-1364155"></a>

## UWorldPartitionSubsystem::Draw::__anonf8e01d5a1c02

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1524 · function

```
UWorldPartitionSubsystem::Draw::__anonf8e01d5a1c02(FWorldPartitionDraw2DContext& Context)
```

Лямбда AST · строки 1524–1524

```
1524 Захват лямбды — [&]
1524 Вызывает Context.Initialize(CanvasBox, WorldRegion)
```

<a id="sym-1364156"></a>

## UWorldPartitionSubsystem::Draw::__anonf8e01d5a1d02

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1531 · function

```
UWorldPartitionSubsystem::Draw::__anonf8e01d5a1d02(int32 ProcessIndex)
```

Лямбда AST · строки 1531–1542

```
1530 Захват лямбды — [&]
1532 Объявляет — UWorldPartition* CurrentWorldPartition = SingleWorldPartition ? SingleWorldPartition : RegisteredWorldPartitions[ProcessIndex].Get();
1533 Объявляет — FWorldPartitionDraw2DContext& Context = WorldPartitionsDraw2DContext[ProcessIndex];
1534 Вызывает Context.SetIsDetailedMode(WPDrawCount == 1)
1535 Вызывает Context.SetDrawGridBounds(ProcessIndex == (WPDrawCount-1))
1536 Вызывает Context.SetDrawGridAxis(ProcessIndex == (WPDrawCount-1))
1537 Если (CurrentWorldPartition->DrawRuntimeHash2D(Context))
1539   Обновляет LineCount операцией += с Context.GetLineCount()
1540   Обновляет BoxCount операцией += с Context.GetBoxCount()
```

<a id="sym-1364157"></a>

## UWorldPartitionSubsystem::Draw::__anonf8e01d5a1e02

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1599 · function

```
UWorldPartitionSubsystem::Draw::__anonf8e01d5a1e02()
```

Лямбда AST · строки 1599–1613

```
1598 Захват лямбды — [&]
1600 Объявляет — EWorldPartitionStreamingPerformance StreamingPerformance = SingleWorldPartition ? SingleWorldPartition->GetStreamingPerformance() : EWorldPartitionStreamingPerformance::Good;
1601 Если (!SingleWorldPartition)
1603   Перебор — for (UWorldPartition* RegisteredWorldPartition : RegisteredWorldPartitions)
1605     Записывает в StreamingPerformance значение FMath::Max(StreamingPerformance, RegisteredWorldPartition->GetStreamingPerformance())
1606     Если (StreamingPerformance == EWorldPartitionStreamingPerformance::Critical)
1608       Выходит из ближайшего цикла или switch — break;
1612 Возвращает StreamingPerformance
```

<a id="sym-1364158"></a>

## UWorldPartitionSubsystem::DrawStreamingStatusLegend

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1696 · function

```
void UWorldPartitionSubsystem::DrawStreamingStatusLegend(class UCanvas * Canvas,FVector2D & Offset,const UWorldPartition * InWorldPartition)
```

AST · строки 1696–1741

```
1698 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionSubsystem::DrawStreamingStatusLegend)
1700 Вызывает check(Canvas)
1702 Объявляет — TArray<int32> StreamingStatus;
1703 Вызывает StreamingStatus.SetNumZeroed((int32)LEVEL_StreamingStatusCount)
1705 Объявляет — const UWorld* StreamingWorld = InWorldPartition ? InWorldPartition->GetTypedOuter<UWorld>() : nullptr;
1707 Перебор — for (ULevelStreaming* LevelStreaming : GetWorld()->GetStreamingLevels())
1709   Если (!StreamingWorld || (StreamingWorld == LevelStreaming->GetStreamingWorld()))
1711     Если (const UWorldPartitionRuntimeCell* Cell = Cast<const UWorldPartitionRuntimeCell>(LevelStreaming->GetWorldPartitionCell()))
1713       Операция — StreamingStatus[(int32)Cell->GetStreamingStatus()]++
1721 Записывает в StreamingStatus[LEVEL_UnloadedButStillAround] значение FLevelStreamingGCHelper::GetNumLevelsPendingPurge()
1724 Объявляет — FVector2D Pos = Offset;
1725 Объявляет — float MaxTextWidth = 0.f;
1726 Вызывает FWorldPartitionDebugHelper::DrawText(Canvas, TEXT("Streaming Status Legend"), GEngine->GetSmallFont(), FColor::Yellow, Pos, &MaxTextWidth)
1728 Цикл — for (int32 i = 0; i < (int32)LEVEL_StreamingStatusCount; ++i)
1730   Объявляет — EStreamingStatus Status = (EStreamingStatus)i;
1731   Объявляет — const FColor& StatusColor = ULevelStreaming::GetLevelStreamingStatusColor(Status);
1732   Объявляет — FString DebugString = *FString::Printf(TEXT("%d) %s"), i, ULevelStreaming::GetLevelStreamingStatusDisplayName(Status));
1733   Если (Status != LEVEL_Unloaded)
1735     Обновляет DebugString операцией += с *FString::Printf(TEXT(" (%d)"), StreamingStatus[(int32)Status])
1737   Вызывает FWorldPartitionDebugHelper::DrawLegendItem(Canvas, *DebugString, GEngine->GetSmallFont(), StatusColor, FColor::White, Pos, &MaxTextWidth)
1740 Обновляет Offset.X операцией += с MaxTextWidth + 10
```

<a id="sym-1364159"></a>

## UE::Private::AssignLinearScale

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1749 · function

```
void UE::Private::AssignLinearScale(FDynamicLoadingRangeScales & Scales,float Linear)
```

AST · строки 1749–1754

```
1751 Записывает в Scales.LinearScale значение Linear
1752 Записывает в Scales.Scale2D значение FMath::Sqrt(Scales.LinearScale)
1753 Записывает в Scales.Scale3D значение FMath::Pow(Scales.LinearScale, 1.f / 3.f)
```

<a id="sym-1364160"></a>

## UWorldPartitionSubsystem::InitDynamicLoadingRangeScale

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1758 · function

```
void UWorldPartitionSubsystem::InitDynamicLoadingRangeScale()
```

AST · строки 1758–1770

```
1760 Если (GetWorld()->GetWorldSettings()->GetDynamicLoadingRangeScalingEnable())
1762   Объявляет — FDynamicLoadingRangeScaling& ScaleSettings = GetWorld()->GetWorldSettings()->DynamicLoadingRangeScaling;
1763   Вызывает UE::Private::AssignLinearScale(LoadingRangeScales, FMath::Clamp(ScaleSettings.InitialDynamicLoadingRangeScaling, 0.f, 100.f) * 0.01f)
1764   Записывает в DynamicLoadingRangeScaleStartTime значение GetWorld()->GetTimeSeconds()
1766 Иначе
1768   Вызывает UE::Private::AssignLinearScale(LoadingRangeScales, 1.f)
```

<a id="sym-1364161"></a>

## UWorldPartitionSubsystem::UpdateDynamicLoadingRangeScale

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1772 · function

```
void UWorldPartitionSubsystem::UpdateDynamicLoadingRangeScale()
```

AST · строки 1772–1804

```
1774 Если (LoadingRangeScales.LinearScale < 1.f)
1776   Если (GetWorld()->GetWorldSettings()->GetDynamicLoadingRangeScalingEnable())
1778     Объявляет — FDynamicLoadingRangeScaling& ScaleSettings = GetWorld()->GetWorldSettings()->DynamicLoadingRangeScaling;
1780     Объявляет — float InitialScale = FMath::Clamp(ScaleSettings.InitialDynamicLoadingRangeScaling * 0.01f, 0.f, 1.f);
1781     Если (GetWorld()->GetIsInBlockTillLevelStreamingCompleted() && (LoadingRangeScales.LinearScale == InitialScale))
1784       Записывает в DynamicLoadingRangeScaleStartTime значение GetWorld()->GetTimeSeconds()
1786     Иначе
1789       Объявляет — float InterpolationTime = GetWorld()->GetTimeSeconds() - DynamicLoadingRangeScaleStartTime;
1790       Объявляет — float Delay = FMath::Max(ScaleSettings.DynamicLoadingRangeScalingDelay, 0.0f);
1791       Объявляет — float Duration = FMath::Max(ScaleSettings.DynamicLoadingRangeScalingDuration, 0.0f);
1793       Объявляет — float EffectiveTime = InterpolationTime - Delay;
1794       Объявляет — float Progress = (EffectiveTime < 0.f) ? 0.f : (Duration == 0.f) ? 1.f : FMath::Min(EffectiveTime / Duration, 1.f);
1795       Вызывает UE::Private::AssignLinearScale(LoadingRangeScales, Progress * (1.f - InitialScale) + InitialScale)
1798   Иначе
1801     Вызывает UE::Private::AssignLinearScale(LoadingRangeScales, 1.f)
```

<a id="sym-1364162"></a>

## FStreamingSourceVelocity::FStreamingSourceVelocity

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1812 · function

```
FStreamingSourceVelocity::FStreamingSourceVelocity(const FName & InSourceName)
```

AST · строки 1812–1817

```
1813 Инициализирует — : bIsValid(false) , SourceName(InSourceName) , LastUpdateTime(-1.0) , LastPosition(FVector::Zero())
1817 Пустое тело функции.
```

<a id="sym-1364163"></a>

## FStreamingSourceVelocity::GetAverageVelocity

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionSubsystem.cpp, строка 1819 · function

```
FVector FStreamingSourceVelocity::GetAverageVelocity(const FVector & NewPosition,double CurrentTime)
```

AST · строки 1819–1867

```
1821 Записывает в bIsValid значение true
1823 Объявляет — const bool bNewSource = (LastUpdateTime <= 0.0);
1824 Объявляет — const double DeltaSeconds = bNewSource ? 1.0 : (CurrentTime - LastUpdateTime);
1826 Если (DeltaSeconds <= 0.0)
1828   Вызывает UE_LOGF(LogWorldPartition, Verbose, "Detected Invalid Delta Time: %ls", *SourceName.ToString())
1829   Записывает в AvgVelocity значение FVector::Zero()
1831 Иначе
1833   Записывает в LastUpdateTime значение CurrentTime
1835   Объявляет — const FVector AbsMovement = (NewPosition - LastPosition);
1836   Объявляет — const FVector AbsVelocity = AbsMovement / DeltaSeconds;
1837   Записывает в LastPosition значение NewPosition
1839   Объявляет — const double TeleportDistance = 10000;
1840   Объявляет — const double MaxDeltaSeconds = 5.0;
1841   Объявляет — const double Distance = AbsMovement.Size();
1843   Если (bNewSource)
1845     Вызывает UE_LOGF(LogWorldPartition, Verbose, "New Streaming Source: %ls -> Position: %ls", *SourceName.ToString(), *NewPosition.ToString())
1846     Записывает в AvgVelocity значение FVector::Zero()
1848   Иначе
1848     Если (Distance > TeleportDistance)
1850       Вызывает UE_LOGF(LogWorldPartition, Verbose, "Detected Streaming Source Teleport: %ls -> Last Position: %ls -> New Position: %ls", *SourceName.ToString(), *LastPosition.ToString(), *NewPosition.ToString())
1851       Записывает в AvgVelocity значение FVector::Zero()
1853     Иначе
1853       Если (DeltaSeconds > MaxDeltaSeconds)
1855         Вызывает UE_LOGF(LogWorldPartition, Verbose, "Detected Inactive Streaming Source: %ls -> Last Position: %ls -> New Position: %ls", *SourceName.ToString(), *LastPosition.ToString(), *NewPosition.ToString())
1856         Записывает в AvgVelocity значение FVector::Zero()
1858       Иначе
1861         Объявляет — const double AvgWeight = FMath::Clamp(DeltaSeconds * 100, 0, 1);
1862         Записывает в AvgVelocity значение AvgVelocity * (1.0 - AvgWeight) + AbsVelocity * AvgWeight
1866 Возвращает AvgVelocity
```

<a id="sym-1364164"></a>

## FWorldPartitionUtils::FSimulateCookedSession::FSimulateCookedSession

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionUtils.cpp, строка 18 · function

```
FWorldPartitionUtils::FSimulateCookedSession::FSimulateCookedSession(UWorld * InWorld,const FSimulateCookSessionParams & Params)
```

Границы Ctags · строки 18–34

```
21 Вызывает UE_CLOGF(!InWorld, LogWorldPartition, Error, "FSimulateCookedSession was given an invalid world.")
22 Вызывает UE_CLOGF(InWorld && !InWorld->IsPartitionedWorld(), LogWorldPartition, Warning, "FSimulateCookedSession was given a non-partitioned world.")
24 Если (InWorld)
26   Записывает в WorldPartition значение InWorld->GetWorldPartition()
27   Если (WorldPartition.IsValid())
29     Вызывает SimulateCook(Params)
33 Вызывает UE_CLOGF(!IsValid(), LogWorldPartition, Warning, "FSimulateCookedSession failed to generate streaming.")
```

<a id="sym-1364165"></a>

## FWorldPartitionUtils::FSimulateCookedSession::SimulateCook

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionUtils.cpp, строка 36 · function

```
bool FWorldPartitionUtils::FSimulateCookedSession::SimulateCook(const FSimulateCookSessionParams & InParams)
```

Границы Ctags · строки 36–88

```
38 Вызывает check(WorldPartition.IsValid())
39 Если (!WorldPartition->CanGenerateStreaming() || IsRunningGame() || WorldPartition->GetWorld()->IsGameWorld() || IsRunningCookCommandlet())
41   Вызывает UE_CLOGF(!WorldPartition->CanGenerateStreaming(), LogWorldPartition, Warning, "FSimulateCookedSession cannot generate streaming, world partition is already generating streaming.")
42   Вызывает UE_CLOGF(IsRunningGame() || WorldPartition->GetWorld()->IsGameWorld(), LogWorldPartition, Warning, "FSimulateCookedSession cannot generate streaming while running PIE/game.")
43   Вызывает UE_CLOGF(IsRunningCookCommandlet(), LogWorldPartition, Warning, "FSimulateCookedSession cannot generate streaming while cooking.")
44   Возвращает false
48 Вызывает check(!CookContext)
49 Записывает в CookContext значение new FWorldPartitionCookPackageContext
50 Вызывает WorldPartition->BeginCook(*CookContext)
52 Объявляет — FWorldPartitionCookPackageContextParams Params;
53 Записывает в Params.FilteredClasses значение InParams.FilteredClasses
55 Если (!CookContext->GatherPackagesToCook(Params))
57   Возвращает false
61 Объявляет — TArray<TSharedPtr<FContentBundleEditor>> ContentBundles;
62 Вызывает WorldPartition->GetWorld()->ContentBundleManager->GetEditorContentBundle(ContentBundles)
63 Перебор — for (TSharedPtr<FContentBundleEditor>& ContentBundle : ContentBundles)
65   Если (ContentBundle->HasCookedContent())
67     Объявляет — URuntimeHashExternalStreamingObjectBase* ExternalStreamingObject = ContentBundle->GetStreamingObject();
68     Вызывает WorldPartition->RuntimeHash->InjectExternalStreamingObject(ExternalStreamingObject)
69     Вызывает InjectedStreamingObjects.Add(ExternalStreamingObject)
74 Объявляет — UExternalDataLayerManager* EDLManager = WorldPartition->GetExternalDataLayerManager();
75 Перебор — for (const UDataLayerInstance* Instance : WorldPartition->GetWorld()->GetDataLayerManager()->GetDataLayerInstances())
77   Если (const UExternalDataLayerInstance* ExternalInstance = Cast<const UExternalDataLayerInstance>(Instance))
79     Если (URuntimeHashExternalStreamingObjectBase* EDLStreamingObject = EDLManager->GetExternalStreamingObjectForDataLayerAsset(CastChecked<const UExternalDataLayerAsset>(ExternalInstance->GetAsset())))
81       Вызывает WorldPartition->RuntimeHash->InjectExternalStreamingObject(EDLStreamingObject)
82       Вызывает InjectedStreamingObjects.Add(EDLStreamingObject)
87 Возвращает true
```

<a id="sym-1364166"></a>

## FWorldPartitionUtils::FSimulateCookedSession::~FSimulateCookedSession

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionUtils.cpp, строка 90 · function

```
FWorldPartitionUtils::FSimulateCookedSession::~FSimulateCookedSession()
```

Границы Ctags · строки 90–105

```
92 Если (CookContext)
95   Перебор — for(URuntimeHashExternalStreamingObjectBase* InjectedStreamingObject : InjectedStreamingObjects)
97     Вызывает WorldPartition->RuntimeHash->RemoveExternalStreamingObject(InjectedStreamingObject)
99     Вызывает InjectedStreamingObject->Rename(*MakeUniqueObjectName(GetTransientPackage(), URuntimeHashExternalStreamingObjectBase::StaticClass()).ToString(), GetTransientPackage(), REN_NonTransactional | REN_DontCreateRedirectors | REN_DoNotDirty)
102   Вызывает WorldPartition->EndCook(*CookContext)
103   Операция — delete CookContext
```

<a id="sym-1364167"></a>

## FWorldPartitionUtils::FSimulateCookedSession::ForEachStreamingCells

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionUtils.cpp, строка 107 · function

```
bool FWorldPartitionUtils::FSimulateCookedSession::ForEachStreamingCells(TFunctionRef<void (const IWorldPartitionCell *)> Func)
```

Границы Ctags · строки 107–124

```
109 Если (!WorldPartition.IsValid() || !WorldPartition->RuntimeHash)
111   Возвращает false
114 Вызывает WorldPartition->RuntimeHash->ForEachStreamingCells([Func](const UWorldPartitionRuntimeCell* Cell) { if (Cell) { Func(Cell); } return true; })
123 Возвращает true
```

<a id="sym-1364168"></a>

## FWorldPartitionUtils::FSimulateCookedSession::ForEachStreamingCells::__anon6ae78d5c0102

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionUtils.cpp, строка 115 · function

```
FWorldPartitionUtils::FSimulateCookedSession::ForEachStreamingCells::__anon6ae78d5c0102(const UWorldPartitionRuntimeCell* Cell)
```

Лямбда AST · строки 115–121

```
114 Захват лямбды — [Func]
116 Если (Cell)
118   Вызывает Func(Cell)
120 Возвращает true
```

<a id="sym-1364169"></a>

## FWorldPartitionUtils::FSimulateCookedSession::GetIntersectingCells

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionUtils.cpp, строка 126 · function

```
bool FWorldPartitionUtils::FSimulateCookedSession::GetIntersectingCells(const TArray<FWorldPartitionStreamingQuerySource> & InSources,TArray<const IWorldPartitionCell * > & OutCells)
```

Границы Ctags · строки 126–133

```
128 Если (WorldPartition.IsValid())
130   Возвращает WorldPartition->GetIntersectingCells(InSources, OutCells)
132 Возвращает false
```

<a id="sym-1364170"></a>

## ADEPRECATED_WorldPartitionVolume::ADEPRECATED_WorldPartitionVolume

Source/Runtime/Engine/Private/WorldPartition/WorldPartitionVolume.cpp, строка 7 · function

```
ADEPRECATED_WorldPartitionVolume::ADEPRECATED_WorldPartitionVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–13

```
8 Инициализирует — : Super(ObjectInitializer)
10 Ветка препроцессора — #if WITH_EDITORONLY_DATA
11   Записывает в bIsSpatiallyLoaded значение false
```

<a id="sym-1364171"></a>

## FActorDesc::FActorDesc

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 17 · function

```
FActorDesc::FActorDesc()
```

AST · строки 17–22

```
18 Инициализирует — : NativeClass(nullptr) , Bounds(ForceInit) , bIsSpatiallyLoaded(false) , bActorIsEditorOnly(false)
22 Пустое тело функции.
```

<a id="sym-1364172"></a>

## FActorDesc::FActorDesc

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 25 · function

```
FActorDesc::FActorDesc(const FWorldPartitionActorDescInstance & InActorDesc)
```

AST · строки 25–55

```
27 Записывает в Guid значение InActorDesc.GetGuid()
29 Записывает в NativeClass значение InActorDesc.GetActorNativeClass()
31 Если (!InActorDesc.GetBaseClass().IsNull())
33   Записывает в Class значение FSoftObjectPath(InActorDesc.GetBaseClass(), {})
35 Иначе
37   Записывает в Class значение FSoftObjectPath(InActorDesc.GetActorNativeClass())
40 Записывает в Name значение InActorDesc.GetActorName()
41 Записывает в Label значение InActorDesc.GetActorLabel()
42 Записывает в Bounds значение InActorDesc.GetEditorBounds()
43 Записывает в RuntimeGrid значение InActorDesc.GetRuntimeGrid()
44 Записывает в bIsSpatiallyLoaded значение InActorDesc.GetIsSpatiallyLoaded()
45 Записывает в bActorIsEditorOnly значение InActorDesc.GetActorIsEditorOnly()
46 Записывает в ActorPackage значение InActorDesc.GetActorPackage()
48 Вызывает DataLayerAssets.Reserve(InActorDesc.GetDataLayers().Num())
49 Перебор — for (FName DataLayerAssetPath : InActorDesc.GetDataLayers())
51   Вызывает DataLayerAssets.Add(FSoftObjectPath(DataLayerAssetPath.ToString()))
54 Записывает в ActorPath значение *InActorDesc.GetActorSoftPath().ToString()
```

<a id="sym-1364173"></a>

## UWorldPartitionBlueprintLibrary::GetEditorWorld

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 60 · function

```
UWorld * UWorldPartitionBlueprintLibrary::GetEditorWorld()
```

AST · строки 60–64

```
62 Объявляет — UUnrealEditorSubsystem* UnrealEditorSubsystem = GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>();
63 Возвращает UnrealEditorSubsystem ? UnrealEditorSubsystem->GetEditorWorld() : nullptr
```

<a id="sym-1364174"></a>

## UWorldPartitionBlueprintLibrary::GetWorldPartition

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 66 · function

```
UWorldPartition * UWorldPartitionBlueprintLibrary::GetWorldPartition()
```

AST · строки 66–73

```
68 Если (UWorld* World = GetEditorWorld())
70   Возвращает World->GetWorldPartition()
72 Возвращает nullptr
```

<a id="sym-1364175"></a>

## UWorldPartitionBlueprintLibrary::OnWorldPartitionUninitialized

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 75 · function

```
void UWorldPartitionBlueprintLibrary::OnWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

AST · строки 75–81

```
77 Если (LoaderAdapterActorListMap.Remove(InWorldPartition) && LoaderAdapterActorListMap.IsEmpty())
79   Вызывает InWorldPartition->GetWorld()->OnWorldPartitionUninitialized().Remove(OnWorldPartitionUninitializedHandle)
```

<a id="sym-1364176"></a>

## UWorldPartitionBlueprintLibrary::GetActorDescs

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 83 · function

```
bool UWorldPartitionBlueprintLibrary::GetActorDescs(const UWorldPartition * InWorldPartition,TArray<FActorDesc> & OutActorDescs)
```

AST · строки 83–93

```
85 Объявляет — bool bResult = true;
87 Вызывает InWorldPartition->ForEachActorDescContainerInstance([&](const UActorDescContainerInstance* InContainerInstance) { bResult &= GetActorDescs(InContainerInstance, OutActorDescs); })
92 Возвращает bResult
```

<a id="sym-1364177"></a>

## UWorldPartitionBlueprintLibrary::GetActorDescs::__anonf77d77040102

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 88 · function

```
UWorldPartitionBlueprintLibrary::GetActorDescs::__anonf77d77040102(const UActorDescContainerInstance* InContainerInstance)
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — [&]
89 Обновляет bResult операцией &= с GetActorDescs(InContainerInstance, OutActorDescs)
```

<a id="sym-1364178"></a>

## UWorldPartitionBlueprintLibrary::GetActorDescs

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 95 · function

```
bool UWorldPartitionBlueprintLibrary::GetActorDescs(const UActorDescContainerInstance * InContainerInstance,TArray<FActorDesc> & OutActorDescs)
```

AST · строки 95–118

```
97 Объявляет — bool bResult = true;
99 Цикл — for (UActorDescContainerInstance::TConstIterator<> Iterator(InContainerInstance); Iterator; ++Iterator)
101   Вызывает OutActorDescs.Emplace(**Iterator)
103   Если (Iterator->IsChildContainerInstance())
105     Объявляет — FWorldPartitionActorDesc::FContainerInstance ContainerInstance;
106     Если (Iterator->GetChildContainerInstance(ContainerInstance))
108       Обновляет bResult операцией &= с GetActorDescs(ContainerInstance.ContainerInstance, OutActorDescs)
110     Иначе
112       Записывает в bResult значение false
117 Возвращает bResult
```

<a id="sym-1364179"></a>

## UWorldPartitionBlueprintLibrary::HandleIntersectingActorDesc

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 120 · function

```
bool UWorldPartitionBlueprintLibrary::HandleIntersectingActorDesc(const FWorldPartitionActorDescInstance * ActorDescInstance,const FBox & InBox,TArray<FActorDesc> & OutActorDescs)
```

AST · строки 120–140

```
122 Объявляет — bool bResult = true;
124 Вызывает OutActorDescs.Emplace(*ActorDescInstance)
126 Если (ActorDescInstance->IsChildContainerInstance())
128   Объявляет — FWorldPartitionActorDesc::FContainerInstance ContainerInstance;
129   Если (ActorDescInstance->GetChildContainerInstance(ContainerInstance))
131     Обновляет bResult операцией &= с GetIntersectingActorDescs(ContainerInstance.ContainerInstance, InBox, OutActorDescs)
133   Иначе
135     Записывает в bResult значение false
139 Возвращает bResult
```

<a id="sym-1364180"></a>

## UWorldPartitionBlueprintLibrary::GetIntersectingActorDescs

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 142 · function

```
bool UWorldPartitionBlueprintLibrary::GetIntersectingActorDescs(UWorldPartition * WorldPartition,const FBox & InBox,TArray<FActorDesc> & OutActorDescs)
```

AST · строки 142–153

```
144 Объявляет — bool bResult = true;
146 Вызывает FWorldPartitionHelpers::ForEachIntersectingActorDescInstance(WorldPartition, InBox, [&bResult, &InBox, &OutActorDescs](const FWorldPartitionActorDescInstance* ActorDesc) { bResult &= HandleIntersectingActorDesc(ActorDesc, InBox, OutActorDescs); return true; })
152 Возвращает bResult
```

<a id="sym-1364181"></a>

## UWorldPartitionBlueprintLibrary::GetIntersectingActorDescs::__anonf77d77040202

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 147 · function

```
UWorldPartitionBlueprintLibrary::GetIntersectingActorDescs::__anonf77d77040202(const FWorldPartitionActorDescInstance* ActorDesc)
```

Лямбда AST · строки 147–150

```
146 Захват лямбды — [&bResult, &InBox, &OutActorDescs]
148 Обновляет bResult операцией &= с HandleIntersectingActorDesc(ActorDesc, InBox, OutActorDescs)
149 Возвращает true
```

<a id="sym-1364182"></a>

## UWorldPartitionBlueprintLibrary::GetIntersectingActorDescs

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 155 · function

```
bool UWorldPartitionBlueprintLibrary::GetIntersectingActorDescs(const UActorDescContainerInstance * InContainerInstance,const FBox & InBox,TArray<FActorDesc> & OutActorDescs)
```

AST · строки 155–168

```
157 Объявляет — bool bResult = true;
159 Цикл — for (UActorDescContainerInstance::TConstIterator<> Iterator(InContainerInstance); Iterator; ++Iterator)
161   Если (Iterator->GetEditorBounds().Intersect(InBox))
163     Обновляет bResult операцией &= с HandleIntersectingActorDesc(*Iterator, InBox, OutActorDescs)
167 Возвращает bResult
```

<a id="sym-1364183"></a>

## UWorldPartitionBlueprintLibrary::GetEditorWorldBounds

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 171 · function

```
FBox UWorldPartitionBlueprintLibrary::GetEditorWorldBounds()
```

AST · строки 171–180

```
173 Ветка препроцессора — #if WITH_EDITOR
174   Если (UWorldPartition* WorldPartition = GetWorldPartition())
176     Возвращает WorldPartition->GetEditorWorldBounds()
179 Возвращает FBox(ForceInit)
```

<a id="sym-1364184"></a>

## UWorldPartitionBlueprintLibrary::GetRuntimeWorldBounds

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 182 · function

```
FBox UWorldPartitionBlueprintLibrary::GetRuntimeWorldBounds()
```

AST · строки 182–191

```
184 Ветка препроцессора — #if WITH_EDITOR
185   Если (UWorldPartition* WorldPartition = GetWorldPartition())
187     Возвращает WorldPartition->GetRuntimeWorldBounds()
190 Возвращает FBox(ForceInit)
```

<a id="sym-1364185"></a>

## UWorldPartitionBlueprintLibrary::LoadActors

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 193 · function

```
void UWorldPartitionBlueprintLibrary::LoadActors(const TArray<FGuid> & InActorsToLoad)
```

AST · строки 193–208

```
195 Ветка препроцессора — #if WITH_EDITOR
196   Если (UWorldPartition* WorldPartition = GetWorldPartition())
198     Если (LoaderAdapterActorListMap.IsEmpty())
200       Записывает в OnWorldPartitionUninitializedHandle значение WorldPartition->GetWorld()->OnWorldPartitionUninitialized().AddStatic(&UWorldPartitionBlueprintLibrary::OnWorldPartitionUninitialized)
203     Объявляет — TUniquePtr<FLoaderAdapterActorList>& LoaderAdapterActorList = LoaderAdapterActorListMap.FindOrAdd(WorldPartition, MakeUnique<FLoaderAdapterActorList>(WorldPartition->GetWorld()));
205     Вызывает LoaderAdapterActorList->AddActors(InActorsToLoad)
```

<a id="sym-1364186"></a>

## UWorldPartitionBlueprintLibrary::UnloadActors

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 210 · function

```
void UWorldPartitionBlueprintLibrary::UnloadActors(const TArray<FGuid> & InActorsToUnload)
```

AST · строки 210–221

```
212 Ветка препроцессора — #if WITH_EDITOR
213   Если (UWorldPartition* WorldPartition = GetWorldPartition())
215     Если (TUniquePtr<FLoaderAdapterActorList>* LoaderAdapterActorList = LoaderAdapterActorListMap.Find(WorldPartition))
217       Вызывает (*LoaderAdapterActorList)->RemoveActors(InActorsToUnload)
```

<a id="sym-1364187"></a>

## UWorldPartitionBlueprintLibrary::PinActors

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 223 · function

```
void UWorldPartitionBlueprintLibrary::PinActors(const TArray<FGuid> & InActorsToPin)
```

AST · строки 223–231

```
225 Ветка препроцессора — #if WITH_EDITOR
226   Если (UWorldPartition* WorldPartition = GetWorldPartition())
228     Вызывает WorldPartition->PinActors(InActorsToPin)
```

<a id="sym-1364188"></a>

## UWorldPartitionBlueprintLibrary::UnpinActors

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 233 · function

```
void UWorldPartitionBlueprintLibrary::UnpinActors(const TArray<FGuid> & InActorsToUnpin)
```

AST · строки 233–241

```
235 Ветка препроцессора — #if WITH_EDITOR
236   Если (UWorldPartition* WorldPartition = GetWorldPartition())
238     Вызывает WorldPartition->UnpinActors(InActorsToUnpin)
```

<a id="sym-1364189"></a>

## UWorldPartitionBlueprintLibrary::GetActorDescs

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 243 · function

```
bool UWorldPartitionBlueprintLibrary::GetActorDescs(TArray<FActorDesc> & OutActorDescs)
```

AST · строки 243–252

```
245 Ветка препроцессора — #if WITH_EDITOR
246   Если (UWorldPartition* WorldPartition = GetWorldPartition())
248     Возвращает GetActorDescs(WorldPartition, OutActorDescs)
251 Возвращает false
```

<a id="sym-1364190"></a>

## UWorldPartitionBlueprintLibrary::GetIntersectingActorDescs

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 254 · function

```
bool UWorldPartitionBlueprintLibrary::GetIntersectingActorDescs(const FBox & InBox,TArray<FActorDesc> & OutActorDescs)
```

AST · строки 254–263

```
256 Ветка препроцессора — #if WITH_EDITOR
257   Если (UWorldPartition* WorldPartition = GetWorldPartition())
259     Возвращает GetIntersectingActorDescs(WorldPartition, InBox, OutActorDescs)
262 Возвращает false
```

<a id="sym-1364191"></a>

## UWorldPartitionBlueprintLibrary::GetActorDescsForActors

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 265 · function

```
bool UWorldPartitionBlueprintLibrary::GetActorDescsForActors(const TArray<AActor * > & InActors,TArray<FActorDesc> & OutActorDescs)
```

AST · строки 265–284

```
267 Объявляет — bool bResult = false;
269 Ветка препроцессора — #if WITH_EDITOR
270   Если (UWorldPartition* WorldPartition = GetWorldPartition())
272     Перебор — for (AActor* Actor : InActors)
274       Если (FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstance(Actor->GetActorGuid()))
276         Вызывает OutActorDescs.Emplace(*ActorDescInstance)
277         Записывает в bResult значение true
283 Возвращает bResult
```

<a id="sym-1364192"></a>

## UWorldPartitionBlueprintLibrary::GetDataLayerManager

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 286 · function

```
UDataLayerManager * UWorldPartitionBlueprintLibrary::GetDataLayerManager(class UObject * WorldContextObject)
```

Возвращает результат UDataLayerManager::GetDataLayerManager с аргументами WorldContextObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает UDataLayerManager::GetDataLayerManager(WorldContextObject)
```

<a id="sym-1364193"></a>

## UWorldPartitionBlueprintLibrary::GetDataLayerManagerForObject

Source/Runtime/Engine/Private/WorldPartitionBlueprintLibrary.cpp, строка 291 · function

```
UDataLayerManager * UWorldPartitionBlueprintLibrary::GetDataLayerManagerForObject(class UObject * Object)
```

Возвращает результат UDataLayerManager::GetDataLayerManager с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает UDataLayerManager::GetDataLayerManager(Object)
```

<a id="sym-1364194"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 48 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWorldSettings,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1364195"></a>

## WorldSettingsUtils::CanDeleteOrReplaceCommon

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 68 · function

```
bool WorldSettingsUtils::CanDeleteOrReplaceCommon(const AWorldSettings * InActor,FText & OutReason)
```

AST · строки 68–78

```
70 Объявляет — const ULevel* OwnerLevel = InActor->GetLevel();
71 Если (OwnerLevel && OwnerLevel->GetWorldSettings() == InActor)
73   Записывает в OutReason значение NSLOCTEXT("WorldSettings", "CanDeleteOrReplace_Error_WorldSettings", "Can't delete or replace a level's world settings.")
74   Возвращает false
77 Возвращает true
```

<a id="sym-1364196"></a>

## AWorldSettings::AWorldSettings

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 84 · function

```
AWorldSettings::AWorldSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 84–165

```
85 Инициализирует — : Super(ObjectInitializer.DoNotCreateDefaultSubobject(TEXT("Sprite"))) , WorldPartition(nullptr)
89 Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UClass> DmgType_Environmental_Object; FConstructorStatics() : DmgType_Environmental_Object(TEXT("/Engine/EngineDamageTypes/DmgTypeBP_Environmental.DmgTypeBP_Environmental_C")) { } }
97 Объявляет — static FConstructorStatics ConstructorStatics;
99 Записывает в bEnableWorldBoundsChecks значение true
100 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bEnableNavigationSystem = true;
102 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS NavigationSystemConfig = nullptr;
104 Записывает в bEnableAISystem значение true
105 Записывает в AISystemClass значение UAISystemBase::GetAISystemClassName()
106 Записывает в bUseAutomaticUGCNavigation значение false
107 Записывает в bEnableWorldComposition значение false
108 Записывает в bEnableWorldOriginRebasing значение false
109 Ветка препроцессора — #if WITH_EDITORONLY_DATA
110   Записывает в bEnableLargeWorlds_DEPRECATED значение (UE_USE_UE4_WORLD_MAX != 0)
111   Записывает в bEnableHierarchicalLODSystem_DEPRECATED значение true
112   Записывает в NumHLODLevels значение 0
113   Записывает в bGenerateSingleClusterForLevel значение false
116 Записывает в KillZ значение -UE_OLD_HALF_WORLD_MAX1
117 Записывает в KillZDamageType значение ConstructorStatics.DmgType_Environmental_Object.Object
119 Ветка препроцессора — #if WITH_EDITORONLY_DATA
120   Записывает в InstancedFoliageGridSize значение DefaultPlacementGridSize = LandscapeSplineMeshesGridSize = 25600
121   Записывает в NavigationDataChunkGridSize значение 102400
122   Записывает в NavigationDataBuilderLoadingCellSize значение 102400 * 4
123   Записывает в bHideEnableStreamingWarning значение false
124   Записывает в bIncludeGridSizeInNameForFoliageActors значение false
125   Записывает в bIncludeGridSizeInNameForPartitionedActors значение false
127 Записывает в WorldToMeters значение 100.f
129 Записывает в DefaultPhysicsVolumeClass значение ADefaultPhysicsVolume::StaticClass()
130 Записывает в GameNetworkManagerClass значение AGameNetworkManager::StaticClass()
131 Вызывает SetRemoteRoleForBackwardsCompat(ROLE_SimulatedProxy)
132 Записывает в bReplicates значение true
133 Записывает в bAlwaysRelevant значение true
134 Записывает в TimeDilation значение 1.0f
135 Записывает в CinematicTimeDilation значение 1.0f
136 Записывает в DemoPlayTimeDilation значение 1.0f
137 Записывает в bAllowTimeDilation значение true
138 Записывает в PackedLightAndShadowMapTextureSize значение 1024
139 Вызывает SetHidden(false)
141 Записывает в DefaultColorScale значение FVector(1.0f, 1.0f, 1.0f)
142 Записывает в DefaultMaxDistanceFieldOcclusionDistance значение 600
143 Записывает в GlobalDistanceFieldViewDistance значение 20000
144 Записывает в DynamicIndirectShadowsSelfShadowingIntensity значение .8f
145 Записывает в bPlaceCellsOnlyAlongCameraTracks значение false
146 Записывает в VisibilityCellSize значение 200
147 Записывает в VisibilityAggressiveness значение VIS_LeastAggressive
149 Записывает в VolumetricLightmapLoadingRange значение 6400
151 Ветка препроцессора — #if WITH_EDITORONLY_DATA
152   Записывает в bActorLabelEditable значение false
155 Записывает в bReplayRewindable значение true
157 Записывает в MaxNumberOfBookmarks значение 10
159 Записывает в DefaultBookmarkClass значение UBookMark::StaticClass()
160 Записывает в LastBookmarkClass значение DefaultBookmarkClass
162 Записывает в LevelInstancePivotOffset значение FVector::ZeroVector
164 Записывает в bReuseAddressAndPort значение false
```

<a id="sym-1364197"></a>

## AWorldSettings::AWorldSettings::FConstructorStatics::FConstructorStatics

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 92 · function

```
AWorldSettings::AWorldSettings::FConstructorStatics::FConstructorStatics()
```

AST · строки 92–95

```
93 Инициализирует — : DmgType_Environmental_Object(TEXT("/Engine/EngineDamageTypes/DmgTypeBP_Environmental.DmgTypeBP_Environmental_C"))
94 Пустое тело функции.
```

<a id="sym-1364198"></a>

## AWorldSettings::PostInitProperties

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 167 · function

```
void AWorldSettings::PostInitProperties()
```

AST · строки 167–214

```
169 Вызывает Super::PostInitProperties()
170 Если (HasAnyFlags(RF_NeedLoad|RF_WasLoaded|RF_ClassDefaultObject) == false)
172   Объявляет — TSubclassOf<UNavigationSystemConfig> NavSystemConfigClass = UNavigationSystemConfig::GetDefaultConfigClass();
173   Если (*NavSystemConfigClass)
175     Записывает в NavigationSystemConfig значение NewObject<UNavigationSystemConfig>(this, NavSystemConfigClass)
179 Если (MinGlobalTimeDilation < 0)
181   Записывает в MinGlobalTimeDilation значение 0
184 Если (MaxGlobalTimeDilation < 0)
186   Записывает в MaxGlobalTimeDilation значение 0
189 Если (MinCinematicTimeDilation < 0)
191   Записывает в MinCinematicTimeDilation значение 0
194 Если (MaxCinematicTimeDilation < 0)
196   Записывает в MaxCinematicTimeDilation значение 0
199 Если (MinUndilatedFrameTime < 0)
201   Записывает в MinUndilatedFrameTime значение 0
204 Если (MaxUndilatedFrameTime < 0)
206   Записывает в MaxUndilatedFrameTime значение 0
209 Если (!HasAnyFlags(RF_ClassDefaultObject))
211   Вызывает UpdateNumberOfBookmarks()
212   Вызывает UpdateBookmarkClass()
```

<a id="sym-1364199"></a>

## AWorldSettings::PreInitializeComponents

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 216 · function

```
void AWorldSettings::PreInitializeComponents()
```

AST · строки 216–245

```
218 Вызывает Super::PreInitializeComponents()
222 Если (GetNetMode() != NM_DedicatedServer && IsInPersistentLevel())
224   Объявляет — UWorld* World = GetWorld();
225   Вызывает check(World)
228   Если (World->MyParticleEventManager == NULL && !GEngine->ParticleEventManagerClassPath.IsEmpty())
230     Объявляет — UObject* Object = StaticLoadObject(UClass::StaticClass(), NULL, *GEngine->ParticleEventManagerClassPath, NULL, LOAD_NoWarn, NULL);
231     Если (Object != NULL)
233       Объявляет — TSubclassOf<AParticleEventManager> ParticleEventManagerClass = Cast<UClass>(Object);
234       Если (ParticleEventManagerClass != NULL)
236         Объявляет — FActorSpawnParameters SpawnParameters;
237         Записывает в SpawnParameters.Owner значение this
238         Записывает в SpawnParameters.Instigator значение GetInstigator()
239         Обновляет SpawnParameters.ObjectFlags операцией |= с RF_Transient
240         Записывает в World->MyParticleEventManager значение World->SpawnActor<AParticleEventManager>(ParticleEventManagerClass, SpawnParameters)
```

<a id="sym-1364200"></a>

## AWorldSettings::PostRegisterAllComponents

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 247 · function

```
void AWorldSettings::PostRegisterAllComponents()
```

AST · строки 247–256

```
249 Вызывает Super::PostRegisterAllComponents()
251 Объявляет — UWorld* World = GetWorld();
252 Если (FAudioDeviceHandle AudioDevice = World->GetAudioDevice())
254   Вызывает AudioDevice->SetDefaultAudioSettings(World, DefaultReverbSettings, DefaultAmbientZoneSettings)
```

<a id="sym-1364201"></a>

## AWorldSettings::GetWorldPartition

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 258 · function

```
UWorldPartition * AWorldSettings::GetWorldPartition() const
```

AST · строки 258–261

```
260 Возвращает WorldPartition
```

<a id="sym-1364202"></a>

## AWorldSettings::SetWorldPartition

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 263 · function

```
void AWorldSettings::SetWorldPartition(UWorldPartition * InWorldPartition)
```

AST · строки 263–268

```
265 Вызывает check(!InWorldPartition || !WorldPartition)
266 Записывает в WorldPartition значение InWorldPartition
267 Вызывает ApplyWorldPartitionForcedSettings()
```

<a id="sym-1364203"></a>

## AWorldSettings::ApplyWorldPartitionForcedSettings

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 270 · function

```
void AWorldSettings::ApplyWorldPartitionForcedSettings()
```

AST · строки 270–288

```
272 Объявляет — static const auto CVarAllowStaticLightingOnWPMaps = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.AllowStaticLightingInWorldPartitionMaps"));
274 Записывает в bEnableWorldComposition значение false
275 Записывает в bPrecomputeVisibility значение false
276 Если (CVarAllowStaticLightingOnWPMaps->GetValueOnAnyThread() != 0)
280 Иначе
282   Записывает в bForceNoPrecomputedLighting значение true
284 Ветка препроцессора — #if WITH_EDITOR
286   Записывает в LightmassSettings.bWorldPartition значение true
```

<a id="sym-1364204"></a>

## AWorldSettings::GetGravityZ

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 290 · function

```
float AWorldSettings::GetGravityZ() const
```

AST · строки 290–300

```
292 Если (!bWorldGravitySet)
295   Объявляет — AWorldSettings* const MutableThis = const_cast<AWorldSettings*>(this);
296   Записывает в MutableThis->WorldGravityZ значение bGlobalGravitySet ? GlobalGravityZ : UPhysicsSettings::Get()->DefaultGravityZ
299 Возвращает WorldGravityZ
```

<a id="sym-1364205"></a>

## AWorldSettings::SupportsWorldPartitionStreamingChanged

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 303 · function

```
void AWorldSettings::SupportsWorldPartitionStreamingChanged()
```

AST · строки 303–309

```
305 Если (WorldPartition)
307   Вызывает WorldPartition->OnEnableStreamingChanged()
```

<a id="sym-1364206"></a>

## AWorldSettings::OnRep_WorldGravityZ

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 312 · function

```
void AWorldSettings::OnRep_WorldGravityZ()
```

Выполняет присваивание bWorldGravitySet из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 312–315

```
314 Записывает в bWorldGravitySet значение true
```

<a id="sym-1364207"></a>

## AWorldSettings::OnRep_NaniteSettings

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 317 · function

```
void AWorldSettings::OnRep_NaniteSettings()
```

AST · строки 317–323

```
320 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
322 Вызывает OnNaniteSettingsChanged.Broadcast(this)
```

<a id="sym-1364208"></a>

## AWorldSettings::SetAllowMaskedMaterials

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 325 · function

```
void AWorldSettings::SetAllowMaskedMaterials(bool bState)
```

AST · строки 325–332

```
327 Если (GetLocalRole() == ROLE_Authority)
329   Записывает в NaniteSettings.bAllowMaskedMaterials значение bState
330   Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(AWorldSettings, NaniteSettings, this)
```

<a id="sym-1364209"></a>

## AWorldSettings::FixupDeltaSeconds

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 334 · function

```
float AWorldSettings::FixupDeltaSeconds(float DeltaSeconds,float RealDeltaSeconds)
```

AST · строки 334–343

```
337 Объявляет — float const Dilation = GetEffectiveTimeDilation();
338 Объявляет — float const MinFrameTime = MinUndilatedFrameTime * Dilation;
339 Объявляет — float const MaxFrameTime = MaxUndilatedFrameTime * Dilation;
342 Возвращает FMath::Clamp(DeltaSeconds, MinFrameTime, MaxFrameTime)
```

<a id="sym-1364210"></a>

## AWorldSettings::SetTimeDilation

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 345 · function

```
float AWorldSettings::SetTimeDilation(float NewTimeDilation)
```

AST · строки 345–349

```
347 Записывает в TimeDilation значение FMath::Clamp(NewTimeDilation, MinGlobalTimeDilation, MaxGlobalTimeDilation)
348 Возвращает TimeDilation
```

<a id="sym-1364211"></a>

## AWorldSettings::SetCinematicTimeDilation

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 351 · function

```
float AWorldSettings::SetCinematicTimeDilation(float NewCinematicTimeDilation)
```

AST · строки 351–355

```
353 Записывает в CinematicTimeDilation значение FMath::Clamp(NewCinematicTimeDilation, MinCinematicTimeDilation, MaxCinematicTimeDilation)
354 Возвращает CinematicTimeDilation
```

<a id="sym-1364212"></a>

## AWorldSettings::SetAllowTimeDilation

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 358 · function

```
void AWorldSettings::SetAllowTimeDilation(bool NewAllowTimeDilation)
```

Выполняет присваивание bAllowTimeDilation из NewAllowTimeDilation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 358–361

```
360 Записывает в bAllowTimeDilation значение NewAllowTimeDilation
```

<a id="sym-1364213"></a>

## AWorldSettings::NotifyBeginPlay

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 363 · function

```
void AWorldSettings::NotifyBeginPlay()
```

AST · строки 363–379

```
365 Объявляет — UWorld* World = GetWorld();
366 Если (!World->GetBegunPlay())
368   Вызывает World->OnWorldPreBeginPlay.Broadcast()
370   Цикл — for (FActorIterator It(World); It; ++It)
372     Вызывает SCOPE_CYCLE_COUNTER(STAT_ActorBeginPlay)
373     Объявляет — const bool bFromLevelLoad = true;
374     Вызывает It->DispatchBeginPlay(bFromLevelLoad)
377   Вызывает World->SetBegunPlay(true)
```

<a id="sym-1364214"></a>

## AWorldSettings::NotifyMatchStarted

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 381 · function

```
void AWorldSettings::NotifyMatchStarted()
```

AST · строки 381–386

```
383 Объявляет — UWorld* World = GetWorld();
384 Вызывает World->OnWorldMatchStarting.Broadcast()
385 Записывает в World->bMatchStarted значение true
```

<a id="sym-1364215"></a>

## AWorldSettings::GetLifetimeReplicatedProps

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 388 · function

```
void AWorldSettings::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 388–401

```
390 Вызывает Super::GetLifetimeReplicatedProps( OutLifetimeProps )
392 Вызывает DOREPLIFETIME( AWorldSettings, PauserPlayerState )
393 Вызывает DOREPLIFETIME( AWorldSettings, TimeDilation )
394 Вызывает DOREPLIFETIME( AWorldSettings, CinematicTimeDilation )
395 Вызывает DOREPLIFETIME( AWorldSettings, WorldGravityZ )
396 Вызывает DOREPLIFETIME( AWorldSettings, bHighPriorityLoading )
398 Объявляет — FDoRepLifetimeParams SharedParams;
399 Записывает в SharedParams.bIsPushBased значение true
400 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST( AWorldSettings, NaniteSettings, SharedParams )
```

<a id="sym-1364216"></a>

## AWorldSettings::GetDynamicLoadingRangeScalingEnable

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 404 · function

```
bool AWorldSettings::GetDynamicLoadingRangeScalingEnable() const
```

AST · строки 404–411

```
407 Объявляет — UWorld* EditorWorld = (GEditor) ? GEditor->GetEditorWorldContext().World() : nullptr;
410 Возвращает DynamicLoadingRangeScaling.bEnabled && EditorWorld && !GetDefault<UWorldPartitionEditorPerProjectUserSettings>()->GetForceDisableDynamicLoadingRangeScaling(EditorWorld)
```

<a id="sym-1364217"></a>

## AWorldSettings::Serialize

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 418 · function

```
void AWorldSettings::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 418–479

```
420 Вызывает Super::Serialize(Ar)
422 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
423 Вызывает Ar.UsingCustomVersion(FEnterpriseObjectVersion::GUID)
424 Вызывает Ar.UsingCustomVersion(FWorldSettingCustomVersion::GUID)
426 Если (Ar.UEVer() < VER_UE4_ADD_OVERRIDE_GRAVITY_FLAG)
429   Если (GlobalGravityZ != 0.0f)
431     Записывает в bGlobalGravitySet значение true
434 Ветка препроцессора — #if WITH_EDITOR
435   Если (Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::ConvertHLODScreenSize)
437     Перебор — for (FHierarchicalSimplification& Setup : HierarchicalLODSetup)
439       Объявляет — const float OldScreenSize = Setup.TransitionScreenSize;
441       Объявляет — const float HalfFOV = UE_PI * 0.25f;
442       Объявляет — const float ScreenWidth = 1920.0f;
443       Объявляет — const float ScreenHeight = 1080.0f;
444       Объявляет — const FPerspectiveMatrix ProjMatrix(HalfFOV, ScreenWidth, ScreenHeight, 1.0f);
446       Объявляет — const float DummySphereRadius = 16.0f;
447       Объявляет — const float ScreenArea = OldScreenSize * (ScreenWidth * ScreenHeight);
448       Объявляет — const float ScreenRadius = FMath::Sqrt(ScreenArea / UE_PI);
449       Объявляет — const float ScreenDistance = FMath::Max(ScreenWidth / 2.0f * ProjMatrix.M[0][0], ScreenHeight / 2.0f * ProjMatrix.M[1][1]) * DummySphereRadius / ScreenRadius;
451       Записывает в Setup.TransitionScreenSize значение ComputeBoundsScreenSize(FVector::ZeroVector, DummySphereRadius, FVector(0.0f, 0.0f, ScreenDistance), ProjMatrix)
456 Ветка препроцессора — #if WITH_EDITORONLY_DATA
457   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Ar.IsLoading())
460   Если (Ar.CustomVer(FEnterpriseObjectVersion::GUID) < FEnterpriseObjectVersion::BookmarkExtensibilityUpgrade)
462     Объявляет — const TObjectPtr<UBookmarkBase>* LocalBookmarks = reinterpret_cast<TObjectPtr<UBookmarkBase>*>(BookMarks);
464     Объявляет — const int32 NumBookmarks = sizeof(BookMarks) / sizeof(UBookMark*);
465     Записывает в BookmarkArray значение TArray<TObjectPtr<UBookmarkBase>>(LocalBookmarks, NumBookmarks)
466     Вызывает AdjustNumberOfBookmarks()
469   Если (Ar.CustomVer(FWorldSettingCustomVersion::GUID) < FWorldSettingCustomVersion::DeprecatedEnableHierarchicalLODSystem)
471     Если (!bEnableHierarchicalLODSystem_DEPRECATED)
473       Вызывает ResetHierarchicalLODSetup()
477   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1364218"></a>

## AWorldSettings::AddAssetUserData

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 481 · function

```
void AWorldSettings::AddAssetUserData(UAssetUserData * InUserData)
```

AST · строки 481–488

```
483 Если (InUserData != NULL)
485   Вызывает RemoveUserDataOfClass(InUserData->GetClass())
486   Вызывает AssetUserData.Add(InUserData)
```

<a id="sym-1364219"></a>

## AWorldSettings::GetAssetUserDataOfClass

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 490 · function

```
UAssetUserData * AWorldSettings::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 490–502

```
492 Объявляет — const TArray<UAssetUserData*>* ArrayPtr = GetAssetUserDataArray();
493 Цикл — for (int32 DataIdx = 0; DataIdx < ArrayPtr->Num(); DataIdx++)
495   Объявляет — UAssetUserData* Datum = (*ArrayPtr)[DataIdx];
496   Если (Datum != NULL && Datum->IsA(InUserDataClass))
498     Возвращает Datum
501 Возвращает NULL
```

<a id="sym-1364220"></a>

## AWorldSettings::GetAssetUserDataArray

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 504 · function

```
const TArray<UAssetUserData * > * AWorldSettings::GetAssetUserDataArray() const
```

AST · строки 504–522

```
506 Ветка препроцессора — #if WITH_EDITOR
507   Если (IsRunningCookCommandlet())
509     Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
511   Иначе
513     Объявляет — static thread_local TArray<TObjectPtr<UAssetUserData>> CachedAssetUserData;
514     Вызывает CachedAssetUserData.Reset()
515     Вызывает CachedAssetUserData.Append(AssetUserData)
516     Вызывает CachedAssetUserData.Append(AssetUserDataEditorOnly)
517     Возвращает &ToRawPtrTArrayUnsafe(CachedAssetUserData)
519   Ветка препроцессора — #else
520     Возвращает &ToRawPtrTArrayUnsafe(AssetUserData)
```

<a id="sym-1364221"></a>

## AWorldSettings::GetHierarchicalLODSetup

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 525 · function

```
const TArray<FHierarchicalSimplification> & AWorldSettings::GetHierarchicalLODSetup() const
```

Границы Ctags · строки 525–540

```
527 Объявляет — const UHierarchicalLODSettings* HLODSettings = GetDefault<UHierarchicalLODSettings>();
530 Если (HLODSetupAsset.LoadSynchronous())
532   Возвращает HLODSetupAsset->GetDefaultObject<UHierarchicalLODSetup>()->HierarchicalLODSetup
534 Иначе
534   Если (HLODSettings->bForceSettingsInAllMaps && HLODSettings->DefaultSetup.IsValid())
536     Возвращает HLODSettings->DefaultSetup->GetDefaultObject<UHierarchicalLODSetup>()->HierarchicalLODSetup
539 Возвращает HierarchicalLODSetup
```

<a id="sym-1364222"></a>

## AWorldSettings::GetHierarchicalLODSetup

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 542 · function

```
TArray<FHierarchicalSimplification> & AWorldSettings::GetHierarchicalLODSetup()
```

Границы Ctags · строки 542–557

```
544 Объявляет — UHierarchicalLODSettings* HLODSettings = GetMutableDefault<UHierarchicalLODSettings>();
547 Если (HLODSetupAsset.LoadSynchronous())
549   Возвращает HLODSetupAsset->GetDefaultObject<UHierarchicalLODSetup>()->HierarchicalLODSetup
551 Иначе
551   Если (HLODSettings->bForceSettingsInAllMaps && HLODSettings->DefaultSetup.LoadSynchronous())
553     Возвращает HLODSettings->DefaultSetup->GetDefaultObject<UHierarchicalLODSetup>()->HierarchicalLODSetup
556 Возвращает HierarchicalLODSetup
```

<a id="sym-1364223"></a>

## AWorldSettings::GetNumHierarchicalLODLevels

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 559 · function

```
int32 AWorldSettings::GetNumHierarchicalLODLevels() const
```

AST · строки 559–574

```
561 Объявляет — const UHierarchicalLODSettings* HLODSettings = GetDefault<UHierarchicalLODSettings>();
564 Если (HLODSetupAsset.LoadSynchronous())
566   Возвращает HLODSetupAsset->GetDefaultObject<UHierarchicalLODSetup>()->HierarchicalLODSetup.Num()
568 Иначе
568   Если (HLODSettings->bForceSettingsInAllMaps && HLODSettings->DefaultSetup.IsValid())
570     Возвращает HLODSettings->DefaultSetup->GetDefaultObject<UHierarchicalLODSetup>()->HierarchicalLODSetup.Num()
573 Возвращает HierarchicalLODSetup.Num()
```

<a id="sym-1364224"></a>

## AWorldSettings::GetHierarchicalLODBaseMaterial

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 576 · function

```
UMaterialInterface * AWorldSettings::GetHierarchicalLODBaseMaterial() const
```

AST · строки 576–594

```
578 Объявляет — UMaterialInterface* Material = GetDefault<UHierarchicalLODSettings>()->BaseMaterial.LoadSynchronous();
580 Если (!OverrideBaseMaterial.IsNull())
582   Записывает в Material значение OverrideBaseMaterial.LoadSynchronous()
585 Если (HLODSetupAsset.LoadSynchronous())
587   Если (!HLODSetupAsset->GetDefaultObject<UHierarchicalLODSetup>()->OverrideBaseMaterial.IsNull())
589     Записывает в Material значение HLODSetupAsset->GetDefaultObject<UHierarchicalLODSetup>()->OverrideBaseMaterial.LoadSynchronous()
593 Возвращает Material
```

<a id="sym-1364225"></a>

## AWorldSettings::ResetHierarchicalLODSetup

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 596 · function

```
void AWorldSettings::ResetHierarchicalLODSetup()
```

AST · строки 596–602

```
598 Записывает в HLODSetupAsset значение nullptr
599 Записывает в OverrideBaseMaterial значение nullptr
600 Вызывает HierarchicalLODSetup.Reset()
601 Записывает в NumHLODLevels значение 0
```

<a id="sym-1364226"></a>

## AWorldSettings::SaveDefaultWorldPartitionSettings

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 604 · function

```
void AWorldSettings::SaveDefaultWorldPartitionSettings()
```

AST · строки 604–623

```
606 Вызывает ResetDefaultWorldPartitionSettings()
608 Если (WorldPartition)
610   Записывает в DefaultWorldPartitionSettings.LoadedEditorRegions значение WorldPartition->GetUserLoadedEditorRegions()
612   Если (const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(GetWorld()))
614     Объявляет — TArray<const UDataLayerInstance*> LoadedDataLayersPtrArray;
615     Объявляет — TArray<const UDataLayerInstance*> NotLoadedDataLayersPtrArray;
616     Вызывает DataLayerManager->GetUserLoadedInEditorStates(LoadedDataLayersPtrArray, NotLoadedDataLayersPtrArray)
617     Вызывает DefaultWorldPartitionSettings.LoadedDataLayers.Reset(LoadedDataLayersPtrArray.Num())
618     Вызывает DefaultWorldPartitionSettings.NotLoadedDataLayers.Reset(NotLoadedDataLayersPtrArray.Num())
619     Вызывает Algo::Transform(LoadedDataLayersPtrArray, DefaultWorldPartitionSettings.LoadedDataLayers, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->GetAsset(); })
620     Вызывает Algo::Transform(NotLoadedDataLayersPtrArray, DefaultWorldPartitionSettings.NotLoadedDataLayers, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->GetAsset(); })
```

<a id="sym-1364227"></a>

## AWorldSettings::SaveDefaultWorldPartitionSettings::__anonc6b408f10102

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 619 · function

```
AWorldSettings::SaveDefaultWorldPartitionSettings::__anonc6b408f10102(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 619–619

```
619 Захват лямбды — []
619 Возвращает DataLayerInstance->GetAsset()
```

<a id="sym-1364228"></a>

## AWorldSettings::SaveDefaultWorldPartitionSettings::__anonc6b408f10202

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 620 · function

```
AWorldSettings::SaveDefaultWorldPartitionSettings::__anonc6b408f10202(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 620–620

```
620 Захват лямбды — []
620 Возвращает DataLayerInstance->GetAsset()
```

<a id="sym-1364229"></a>

## AWorldSettings::ResetDefaultWorldPartitionSettings

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 625 · function

```
void AWorldSettings::ResetDefaultWorldPartitionSettings()
```

AST · строки 625–629

```
627 Вызывает Modify()
628 Вызывает DefaultWorldPartitionSettings.Reset()
```

<a id="sym-1364230"></a>

## AWorldSettings::GetDefaultWorldPartitionSettings

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 631 · function

```
const FWorldPartitionPerWorldSettings * AWorldSettings::GetDefaultWorldPartitionSettings() const
```

AST · строки 631–639

```
633 Если (WorldPartition)
635   Возвращает &DefaultWorldPartitionSettings
638 Возвращает nullptr
```

<a id="sym-1364231"></a>

## AWorldSettings::RemoveUserDataOfClass

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 642 · function

```
void AWorldSettings::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

AST · строки 642–664

```
644 Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserData.Num(); DataIdx++)
646   Объявляет — UAssetUserData* Datum = AssetUserData[DataIdx];
647   Если (Datum != NULL && Datum->IsA(InUserDataClass))
649     Вызывает AssetUserData.RemoveAt(DataIdx)
650     Завершает вызов без значения
653 Ветка препроцессора — #if WITH_EDITOR
654   Цикл — for (int32 DataIdx = 0; DataIdx < AssetUserDataEditorOnly.Num(); DataIdx++)
656     Объявляет — UAssetUserData* Datum = AssetUserDataEditorOnly[DataIdx];
657     Если (Datum != NULL && Datum->IsA(InUserDataClass))
659       Вызывает AssetUserDataEditorOnly.RemoveAt(DataIdx)
660       Завершает вызов без значения
```

<a id="sym-1364232"></a>

## AWorldSettings::PostLoad

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 666 · function

```
void AWorldSettings::PostLoad()
```

AST с фрагментами · строки 666–697

```
668 Вызывает Super::PostLoad()
670 Ветка препроцессора — #if WITH_EDITOR
671   Если (WorldPartition)
674     Вызывает ApplyWorldPartitionForcedSettings()
677     Вызывает ResetHierarchicalLODSetup()
681 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // temporarily using deprecated bEnableNavigationSystem for backwards compatibility if (bEnableNavigationSystem && NavigationSystemConfig == nullptr)
685 Объявляет — ULevel* Level = GetLevel();
686 Если (Level)
688   Объявляет — TSubclassOf<UNavigationSystemConfig> NavSystemConfigClass = UNavigationSystemConfig::GetDefaultConfigClass();
689   Если (*NavSystemConfigClass)
691     Записывает в NavigationSystemConfig значение NewObject<UNavigationSystemConfig>(this, NavSystemConfigClass)
693   Записывает в bEnableNavigationSystem значение false
696 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1364233"></a>

## AWorldSettings::DeclareConstructClasses

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 700 · function

```
void AWorldSettings::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 700–709

```
702 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
703 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UNavigationSystemConfig::StaticClass()))
704 Объявляет — TSubclassOf<UNavigationSystemConfig> NavSystemConfigClass = UNavigationSystemConfig::GetDefaultConfigClass();
705 Если (*NavSystemConfigClass)
707   Вызывает OutConstructClasses.Add(FTopLevelAssetPath(NavSystemConfigClass))
```

<a id="sym-1364234"></a>

## AWorldSettings::IsNavigationSystemEnabled

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 712 · function

```
bool AWorldSettings::IsNavigationSystemEnabled() const
```

AST · строки 712–715

```
714 Возвращает NavigationSystemConfig && NavigationSystemConfig->NavigationSystemClass.IsValid()
```

<a id="sym-1364235"></a>

## AWorldSettings::SetNavigationSystemConfigOverride

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 717 · function

```
void AWorldSettings::SetNavigationSystemConfigOverride(UNavigationSystemConfig * NewConfig)
```

AST · строки 717–724

```
719 Записывает в NavigationSystemConfigOverride значение NewConfig
720 Если (NavigationSystemConfig)
722   Вызывает NavigationSystemConfig->SetIsOverriden(NewConfig != nullptr && NewConfig != NavigationSystemConfig)
```

<a id="sym-1364236"></a>

## AWorldSettings::AreWorldBoundsChecksEnabled

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 726 · function

```
bool AWorldSettings::AreWorldBoundsChecksEnabled() const
```

AST · строки 726–729

```
728 Возвращает bEnableWorldBoundsChecks && !GDisableWorldBoundsChecks
```

<a id="sym-1364237"></a>

## AWorldSettings::CheckForErrors

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 733 · function

```
void AWorldSettings::CheckForErrors()
```

AST · строки 733–773

```
735 Вызывает Super::CheckForErrors()
737 Объявляет — UWorld* World = GetWorld();
739 Если (World == nullptr)
741   Завершает вызов без значения
744 Если ( World->GetWorldSettings() != this )
746   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT( "MapCheck_Message_DuplicateLevelInfo", "Duplicate level info" ) )) ->AddToken(FMapErrorToken::Create(FMapErrors::DuplicateLevelInfo))
752 Если (!World->GetWorldSettings()->bForceNoPrecomputedLighting)
754   Объявляет — int32 NumLightingScenariosEnabled = 0;
756   Цикл — for (int32 LevelIndex = 0; LevelIndex < World->GetNumLevels(); LevelIndex++)
758     Объявляет — ULevel* Level = World->GetLevels()[LevelIndex];
760     Если (Level->bIsLightingScenario && Level->bIsVisible)
762       Операция — NumLightingScenariosEnabled++
765   Если ( World->NumLightingUnbuiltObjects > 0 && NumLightingScenariosEnabled <= 1 )
767     Вызывает FMessageLog("MapCheck").Error() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT( "MapCheck_Message_RebuildLighting", "Maps need lighting rebuilt" ) )) ->AddToken(FMapErrorToken::Create(FMapErrors::RebuildLighting))
```

<a id="sym-1364238"></a>

## AWorldSettings::CanDeleteSelectedActor

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 775 · function

```
bool AWorldSettings::CanDeleteSelectedActor(FText & OutReason) const
```

AST · строки 775–783

```
777 Если (!Super::CanDeleteSelectedActor(OutReason))
779   Возвращает false
782 Возвращает WorldSettingsUtils::CanDeleteOrReplaceCommon(this, OutReason)
```

<a id="sym-1364239"></a>

## AWorldSettings::CanReplaceSelectedActor

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 785 · function

```
bool AWorldSettings::CanReplaceSelectedActor(FText & OutReason) const
```

AST · строки 785–793

```
787 Если (!Super::CanReplaceSelectedActor(OutReason))
789   Возвращает false
792 Возвращает WorldSettingsUtils::CanDeleteOrReplaceCommon(this, OutReason)
```

<a id="sym-1364240"></a>

## AWorldSettings::CanEditChange

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 796 · function

```
bool AWorldSettings::CanEditChange(const FProperty * InProperty) const
```

AST · строки 796–851

```
798 Если (InProperty)
800   Объявляет — FString PropertyName = InProperty->GetName();
802   Если (InProperty->GetOwner<UObject>() && InProperty->GetOwner<UObject>()->GetName() == TEXT("LightmassWorldInfoSettings"))
805     Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FLightmassWorldInfoSettings, bGenerateAmbientOcclusionMaterialMask) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FLightmassWorldInfoSettings, DirectIlluminationOcclusionFraction) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FLightmassWorldInfoSettings, IndirectIlluminationOcclusionFraction) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FLightmassWorldInfoSettings, OcclusionExponent) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FLightmassWorldInfoSettings, FullyOccludedSamplesFraction) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FLightmassWorldInfoSettings, MaxOcclusionDistance) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FLightmassWorldInfoSettings, bVisualizeAmbientOcclusion))
813       Возвращает LightmassSettings.bUseAmbientOcclusion
816     Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FLightmassWorldInfoSettings, VolumetricLightmapDetailCellSize) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FLightmassWorldInfoSettings, VolumetricLightmapMaximumBrickMemoryMb) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FLightmassWorldInfoSettings, VolumetricLightmapSphericalHarmonicSmoothing) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FLightmassWorldInfoSettings, VolumetricLightmapLoadingCellSize) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(AWorldSettings, VolumetricLightmapLoadingRange))
822       Возвращает LightmassSettings.VolumeLightingMethod == VLM_VolumetricLightmap
825     Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FLightmassWorldInfoSettings, VolumeLightSamplePlacementScale))
827       Возвращает LightmassSettings.VolumeLightingMethod == VLM_SparseVolumeLightingSamples
830     Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FLightmassWorldInfoSettings, EnvironmentColor))
832       Возвращает LightmassSettings.EnvironmentIntensity > 0
835   Иначе
835     Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(AWorldSettings, bEnableWorldComposition ) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(AWorldSettings, bPrecomputeVisibility))
838       Возвращает !IsPartitionedWorld()
840     Иначе
840       Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(AWorldSettings, LandscapeSplineMeshesGridSize))
842         Возвращает IsPartitionedWorld()
844   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(AWorldSettings, InstancedFoliageGridSize))
846     Возвращает false
850 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-1364241"></a>

## AWorldSettings::PostEditChangeProperty

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 853 · function

```
void AWorldSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 853–937

```
855 Объявляет — UWorld* World = GetWorld();
857 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.Property;
858 Если (PropertyThatChanged)
860   Вызывает InternalPostPropertyChanged(PropertyThatChanged->GetFName())
863 Записывает в LightmassSettings.NumIndirectLightingBounces значение FMath::Clamp(LightmassSettings.NumIndirectLightingBounces, 0, 100)
864 Записывает в LightmassSettings.NumSkyLightingBounces значение FMath::Clamp(LightmassSettings.NumSkyLightingBounces, 0, 100)
865 Записывает в LightmassSettings.IndirectLightingSmoothness значение FMath::Clamp(LightmassSettings.IndirectLightingSmoothness, .25f, 10.0f)
866 Записывает в LightmassSettings.VolumeLightSamplePlacementScale значение FMath::Clamp(LightmassSettings.VolumeLightSamplePlacementScale, .1f, 100.0f)
867 Записывает в LightmassSettings.VolumetricLightmapDetailCellSize значение FMath::Clamp(LightmassSettings.VolumetricLightmapDetailCellSize, 1.0f, 10000.0f)
868 Записывает в LightmassSettings.IndirectLightingQuality значение FMath::Clamp(LightmassSettings.IndirectLightingQuality, .1f, 100.0f)
869 Записывает в LightmassSettings.StaticLightingLevelScale значение FMath::Clamp(LightmassSettings.StaticLightingLevelScale, .001f, 1000.0f)
870 Записывает в LightmassSettings.EmissiveBoost значение FMath::Max(LightmassSettings.EmissiveBoost, 0.0f)
871 Записывает в LightmassSettings.DiffuseBoost значение FMath::Max(LightmassSettings.DiffuseBoost, 0.0f)
872 Записывает в LightmassSettings.DirectIlluminationOcclusionFraction значение FMath::Clamp(LightmassSettings.DirectIlluminationOcclusionFraction, 0.0f, 1.0f)
873 Записывает в LightmassSettings.IndirectIlluminationOcclusionFraction значение FMath::Clamp(LightmassSettings.IndirectIlluminationOcclusionFraction, 0.0f, 1.0f)
874 Записывает в LightmassSettings.OcclusionExponent значение FMath::Max(LightmassSettings.OcclusionExponent, 0.0f)
875 Записывает в LightmassSettings.FullyOccludedSamplesFraction значение FMath::Clamp(LightmassSettings.FullyOccludedSamplesFraction, 0.0f, 1.0f)
876 Записывает в LightmassSettings.MaxOcclusionDistance значение FMath::Max(LightmassSettings.MaxOcclusionDistance, 0.0f)
877 Записывает в LightmassSettings.EnvironmentIntensity значение FMath::Max(LightmassSettings.EnvironmentIntensity, 0.0f)
879 Объявляет — const FName PropName = PropertyChangedEvent.GetPropertyName();
880 Если (PropName == GET_MEMBER_NAME_CHECKED(AWorldSettings, bEnableAISystem) || PropName == GET_MEMBER_NAME_CHECKED(AWorldSettings, AISystemClass))
883   Если (World)
885     Вызывает World->CreateAISystem()
890 Записывает в PackedLightAndShadowMapTextureSize значение FMath::Clamp<uint32>( FMath::RoundUpToPowerOfTwo( PackedLightAndShadowMapTextureSize ), 512, 4096 )
892 Если (PropertyThatChanged != nullptr && World != nullptr && World->Scene)
894   Вызывает World->Scene->UpdateSceneSettings(this)
897 Перебор — for (UAssetUserData* Datum : AssetUserData)
899   Если (Datum != nullptr)
901     Вызывает Datum->PostEditChangeOwner(PropertyChangedEvent)
905 Перебор — for (UAssetUserData* Datum : AssetUserDataEditorOnly)
907   Если (Datum != nullptr)
909     Вызывает Datum->PostEditChangeOwner(PropertyChangedEvent)
913 Если (PropName == GET_MEMBER_NAME_CHECKED(AWorldSettings, bShowInstancedFoliageGrid))
915   Если (bShowInstancedFoliageGrid)
917     Вызывает check(!InstancedFoliageGridGridPreviewer)
918     Записывает в InstancedFoliageGridGridPreviewer значение MakeUnique<FWorldGridPreviewer>(GetTypedOuter<UWorld>(), true)
920   Иначе
922     Вызывает check(InstancedFoliageGridGridPreviewer)
923     Вызывает InstancedFoliageGridGridPreviewer.Reset()
926   Если (InstancedFoliageGridGridPreviewer)
928     Записывает в InstancedFoliageGridGridPreviewer->CellSize значение InstancedFoliageGridSize
929     Записывает в InstancedFoliageGridGridPreviewer->GridColor значение FColor::White
930     Записывает в InstancedFoliageGridGridPreviewer->GridOffset значение FVector::ZeroVector
931     Записывает в InstancedFoliageGridGridPreviewer->LoadingRange значение MAX_int32
932     Вызывает InstancedFoliageGridGridPreviewer->Update()
936 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1364242"></a>

## AWorldSettings::PostTransacted

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 939 · function

```
void AWorldSettings::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 939–949

```
941 Вызывает Super::PostTransacted(TransactionEvent)
942 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
944   Перебор — for (const FName& PropertyName : TransactionEvent.GetChangedProperties())
946     Вызывает InternalPostPropertyChanged(PropertyName)
```

<a id="sym-1364243"></a>

## AWorldSettings::InternalPostPropertyChanged

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 951 · function

```
void AWorldSettings::InternalPostPropertyChanged(FName PropertyName)
```

AST · строки 951–1023

```
953 Если (PropertyName == GET_MEMBER_NAME_CHECKED(AWorldSettings, DefaultReverbSettings) || PropertyName == GET_MEMBER_NAME_CHECKED(AWorldSettings, DefaultAmbientZoneSettings))
955   Объявляет — UWorld* World = GetWorld();
956   Если (FAudioDeviceHandle AudioDevice = World->GetAudioDevice())
958     Вызывает AudioDevice->SetDefaultAudioSettings(World, DefaultReverbSettings, DefaultAmbientZoneSettings)
961 Иначе
961   Если (PropertyName == GET_MEMBER_NAME_CHECKED(AWorldSettings, bForceNoPrecomputedLighting) && bForceNoPrecomputedLighting)
963     Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("bForceNoPrecomputedLightingIsEnabled", "bForceNoPrecomputedLighting is now enabled, build lighting once to propagate the change (will remove existing precomputed lighting data)."))
965   Иначе
965     Если (PropertyName == GET_MEMBER_NAME_CHECKED(AWorldSettings,bEnableWorldComposition))
967       Записывает в bEnableWorldComposition значение UWorldComposition::EnableWorldCompositionEvent.IsBound() ? UWorldComposition::EnableWorldCompositionEvent.Execute(GetWorld(), bEnableWorldComposition): false
969     Иначе
969       Если (PropertyName == GET_MEMBER_NAME_CHECKED(AWorldSettings, NavigationSystemConfig))
971         Объявляет — UWorld* World = GetWorld();
972         Если (World && World->PersistentLevel)
974           Вызывает World->SetNavigationSystem(nullptr)
975           Если (NavigationSystemConfig)
977             Вызывает FNavigationSystem::AddNavigationSystemToWorld(*World, FNavigationSystemRunMode::EditorMode, NavigationSystemConfig)
981       Иначе
981         Если (PropertyName == GET_MEMBER_NAME_CHECKED(AWorldSettings, MaxNumberOfBookmarks))
983           Вызывает UpdateNumberOfBookmarks()
985         Иначе
985           Если (PropertyName == GET_MEMBER_NAME_CHECKED(AWorldSettings, DefaultBookmarkClass))
987             Вызывает UpdateBookmarkClass()
989           Иначе
989             Если (PropertyName == GET_MEMBER_NAME_CHECKED(AWorldSettings, DefaultBookmark))
991               Вызывает OnDefaultBookmarkChanged.Broadcast(this)
994 Если (GetWorld() != nullptr && GetWorld()->PersistentLevel && GetWorld()->PersistentLevel->GetWorldSettings() == this)
996   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FHierarchicalSimplification, TransitionScreenSize))
998     Вызывает GEditor->BroadcastHLODTransitionScreenSizeChanged()
1000   Иначе
1000     Если (PropertyName == GET_MEMBER_NAME_CHECKED(AWorldSettings, HierarchicalLODSetup))
1002       Вызывает GEditor->BroadcastHLODLevelsArrayChanged()
1003       Записывает в NumHLODLevels значение HierarchicalLODSetup.Num()
1005     Иначе
1005       Если (PropertyName == GET_MEMBER_NAME_CHECKED(AWorldSettings, OverrideBaseMaterial))
1007         Если (!OverrideBaseMaterial.IsNull())
1009           Если (!UHierarchicalLODSettings::IsValidFlattenMaterial(OverrideBaseMaterial.LoadSynchronous(), true))
1011             Записывает в OverrideBaseMaterial значение GEngine->DefaultHLODFlattenMaterial
1015       Иначе
1015         Если (PropertyName == GET_MEMBER_NAME_CHECKED(FNaniteSettings, bAllowMaskedMaterials))
1018           Объявляет — FGlobalComponentRecreateRenderStateContext Context;
1020           Вызывает OnNaniteSettingsChanged.Broadcast(this)
```

<a id="sym-1364244"></a>

## UHierarchicalLODSetup::PostEditChangeProperty

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 1025 · function

```
void UHierarchicalLODSetup::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1025–1039

```
1027 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UHierarchicalLODSetup, OverrideBaseMaterial))
1029   Если (!OverrideBaseMaterial.IsNull())
1031     Если (!UHierarchicalLODSettings::IsValidFlattenMaterial(OverrideBaseMaterial.LoadSynchronous(), true))
1033       Записывает в OverrideBaseMaterial значение GEngine->DefaultHLODFlattenMaterial
1038 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1364245"></a>

## AWorldSettings::CompactBookmarks

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 1042 · function

```
void AWorldSettings::CompactBookmarks()
```

AST · строки 1042–1053

```
1044 Вызывает Modify()
1045 Вызывает BookmarkArray.RemoveAll([&](const UBookmarkBase* Base) { return Base == nullptr; })
1048 Объявляет — const int32 DefaultMaxNumberOfBookmarks = Cast<AWorldSettings>(GetClass()->GetDefaultObject())->MaxNumberOfBookmarks;
1049 Объявляет — const int32 IntMappedBookmarks = static_cast<int32>(NumMappedBookmarks);
1051 Записывает в MaxNumberOfBookmarks значение FMath::Max(DefaultMaxNumberOfBookmarks, FMath::Max(IntMappedBookmarks, BookmarkArray.Num()))
1052 Вызывает AdjustNumberOfBookmarks()
```

<a id="sym-1364246"></a>

## AWorldSettings::CompactBookmarks::__anonc6b408f10302

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 1045 · function

```
AWorldSettings::CompactBookmarks::__anonc6b408f10302(const UBookmarkBase* Base)
```

Лямбда AST · строки 1045–1045

```
1045 Захват лямбды — [&]
1045 Возвращает Base == nullptr
```

<a id="sym-1364247"></a>

## AWorldSettings::GetOrAddBookmark

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 1055 · function

```
class:UBookmarkBase * AWorldSettings::GetOrAddBookmark(const uint32 BookmarkIndex,const bool bRecreateOnClassMismatch)
```

AST · строки 1055–1071

```
1057 Если (BookmarkArray.IsValidIndex(BookmarkIndex))
1059   Объявляет — TObjectPtr<UBookmarkBase>& Bookmark = BookmarkArray[BookmarkIndex];
1061   Если (Bookmark == nullptr || (bRecreateOnClassMismatch && Bookmark->GetClass() != GetDefaultBookmarkClass()))
1063     Вызывает Modify()
1064     Записывает в Bookmark значение NewObject<UBookmarkBase>(this, GetDefaultBookmarkClass(), NAME_None, RF_Transactional)
1067   Возвращает Bookmark
1070 Возвращает nullptr
```

<a id="sym-1364248"></a>

## AWorldSettings::AddBookmark

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 1073 · function

```
UBookmarkBase * AWorldSettings::AddBookmark(const TSubclassOf<UBookmarkBase> BookmarkClass,const bool bExpandIfNecessarry)
```

AST · строки 1073–1103

```
1075 Объявляет — UBookmarkBase* Result = nullptr;
1077 Объявляет — UClass* NewBookmarkClass = BookmarkClass.Get();
1078 Если (NewBookmarkClass == nullptr)
1080   Записывает в NewBookmarkClass значение GetDefaultBookmarkClass()
1083 Если (NewBookmarkClass)
1085   Объявляет — int32 UseIndex = INDEX_NONE;
1086   Если (!BookmarkArray.Find(nullptr, UseIndex) && bExpandIfNecessarry)
1088     Вызывает Modify()
1089     Вызывает BookmarkArray.AddZeroed()
1090     Записывает в UseIndex значение MaxNumberOfBookmarks
1091     Записывает в MaxNumberOfBookmarks значение BookmarkArray.Num()
1094   Если (BookmarkArray.IsValidIndex(UseIndex))
1096     Вызывает Modify()
1097     Записывает в Result значение NewObject<UBookmarkBase>(this, NewBookmarkClass, NAME_None, RF_Transactional)
1098     Записывает в BookmarkArray[UseIndex] значение Result
1102 Возвращает Result
```

<a id="sym-1364249"></a>

## AWorldSettings::ClearBookmark

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 1105 · function

```
void AWorldSettings::ClearBookmark(const uint32 BookmarkIndex)
```

AST · строки 1105–1116

```
1107 Если (BookmarkArray.IsValidIndex(BookmarkIndex))
1109   Если (TObjectPtr<UBookmarkBase>& Bookmark = BookmarkArray[BookmarkIndex])
1111     Вызывает Modify()
1112     Вызывает Bookmark->OnCleared()
1113     Записывает в Bookmark значение nullptr
```

<a id="sym-1364250"></a>

## AWorldSettings::ClearAllBookmarks

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 1118 · function

```
void AWorldSettings::ClearAllBookmarks()
```

AST · строки 1118–1129

```
1120 Вызывает Modify()
1121 Перебор — for (TObjectPtr<UBookmarkBase>& Bookmark : BookmarkArray)
1123   Если (Bookmark)
1125     Вызывает Bookmark->OnCleared()
1126     Записывает в Bookmark значение nullptr
```

<a id="sym-1364251"></a>

## AWorldSettings::GetDefaultBookmark

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 1133 · function

```
UBookmarkBase * AWorldSettings::GetDefaultBookmark() const
```

AST · строки 1133–1136

```
1135 Возвращает DefaultBookmark
```

<a id="sym-1364252"></a>

## AWorldSettings::SetDefaultBookmark

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 1138 · function

```
void AWorldSettings::SetDefaultBookmark(UBookmarkBase * InDefaultBookmark)
```

Выполняет присваивание DefaultBookmark из InDefaultBookmark. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1138–1141

```
1140 Записывает в DefaultBookmark значение InDefaultBookmark
```

<a id="sym-1364253"></a>

## AWorldSettings::AdjustNumberOfBookmarks

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 1145 · function

```
void AWorldSettings::AdjustNumberOfBookmarks()
```

AST · строки 1145–1163

```
1147 Если (MaxNumberOfBookmarks < 0)
1149   Вызывает UE_LOGF(LogWorldSettings, Warning, "%ls: MaxNumberOfBookmarks cannot be below 0 (Value=%d). Defaulting to 10", *GetPathNameSafe(this), MaxNumberOfBookmarks)
1150   Записывает в MaxNumberOfBookmarks значение NumMappedBookmarks
1153 Если (MaxNumberOfBookmarks < BookmarkArray.Num())
1155   Вызывает UE_LOGF(LogWorldSettings, Warning, "%ls: MaxNumberOfBookmarks set below current number of bookmarks. Clearing %d bookmarks.", *GetPathNameSafe(this), BookmarkArray.Num() - MaxNumberOfBookmarks)
1158 Если (MaxNumberOfBookmarks != BookmarkArray.Num())
1160   Вызывает Modify()
1161   Вызывает BookmarkArray.SetNumZeroed(MaxNumberOfBookmarks)
```

<a id="sym-1364254"></a>

## AWorldSettings::UpdateNumberOfBookmarks

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 1165 · function

```
void AWorldSettings::UpdateNumberOfBookmarks()
```

AST · строки 1165–1178

```
1167 Если (MaxNumberOfBookmarks != BookmarkArray.Num())
1169   Вызывает AdjustNumberOfBookmarks()
1171   Ветка препроцессора — #if WITH_EDITOR
1172     Если (!HasAnyFlags(RF_NeedInitialization))
1174       Вызывает OnNumberOfBoomarksChanged.Broadcast(this)
```

<a id="sym-1364255"></a>

## AWorldSettings::SanitizeBookmarkClasses

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 1180 · function

```
void AWorldSettings::SanitizeBookmarkClasses()
```

AST · строки 1180–1210

```
1182 Если (UClass* ExpectedClass = GetDefaultBookmarkClass().Get())
1184   Объявляет — bool bFoundInvalidBookmarks = false;
1185   Цикл — for (int32 i = 0; i < BookmarkArray.Num(); ++i)
1187     Если (TObjectPtr<UBookmarkBase>& Bookmark = BookmarkArray[i])
1189       Если (Bookmark->GetClass() != ExpectedClass)
1191         Вызывает Modify()
1192         Вызывает Bookmark->OnCleared()
1193         Записывает в Bookmark значение nullptr
1194         Записывает в bFoundInvalidBookmarks значение true
1199   Если (bFoundInvalidBookmarks)
1201     Вызывает UE_LOGF(LogWorldSettings, Warning, "%ls: Bookmarks found with invalid classes", *GetPathNameSafe(this))
1204 Иначе
1206   Вызывает UE_LOGF(LogWorldSettings, Warning, "%ls: Invalid bookmark class, clearing existing bookmarks.", *GetPathNameSafe(this))
1207   Записывает в DefaultBookmarkClass значение UBookMark::StaticClass()
1208   Вызывает SanitizeBookmarkClasses()
```

<a id="sym-1364256"></a>

## AWorldSettings::UpdateBookmarkClass

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 1212 · function

```
void AWorldSettings::UpdateBookmarkClass()
```

AST · строки 1212–1230

```
1214 Если (LastBookmarkClass != DefaultBookmarkClass)
1217   Ветка препроцессора — #if WITH_EDITOR
1218     Если (!HasAnyFlags(RF_NeedInitialization))
1220       Вызывает OnBookmarkClassChanged.Broadcast(this)
1226   Вызывает SanitizeBookmarkClasses()
1228   Записывает в LastBookmarkClass значение DefaultBookmarkClass
```

<a id="sym-1364257"></a>

## AWorldSettings::GetAISystemClassName

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 1232 · function

```
FSoftClassPath AWorldSettings::GetAISystemClassName() const
```

AST · строки 1232–1235

```
1234 Возвращает bEnableAISystem ? FSoftClassPath(AISystemClass.ToString()) : FSoftClassPath()
```

<a id="sym-1364258"></a>

## AWorldSettings::RewindForReplay

Source/Runtime/Engine/Private/WorldSettings.cpp, строка 1237 · function

```
void AWorldSettings::RewindForReplay()
```

AST · строки 1237–1246

```
1239 Вызывает Super::RewindForReplay()
1241 Записывает в PauserPlayerState значение nullptr
1242 Записывает в TimeDilation значение 1.0
1243 Записывает в CinematicTimeDilation значение 1.0
1244 Записывает в bWorldGravitySet значение false
1245 Записывает в bHighPriorityLoading значение false
```

<a id="sym-1364259"></a>

## FWorldSettingCustomVersion::FWorldSettingCustomVersion

Source/Runtime/Engine/Private/WorldSettingsCustomVersion.h, строка 27 · prototype

```
FWorldSettingCustomVersion::FWorldSettingCustomVersion()
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1364260"></a>

## FNavDataGenerator::~FNavDataGenerator

Source/Runtime/Engine/Public/AI/NavDataGenerator.h, строка 13 · prototype

```
FNavDataGenerator::~FNavDataGenerator()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364261"></a>

## FNavDataGenerator::RebuildAll

Source/Runtime/Engine/Public/AI/NavDataGenerator.h, строка 16 · function

```
bool FNavDataGenerator::RebuildAll()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-1364262"></a>

## FNavDataGenerator::EnsureBuildCompletion

Source/Runtime/Engine/Public/AI/NavDataGenerator.h, строка 19 · function

```
void FNavDataGenerator::EnsureBuildCompletion()
```

Границы Ctags · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1364263"></a>

## FNavDataGenerator::CancelBuild

Source/Runtime/Engine/Public/AI/NavDataGenerator.h, строка 22 · function

```
void FNavDataGenerator::CancelBuild()
```

Границы Ctags · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1364264"></a>

## FNavDataGenerator::TickAsyncBuild

Source/Runtime/Engine/Public/AI/NavDataGenerator.h, строка 28 · function

```
void FNavDataGenerator::TickAsyncBuild(float DeltaSeconds)
```

Границы Ctags · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1364265"></a>

## FNavDataGenerator::OnNavigationBoundsChanged

Source/Runtime/Engine/Public/AI/NavDataGenerator.h, строка 31 · function

```
void FNavDataGenerator::OnNavigationBoundsChanged()
```

Границы Ctags · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1364266"></a>

## FNavDataGenerator::RebuildDirtyAreas

Source/Runtime/Engine/Public/AI/NavDataGenerator.h, строка 34 · function

```
void FNavDataGenerator::RebuildDirtyAreas(const TArray<FNavigationDirtyArea> & DirtyAreas)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1364267"></a>

## FNavDataGenerator::IsBuildInProgressCheckDirty

Source/Runtime/Engine/Public/AI/NavDataGenerator.h, строка 37 · function

```
bool FNavDataGenerator::IsBuildInProgressCheckDirty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-1364268"></a>

## FNavDataGenerator::GetTimeSliceData

Source/Runtime/Engine/Public/AI/NavDataGenerator.h, строка 39 · function

```
bool FNavDataGenerator::GetTimeSliceData(int32 & OutNumRemainingBuildTasks,double & OutCurrentBuildTaskDuration) const
```

AST · строки 39–39

```
39 Записывает в OutNumRemainingBuildTasks значение 0
39 Записывает в OutCurrentBuildTaskDuration значение 0.
39 Возвращает false
```

<a id="sym-1364269"></a>

## FNavDataGenerator::GetNumRemaningBuildTasks

Source/Runtime/Engine/Public/AI/NavDataGenerator.h, строка 43 · function

```
int32 FNavDataGenerator::GetNumRemaningBuildTasks() const
```

AST · строки 43–43

```
43 Возвращает 0
```

<a id="sym-1364270"></a>

## FNavDataGenerator::GetNumRunningBuildTasks

Source/Runtime/Engine/Public/AI/NavDataGenerator.h, строка 47 · function

```
int32 FNavDataGenerator::GetNumRunningBuildTasks() const
```

AST · строки 47–47

```
47 Возвращает 0
```

<a id="sym-1364271"></a>

## FNavDataGenerator::LogMemUsed

Source/Runtime/Engine/Public/AI/NavDataGenerator.h, строка 52 · function

```
uint32 FNavDataGenerator::LogMemUsed() const
```

AST · строки 52–52

```
52 Возвращает 0
```

<a id="sym-1364272"></a>

## FNavDataGenerator::ExportNavigationData

Source/Runtime/Engine/Public/AI/NavDataGenerator.h, строка 55 · function

```
void FNavDataGenerator::ExportNavigationData(const FString & FileName) const
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1364273"></a>

## FNavDataGenerator::GrabDebugSnapshot

Source/Runtime/Engine/Public/AI/NavDataGenerator.h, строка 56 · function

```
void FNavDataGenerator::GrabDebugSnapshot(struct FVisualLogEntry * Snapshot,const FBox & BoundingBox,const FName & CategoryName,ELogVerbosity::Type Verbosity) const
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1364274"></a>

## INavigationQueryFilterInterface::~INavigationQueryFilterInterface

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 12 · prototype

```
INavigationQueryFilterInterface::~INavigationQueryFilterInterface()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364275"></a>

## INavigationQueryFilterInterface::Reset

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 14 · prototype

```
void INavigationQueryFilterInterface::Reset()
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364276"></a>

## INavigationQueryFilterInterface::SetAreaCost

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 16 · prototype

```
void INavigationQueryFilterInterface::SetAreaCost(uint8 AreaType,float Cost)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364277"></a>

## INavigationQueryFilterInterface::SetFixedAreaEnteringCost

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 17 · prototype

```
void INavigationQueryFilterInterface::SetFixedAreaEnteringCost(uint8 AreaType,float Cost)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364278"></a>

## INavigationQueryFilterInterface::SetExcludedArea

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 18 · prototype

```
void INavigationQueryFilterInterface::SetExcludedArea(uint8 AreaType)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364279"></a>

## INavigationQueryFilterInterface::SetAllAreaCosts

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 19 · prototype

```
void INavigationQueryFilterInterface::SetAllAreaCosts(const float * CostArray,const int32 Count)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364280"></a>

## INavigationQueryFilterInterface::GetAllAreaCosts

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 20 · prototype

```
void INavigationQueryFilterInterface::GetAllAreaCosts(float * CostArray,float * FixedCostArray,const int32 Count) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364281"></a>

## INavigationQueryFilterInterface::SetBacktrackingEnabled

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 21 · prototype

```
void INavigationQueryFilterInterface::SetBacktrackingEnabled(const bool bBacktracking)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364282"></a>

## INavigationQueryFilterInterface::IsBacktrackingEnabled

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 22 · prototype

```
bool INavigationQueryFilterInterface::IsBacktrackingEnabled() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364283"></a>

## INavigationQueryFilterInterface::GetHeuristicScale

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 23 · prototype

```
float INavigationQueryFilterInterface::GetHeuristicScale() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364284"></a>

## INavigationQueryFilterInterface::IsEqual

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 24 · prototype

```
bool INavigationQueryFilterInterface::IsEqual(const INavigationQueryFilterInterface * Other) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364285"></a>

## INavigationQueryFilterInterface::SetIncludeFlags

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 25 · prototype

```
void INavigationQueryFilterInterface::SetIncludeFlags(uint16 Flags)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364286"></a>

## INavigationQueryFilterInterface::GetIncludeFlags

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 26 · prototype

```
uint16 INavigationQueryFilterInterface::GetIncludeFlags() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364287"></a>

## INavigationQueryFilterInterface::SetExcludeFlags

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 27 · prototype

```
void INavigationQueryFilterInterface::SetExcludeFlags(uint16 Flags)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364288"></a>

## INavigationQueryFilterInterface::GetExcludeFlags

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 28 · prototype

```
uint16 INavigationQueryFilterInterface::GetExcludeFlags() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364289"></a>

## INavigationQueryFilterInterface::GetAdjustedEndLocation

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 29 · function

```
FVector INavigationQueryFilterInterface::GetAdjustedEndLocation(const FVector & EndLocation) const
```

AST · строки 29–29

```
29 Возвращает EndLocation
```

<a id="sym-1364290"></a>

## INavigationQueryFilterInterface::CreateCopy

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 31 · prototype

```
INavigationQueryFilterInterface * INavigationQueryFilterInterface::CreateCopy() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364291"></a>

## FNavigationQueryFilter::FNavigationQueryFilter

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 40 · function

```
FNavigationQueryFilter::FNavigationQueryFilter()
```

AST · строки 40–40

```
40 Инициализирует — : QueryFilterImpl(NULL), MaxSearchNodes(DefaultMaxSearchNodes)
40 Пустое тело функции.
```

<a id="sym-1364292"></a>

## FNavigationQueryFilter::FNavigationQueryFilter

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 42 · prototype

```
FNavigationQueryFilter::FNavigationQueryFilter(const FNavigationQueryFilter & Source)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311518)

<a id="sym-1364293"></a>

## FNavigationQueryFilter::FNavigationQueryFilter

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 43 · prototype

```
FNavigationQueryFilter::FNavigationQueryFilter(const FNavigationQueryFilter * Source)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311519)

<a id="sym-1364294"></a>

## FNavigationQueryFilter::FNavigationQueryFilter

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 44 · prototype

```
FNavigationQueryFilter::FNavigationQueryFilter(const FSharedNavQueryFilter Source)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311520)

<a id="sym-1364295"></a>

## FNavigationQueryFilter::operator =

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 45 · prototype

```
FNavigationQueryFilter & FNavigationQueryFilter::operator =(const FNavigationQueryFilter & Source)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311521)

<a id="sym-1364296"></a>

## FNavigationQueryFilter::SetAreaCost

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 49 · prototype

```
void FNavigationQueryFilter::SetAreaCost(uint8 AreaType,float Cost)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311524)

Комментарий исходника

```
set travel cost for area
```

<a id="sym-1364297"></a>

## FNavigationQueryFilter::SetFixedAreaEnteringCost

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 52 · prototype

```
void FNavigationQueryFilter::SetFixedAreaEnteringCost(uint8 AreaType,float Cost)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311525)

Комментарий исходника

```
set entering cost for area
```

<a id="sym-1364298"></a>

## FNavigationQueryFilter::SetExcludedArea

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 55 · prototype

```
void FNavigationQueryFilter::SetExcludedArea(uint8 AreaType)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311526)

Комментарий исходника

```
mark area as excluded from path finding
```

<a id="sym-1364299"></a>

## FNavigationQueryFilter::SetAllAreaCosts

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 58 · prototype

```
void FNavigationQueryFilter::SetAllAreaCosts(const TArray<float> & CostArray)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311527)

Комментарий исходника

```
set travel cost for all areas
```

<a id="sym-1364300"></a>

## FNavigationQueryFilter::SetAllAreaCosts

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 59 · prototype

```
void FNavigationQueryFilter::SetAllAreaCosts(const float * CostArray,const int32 Count)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311528)

<a id="sym-1364301"></a>

## FNavigationQueryFilter::GetAllAreaCosts

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 62 · prototype

```
void FNavigationQueryFilter::GetAllAreaCosts(float * CostArray,float * FixedCostArray,const int32 Count) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311529)

Комментарий исходника

```
get travel & entering costs for all areas
```

<a id="sym-1364302"></a>

## FNavigationQueryFilter::SetIncludeFlags

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 65 · prototype

```
void FNavigationQueryFilter::SetIncludeFlags(uint16 Flags)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311530)

Комментарий исходника

```
set required flags of navigation nodes
```

<a id="sym-1364303"></a>

## FNavigationQueryFilter::GetIncludeFlags

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 68 · prototype

```
uint16 FNavigationQueryFilter::GetIncludeFlags() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311531)

Комментарий исходника

```
get required flags of navigation nodes
```

<a id="sym-1364304"></a>

## FNavigationQueryFilter::SetExcludeFlags

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 71 · prototype

```
void FNavigationQueryFilter::SetExcludeFlags(uint16 Flags)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311532)

Комментарий исходника

```
set forbidden flags of navigation nodes
```

<a id="sym-1364305"></a>

## FNavigationQueryFilter::GetExcludeFlags

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 74 · prototype

```
uint16 FNavigationQueryFilter::GetExcludeFlags() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311533)

Комментарий исходника

```
get forbidden flags of navigation nodes
```

<a id="sym-1364306"></a>

## FNavigationQueryFilter::SetMaxSearchNodes

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 77 · function

```
void FNavigationQueryFilter::SetMaxSearchNodes(const uint32 MaxNodes)
```

Выполняет присваивание MaxSearchNodes из MaxNodes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в MaxSearchNodes значение MaxNodes
```

<a id="sym-1364307"></a>

## FNavigationQueryFilter::GetMaxSearchNodes

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 80 · function

```
uint32 FNavigationQueryFilter::GetMaxSearchNodes() const
```

AST · строки 80–80

```
80 Возвращает MaxSearchNodes
```

<a id="sym-1364308"></a>

## FNavigationQueryFilter::GetHeuristicScale

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 83 · function

```
float FNavigationQueryFilter::GetHeuristicScale() const
```

Возвращает результат QueryFilterImpl->GetHeuristicScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает QueryFilterImpl->GetHeuristicScale()
```

<a id="sym-1364309"></a>

## FNavigationQueryFilter::SetBacktrackingEnabled

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 87 · function

```
void FNavigationQueryFilter::SetBacktrackingEnabled(const bool bBacktracking)
```

Передаёт управление QueryFilterImpl->SetBacktrackingEnabled с аргументами bBacktracking. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает QueryFilterImpl->SetBacktrackingEnabled(bBacktracking)
```

<a id="sym-1364310"></a>

## FNavigationQueryFilter::IsBacktrackingEnabled

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 90 · function

```
bool FNavigationQueryFilter::IsBacktrackingEnabled() const
```

Возвращает результат QueryFilterImpl->IsBacktrackingEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает QueryFilterImpl->IsBacktrackingEnabled()
```

<a id="sym-1364311"></a>

## FNavigationQueryFilter::GetAdjustedEndLocation

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 93 · function

```
FVector FNavigationQueryFilter::GetAdjustedEndLocation(const FVector & EndPoint) const
```

Возвращает результат QueryFilterImpl->GetAdjustedEndLocation с аргументами EndPoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает QueryFilterImpl->GetAdjustedEndLocation(EndPoint)
```

<a id="sym-1364312"></a>

## FNavigationQueryFilter::SetFilterType

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 96 · function

```
void FNavigationQueryFilter::SetFilterType()
```

AST · строки 96–99

```
98 Записывает в QueryFilterImpl значение MakeShareable(new FilterType())
```

<a id="sym-1364313"></a>

## FNavigationQueryFilter::SetFilterImplementation

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 101 · function

```
void FNavigationQueryFilter::SetFilterImplementation(const INavigationQueryFilterInterface * InQueryFilterImpl)
```

AST · строки 101–104

```
103 Записывает в QueryFilterImpl значение MakeShareable(InQueryFilterImpl->CreateCopy())
```

<a id="sym-1364314"></a>

## FNavigationQueryFilter::GetImplementation

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 106 · function

```
const INavigationQueryFilterInterface * FNavigationQueryFilter::GetImplementation() const
```

Возвращает результат QueryFilterImpl.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает QueryFilterImpl.Get()
```

<a id="sym-1364315"></a>

## FNavigationQueryFilter::GetImplementation

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 107 · function

```
INavigationQueryFilterInterface * FNavigationQueryFilter::GetImplementation()
```

Возвращает результат QueryFilterImpl.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает QueryFilterImpl.Get()
```

<a id="sym-1364316"></a>

## FNavigationQueryFilter::Reset

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 108 · function

```
void FNavigationQueryFilter::Reset()
```

AST · строки 108–108

```
108 Вызывает GetImplementation()->Reset()
```

<a id="sym-1364317"></a>

## FNavigationQueryFilter::GetCopy

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 110 · prototype

```
FSharedNavQueryFilter FNavigationQueryFilter::GetCopy() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311523)

<a id="sym-1364318"></a>

## FNavigationQueryFilter::operator ==

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 112 · function

```
bool FNavigationQueryFilter::operator ==(const FNavigationQueryFilter & Other) const
```

AST · строки 112–117

```
114 Объявляет — const INavigationQueryFilterInterface* Impl0 = GetImplementation();
115 Объявляет — const INavigationQueryFilterInterface* Impl1 = Other.GetImplementation();
116 Возвращает Impl0 && Impl1 && Impl0->IsEqual(Impl1)
```

<a id="sym-1364319"></a>

## FNavigationQueryFilter::Assign

Source/Runtime/Engine/Public/AI/Navigation/NavQueryFilter.h, строка 122 · prototype

```
void FNavigationQueryFilter::Assign(const FNavigationQueryFilter & Source)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311522)

<a id="sym-1364320"></a>

## FNavigationModifier::FNavigationModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 19 · function

```
FNavigationModifier::FNavigationModifier()
```

AST · строки 19–19

```
19 Инициализирует — : bHasMetaAreas(false)
19 Пустое тело функции.
```

<a id="sym-1364321"></a>

## FNavigationModifier::HasMetaAreas

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 20 · function

```
bool FNavigationModifier::HasMetaAreas() const
```

AST · строки 20–20

```
20 Возвращает !!bHasMetaAreas
```

<a id="sym-1364322"></a>

## LexToString

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 39 · prototype

```
FString LexToString(ENavigationShapeType::Type Type)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311452)

<a id="sym-1364323"></a>

## LexToString

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 61 · prototype

```
FString LexToString(ENavigationAreaMode::Type Type)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311453)

<a id="sym-1364324"></a>

## FAreaNavModifier::FAreaNavModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 103 · prototype

```
FAreaNavModifier::FAreaNavModifier()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311454)

<a id="sym-1364325"></a>

## FAreaNavModifier::FAreaNavModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 104 · prototype

```
FAreaNavModifier::FAreaNavModifier(float Radius,float Height,const FTransform & LocalToWorld,const TSubclassOf<UNavAreaBase> AreaClass)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311455)

<a id="sym-1364326"></a>

## FAreaNavModifier::FAreaNavModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 105 · prototype

```
FAreaNavModifier::FAreaNavModifier(const FVector & Extent,const FTransform & LocalToWorld,const TSubclassOf<UNavAreaBase> AreaClass)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311456)

<a id="sym-1364327"></a>

## FAreaNavModifier::FAreaNavModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 106 · prototype

```
FAreaNavModifier::FAreaNavModifier(const FBox & Box,const FTransform & LocalToWorld,const TSubclassOf<UNavAreaBase> AreaClass)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311457)

<a id="sym-1364328"></a>

## FAreaNavModifier::FAreaNavModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 107 · prototype

```
FAreaNavModifier::FAreaNavModifier(const TArray<FVector> & Points,ENavigationCoordSystem::Type CoordType,const FTransform & LocalToWorld,const TSubclassOf<UNavAreaBase> AreaClass)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311458)

<a id="sym-1364329"></a>

## FAreaNavModifier::FAreaNavModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 108 · prototype

```
FAreaNavModifier::FAreaNavModifier(const TConstArrayView<FVector> Points,ENavigationCoordSystem::Type CoordType,const FTransform & LocalToWorld,const TSubclassOf<UNavAreaBase> AreaClass)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311459)

<a id="sym-1364330"></a>

## FAreaNavModifier::FAreaNavModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 109 · prototype

```
FAreaNavModifier::FAreaNavModifier(const TArray<FVector> & Points,const int32 FirstIndex,const int32 LastIndex,ENavigationCoordSystem::Type CoordType,const FTransform & LocalToWorld,const TSubclassOf<UNavAreaBase> AreaClass)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311460)

<a id="sym-1364331"></a>

## FAreaNavModifier::FAreaNavModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 110 · prototype

```
FAreaNavModifier::FAreaNavModifier(const TNavStatArray<FVector> & Points,const int32 FirstIndex,const int32 LastIndex,ENavigationCoordSystem::Type CoordType,const FTransform & LocalToWorld,const TSubclassOf<UNavAreaBase> AreaClass)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311461)

<a id="sym-1364332"></a>

## FAreaNavModifier::FAreaNavModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 112 · prototype

```
FAreaNavModifier::FAreaNavModifier(const UBrushComponent * BrushComponent,const TSubclassOf<UNavAreaBase> AreaClass)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311464)

<a id="sym-1364333"></a>

## FAreaNavModifier::InitializePerInstanceConvex

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 114 · prototype

```
void FAreaNavModifier::InitializePerInstanceConvex(const TNavStatArray<FVector> & Points,const int32 FirstIndex,const int32 LastIndex,const TSubclassOf<UNavAreaBase> AreaClass)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311463)

<a id="sym-1364334"></a>

## FAreaNavModifier::InitializeConvex

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 115 · prototype

```
void FAreaNavModifier::InitializeConvex(const TNavStatArray<FVector> & Points,const int32 FirstIndex,const int32 LastIndex,const FTransform & LocalToWorld,const TSubclassOf<UNavAreaBase> AreaClass)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311462)

<a id="sym-1364335"></a>

## FAreaNavModifier::GetBounds

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 117 · function

```
const FBox & FAreaNavModifier::GetBounds() const
```

Границы Ctags · строки 117–117

```
117 Возвращает Bounds
```

<a id="sym-1364336"></a>

## FAreaNavModifier::GetShapeType

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 118 · function

```
ENavigationShapeType::Type FAreaNavModifier::GetShapeType() const
```

AST · строки 118–118

```
118 Возвращает ShapeType
```

<a id="sym-1364337"></a>

## FAreaNavModifier::GetApplyMode

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 119 · function

```
ENavigationAreaMode::Type FAreaNavModifier::GetApplyMode() const
```

AST · строки 119–119

```
119 Возвращает ApplyMode
```

<a id="sym-1364338"></a>

## FAreaNavModifier::IsLowAreaModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 120 · function

```
bool FAreaNavModifier::IsLowAreaModifier() const
```

AST · строки 120–120

```
120 Возвращает bIsLowAreaModifier
```

<a id="sym-1364339"></a>

## FAreaNavModifier::ShouldExpandTopByCellHeight

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 121 · function

```
bool FAreaNavModifier::ShouldExpandTopByCellHeight() const
```

AST · строки 121–121

```
121 Возвращает bExpandTopByCellHeight
```

<a id="sym-1364340"></a>

## FAreaNavModifier::ShouldIncludeAgentHeight

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 122 · function

```
bool FAreaNavModifier::ShouldIncludeAgentHeight() const
```

AST · строки 122–122

```
122 Возвращает bIncludeAgentHeight
```

<a id="sym-1364341"></a>

## FAreaNavModifier::SetExpandTopByCellHeight

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 123 · function

```
void FAreaNavModifier::SetExpandTopByCellHeight(bool bExpand)
```

Выполняет присваивание bExpandTopByCellHeight из bExpand. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–123

```
123 Записывает в bExpandTopByCellHeight значение bExpand
```

<a id="sym-1364342"></a>

## FAreaNavModifier::SetIncludeAgentHeight

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 124 · function

```
FAreaNavModifier & FAreaNavModifier::SetIncludeAgentHeight(bool bInclude)
```

Границы Ctags · строки 124–124

```
124 Записывает в bIncludeAgentHeight значение bInclude
124 Возвращает *this
```

<a id="sym-1364343"></a>

## FAreaNavModifier::GetAreaClass

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 125 · function

```
const TSubclassOf<UNavAreaBase> FAreaNavModifier::GetAreaClass() const
```

AST · строки 125–125

```
125 Возвращает TSubclassOf<UNavAreaBase>(AreaClassOb.Get())
```

<a id="sym-1364344"></a>

## FAreaNavModifier::GetAreaClassToReplace

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 126 · function

```
const TSubclassOf<UNavAreaBase> FAreaNavModifier::GetAreaClassToReplace() const
```

AST · строки 126–126

```
126 Возвращает TSubclassOf<UNavAreaBase>(ReplaceAreaClassOb.Get())
```

<a id="sym-1364345"></a>

## FAreaNavModifier::SetAreaClass

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 129 · prototype

```
void FAreaNavModifier::SetAreaClass(const TSubclassOf<UNavAreaBase> AreaClass)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311471)

Комментарий исходника

```
navigation area applied by this modifier
```

<a id="sym-1364346"></a>

## FAreaNavModifier::SetApplyMode

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 132 · prototype

```
void FAreaNavModifier::SetApplyMode(ENavigationAreaMode::Type InApplyMode)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311473)

Комментарий исходника

```
operation mode, ReplaceInLowPass will always automatically use UNavArea_LowHeight as ReplaceAreaClass!
```

<a id="sym-1364347"></a>

## FAreaNavModifier::SetAreaClassToReplace

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 135 · prototype

```
void FAreaNavModifier::SetAreaClassToReplace(const TSubclassOf<UNavAreaBase> AreaClass)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311472)

Комментарий исходника

```
additional class for used by some ApplyModes, setting it will automatically change ApplyMode to keep backwards compatibility!
```

<a id="sym-1364348"></a>

## FAreaNavModifier::GetCylinder

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 137 · prototype

```
void FAreaNavModifier::GetCylinder(FCylinderNavAreaData & Data) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311465)

<a id="sym-1364349"></a>

## FAreaNavModifier::GetBox

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 138 · prototype

```
void FAreaNavModifier::GetBox(FBoxNavAreaData & Data) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311466)

<a id="sym-1364350"></a>

## FAreaNavModifier::GetConvex

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 139 · prototype

```
void FAreaNavModifier::GetConvex(FConvexNavAreaData & Data) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311467)

<a id="sym-1364351"></a>

## FAreaNavModifier::GetPerInstanceConvex

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 140 · prototype

```
void FAreaNavModifier::GetPerInstanceConvex(const FTransform & InLocalToWorld,FConvexNavAreaData & OutData) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311468)

<a id="sym-1364352"></a>

## FAreaNavModifier::Init

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 161 · prototype

```
void FAreaNavModifier::Init(const TSubclassOf<UNavAreaBase> InAreaClass)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311469)

<a id="sym-1364353"></a>

## FAreaNavModifier::SetConvex

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 163 · prototype

```
void FAreaNavModifier::SetConvex(const FVector * InPoints,const int32 FirstIndex,const int32 LastIndex,ENavigationCoordSystem::Type CoordType,const FTransform & LocalToWorld)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311479)

Комментарий исходника

```
@param CoordType specifies which coord system the input data is in
```

<a id="sym-1364354"></a>

## FAreaNavModifier::SetPerInstanceConvex

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 164 · prototype

```
void FAreaNavModifier::SetPerInstanceConvex(const FVector * InPoints,const int32 InFirstIndex,const int32 InLastIndex)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311477)

<a id="sym-1364355"></a>

## FAreaNavModifier::SetBox

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 165 · prototype

```
void FAreaNavModifier::SetBox(const FBox & Box,const FTransform & LocalToWorld)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311475)

<a id="sym-1364356"></a>

## FAreaNavModifier::FillConvexNavAreaData

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 167 · prototype

```
void FAreaNavModifier::FillConvexNavAreaData(const FVector * InPoints,const int32 InNumPoints,const FTransform & InLocalToWorld,FConvexNavAreaData & OutConvexData,FBox & OutBounds)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311476)

<a id="sym-1364357"></a>

## FSimpleLinkNavModifier::FSimpleLinkNavModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 186 · function

```
FSimpleLinkNavModifier::FSimpleLinkNavModifier()
```

AST · строки 186–191

```
187 Инициализирует — : bHasFallDownLinks(false) , bHasMetaAreasPoint(false) , bHasMetaAreasSegment(false)
190 Пустое тело функции.
```

<a id="sym-1364358"></a>

## FSimpleLinkNavModifier::FSimpleLinkNavModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 193 · function

```
FSimpleLinkNavModifier::FSimpleLinkNavModifier(const FNavigationLink & InLink,const FTransform & InLocalToWorld)
```

AST · строки 193–201

```
194 Инициализирует — : LocalToWorld(InLocalToWorld) , bHasFallDownLinks(false) , bHasMetaAreasPoint(false) , bHasMetaAreasSegment(false)
199 Записывает в NavLinkId значение InLink.NavLinkId
200 Вызывает AddLink(InLink)
```

<a id="sym-1364359"></a>

## FSimpleLinkNavModifier::FSimpleLinkNavModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 203 · function

```
FSimpleLinkNavModifier::FSimpleLinkNavModifier(const TArray<FNavigationLink> & InLinks,const FTransform & InLocalToWorld)
```

AST · строки 203–214

```
204 Инициализирует — : LocalToWorld(InLocalToWorld) , bHasFallDownLinks(false) , bHasMetaAreasPoint(false) , bHasMetaAreasSegment(false)
209 Если (InLinks.Num() > 0)
211   Записывает в NavLinkId значение InLinks[0].NavLinkId
212   Вызывает SetLinks(InLinks)
```

<a id="sym-1364360"></a>

## FSimpleLinkNavModifier::FSimpleLinkNavModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 216 · function

```
FSimpleLinkNavModifier::FSimpleLinkNavModifier(const FNavigationSegmentLink & InLink,const FTransform & InLocalToWorld)
```

AST · строки 216–224

```
217 Инициализирует — : LocalToWorld(InLocalToWorld) , bHasFallDownLinks(false) , bHasMetaAreasPoint(false) , bHasMetaAreasSegment(false)
222 Записывает в NavLinkId значение InLink.NavLinkId
223 Вызывает AddSegmentLink(InLink)
```

<a id="sym-1364361"></a>

## FSimpleLinkNavModifier::FSimpleLinkNavModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 226 · function

```
FSimpleLinkNavModifier::FSimpleLinkNavModifier(const TArray<FNavigationSegmentLink> & InSegmentLinks,const FTransform & InLocalToWorld)
```

AST · строки 226–237

```
227 Инициализирует — : LocalToWorld(InLocalToWorld) , bHasFallDownLinks(false) , bHasMetaAreasPoint(false) , bHasMetaAreasSegment(false)
232 Если (InSegmentLinks.Num() > 0)
234   Записывает в NavLinkId значение InSegmentLinks[0].NavLinkId
235   Вызывает SetSegmentLinks(InSegmentLinks)
```

<a id="sym-1364362"></a>

## FSimpleLinkNavModifier::FSimpleLinkNavModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 240 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSimpleLinkNavModifier::FSimpleLinkNavModifier(const FSimpleLinkNavModifier &)
```

Явное объявление · строки 240–240

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364363"></a>

## FSimpleLinkNavModifier::FSimpleLinkNavModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 241 · prototype

```
FSimpleLinkNavModifier::FSimpleLinkNavModifier(FSimpleLinkNavModifier && Other)
```

Явное объявление · строки 241–241

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364364"></a>

## FSimpleLinkNavModifier::operator =

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 242 · prototype

```
FSimpleLinkNavModifier & FSimpleLinkNavModifier::operator =(const FSimpleLinkNavModifier & Other)
```

Явное объявление · строки 242–242

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1364365"></a>

## FSimpleLinkNavModifier::operator =

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 243 · prototype

```
FSimpleLinkNavModifier & FSimpleLinkNavModifier::operator =(FSimpleLinkNavModifier && Other)
```

Явное объявление · строки 243–243

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1364366"></a>

## FSimpleLinkNavModifier::HasFallDownLinks

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 246 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FSimpleLinkNavModifier::HasFallDownLinks() const
```

AST · строки 246–246

```
246 Возвращает !!bHasFallDownLinks
```

<a id="sym-1364367"></a>

## FSimpleLinkNavModifier::SetLinks

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 247 · prototype

```
void FSimpleLinkNavModifier::SetLinks(const TArray<FNavigationLink> & InLinks)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311481)

<a id="sym-1364368"></a>

## FSimpleLinkNavModifier::SetSegmentLinks

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 248 · prototype

```
void FSimpleLinkNavModifier::SetSegmentLinks(const TArray<FNavigationSegmentLink> & InLinks)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311482)

<a id="sym-1364369"></a>

## FSimpleLinkNavModifier::AppendLinks

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 249 · prototype

```
void FSimpleLinkNavModifier::AppendLinks(const TArray<FNavigationLink> & InLinks)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311483)

<a id="sym-1364370"></a>

## FSimpleLinkNavModifier::AppendSegmentLinks

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 250 · prototype

```
void FSimpleLinkNavModifier::AppendSegmentLinks(const TArray<FNavigationSegmentLink> & InLinks)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311484)

<a id="sym-1364371"></a>

## FSimpleLinkNavModifier::AddLink

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 251 · prototype

```
void FSimpleLinkNavModifier::AddLink(const FNavigationLink & InLink)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311485)

<a id="sym-1364372"></a>

## FSimpleLinkNavModifier::AddSegmentLink

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 252 · prototype

```
void FSimpleLinkNavModifier::AddSegmentLink(const FNavigationSegmentLink & InLink)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311486)

<a id="sym-1364373"></a>

## FSimpleLinkNavModifier::UpdateFlags

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 253 · prototype

```
void FSimpleLinkNavModifier::UpdateFlags()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311487)

<a id="sym-1364374"></a>

## FCustomLinkNavModifier::Set

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 266 · prototype

```
void FCustomLinkNavModifier::Set(TSubclassOf<UNavLinkDefinition> LinkDefinitionClass,const FTransform & InLocalToWorld)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311480)

<a id="sym-1364375"></a>

## FCustomLinkNavModifier::GetNavLinkClass

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 267 · function

```
const TSubclassOf<UNavLinkDefinition> FCustomLinkNavModifier::GetNavLinkClass() const
```

AST · строки 267–267

```
267 Возвращает TSubclassOf<UNavLinkDefinition>(LinkDefinitionClassOb.Get())
```

<a id="sym-1364376"></a>

## FCompositeNavModifier::FCompositeNavModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 277 · function

```
FCompositeNavModifier::FCompositeNavModifier()
```

AST · строки 277–286

```
278 Инициализирует — : bHasPotentialLinks(false) , bAdjustHeight(false) , bHasLowAreaModifiers(false) , bIsPerInstanceModifier(false) , bFillCollisionUnderneathForNavmesh(false) , bMaskFillCollisionUnderneathForNavmesh(false) , bRasterizeAsFilledConvexVolume(false) , NavMeshResolution(ENavigationDataResolution::Invalid)
286 Пустое тело функции.
```

<a id="sym-1364377"></a>

## FCompositeNavModifier::Shrink

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 288 · prototype

```
void FCompositeNavModifier::Shrink()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311488)

<a id="sym-1364378"></a>

## FCompositeNavModifier::Reset

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 289 · prototype

```
void FCompositeNavModifier::Reset()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311489)

<a id="sym-1364379"></a>

## FCompositeNavModifier::Empty

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 290 · prototype

```
void FCompositeNavModifier::Empty()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311490)

<a id="sym-1364380"></a>

## FCompositeNavModifier::IsEmpty

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 292 · function

```
bool FCompositeNavModifier::IsEmpty() const
```

AST · строки 292–299

```
294 Возвращает (Areas.Num() == 0) && (SimpleLinks.Num() == 0) && (CustomLinks.Num() == 0) && !bFillCollisionUnderneathForNavmesh && !bMaskFillCollisionUnderneathForNavmesh && !bRasterizeAsFilledConvexVolume && NavMeshResolution == ENavigationDataResolution::Invalid
```

<a id="sym-1364381"></a>

## FCompositeNavModifier::IsDynamic

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 301 · function

```
bool FCompositeNavModifier::IsDynamic() const
```

AST · строки 301–305

```
304 Возвращает !Areas.IsEmpty() || !SimpleLinks.IsEmpty() || !CustomLinks.IsEmpty()
```

<a id="sym-1364382"></a>

## FCompositeNavModifier::Add

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 307 · function

```
void FCompositeNavModifier::Add(const FAreaNavModifier & Area)
```

AST · строки 307–313

```
309 Вызывает Areas.Add(Area)
310 Обновляет bHasMetaAreas операцией |= с Area.HasMetaAreas()
311 Обновляет bAdjustHeight операцией |= с Area.ShouldIncludeAgentHeight()
312 Обновляет bHasLowAreaModifiers операцией |= с Area.IsLowAreaModifier()
```

<a id="sym-1364383"></a>

## FCompositeNavModifier::Add

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 315 · function

```
void FCompositeNavModifier::Add(const FSimpleLinkNavModifier & Link)
```

AST · строки 315–319

```
317 Вызывает SimpleLinks.Add(Link)
318 Обновляет bHasMetaAreas операцией |= с Link.HasMetaAreas()
```

<a id="sym-1364384"></a>

## FCompositeNavModifier::Add

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 321 · function

```
void FCompositeNavModifier::Add(const FCustomLinkNavModifier & Link)
```

AST · строки 321–325

```
323 Вызывает CustomLinks.Add(Link)
324 Обновляет bHasMetaAreas операцией |= с Link.HasMetaAreas()
```

<a id="sym-1364385"></a>

## FCompositeNavModifier::Add

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 327 · function

```
void FCompositeNavModifier::Add(const FCompositeNavModifier & Modifiers)
```

AST · строки 327–342

```
329 Вызывает Areas.Append(Modifiers.Areas)
330 Вызывает SimpleLinks.Append(Modifiers.SimpleLinks)
331 Вызывает CustomLinks.Append(Modifiers.CustomLinks)
332 Обновляет bHasMetaAreas операцией |= с Modifiers.bHasMetaAreas
333 Обновляет bAdjustHeight операцией |= с Modifiers.HasAgentHeightAdjust()
334 Обновляет bHasLowAreaModifiers операцией |= с Modifiers.HasLowAreaModifiers()
335 Обновляет bFillCollisionUnderneathForNavmesh операцией |= с Modifiers.GetFillCollisionUnderneathForNavmesh()
336 Обновляет bMaskFillCollisionUnderneathForNavmesh операцией |= с Modifiers.GetMaskFillCollisionUnderneathForNavmesh()
337 Обновляет bRasterizeAsFilledConvexVolume операцией |= с Modifiers.GetRasterizeAsFilledConvexVolume()
338 Если (Modifiers.GetNavMeshResolution() != ENavigationDataResolution::Invalid)
340   Записывает в NavMeshResolution значение FMath::Max(NavMeshResolution, Modifiers.GetNavMeshResolution())
```

<a id="sym-1364386"></a>

## FCompositeNavModifier::CreateAreaModifiers

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 344 · prototype

```
void FCompositeNavModifier::CreateAreaModifiers(const UPrimitiveComponent * PrimComp,const TSubclassOf<UNavAreaBase> AreaClass,const TSubclassOf<UNavAreaBase> AreaClassToReplace={})
```

[Разбор связанной реализации](symbols-1312.md#sym-1311494)

<a id="sym-1364387"></a>

## FCompositeNavModifier::CreateAreaModifiers

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 345 · prototype

```
void FCompositeNavModifier::CreateAreaModifiers(const FCollisionShape & CollisionShape,const FTransform & LocalToWorld,const TSubclassOf<UNavAreaBase> AreaClass,const bool bIncludeAgentHeight=false)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311495)

<a id="sym-1364388"></a>

## FCompositeNavModifier::GetAreas

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 347 · function

```
const TArray<FAreaNavModifier> & FCompositeNavModifier::GetAreas() const
```

Границы Ctags · строки 347–347

```
347 Возвращает Areas
```

<a id="sym-1364389"></a>

## FCompositeNavModifier::GetSimpleLinks

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 348 · function

```
const TArray<FSimpleLinkNavModifier> & FCompositeNavModifier::GetSimpleLinks() const
```

Границы Ctags · строки 348–348

```
348 Возвращает SimpleLinks
```

<a id="sym-1364390"></a>

## FCompositeNavModifier::GetCustomLinks

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 349 · function

```
const TArray<FCustomLinkNavModifier> & FCompositeNavModifier::GetCustomLinks() const
```

Границы Ctags · строки 349–349

```
349 Возвращает CustomLinks
```

<a id="sym-1364391"></a>

## FCompositeNavModifier::HasLinks

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 351 · function

```
bool FCompositeNavModifier::HasLinks() const
```

AST · строки 351–351

```
351 Возвращает (SimpleLinks.Num() > 0) || (CustomLinks.Num() > 0)
```

<a id="sym-1364392"></a>

## FCompositeNavModifier::HasPotentialLinks

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 352 · function

```
bool FCompositeNavModifier::HasPotentialLinks() const
```

AST · строки 352–352

```
352 Возвращает bHasPotentialLinks
```

<a id="sym-1364393"></a>

## FCompositeNavModifier::HasAgentHeightAdjust

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 353 · function

```
bool FCompositeNavModifier::HasAgentHeightAdjust() const
```

AST · строки 353–353

```
353 Возвращает bAdjustHeight
```

<a id="sym-1364394"></a>

## FCompositeNavModifier::HasAreas

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 354 · function

```
bool FCompositeNavModifier::HasAreas() const
```

AST · строки 354–354

```
354 Возвращает Areas.Num() > 0
```

<a id="sym-1364395"></a>

## FCompositeNavModifier::HasLowAreaModifiers

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 355 · function

```
bool FCompositeNavModifier::HasLowAreaModifiers() const
```

AST · строки 355–355

```
355 Возвращает bHasLowAreaModifiers
```

<a id="sym-1364396"></a>

## FCompositeNavModifier::IsPerInstanceModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 356 · function

```
bool FCompositeNavModifier::IsPerInstanceModifier() const
```

AST · строки 356–356

```
356 Возвращает bIsPerInstanceModifier
```

<a id="sym-1364397"></a>

## FCompositeNavModifier::GetFillCollisionUnderneathForNavmesh

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 357 · function

```
bool FCompositeNavModifier::GetFillCollisionUnderneathForNavmesh() const
```

AST · строки 357–357

```
357 Возвращает bFillCollisionUnderneathForNavmesh
```

<a id="sym-1364398"></a>

## FCompositeNavModifier::SetFillCollisionUnderneathForNavmesh

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 358 · function

```
void FCompositeNavModifier::SetFillCollisionUnderneathForNavmesh(bool bValue)
```

Выполняет присваивание bFillCollisionUnderneathForNavmesh из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 358–358

```
358 Записывает в bFillCollisionUnderneathForNavmesh значение bValue
```

<a id="sym-1364399"></a>

## FCompositeNavModifier::GetMaskFillCollisionUnderneathForNavmesh

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 359 · function

```
bool FCompositeNavModifier::GetMaskFillCollisionUnderneathForNavmesh() const
```

AST · строки 359–359

```
359 Возвращает bMaskFillCollisionUnderneathForNavmesh
```

<a id="sym-1364400"></a>

## FCompositeNavModifier::SetMaskFillCollisionUnderneathForNavmesh

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 360 · function

```
void FCompositeNavModifier::SetMaskFillCollisionUnderneathForNavmesh(bool bValue)
```

Выполняет присваивание bMaskFillCollisionUnderneathForNavmesh из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 360–360

```
360 Записывает в bMaskFillCollisionUnderneathForNavmesh значение bValue
```

<a id="sym-1364401"></a>

## FCompositeNavModifier::GetRasterizeAsFilledConvexVolume

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 361 · function

```
bool FCompositeNavModifier::GetRasterizeAsFilledConvexVolume() const
```

AST · строки 361–361

```
361 Возвращает bRasterizeAsFilledConvexVolume
```

<a id="sym-1364402"></a>

## FCompositeNavModifier::SetRasterizeAsFilledConvexVolume

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 362 · function

```
void FCompositeNavModifier::SetRasterizeAsFilledConvexVolume(bool bValue)
```

Выполняет присваивание bRasterizeAsFilledConvexVolume из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 362–362

```
362 Записывает в bRasterizeAsFilledConvexVolume значение bValue
```

<a id="sym-1364403"></a>

## FCompositeNavModifier::GetNavMeshResolution

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 363 · function

```
ENavigationDataResolution FCompositeNavModifier::GetNavMeshResolution() const
```

Выбирает возвращаемое выражение по условию bEnableNavMeshResolutions. При истинном условии вычисляется NavMeshResolution, при ложном — ENavigationDataResolution::Invalid.

AST · строки 363–363

```
363 Возвращает bEnableNavMeshResolutions ? NavMeshResolution : ENavigationDataResolution::Invalid
```

<a id="sym-1364404"></a>

## FCompositeNavModifier::SetNavMeshResolution

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 364 · function

```
void FCompositeNavModifier::SetNavMeshResolution(ENavigationDataResolution Resolution)
```

Выполняет присваивание NavMeshResolution из Resolution. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 364–364

```
364 Записывает в NavMeshResolution значение Resolution
```

<a id="sym-1364405"></a>

## FCompositeNavModifier::ReserveForAdditionalAreas

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 365 · function

```
void FCompositeNavModifier::ReserveForAdditionalAreas(int32 AdditionalElementsCount)
```

AST · строки 365–365

```
365 Вызывает Areas.Reserve(Areas.Num() + AdditionalElementsCount)
```

<a id="sym-1364406"></a>

## FCompositeNavModifier::MarkPotentialLinks

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 367 · function

```
void FCompositeNavModifier::MarkPotentialLinks()
```

Выполняет присваивание bHasPotentialLinks из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 367–367

```
367 Записывает в bHasPotentialLinks значение true
```

<a id="sym-1364407"></a>

## FCompositeNavModifier::MarkAsPerInstanceModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 368 · function

```
void FCompositeNavModifier::MarkAsPerInstanceModifier()
```

Выполняет присваивание bIsPerInstanceModifier из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 368–368

```
368 Записывает в bIsPerInstanceModifier значение true
```

<a id="sym-1364408"></a>

## FCompositeNavModifier::GetInstantiatedMetaModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 371 · prototype

```
FCompositeNavModifier FCompositeNavModifier::GetInstantiatedMetaModifier(const FNavAgentProperties * NavAgent,const TWeakObjectPtr<const UObject> & WeakOwnerPtr) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311492)

Комментарий исходника

```
returns a copy of Modifier
```

<a id="sym-1364409"></a>

## FCompositeNavModifier::GetInstantiatedMetaModifier

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 373 · prototype

```
FCompositeNavModifier FCompositeNavModifier::GetInstantiatedMetaModifier(const FNavAgentProperties * NavAgent,TWeakObjectPtr<UObject> WeakOwnerPtr) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311491)

<a id="sym-1364410"></a>

## FCompositeNavModifier::GetAllocatedSize

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 375 · prototype

```
uint32 FCompositeNavModifier::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311496)

<a id="sym-1364411"></a>

## FCompositeNavModifier::GetMutableAreas

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 377 · function

```
TArray<FAreaNavModifier> & FCompositeNavModifier::GetMutableAreas()
```

Границы Ctags · строки 377–377

```
377 Возвращает Areas
```

<a id="sym-1364412"></a>

## FCompositeNavModifier::GetSimpleLinks

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 378 · function

```
TArray<FSimpleLinkNavModifier> & FCompositeNavModifier::GetSimpleLinks()
```

Границы Ctags · строки 378–378

```
378 Возвращает SimpleLinks
```

<a id="sym-1364413"></a>

## FCompositeNavModifier::GetCustomLinks

Source/Runtime/Engine/Public/AI/NavigationModifier.h, строка 379 · function

```
TArray<FCustomLinkNavModifier> & FCompositeNavModifier::GetCustomLinks()
```

Границы Ctags · строки 379–379

```
379 Возвращает CustomLinks
```

<a id="sym-1364414"></a>

## FNavigableGeometryExport::~FNavigableGeometryExport

Source/Runtime/Engine/Public/AI/NavigationSystemHelpers.h, строка 26 · prototype

```
FNavigableGeometryExport::~FNavigableGeometryExport()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364415"></a>

## FNavigableGeometryExport::ExportChaosTriMesh

Source/Runtime/Engine/Public/AI/NavigationSystemHelpers.h, строка 28 · prototype

```
void FNavigableGeometryExport::ExportChaosTriMesh(const Chaos::FTriangleMeshImplicitObject * const TriMesh,const FTransform & LocalToWorld)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364416"></a>

## FNavigableGeometryExport::ExportChaosConvexMesh

Source/Runtime/Engine/Public/AI/NavigationSystemHelpers.h, строка 29 · prototype

```
void FNavigableGeometryExport::ExportChaosConvexMesh(const FKConvexElem * const Convex,const FTransform & LocalToWorld)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364417"></a>

## FNavigableGeometryExport::ExportChaosHeightField

Source/Runtime/Engine/Public/AI/NavigationSystemHelpers.h, строка 30 · prototype

```
void FNavigableGeometryExport::ExportChaosHeightField(const Chaos::FHeightField * const Heightfield,const FTransform & LocalToWorld)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364418"></a>

## FNavigableGeometryExport::ExportChaosHeightFieldSlice

Source/Runtime/Engine/Public/AI/NavigationSystemHelpers.h, строка 31 · prototype

```
void FNavigableGeometryExport::ExportChaosHeightFieldSlice(const FNavHeightfieldSamples & PrefetchedHeightfieldSamples,const int32 NumRows,const int32 NumCols,const FTransform & LocalToWorld,const FBox & SliceBox)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364419"></a>

## FNavigableGeometryExport::ExportRigidBodySetup

Source/Runtime/Engine/Public/AI/NavigationSystemHelpers.h, строка 32 · prototype

```
void FNavigableGeometryExport::ExportRigidBodySetup(UBodySetup & BodySetup,const FTransform & LocalToWorld)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364420"></a>

## FNavigableGeometryExport::ExportCustomMesh

Source/Runtime/Engine/Public/AI/NavigationSystemHelpers.h, строка 33 · prototype

```
void FNavigableGeometryExport::ExportCustomMesh(const FVector * VertexBuffer,int32 NumVerts,const int32 * IndexBuffer,int32 NumIndices,const FTransform & LocalToWorld)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364421"></a>

## FNavigableGeometryExport::AddNavModifiers

Source/Runtime/Engine/Public/AI/NavigationSystemHelpers.h, строка 35 · prototype

```
void FNavigableGeometryExport::AddNavModifiers(const FCompositeNavModifier & Modifiers)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364422"></a>

## FNavigableGeometryExport::SetNavDataPerInstanceTransformDelegate

Source/Runtime/Engine/Public/AI/NavigationSystemHelpers.h, строка 38 · prototype

```
void FNavigableGeometryExport::SetNavDataPerInstanceTransformDelegate(const FNavDataPerInstanceTransformDelegate & InDelegate)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364423"></a>

## IRVOAvoidanceInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/Engine/Public/AI/RVOAvoidanceInterface.h, строка 24 · prototype

```
IRVOAvoidanceInterface::GENERATED_IINTERFACE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-575)

<a id="sym-1364424"></a>

## IRVOAvoidanceInterface::GetRVOAvoidanceUID

Source/Runtime/Engine/Public/AI/RVOAvoidanceInterface.h, строка 30 · prototype

```
int32 IRVOAvoidanceInterface::GetRVOAvoidanceUID()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364425"></a>

## IRVOAvoidanceInterface::SetRVOAvoidanceWeight

Source/Runtime/Engine/Public/AI/RVOAvoidanceInterface.h, строка 33 · prototype

```
void IRVOAvoidanceInterface::SetRVOAvoidanceWeight(float Weight)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364426"></a>

## IRVOAvoidanceInterface::GetRVOAvoidanceWeight

Source/Runtime/Engine/Public/AI/RVOAvoidanceInterface.h, строка 36 · prototype

```
float IRVOAvoidanceInterface::GetRVOAvoidanceWeight()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364427"></a>

## IRVOAvoidanceInterface::GetRVOAvoidanceOrigin

Source/Runtime/Engine/Public/AI/RVOAvoidanceInterface.h, строка 39 · prototype

```
FVector IRVOAvoidanceInterface::GetRVOAvoidanceOrigin()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364428"></a>

## IRVOAvoidanceInterface::GetRVOAvoidanceRadius

Source/Runtime/Engine/Public/AI/RVOAvoidanceInterface.h, строка 42 · prototype

```
float IRVOAvoidanceInterface::GetRVOAvoidanceRadius()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364429"></a>

## IRVOAvoidanceInterface::GetRVOAvoidanceHeight

Source/Runtime/Engine/Public/AI/RVOAvoidanceInterface.h, строка 45 · prototype

```
float IRVOAvoidanceInterface::GetRVOAvoidanceHeight()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364430"></a>

## IRVOAvoidanceInterface::GetRVOAvoidanceConsiderationRadius

Source/Runtime/Engine/Public/AI/RVOAvoidanceInterface.h, строка 48 · prototype

```
float IRVOAvoidanceInterface::GetRVOAvoidanceConsiderationRadius()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364431"></a>

## IRVOAvoidanceInterface::GetVelocityForRVOConsideration

Source/Runtime/Engine/Public/AI/RVOAvoidanceInterface.h, строка 51 · prototype

```
FVector IRVOAvoidanceInterface::GetVelocityForRVOConsideration()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364432"></a>

## IRVOAvoidanceInterface::SetAvoidanceGroupMask

Source/Runtime/Engine/Public/AI/RVOAvoidanceInterface.h, строка 54 · prototype

```
void IRVOAvoidanceInterface::SetAvoidanceGroupMask(int32 GroupFlags)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364433"></a>

## IRVOAvoidanceInterface::GetAvoidanceGroupMask

Source/Runtime/Engine/Public/AI/RVOAvoidanceInterface.h, строка 57 · prototype

```
int32 IRVOAvoidanceInterface::GetAvoidanceGroupMask()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364434"></a>

## IRVOAvoidanceInterface::SetGroupsToAvoidMask

Source/Runtime/Engine/Public/AI/RVOAvoidanceInterface.h, строка 60 · prototype

```
void IRVOAvoidanceInterface::SetGroupsToAvoidMask(int32 GroupFlags)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364435"></a>

## IRVOAvoidanceInterface::GetGroupsToAvoidMask

Source/Runtime/Engine/Public/AI/RVOAvoidanceInterface.h, строка 63 · prototype

```
int32 IRVOAvoidanceInterface::GetGroupsToAvoidMask()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364436"></a>

## IRVOAvoidanceInterface::SetGroupsToIgnoreMask

Source/Runtime/Engine/Public/AI/RVOAvoidanceInterface.h, строка 66 · prototype

```
void IRVOAvoidanceInterface::SetGroupsToIgnoreMask(int32 GroupFlags)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364437"></a>

## IRVOAvoidanceInterface::GetGroupsToIgnoreMask

Source/Runtime/Engine/Public/AI/RVOAvoidanceInterface.h, строка 69 · prototype

```
int32 IRVOAvoidanceInterface::GetGroupsToIgnoreMask()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364438"></a>

## FSoundParseParameters::FSoundParseParameters

Source/Runtime/Engine/Public/ActiveSound.h, строка 227 · function

```
FSoundParseParameters::FSoundParseParameters()
```

AST · строки 227–279

```
228 Инициализирует — : SoundClass(nullptr) , Velocity(ForceInit) , Volume(1.f) , DistanceAttenuation(1.f) , OcclusionAttenuation(1.f) , VolumeMultiplier(1.f) , EnvelopeFollowerAttackTime(10) , EnvelopeFollowerReleaseTime(100) , InteriorVolumeMultiplier(1.f) , Pitch(1.f) , StartTime(-1.f) , NonSpatializedRadiusStart(0.0f) , NonSpatializedRadiusEnd(0.0f) , NonSpatializedRadiusMode(ENonSpatializedRadiusSpeakerMapMode::OmniDirectional) , AttenuationDistance(0.0f) , ListenerToSoundDistance(0.0f) , ListenerToSoundDistanceForPanning(0.0f) , AbsoluteAzimuth(0.0f) , SoundSubmix(nullptr) , ReverbSendMethod(EReverbSendMethod::Linear) , ReverbSendLevelRange(0.0f, 0.0f) , ReverbSendLevelDistanceRange(0.0f, 0.0f) , ManualReverbSendLevel(0.0f) , StereoSpread(0.0f) , SpatializationMethod(ESoundSpatializationAlgorithm::SPATIALIZATION_Default) , bSpatializationIsExternalSend(false) , SpatializationPluginSettings(nullptr) , OcclusionPluginSettings(nullptr) , ReverbPluginSettings(nullptr) , SourceDataOverridePluginSettings(nullptr) , AudioLinkSettingsOverride(nullptr) , SourceEffectChain(nullptr) , LowPassFilterFrequency(MAX_FILTER_FREQUENCY) , HighPassFilterFrequency(MIN_FILTER_FREQUENCY) , AttenuationLowpassFilterFrequency(MAX_FILTER_FREQUENCY) , AttenuationHighpassFilterFrequency(MIN_FILTER_FREQUENCY) , OcclusionFilterFrequency(MAX_FILTER_FREQUENCY) , AmbientZoneFilterFrequency(MAX_FILTER_FREQUENCY) , bEnableBusSends(false) , bEnableBaseSubmix(false) , bEnableSubmixSends(false) , bEnableSourceDataOverride(false) , bUseSpatialization(false) , bLooping(false) , bEnableLowPassFilter(false) , bEnableHighPassFilter(false) , bIsOccluded(false) , bIsPaused(false) , bEnableRetrigger(false) , bApplyNormalizationToStereoSounds(false)
278 Пустое тело функции.
```

<a id="sym-1364439"></a>

## FActiveSound::FActiveSound

Source/Runtime/Engine/Public/ActiveSound.h, строка 286 · prototype

```
FActiveSound::FActiveSound()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311708)

<a id="sym-1364440"></a>

## FActiveSound::FActiveSound

Source/Runtime/Engine/Public/ActiveSound.h, строка 287 · prototype

```
FActiveSound::FActiveSound(const FActiveSound &)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311709)

<a id="sym-1364441"></a>

## FActiveSound::~FActiveSound

Source/Runtime/Engine/Public/ActiveSound.h, строка 288 · prototype

```
FActiveSound::~FActiveSound()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311710)

<a id="sym-1364442"></a>

## FActiveSound::CreateVirtualCopy

Source/Runtime/Engine/Public/ActiveSound.h, строка 290 · prototype

```
FActiveSound * FActiveSound::CreateVirtualCopy(const FActiveSound & ActiveSoundToCopy,FAudioDevice & AudioDevice)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311711)

<a id="sym-1364443"></a>

## FActiveSound::GetObjectId

Source/Runtime/Engine/Public/ActiveSound.h, строка 312 · function

```
uint32 FActiveSound::GetObjectId() const
```

AST · строки 312–312

```
312 Возвращает Sound ? Sound->GetUniqueID() : INDEX_NONE
```

<a id="sym-1364444"></a>

## FActiveSound::GetPlayCount

Source/Runtime/Engine/Public/ActiveSound.h, строка 313 · prototype

```
int32 FActiveSound::GetPlayCount() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311715)

<a id="sym-1364445"></a>

## FActiveSound::GetPlayOrder

Source/Runtime/Engine/Public/ActiveSound.h, строка 314 · function

```
uint32 FActiveSound::GetPlayOrder() const
```

AST · строки 314–314

```
314 Возвращает PlayOrder
```

<a id="sym-1364446"></a>

## FActiveSound::IsPreviewSound

Source/Runtime/Engine/Public/ActiveSound.h, строка 315 · function

```
bool FActiveSound::IsPreviewSound() const
```

AST · строки 315–315

```
315 Возвращает bIsPreviewSound
```

<a id="sym-1364447"></a>

## FActiveSound::Stop

Source/Runtime/Engine/Public/ActiveSound.h, строка 316 · prototype

```
void FActiveSound::Stop()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311746)

<a id="sym-1364448"></a>

## FActiveSound::GetInstanceID

Source/Runtime/Engine/Public/ActiveSound.h, строка 319 · function

```
uint32 FActiveSound::GetInstanceID() const
```

AST · строки 319–319

```
319 Возвращает PlayOrder
```

<a id="sym-1364449"></a>

## FActiveSound::GetAudioComponentID

Source/Runtime/Engine/Public/ActiveSound.h, строка 321 · function

```
uint64 FActiveSound::GetAudioComponentID() const
```

AST · строки 321–321

```
321 Возвращает AudioComponentID
```

<a id="sym-1364450"></a>

## FActiveSound::GetAudioComponentUserID

Source/Runtime/Engine/Public/ActiveSound.h, строка 322 · function

```
FName FActiveSound::GetAudioComponentUserID() const
```

AST · строки 322–322

```
322 Возвращает AudioComponentUserID
```

<a id="sym-1364451"></a>

## FActiveSound::ClearAudioComponent

Source/Runtime/Engine/Public/ActiveSound.h, строка 323 · prototype

```
void FActiveSound::ClearAudioComponent()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311729)

<a id="sym-1364452"></a>

## FActiveSound::SetAudioComponent

Source/Runtime/Engine/Public/ActiveSound.h, строка 324 · prototype

```
void FActiveSound::SetAudioComponent(const FActiveSound & ActiveSound)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311730)

<a id="sym-1364453"></a>

## FActiveSound::SetAudioComponent

Source/Runtime/Engine/Public/ActiveSound.h, строка 325 · prototype

```
void FActiveSound::SetAudioComponent(const UAudioComponent & Component)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311731)

<a id="sym-1364454"></a>

## FActiveSound::SetOwner

Source/Runtime/Engine/Public/ActiveSound.h, строка 326 · prototype

```
void FActiveSound::SetOwner(const AActor * Owner)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311732)

<a id="sym-1364455"></a>

## FActiveSound::GetAudioComponentName

Source/Runtime/Engine/Public/ActiveSound.h, строка 327 · prototype

```
FString FActiveSound::GetAudioComponentName() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311733)

<a id="sym-1364456"></a>

## FActiveSound::GetOwnerName

Source/Runtime/Engine/Public/ActiveSound.h, строка 328 · prototype

```
FString FActiveSound::GetOwnerName() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311734)

<a id="sym-1364457"></a>

## FActiveSound::GetWorldID

Source/Runtime/Engine/Public/ActiveSound.h, строка 330 · function

```
uint32 FActiveSound::GetWorldID() const
```

AST · строки 330–330

```
330 Возвращает WorldID
```

<a id="sym-1364458"></a>

## FActiveSound::GetWeakWorld

Source/Runtime/Engine/Public/ActiveSound.h, строка 331 · function

```
TWeakObjectPtr<UWorld> FActiveSound::GetWeakWorld() const
```

AST · строки 331–331

```
331 Возвращает World
```

<a id="sym-1364459"></a>

## FActiveSound::GetWorld

Source/Runtime/Engine/Public/ActiveSound.h, строка 332 · function

```
UWorld * FActiveSound::GetWorld() const
```

Возвращает результат World.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает World.Get()
```

<a id="sym-1364460"></a>

## FActiveSound::SetWorld

Source/Runtime/Engine/Public/ActiveSound.h, строка 336 · prototype

```
void FActiveSound::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311718)

<a id="sym-1364461"></a>

## FActiveSound::SetPitch

Source/Runtime/Engine/Public/ActiveSound.h, строка 338 · prototype

```
void FActiveSound::SetPitch(float Value)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311716)

<a id="sym-1364462"></a>

## FActiveSound::SetVolume

Source/Runtime/Engine/Public/ActiveSound.h, строка 339 · prototype

```
void FActiveSound::SetVolume(float Value)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311717)

<a id="sym-1364463"></a>

## FActiveSound::GetPitch

Source/Runtime/Engine/Public/ActiveSound.h, строка 341 · function

```
float FActiveSound::GetPitch() const
```

AST · строки 341–341

```
341 Возвращает PitchMultiplier
```

<a id="sym-1364464"></a>

## FActiveSound::GetVolume

Source/Runtime/Engine/Public/ActiveSound.h, строка 344 · prototype

```
float FActiveSound::GetVolume() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311773)

Комментарий исходника

```
Gets volume product all gain stages pertaining to active sound
```

<a id="sym-1364465"></a>

## FActiveSound::GetSound

Source/Runtime/Engine/Public/ActiveSound.h, строка 346 · function

```
USoundBase * FActiveSound::GetSound() const
```

AST · строки 346–346

```
346 Возвращает Sound
```

<a id="sym-1364466"></a>

## FActiveSound::SetSound

Source/Runtime/Engine/Public/ActiveSound.h, строка 347 · prototype

```
void FActiveSound::SetSound(USoundBase * InSound)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311719)

<a id="sym-1364467"></a>

## FActiveSound::GetSourceEffectChain

Source/Runtime/Engine/Public/ActiveSound.h, строка 349 · function

```
USoundEffectSourcePresetChain * FActiveSound::GetSourceEffectChain() const
```

AST · строки 349–349

```
349 Возвращает SourceEffectChain ? ToRawPtr(SourceEffectChain) : ToRawPtr(Sound->SourceEffectChain)
```

<a id="sym-1364468"></a>

## FActiveSound::SetSourceEffectChain

Source/Runtime/Engine/Public/ActiveSound.h, строка 351 · prototype

```
void FActiveSound::SetSourceEffectChain(USoundEffectSourcePresetChain * InSourceEffectChain)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311720)

<a id="sym-1364469"></a>

## FActiveSound::SetSoundClass

Source/Runtime/Engine/Public/ActiveSound.h, строка 353 · prototype

```
void FActiveSound::SetSoundClass(USoundClass * SoundClass)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311721)

<a id="sym-1364470"></a>

## FActiveSound::SetAttenuationSettingsAsset

Source/Runtime/Engine/Public/ActiveSound.h, строка 355 · prototype

```
void FActiveSound::SetAttenuationSettingsAsset(TObjectPtr<USoundAttenuation> InSoundAttenuation)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311722)

<a id="sym-1364471"></a>

## FActiveSound::SetAttenuationSettingsOverride

Source/Runtime/Engine/Public/ActiveSound.h, строка 357 · prototype

```
void FActiveSound::SetAttenuationSettingsOverride(bool bInIsAttenuationSettingsOverridden)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311723)

<a id="sym-1364472"></a>

## FActiveSound::SetAudioDevice

Source/Runtime/Engine/Public/ActiveSound.h, строка 359 · function

```
void FActiveSound::SetAudioDevice(FAudioDevice * InAudioDevice)
```

Выполняет присваивание AudioDevice из InAudioDevice. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 359–362

```
361 Записывает в AudioDevice значение InAudioDevice
```

<a id="sym-1364473"></a>

## FActiveSound::SetSourceListener

Source/Runtime/Engine/Public/ActiveSound.h, строка 364 · function

```
void FActiveSound::SetSourceListener(FSharedISourceBufferListenerPtr InListener,bool bShouldZeroBuffer)
```

AST · строки 364–368

```
366 Записывает в SourceBufferListener значение InListener
367 Записывает в bShouldSourceBufferListenerZeroBuffer значение bShouldZeroBuffer
```

<a id="sym-1364474"></a>

## FActiveSound::GetClosestListenerIndex

Source/Runtime/Engine/Public/ActiveSound.h, строка 370 · prototype

```
int32 FActiveSound::GetClosestListenerIndex() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311754)

<a id="sym-1364475"></a>

## FActiveSound::CanDelete

Source/Runtime/Engine/Public/ActiveSound.h, строка 373 · function

```
bool FActiveSound::CanDelete() const
```

Возвращает результат применения оператора ! к bAsyncOcclusionPending.

AST · строки 373–373

```
373 Возвращает !bAsyncOcclusionPending
```

<a id="sym-1364476"></a>

## FActiveSound::IsLooping

Source/Runtime/Engine/Public/ActiveSound.h, строка 376 · function

```
bool FActiveSound::IsLooping() const
```

AST · строки 376–376

```
376 Возвращает Sound && Sound->IsLooping()
```

<a id="sym-1364477"></a>

## FActiveSound::IsOneShot

Source/Runtime/Engine/Public/ActiveSound.h, строка 379 · function

```
bool FActiveSound::IsOneShot() const
```

AST · строки 379–379

```
379 Возвращает !IsLooping()
```

<a id="sym-1364478"></a>

## FActiveSound::IsPlayingAudio

Source/Runtime/Engine/Public/ActiveSound.h, строка 382 · function

```
bool FActiveSound::IsPlayingAudio() const
```

AST · строки 382–382

```
382 Возвращает bIsPlayingAudio
```

<a id="sym-1364479"></a>

## FActiveSound::IsPlayWhenSilent

Source/Runtime/Engine/Public/ActiveSound.h, строка 385 · prototype

```
bool FActiveSound::IsPlayWhenSilent() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311724)

Комментарий исходника

```
Whether or not sound reference is valid and set to play when silent.
```

<a id="sym-1364480"></a>

## FActiveSound::GetConcurrencyPriority

Source/Runtime/Engine/Public/ActiveSound.h, строка 388 · prototype

```
float FActiveSound::GetConcurrencyPriority() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311725)

Комментарий исходника

```
The priority used for concurrency calculations
```

<a id="sym-1364481"></a>

## FActiveSound::GetVirtualizationMode

Source/Runtime/Engine/Public/ActiveSound.h, строка 390 · prototype

```
EVirtualizationMode FActiveSound::GetVirtualizationMode() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311726)

<a id="sym-1364482"></a>

## FActiveSound::OverrideVirtualizationMode

Source/Runtime/Engine/Public/ActiveSound.h, строка 393 · prototype

```
void FActiveSound::OverrideVirtualizationMode(EVirtualizationMode Mode)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311727)

Комментарий исходника

```
Override the Virtualization settings set on Audio Component/Sound
```

<a id="sym-1364483"></a>

## FActiveSound::ClearVirtualizationModeOverride

Source/Runtime/Engine/Public/ActiveSound.h, строка 396 · prototype

```
void FActiveSound::ClearVirtualizationModeOverride()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311728)

Комментарий исходника

```
Stop using the Virtualization Mode Override
```

<a id="sym-1364484"></a>

## FActiveSound::GetTransmitter

Source/Runtime/Engine/Public/ActiveSound.h, строка 425 · function

```
Audio::IParameterTransmitter * FActiveSound::GetTransmitter()
```

Возвращает результат InstanceTransmitter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает InstanceTransmitter.Get()
```

<a id="sym-1364485"></a>

## FActiveSound::GetTransmitter

Source/Runtime/Engine/Public/ActiveSound.h, строка 430 · function

```
const Audio::IParameterTransmitter * FActiveSound::GetTransmitter() const
```

Возвращает результат InstanceTransmitter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает InstanceTransmitter.Get()
```

<a id="sym-1364486"></a>

## FActiveSound::ClearTransmitter

Source/Runtime/Engine/Public/ActiveSound.h, строка 435 · function

```
void FActiveSound::ClearTransmitter()
```

Возвращает результат InstanceTransmitter.Reset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает InstanceTransmitter.Reset()
```

<a id="sym-1364487"></a>

## FActiveSound::UpdateInterfaceParameters

Source/Runtime/Engine/Public/ActiveSound.h, строка 686 · prototype

```
void FActiveSound::UpdateInterfaceParameters(const TArray<FListener> & InListeners)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311753)

<a id="sym-1364488"></a>

## FActiveSound::UpdateWaveInstances

Source/Runtime/Engine/Public/ActiveSound.h, строка 689 · prototype

```
void FActiveSound::UpdateWaveInstances(TArray<FWaveInstance * > & OutWaveInstances,const float DeltaTime)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311756)

Комментарий исходника

```
Updates the wave instances to be played.
```

<a id="sym-1364489"></a>

## FActiveSound::FindWaveInstance

Source/Runtime/Engine/Public/ActiveSound.h, строка 694 · prototype

```
FWaveInstance * FActiveSound::FindWaveInstance(const UPTRINT WaveInstanceHash)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311763)

Комментарий исходника

```
Find an existing waveinstance attached to this audio component (if any)
```

<a id="sym-1364490"></a>

## FActiveSound::RemoveWaveInstance

Source/Runtime/Engine/Public/ActiveSound.h, строка 696 · prototype

```
void FActiveSound::RemoveWaveInstance(const UPTRINT WaveInstanceHash)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311764)

<a id="sym-1364491"></a>

## FActiveSound::GetWaveInstances

Source/Runtime/Engine/Public/ActiveSound.h, строка 698 · function

```
const TMap<UPTRINT,FWaveInstance * > & FActiveSound::GetWaveInstances() const
```

Границы Ctags · строки 698–701

```
700 Возвращает WaveInstances
```

<a id="sym-1364492"></a>

## FActiveSound::AddWaveInstance

Source/Runtime/Engine/Public/ActiveSound.h, строка 706 · prototype

```
FWaveInstance & FActiveSound::AddWaveInstance(const UPTRINT WaveInstanceHash)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311771)

Комментарий исходника

```
Add newly created wave instance to active sound
```

<a id="sym-1364493"></a>

## FActiveSound::ApplyRadioFilter

Source/Runtime/Engine/Public/ActiveSound.h, строка 711 · prototype

```
void FActiveSound::ApplyRadioFilter(const FSoundParseParameters & ParseParams)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311772)

Комментарий исходника

```
Check whether to apply the radio filter
```

<a id="sym-1364494"></a>

## FActiveSound::GetTotalConcurrencyVolumeScale

Source/Runtime/Engine/Public/ActiveSound.h, строка 714 · prototype

```
float FActiveSound::GetTotalConcurrencyVolumeScale() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311774)

Комментарий исходника

```
Gets total concurrency gain stage based on all concurrency memberships of sound
```

<a id="sym-1364495"></a>

## FActiveSound::CollectAttenuationShapesForVisualization

Source/Runtime/Engine/Public/ActiveSound.h, строка 716 · prototype

```
void FActiveSound::CollectAttenuationShapesForVisualization(TMultiMap<EAttenuationShape::Type,FBaseAttenuationSettings::AttenuationShapeDetails> & ShapeDetailsMap) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311776)

<a id="sym-1364496"></a>

## FActiveSound::AddReferencedObjects

Source/Runtime/Engine/Public/ActiveSound.h, строка 723 · prototype

```
void FActiveSound::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311714)

<a id="sym-1364497"></a>

## FActiveSound::GetSoundClass

Source/Runtime/Engine/Public/ActiveSound.h, строка 728 · prototype

```
USoundClass * FActiveSound::GetSoundClass() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311735)

Комментарий исходника

```
Get the sound class to apply on this sound instance
```

<a id="sym-1364498"></a>

## FActiveSound::GetSoundSubmix

Source/Runtime/Engine/Public/ActiveSound.h, строка 733 · prototype

```
USoundSubmixBase * FActiveSound::GetSoundSubmix() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311736)

Комментарий исходника

```
Get the sound submix to use for this sound instance
```

<a id="sym-1364499"></a>

## FActiveSound::GetSoundSubmixSends

Source/Runtime/Engine/Public/ActiveSound.h, строка 736 · prototype

```
void FActiveSound::GetSoundSubmixSends(TArray<FSoundSubmixSendInfo> & OutSends) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311747)

Комментарий исходника

```
Gets the sound submix sends to use for this sound instance.
```

<a id="sym-1364500"></a>

## FActiveSound::GetBusSends

Source/Runtime/Engine/Public/ActiveSound.h, строка 739 · prototype

```
void FActiveSound::GetBusSends(EBusSendType BusSendType,TArray<FSoundSourceBusSendInfo> & OutSends) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311748)

Комментарий исходника

```
Gets the sound source bus sends to use for this sound instance.
```

<a id="sym-1364501"></a>

## FActiveSound::HasNewBusSends

Source/Runtime/Engine/Public/ActiveSound.h, строка 745 · prototype

```
bool FActiveSound::HasNewBusSends() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311739)

Комментарий исходника

```
Checks whether there are Source Bus Sends that have not yet been updated
@return true when there are new Source Bus Sends, false otherwise
```

<a id="sym-1364502"></a>

## FActiveSound::GetNewBusSends

Source/Runtime/Engine/Public/ActiveSound.h, строка 751 · prototype

```
TArray<TTuple<EBusSendType,FSoundSourceBusSendInfo>> const & FActiveSound::GetNewBusSends() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311740)

Комментарий исходника

```
Lets the audio thread know if additional Source Bus Send information has been added 

 @return the array of Sound Bus Sends that have not yet been added to the render thread
```

<a id="sym-1364503"></a>

## FActiveSound::ResetNewBusSends

Source/Runtime/Engine/Public/ActiveSound.h, строка 754 · prototype

```
void FActiveSound::ResetNewBusSends()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311741)

Комментарий исходника

```
Resets internal data of new Source Bus Sends
```

<a id="sym-1364504"></a>

## FActiveSound::SetNewModulationRouting

Source/Runtime/Engine/Public/ActiveSound.h, строка 757 · prototype

```
void FActiveSound::SetNewModulationRouting(const FSoundModulationDefaultRoutingSettings & NewRouting)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311742)

Комментарий исходника

```
Gives new Modulation Routing settings to the ActiveSound. This overwrites all previous Modulation Routing settings.
```

<a id="sym-1364505"></a>

## FActiveSound::AddModulationRouting

Source/Runtime/Engine/Public/ActiveSound.h, строка 763 · prototype

```
void FActiveSound::AddModulationRouting(const TSet<TObjectPtr<USoundModulatorBase>> & NewModulators,EModulationDestination Destination)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311743)

Комментарий исходника

```
Adds additional Modulators to the ActiveSound, if possible. 
This function forces the Destination's routing method to Union.
To replace existing modulators or set a different routing method, use SetNewModulationRouting.
```

<a id="sym-1364506"></a>

## FActiveSound::RemoveModulationRouting

Source/Runtime/Engine/Public/ActiveSound.h, строка 766 · prototype

```
void FActiveSound::RemoveModulationRouting(const TSet<TObjectPtr<USoundModulatorBase>> & NewModulators,EModulationDestination Destination)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311744)

Комментарий исходника

```
Removes given Modulators from the ActiveSound, if possible.
```

<a id="sym-1364507"></a>

## FActiveSound::GetEffectiveVolumeModulators

Source/Runtime/Engine/Public/ActiveSound.h, строка 770 · prototype

```
TArray<TSet<TObjectPtr<USoundModulatorBase>>> FActiveSound::GetEffectiveVolumeModulators() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311745)

Комментарий исходника

```
Creates a copy of the modulation configuration for all WaveInstances on this ActiveSound.
Each element in the array corresponds to a Wave Instance's modulation settings, factoring in the routing settings on the wave instances.
```

<a id="sym-1364508"></a>

## FActiveSound::FindClosestListener

Source/Runtime/Engine/Public/ActiveSound.h, строка 773 · prototype

```
int32 FActiveSound::FindClosestListener(const TArray<struct FListener> & InListeners) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311749)

Комментарий исходника

```
Determines which of the provided listeners is the closest to the sound
```

<a id="sym-1364509"></a>

## FActiveSound::FindClosestListener

Source/Runtime/Engine/Public/ActiveSound.h, строка 776 · prototype

```
int32 FActiveSound::FindClosestListener() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311750)

Комментарий исходника

```
Determines which listener is the closest to the sound
```

<a id="sym-1364510"></a>

## FActiveSound::GetOwnerID

Source/Runtime/Engine/Public/ActiveSound.h, строка 779 · function

```
FSoundOwnerObjectID FActiveSound::GetOwnerID() const
```

AST · строки 779–779

```
779 Возвращает OwnerID
```

<a id="sym-1364511"></a>

## FActiveSound::GetOwnerKey

Source/Runtime/Engine/Public/ActiveSound.h, строка 782 · function

```
FObjectKey FActiveSound::GetOwnerKey() const
```

AST · строки 782–782

```
782 Возвращает OwnerKey
```

<a id="sym-1364512"></a>

## FActiveSound::GetConcurrencyHandles

Source/Runtime/Engine/Public/ActiveSound.h, строка 785 · prototype

```
void FActiveSound::GetConcurrencyHandles(TArray<FConcurrencyHandle> & OutConcurrencyHandles) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311751)

Комментарий исходника

```
Gets the sound concurrency handles applicable to this sound instance
```

<a id="sym-1364513"></a>

## FActiveSound::GetConcurrencyFadeDuration

Source/Runtime/Engine/Public/ActiveSound.h, строка 787 · prototype

```
bool FActiveSound::GetConcurrencyFadeDuration(float & OutFadeDuration) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311752)

<a id="sym-1364514"></a>

## FActiveSound::OcclusionTraceDone

Source/Runtime/Engine/Public/ActiveSound.h, строка 790 · prototype

```
void FActiveSound::OcclusionTraceDone(const FTraceHandle & TraceHandle,FTraceDatum & TraceDatum)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311765)

Комментарий исходника

```
Delegate callback function when an async occlusion trace completes
```

<a id="sym-1364515"></a>

## FActiveSound::ParseAttenuation

Source/Runtime/Engine/Public/ActiveSound.h, строка 793 · prototype

```
void FActiveSound::ParseAttenuation(FSoundParseParameters & OutParseParams,int32 ListenerIndex,const FSoundAttenuationSettings & InAttenuationSettings)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311782)

Комментарий исходника

```
Applies the active sound's attenuation settings to the input parse params using the given listener
```

<a id="sym-1364516"></a>

## FActiveSound::GetAlwaysPlay

Source/Runtime/Engine/Public/ActiveSound.h, строка 796 · prototype

```
bool FActiveSound::GetAlwaysPlay() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311778)

Комментарий исходника

```
Returns whether or not sound or any active wave instances it manages are set to always play
```

<a id="sym-1364517"></a>

## FActiveSound::GetHighestPriority

Source/Runtime/Engine/Public/ActiveSound.h, строка 801 · prototype

```
float FActiveSound::GetHighestPriority(bool bIgnoreAlwaysPlay=false) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311779)

Комментарий исходника

```
Returns the highest effective priority of the child wave instances. If bIgnoreAlwaysPlay set to true, gives highest
priority disregarding always play priority override.
```

<a id="sym-1364518"></a>

## FActiveSound::SetSubmixSend

Source/Runtime/Engine/Public/ActiveSound.h, строка 804 · prototype

```
void FActiveSound::SetSubmixSend(const FSoundSubmixSendInfo & SubmixSendInfo)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311737)

Комментарий исходника

```
Sets the amount of audio from this active sound to send to the submix.
```

<a id="sym-1364519"></a>

## FActiveSound::SetSourceBusSend

Source/Runtime/Engine/Public/ActiveSound.h, строка 807 · prototype

```
void FActiveSound::SetSourceBusSend(EBusSendType BusSendType,const FSoundSourceBusSendInfo & SourceBusSendInfo)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311738)

Комментарий исходника

```
Sets the amount of audio from this active sound to send to the source bus.
```

<a id="sym-1364520"></a>

## FActiveSound::UpdateAttenuation

Source/Runtime/Engine/Public/ActiveSound.h, строка 810 · prototype

```
void FActiveSound::UpdateAttenuation(float DeltaTime,FSoundParseParameters & ParseParams,int32 ListenerIndex,const FSoundAttenuationSettings * SettingsAttenuationNode=nullptr)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311783)

Комментарий исходника

```
Updates the active sound's attenuation settings to the input parse params using the given listener
```

<a id="sym-1364521"></a>

## FActiveSound::UpdateFocusData

Source/Runtime/Engine/Public/ActiveSound.h, строка 813 · prototype

```
void FActiveSound::UpdateFocusData(float DeltaTime,const FAttenuationListenerData & ListenerData,FAttenuationFocusData * OutFocusData=nullptr)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311780)

Комментарий исходника

```
Updates the provided focus data using the local
```

<a id="sym-1364522"></a>

## FActiveSound::AddVolumeSubmixSends

Source/Runtime/Engine/Public/ActiveSound.h, строка 816 · prototype

```
void FActiveSound::AddVolumeSubmixSends(FSoundParseParameters & ParseParams,EAudioVolumeLocationState LocationState)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311781)

Комментарий исходника

```
Apply the submix sends to our parse params as appropriate
```

<a id="sym-1364523"></a>

## FActiveSound::CacheClosestListener

Source/Runtime/Engine/Public/ActiveSound.h, строка 833 · prototype

```
void FActiveSound::CacheClosestListener() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311755)

<a id="sym-1364524"></a>

## FActiveSound::MarkPendingDestroy

Source/Runtime/Engine/Public/ActiveSound.h, строка 842 · prototype

```
void FActiveSound::MarkPendingDestroy(bool bDestroyNow)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311760)

Комментарий исходника

```
Marks the active sound as pending delete and begins termination of internal resources.
Only to be called from the owning audio device.
```

<a id="sym-1364525"></a>

## FActiveSound::IsStopping

Source/Runtime/Engine/Public/ActiveSound.h, строка 845 · function

```
bool FActiveSound::IsStopping() const
```

AST · строки 845–845

```
845 Возвращает bIsStopping
```

<a id="sym-1364526"></a>

## FActiveSound::UpdateStoppingSources

Source/Runtime/Engine/Public/ActiveSound.h, строка 848 · prototype

```
bool FActiveSound::UpdateStoppingSources(uint64 CurrentTick,bool bEnsureStopped)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311762)

Комментарий исходника

```
Called when an active sound has been stopped but needs to update it's stopping sounds. Returns true when stopping sources have finished stopping.
```

<a id="sym-1364527"></a>

## FActiveSound::UpdateConcurrencyVolumeScalars

Source/Runtime/Engine/Public/ActiveSound.h, строка 851 · prototype

```
void FActiveSound::UpdateConcurrencyVolumeScalars(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311775)

Комментарий исходника

```
Updates ramping concurrency volume scalars
```

<a id="sym-1364528"></a>

## FActiveSound::CheckOcclusion

Source/Runtime/Engine/Public/ActiveSound.h, строка 859 · prototype

```
void FActiveSound::CheckOcclusion(const FVector ListenerLocation,const FVector SoundLocation,const FSoundAttenuationSettings * AttenuationSettingsPtr)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311767)

Комментарий исходника

```
if OcclusionCheckInterval >= 0.0, periodically checks if the sound has become (un)occluded during playback
When the interval is < 0.0, perform the initial occlusion check, but do not retest occlusion.
@param ListenerLocation - location of the closest listener to the sound
@param SoundLocation - location of the sound
@param AttenuationSettingsPtr - Attenuation settings used (subject to various overrides)
```

<a id="sym-1364529"></a>

## FActiveSound::GatherInteriorData

Source/Runtime/Engine/Public/ActiveSound.h, строка 862 · prototype

```
void FActiveSound::GatherInteriorData(FSoundParseParameters & ParseParams)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311769)

Комментарий исходника

```
Gather the interior settings needed for the sound
```

<a id="sym-1364530"></a>

## FActiveSound::HandleInteriorVolumes

Source/Runtime/Engine/Public/ActiveSound.h, строка 865 · prototype

```
void FActiveSound::HandleInteriorVolumes(FSoundParseParameters & ParseParams)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311770)

Комментарий исходника

```
Apply the interior settings to the ambient sound as appropriate
```

<a id="sym-1364531"></a>

## FActiveSound::GetAttenuationFrequency

Source/Runtime/Engine/Public/ActiveSound.h, строка 868 · prototype

```
float FActiveSound::GetAttenuationFrequency(const FSoundAttenuationSettings * InSettings,const FAttenuationListenerData & ListenerData,const FVector2D & FrequencyRange,const FRuntimeFloatCurve & CustomCurve)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311777)

Комментарий исходника

```
Helper function which retrieves attenuation frequency value for HPF and LPF distance-based filtering.
```

<a id="sym-1364532"></a>

## IActiveSoundUpdateInterface::GatherInteriorData

Source/Runtime/Engine/Public/ActiveSoundUpdateInterface.h, строка 32 · function

```
void IActiveSoundUpdateInterface::GatherInteriorData(const FActiveSound & ActiveSound,FSoundParseParameters & ParseParams)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1364533"></a>

## IActiveSoundUpdateInterface::ApplyInteriorSettings

Source/Runtime/Engine/Public/ActiveSoundUpdateInterface.h, строка 41 · function

```
void IActiveSoundUpdateInterface::ApplyInteriorSettings(const FActiveSound & ActiveSound,FSoundParseParameters & ParseParams)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1364534"></a>

## IActiveSoundUpdateInterface::SubsystemsAdjustParseParams

Source/Runtime/Engine/Public/ActiveSoundUpdateInterface.h, строка 57 · function

```
void IActiveSoundUpdateInterface::SubsystemsAdjustParseParams(const FActiveSound & ActiveSound,FSoundParseParameters & ParseParams)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1364535"></a>

## IActiveSoundUpdateInterface::NotifyActiveSoundOwner

Source/Runtime/Engine/Public/ActiveSoundUpdateInterface.h, строка 68 · function

```
void IActiveSoundUpdateInterface::NotifyActiveSoundOwner(FActiveSound & ActiveSound,const UObject * Owner)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1364536"></a>

## IActiveSoundUpdateInterface::NotifyActiveSoundCreated

Source/Runtime/Engine/Public/ActiveSoundUpdateInterface.h, строка 80 · function

```
void IActiveSoundUpdateInterface::NotifyActiveSoundCreated(FActiveSound & ActiveSound)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1364537"></a>

## IActiveSoundUpdateInterface::NotifyActiveSoundDeleting

Source/Runtime/Engine/Public/ActiveSoundUpdateInterface.h, строка 90 · function

```
void IActiveSoundUpdateInterface::NotifyActiveSoundDeleting(const FActiveSound & ActiveSound)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1364538"></a>

## IActiveSoundUpdateInterface::NotifyVirtualizedSoundCreated

Source/Runtime/Engine/Public/ActiveSoundUpdateInterface.h, строка 102 · function

```
void IActiveSoundUpdateInterface::NotifyVirtualizedSoundCreated(FActiveSound & ActiveSound)
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1364539"></a>

## IActiveSoundUpdateInterface::NotifyVirtualizedSoundDeleting

Source/Runtime/Engine/Public/ActiveSoundUpdateInterface.h, строка 112 · function

```
void IActiveSoundUpdateInterface::NotifyVirtualizedSoundDeleting(const FActiveSound & ActiveSound)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-1364540"></a>

## IActiveSoundUpdateInterface::OnNotifyAddActiveSound

Source/Runtime/Engine/Public/ActiveSoundUpdateInterface.h, строка 116 · function

```
void IActiveSoundUpdateInterface::OnNotifyAddActiveSound(FActiveSound & ActiveSound)
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1364541"></a>

## IActiveSoundUpdateInterface::OnNotifyPendingDelete

Source/Runtime/Engine/Public/ActiveSoundUpdateInterface.h, строка 119 · function

```
void IActiveSoundUpdateInterface::OnNotifyPendingDelete(const FActiveSound & ActiveSound)
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-1364542"></a>

## FActorDeferredScriptManager::Get

Source/Runtime/Engine/Public/ActorDeferredScriptManager.h, строка 17 · prototype

```
FActorDeferredScriptManager & FActorDeferredScriptManager::Get()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312217)

<a id="sym-1364543"></a>

## FActorDeferredScriptManager::Shutdown

Source/Runtime/Engine/Public/ActorDeferredScriptManager.h, строка 22 · prototype

```
void FActorDeferredScriptManager::Shutdown()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312218)

Комментарий исходника

```
Cancel any pending work and blocks until it is safe to shut down.
```

<a id="sym-1364544"></a>

## FActorDeferredScriptManager::GetStaticAssetTypeName

Source/Runtime/Engine/Public/ActorDeferredScriptManager.h, строка 25 · prototype

```
FName FActorDeferredScriptManager::GetStaticAssetTypeName()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312220)

Комментарий исходника

```
Get the name of the asset type this compiler handles
```

<a id="sym-1364545"></a>

## FActorDeferredScriptManager::FinishAllCompilation

Source/Runtime/Engine/Public/ActorDeferredScriptManager.h, строка 30 · function

```
void FActorDeferredScriptManager::FinishAllCompilation()
```

Передаёт управление ProcessAsyncTasks с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает ProcessAsyncTasks(false)
```

<a id="sym-1364546"></a>

## FActorDeferredScriptManager::AddActor

Source/Runtime/Engine/Public/ActorDeferredScriptManager.h, строка 38 · prototype

```
void FActorDeferredScriptManager::AddActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312223)

Комментарий исходника

```
Add an actor for the manager to run the construction of once dependent asset compilation are done (i.e Static Mesh)
```

<a id="sym-1364547"></a>

## FActorDeferredScriptManager::FActorDeferredScriptManager

Source/Runtime/Engine/Public/ActorDeferredScriptManager.h, строка 43 · prototype

```
FActorDeferredScriptManager::FActorDeferredScriptManager()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312219)

<a id="sym-1364548"></a>

## FActorDeferredScriptManager::GetAssetTypeName

Source/Runtime/Engine/Public/ActorDeferredScriptManager.h, строка 45 · prototype

```
FName FActorDeferredScriptManager::GetAssetTypeName() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312224)

<a id="sym-1364549"></a>

## FActorDeferredScriptManager::GetAssetNameFormat

Source/Runtime/Engine/Public/ActorDeferredScriptManager.h, строка 46 · prototype

```
FTextFormat FActorDeferredScriptManager::GetAssetNameFormat() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312225)

<a id="sym-1364550"></a>

## FActorDeferredScriptManager::GetDependentTypeNames

Source/Runtime/Engine/Public/ActorDeferredScriptManager.h, строка 47 · prototype

```
TArrayView<FName> FActorDeferredScriptManager::GetDependentTypeNames() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312226)

<a id="sym-1364551"></a>

## FActorDeferredScriptManager::GetNumRemainingAssets

Source/Runtime/Engine/Public/ActorDeferredScriptManager.h, строка 48 · prototype

```
int32 FActorDeferredScriptManager::GetNumRemainingAssets() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312227)

<a id="sym-1364552"></a>

## FActorDeferredScriptManager::ProcessAsyncTasks

Source/Runtime/Engine/Public/ActorDeferredScriptManager.h, строка 49 · prototype

```
void FActorDeferredScriptManager::ProcessAsyncTasks(bool bLimitExecutionTime=false)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312230)

<a id="sym-1364553"></a>

## FActorDeferredScriptManager::UpdateCompilationNotification

Source/Runtime/Engine/Public/ActorDeferredScriptManager.h, строка 51 · prototype

```
void FActorDeferredScriptManager::UpdateCompilationNotification()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312232)

<a id="sym-1364554"></a>

## FActorDeferredScriptManager::OnAssetPostCompile

Source/Runtime/Engine/Public/ActorDeferredScriptManager.h, строка 53 · prototype

```
void FActorDeferredScriptManager::OnAssetPostCompile(const TArray<FAssetCompileData> & CompiledAssets)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312228)

<a id="sym-1364555"></a>

## FActorDeferredScriptManager::OnWorldCleanup

Source/Runtime/Engine/Public/ActorDeferredScriptManager.h, строка 54 · prototype

```
void FActorDeferredScriptManager::OnWorldCleanup(class UWorld * InWorld,bool bInSessionEnded,bool bInCleanupResources)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312221)

<a id="sym-1364556"></a>

## FActorDeferredScriptManager::EnsureEventRegistered

Source/Runtime/Engine/Public/ActorDeferredScriptManager.h, строка 56 · prototype

```
void FActorDeferredScriptManager::EnsureEventRegistered()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312229)

<a id="sym-1364557"></a>

## FScopedActorEditorContextFromActor::FScopedActorEditorContextFromActor

Source/Runtime/Engine/Public/ActorEditorContext/ScopedActorEditorContextFromActor.h, строка 17 · prototype

```
FScopedActorEditorContextFromActor::FScopedActorEditorContextFromActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312347)

<a id="sym-1364558"></a>

## FScopedActorEditorContextFromActor::~FScopedActorEditorContextFromActor

Source/Runtime/Engine/Public/ActorEditorContext/ScopedActorEditorContextFromActor.h, строка 18 · prototype

```
FScopedActorEditorContextFromActor::~FScopedActorEditorContextFromActor()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312348)

<a id="sym-1364559"></a>

## FScopedActorEditorContextSetExternalDataLayerAsset::FScopedActorEditorContextSetExternalDataLayerAsset

Source/Runtime/Engine/Public/ActorEditorContext/ScopedActorEditorContextSetExternalDataLayerAsset.h, строка 17 · prototype

```
FScopedActorEditorContextSetExternalDataLayerAsset::FScopedActorEditorContextSetExternalDataLayerAsset(const UExternalDataLayerAsset * InExternalDataLayerAsset)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312349)

<a id="sym-1364560"></a>

## FScopedActorEditorContextSetExternalDataLayerAsset::~FScopedActorEditorContextSetExternalDataLayerAsset

Source/Runtime/Engine/Public/ActorEditorContext/ScopedActorEditorContextSetExternalDataLayerAsset.h, строка 18 · prototype

```
FScopedActorEditorContextSetExternalDataLayerAsset::~FScopedActorEditorContextSetExternalDataLayerAsset()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312350)

<a id="sym-1364561"></a>

## FActorEditorUtils::IsABuilderBrush

Source/Runtime/Engine/Public/ActorEditorUtils.h, строка 17 · prototype

```
bool FActorEditorUtils::IsABuilderBrush(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312351)

Комментарий исходника

```
Return whether this actor is a builder brush or not.

@return true if this actor is a builder brush, false otherwise
```

<a id="sym-1364562"></a>

## FActorEditorUtils::IsABrush

Source/Runtime/Engine/Public/ActorEditorUtils.h, строка 24 · prototype

```
bool FActorEditorUtils::IsABrush(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312352)

Комментарий исходника

```
Return whether this actor is an ABrush or not.

@return true if this actor is an ABrush, false otherwise.
```

<a id="sym-1364563"></a>

## FActorEditorUtils::IsAPreviewOrInactiveActor

Source/Runtime/Engine/Public/ActorEditorUtils.h, строка 31 · prototype

```
bool FActorEditorUtils::IsAPreviewOrInactiveActor(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312353)

Комментарий исходника

```
Return whether this actor is a preview actor or not.

@return true if this actor is a preview actor, false otherwise
```

<a id="sym-1364564"></a>

## FActorEditorUtils::GetEditableComponents

Source/Runtime/Engine/Public/ActorEditorUtils.h, строка 39 · prototype

```
void FActorEditorUtils::GetEditableComponents(const AActor * InActor,TArray<UActorComponent * > & OutEditableComponents)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312354)

Комментарий исходника

```
Gets a list of components, from an actor, which can be externally modified.  Editable components have properties visible when viewing their owner actor in a details view

@param InActor		The actor to get components from
@param OutEditableComponents The populated list of editable components on InActor
```

<a id="sym-1364565"></a>

## FActorEditorUtils::TraverseActorTree_ParentFirst

Source/Runtime/Engine/Public/ActorEditorUtils.h, строка 49 · prototype

```
bool FActorEditorUtils::TraverseActorTree_ParentFirst(AActor * InActor,TFunctionRef<bool (AActor *)> InPredicate,bool bIncludeThisActor=true)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312355)

Комментарий исходника

```
Traverse an actor sub-tree (defined by attached children), parent first.

@param InActor				The Actor to traverse. InPredicate is only invoked for this actor where bIncludeThisActor is true
@param InPredicate			Predicate to call for each actor of the traversal. Return true to continue, false to terminate the traversal
@param bIncludeThisActor		True to include this actor in the traversal, false otherwise
@return true on expected completion, false where the client prematurely terminated the traversal
```

<a id="sym-1364566"></a>

## FActorEditorUtils::TraverseActorTree_ChildFirst

Source/Runtime/Engine/Public/ActorEditorUtils.h, строка 59 · prototype

```
bool FActorEditorUtils::TraverseActorTree_ChildFirst(AActor * InActor,TFunctionRef<bool (AActor *)> InPredicate,bool bIncludeThisActor=true)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312356)

Комментарий исходника

```
Traverse an actor sub-tree (defined by attached children), child first.

@param InActor				The Actor to traverse. InPredicate is only invoked for this actor where bIncludeThisActor is true
@param InPredicate			Predicate to call for each actor of the traversal. Return true to continue, false to terminate the traversal
@param bIncludeThisActor		True to include this actor in the traversal, false otherwise
@return true on expected completion, false where the client prematurely terminated the traversal
```

<a id="sym-1364567"></a>

## FActorEditorUtils::ValidateActorName

Source/Runtime/Engine/Public/ActorEditorUtils.h, строка 68 · prototype

```
bool FActorEditorUtils::ValidateActorName(const FText & InName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312357)

Комментарий исходника

```
Validates that a name is suitable for an actor

@param InName			The proposed actor name
@param OutErrorMessage	Any error messages generated as a result of validation
@return true if the actor name is valid, false if not.
```

<a id="sym-1364568"></a>

## FActorEditorUtils::ValidateActorLabel

Source/Runtime/Engine/Public/ActorEditorUtils.h, строка 77 · prototype

```
bool FActorEditorUtils::ValidateActorLabel(FStringView InName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312358)

Комментарий исходника

```
Validates that a name is suitable for an actor

@param InName			The proposed actor name
@param OutErrorMessage	Any error messages generated as a result of validation
@return true if the actor name is valid, false if not.
```

<a id="sym-1364569"></a>

## FActorEditorUtils::IsActorDisplayable

Source/Runtime/Engine/Public/ActorEditorUtils.h, строка 86 · prototype

```
bool FActorEditorUtils::IsActorDisplayable(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312359)

Комментарий исходника

```
Return whether this actor is displayable in common UI (i.e. SceneOutliner), checks for things like
validity, if it is a BuilderBrush, etc.

@return true if this actor is displayable in common UI
```

<a id="sym-1364570"></a>

## UActorFolder::Create

Source/Runtime/Engine/Public/ActorFolder.h, строка 27 · prototype

```
UE_INTERNAL UActorFolder * UActorFolder::Create(ULevel * InOuter,const FString & InFolderLabel,UActorFolder * InParent)
```

Комментарий исходника

```
Helper that creates a new UActorFolder
```

<a id="sym-1364571"></a>

## UActorFolder::GetAssetRegistryInfoFromPackage

Source/Runtime/Engine/Public/ActorFolder.h, строка 30 · prototype

```
UE_INTERNAL FActorFolderDesc UActorFolder::GetAssetRegistryInfoFromPackage(FName PackageName)
```

Комментарий исходника

```
Returns actor folder info stored in its package
```

<a id="sym-1364572"></a>

## UActorFolder::IsAsset

Source/Runtime/Engine/Public/ActorFolder.h, строка 33 · prototype

```
UE_INTERNAL bool UActorFolder::IsAsset() const
```

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-1364573"></a>

## UActorFolder::GetAssetRegistryTags

Source/Runtime/Engine/Public/ActorFolder.h, строка 34 · prototype

```
UE_INTERNAL void UActorFolder::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1364574"></a>

## UActorFolder::PostLoad

Source/Runtime/Engine/Public/ActorFolder.h, строка 35 · prototype

```
UE_INTERNAL void UActorFolder::PostLoad()
```

Реализация для этой записи пока не установлена.

<a id="sym-1364575"></a>

## UActorFolder::SetParent

Source/Runtime/Engine/Public/ActorFolder.h, строка 38 · prototype

```
UE_INTERNAL void UActorFolder::SetParent(UActorFolder * InParent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1364576"></a>

## UActorFolder::GetParent

Source/Runtime/Engine/Public/ActorFolder.h, строка 39 · prototype

```
UE_INTERNAL UActorFolder * UActorFolder::GetParent(bool bSkipDeleted=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1364577"></a>

## UActorFolder::SetLabel

Source/Runtime/Engine/Public/ActorFolder.h, строка 41 · prototype

```
UE_INTERNAL void UActorFolder::SetLabel(const FString & InFolderLabel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1364578"></a>

## UActorFolder::GetLabel

Source/Runtime/Engine/Public/ActorFolder.h, строка 42 · function

```
UE_INTERNAL const FString & UActorFolder::GetLabel() const
```

Границы Ctags · строки 42–42

```
42 Возвращает FolderLabel
```

<a id="sym-1364579"></a>

## UActorFolder::SetIsInitiallyExpanded

Source/Runtime/Engine/Public/ActorFolder.h, строка 45 · prototype

```
UE_INTERNAL void UActorFolder::SetIsInitiallyExpanded(bool bInFolderInitiallyExpanded)
```

Комментарий исходника

```
Control whether the folder is initially expanded or not
```

<a id="sym-1364580"></a>

## UActorFolder::IsInitiallyExpanded

Source/Runtime/Engine/Public/ActorFolder.h, строка 46 · function

```
UE_INTERNAL bool UActorFolder::IsInitiallyExpanded() const
```

AST · строки 46–46

```
46 Возвращает bFolderInitiallyExpanded
```

<a id="sym-1364581"></a>

## UActorFolder::GetGuid

Source/Runtime/Engine/Public/ActorFolder.h, строка 48 · function

```
UE_INTERNAL const FGuid & UActorFolder::GetGuid() const
```

Границы Ctags · строки 48–48

```
48 Возвращает FolderGuid
```

<a id="sym-1364582"></a>

## UActorFolder::GetPath

Source/Runtime/Engine/Public/ActorFolder.h, строка 49 · prototype

```
UE_INTERNAL FName UActorFolder::GetPath() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 165](symbols-1313.md#sym-1312368)

<a id="sym-1364583"></a>

## UActorFolder::GetDisplayName

Source/Runtime/Engine/Public/ActorFolder.h, строка 50 · prototype

```
UE_INTERNAL FString UActorFolder::GetDisplayName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1364584"></a>

## UActorFolder::MarkAsDeleted

Source/Runtime/Engine/Public/ActorFolder.h, строка 52 · prototype

```
UE_INTERNAL void UActorFolder::MarkAsDeleted()
```

Реализация для этой записи пока не установлена.

<a id="sym-1364585"></a>

## UActorFolder::IsMarkedAsDeleted

Source/Runtime/Engine/Public/ActorFolder.h, строка 53 · function

```
UE_INTERNAL bool UActorFolder::IsMarkedAsDeleted() const
```

AST · строки 53–53

```
53 Возвращает bIsDeleted
```

<a id="sym-1364586"></a>

## UActorFolder::IsValid

Source/Runtime/Engine/Public/ActorFolder.h, строка 56 · function

```
UE_INTERNAL bool UActorFolder::IsValid() const
```

AST с фрагментами · строки 56–61

```
58 Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS return
59 Операция — !IsMarkedAsDeleted()
60 Операция — PRAGMA_ENABLE_INTERNAL_WARNINGS
```

<a id="sym-1364587"></a>

## UActorFolder::Fixup

Source/Runtime/Engine/Public/ActorFolder.h, строка 64 · prototype

```
UE_INTERNAL void UActorFolder::Fixup()
```

Комментарий исходника

```
Remaps parent folder to the first parent folder not marked as deleted
```

<a id="sym-1364588"></a>

## UActorFolder::FixupParentFolder

Source/Runtime/Engine/Public/ActorFolder.h, строка 66 · prototype

```
UE_INTERNAL void UActorFolder::FixupParentFolder()
```

Комментарий исходника

```
Detects and clears invalid parent folder
```

<a id="sym-1364589"></a>

## UActorFolder::GetFolder

Source/Runtime/Engine/Public/ActorFolder.h, строка 68 · prototype

```
UE_INTERNAL FFolder UActorFolder::GetFolder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1364590"></a>

## UActorFolder::SetPackageExternal

Source/Runtime/Engine/Public/ActorFolder.h, строка 75 · prototype

```
UE_INTERNAL void UActorFolder::SetPackageExternal(bool bExternal,bool bShouldDirty=true)
```

Комментарий исходника

```
Set the folder packaging mode.
@param bExternal will set the folder packaging mode to external if true, to internal otherwise
@param bShouldDirty should dirty or not the level package
```

<a id="sym-1364591"></a>

## UActorFolder::GetPathInternal

Source/Runtime/Engine/Public/ActorFolder.h, строка 78 · prototype

```
FName UActorFolder::GetPathInternal(UActorFolder * InSkipFolder) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312376)

<a id="sym-1364592"></a>

## FActorFolderDesc::FActorFolderDesc

Source/Runtime/Engine/Public/ActorFolderDesc.h, строка 14 · prototype

```
FActorFolderDesc::FActorFolderDesc()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312381)

<a id="sym-1364593"></a>

## FActorFolderDesc::GetParentFolderGuid

Source/Runtime/Engine/Public/ActorFolderDesc.h, строка 15 · function

```
const FGuid & FActorFolderDesc::GetParentFolderGuid() const
```

Границы Ctags · строки 15–15

```
15 Возвращает ParentFolderGuid
```

<a id="sym-1364594"></a>

## FActorFolderDesc::GetFolderGuid

Source/Runtime/Engine/Public/ActorFolderDesc.h, строка 16 · function

```
const FGuid & FActorFolderDesc::GetFolderGuid() const
```

Границы Ctags · строки 16–16

```
16 Возвращает FolderGuid
```

<a id="sym-1364595"></a>

## FActorFolderDesc::GetFolderLabel

Source/Runtime/Engine/Public/ActorFolderDesc.h, строка 17 · function

```
const FString & FActorFolderDesc::GetFolderLabel() const
```

Границы Ctags · строки 17–17

```
17 Возвращает FolderLabel
```

<a id="sym-1364596"></a>

## FActorFolderDesc::IsFolderInitiallyExpanded

Source/Runtime/Engine/Public/ActorFolderDesc.h, строка 18 · function

```
bool FActorFolderDesc::IsFolderInitiallyExpanded() const
```

AST · строки 18–18

```
18 Возвращает bFolderInitiallyExpanded
```

<a id="sym-1364597"></a>

## FActorFolderDesc::IsFolderDeleted

Source/Runtime/Engine/Public/ActorFolderDesc.h, строка 19 · function

```
bool FActorFolderDesc::IsFolderDeleted() const
```

AST · строки 19–19

```
19 Возвращает bFolderIsDeleted
```

<a id="sym-1364598"></a>

## FActorFolderDesc::GetOuterPackageName

Source/Runtime/Engine/Public/ActorFolderDesc.h, строка 20 · function

```
FString FActorFolderDesc::GetOuterPackageName() const
```

AST · строки 20–20

```
20 Возвращает OuterPackageName
```

<a id="sym-1364599"></a>

## FActorFolderDesc::GetDisplayName

Source/Runtime/Engine/Public/ActorFolderDesc.h, строка 21 · prototype

```
FString FActorFolderDesc::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312382)

<a id="sym-1364600"></a>

## FActorFolderDesc::GetPath

Source/Runtime/Engine/Public/ActorFolderDesc.h, строка 22 · prototype

```
FString FActorFolderDesc::GetPath() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312383)

<a id="sym-1364601"></a>

## FActorFolderDescsContext::FActorFolderDescsContext

Source/Runtime/Engine/Public/ActorFolderDesc.h, строка 38 · prototype

```
FActorFolderDescsContext::FActorFolderDescsContext(const FActorFolderDesc & InActorFolderDesc)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312384)

<a id="sym-1364602"></a>

## FActorFolderDescsContext::GetActorFolderDesc

Source/Runtime/Engine/Public/ActorFolderDesc.h, строка 39 · prototype

```
const FActorFolderDesc * FActorFolderDescsContext::GetActorFolderDesc(const FGuid & InFolderGuid)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312385)

<a id="sym-1364603"></a>

## FActorFolderDescsContext::GetParentActorFolderDesc

Source/Runtime/Engine/Public/ActorFolderDesc.h, строка 40 · prototype

```
const FActorFolderDesc * FActorFolderDescsContext::GetParentActorFolderDesc(const FActorFolderDesc & InActorFolderDesc)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312386)

<a id="sym-1364604"></a>

## __anon4e3cf6850102

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 17 · function

```
__anon4e3cf6850102(APartitionActor*)
```

Лямбда AST · строки 17–17

```
17 Захват лямбды — []
17 Пустое тело функции.
```

<a id="sym-1364605"></a>

## FActorPartitionGetParams::FActorPartitionGetParams

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 24 · prototype

```
FActorPartitionGetParams::FActorPartitionGetParams(const TSubclassOf<APartitionActor> & InActorClass,bool bInCreate,ULevel * InLevelHint,const FVector & InLocationHint,uint32 InGridSize=0,const FGuid & InGuidHint=FGuid (),bool bInBoundsSearch=true,TFunctionRef<void (APartitionActor *)> InActorCreated=DefaultPartitionActorCreated)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312390)

<a id="sym-1364606"></a>

## FActorPartitionIdentifier::FActorPartitionIdentifier

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 57 · function

```
FActorPartitionIdentifier::FActorPartitionIdentifier(UClass * InClass,const FGuid & InGridGuid,const uint32 & InContextHash)
```

AST · строки 57–61

```
58 Инициализирует — : Class(InClass) , GridGuid(InGridGuid) , ContextHash(InContextHash)
61 Пустое тело функции.
```

<a id="sym-1364607"></a>

## FActorPartitionIdentifier::operator ==

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 63 · function

```
bool FActorPartitionIdentifier::operator ==(const FActorPartitionIdentifier & Other) const
```

AST · строки 63–63

```
63 Возвращает Class == Other.Class && GridGuid == Other.GridGuid && ContextHash == Other.ContextHash
```

<a id="sym-1364608"></a>

## GetTypeHash

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 65 · function

```
uint32 GetTypeHash(const FActorPartitionIdentifier & Id)
```

AST · строки 65–68

```
67 Возвращает GetTypeHash(Id.Class.Get()->GetName()) ^ GetTypeHash(Id.GridGuid) ^ GetTypeHash(Id.ContextHash)
```

<a id="sym-1364609"></a>

## FActorPartitionIdentifier::GetClass

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 70 · function

```
const TSubclassOf<APartitionActor> & FActorPartitionIdentifier::GetClass() const
```

Границы Ctags · строки 70–70

```
70 Возвращает Class
```

<a id="sym-1364610"></a>

## FActorPartitionIdentifier::GetGridGuid

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 71 · function

```
const FGuid & FActorPartitionIdentifier::GetGridGuid() const
```

Границы Ctags · строки 71–71

```
71 Возвращает GridGuid
```

<a id="sym-1364611"></a>

## FActorPartitionIdentifier::GetContextHash

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 72 · function

```
uint32 FActorPartitionIdentifier::GetContextHash() const
```

AST · строки 72–72

```
72 Возвращает ContextHash
```

<a id="sym-1364612"></a>

## UActorPartitionSubsystem::UActorPartitionSubsystem

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 92 · prototype

```
UActorPartitionSubsystem::UActorPartitionSubsystem()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312406)

<a id="sym-1364613"></a>

## UActorPartitionSubsystem::FCellCoord::FCellCoord

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 96 · function

```
UActorPartitionSubsystem::FCellCoord::FCellCoord()
```

AST · строки 96–97

```
97 Пустое тело функции.
```

<a id="sym-1364614"></a>

## UActorPartitionSubsystem::FCellCoord::FCellCoord

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 99 · function

```
UActorPartitionSubsystem::FCellCoord::FCellCoord(int64 InX,int64 InY,int64 InZ,ULevel * InLevel)
```

AST · строки 99–104

```
100 Инициализирует — : X(InX) , Y(InY) , Z(InZ) , Level(InLevel)
104 Пустое тело функции.
```

<a id="sym-1364615"></a>

## UActorPartitionSubsystem::FCellCoord::operator ==

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 111 · function

```
bool UActorPartitionSubsystem::FCellCoord::operator ==(const FCellCoord & Other) const
```

AST · строки 111–114

```
113 Возвращает (X == Other.X) && (Y == Other.Y) && (Z == Other.Z) && (Level == Other.Level)
```

<a id="sym-1364616"></a>

## UActorPartitionSubsystem::GetTypeHash

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 116 · function

```
uint32 UActorPartitionSubsystem::GetTypeHash(const FCellCoord & CellCoord)
```

AST · строки 116–121

```
118 Объявляет — FHashBuilder HashBuilder;
119 Операция — HashBuilder << CellCoord.X << CellCoord.Y << CellCoord.Z << PointerHash(CellCoord.Level)
120 Возвращает HashBuilder.GetHash()
```

<a id="sym-1364617"></a>

## UActorPartitionSubsystem::FCellCoord::GetCellCoord

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 123 · function

```
FCellCoord UActorPartitionSubsystem::FCellCoord::GetCellCoord(FVector InPos,ULevel * InLevel,uint32 InGridSize)
```

AST · строки 123–131

```
125 Возвращает FCellCoord( FMath::FloorToInt(InPos.X / InGridSize), FMath::FloorToInt(InPos.Y / InGridSize), FMath::FloorToInt(InPos.Z / InGridSize), InLevel )
```

<a id="sym-1364618"></a>

## UActorPartitionSubsystem::FCellCoord::GetCellCoord

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 133 · function

```
FCellCoord UActorPartitionSubsystem::FCellCoord::GetCellCoord(FIntPoint InPos,ULevel * InLevel,uint32 InGridSize)
```

AST · строки 133–140

```
135 Объявляет — const int64 GridSize = (int64)InGridSize;
136 Объявляет — const int64 CellCoordX = InPos.X < 0 ? (InPos.X - (GridSize - 1)) / GridSize : InPos.X / GridSize;
137 Объявляет — const int64 CellCoordY = InPos.Y < 0 ? (InPos.Y - (GridSize - 1)) / GridSize : InPos.Y / GridSize;
139 Возвращает FCellCoord(CellCoordX, CellCoordY, 0, InLevel)
```

<a id="sym-1364619"></a>

## UActorPartitionSubsystem::FCellCoord::GetCellBounds

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 142 · function

```
FBox UActorPartitionSubsystem::FCellCoord::GetCellBounds(const FCellCoord & InCellCoord,uint32 InGridSize)
```

AST · строки 142–156

```
144 Возвращает FBox( FVector( static_cast<FVector::FReal>(InCellCoord.X * InGridSize), static_cast<FVector::FReal>(InCellCoord.Y * InGridSize), static_cast<FVector::FReal>(InCellCoord.Z * InGridSize) ), FVector( static_cast<FVector::FReal>(InCellCoord.X * InGridSize + InGridSize), static_cast<FVector::FReal>(InCellCoord.Y * InGridSize + InGridSize), static_cast<FVector::FReal>(InCellCoord.Z * InGridSize + InGridSize) ) )
```

<a id="sym-1364620"></a>

## UActorPartitionSubsystem::GetActor

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 160 · prototype

```
APartitionActor * UActorPartitionSubsystem::GetActor(const FActorPartitionGetParams & GetParam)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312416)

<a id="sym-1364621"></a>

## UActorPartitionSubsystem::GetActor

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 172 · prototype

```
APartitionActor * UActorPartitionSubsystem::GetActor(const TSubclassOf<APartitionActor> & InActorClass,const FCellCoord & InCellCoords,bool bInCreate,const FGuid & InGuid=FGuid (),uint32 InGridSize=0,bool bInBoundsSearch=true,TFunctionRef<void (APartitionActor *)> InActorCreated=DefaultPartitionActorCreated)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312417)

Комментарий исходника

```
Returns a matching actor based on the parameters being provided

@param InActorClass The type of actor we are searching for.
@param InCellCoords The cell coordinate of that actor.
@param bInCreate If the actor doesn't existe should we created it.
@param InGuid Optional, if multiple actors of the same InActorClass exist user can provide Guid id.
@param InGridSize Optional, if not provided the InActorClass CDO will be used to determine GridSize.
@param bInBoundsSearch Optional, if not specified existing actors will be searched in the cell bounds only.
```

<a id="sym-1364622"></a>

## UActorPartitionSubsystem::Initialize

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 174 · prototype

```
void UActorPartitionSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312409)

<a id="sym-1364623"></a>

## UActorPartitionSubsystem::Deinitialize

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 175 · prototype

```
void UActorPartitionSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312410)

<a id="sym-1364624"></a>

## UActorPartitionSubsystem::ForEachRelevantActor

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 177 · prototype

```
void UActorPartitionSubsystem::ForEachRelevantActor(const TSubclassOf<APartitionActor> & InActorClass,const FBox & IntersectionBounds,TFunctionRef<bool (APartitionActor *)> InOperation) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312412)

<a id="sym-1364625"></a>

## UActorPartitionSubsystem::MoveActorToDataLayers

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 183 · prototype

```
bool UActorPartitionSubsystem::MoveActorToDataLayers(APartitionActor * InActor,const TArray<UDataLayerInstance * > & InDataLayerInstances)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312419)

Комментарий исходника

```
Updates the partition actor data layers to match the provided ones.
The partition actor name and its external package will change accordingly.
```

<a id="sym-1364626"></a>

## UActorPartitionSubsystem::IsLevelPartition

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 185 · prototype

```
bool UActorPartitionSubsystem::IsLevelPartition() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312407)

<a id="sym-1364627"></a>

## UActorPartitionSubsystem::DoesSupportWorldType

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 188 · prototype

```
bool UActorPartitionSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312408)

<a id="sym-1364628"></a>

## UActorPartitionSubsystem::GetActor

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 193 · prototype

```
APartitionActor * UActorPartitionSubsystem::GetActor(const FActorPartitionIdentifier & InActorPartitionId,const FCellCoord & InCellCoords,bool bInCreate,uint32 InGridSize,bool bInBoundsSearch,TFunctionRef<void (APartitionActor *)> InActorCreated=DefaultPartitionActorCreated)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312418)

<a id="sym-1364629"></a>

## UActorPartitionSubsystem::OnActorPartitionHashInvalidated

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 195 · prototype

```
void UActorPartitionSubsystem::OnActorPartitionHashInvalidated(const FCellCoord & Hash)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312413)

<a id="sym-1364630"></a>

## UActorPartitionSubsystem::OnWorldPartitionInitialized

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 196 · prototype

```
void UActorPartitionSubsystem::OnWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312411)

<a id="sym-1364631"></a>

## UActorPartitionSubsystem::InitializeActorPartition

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 198 · prototype

```
void UActorPartitionSubsystem::InitializeActorPartition()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312414)

<a id="sym-1364632"></a>

## UActorPartitionSubsystem::UninitializeActorPartition

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 199 · prototype

```
void UActorPartitionSubsystem::UninitializeActorPartition()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312415)

<a id="sym-1364633"></a>

## FBaseActorPartition::FBaseActorPartition

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 215 · function

```
FBaseActorPartition::FBaseActorPartition(UWorld * InWorld)
```

AST · строки 215–215

```
215 Инициализирует — : World(InWorld)
215 Пустое тело функции.
```

<a id="sym-1364634"></a>

## FBaseActorPartition::~FBaseActorPartition

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 216 · prototype

```
FBaseActorPartition::~FBaseActorPartition()
```

Явное объявление · строки 216–216

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364635"></a>

## FBaseActorPartition::GetActorPartitionHash

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 218 · prototype

```
UActorPartitionSubsystem::FCellCoord FBaseActorPartition::GetActorPartitionHash(const FActorPartitionGetParams & GetParams) const
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364636"></a>

## FBaseActorPartition::GetActor

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 219 · prototype

```
APartitionActor * FBaseActorPartition::GetActor(const FActorPartitionIdentifier & InActorPartitionId,bool bInCreate,const UActorPartitionSubsystem::FCellCoord & InCellCoord,uint32 InGridSize,bool bInBoundsSearch,TFunctionRef<void (APartitionActor *)> InActorCreated)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364637"></a>

## FBaseActorPartition::ForEachRelevantActor

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 220 · prototype

```
void FBaseActorPartition::ForEachRelevantActor(const TSubclassOf<APartitionActor> & InActorClass,const FBox & IntersectionBounds,TFunctionRef<bool (APartitionActor *)> InOperation) const
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364638"></a>

## FBaseActorPartition::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 222 · prototype

```
FBaseActorPartition::DECLARE_EVENT_OneParam(FBaseActorPartition,FOnActorPartitionHashInvalidated,const UActorPartitionSubsystem::FCellCoord &)
```

Явное объявление · строки 222–222

```
Объявляет событие. Аргументы объявления — (FBaseActorPartition,FOnActorPartitionHashInvalidated,const UActorPartitionSubsystem::FCellCoord &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1364639"></a>

## FBaseActorPartition::GetOnActorPartitionHashInvalidated

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 223 · function

```
FOnActorPartitionHashInvalidated & FBaseActorPartition::GetOnActorPartitionHashInvalidated()
```

Границы Ctags · строки 223–223

```
223 Возвращает OnActorPartitionHashInvalidated
```

<a id="sym-1364640"></a>

## FActorPartitionGridHelper::ForEachIntersectingCell

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 236 · prototype

```
void FActorPartitionGridHelper::ForEachIntersectingCell(const TSubclassOf<APartitionActor> & InActorClass,const FBox & InBounds,ULevel * InLevel,TFunctionRef<bool (const UActorPartitionSubsystem::FCellCoord &,const FBox &)> InOperation,uint32 InGridSize=0)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312391)

<a id="sym-1364641"></a>

## FActorPartitionGridHelper::ForEachIntersectingCell

Source/Runtime/Engine/Public/ActorPartition/ActorPartitionSubsystem.h, строка 237 · prototype

```
void FActorPartitionGridHelper::ForEachIntersectingCell(const TSubclassOf<APartitionActor> & InActorClass,const FIntRect & InBounds,ULevel * InLevel,TFunctionRef<bool (const UActorPartitionSubsystem::FCellCoord &,const FIntRect &)> InOperation,uint32 InGridSize=0)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312392)

<a id="sym-1364642"></a>

## APartitionActor::APartitionActor

Source/Runtime/Engine/Public/ActorPartition/PartitionActor.h, строка 21 · prototype

```
APartitionActor::APartitionActor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1313.md#sym-1312425)

<a id="sym-1364643"></a>

## APartitionActor::CanChangeIsSpatiallyLoadedFlag

Source/Runtime/Engine/Public/ActorPartition/PartitionActor.h, строка 25 · function

```
bool APartitionActor::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-1364644"></a>

## APartitionActor::CreateClassActorDesc

Source/Runtime/Engine/Public/ActorPartition/PartitionActor.h, строка 26 · prototype

```
TUniquePtr<class FWorldPartitionActorDesc> APartitionActor::CreateClassActorDesc() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312426)

<a id="sym-1364645"></a>

## APartitionActor::GetDefaultGridSize

Source/Runtime/Engine/Public/ActorPartition/PartitionActor.h, строка 27 · prototype

```
uint32 APartitionActor::GetDefaultGridSize(UWorld * InWorld) const
```

Явное объявление · строки 27–27

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1364646"></a>

## APartitionActor::ShouldIncludeGridSizeInLabel

Source/Runtime/Engine/Public/ActorPartition/PartitionActor.h, строка 29 · function

```
bool APartitionActor::ShouldIncludeGridSizeInLabel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-1364647"></a>

## APartitionActor::GetGridGuid

Source/Runtime/Engine/Public/ActorPartition/PartitionActor.h, строка 30 · function

```
FGuid APartitionActor::GetGridGuid() const
```

Возвращает результат FGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает FGuid()
```

<a id="sym-1364648"></a>

## APartitionActor::IsUserManaged

Source/Runtime/Engine/Public/ActorPartition/PartitionActor.h, строка 31 · prototype

```
bool APartitionActor::IsUserManaged() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312427)

<a id="sym-1364649"></a>

## APartitionActor::IsPartitionActorNameAffectedByDataLayers

Source/Runtime/Engine/Public/ActorPartition/PartitionActor.h, строка 34 · function

```
bool APartitionActor::IsPartitionActorNameAffectedByDataLayers() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-1364650"></a>

## APartitionActor::GetGridSize

Source/Runtime/Engine/Public/ActorPartition/PartitionActor.h, строка 38 · prototype

```
uint32 APartitionActor::GetGridSize() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312429)

<a id="sym-1364651"></a>

## APartitionActor::SetGridSize

Source/Runtime/Engine/Public/ActorPartition/PartitionActor.h, строка 39 · prototype

```
void APartitionActor::SetGridSize(uint32 InGridSize)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312430)

<a id="sym-1364652"></a>

## APartitionActor::GetActorName

Source/Runtime/Engine/Public/ActorPartition/PartitionActor.h, строка 47 · prototype

```
FString APartitionActor::GetActorName(UWorld * World,const UClass * Class,const FGuid & GridGuid,const FActorPartitionIdentifier & ActorPartitionId,uint32 GridSize,int32 CellCoordsX,int32 CellCoordsY,int32 CellCoordsZ,uint32 ContextHash)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312431)

<a id="sym-1364653"></a>

## APartitionActor::GetActorName

Source/Runtime/Engine/Public/ActorPartition/PartitionActor.h, строка 49 · prototype

```
FString APartitionActor::GetActorName(UWorld * World,const FActorPartitionIdentifier & ActorPartitionId,uint32 GridSize,int32 CellCoordsX,int32 CellCoordsY,int32 CellCoordsZ)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312432)

<a id="sym-1364654"></a>

## APartitionActor::SetLabelForActor

Source/Runtime/Engine/Public/ActorPartition/PartitionActor.h, строка 50 · prototype

```
void APartitionActor::SetLabelForActor(APartitionActor * PartitionActor,const FActorPartitionIdentifier & ActorPartitionId,uint32 GridSize,int32 CellCoordsX,int32 CellCoordsY,int32 CellCoordsZ)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312433)

<a id="sym-1364655"></a>

## APartitionActor::IsPartitioned

Source/Runtime/Engine/Public/ActorPartition/PartitionActor.h, строка 53 · prototype

```
bool APartitionActor::IsPartitioned(const APartitionActor * Actor)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312434)

<a id="sym-1364656"></a>

## DEFINE_ACTORDESC_TYPE

Source/Runtime/Engine/Public/ActorPartition/PartitionActor.h, строка 56 · prototype

```
DEFINE_ACTORDESC_TYPE(APartitionActor,FPartitionActorDesc)
```

[Одноимённые определения макроса](macros.md#macro-388)

<a id="sym-1364657"></a>

## ActorsReferencesUtils::GetExternalActorReferences

Source/Runtime/Engine/Public/ActorReferencesUtils.h, строка 16 · prototype

```
TArray<AActor * > ActorsReferencesUtils::GetExternalActorReferences(UObject * Root,bool bRecursive=false)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312462)

Комментарий исходника

```
Gather direct references to external actors from the root object.
```

<a id="sym-1364658"></a>

## ActorsReferencesUtils::GetActorReferences

Source/Runtime/Engine/Public/ActorReferencesUtils.h, строка 22 · prototype

```
TArray<AActor * > ActorsReferencesUtils::GetActorReferences(UObject * Root,EObjectFlags RequiredFlags=RF_NoFlags,bool bRecursive=false)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312463)

Комментарий исходника

```
Gather direct references to actors from the root object.
```

<a id="sym-1364659"></a>

## ActorsReferencesUtils::FGetActorReferencesParams::FGetActorReferencesParams

Source/Runtime/Engine/Public/ActorReferencesUtils.h, строка 26 · function

```
ActorsReferencesUtils::FGetActorReferencesParams::FGetActorReferencesParams(UObject * InRoot)
```

AST · строки 26–28

```
27 Инициализирует — : Root(InRoot)
28 Пустое тело функции.
```

<a id="sym-1364660"></a>

## ActorsReferencesUtils::FGetActorReferencesParams::SetRequiredFlags

Source/Runtime/Engine/Public/ActorReferencesUtils.h, строка 34 · function

```
FGetActorReferencesParams & ActorsReferencesUtils::FGetActorReferencesParams::SetRequiredFlags(EObjectFlags InRequiredFlags)
```

Границы Ctags · строки 34–34

```
34 Записывает в RequiredFlags значение InRequiredFlags
34 Возвращает *this
```

<a id="sym-1364661"></a>

## ActorsReferencesUtils::FGetActorReferencesParams::SetRecursive

Source/Runtime/Engine/Public/ActorReferencesUtils.h, строка 35 · function

```
FGetActorReferencesParams & ActorsReferencesUtils::FGetActorReferencesParams::SetRecursive(bool bInRecursive)
```

Границы Ctags · строки 35–35

```
35 Записывает в bRecursive значение bInRecursive
35 Возвращает *this
```

<a id="sym-1364662"></a>

## ActorsReferencesUtils::GetActorReferences

Source/Runtime/Engine/Public/ActorReferencesUtils.h, строка 47 · prototype

```
TArray<FActorReference> ActorsReferencesUtils::GetActorReferences(const FGetActorReferencesParams & InParams)
```

Комментарий исходника

```
Gather references to actors from the root object.
```

<a id="sym-1364663"></a>

## FActorTransactionAnnotation::Create

Source/Runtime/Engine/Public/ActorTransactionAnnotation.h, строка 63 · prototype

```
TSharedRef<FActorTransactionAnnotation> FActorTransactionAnnotation::Create()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312243)

Комментарий исходника

```
Create an empty instance
```

<a id="sym-1364664"></a>

## FActorTransactionAnnotation::Create

Source/Runtime/Engine/Public/ActorTransactionAnnotation.h, строка 66 · prototype

```
TSharedRef<FActorTransactionAnnotation> FActorTransactionAnnotation::Create(const AActor * InActor,const bool InCacheRootComponentData=true)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312244)

Комментарий исходника

```
Create an instance from the given actor, optionally caching root component data
```

<a id="sym-1364665"></a>

## FActorTransactionAnnotation::CreateIfRequired

Source/Runtime/Engine/Public/ActorTransactionAnnotation.h, строка 69 · prototype

```
TSharedPtr<FActorTransactionAnnotation> FActorTransactionAnnotation::CreateIfRequired(const AActor * InActor,const bool InCacheRootComponentData=true)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312245)

Комментарий исходника

```
Create an instance from the given actor if required (UActorTransactionAnnotation::HasInstanceData would return true), optionally caching root component data
```

<a id="sym-1364666"></a>

## FActorTransactionAnnotation::AddReferencedObjects

Source/Runtime/Engine/Public/ActorTransactionAnnotation.h, строка 72 · prototype

```
void FActorTransactionAnnotation::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312248)

Комментарий исходника

```
~ ITransactionObjectAnnotation interface
```

<a id="sym-1364667"></a>

## FActorTransactionAnnotation::Serialize

Source/Runtime/Engine/Public/ActorTransactionAnnotation.h, строка 73 · prototype

```
void FActorTransactionAnnotation::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312249)

<a id="sym-1364668"></a>

## FActorTransactionAnnotation::SupportsAdditionalObjectChanges

Source/Runtime/Engine/Public/ActorTransactionAnnotation.h, строка 74 · function

```
bool FActorTransactionAnnotation::SupportsAdditionalObjectChanges() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-1364669"></a>

## FActorTransactionAnnotation::ComputeAdditionalObjectChanges

Source/Runtime/Engine/Public/ActorTransactionAnnotation.h, строка 75 · prototype

```
void FActorTransactionAnnotation::ComputeAdditionalObjectChanges(const ITransactionObjectAnnotation * OriginalAnnotation,TMap<UObject *,FTransactionObjectChange> & OutAdditionalObjectChanges)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312250)

<a id="sym-1364670"></a>

## FActorTransactionAnnotation::HasInstanceData

Source/Runtime/Engine/Public/ActorTransactionAnnotation.h, строка 77 · prototype

```
bool FActorTransactionAnnotation::HasInstanceData() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312254)

<a id="sym-1364671"></a>

## FActorTransactionAnnotation::FActorTransactionAnnotation

Source/Runtime/Engine/Public/ActorTransactionAnnotation.h, строка 82 · prototype

```
FActorTransactionAnnotation::FActorTransactionAnnotation()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312246)

<a id="sym-1364672"></a>

## FActorTransactionAnnotation::FActorTransactionAnnotation

Source/Runtime/Engine/Public/ActorTransactionAnnotation.h, строка 83 · prototype

```
FActorTransactionAnnotation::FActorTransactionAnnotation(const AActor * InActor,FComponentInstanceDataCache && InComponentInstanceData,const bool InCacheRootComponentData=true)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312247)

<a id="sym-1364673"></a>

## FActorTransactionAnnotation::FDiffableComponentInfo::FDiffableComponentInfo

Source/Runtime/Engine/Public/ActorTransactionAnnotation.h, строка 87 · prototype

```
FActorTransactionAnnotation::FDiffableComponentInfo::FDiffableComponentInfo()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364674"></a>

## FActorTransactionAnnotation::FDiffableComponentInfo::FDiffableComponentInfo

Source/Runtime/Engine/Public/ActorTransactionAnnotation.h, строка 88 · prototype

```
FActorTransactionAnnotation::FDiffableComponentInfo::FDiffableComponentInfo(const UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312242)

<a id="sym-1364675"></a>

## FAlphaBlendArgs::FAlphaBlendArgs

Source/Runtime/Engine/Public/AlphaBlend.h, строка 44 · prototype

```
FAlphaBlendArgs::FAlphaBlendArgs()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312544)

<a id="sym-1364676"></a>

## FAlphaBlendArgs::FAlphaBlendArgs

Source/Runtime/Engine/Public/AlphaBlend.h, строка 45 · prototype

```
FAlphaBlendArgs::FAlphaBlendArgs(float InBlendTime)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312545)

<a id="sym-1364677"></a>

## FAlphaBlendArgs::FAlphaBlendArgs

Source/Runtime/Engine/Public/AlphaBlend.h, строка 46 · prototype

```
FAlphaBlendArgs::FAlphaBlendArgs(const struct FAlphaBlend & InAlphaBlend)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312546)

<a id="sym-1364678"></a>

## FAlphaBlendArgs::Serialize

Source/Runtime/Engine/Public/AlphaBlend.h, строка 49 · prototype

```
bool FAlphaBlendArgs::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312524)

<a id="sym-1364679"></a>

## FAlphaBlendArgs::Serialize

Source/Runtime/Engine/Public/AlphaBlend.h, строка 50 · prototype

```
bool FAlphaBlendArgs::Serialize(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312525)

<a id="sym-1364680"></a>

## FAlphaBlendArgs::PostSerialize

Source/Runtime/Engine/Public/AlphaBlend.h, строка 51 · prototype

```
void FAlphaBlendArgs::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312526)

<a id="sym-1364681"></a>

## FAlphaBlend::FAlphaBlend

Source/Runtime/Engine/Public/AlphaBlend.h, строка 86 · prototype

```
FAlphaBlend::FAlphaBlend(float NewBlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312522)

Комментарий исходника

```
Constructor
```

<a id="sym-1364682"></a>

## FAlphaBlend::FAlphaBlend

Source/Runtime/Engine/Public/AlphaBlend.h, строка 89 · prototype

```
FAlphaBlend::FAlphaBlend(const FAlphaBlend & Other,float NewBlendTime)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312523)

Комментарий исходника

```
Constructor
```

<a id="sym-1364683"></a>

## FAlphaBlend::Serialize

Source/Runtime/Engine/Public/AlphaBlend.h, строка 92 · prototype

```
bool FAlphaBlend::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312527)

<a id="sym-1364684"></a>

## FAlphaBlend::Serialize

Source/Runtime/Engine/Public/AlphaBlend.h, строка 93 · prototype

```
bool FAlphaBlend::Serialize(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312528)

<a id="sym-1364685"></a>

## FAlphaBlend::PostSerialize

Source/Runtime/Engine/Public/AlphaBlend.h, строка 94 · prototype

```
void FAlphaBlend::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312529)

<a id="sym-1364686"></a>

## FAlphaBlend::FAlphaBlend

Source/Runtime/Engine/Public/AlphaBlend.h, строка 98 · prototype

```
FAlphaBlend::FAlphaBlend(const FAlphaBlendArgs & InArgs)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312530)

Комментарий исходника

```
Constructor
```

<a id="sym-1364687"></a>

## FAlphaBlend::SetBlendOption

Source/Runtime/Engine/Public/AlphaBlend.h, строка 101 · prototype

```
void FAlphaBlend::SetBlendOption(EAlphaBlendOption InBlendOption)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312541)

Комментарий исходника

```
Setters - need to refresh cached value
```

<a id="sym-1364688"></a>

## FAlphaBlend::SetCustomCurve

Source/Runtime/Engine/Public/AlphaBlend.h, строка 102 · prototype

```
void FAlphaBlend::SetCustomCurve(UCurveFloat * InCustomCurve)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312542)

<a id="sym-1364689"></a>

## FAlphaBlend::SetBlendTime

Source/Runtime/Engine/Public/AlphaBlend.h, строка 104 · prototype

```
void FAlphaBlend::SetBlendTime(float InBlendTime)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312540)

Комментарий исходника

```
Update transition blend time. This new value will be applied in the next Update.
```

<a id="sym-1364690"></a>

## FAlphaBlend::SetValueRange

Source/Runtime/Engine/Public/AlphaBlend.h, строка 113 · prototype

```
void FAlphaBlend::SetValueRange(float Begin,float Desired)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312537)

Комментарий исходника

```
Sets the range of values to map to the interpolation

@param Begin : this is start value
@param Desired : this is target value 

This can be (0, 1) if you'd like to increase, or it can be (1, 0) if you'd like to get to 0
```

<a id="sym-1364691"></a>

## FAlphaBlend::SetDesiredValue

Source/Runtime/Engine/Public/AlphaBlend.h, строка 116 · prototype

```
void FAlphaBlend::SetDesiredValue(float InDesired)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312538)

Комментарий исходника

```
Sets the final desired value for the blended value
```

<a id="sym-1364692"></a>

## FAlphaBlend::SetAlpha

Source/Runtime/Engine/Public/AlphaBlend.h, строка 119 · prototype

```
void FAlphaBlend::SetAlpha(float InAlpha)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312539)

Комментарий исходника

```
Sets the Lerp alpha value directly. PLEASE NOTE that this modifies the Blended Value right away.
```

<a id="sym-1364693"></a>

## FAlphaBlend::Update

Source/Runtime/Engine/Public/AlphaBlend.h, строка 126 · prototype

```
float FAlphaBlend::Update(float InDeltaTime)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312534)

Комментарий исходника

```
Update interpolation, has to be called once every frame.

@return How much time remains after the blend completed if applicable
e.g. if we have 0.01s left on the blend and update at 30Hz (~0.033s) we would return ~0.023s
```

<a id="sym-1364694"></a>

## FAlphaBlend::IsComplete

Source/Runtime/Engine/Public/AlphaBlend.h, строка 129 · prototype

```
bool FAlphaBlend::IsComplete() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312543)

Комментарий исходника

```
Gets whether or not the blend is complete
```

<a id="sym-1364695"></a>

## FAlphaBlend::GetAlpha

Source/Runtime/Engine/Public/AlphaBlend.h, строка 132 · function

```
float FAlphaBlend::GetAlpha() const
```

AST · строки 132–132

```
132 Возвращает AlphaLerp
```

<a id="sym-1364696"></a>

## FAlphaBlend::GetBlendedValue

Source/Runtime/Engine/Public/AlphaBlend.h, строка 135 · function

```
float FAlphaBlend::GetBlendedValue() const
```

AST · строки 135–135

```
135 Возвращает BlendedValue
```

<a id="sym-1364697"></a>

## FAlphaBlend::GetBlendTime

Source/Runtime/Engine/Public/AlphaBlend.h, строка 138 · function

```
float FAlphaBlend::GetBlendTime() const
```

AST · строки 138–138

```
138 Возвращает BlendTime
```

<a id="sym-1364698"></a>

## FAlphaBlend::GetBlendTimeRemaining

Source/Runtime/Engine/Public/AlphaBlend.h, строка 139 · function

```
float FAlphaBlend::GetBlendTimeRemaining() const
```

AST · строки 139–139

```
139 Возвращает BlendTimeRemaining
```

<a id="sym-1364699"></a>

## FAlphaBlend::GetBlendOption

Source/Runtime/Engine/Public/AlphaBlend.h, строка 140 · function

```
EAlphaBlendOption FAlphaBlend::GetBlendOption() const
```

AST · строки 140–140

```
140 Возвращает BlendOption
```

<a id="sym-1364700"></a>

## FAlphaBlend::GetCustomCurve

Source/Runtime/Engine/Public/AlphaBlend.h, строка 141 · function

```
UCurveFloat * FAlphaBlend::GetCustomCurve() const
```

AST · строки 141–141

```
141 Возвращает CustomCurve
```

<a id="sym-1364701"></a>

## FAlphaBlend::GetBeginValue

Source/Runtime/Engine/Public/AlphaBlend.h, строка 144 · function

```
float FAlphaBlend::GetBeginValue() const
```

AST · строки 144–144

```
144 Возвращает BeginValue
```

<a id="sym-1364702"></a>

## FAlphaBlend::GetDesiredValue

Source/Runtime/Engine/Public/AlphaBlend.h, строка 147 · function

```
float FAlphaBlend::GetDesiredValue() const
```

AST · строки 147–147

```
147 Возвращает DesiredValue
```

<a id="sym-1364703"></a>

## FAlphaBlend::AlphaToBlendOption

Source/Runtime/Engine/Public/AlphaBlend.h, строка 154 · prototype

```
float FAlphaBlend::AlphaToBlendOption(float InAlpha,EAlphaBlendOption InBlendOption,UCurveFloat * InCustomCurve=nullptr)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312536)

Комментарий исходника

```
Converts InAlpha from a linear 0...1 value into the output alpha described by InBlendOption 
 @param InAlpha In linear 0...1 alpha
 @param InBlendOption The type of blend to use
 @param InCustomCurve The curve to use when blend option is set to custom
```

<a id="sym-1364704"></a>

## FAlphaBlend::Reset

Source/Runtime/Engine/Public/AlphaBlend.h, строка 204 · prototype

```
void FAlphaBlend::Reset()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312533)

Комментарий исходника

```
Reset to zero / restart the blend. This resets whole thing.
```

<a id="sym-1364705"></a>

## FAlphaBlend::ResetAlpha

Source/Runtime/Engine/Public/AlphaBlend.h, строка 207 · prototype

```
void FAlphaBlend::ResetAlpha()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312532)

Комментарий исходника

```
Reset alpha, this keeps current BlendedValue but modify Alpha to keep the blending state.
```

<a id="sym-1364706"></a>

## FAlphaBlend::ResetBlendTime

Source/Runtime/Engine/Public/AlphaBlend.h, строка 211 · prototype

```
void FAlphaBlend::ResetBlendTime()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312531)

Комментарий исходника

```
Reset Blend Time, this modifies BlendTimeRemaining and possibly Weight when BlendTimeRemaining <= 0.f
```

<a id="sym-1364707"></a>

## FAlphaBlend::AlphaToBlendOption

Source/Runtime/Engine/Public/AlphaBlend.h, строка 214 · prototype

```
float FAlphaBlend::AlphaToBlendOption()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312535)

Комментарий исходника

```
Converts internal lerped alpha into the output alpha type
```

<a id="sym-1364708"></a>

## FEngineAnalyticsSessionSummary::FEngineAnalyticsSessionSummary

Source/Runtime/Engine/Public/Analytics/EngineAnalyticsSessionSummary.h, строка 25 · prototype

```
FEngineAnalyticsSessionSummary::FEngineAnalyticsSessionSummary(TSharedPtr<IAnalyticsPropertyStore> Storage,uint32 MonitorProcessId)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312587)

Комментарий исходника

```
Constructs an analytics summary collector.
@param Storage Where to store the engine summary properties that are sent on exit.
@param MonitorProcessId The process ID of CRC launched at start up in 'monitor mode', zero otherwise.
```

<a id="sym-1364709"></a>

## FEngineAnalyticsSessionSummary::~FEngineAnalyticsSessionSummary

Source/Runtime/Engine/Public/Analytics/EngineAnalyticsSessionSummary.h, строка 28 · prototype

```
FEngineAnalyticsSessionSummary::~FEngineAnalyticsSessionSummary()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364710"></a>

## FEngineAnalyticsSessionSummary::Tick

Source/Runtime/Engine/Public/Analytics/EngineAnalyticsSessionSummary.h, строка 31 · prototype

```
void FEngineAnalyticsSessionSummary::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312589)

Комментарий исходника

```
Ticks the session. This calls UpdateSessionProgress() at the configured update period which calls UpdateSessionProgressInternal() for derived classes.
```

<a id="sym-1364711"></a>

## FEngineAnalyticsSessionSummary::Shutdown

Source/Runtime/Engine/Public/Analytics/EngineAnalyticsSessionSummary.h, строка 34 · prototype

```
void FEngineAnalyticsSessionSummary::Shutdown()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312588)

Комментарий исходника

```
Shuts down the session, unregistering the callbacks and closing the session.
```

<a id="sym-1364712"></a>

## FEngineAnalyticsSessionSummary::SetPersistPeriod

Source/Runtime/Engine/Public/Analytics/EngineAnalyticsSessionSummary.h, строка 37 · function

```
void FEngineAnalyticsSessionSummary::SetPersistPeriod(const FTimespan & Period)
```

Выполняет присваивание PersistPeriod из Period. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в PersistPeriod значение Period
```

<a id="sym-1364713"></a>

## FEngineAnalyticsSessionSummary::GetPersistPeriod

Source/Runtime/Engine/Public/Analytics/EngineAnalyticsSessionSummary.h, строка 40 · function

```
FTimespan FEngineAnalyticsSessionSummary::GetPersistPeriod() const
```

AST · строки 40–40

```
40 Возвращает PersistPeriod
```

<a id="sym-1364714"></a>

## FEngineAnalyticsSessionSummary::LowDriveSpaceDetected

Source/Runtime/Engine/Public/Analytics/EngineAnalyticsSessionSummary.h, строка 43 · prototype

```
void FEngineAnalyticsSessionSummary::LowDriveSpaceDetected()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312597)

Комментарий исходника

```
Invoked by the engine when the user is running low on disk space..
```

<a id="sym-1364715"></a>

## FEngineAnalyticsSessionSummary::ShutdownInternal

Source/Runtime/Engine/Public/Analytics/EngineAnalyticsSessionSummary.h, строка 47 · function

```
void FEngineAnalyticsSessionSummary::ShutdownInternal()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1364716"></a>

## FEngineAnalyticsSessionSummary::UpdateSessionProgressInternal

Source/Runtime/Engine/Public/Analytics/EngineAnalyticsSessionSummary.h, строка 50 · function

```
bool FEngineAnalyticsSessionSummary::UpdateSessionProgressInternal(bool bCrashing)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-1364717"></a>

## FEngineAnalyticsSessionSummary::GetStore

Source/Runtime/Engine/Public/Analytics/EngineAnalyticsSessionSummary.h, строка 53 · function

```
IAnalyticsPropertyStore * FEngineAnalyticsSessionSummary::GetStore()
```

Возвращает результат Store.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает Store.Get()
```

<a id="sym-1364718"></a>

## FEngineAnalyticsSessionSummary::UpdateSessionProgress

Source/Runtime/Engine/Public/Analytics/EngineAnalyticsSessionSummary.h, строка 57 · prototype

```
void FEngineAnalyticsSessionSummary::UpdateSessionProgress(bool bFlushAsync=true,const FTimespan & FlushTimeout=FTimespan::Zero (),bool bCrashing=false)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312599)

Комментарий исходника

```
Invoked periodically and during important events to update the session progression.
```

<a id="sym-1364719"></a>

## FEngineAnalyticsSessionSummary::OnCrashing

Source/Runtime/Engine/Public/Analytics/EngineAnalyticsSessionSummary.h, строка 60 · prototype

```
void FEngineAnalyticsSessionSummary::OnCrashing()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312592)

Комментарий исходника

```
Invoked when the engine is crashing..
```

<a id="sym-1364720"></a>

## FEngineAnalyticsSessionSummary::OnHung

Source/Runtime/Engine/Public/Analytics/EngineAnalyticsSessionSummary.h, строка 63 · prototype

```
void FEngineAnalyticsSessionSummary::OnHung()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312593)

Комментарий исходника

```
Invoked when the engine fatally hung
```

<a id="sym-1364721"></a>

## FEngineAnalyticsSessionSummary::OnTerminate

Source/Runtime/Engine/Public/Analytics/EngineAnalyticsSessionSummary.h, строка 66 · prototype

```
void FEngineAnalyticsSessionSummary::OnTerminate()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312594)

Комментарий исходника

```
Invoked when the engine is requested to terminate.
```

<a id="sym-1364722"></a>

## FEngineAnalyticsSessionSummary::OnUserLoginChanged

Source/Runtime/Engine/Public/Analytics/EngineAnalyticsSessionSummary.h, строка 69 · prototype

```
void FEngineAnalyticsSessionSummary::OnUserLoginChanged(bool bLoggingIn,int32,int32)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312595)

Комментарий исходника

```
Invoked when the user is logging in or logging out. Only handles when the user logs out.
```

<a id="sym-1364723"></a>

## FEngineAnalyticsSessionSummary::OnUserActivity

Source/Runtime/Engine/Public/Analytics/EngineAnalyticsSessionSummary.h, строка 72 · prototype

```
void FEngineAnalyticsSessionSummary::OnUserActivity(const FUserActivity & UserActivity)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312598)

Комментарий исходника

```
Invoked when the user activity changes.
```

<a id="sym-1364724"></a>

## FEngineAnalyticsSessionSummary::OnVanillaStateChanged

Source/Runtime/Engine/Public/Analytics/EngineAnalyticsSessionSummary.h, строка 75 · prototype

```
void FEngineAnalyticsSessionSummary::OnVanillaStateChanged(bool bIsVanilla)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312596)

Комментарий исходника

```
Invoked if the engine detects some local changes..
```

<a id="sym-1364725"></a>

## FEngineAnalyticsSessionSummary::UpdateExternalProcessReporterState

Source/Runtime/Engine/Public/Analytics/EngineAnalyticsSessionSummary.h, строка 78 · prototype

```
bool FEngineAnalyticsSessionSummary::UpdateExternalProcessReporterState(bool bQuickCheck)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312603)

Комментарий исходника

```
Check on CRC and return true if its running state state changed (so that the change is persisted on disk).
```

<a id="sym-1364726"></a>

## FEngineAnalyticsSessionSummary::UpdateDebuggerStates

Source/Runtime/Engine/Public/Analytics/EngineAnalyticsSessionSummary.h, строка 81 · prototype

```
bool FEngineAnalyticsSessionSummary::UpdateDebuggerStates()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312604)

Комментарий исходника

```
Returns whether the debugger state changed.
```

<a id="sym-1364727"></a>

## FNetConnAnalyticsVars::FNetConnAnalyticsVars

Source/Runtime/Engine/Public/Analytics/EngineNetAnalytics.h, строка 21 · prototype

```
FNetConnAnalyticsVars::FNetConnAnalyticsVars()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312605)

Комментарий исходника

```
Default constructor
```

<a id="sym-1364728"></a>

## FNetConnAnalyticsVars::operator ==

Source/Runtime/Engine/Public/Analytics/EngineNetAnalytics.h, строка 23 · prototype

```
bool FNetConnAnalyticsVars::operator ==(const FNetConnAnalyticsVars & A) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312606)

<a id="sym-1364729"></a>

## FNetConnAnalyticsVars::CommitAnalytics

Source/Runtime/Engine/Public/Analytics/EngineNetAnalytics.h, строка 25 · prototype

```
void FNetConnAnalyticsVars::CommitAnalytics(FNetConnAnalyticsVars & AggregatedData)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312607)

<a id="sym-1364730"></a>

## FNetConnAnalyticsVars::IncreaseOutOfOrderPacketsLostCount

Source/Runtime/Engine/Public/Analytics/EngineNetAnalytics.h, строка 30 · function

```
void FNetConnAnalyticsVars::IncreaseOutOfOrderPacketsLostCount(int32 Count=1)
```

AST · строки 30–33

```
32 Обновляет OutOfOrderPacketsLostCount операцией += с Count
```

<a id="sym-1364731"></a>

## FNetConnAnalyticsVars::IncreaseOutOfOrderPacketsRecoveredCount

Source/Runtime/Engine/Public/Analytics/EngineNetAnalytics.h, строка 35 · function

```
void FNetConnAnalyticsVars::IncreaseOutOfOrderPacketsRecoveredCount(int32 Count=1)
```

AST · строки 35–38

```
37 Обновляет OutOfOrderPacketsRecoveredCount операцией += с Count
```

<a id="sym-1364732"></a>

## FNetConnAnalyticsVars::IncreaseOutOfOrderPacketsDuplicateCount

Source/Runtime/Engine/Public/Analytics/EngineNetAnalytics.h, строка 40 · function

```
void FNetConnAnalyticsVars::IncreaseOutOfOrderPacketsDuplicateCount(int32 Count=1)
```

AST · строки 40–43

```
42 Обновляет OutOfOrderPacketsDuplicateCount операцией += с Count
```

<a id="sym-1364733"></a>

## FNetConnAnalyticsVars::AddFailedPingAddressICMP

Source/Runtime/Engine/Public/Analytics/EngineNetAnalytics.h, строка 45 · function

```
void FNetConnAnalyticsVars::AddFailedPingAddressICMP(FString PingAddress)
```

AST · строки 45–51

```
47 Если (FailedPingAddressesICMP.Num() < 32)
49   Вызывает FailedPingAddressesICMP.AddUnique(PingAddress)
```

<a id="sym-1364734"></a>

## FNetConnAnalyticsVars::AddFailedPingAddressUDP

Source/Runtime/Engine/Public/Analytics/EngineNetAnalytics.h, строка 53 · function

```
void FNetConnAnalyticsVars::AddFailedPingAddressUDP(FString PingAddress)
```

AST · строки 53–59

```
55 Если (FailedPingAddressesICMP.Num() < 32)
57   Вызывает FailedPingAddressesUDP.AddUnique(PingAddress)
```

<a id="sym-1364735"></a>

## FNetConnAnalyticsData::SendAnalytics

Source/Runtime/Engine/Public/Analytics/EngineNetAnalytics.h, строка 116 · prototype

```
void FNetConnAnalyticsData::SendAnalytics()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312608)

<a id="sym-1364736"></a>

## BoneTrackPair::BoneTrackPair

Source/Runtime/Engine/Public/AnimEncoding.h, строка 42 · function

```
BoneTrackPair::BoneTrackPair()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1364737"></a>

## BoneTrackPair::BoneTrackPair

Source/Runtime/Engine/Public/AnimEncoding.h, строка 43 · function

```
BoneTrackPair::BoneTrackPair(int32 Atom,int32 Track)
```

AST · строки 43–43

```
43 Инициализирует — :AtomIndex(Atom),TrackIndex(Track)
43 Пустое тело функции.
```

<a id="sym-1364738"></a>

## AnimationFormat_GetStats

Source/Runtime/Engine/Public/AnimEncoding.h, строка 72 · prototype

```
void AnimationFormat_GetStats(const FUECompressedAnimData & CompressedData,int32 & NumTransTracks,int32 & NumRotTracks,int32 & NumScaleTracks,int32 & TotalNumTransKeys,int32 & TotalNumRotKeys,int32 & TotalNumScaleKeys,float & TranslationKeySize,float & RotationKeySize,float & ScaleKeySize,int32 & OverheadSize,int32 & NumTransTracksWithOneKey,int32 & NumRotTracksWithOneKey,int32 & NumScaleTracksWithOneKey)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313422)

Комментарий исходника

```
Extracts statistics about a given Animation Sequence

@param	Seq					An Animation Sequence.
@param	NumTransTracks		The total number of Translation Tracks found.
@param	NumRotTracks		The total number of Rotation Tracks found.
@param	TotalNumTransKeys	The total number of Translation Keys found.
@param	TotalNumRotKeys		The total number of Rotation Keys found.
@param	TranslationKeySize	The average size (in BYTES) of a single Translation Key.
@param	RotationKeySize		The average size (in BYTES) of a single Rotation Key.
@param	OverheadSize		The size (in BYTES) of overhead (offsets, scale tables, key->frame lookups, etc...)
@param	NumTransTracksWithOneKey	The total number of Translation Tracks found containing a single key.
@param	NumRotTracksWithOneKey		The total number of Rotation Tracks found containing a single key.
```

<a id="sym-1364739"></a>

## AnimationFormat_SetInterfaceLinks

Source/Runtime/Engine/Public/AnimEncoding.h, строка 93 · prototype

```
void AnimationFormat_SetInterfaceLinks(CompressedDataType & CompressedData)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313423)

Комментарий исходника

```
Sets the internal Animation Codec Interface Links within an Animation Sequence

@param	Seq					An Animation Sequence to setup links within.
```

<a id="sym-1364740"></a>

## PadMemoryWriter

Source/Runtime/Engine/Public/AnimEncoding.h, строка 117 · prototype

```
void PadMemoryWriter(FMemoryWriter * MemoryWriter,uint8 * & TrackData,const int32 Alignment)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313418)

<a id="sym-1364741"></a>

## PadMemoryReader

Source/Runtime/Engine/Public/AnimEncoding.h, строка 118 · prototype

```
void PadMemoryReader(FMemoryReader * MemoryReader,uint8 * & TrackData,const int32 Alignment)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313419)

<a id="sym-1364742"></a>

## AnimEncoding::ByteSwapIn

Source/Runtime/Engine/Public/AnimEncoding.h, строка 131 · prototype

```
void AnimEncoding::ByteSwapIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader)
```

Явное объявление · строки 131–131

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1364743"></a>

## AnimEncoding::ByteSwapOut

Source/Runtime/Engine/Public/AnimEncoding.h, строка 142 · prototype

```
void AnimEncoding::ByteSwapOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter)
```

Явное объявление · строки 142–142

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1364744"></a>

## AnimEncoding::GetPoseRotations

Source/Runtime/Engine/Public/AnimEncoding.h, строка 155 · prototype

```
void AnimEncoding::GetPoseRotations(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

Явное объявление · строки 155–155

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1364745"></a>

## AnimEncoding::GetPoseTranslations

Source/Runtime/Engine/Public/AnimEncoding.h, строка 167 · prototype

```
void AnimEncoding::GetPoseTranslations(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

Явное объявление · строки 167–167

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1364746"></a>

## AnimEncoding::GetPoseScales

Source/Runtime/Engine/Public/AnimEncoding.h, строка 179 · prototype

```
void AnimEncoding::GetPoseScales(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

Явное объявление · строки 179–179

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1364747"></a>

## AnimEncoding::TimeToIndex

Source/Runtime/Engine/Public/AnimEncoding.h, строка 198 · prototype

```
float AnimEncoding::TimeToIndex(float SequenceLength,float RelativePos,int32 NumKeys,EAnimInterpolationType Interpolation,int32 & PosIndex0Out,int32 & PosIndex1Out)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364760)

Комментарий исходника

```
Utility function to determine the two key indices to interpolate given a relative position in the animation

@param	SequenceLength	The length of the anim sequence 
@param	RelativePos		The relative position to solve in the range [0,1] inclusive.
@param	NumKeys			The number of keys present in the track being solved.
@param	Interpolation	The Interpolation type of the sequence
@param	PosIndex0Out	Output value for the closest key index before the RelativePos specified.
@param	PosIndex1Out	Output value for the closest key index after the RelativePos specified.
@return	The rate at which to interpolate the two keys returned to obtain the final result.
```

<a id="sym-1364748"></a>

## AnimEncoding::TimeToIndex

Source/Runtime/Engine/Public/AnimEncoding.h, строка 218 · prototype

```
float AnimEncoding::TimeToIndex(EAnimInterpolationType Interpolation,int32 NumberOfFrames,const uint8 * FrameTable,float RelativePos,int32 NumKeys,int32 & PosIndex0Out,int32 & PosIndex1Out)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364762)

Комментарий исходника

```
Utility function to determine the two key indices to interpolate given a relative position in the animation

@param	Interpolation	The Interpolation type of the sequence
@param	NumberOfFrames	The number of frames in the original sequence
@param	FrameTable		The frame table containing a frame index for each key.
@param	RelativePos		The relative position to solve in the range [0,1] inclusive.
@param	NumKeys			The number of keys present in the track being solved.
@param	PosIndex0Out	Output value for the closest key index before the RelativePos specified.
@param	PosIndex1Out	Output value for the closest key index after the RelativePos specified.
@return	The rate at which to interpolate the two keys returned to obtain the final result.
```

<a id="sym-1364749"></a>

## AnimEncodingLegacyBase::GetBoneAtomRotation

Source/Runtime/Engine/Public/AnimEncoding.h, строка 244 · prototype

```
void AnimEncodingLegacyBase::GetBoneAtomRotation(FTransform & OutAtom,const FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

Явное объявление · строки 244–244

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1364750"></a>

## AnimEncodingLegacyBase::GetBoneAtomTranslation

Source/Runtime/Engine/Public/AnimEncoding.h, строка 256 · prototype

```
void AnimEncodingLegacyBase::GetBoneAtomTranslation(FTransform & OutAtom,const FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

Явное объявление · строки 256–256

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1364751"></a>

## AnimEncodingLegacyBase::GetBoneAtomScale

Source/Runtime/Engine/Public/AnimEncoding.h, строка 268 · prototype

```
void AnimEncodingLegacyBase::GetBoneAtomScale(FTransform & OutAtom,const FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

Явное объявление · строки 268–268

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1364752"></a>

## AnimEncodingLegacyBase::ByteSwapIn

Source/Runtime/Engine/Public/AnimEncoding.h, строка 279 · prototype

```
void AnimEncodingLegacyBase::ByteSwapIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313420)

Комментарий исходника

```
Handles Byte-swapping incoming animation data from a MemoryReader

@param	CompressedData		The compressed animation data being operated on.
@param	MemoryReader		The MemoryReader object to read from.
```

<a id="sym-1364753"></a>

## AnimEncodingLegacyBase::ByteSwapOut

Source/Runtime/Engine/Public/AnimEncoding.h, строка 290 · prototype

```
void AnimEncodingLegacyBase::ByteSwapOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313421)

Комментарий исходника

```
Handles Byte-swapping outgoing animation data to an array of BYTEs

@param	CompressedData		The compressed animation data being operated on.
@param	SerializedData		The output buffer.
@param	ForceByteSwapping	true is byte swapping is not optional.
```

<a id="sym-1364754"></a>

## AnimEncodingLegacyBase::ByteSwapRotationIn

Source/Runtime/Engine/Public/AnimEncoding.h, строка 304 · prototype

```
void AnimEncodingLegacyBase::ByteSwapRotationIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader,uint8 * & Stream,int32 NumKeys)
```

Явное объявление · строки 304–304

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1364755"></a>

## AnimEncodingLegacyBase::ByteSwapTranslationIn

Source/Runtime/Engine/Public/AnimEncoding.h, строка 320 · prototype

```
void AnimEncodingLegacyBase::ByteSwapTranslationIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader,uint8 * & Stream,int32 NumKeys)
```

Явное объявление · строки 320–320

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1364756"></a>

## AnimEncodingLegacyBase::ByteSwapScaleIn

Source/Runtime/Engine/Public/AnimEncoding.h, строка 336 · prototype

```
void AnimEncodingLegacyBase::ByteSwapScaleIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader,uint8 * & Stream,int32 NumKeys)
```

Явное объявление · строки 336–336

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1364757"></a>

## AnimEncodingLegacyBase::ByteSwapRotationOut

Source/Runtime/Engine/Public/AnimEncoding.h, строка 351 · prototype

```
void AnimEncodingLegacyBase::ByteSwapRotationOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter,uint8 * & Stream,int32 NumKeys)
```

Явное объявление · строки 351–351

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1364758"></a>

## AnimEncodingLegacyBase::ByteSwapTranslationOut

Source/Runtime/Engine/Public/AnimEncoding.h, строка 366 · prototype

```
void AnimEncodingLegacyBase::ByteSwapTranslationOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter,uint8 * & Stream,int32 NumKeys)
```

Явное объявление · строки 366–366

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1364759"></a>

## AnimEncodingLegacyBase::ByteSwapScaleOut

Source/Runtime/Engine/Public/AnimEncoding.h, строка 381 · prototype

```
void AnimEncodingLegacyBase::ByteSwapScaleOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter,uint8 * & Stream,int32 NumKeys)
```

Явное объявление · строки 381–381

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1364760"></a>

## AnimEncoding::TimeToIndex

Source/Runtime/Engine/Public/AnimEncoding.h, строка 399 · function

```
float AnimEncoding::TimeToIndex(float SequenceLength,float RelativePos,int32 NumKeys,EAnimInterpolationType Interpolation,int32 & PosIndex0Out,int32 & PosIndex1Out)
```

AST · строки 399–446

```
407 Объявляет — float Alpha;
409 Если (NumKeys < 2)
411   Вызывает checkSlow(NumKeys == 1)
412   Записывает в PosIndex0Out значение 0
413   Записывает в PosIndex1Out значение 0
414   Возвращает 0.0f
417 Если ( RelativePos <= 0.f )
419   Записывает в PosIndex0Out значение 0
420   Записывает в PosIndex1Out значение 0
421   Записывает в Alpha значение 0.0f
423 Иначе
425   Обновляет NumKeys операцией -= с 1
427   Если ( RelativePos >= 1.0f )
430     Записывает в PosIndex0Out значение NumKeys
431     Записывает в PosIndex1Out значение NumKeys
432     Записывает в Alpha значение 0.0f
434   Иначе
437     Объявляет — const float KeyPos = RelativePos * float(NumKeys);
438     Вызывает checkSlow(KeyPos >= 0.0f)
439     Объявляет — const float KeyPosFloor = floorf(KeyPos);
440     Записывает в PosIndex0Out значение FMath::Min( FMath::TruncToInt(KeyPosFloor), NumKeys )
441     Записывает в Alpha значение (Interpolation == EAnimInterpolationType::Step) ? 0.0f : KeyPos - KeyPosFloor
442     Записывает в PosIndex1Out значение FMath::Min( PosIndex0Out + 1, NumKeys )
445 Возвращает Alpha
```

<a id="sym-1364761"></a>

## FindLowKeyIndex

Source/Runtime/Engine/Public/AnimEncoding.h, строка 458 · function

```
int32 FindLowKeyIndex(const TABLE_TYPE * FrameTable,int32 NumKeys,int32 SearchFrame,int32 KeyEstimate)
```

AST · строки 458–501

```
464 Объявляет — const int32 LastKeyIndex = NumKeys-1;
465 Объявляет — int32 LowKeyIndex = KeyEstimate;
467 Если (FrameTable[KeyEstimate] <= SearchFrame)
470   Записывает в LowKeyIndex значение LastKeyIndex
474   Цикл — for (int32 i = KeyEstimate+1; i <= LastKeyIndex; ++i)
476     Если (FrameTable[i] > SearchFrame)
478       Записывает в LowKeyIndex значение i-1
479       Выходит из ближайшего цикла или switch — break;
483 Иначе
486   Записывает в LowKeyIndex значение 0
490   Цикл — for (int32 i = KeyEstimate-1; i > 0; --i)
492     Если (FrameTable[i] <= SearchFrame)
494       Записывает в LowKeyIndex значение i
495       Выходит из ближайшего цикла или switch — break;
500 Возвращает LowKeyIndex
```

<a id="sym-1364762"></a>

## AnimEncoding::TimeToIndex

Source/Runtime/Engine/Public/AnimEncoding.h, строка 514 · function

```
float AnimEncoding::TimeToIndex(EAnimInterpolationType Interpolation,int32 NumberOfFrames,const uint8 * FrameTable,float RelativePos,int32 NumKeys,int32 & PosIndex0Out,int32 & PosIndex1Out)
```

AST · строки 514–593

```
523 Объявляет — float Alpha = 0.0f;
525 Вызывает check(NumKeys != 0)
527 Объявляет — const int32 LastKey= NumKeys-1;
529 Объявляет — int32 TotalFrames = NumberOfFrames -1;
530 Объявляет — int32 EndingKey = LastKey;
532 Если (NumKeys < 2 || RelativePos <= 0.f)
535   Записывает в PosIndex0Out значение 0
536   Записывает в PosIndex1Out значение 0
537   Записывает в Alpha значение 0.0f
539 Иначе
539   Если ( RelativePos >= 1.0f )
542     Записывает в PosIndex0Out значение EndingKey
543     Записывает в PosIndex1Out значение EndingKey
544     Записывает в Alpha значение 0.0f
546   Иначе
549     Объявляет — const int32 LastFrame= TotalFrames-1;
550     Объявляет — const float KeyPos = RelativePos * (float)LastKey;
551     Объявляет — const float FramePos = RelativePos * (float)TotalFrames;
552     Объявляет — const int32 FramePosFloor = FMath::Clamp(FMath::TruncToInt(FramePos), 0, LastFrame);
553     Объявляет — const int32 KeyEstimate = FMath::Clamp(FMath::TruncToInt(KeyPos), 0, LastKey);
555     Объявляет — int32 LowFrame = 0;
556     Объявляет — int32 HighFrame = 0;
559     Если (NumberOfFrames > 0xFF)
561       Объявляет — const uint16* Frames= (uint16*)FrameTable;
562       Записывает в PosIndex0Out значение FindLowKeyIndex<uint16>(Frames, NumKeys, FramePosFloor, KeyEstimate)
563       Записывает в LowFrame значение Frames[PosIndex0Out]
565       Записывает в PosIndex1Out значение PosIndex0Out + 1
566       Если (PosIndex1Out > LastKey)
568         Записывает в PosIndex1Out значение EndingKey
570       Записывает в HighFrame значение Frames[PosIndex1Out]
572     Иначе
574       Объявляет — const uint8* Frames= (uint8*)FrameTable;
575       Записывает в PosIndex0Out значение FindLowKeyIndex<uint8>(Frames, NumKeys, FramePosFloor, KeyEstimate)
576       Записывает в LowFrame значение Frames[PosIndex0Out]
578       Записывает в PosIndex1Out значение PosIndex0Out + 1
579       Если (PosIndex1Out > LastKey)
581         Записывает в PosIndex1Out значение EndingKey
583       Записывает в HighFrame значение Frames[PosIndex1Out]
587     Объявляет — int32 Delta= FMath::Max(HighFrame - LowFrame, 1);
588     Объявляет — const float Remainder = (FramePos - (float)LowFrame);
589     Записывает в Alpha значение Interpolation == EAnimInterpolationType::Step ? 0.f : (Remainder / (float)Delta)
592 Возвращает Alpha
```

<a id="sym-1364763"></a>

## AEFConstantKeyLerpShared::ByteSwapRotationIn

Source/Runtime/Engine/Public/AnimEncoding_ConstantKeyLerp.h, строка 29 · prototype

```
void AEFConstantKeyLerpShared::ByteSwapRotationIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader,uint8 * & RotTrackData,int32 NumKeysRot)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313424)

Комментарий исходника

```
Handles the ByteSwap of compressed rotation data on import

@param	CompressedData		The compressed animation data being operated on.
@param	MemoryReader	The FMemoryReader to read from.
@param	RotTrackData	The compressed rotation data stream.
@param	NumKeysRot		The number of keys present in the stream.
```

<a id="sym-1364764"></a>

## AEFConstantKeyLerpShared::ByteSwapTranslationIn

Source/Runtime/Engine/Public/AnimEncoding_ConstantKeyLerp.h, строка 43 · prototype

```
void AEFConstantKeyLerpShared::ByteSwapTranslationIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader,uint8 * & TransTrackData,int32 NumKeysTrans)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313425)

Комментарий исходника

```
Handles the ByteSwap of compressed translation data on import

@param	CompressedData	The compressed animation data being operated on.
@param	MemoryReader	The FMemoryReader to read from.
@param	TransTrackData	The compressed translation data stream.
@param	NumKeysTrans	The number of keys present in the stream.
```

<a id="sym-1364765"></a>

## AEFConstantKeyLerpShared::ByteSwapScaleIn

Source/Runtime/Engine/Public/AnimEncoding_ConstantKeyLerp.h, строка 57 · prototype

```
void AEFConstantKeyLerpShared::ByteSwapScaleIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader,uint8 * & ScaleTrackData,int32 NumKeysScale)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313426)

Комментарий исходника

```
Handles the ByteSwap of compressed Scale data on import

@param	CompressedData	The compressed animation data being operated on.
@param	MemoryReader	The FMemoryReader to read from.
@param	ScaleTrackData	The compressed Scale data stream.
@param	NumKeysScale	The number of keys present in the stream.
```

<a id="sym-1364766"></a>

## AEFConstantKeyLerpShared::ByteSwapRotationOut

Source/Runtime/Engine/Public/AnimEncoding_ConstantKeyLerp.h, строка 72 · prototype

```
void AEFConstantKeyLerpShared::ByteSwapRotationOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter,uint8 * & RotTrackData,int32 NumKeysRot)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313427)

Комментарий исходника

```
Handles the ByteSwap of compressed rotation data on export

@param	CompressedData	The compressed animation data being operated on.
@param	MemoryWriter	The FMemoryWriter to write to.
@param	RotTrackData	The compressed rotation data stream.
@param	NumKeysRot		The number of keys to write to the stream.
```

<a id="sym-1364767"></a>

## AEFConstantKeyLerpShared::ByteSwapTranslationOut

Source/Runtime/Engine/Public/AnimEncoding_ConstantKeyLerp.h, строка 86 · prototype

```
void AEFConstantKeyLerpShared::ByteSwapTranslationOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter,uint8 * & TransTrackData,int32 NumKeysTrans)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313428)

Комментарий исходника

```
Handles the ByteSwap of compressed translation data on export

@param	CompressedData	The compressed animation data being operated on.
@param	MemoryWriter	The FMemoryWriter to write to.
@param	TransTrackData	The compressed translation data stream.
@param	NumKeysTrans	The number of keys to write to the stream.
```

<a id="sym-1364768"></a>

## AEFConstantKeyLerpShared::ByteSwapScaleOut

Source/Runtime/Engine/Public/AnimEncoding_ConstantKeyLerp.h, строка 100 · prototype

```
void AEFConstantKeyLerpShared::ByteSwapScaleOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter,uint8 * & ScaleTrackData,int32 NumKeysScale)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313429)

Комментарий исходника

```
Handles the ByteSwap of compressed Scale data on export

@param	CompressedData	The compressed animation data being operated on.
@param	MemoryWriter	The FMemoryWriter to write to.
@param	TransTrackData	The compressed Scale data stream.
@param	NumKeysTrans	The number of keys to write to the stream.
```

<a id="sym-1364769"></a>

## AEFConstantKeyLerp::GetBoneAtomRotation

Source/Runtime/Engine/Public/AnimEncoding_ConstantKeyLerp.h, строка 118 · prototype

```
void AEFConstantKeyLerp::GetBoneAtomRotation(FTransform & OutAtom,const FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364775)

Комментарий исходника

```
Decompress the Rotation component of a BoneAtom

@param	OutAtom			The FTransform to fill in.
@param	DecompContext	The decompression context to use.
@param	TrackIndex		The index of the track desired in the Animation Sequence.
```

<a id="sym-1364770"></a>

## AEFConstantKeyLerp::GetBoneAtomTranslation

Source/Runtime/Engine/Public/AnimEncoding_ConstantKeyLerp.h, строка 127 · prototype

```
void AEFConstantKeyLerp::GetBoneAtomTranslation(FTransform & OutAtom,const FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364776)

Комментарий исходника

```
Decompress the Translation component of a BoneAtom

@param	OutAtom			The FTransform to fill in.
@param	DecompContext	The decompression context to use.
@param	TrackIndex		The index of the track desired in the Animation Sequence.
```

<a id="sym-1364771"></a>

## AEFConstantKeyLerp::GetBoneAtomScale

Source/Runtime/Engine/Public/AnimEncoding_ConstantKeyLerp.h, строка 136 · prototype

```
void AEFConstantKeyLerp::GetBoneAtomScale(FTransform & OutAtom,const FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364777)

Комментарий исходника

```
Decompress the Scale component of a BoneAtom

@param	OutAtom			The FTransform to fill in.
@param	DecompContext	The decompression context to use.
@param	TrackIndex		The index of the track desired in the Animation Sequence.
```

<a id="sym-1364772"></a>

## AEFConstantKeyLerp::GetPoseRotations

Source/Runtime/Engine/Public/AnimEncoding_ConstantKeyLerp.h, строка 147 · prototype

```
void AEFConstantKeyLerp::GetPoseRotations(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313430)

Комментарий исходника

```
Decompress all requested rotation components from an Animation Sequence

@param	Atoms			The FTransform array to fill in.
@param	DesiredPairs	Array of requested bone information
@param	DecompContext	The decompression context to use.
```

<a id="sym-1364773"></a>

## AEFConstantKeyLerp::GetPoseTranslations

Source/Runtime/Engine/Public/AnimEncoding_ConstantKeyLerp.h, строка 159 · prototype

```
void AEFConstantKeyLerp::GetPoseTranslations(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313431)

Комментарий исходника

```
Decompress all requested translation components from an Animation Sequence

@param	Atoms			The FTransform array to fill in.
@param	DesiredPairs	Array of requested bone information
@param	DecompContext	The decompression context to use.
```

<a id="sym-1364774"></a>

## AEFConstantKeyLerp::GetPoseScales

Source/Runtime/Engine/Public/AnimEncoding_ConstantKeyLerp.h, строка 171 · prototype

```
void AEFConstantKeyLerp::GetPoseScales(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313432)

Комментарий исходника

```
Decompress all requested Scale components from an Animation Sequence

@param	Atoms			The FTransform array to fill in.
@param	DesiredPairs	Array of requested bone information
@param	DecompContext	The decompression context to use.
```

<a id="sym-1364775"></a>

## AEFConstantKeyLerp::GetBoneAtomRotation

Source/Runtime/Engine/Public/AnimEncoding_ConstantKeyLerp.h, строка 189 · function

```
void AEFConstantKeyLerp::GetBoneAtomRotation(FTransform & OutAtom,const FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

AST с фрагментами · строки 189–239

```
191 Объявляет — const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData);
193 Объявляет — const int32* RESTRICT TrackData = AnimData.CompressedTrackOffsets.GetData() + (TrackIndex * 4);
194 Объявляет — int32 RotKeysOffset = TrackData[2];
195 Объявляет — int32 NumRotKeys = TrackData[3];
196 Объявляет — const uint8* RESTRICT RotStream = AnimData.CompressedByteStream.GetData() + RotKeysOffset;
198 Если (NumRotKeys == 1)
201   Объявляет — FQuat4f R0;
202   Вызывает DecompressRotation<ACF_Float96NoW>( R0, RotStream, RotStream )
203   Вызывает OutAtom.SetRotation( FQuat(R0) )
205 Иначе
207   Объявляет — int32 Index0;
208   Объявляет — int32 Index1;
209   Объявляет — float Alpha = TimeToIndex(DecompContext.GetPlayableLength(), DecompContext.GetRelativePosition(), NumRotKeys, DecompContext.Interpolation, Index0, Index1);
211   Объявляет — const int32 RotationStreamOffset = (FORMAT == ACF_IntervalFixed32NoW) ? (sizeof(float)*6) : 0;
213   Если (Index0 != Index1)
217     Объявляет — const uint8* RESTRICT KeyData0= RotStream + RotationStreamOffset +(Index0*CompressedRotationStrides[FORMAT]*CompressedRotationNum[FORMAT]);
218     Объявляет — const uint8* RESTRICT KeyData1= RotStream + RotationStreamOffset +(Index1*CompressedRotationStrides[FORMAT]*CompressedRotationNum[FORMAT]);
219     Объявляет — FQuat4f R0;
220     Объявляет — FQuat4f R1;
221     Вызывает DecompressRotation<FORMAT>( R0, RotStream, KeyData0 )
222     Вызывает DecompressRotation<FORMAT>( R1, RotStream, KeyData1 )
225     Объявляет — FQuat4f BlendedQuat = FQuat4f::FastLerp(R0, R1, Alpha);
226     Вызывает BlendedQuat.Normalize()
227     Вызывает OutAtom.SetRotation( FQuat(BlendedQuat) )
229   Иначе
233     Объявляет — const uint8* RESTRICT KeyData= RotStream + RotationStreamOffset +(Index0*CompressedRotationStrides[FORMAT]*CompressedRotationNum[FORMAT]);
234     Объявляет — FQuat4f R0;
235     Вызывает DecompressRotation<FORMAT>( R0, RotStream, KeyData )
236     Вызывает OutAtom.SetRotation( FQuat(R0) )
```

<a id="sym-1364776"></a>

## AEFConstantKeyLerp::GetBoneAtomTranslation

Source/Runtime/Engine/Public/AnimEncoding_ConstantKeyLerp.h, строка 249 · function

```
void AEFConstantKeyLerp::GetBoneAtomTranslation(FTransform & OutAtom,const FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

AST с фрагментами · строки 249–282

```
251 Объявляет — const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData);
253 Объявляет — const int32* RESTRICT TrackData = AnimData.CompressedTrackOffsets.GetData() + (TrackIndex * 4);
254 Объявляет — int32 TransKeysOffset = TrackData[0];
255 Объявляет — int32 NumTransKeys = TrackData[1];
256 Объявляет — const uint8* RESTRICT TransStream = AnimData.CompressedByteStream.GetData() + TransKeysOffset;
258 Объявляет — int32 Index0;
259 Объявляет — int32 Index1;
260 Объявляет — float Alpha = TimeToIndex(DecompContext.GetPlayableLength(), DecompContext.GetRelativePosition(), NumTransKeys, DecompContext.Interpolation, Index0, Index1);
262 Объявляет — const int32 TransStreamOffset = ((FORMAT == ACF_IntervalFixed32NoW) && NumTransKeys > 1) ? (sizeof(float)*6) : 0;
264 Если (Index0 != Index1)
266   Объявляет — const uint8* RESTRICT KeyData0 = TransStream + TransStreamOffset + Index0*CompressedTranslationStrides[FORMAT]*CompressedTranslationNum[FORMAT];
267   Объявляет — const uint8* RESTRICT KeyData1 = TransStream + TransStreamOffset + Index1*CompressedTranslationStrides[FORMAT]*CompressedTranslationNum[FORMAT];
268   Объявляет — FVector3f P0;
269   Объявляет — FVector3f P1;
270   Вызывает DecompressTranslation<FORMAT>( P0, TransStream, KeyData0 )
271   Вызывает DecompressTranslation<FORMAT>( P1, TransStream, KeyData1 )
272   Вызывает OutAtom.SetTranslation( (FVector)FMath::Lerp( P0, P1, Alpha ) )
274 Иначе
277   Объявляет — const uint8* RESTRICT KeyData = TransStream + TransStreamOffset + Index0*CompressedTranslationStrides[FORMAT]*CompressedTranslationNum[FORMAT];
278   Объявляет — FVector3f P0;
279   Вызывает DecompressTranslation<FORMAT>( P0, TransStream, KeyData)
280   Вызывает OutAtom.SetTranslation((FVector)P0)
```

<a id="sym-1364777"></a>

## AEFConstantKeyLerp::GetBoneAtomScale

Source/Runtime/Engine/Public/AnimEncoding_ConstantKeyLerp.h, строка 292 · function

```
void AEFConstantKeyLerp::GetBoneAtomScale(FTransform & OutAtom,const FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

AST с фрагментами · строки 292–324

```
294 Объявляет — const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData);
296 Объявляет — const int32 ScaleKeysOffset = AnimData.CompressedScaleOffsets.GetOffsetData(TrackIndex, 0);
297 Объявляет — const int32 NumScaleKeys = AnimData.CompressedScaleOffsets.GetOffsetData(TrackIndex, 1);
298 Объявляет — const uint8* RESTRICT ScaleStream = AnimData.CompressedByteStream.GetData() + ScaleKeysOffset;
300 Объявляет — int32 Index0;
301 Объявляет — int32 Index1;
302 Объявляет — float Alpha = TimeToIndex(DecompContext.GetPlayableLength(), DecompContext.GetRelativePosition(), NumScaleKeys, DecompContext.Interpolation, Index0, Index1);
304 Объявляет — const int32 ScaleStreamOffset = ((FORMAT == ACF_IntervalFixed32NoW) && NumScaleKeys > 1) ? (sizeof(float)*6) : 0;
306 Если (Index0 != Index1)
308   Объявляет — const uint8* RESTRICT KeyData0 = ScaleStream + ScaleStreamOffset + Index0*CompressedScaleStrides[FORMAT]*CompressedScaleNum[FORMAT];
309   Объявляет — const uint8* RESTRICT KeyData1 = ScaleStream + ScaleStreamOffset + Index1*CompressedScaleStrides[FORMAT]*CompressedScaleNum[FORMAT];
310   Объявляет — FVector3f P0;
311   Объявляет — FVector3f P1;
312   Вызывает DecompressScale<FORMAT>( P0, ScaleStream, KeyData0 )
313   Вызывает DecompressScale<FORMAT>( P1, ScaleStream, KeyData1 )
314   Вызывает OutAtom.SetScale3D( (FVector)FMath::Lerp( P0, P1, Alpha ) )
316 Иначе
319   Объявляет — const uint8* RESTRICT KeyData = ScaleStream + ScaleStreamOffset + Index0*CompressedScaleStrides[FORMAT]*CompressedScaleNum[FORMAT];
320   Объявляет — FVector3f P0;
321   Вызывает DecompressScale<FORMAT>( P0, ScaleStream, KeyData)
322   Вызывает OutAtom.SetScale3D((FVector)P0)
```

<a id="sym-1364778"></a>

## AEFPerTrackCompressionCodec::ByteSwapIn

Source/Runtime/Engine/Public/AnimEncoding_PerTrackCompression.h, строка 27 · prototype

```
void AEFPerTrackCompressionCodec::ByteSwapIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313438)

Комментарий исходника

```
Handles Byte-swapping incoming animation data from a MemoryReader

@param	CompressedData		The compressed animation data being operated on.
@param	MemoryReader		The MemoryReader object to read from.
@param	SourceArVersion		The version of the archive that the data is coming from.
```

<a id="sym-1364779"></a>

## AEFPerTrackCompressionCodec::ByteSwapOut

Source/Runtime/Engine/Public/AnimEncoding_PerTrackCompression.h, строка 36 · prototype

```
void AEFPerTrackCompressionCodec::ByteSwapOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313439)

Комментарий исходника

```
Handles Byte-swapping outgoing animation data to an array of BYTEs

@param	CompressedData		The compressed animation data being operated on.
@param	SerializedData		The output buffer.
@param	ForceByteSwapping	true is byte swapping is not optional.
```

<a id="sym-1364780"></a>

## AEFPerTrackCompressionCodec::GetPoseRotations

Source/Runtime/Engine/Public/AnimEncoding_PerTrackCompression.h, строка 49 · prototype

```
void AEFPerTrackCompressionCodec::GetPoseRotations(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313443)

Комментарий исходника

```
Decompress all requested rotation components from an Animation Sequence

@param	Atoms			The FTransform array to fill in.
@param	DesiredPairs	Array of requested bone information
@param	DecompContext	The decompression context to use.
```

<a id="sym-1364781"></a>

## AEFPerTrackCompressionCodec::GetPoseTranslations

Source/Runtime/Engine/Public/AnimEncoding_PerTrackCompression.h, строка 61 · prototype

```
void AEFPerTrackCompressionCodec::GetPoseTranslations(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313444)

Комментарий исходника

```
Decompress all requested translation components from an Animation Sequence

@param	Atoms			The FTransform array to fill in.
@param	DesiredPairs	Array of requested bone information
@param	DecompContext	The decompression context to use.
```

<a id="sym-1364782"></a>

## AEFPerTrackCompressionCodec::GetPoseScales

Source/Runtime/Engine/Public/AnimEncoding_PerTrackCompression.h, строка 73 · prototype

```
void AEFPerTrackCompressionCodec::GetPoseScales(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313445)

Комментарий исходника

```
Decompress all requested Scale components from an Animation Sequence

@param	Atoms			The FTransform array to fill in.
@param	DesiredPairs	Array of requested bone information
@param	DecompContext	The decompression context to use.
```

<a id="sym-1364783"></a>

## AEFPerTrackCompressionCodec::ByteSwapOneTrack

Source/Runtime/Engine/Public/AnimEncoding_PerTrackCompression.h, строка 88 · prototype

```
void AEFPerTrackCompressionCodec::ByteSwapOneTrack(FUECompressedAnimData & CompressedData,TArchive & MemoryStream,int32 BufferStart,int32 Offset)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313436)

Комментарий исходника

```
Handles Byte-swapping a single track of animation data from a MemoryReader or to a MemoryWriter

@param	CompressedData		The compressed animation data being operated on.
@param	MemoryStream		The MemoryReader or MemoryWriter object to read from/write to.
@param	Offset				The starting offset into the compressed byte stream for this track (can be INDEX_NONE to indicate an identity track)
```

<a id="sym-1364784"></a>

## AEFPerTrackCompressionCodec::PreservePadding

Source/Runtime/Engine/Public/AnimEncoding_PerTrackCompression.h, строка 96 · prototype

```
void AEFPerTrackCompressionCodec::PreservePadding(uint8 * & TrackData,FMemoryArchive & MemoryStream)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313437)

Комментарий исходника

```
Preserves 4 byte alignment within a stream

@param	TrackData [inout]	The current data offset (will be returned four byte aligned from the start of the compressed byte stream)
@param	MemoryStream		The MemoryReader or MemoryWriter object to read from/write to.
```

<a id="sym-1364785"></a>

## AEFPerTrackCompressionCodec::GetBoneAtomRotation

Source/Runtime/Engine/Public/AnimEncoding_PerTrackCompression.h, строка 105 · prototype

```
void AEFPerTrackCompressionCodec::GetBoneAtomRotation(FTransform & OutAtom,FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313440)

Комментарий исходника

```
Decompress the Rotation component of a BoneAtom

@param	OutAtom			The FTransform to fill in.
@param	DecompContext	The decompression context to use.
@param	TrackIndex		The index of the track desired in the Animation Sequence.
```

<a id="sym-1364786"></a>

## AEFPerTrackCompressionCodec::GetBoneAtomTranslation

Source/Runtime/Engine/Public/AnimEncoding_PerTrackCompression.h, строка 117 · prototype

```
void AEFPerTrackCompressionCodec::GetBoneAtomTranslation(FTransform & OutAtom,FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313441)

Комментарий исходника

```
Decompress the Translation component of a BoneAtom

@param	OutAtom			The FTransform to fill in.
@param	DecompContext	The decompression context to use.
@param	TrackIndex		The index of the track desired in the Animation Sequence.
```

<a id="sym-1364787"></a>

## AEFPerTrackCompressionCodec::GetBoneAtomScale

Source/Runtime/Engine/Public/AnimEncoding_PerTrackCompression.h, строка 129 · prototype

```
void AEFPerTrackCompressionCodec::GetBoneAtomScale(FTransform & OutAtom,FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313442)

Комментарий исходника

```
Decompress the Scale component of a BoneAtom

@param	OutAtom			The FTransform to fill in.
@param	DecompContext	The decompression context to use.
@param	TrackIndex		The index of the track desired in the Animation Sequence.
```

<a id="sym-1364788"></a>

## AEFVariableKeyLerpShared::ByteSwapRotationIn

Source/Runtime/Engine/Public/AnimEncoding_VariableKeyLerp.h, строка 30 · prototype

```
void AEFVariableKeyLerpShared::ByteSwapRotationIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader,uint8 * & RotTrackData,int32 NumKeysRot)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313446)

Комментарий исходника

```
Handles the ByteSwap of compressed rotation data on import

@param	CompressedData	The compressed animation data being operated on.
@param	MemoryReader	The FMemoryReader to read from.
@param	RotTrackData	The compressed rotation data stream.
@param	NumKeysRot		The number of keys present in the stream.
```

<a id="sym-1364789"></a>

## AEFVariableKeyLerpShared::ByteSwapTranslationIn

Source/Runtime/Engine/Public/AnimEncoding_VariableKeyLerp.h, строка 44 · prototype

```
void AEFVariableKeyLerpShared::ByteSwapTranslationIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader,uint8 * & TransTrackData,int32 NumKeysTransn)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313447)

Комментарий исходника

```
Handles the ByteSwap of compressed translation data on import

@param	CompressedData	The compressed animation data being operated on.
@param	MemoryReader	The FMemoryReader to read from.
@param	TransTrackData	The compressed translation data stream.
@param	NumKeysTrans	The number of keys present in the stream.
```

<a id="sym-1364790"></a>

## AEFVariableKeyLerpShared::ByteSwapScaleIn

Source/Runtime/Engine/Public/AnimEncoding_VariableKeyLerp.h, строка 58 · prototype

```
void AEFVariableKeyLerpShared::ByteSwapScaleIn(FUECompressedAnimData & CompressedData,FMemoryReader & MemoryReader,uint8 * & ScaleTrackData,int32 NumKeysScale)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313448)

Комментарий исходника

```
Handles the ByteSwap of compressed Scale data on import

@param	CompressedData	The compressed animation data being operated on.
@param	MemoryReader	The FMemoryReader to read from.
@param	ScaleTrackData	The compressed Scale data stream.
@param	NumKeysScale	The number of keys present in the stream.
```

<a id="sym-1364791"></a>

## AEFVariableKeyLerpShared::ByteSwapRotationOut

Source/Runtime/Engine/Public/AnimEncoding_VariableKeyLerp.h, строка 72 · prototype

```
void AEFVariableKeyLerpShared::ByteSwapRotationOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter,uint8 * & RotTrackData,int32 NumKeysRot)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313449)

Комментарий исходника

```
Handles the ByteSwap of compressed rotation data on export

@param	CompressedData	The compressed animation data being operated on.
@param	MemoryWriter	The FMemoryWriter to write to.
@param	RotTrackData	The compressed rotation data stream.
@param	NumKeysRot		The number of keys to write to the stream.
```

<a id="sym-1364792"></a>

## AEFVariableKeyLerpShared::ByteSwapTranslationOut

Source/Runtime/Engine/Public/AnimEncoding_VariableKeyLerp.h, строка 86 · prototype

```
void AEFVariableKeyLerpShared::ByteSwapTranslationOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter,uint8 * & TransTrackData,int32 NumKeysTrans)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313450)

Комментарий исходника

```
Handles the ByteSwap of compressed translation data on export

@param	CompressedData	The compressed animation data being operated on.
@param	MemoryWriter	The FMemoryWriter to write to.
@param	TransTrackData	The compressed translation data stream.
@param	NumKeysTrans	The number of keys to write to the stream.
```

<a id="sym-1364793"></a>

## AEFVariableKeyLerpShared::ByteSwapScaleOut

Source/Runtime/Engine/Public/AnimEncoding_VariableKeyLerp.h, строка 100 · prototype

```
void AEFVariableKeyLerpShared::ByteSwapScaleOut(FUECompressedAnimData & CompressedData,FMemoryWriter & MemoryWriter,uint8 * & ScaleTrackData,int32 NumKeysScale)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313451)

Комментарий исходника

```
Handles the ByteSwap of compressed Scale data on export

@param	CompressedData	The compressed animation data being operated on.
@param	MemoryWriter	The FMemoryWriter to write to.
@param	ScaleTrackData	The compressed Scale data stream.
@param	NumKeysScale	The number of keys to write to the stream.
```

<a id="sym-1364794"></a>

## AEFVariableKeyLerp::GetBoneAtomRotation

Source/Runtime/Engine/Public/AnimEncoding_VariableKeyLerp.h, строка 118 · prototype

```
void AEFVariableKeyLerp::GetBoneAtomRotation(FTransform & OutAtom,const FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364800)

Комментарий исходника

```
Decompress the Rotation component of a BoneAtom

@param	OutAtom			The FTransform to fill in.
@param	DecompContext	The decompression context to use.
@param	TrackIndex		The index of the track desired in the Animation Sequence.
```

<a id="sym-1364795"></a>

## AEFVariableKeyLerp::GetBoneAtomTranslation

Source/Runtime/Engine/Public/AnimEncoding_VariableKeyLerp.h, строка 127 · prototype

```
void AEFVariableKeyLerp::GetBoneAtomTranslation(FTransform & OutAtom,const FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364801)

Комментарий исходника

```
Decompress the Translation component of a BoneAtom

@param	OutAtom			The FTransform to fill in.
@param	DecompContext	The decompression context to use.
@param	TrackIndex		The index of the track desired in the Animation Sequence.
```

<a id="sym-1364796"></a>

## AEFVariableKeyLerp::GetBoneAtomScale

Source/Runtime/Engine/Public/AnimEncoding_VariableKeyLerp.h, строка 136 · prototype

```
void AEFVariableKeyLerp::GetBoneAtomScale(FTransform & OutAtom,const FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364802)

Комментарий исходника

```
Decompress the Scale component of a BoneAtom

@param	OutAtom			The FTransform to fill in.
@param	DecompContext	The decompression context to use.
@param	TrackIndex		The index of the track desired in the Animation Sequence.
```

<a id="sym-1364797"></a>

## AEFVariableKeyLerp::GetPoseRotations

Source/Runtime/Engine/Public/AnimEncoding_VariableKeyLerp.h, строка 147 · prototype

```
void AEFVariableKeyLerp::GetPoseRotations(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313452)

Комментарий исходника

```
Decompress all requested rotation components from an Animation Sequence

@param	Atoms			The FTransform array to fill in.
@param	DesiredPairs	Array of requested bone information
@param	DecompContext	The decompression context to use.
```

<a id="sym-1364798"></a>

## AEFVariableKeyLerp::GetPoseTranslations

Source/Runtime/Engine/Public/AnimEncoding_VariableKeyLerp.h, строка 159 · prototype

```
void AEFVariableKeyLerp::GetPoseTranslations(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313453)

Комментарий исходника

```
Decompress all requested translation components from an Animation Sequence

@param	Atoms			The FTransform array to fill in.
@param	DesiredPairs	Array of requested bone information
@param	DecompContext	The decompression context to use.
```

<a id="sym-1364799"></a>

## AEFVariableKeyLerp::GetPoseScales

Source/Runtime/Engine/Public/AnimEncoding_VariableKeyLerp.h, строка 171 · prototype

```
void AEFVariableKeyLerp::GetPoseScales(TArrayView<FTransform> & Atoms,const BoneTrackArray & DesiredPairs,FAnimSequenceDecompressionContext & DecompContext)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313454)

Комментарий исходника

```
Decompress all requested Scale components from an Animation Sequence

@param	Atoms			The FTransform array to fill in.
@param	DesiredPairs	Array of requested bone information
@param	DecompContext	The decompression context to use.
```

<a id="sym-1364800"></a>

## AEFVariableKeyLerp::GetBoneAtomRotation

Source/Runtime/Engine/Public/AnimEncoding_VariableKeyLerp.h, строка 188 · function

```
void AEFVariableKeyLerp::GetBoneAtomRotation(FTransform & OutAtom,const FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

AST с фрагментами · строки 188–242

```
190 Объявляет — const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData);
192 Объявляет — const int32* RESTRICT TrackData = AnimData.CompressedTrackOffsets.GetData() + (TrackIndex * 4);
193 Объявляет — int32 RotKeysOffset = TrackData[2];
194 Объявляет — int32 NumRotKeys = TrackData[3];
195 Объявляет — const uint8* RESTRICT RotStream = AnimData.CompressedByteStream.GetData() + RotKeysOffset;
197 Если (NumRotKeys == 1)
200   Объявляет — FQuat4f R0;
201   Вызывает DecompressRotation<ACF_Float96NoW>( R0 , RotStream, RotStream )
202   Вызывает OutAtom.SetRotation(FQuat(R0))
204 Иначе
206   Объявляет — const int32 RotationStreamOffset = (FORMAT == ACF_IntervalFixed32NoW) ? (sizeof(float)*6) : 0;
207   Объявляет — const uint8* RESTRICT FrameTable= RotStream + RotationStreamOffset +(NumRotKeys*CompressedRotationStrides[FORMAT]*CompressedRotationNum[FORMAT]);
208   Записывает в FrameTable значение Align(FrameTable, 4)
210   Объявляет — int32 Index0;
211   Объявляет — int32 Index1;
212   Объявляет — float Alpha = TimeToIndex(DecompContext.Interpolation, AnimData.CompressedNumberOfKeys, FrameTable, DecompContext.GetRelativePosition(), NumRotKeys, Index0, Index1);
215   Если (Index0 != Index1)
218     Объявляет — const uint8* RESTRICT KeyData0= RotStream + RotationStreamOffset +(Index0*CompressedRotationStrides[FORMAT]*CompressedRotationNum[FORMAT]);
219     Объявляет — const uint8* RESTRICT KeyData1= RotStream + RotationStreamOffset +(Index1*CompressedRotationStrides[FORMAT]*CompressedRotationNum[FORMAT]);
220     Объявляет — FQuat4f R0;
221     Объявляет — FQuat4f R1;
222     Вызывает DecompressRotation<FORMAT>( R0, RotStream, KeyData0 )
223     Вызывает DecompressRotation<FORMAT>( R1, RotStream, KeyData1 )
226     Объявляет — FQuat4f RLerped = FQuat4f::FastLerp(R0, R1, Alpha);
227     Вызывает RLerped.Normalize()
228     Вызывает OutAtom.SetRotation(FQuat(RLerped))
230   Иначе
233     Объявляет — const uint8* RESTRICT KeyData= RotStream + RotationStreamOffset +(Index0*CompressedRotationStrides[FORMAT]*CompressedRotationNum[FORMAT]);
235     Объявляет — FQuat4f R0;
236     Вызывает DecompressRotation<FORMAT>( R0, RotStream, KeyData )
238     Вызывает OutAtom.SetRotation(FQuat(R0))
```

<a id="sym-1364801"></a>

## AEFVariableKeyLerp::GetBoneAtomTranslation

Source/Runtime/Engine/Public/AnimEncoding_VariableKeyLerp.h, строка 252 · function

```
void AEFVariableKeyLerp::GetBoneAtomTranslation(FTransform & OutAtom,const FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

AST с фрагментами · строки 252–287

```
254 Объявляет — const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData);
256 Объявляет — const int32* RESTRICT TrackData = AnimData.CompressedTrackOffsets.GetData() + (TrackIndex * 4);
257 Объявляет — int32 TransKeysOffset = TrackData[0];
258 Объявляет — int32 NumTransKeys = TrackData[1];
259 Объявляет — const uint8* RESTRICT TransStream = AnimData.CompressedByteStream.GetData() + TransKeysOffset;
261 Объявляет — const int32 TransStreamOffset = ((FORMAT == ACF_IntervalFixed32NoW) && NumTransKeys > 1) ? (sizeof(float) * 6) : 0;
262 Объявляет — const uint8* RESTRICT FrameTable = TransStream + TransStreamOffset + (NumTransKeys * CompressedTranslationStrides[FORMAT] * CompressedTranslationNum[FORMAT]);
263 Записывает в FrameTable значение Align(FrameTable, 4)
265 Объявляет — int32 Index0;
266 Объявляет — int32 Index1;
267 Объявляет — float Alpha = TimeToIndex(DecompContext.Interpolation, AnimData.CompressedNumberOfKeys, FrameTable, DecompContext.GetRelativePosition(), NumTransKeys, Index0, Index1);
269 Если (Index0 != Index1)
271   Объявляет — FVector3f P0;
272   Объявляет — FVector3f P1;
273   Объявляет — const uint8* RESTRICT KeyData0 = TransStream + TransStreamOffset + Index0*CompressedTranslationStrides[FORMAT]*CompressedTranslationNum[FORMAT];
274   Объявляет — const uint8* RESTRICT KeyData1 = TransStream + TransStreamOffset + Index1*CompressedTranslationStrides[FORMAT]*CompressedTranslationNum[FORMAT];
275   Вызывает DecompressTranslation<FORMAT>( P0, TransStream, KeyData0 )
276   Вызывает DecompressTranslation<FORMAT>( P1, TransStream, KeyData1 )
277   Вызывает OutAtom.SetTranslation( (FVector)FMath::Lerp( P0, P1, Alpha ) )
279 Иначе
282   Объявляет — FVector3f P0;
283   Объявляет — const uint8* RESTRICT KeyData = TransStream + TransStreamOffset + Index0*CompressedTranslationStrides[FORMAT]*CompressedTranslationNum[FORMAT];
284   Вызывает DecompressTranslation<FORMAT>( P0, TransStream, KeyData)
285   Вызывает OutAtom.SetTranslation( (FVector)P0 )
```

<a id="sym-1364802"></a>

## AEFVariableKeyLerp::GetBoneAtomScale

Source/Runtime/Engine/Public/AnimEncoding_VariableKeyLerp.h, строка 297 · function

```
void AEFVariableKeyLerp::GetBoneAtomScale(FTransform & OutAtom,const FAnimSequenceDecompressionContext & DecompContext,int32 TrackIndex)
```

AST с фрагментами · строки 297–331

```
299 Объявляет — const FUECompressedAnimData& AnimData = static_cast<const FUECompressedAnimData&>(DecompContext.CompressedAnimData);
301 Объявляет — const int32 ScaleKeysOffset = AnimData.CompressedScaleOffsets.GetOffsetData(TrackIndex, 0);
302 Объявляет — const int32 NumScaleKeys = AnimData.CompressedScaleOffsets.GetOffsetData(TrackIndex, 1);
303 Объявляет — const uint8* RESTRICT ScaleStream = AnimData.CompressedByteStream.GetData() + ScaleKeysOffset;
305 Объявляет — const int32 ScaleStreamOffset = ((FORMAT == ACF_IntervalFixed32NoW) && NumScaleKeys > 1) ? (sizeof(float) * 6) : 0;
306 Объявляет — const uint8* RESTRICT FrameTable = ScaleStream + ScaleStreamOffset + (NumScaleKeys * CompressedScaleStrides[FORMAT] * CompressedScaleNum[FORMAT]);
307 Записывает в FrameTable значение Align(FrameTable, 4)
309 Объявляет — int32 Index0;
310 Объявляет — int32 Index1;
311 Объявляет — float Alpha = TimeToIndex(DecompContext.Interpolation, AnimData.CompressedNumberOfKeys, FrameTable, DecompContext.GetRelativePosition(), NumScaleKeys, Index0, Index1);
313 Если (Index0 != Index1)
315   Объявляет — FVector3f P0;
316   Объявляет — FVector3f P1;
317   Объявляет — const uint8* RESTRICT KeyData0 = ScaleStream + ScaleStreamOffset + Index0*CompressedScaleStrides[FORMAT]*CompressedScaleNum[FORMAT];
318   Объявляет — const uint8* RESTRICT KeyData1 = ScaleStream + ScaleStreamOffset + Index1*CompressedScaleStrides[FORMAT]*CompressedScaleNum[FORMAT];
319   Вызывает DecompressScale<FORMAT>( P0, ScaleStream, KeyData0 )
320   Вызывает DecompressScale<FORMAT>( P1, ScaleStream, KeyData1 )
321   Вызывает OutAtom.SetScale3D( (FVector)FMath::Lerp( P0, P1, Alpha ) )
323 Иначе
326   Объявляет — FVector3f P0;
327   Объявляет — const uint8* RESTRICT KeyData = ScaleStream + ScaleStreamOffset + Index0*CompressedScaleStrides[FORMAT]*CompressedScaleNum[FORMAT];
328   Вызывает DecompressScale<FORMAT>( P0, ScaleStream, KeyData)
329   Вызывает OutAtom.SetScale3D( (FVector)P0 )
```

<a id="sym-1364803"></a>

## FFIRFilter::FFIRFilter

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 16 · function

```
FFIRFilter::FFIRFilter()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1364804"></a>

## FFIRFilter::FFIRFilter

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 20 · function

```
FFIRFilter::FFIRFilter(int32 WindowLen)
```

Передаёт управление Initialize с аргументами WindowLen. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Initialize(WindowLen)
```

<a id="sym-1364805"></a>

## FFIRFilter::Initialize

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 25 · function

```
void FFIRFilter::Initialize(int32 WindowLen)
```

AST · строки 25–39

```
27 Если ( WindowLen > 0 )
29   Вызывает FilterData.AddZeroed(WindowLen)
30   Вызывает Coefficients.AddZeroed(WindowLen)
31   Записывает в CurrentStack значение 0
33 Иначе
35   Вызывает FilterData.Reset()
36   Вызывает Coefficients.Reset()
37   Записывает в CurrentStack значение 0
```

<a id="sym-1364806"></a>

## FFIRFilter::CalculateCoefficient

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 41 · prototype

```
void FFIRFilter::CalculateCoefficient(EFilterInterpolationType InterpolationType)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313990)

<a id="sym-1364807"></a>

## FFIRFilter::GetFilteredData

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 42 · prototype

```
float FFIRFilter::GetFilteredData(float Input)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313991)

<a id="sym-1364808"></a>

## FFIRFilter::IsValid

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 43 · function

```
bool FFIRFilter::IsValid() const
```

AST · строки 43–43

```
43 Возвращает FilterData.Num() > 0
```

<a id="sym-1364809"></a>

## FFIRFilter::GetStep

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 54 · function

```
float FFIRFilter::GetStep() const
```

AST · строки 54–58

```
56 Вызывает check( IsValid() )
57 Возвращает 1.f/(float)Coefficients.Num()
```

<a id="sym-1364810"></a>

## FFIRFilter::GetInterpolationCoefficient

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 60 · prototype

```
float FFIRFilter::GetInterpolationCoefficient(EFilterInterpolationType InterpolationType,int32 CoefficientIndex) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313989)

<a id="sym-1364811"></a>

## FFIRFilter::CalculateFilteredOutput

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 61 · prototype

```
float FFIRFilter::CalculateFilteredOutput() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313992)

<a id="sym-1364812"></a>

## FFilterData::FFilterData

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 70 · function

```
FFilterData::FFilterData()
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-1364813"></a>

## FFilterData::FFilterData

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 74 · function

```
FFilterData::FFilterData(const float InInput,const float InTime)
```

AST · строки 74–78

```
75 Инициализирует — : Input(InInput) , Time(InTime)
77 Пустое тело функции.
```

<a id="sym-1364814"></a>

## FFilterData::EnsureTimeIsValid

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 80 · function

```
void FFilterData::EnsureTimeIsValid(const float CurrentTime,const float ValidationWindow)
```

AST · строки 80–86

```
82 Если (Diff(CurrentTime) > ValidationWindow)
84   Записывает в Time значение 0.f
```

<a id="sym-1364815"></a>

## FFilterData::IsValid

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 88 · function

```
bool FFilterData::IsValid() const
```

AST · строки 88–91

```
90 Возвращает (Time > 0.f)
```

<a id="sym-1364816"></a>

## FFilterData::Diff

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 93 · function

```
float FFilterData::Diff(const float InTime) const
```

AST · строки 93–96

```
95 Возвращает (InTime - Time)
```

<a id="sym-1364817"></a>

## FFilterData::SetInput

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 98 · function

```
void FFilterData::SetInput(const float InData,const float InTime)
```

AST · строки 98–102

```
100 Записывает в Input значение InData
101 Записывает в Time значение InTime
```

<a id="sym-1364818"></a>

## FFIRFilterTimeBased::FFIRFilterTimeBased

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 109 · function

```
FFIRFilterTimeBased::FFIRFilterTimeBased()
```

AST · строки 109–111

```
110 Пустое тело функции.
```

<a id="sym-1364819"></a>

## FFIRFilterTimeBased::FFIRFilterTimeBased

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 113 · function

```
FFIRFilterTimeBased::FFIRFilterTimeBased(float InWindowDuration,EFilterInterpolationType InInterpolationType,float InDampingRatio,float InMin,float InMax,float InMaxSpeed,bool bInClamp)
```

Передаёт управление Initialize с аргументами InWindowDuration, InInterpolationType, InDampingRatio, InMin, InMax, InMaxSpeed, bInClamp. Сам вызов записан как отдельная инструкция.

AST · строки 113–117

```
116 Вызывает Initialize(InWindowDuration, InInterpolationType, InDampingRatio, InMin, InMax, InMaxSpeed, bInClamp)
```

<a id="sym-1364820"></a>

## FFIRFilterTimeBased::Initialize

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 119 · function

```
void FFIRFilterTimeBased::Initialize(float InWindowDuration,EFilterInterpolationType InInterpolationType,float InDampingRatio,float InMinValue,float InMaxValue,float InMaxSpeed,bool bInClamp)
```

AST · строки 119–133

```
122 Записывает в InterpolationType значение InInterpolationType
123 Вызывает FilterData.Empty()
124 Записывает в CurrentStackIndex значение 0
125 Записывает в WindowDuration значение InWindowDuration
126 Записывает в DampingRatio значение InDampingRatio
127 Записывает в MinValue значение InMinValue
128 Записывает в MaxValue значение InMaxValue
129 Записывает в MaxSpeed значение InMaxSpeed
130 Записывает в bClamp значение bInClamp
131 Записывает в CurrentTime значение 0.f
132 Записывает в LastOutput значение 0.f
```

<a id="sym-1364821"></a>

## FFIRFilterTimeBased::SetParams

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 136 · function

```
void FFIRFilterTimeBased::SetParams(float InDampingRatio,float InMinValue,float InMaxValue,float InMaxSpeed,bool bInClamp)
```

AST · строки 136–143

```
138 Записывает в DampingRatio значение InDampingRatio
139 Записывает в MinValue значение InMinValue
140 Записывает в MaxValue значение InMaxValue
141 Записывает в MaxSpeed значение InMaxSpeed
142 Записывает в bClamp значение bInClamp
```

<a id="sym-1364822"></a>

## FFIRFilterTimeBased::UpdateAndGetFilteredData

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 146 · prototype

```
float FFIRFilterTimeBased::UpdateAndGetFilteredData(float Input,float DeltaTime)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313997)

Комментарий исходника

```
This adds Input to the stack representing an update of DeltaTime, and returns the new filtered value.
```

<a id="sym-1364823"></a>

## FFIRFilterTimeBased::WrapToValue

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 149 · prototype

```
void FFIRFilterTimeBased::WrapToValue(float Input,float Range)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313995)

Комментарий исходника

```
Wraps the internal state by steps of Range so that it is as close as possible to Input
```

<a id="sym-1364824"></a>

## FFIRFilterTimeBased::SetToValue

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 152 · prototype

```
void FFIRFilterTimeBased::SetToValue(float Input)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313996)

Комментарий исходника

```
Sets internal state to the specified value
```

<a id="sym-1364825"></a>

## FFIRFilterTimeBased::IsValid

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 155 · function

```
bool FFIRFilterTimeBased::IsValid() const
```

AST · строки 155–155

```
155 Возвращает WindowDuration > 0.f
```

<a id="sym-1364826"></a>

## FFIRFilterTimeBased::SetWindowDuration

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 157 · function

```
void FFIRFilterTimeBased::SetWindowDuration(float InWindowDuration)
```

Выполняет присваивание WindowDuration из InWindowDuration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–160

```
159 Записывает в WindowDuration значение InWindowDuration
```

<a id="sym-1364827"></a>

## FFIRFilterTimeBased::NeedsUpdate

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 163 · function

```
bool FFIRFilterTimeBased::NeedsUpdate(const EFilterInterpolationType InType,const float InWindowDuration)
```

AST · строки 163–166

```
165 Возвращает InterpolationType != InType || WindowDuration != InWindowDuration
```

<a id="sym-1364828"></a>

## FFIRFilterTimeBased::GetInterpolationCoefficient

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 183 · prototype

```
float FFIRFilterTimeBased::GetInterpolationCoefficient(const FFilterData & Data) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313998)

<a id="sym-1364829"></a>

## FFIRFilterTimeBased::CalculateFilteredOutput

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 184 · prototype

```
float FFIRFilterTimeBased::CalculateFilteredOutput()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313999)

<a id="sym-1364830"></a>

## FFIRFilterTimeBased::GetSafeCurrentStackIndex

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 185 · prototype

```
int32 FFIRFilterTimeBased::GetSafeCurrentStackIndex()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313993)

<a id="sym-1364831"></a>

## FFIRFilterTimeBased::RefreshValidFilters

Source/Runtime/Engine/Public/AnimInterpFilter.h, строка 186 · prototype

```
void FFIRFilterTimeBased::RefreshValidFilters()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313994)

<a id="sym-1364832"></a>

## UE::Anim::FAnimNotifyMontageInstanceContext::FAnimNotifyMontageInstanceContext

Source/Runtime/Engine/Public/Animation/ActiveMontageInstanceScope.h, строка 15 · prototype

```
UE::Anim::FAnimNotifyMontageInstanceContext::FAnimNotifyMontageInstanceContext(const int32 InMontageInstanceID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1364833"></a>

## FEncounteredStateMachineStack::FEncounteredStateMachineStack

Source/Runtime/Engine/Public/Animation/ActiveStateMachineScope.h, строка 19 · function

```
FEncounteredStateMachineStack::FEncounteredStateMachineStack()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1364834"></a>

## FEncounteredStateMachineStack::FEncounteredStateMachineStack

Source/Runtime/Engine/Public/Animation/ActiveStateMachineScope.h, строка 20 · prototype

```
FEncounteredStateMachineStack::FEncounteredStateMachineStack(const FEncounteredStateMachineStack & ParentStack,int32 InStateMachineIndex,int32 InStateIndex)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312655)

<a id="sym-1364835"></a>

## FEncounteredStateMachineStack::FEncounteredStateMachineStack

Source/Runtime/Engine/Public/Animation/ActiveStateMachineScope.h, строка 21 · prototype

```
FEncounteredStateMachineStack::FEncounteredStateMachineStack(int32 InStateMachineIndex,int32 InStateIndex)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312656)

<a id="sym-1364836"></a>

## FEncounteredStateMachineStack::FStateMachineEntry::FStateMachineEntry

Source/Runtime/Engine/Public/Animation/ActiveStateMachineScope.h, строка 24 · function

```
FEncounteredStateMachineStack::FStateMachineEntry::FStateMachineEntry()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1364837"></a>

## FEncounteredStateMachineStack::FStateMachineEntry::FStateMachineEntry

Source/Runtime/Engine/Public/Animation/ActiveStateMachineScope.h, строка 25 · function

```
FEncounteredStateMachineStack::FStateMachineEntry::FStateMachineEntry(int32 InStateMachineIndex,int32 InStateIndex)
```

AST · строки 25–28

```
26 Инициализирует — : StateMachineIndex(InStateMachineIndex) , StateIndex(InStateIndex)
28 Пустое тело функции.
```

<a id="sym-1364838"></a>

## FEncounteredStateMachineStack::InitStack

Source/Runtime/Engine/Public/Animation/ActiveStateMachineScope.h, строка 34 · prototype

```
FEncounteredStateMachineStack FEncounteredStateMachineStack::InitStack(const FEncounteredStateMachineStack & ParentStack,int32 InStateMachineIndex,int32 InStateIndex)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312657)

<a id="sym-1364839"></a>

## FEncounteredStateMachineStack::InitStack

Source/Runtime/Engine/Public/Animation/ActiveStateMachineScope.h, строка 35 · prototype

```
FEncounteredStateMachineStack FEncounteredStateMachineStack::InitStack(int32 InStateMachineIndex,int32 InStateIndex)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312658)

<a id="sym-1364840"></a>

## UE::Anim::FAnimNotifyStateMachineContext::FAnimNotifyStateMachineContext

Source/Runtime/Engine/Public/Animation/ActiveStateMachineScope.h, строка 44 · prototype

```
UE::Anim::FAnimNotifyStateMachineContext::FAnimNotifyStateMachineContext(const FEncounteredStateMachineStack & InEncounteredStateMachines)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312664)

<a id="sym-1364841"></a>

## UE::Anim::FAnimNotifyStateMachineContext::IsStateMachineInContext

Source/Runtime/Engine/Public/Animation/ActiveStateMachineScope.h, строка 45 · prototype

```
bool UE::Anim::FAnimNotifyStateMachineContext::IsStateMachineInContext(int32 StateMachineIndex) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312665)

<a id="sym-1364842"></a>

## UE::Anim::FAnimNotifyStateMachineContext::IsStateInStateMachineInContext

Source/Runtime/Engine/Public/Animation/ActiveStateMachineScope.h, строка 46 · prototype

```
bool UE::Anim::FAnimNotifyStateMachineContext::IsStateInStateMachineInContext(int32 StateMachineIndex,int32 StateIndex) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312666)

<a id="sym-1364843"></a>

## UE::Anim::FActiveStateMachineScope::DECLARE_ANIMGRAPH_MESSAGE

Source/Runtime/Engine/Public/Animation/ActiveStateMachineScope.h, строка 52 · prototype

```
UE::Anim::FActiveStateMachineScope::DECLARE_ANIMGRAPH_MESSAGE(FActiveStateMachineScope)
```

[Одноимённые определения макроса](macros.md#macro-227)

<a id="sym-1364844"></a>

## UE::Anim::FActiveStateMachineScope::FActiveStateMachineScope

Source/Runtime/Engine/Public/Animation/ActiveStateMachineScope.h, строка 54 · prototype

```
UE::Anim::FActiveStateMachineScope::FActiveStateMachineScope(const FAnimationBaseContext & InContext,FAnimNode_StateMachine * StateMachine,int32 InStateIndex)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312669)

<a id="sym-1364845"></a>

## UE::Anim::FActiveStateMachineScope::GetStateMachineIndex

Source/Runtime/Engine/Public/Animation/ActiveStateMachineScope.h, строка 56 · prototype

```
int32 UE::Anim::FActiveStateMachineScope::GetStateMachineIndex(FAnimNode_StateMachine * StateMachine,const FAnimationBaseContext & Context)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312670)

<a id="sym-1364846"></a>

## UE::Anim::FActiveStateMachineScope::MakeUniqueEventContextData

Source/Runtime/Engine/Public/Animation/ActiveStateMachineScope.h, строка 57 · prototype

```
TUniquePtr<const IAnimNotifyEventContextDataInterface> UE::Anim::FActiveStateMachineScope::MakeUniqueEventContextData() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312671)

<a id="sym-1364847"></a>

## UE::Anim::FAnimBlendDebugScope::FAnimBlendDebugScope

Source/Runtime/Engine/Public/Animation/AnimBlendDebugScope.h, строка 18 · prototype

```
UE::Anim::FAnimBlendDebugScope::FAnimBlendDebugScope(const FAnimationBaseContext & InContext,const int32 & InBlendIndex=INDEX_NONE,const int32 & InNumBlends=0,const FColor & InDebugColor=FColor::Black)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312873)

<a id="sym-1364848"></a>

## UE::Anim::FNamedIndexElement::FNamedIndexElement

Source/Runtime/Engine/Public/Animation/AnimBulkCurves.h, строка 14 · prototype

```
UE::Anim::FNamedIndexElement::FNamedIndexElement()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364849"></a>

## UE::Anim::FNamedIndexElement::FNamedIndexElement

Source/Runtime/Engine/Public/Animation/AnimBulkCurves.h, строка 16 · function

```
UE::Anim::FNamedIndexElement::FNamedIndexElement(FName InName,int32 InIndex)
```

AST · строки 16–19

```
17 Инициализирует — : Name(InName) , Index(InIndex)
19 Пустое тело функции.
```

<a id="sym-1364850"></a>

## UE::Anim::FBulkCurves::AddIndexed

Source/Runtime/Engine/Public/Animation/AnimBulkCurves.h, строка 37 · function

```
void UE::Anim::FBulkCurves::AddIndexed(FName InName)
```

AST · строки 37–41

```
39 Вызывает Elements.Emplace(InName, Elements.Num())
40 Записывает в bSorted значение false
```

<a id="sym-1364851"></a>

## FCompressedOffsetDataBase::FCompressedOffsetDataBase

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 63 · function

```
FCompressedOffsetDataBase::FCompressedOffsetDataBase(int32 InStripSize=2)
```

AST · строки 63–65

```
64 Инициализирует — : StripSize(InStripSize)
65 Пустое тело функции.
```

<a id="sym-1364852"></a>

## FCompressedOffsetDataBase::SetStripSize

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 67 · function

```
void FCompressedOffsetDataBase::SetStripSize(int32 InStripSize)
```

AST · строки 67–71

```
69 Вызывает ensure(InStripSize > 0)
70 Записывает в StripSize значение InStripSize
```

<a id="sym-1364853"></a>

## FCompressedOffsetDataBase::GetOffsetData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 73 · function

```
const int32 FCompressedOffsetDataBase::GetOffsetData(int32 StripIndex,int32 Offset) const
```

AST · строки 73–78

```
75 Вызывает checkSlow(OffsetData.IsValidIndex(StripIndex * StripSize + Offset))
77 Возвращает OffsetData[StripIndex * StripSize + Offset]
```

<a id="sym-1364854"></a>

## FCompressedOffsetDataBase::SetOffsetData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 80 · function

```
void FCompressedOffsetDataBase::SetOffsetData(int32 StripIndex,int32 Offset,int32 Value)
```

AST · строки 80–84

```
82 Вызывает checkSlow(OffsetData.IsValidIndex(StripIndex * StripSize + Offset))
83 Записывает в OffsetData[StripIndex * StripSize + Offset] значение Value
```

<a id="sym-1364855"></a>

## FCompressedOffsetDataBase::AddUninitialized

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 86 · function

```
void FCompressedOffsetDataBase::AddUninitialized(int32 NumOfTracks)
```

Передаёт управление OffsetData.AddUninitialized с аргументами NumOfTracks*StripSize. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает OffsetData.AddUninitialized(NumOfTracks*StripSize)
```

<a id="sym-1364856"></a>

## FCompressedOffsetDataBase::Empty

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 91 · function

```
void FCompressedOffsetDataBase::Empty(int32 NumOfTracks=0)
```

Передаёт управление OffsetData.Empty с аргументами NumOfTracks*StripSize. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает OffsetData.Empty(NumOfTracks*StripSize)
```

<a id="sym-1364857"></a>

## FCompressedOffsetDataBase::GetMemorySize

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 96 · function

```
int32 FCompressedOffsetDataBase::GetMemorySize() const
```

AST · строки 96–99

```
98 Возвращает sizeof(int32)*OffsetData.Num() + sizeof(int32)
```

<a id="sym-1364858"></a>

## FCompressedOffsetDataBase::GetNumTracks

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 101 · function

```
int32 FCompressedOffsetDataBase::GetNumTracks() const
```

AST · строки 101–104

```
103 Возвращает OffsetData.Num() / StripSize
```

<a id="sym-1364859"></a>

## FCompressedOffsetDataBase::IsValid

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 106 · function

```
bool FCompressedOffsetDataBase::IsValid() const
```

AST · строки 106–109

```
108 Возвращает (OffsetData.Num() > 0)
```

<a id="sym-1364860"></a>

## FAnimationErrorStats::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 118 · prototype

```
FAnimationErrorStats::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1364861"></a>

## FAnimationErrorStats::FAnimationErrorStats

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 129 · function

```
FAnimationErrorStats::FAnimationErrorStats()
```

AST · строки 129–134

```
130 Инициализирует — : AverageError(0.f) , MaxError(0.f) , MaxErrorTime(0.f) , MaxErrorBone(0)
134 Пустое тело функции.
```

<a id="sym-1364862"></a>

## operator <<

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 137 · prototype

```
FArchive & operator <<(FArchive & Ar,FAnimationErrorStats & ErrorStats)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313212)

<a id="sym-1364863"></a>

## FArcToHexString::FArcToHexString

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 148 · function

```
FArcToHexString::FArcToHexString()
```

AST · строки 148–152

```
149 Инициализирует — : Ar(TempBytes)
151 Вызывает TempBytes.Reserve(64)
```

<a id="sym-1364864"></a>

## FArcToHexString::MakeString

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 154 · function

```
FString FArcToHexString::MakeString() const
```

AST · строки 154–164

```
156 Объявляет — FString Key;
157 Объявляет — const uint8* SettingsAsBytes = TempBytes.GetData();
158 Вызывает Key.Reserve(TempBytes.Num() + 1)
159 Цикл — for (int32 ByteIndex = 0; ByteIndex < TempBytes.Num(); ++ByteIndex)
161   Вызывает ByteToHex(SettingsAsBytes[ByteIndex], Key)
163 Возвращает Key
```

<a id="sym-1364865"></a>

## operator <<

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 171 · prototype

```
FArchive & operator <<(FArchive & Ar,FCompressedOffsetData & D)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313211)

<a id="sym-1364866"></a>

## FCancelCompressionSignal::FCancelCompressionSignal

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 180 · prototype

```
FCancelCompressionSignal::FCancelCompressionSignal()
```

Явное объявление · строки 180–180

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364867"></a>

## FCancelCompressionSignal::FCancelCompressionSignal

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 181 · prototype

```
FCancelCompressionSignal::FCancelCompressionSignal(const FCancelCompressionSignal &)
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364868"></a>

## FCancelCompressionSignal::operator =

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 183 · function

```
FCancelCompressionSignal & FCancelCompressionSignal::operator =(const FCancelCompressionSignal & Other)
```

Границы Ctags · строки 183–187

```
185 Записывает в Signal значение (bool)Other.Signal
186 Возвращает *this
```

<a id="sym-1364869"></a>

## FCancelCompressionSignal::Cancel

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 189 · function

```
void FCancelCompressionSignal::Cancel()
```

Выполняет присваивание Signal из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 189–192

```
191 Записывает в Signal значение true
```

<a id="sym-1364870"></a>

## FCancelCompressionSignal::IsCancelled

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 194 · function

```
bool FCancelCompressionSignal::IsCancelled() const
```

AST · строки 194–197

```
196 Возвращает Signal
```

<a id="sym-1364871"></a>

## FCompressibleAnimData::FCompressibleAnimData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 204 · prototype

```
FCompressibleAnimData::FCompressibleAnimData()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313177)

<a id="sym-1364872"></a>

## FCompressibleAnimData::FCompressibleAnimData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 206 · prototype

```
FCompressibleAnimData::FCompressibleAnimData(UAnimBoneCompressionSettings * InBoneCompressionSettings,UAnimCurveCompressionSettings * InCurveCompressionSettings,USkeleton * InSkeleton,EAnimInterpolationType InInterpolation,float InSequenceLength,int32 InNumberOfKeys,const ITargetPlatform * InTargetPlatform)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313176)

<a id="sym-1364873"></a>

## FCompressibleAnimData::FCompressibleAnimData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 208 · prototype

```
FCompressibleAnimData::FCompressibleAnimData(class UAnimSequence * InSeq,const bool bPerformStripping,const ITargetPlatform * InTargetPlatform)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313171)

<a id="sym-1364874"></a>

## FCompressibleAnimData::FCompressibleAnimData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 210 · prototype

```
FCompressibleAnimData::FCompressibleAnimData(const FCompressibleAnimData &)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313149)

<a id="sym-1364875"></a>

## FCompressibleAnimData::operator =

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 211 · prototype

```
FCompressibleAnimData & FCompressibleAnimData::operator =(const FCompressibleAnimData &)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313150)

<a id="sym-1364876"></a>

## FCompressibleAnimData::GetNumberOfFrames

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 238 · function

```
int32 FCompressibleAnimData::GetNumberOfFrames() const
```

Возвращает результат FMath::Max с аргументами NumberOfKeys - 1, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает FMath::Max(NumberOfKeys - 1, 1)
```

<a id="sym-1364877"></a>

## FCompressibleAnimData::GetApproxRawDataArraySize

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 260 · function

```
int64 FCompressibleAnimData::GetApproxRawDataArraySize(const TArray<FRawAnimSequenceTrack> & AnimData)
```

AST · строки 260–273

```
262 Объявляет — int64 Total = sizeof(FRawAnimSequenceTrack) * int64(AnimData.Num());
263 Цикл — for (int32 i = 0; i < AnimData.Num(); ++i)
265   Объявляет — const FRawAnimSequenceTrack& RawTrack = AnimData[i];
266   Обновляет Total операцией += с sizeof(FVector) * int64(RawTrack.PosKeys.Num()) + sizeof(FQuat) * int64(RawTrack.RotKeys.Num()) + sizeof(FVector) * int64(RawTrack.ScaleKeys.Num())
272 Возвращает Total
```

<a id="sym-1364878"></a>

## FCompressibleAnimData::GetApproxRawBoneSize

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 275 · function

```
int64 FCompressibleAnimData::GetApproxRawBoneSize() const
```

Возвращает результат GetApproxRawDataArraySize с аргументами RawAnimationData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает GetApproxRawDataArraySize(RawAnimationData)
```

<a id="sym-1364879"></a>

## FCompressibleAnimData::GetApproxRawCurveSize

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 280 · function

```
int64 FCompressibleAnimData::GetApproxRawCurveSize() const
```

AST · строки 280–289

```
282 Объявляет — int64 Total = 0;
283 Перебор — for (const FFloatCurve& Curve : RawFloatCurves)
285   Обновляет Total операцией += с sizeof(FFloatCurve)
286   Обновляет Total операцией += с sizeof(FRichCurveKey) * int64(Curve.FloatCurve.Keys.Num())
288 Возвращает Total
```

<a id="sym-1364880"></a>

## FCompressibleAnimData::GetApproxRawSize

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 291 · function

```
int64 FCompressibleAnimData::GetApproxRawSize() const
```

AST · строки 291–294

```
293 Возвращает GetApproxRawBoneSize() + GetApproxRawCurveSize()
```

<a id="sym-1364881"></a>

## FCompressibleAnimData::GetApproxMemoryUsage

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 296 · function

```
uint64 FCompressibleAnimData::GetApproxMemoryUsage() const
```

AST · строки 296–303

```
298 Объявляет — const uint64 MemUsage = GetApproxRawSize() + TrackToSkeletonMapTable.GetAllocatedSize() + GetApproxRawDataArraySize(AdditiveBaseAnimationData) + BoneData.GetAllocatedSize();
302 Возвращает MemUsage
```

<a id="sym-1364882"></a>

## FCompressibleAnimData::FetchData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 305 · prototype

```
bool FCompressibleAnimData::FetchData(const ITargetPlatform * InPlatform)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313172)

<a id="sym-1364883"></a>

## FCompressibleAnimData::Update

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 307 · prototype

```
void FCompressibleAnimData::Update(struct FCompressedAnimSequence & CompressedData) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313178)

<a id="sym-1364884"></a>

## FCompressibleAnimData::AddReferencedObjects

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 309 · function

```
void FCompressibleAnimData::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 309–313

```
311 Вызывает Collector.AddReferencedObject(BoneCompressionSettings)
312 Вызывает Collector.AddReferencedObject(CurveCompressionSettings)
```

<a id="sym-1364885"></a>

## FCompressibleAnimData::IsCancelled

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 315 · function

```
bool FCompressibleAnimData::IsCancelled() const
```

Возвращает результат IsCancelledSignal.IsCancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает IsCancelledSignal.IsCancelled()
```

<a id="sym-1364886"></a>

## FCompressibleAnimData::BakeOutAdditiveIntoRawData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 323 · prototype

```
void FCompressibleAnimData::BakeOutAdditiveIntoRawData(const FFrameRate & SampleRate,TArray<FBoneAnimationTrack> & ResampledTrackData,TArray<FFloatCurve> & FloatCurves)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313160)

<a id="sym-1364887"></a>

## FCompressibleAnimData::ResampleAnimationTrackData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 324 · prototype

```
void FCompressibleAnimData::ResampleAnimationTrackData(const FFrameRate & SampleRate,TArray<FBoneAnimationTrack> & ResampledTrackData) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313167)

<a id="sym-1364888"></a>

## FCompressibleAnimData::WriteCompressionDataToJSON

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 327 · prototype

```
void FCompressibleAnimData::WriteCompressionDataToJSON(TArrayView<FName> OriginalTrackNames,TArrayView<FRawAnimSequenceTrack> FinalRawAnimationData,TArrayView<FName> FinalTrackNames) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313170)

<a id="sym-1364889"></a>

## FCompressedAnimDataBase::FCompressedAnimDataBase

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 399 · function

```
FCompressedAnimDataBase::FCompressedAnimDataBase(FCompressedAnimDataBase<OtherContainerMaker> & InCompressedData)
```

AST · строки 399–414

```
400 Инициализирует — : CompressedTrackOffsets(InCompressedData.CompressedTrackOffsets) , CompressedByteStream(InCompressedData.CompressedByteStream) , TranslationCodec(InCompressedData.TranslationCodec) , RotationCodec(InCompressedData.RotationCodec) , ScaleCodec(InCompressedData.ScaleCodec) , KeyEncodingFormat(InCompressedData.KeyEncodingFormat) , TranslationCompressionFormat(InCompressedData.TranslationCompressionFormat) , RotationCompressionFormat(InCompressedData.RotationCompressionFormat) , ScaleCompressionFormat(InCompressedData.ScaleCompressionFormat)
412 Записывает в CompressedScaleOffsets.OffsetData значение InCompressedData.CompressedScaleOffsets.OffsetData
413 Записывает в CompressedScaleOffsets.StripSize значение InCompressedData.CompressedScaleOffsets.StripSize
```

<a id="sym-1364890"></a>

## FCompressedAnimDataBase::FCompressedAnimDataBase

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 416 · function

```
FCompressedAnimDataBase::FCompressedAnimDataBase()
```

AST · строки 416–426

```
417 Инициализирует — : TranslationCodec(nullptr) , RotationCodec(nullptr) , ScaleCodec(nullptr) , KeyEncodingFormat((AnimationKeyFormat)0) , TranslationCompressionFormat((AnimationCompressionFormat)0) , RotationCompressionFormat((AnimationCompressionFormat)0) , ScaleCompressionFormat((AnimationCompressionFormat)0)
425 Пустое тело функции.
```

<a id="sym-1364891"></a>

## ICompressedAnimData::ICompressedAnimData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 439 · prototype

```
ICompressedAnimData::ICompressedAnimData()
```

Явное объявление · строки 439–439

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364892"></a>

## ICompressedAnimData::ICompressedAnimData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 440 · prototype

```
ICompressedAnimData::ICompressedAnimData(const ICompressedAnimData &)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313147)

<a id="sym-1364893"></a>

## ICompressedAnimData::operator =

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 441 · prototype

```
ICompressedAnimData & ICompressedAnimData::operator =(const ICompressedAnimData &)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313148)

<a id="sym-1364894"></a>

## ICompressedAnimData::~ICompressedAnimData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 444 · prototype

```
ICompressedAnimData::~ICompressedAnimData()
```

Явное объявление · строки 444–444

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364895"></a>

## ICompressedAnimData::SerializeCompressedData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 447 · prototype

```
void ICompressedAnimData::SerializeCompressedData(class FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313195)

<a id="sym-1364896"></a>

## ICompressedAnimData::SerializeCompressedData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 449 · prototype

```
void ICompressedAnimData::SerializeCompressedData(UObject * DataOwner,class FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313196)

<a id="sym-1364897"></a>

## ICompressedAnimData::Bind

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 450 · prototype

```
void ICompressedAnimData::Bind(const TArrayView<uint8> BulkData)
```

Явное объявление · строки 450–450

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364898"></a>

## ICompressedAnimData::GetApproxCompressedSize

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 452 · prototype

```
int64 ICompressedAnimData::GetApproxCompressedSize() const
```

Явное объявление · строки 452–452

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364899"></a>

## ICompressedAnimData::GetDebugString

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 453 · function

```
FString ICompressedAnimData::GetDebugString() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–453

```
453 Возвращает FString()
```

<a id="sym-1364900"></a>

## ICompressedAnimData::IsValid

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 454 · prototype

```
bool ICompressedAnimData::IsValid() const
```

Явное объявление · строки 454–454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364901"></a>

## FCompressibleAnimDataResult::FCompressibleAnimDataResult

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 468 · function

```
FCompressibleAnimDataResult::FCompressibleAnimDataResult()
```

AST · строки 468–473

```
469 Инициализирует — : CompressedByteStream() , AnimData() , Codec(nullptr) , CompressionUserData(nullptr)
473 Пустое тело функции.
```

<a id="sym-1364902"></a>

## RebaseTArrayView

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 477 · function

```
TArrayView<T> RebaseTArrayView(const TArrayView<T> & ArrayView,const uint8 * OriginalBase,const uint8 * NewBase)
```

AST · строки 477–486

```
479 Если (ArrayView.GetData() != nullptr)
481   Объявляет — uint32 Offset = ArrayView.GetData() - OriginalBase;
482   Объявляет — T* NewData = (T*)(NewBase + Offset);
483   Возвращает TArrayView<T>(NewData, ArrayView.Num())
485 Возвращает ArrayView
```

<a id="sym-1364903"></a>

## FUECompressedAnimDataMutable::FUECompressedAnimDataMutable

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 490 · prototype

```
FUECompressedAnimDataMutable::FUECompressedAnimDataMutable()
```

Явное объявление · строки 490–490

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364904"></a>

## FUECompressedAnimDataMutable::BuildFinalBuffer

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 492 · prototype

```
void FUECompressedAnimDataMutable::BuildFinalBuffer(TArray<uint8> & OutCompressedByteStream)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313194)

<a id="sym-1364905"></a>

## FUECompressedAnimDataMutable::Bind

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 495 · function

```
void FUECompressedAnimDataMutable::Bind(const TArrayView<uint8> BulkData)
```

AST · строки 495–495

```
495 Пустое тело функции.
```

<a id="sym-1364906"></a>

## FUECompressedAnimDataMutable::GetApproxCompressedSize

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 496 · function

```
int64 FUECompressedAnimDataMutable::GetApproxCompressedSize() const
```

AST · строки 496–496

```
496 Возвращает (int64)CompressedTrackOffsets.GetTypeSize() * (int64)CompressedTrackOffsets.Num() + (int64)CompressedByteStream.Num() + (int64)CompressedScaleOffsets.GetMemorySize()
```

<a id="sym-1364907"></a>

## FUECompressedAnimDataMutable::IsValid

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 497 · function

```
bool FUECompressedAnimDataMutable::IsValid() const
```

AST · строки 497–497

```
497 Возвращает CompressedByteStream.Num() > 0 || (TranslationCompressionFormat == ACF_Identity && RotationCompressionFormat == ACF_Identity && ScaleCompressionFormat == ACF_Identity)
```

<a id="sym-1364908"></a>

## FUECompressedAnimData::FUECompressedAnimData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 502 · prototype

```
FUECompressedAnimData::FUECompressedAnimData()
```

Явное объявление · строки 502–502

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364909"></a>

## FUECompressedAnimData::FUECompressedAnimData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 504 · function

```
FUECompressedAnimData::FUECompressedAnimData(FUECompressedAnimDataMutable & InCompressedData)
```

AST · строки 504–507

```
505 Инициализирует — : ICompressedAnimData(InCompressedData) , FCompressedAnimDataBase(InCompressedData)
507 Пустое тело функции.
```

<a id="sym-1364910"></a>

## FUECompressedAnimData::InitViewsFromBuffer

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 509 · prototype

```
void FUECompressedAnimData::InitViewsFromBuffer(const TArrayView<uint8> BulkData)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313181)

<a id="sym-1364911"></a>

## FUECompressedAnimData::ByteSwapData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 512 · prototype

```
void FUECompressedAnimData::ByteSwapData(TArrayView<uint8> CompresedData,TArchive & MemoryStream)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313192)

<a id="sym-1364912"></a>

## FUECompressedAnimData::ByteSwapIn

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 514 · function

```
void FUECompressedAnimData::ByteSwapIn(TArrayView<uint8> CompressedData,FMemoryReader & MemoryStream)
```

Передаёт управление ByteSwapData с аргументами CompressedData, MemoryStream. Сам вызов записан как отдельная инструкция.

AST · строки 514–514

```
514 Вызывает ByteSwapData(CompressedData, MemoryStream)
```

<a id="sym-1364913"></a>

## FUECompressedAnimData::ByteSwapOut

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 515 · function

```
void FUECompressedAnimData::ByteSwapOut(TArrayView<uint8> CompressedData,FMemoryWriter & MemoryStream)
```

Передаёт управление ByteSwapData с аргументами CompressedData, MemoryStream. Сам вызов записан как отдельная инструкция.

AST · строки 515–515

```
515 Вызывает ByteSwapData(CompressedData, MemoryStream)
```

<a id="sym-1364914"></a>

## FUECompressedAnimData::SerializeCompressedData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 518 · prototype

```
void FUECompressedAnimData::SerializeCompressedData(class FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313186)

Комментарий исходника

```
ICompressedAnimData implementation
```

<a id="sym-1364915"></a>

## FUECompressedAnimData::Bind

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 519 · function

```
void FUECompressedAnimData::Bind(const TArrayView<uint8> BulkData)
```

Передаёт управление InitViewsFromBuffer с аргументами BulkData. Сам вызов записан как отдельная инструкция.

AST · строки 519–519

```
519 Вызывает InitViewsFromBuffer(BulkData)
```

<a id="sym-1364916"></a>

## FUECompressedAnimData::GetApproxCompressedSize

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 521 · function

```
int64 FUECompressedAnimData::GetApproxCompressedSize() const
```

AST · строки 521–521

```
521 Возвращает (int64)CompressedTrackOffsets.GetTypeSize() * (int64)CompressedTrackOffsets.Num() + (int64)CompressedByteStream.Num() + (int64)CompressedScaleOffsets.GetMemorySize()
```

<a id="sym-1364917"></a>

## FUECompressedAnimData::GetDebugString

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 522 · prototype

```
FString FUECompressedAnimData::GetDebugString() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313187)

<a id="sym-1364918"></a>

## FUECompressedAnimData::IsValid

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 523 · function

```
bool FUECompressedAnimData::IsValid() const
```

AST · строки 523–523

```
523 Возвращает CompressedByteStream.Num() > 0 || (TranslationCompressionFormat == ACF_Identity && RotationCompressionFormat == ACF_Identity && ScaleCompressionFormat == ACF_Identity)
```

<a id="sym-1364919"></a>

## UE::Animation::Private::OnInvalidMaybeMappedAllocatorNum

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 528 · prototype

```
void UE::Animation::Private::OnInvalidMaybeMappedAllocatorNum(int32 NewNum,SIZE_T NumBytesPerElement)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 606](symbols-1365.md#sym-1364924)

<a id="sym-1364920"></a>

## TMaybeMappedAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 545 · function

```
TMaybeMappedAllocator::ForAnyElementType::ForAnyElementType()
```

AST · строки 545–549

```
546 Инициализирует — : Data(nullptr) , MappedHandle(nullptr) , MappedRegion(nullptr)
549 Пустое тело функции.
```

<a id="sym-1364921"></a>

## TMaybeMappedAllocator::ForAnyElementType::MoveToEmpty

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 556 · function

```
void TMaybeMappedAllocator::ForAnyElementType::MoveToEmpty(ForAnyElementType & Other)
```

AST · строки 556–570

```
558 Вызывает checkSlow(this != &Other)
560 Вызывает Reset()
562 Записывает в Data значение Other.Data
563 Записывает в Other.Data значение nullptr
565 Записывает в MappedRegion значение Other.MappedRegion
566 Записывает в Other.MappedRegion значение nullptr
568 Записывает в MappedHandle значение Other.MappedHandle
569 Записывает в Other.MappedHandle значение nullptr
```

<a id="sym-1364922"></a>

## TMaybeMappedAllocator::ForAnyElementType::~ForAnyElementType

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 573 · function

```
TMaybeMappedAllocator::ForAnyElementType::~ForAnyElementType()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 573–576

```
575 Вызывает Reset()
```

<a id="sym-1364923"></a>

## TMaybeMappedAllocator::ForAnyElementType::GetAllocation

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 579 · function

```
FScriptContainerElement * TMaybeMappedAllocator::ForAnyElementType::GetAllocation() const
```

AST · строки 579–582

```
581 Возвращает Data
```

<a id="sym-1364924"></a>

## TMaybeMappedAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 583 · function

```
void TMaybeMappedAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

AST · строки 583–613

```
589 Если (MappedRegion || MappedHandle)
591   Вызывает check(NewMax == 0)
593   Операция — delete MappedRegion
594   Операция — delete MappedHandle
595   Записывает в MappedRegion значение nullptr
596   Записывает в MappedHandle значение nullptr
597   Записывает в Data значение nullptr
599 Иначе
599   Если (Data || NewMax)
601     Операция — static_assert(sizeof(int32) <= sizeof(SIZE_T), "SIZE_T is expected to be larger than int32");
604     Если (UNLIKELY(NewMax < 0 || NumBytesPerElement < 1 || NumBytesPerElement > (SIZE_T)MAX_int32))
606       Вызывает UE::Animation::Private::OnInvalidMaybeMappedAllocatorNum(NewMax, NumBytesPerElement)
611     Записывает в Data значение (FScriptContainerElement*)FMemory::Realloc(Data, NewMax*NumBytesPerElement, Alignment)
```

<a id="sym-1364925"></a>

## TMaybeMappedAllocator::ForAnyElementType::CalculateSlackReserve

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 614 · function

```
SizeType TMaybeMappedAllocator::ForAnyElementType::CalculateSlackReserve(SizeType NewMax,SIZE_T NumBytesPerElement) const
```

AST · строки 614–618

```
616 Вызывает check(!MappedHandle && !MappedRegion)
617 Возвращает DefaultCalculateSlackReserve(NewMax, NumBytesPerElement, true, Alignment)
```

<a id="sym-1364926"></a>

## TMaybeMappedAllocator::ForAnyElementType::CalculateSlackShrink

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 619 · function

```
SizeType TMaybeMappedAllocator::ForAnyElementType::CalculateSlackShrink(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 619–623

```
621 Вызывает check(!MappedHandle && !MappedRegion)
622 Возвращает DefaultCalculateSlackShrink(NewMax, CurrentMax, NumBytesPerElement, true, Alignment)
```

<a id="sym-1364927"></a>

## TMaybeMappedAllocator::ForAnyElementType::CalculateSlackGrow

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 624 · function

```
SizeType TMaybeMappedAllocator::ForAnyElementType::CalculateSlackGrow(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 624–628

```
626 Вызывает check(!MappedHandle && !MappedRegion)
627 Возвращает DefaultCalculateSlackGrow(NewMax, CurrentMax, NumBytesPerElement, true, Alignment)
```

<a id="sym-1364928"></a>

## TMaybeMappedAllocator::ForAnyElementType::GetAllocatedSize

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 630 · function

```
SIZE_T TMaybeMappedAllocator::ForAnyElementType::GetAllocatedSize(SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 630–633

```
632 Возвращает CurrentMax * NumBytesPerElement
```

<a id="sym-1364929"></a>

## TMaybeMappedAllocator::ForAnyElementType::HasAllocation

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 635 · function

```
bool TMaybeMappedAllocator::ForAnyElementType::HasAllocation() const
```

AST · строки 635–638

```
637 Возвращает !!Data
```

<a id="sym-1364930"></a>

## TMaybeMappedAllocator::ForAnyElementType::GetInitialCapacity

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 640 · function

```
SizeType TMaybeMappedAllocator::ForAnyElementType::GetInitialCapacity() const
```

AST · строки 640–643

```
642 Возвращает 0
```

<a id="sym-1364931"></a>

## TMaybeMappedAllocator::ForAnyElementType::AcceptFileMapping

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 645 · function

```
void TMaybeMappedAllocator::ForAnyElementType::AcceptFileMapping(IMappedFileHandle * InMappedHandle,IMappedFileRegion * InMappedRegion,void * MallocPtr)
```

AST · строки 645–660

```
647 Вызывает check(!MappedHandle && !Data)
648 Вызывает Reset()
649 Если (InMappedHandle || InMappedRegion)
651   Записывает в MappedHandle значение InMappedHandle
652   Записывает в MappedRegion значение InMappedRegion
653   Записывает в Data значение (FScriptContainerElement*)MappedRegion->GetMappedPtr()
655 Иначе
657   Записывает в Data значение (FScriptContainerElement*)MallocPtr
659 Вызывает check(IsAligned(Data, alignof(FScriptContainerElement)))
```

<a id="sym-1364932"></a>

## TMaybeMappedAllocator::ForAnyElementType::IsMapped

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 662 · function

```
bool TMaybeMappedAllocator::ForAnyElementType::IsMapped() const
```

AST · строки 662–665

```
664 Возвращает MappedRegion || MappedHandle
```

<a id="sym-1364933"></a>

## TMaybeMappedAllocator::ForAnyElementType::Reset

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 672 · function

```
void TMaybeMappedAllocator::ForAnyElementType::Reset()
```

AST · строки 672–687

```
674 Если (MappedRegion || MappedHandle)
676   Операция — delete MappedRegion
677   Операция — delete MappedHandle
678   Записывает в MappedRegion значение nullptr
679   Записывает в MappedHandle значение nullptr
680   Записывает в Data значение nullptr
682 Если (Data)
684   Вызывает FMemory::Free(Data)
685   Записывает в Data значение nullptr
```

<a id="sym-1364934"></a>

## TMaybeMappedAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 690 · prototype

```
TMaybeMappedAllocator::ForAnyElementType::ForAnyElementType(const ForAnyElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1364935"></a>

## TMaybeMappedAllocator::ForAnyElementType::operator =

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 691 · prototype

```
ForAnyElementType & TMaybeMappedAllocator::ForAnyElementType::operator =(const ForAnyElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1364936"></a>

## TMaybeMappedAllocator::ForElementType::ForElementType

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 700 · function

```
TMaybeMappedAllocator::ForElementType::ForElementType()
```

AST · строки 700–701

```
701 Пустое тело функции.
```

<a id="sym-1364937"></a>

## TMaybeMappedAllocator::ForElementType::GetAllocation

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 703 · function

```
ElementType * TMaybeMappedAllocator::ForElementType::GetAllocation() const
```

AST · строки 703–706

```
705 Возвращает (ElementType*)ForAnyElementType::GetAllocation()
```

<a id="sym-1364938"></a>

## TMaybeMappedAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 711 · prototype

```
FORCENOINLINE void TMaybeMappedAllocator::ForAnyElementType::ResizeAllocation(SizeType PreviousNumElements,SizeType NumElements,SIZE_T NumBytesPerElement)
```

Комментарий исходника

```
Define the ResizeAllocation function with the regular alignment as exported to avoid bloat
```

<a id="sym-1364939"></a>

## TMaybeMappedArray::TMaybeMappedArray

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 717 · function

```
TMaybeMappedArray::TMaybeMappedArray()
```

AST · строки 717–719

```
718 Пустое тело функции.
```

<a id="sym-1364940"></a>

## TMaybeMappedArray::TMaybeMappedArray

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 720 · prototype

```
TMaybeMappedArray::TMaybeMappedArray(TMaybeMappedArray &&)
```

Явное объявление · строки 720–720

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364941"></a>

## TMaybeMappedArray::TMaybeMappedArray

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 721 · prototype

```
TMaybeMappedArray::TMaybeMappedArray(const TMaybeMappedArray &)
```

Явное объявление · строки 721–721

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364942"></a>

## TMaybeMappedArray::operator =

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 722 · prototype

```
TMaybeMappedArray & TMaybeMappedArray::operator =(TMaybeMappedArray &&)
```

Явное объявление · строки 722–722

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1364943"></a>

## TMaybeMappedArray::operator =

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 723 · prototype

```
TMaybeMappedArray & TMaybeMappedArray::operator =(const TMaybeMappedArray &)
```

Явное объявление · строки 723–723

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1364944"></a>

## TMaybeMappedArray::AcceptOwnedBulkDataPtr

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 725 · function

```
void TMaybeMappedArray::AcceptOwnedBulkDataPtr(FOwnedBulkDataPtr * OwnedPtr,int32 Num)
```

AST · строки 725–731

```
727 Записывает в this->ArrayNum значение Num
728 Записывает в this->ArrayMax значение Num
729 Вызывает this->AllocatorInstance.AcceptFileMapping(OwnedPtr->GetMappedHandle(), OwnedPtr->GetMappedRegion(), (void*)OwnedPtr->GetPointer())
730 Вызывает OwnedPtr->RelinquishOwnership()
```

<a id="sym-1364945"></a>

## FAnimCompressedCurveIndexedName::FAnimCompressedCurveIndexedName

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 745 · prototype

```
FAnimCompressedCurveIndexedName::FAnimCompressedCurveIndexedName()
```

Явное объявление · строки 745–745

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364946"></a>

## FAnimCompressedCurveIndexedName::operator <

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 747 · function

```
bool FAnimCompressedCurveIndexedName::operator <(const FAnimCompressedCurveIndexedName & InOther) const
```

Возвращает результат InOther.CurveName.FastLess с аргументами CurveName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–750

```
749 Возвращает InOther.CurveName.FastLess(CurveName)
```

<a id="sym-1364947"></a>

## operator <<

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 752 · function

```
FArchive & operator <<(FArchive & Ar,FAnimCompressedCurveIndexedName & Item)
```

Границы Ctags · строки 752–760

```
754 Операция — Ar << Item.CurveName
755 Если (Ar.IsCountingMemory())
757   Операция — Ar << Item.CurveIndex
759 Возвращает Ar
```

<a id="sym-1364948"></a>

## FCompressedAnimSequence::UE_NONCOPYABLE

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 773 · prototype

```
FCompressedAnimSequence::UE_NONCOPYABLE(FCompressedAnimSequence)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1364949"></a>

## FCompressedAnimSequence::FCompressedAnimSequence

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 822 · function

```
FCompressedAnimSequence::FCompressedAnimSequence()
```

AST · строки 822–826

```
823 Инициализирует — : BoneCompressionCodec(nullptr) , CurveCompressionCodec(nullptr) , CompressedRawDataSize(0)
826 Пустое тело функции.
```

<a id="sym-1364950"></a>

## FCompressedAnimSequence::SerializeCompressedData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 828 · prototype

```
void FCompressedAnimSequence::SerializeCompressedData(FArchive & Ar,bool bDDCData,UObject * DataOwner,USkeleton * Skeleton,UAnimBoneCompressionSettings * BoneCompressionSettings,UAnimCurveCompressionSettings * CurveCompressionSettings,bool bCanUseBulkData=true)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313201)

<a id="sym-1364951"></a>

## FCompressedAnimSequence::RebuildCurveIndexTable

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 830 · prototype

```
void FCompressedAnimSequence::RebuildCurveIndexTable()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313202)

<a id="sym-1364952"></a>

## FCompressedAnimSequence::GetSkeletonIndexFromTrackIndex

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 832 · function

```
int32 FCompressedAnimSequence::GetSkeletonIndexFromTrackIndex(const int32 TrackIndex) const
```

AST · строки 832–835

```
834 Возвращает CompressedTrackToSkeletonMapTable[TrackIndex].BoneTreeIndex
```

<a id="sym-1364953"></a>

## FCompressedAnimSequence::GetTrackIndexFromSkeletonIndex

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 837 · function

```
int32 FCompressedAnimSequence::GetTrackIndexFromSkeletonIndex(const int32 BoneIndex) const
```

AST · строки 837–840

```
839 Возвращает CompressedTrackToSkeletonMapTable.IndexOfByPredicate([BoneIndex](const FTrackToSkeletonMap& Entry) { return Entry.BoneTreeIndex == BoneIndex; })
```

<a id="sym-1364954"></a>

## FCompressedAnimSequence::GetTrackIndexFromSkeletonIndex::__anona225921c0302

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 839 · function

```
FCompressedAnimSequence::GetTrackIndexFromSkeletonIndex::__anona225921c0302(const FTrackToSkeletonMap& Entry)
```

Лямбда AST · строки 839–839

```
839 Захват лямбды — [BoneIndex]
839 Возвращает Entry.BoneTreeIndex == BoneIndex
```

<a id="sym-1364955"></a>

## FCompressedAnimSequence::GetMemorySize

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 843 · prototype

```
SIZE_T FCompressedAnimSequence::GetMemorySize() const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313204)

Комментарий исходника

```
Return the number of bytes used
```

<a id="sym-1364956"></a>

## FCompressedAnimSequence::Reset

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 845 · prototype

```
void FCompressedAnimSequence::Reset()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313205)

<a id="sym-1364957"></a>

## FCompressedAnimSequence::ClearCompressedBoneData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 847 · prototype

```
void FCompressedAnimSequence::ClearCompressedBoneData()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313206)

<a id="sym-1364958"></a>

## FCompressedAnimSequence::ClearCompressedCurveData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 849 · prototype

```
void FCompressedAnimSequence::ClearCompressedCurveData()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313207)

<a id="sym-1364959"></a>

## FCompressedAnimSequence::IsValid

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 851 · prototype

```
bool FCompressedAnimSequence::IsValid(const UAnimSequence * AnimSequence,bool bLogInformation=false) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313208)

<a id="sym-1364960"></a>

## FCompressedAnimSequence::IsBoneDataValid

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 852 · prototype

```
bool FCompressedAnimSequence::IsBoneDataValid(const UAnimSequence * AnimSequence,bool bLogInformation=false) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313209)

<a id="sym-1364961"></a>

## FCompressedAnimSequence::IsCurveDataValid

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 853 · prototype

```
bool FCompressedAnimSequence::IsCurveDataValid(const UAnimSequence * AnimSequence,bool bLogInformation=false) const
```

[Разбор связанной реализации](symbols-1314.md#sym-1313210)

<a id="sym-1364962"></a>

## FRootMotionReset::FRootMotionReset

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 859 · function

```
FRootMotionReset::FRootMotionReset(bool bInEnableRootMotion,ERootMotionRootLock::Type InRootMotionRootLock,bool bInForceRootLock,FTransform InAnimFirstFrame,bool bInIsValidAdditive)
```

AST · строки 859–866

```
860 Инициализирует — : AnimFirstFrame(InAnimFirstFrame) , RootMotionRootLock(InRootMotionRootLock) , bEnableRootMotion(bInEnableRootMotion) , bForceRootLock(bInForceRootLock) , bIsValidAdditive(bInIsValidAdditive)
865 Пустое тело функции.
```

<a id="sym-1364963"></a>

## FRootMotionReset::ResetRootBoneForRootMotion

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 878 · function

```
void FRootMotionReset::ResetRootBoneForRootMotion(FTransform & BoneTransform,const FTransform & RefPoseRootTransform) const
```

AST · строки 878–893

```
880 Выбор ветви — switch (RootMotionRootLock)
882   Ветка ERootMotionRootLock::AnimFirstFrame
882     Записывает в BoneTransform значение AnimFirstFrame
882     Выходит из ближайшего цикла или switch — break;
883   Ветка ERootMotionRootLock::Zero
883     Записывает в BoneTransform значение FTransform::Identity
883     Выходит из ближайшего цикла или switch — break;
884   Ветка default
885   Ветка ERootMotionRootLock::RefPose
885     Записывает в BoneTransform значение RefPoseRootTransform
885     Выходит из ближайшего цикла или switch — break;
888 Если (bIsValidAdditive && RootMotionRootLock != ERootMotionRootLock::AnimFirstFrame)
891   Вызывает BoneTransform.SetScale3D(BoneTransform.GetScale3D() - FVector(1.f))
```

<a id="sym-1364964"></a>

## FRootMotionReset::ResetRootBoneForRootMotion

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 895 · function

```
void FRootMotionReset::ResetRootBoneForRootMotion(FTransform & BoneTransform,const FBoneContainer & RequiredBones) const
```

AST · строки 895–898

```
897 Вызывает ResetRootBoneForRootMotion(BoneTransform, RequiredBones.GetRefPoseArray()[0])
```

<a id="sym-1364965"></a>

## UE::Anim::Compression::FAnimDDCKeyArgs::FAnimDDCKeyArgs

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 905 · prototype

```
UE::Anim::Compression::FAnimDDCKeyArgs::FAnimDDCKeyArgs(const UAnimSequenceBase & AnimSequence)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313213)

<a id="sym-1364966"></a>

## UE::Anim::Compression::FAnimDDCKeyArgs::FAnimDDCKeyArgs

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 906 · prototype

```
UE::Anim::Compression::FAnimDDCKeyArgs::FAnimDDCKeyArgs(const UAnimSequenceBase & AnimSequence,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313214)

<a id="sym-1364967"></a>

## UE::Anim::Compression::GetCompressionFrameRate

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 912 · prototype

```
FFrameRate UE::Anim::Compression::GetCompressionFrameRate(const UAnimSequence & AnimSequence,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313215)

<a id="sym-1364968"></a>

## GenerateGuidFromRawAnimData

Source/Runtime/Engine/Public/Animation/AnimCompressionTypes.h, строка 917 · prototype

```
FGuid GenerateGuidFromRawAnimData(const TArray<FRawAnimSequenceTrack> & RawAnimationData,const FRawCurveTracks & RawCurveData)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313222)

<a id="sym-1364969"></a>

## UE::Anim::ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/Animation/AnimCurveElementFlags.h, строка 24 · prototype

```
UE::Anim::ENUM_CLASS_FLAGS(ECurveElementFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1364970"></a>

## UE::Anim::FCurveElementFlags::FCurveElementFlags

Source/Runtime/Engine/Public/Animation/AnimCurveElementFlags.h, строка 29 · prototype

```
UE::Anim::FCurveElementFlags::FCurveElementFlags()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364971"></a>

## UE::Anim::FCurveElementFlags::FCurveElementFlags

Source/Runtime/Engine/Public/Animation/AnimCurveElementFlags.h, строка 31 · function

```
UE::Anim::FCurveElementFlags::FCurveElementFlags(FName InName)
```

AST · строки 31–33

```
32 Инициализирует — : Name(InName)
33 Пустое тело функции.
```

<a id="sym-1364972"></a>

## UE::Anim::FCurveElementFlags::FCurveElementFlags

Source/Runtime/Engine/Public/Animation/AnimCurveElementFlags.h, строка 35 · function

```
UE::Anim::FCurveElementFlags::FCurveElementFlags(FName InName,ECurveElementFlags InFlags)
```

AST · строки 35–38

```
36 Инициализирует — : Name(InName) , Flags(InFlags)
38 Пустое тело функции.
```

<a id="sym-1364973"></a>

## UE::Anim::ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/Animation/AnimCurveFilter.h, строка 31 · prototype

```
UE::Anim::ENUM_CLASS_FLAGS(ECurveFilterFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1364974"></a>

## UE::Anim::FCurveFilterElement::FCurveFilterElement

Source/Runtime/Engine/Public/Animation/AnimCurveFilter.h, строка 51 · prototype

```
UE::Anim::FCurveFilterElement::FCurveFilterElement()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1364975"></a>

## UE::Anim::FCurveFilterElement::FCurveFilterElement

Source/Runtime/Engine/Public/Animation/AnimCurveFilter.h, строка 53 · function

```
UE::Anim::FCurveFilterElement::FCurveFilterElement(FName InName)
```

AST · строки 53–55

```
54 Инициализирует — : Name(InName)
55 Пустое тело функции.
```

<a id="sym-1364976"></a>

## UE::Anim::FCurveFilterElement::FCurveFilterElement

Source/Runtime/Engine/Public/Animation/AnimCurveFilter.h, строка 57 · function

```
UE::Anim::FCurveFilterElement::FCurveFilterElement(FName InName,ECurveFilterFlags InFlags)
```

AST · строки 57–60

```
58 Инициализирует — : Name(InName) , Flags(InFlags)
60 Пустое тело функции.
```

<a id="sym-1364977"></a>

## UE::Anim::FCurveFilter::Empty

Source/Runtime/Engine/Public/Animation/AnimCurveFilter.h, строка 73 · function

```
void UE::Anim::FCurveFilter::Empty()
```

AST · строки 73–77

```
75 Вызывает Super::Empty()
76 Записывает в FilterMode значение ECurveFilterMode::None
```

<a id="sym-1364978"></a>

## UE::Anim::FCurveFilter::IsEmpty

Source/Runtime/Engine/Public/Animation/AnimCurveFilter.h, строка 79 · function

```
bool UE::Anim::FCurveFilter::IsEmpty() const
```

AST · строки 79–82

```
81 Возвращает FilterMode == ECurveFilterMode::None || (FilterMode == ECurveFilterMode::DisallowFiltered && Elements.Num() == 0)
```

<a id="sym-1364979"></a>

## UE::Anim::FCurveFilter::Add

Source/Runtime/Engine/Public/Animation/AnimCurveFilter.h, строка 84 · function

```
void UE::Anim::FCurveFilter::Add(FName InName,ECurveFilterFlags InFlags=ECurveFilterFlags::Filtered)
```

AST · строки 84–88

```
86 Вызывает Elements.Emplace(InName, InFlags)
87 Записывает в bSorted значение false
```

<a id="sym-1364980"></a>

## UE::Anim::FCurveFilter::AppendNames

Source/Runtime/Engine/Public/Animation/AnimCurveFilter.h, строка 91 · function

```
void UE::Anim::FCurveFilter::AppendNames(TArrayView<const FName> InNameArray)
```

AST · строки 91–99

```
93 Вызывает Elements.Reserve(Elements.Num() + InNameArray.Num())
94 Перебор — for(const FName& Name : InNameArray)
96   Вызывает Elements.Emplace(Name, ECurveFilterFlags::Filtered)
98 Записывает в bSorted значение false
```

<a id="sym-1364981"></a>

## UE::Anim::FCurveFilter::AppendNamedFlags

Source/Runtime/Engine/Public/Animation/AnimCurveFilter.h, строка 102 · function

```
void UE::Anim::FCurveFilter::AppendNamedFlags(std::initializer_list<TTuple<const FName,ECurveFilterFlags>> InInputArgs)
```

AST · строки 102–110

```
104 Вызывает Elements.Reserve(Elements.Num() + InInputArgs.size())
105 Перебор — for(const TTuple<const FName, ECurveFilterFlags>& Arg : InInputArgs)
107   Вызывает Elements.Emplace(Arg.Get<0>(), Arg.Get<1>())
109 Записывает в bSorted значение false
```

<a id="sym-1364982"></a>

## UE::Anim::FCurveFilter::SetFilterMode

Source/Runtime/Engine/Public/Animation/AnimCurveFilter.h, строка 113 · function

```
void UE::Anim::FCurveFilter::SetFilterMode(ECurveFilterMode InFilterMode)
```

Выполняет присваивание FilterMode из InFilterMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–116

```
115 Записывает в FilterMode значение InFilterMode
```

<a id="sym-1364983"></a>

## FAnimCurveType::FAnimCurveType

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 26 · function

```
FAnimCurveType::FAnimCurveType(bool bInMorphtarget=false,bool bInMaterial=false)
```

AST · строки 26–30

```
27 Инициализирует — : bMaterial(bInMaterial) , bMorphtarget(bInMorphtarget)
29 Пустое тело функции.
```

<a id="sym-1364984"></a>

## FCurveMetaData::Serialize

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 56 · prototype

```
bool FCurveMetaData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1314.md#sym-1313263)

<a id="sym-1364985"></a>

## FCurveMetaData::FCurveMetaData

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 58 · prototype

```
FCurveMetaData::FCurveMetaData()
```

[Разбор связанной реализации](symbols-1314.md#sym-1313264)

<a id="sym-1364986"></a>

## IInterface_AnimCurveMetaData::ForEachCurveMetaData

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 77 · prototype

```
void IInterface_AnimCurveMetaData::ForEachCurveMetaData(const TFunctionRef<void (FName,const FCurveMetaData &)> & InFunction) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364987"></a>

## IInterface_AnimCurveMetaData::GetNumCurveMetaData

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 80 · prototype

```
int32 IInterface_AnimCurveMetaData::GetNumCurveMetaData() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364988"></a>

## IInterface_AnimCurveMetaData::GetCurveMetaData

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 87 · prototype

```
const FCurveMetaData * IInterface_AnimCurveMetaData::GetCurveMetaData(FName InCurveName) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364989"></a>

## IInterface_AnimCurveMetaData::AddCurveMetaData

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 95 · prototype

```
bool IInterface_AnimCurveMetaData::AddCurveMetaData(FName InCurveName,bool bInTransact=true)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364990"></a>

## IInterface_AnimCurveMetaData::GetCurveMetaData

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 102 · prototype

```
FCurveMetaData * IInterface_AnimCurveMetaData::GetCurveMetaData(FName InCurveName)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364991"></a>

## IInterface_AnimCurveMetaData::GetCurveMetaDataNames

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 108 · prototype

```
void IInterface_AnimCurveMetaData::GetCurveMetaDataNames(TArray<FName> & OutNames) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364992"></a>

## IInterface_AnimCurveMetaData::RefreshBoneIndices

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 114 · function

```
void IInterface_AnimCurveMetaData::RefreshBoneIndices(USkeleton * InSkeleton)
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1364993"></a>

## IInterface_AnimCurveMetaData::GetVersionNumber

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 117 · prototype

```
uint16 IInterface_AnimCurveMetaData::GetVersionNumber() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364994"></a>

## IInterface_AnimCurveMetaData::RenameCurveMetaData

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 127 · prototype

```
bool IInterface_AnimCurveMetaData::RenameCurveMetaData(FName OldName,FName NewName)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364995"></a>

## IInterface_AnimCurveMetaData::RemoveCurveMetaData

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 134 · prototype

```
bool IInterface_AnimCurveMetaData::RemoveCurveMetaData(FName CurveName)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364996"></a>

## IInterface_AnimCurveMetaData::RemoveCurveMetaData

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 141 · prototype

```
bool IInterface_AnimCurveMetaData::RemoveCurveMetaData(TArrayView<FName> CurveNames)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364997"></a>

## IInterface_AnimCurveMetaData::RegisterOnCurveMetaDataChanged

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 148 · prototype

```
FDelegateHandle IInterface_AnimCurveMetaData::RegisterOnCurveMetaDataChanged(const FSimpleMulticastDelegate::FDelegate & InOnCurveMetaDataChanged)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364998"></a>

## IInterface_AnimCurveMetaData::GetCurveMetaDataMaterial

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 155 · prototype

```
bool IInterface_AnimCurveMetaData::GetCurveMetaDataMaterial(FName CurveName) const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1364999"></a>

## IInterface_AnimCurveMetaData::GetCurveMetaDataMorphTarget

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 162 · prototype

```
bool IInterface_AnimCurveMetaData::GetCurveMetaDataMorphTarget(FName CurveName) const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1365000"></a>

## IInterface_AnimCurveMetaData::SetCurveMetaDataMaterial

Source/Runtime/Engine/Public/Animation/AnimCurveMetadata.h, строка 169 · prototype

```
void IInterface_AnimCurveMetaData::SetCurveMetaDataMaterial(FName CurveName,bool bOverrideMaterial)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```


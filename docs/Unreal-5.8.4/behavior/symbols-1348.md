# Записи 1347001–1348000

[По модулям](README.md) · [Предыдущий том](symbols-1347.md) · [Следующий том](symbols-1349.md)

<a id="sym-1347001"></a>

## FVolumetricLightmapGridStreamingManager::AddLevel

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 135 · function

```
void FVolumetricLightmapGridStreamingManager::AddLevel(class ULevel * Level)
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-1347002"></a>

## FVolumetricLightmapGridStreamingManager::RemoveLevel

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 136 · function

```
void FVolumetricLightmapGridStreamingManager::RemoveLevel(class ULevel * Level)
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-1347003"></a>

## FVolumetricLightmapGridStreamingManager::NotifyLevelOffset

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 138 · function

```
void FVolumetricLightmapGridStreamingManager::NotifyLevelOffset(class ULevel * Level,const FVector & Offset)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 138–138

```
138 Вызывает check(false)
```

<a id="sym-1347004"></a>

## FVolumetricLightmapGridStreamingManager::GetNumWantingResources

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 139 · function

```
int32 FVolumetricLightmapGridStreamingManager::GetNumWantingResources() const
```

Возвращает результат Owner->GetNumPendingRequests без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает Owner->GetNumPendingRequests()
```

<a id="sym-1347005"></a>

## FVolumetricLightmapGridManager::FVolumetricLightmapGridManager

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 146 · function

```
FVolumetricLightmapGridManager::FVolumetricLightmapGridManager(UWorld * InWorld,FVolumetricLightMapGridDesc * InGrid)
```

AST · строки 146–152

```
147 Инициализирует — : World(InWorld) , Registry(InWorld->PersistentLevel->MapBuildData) , Grid(InGrid)
151 Записывает в StreamingManager значение MakeUnique<FVolumetricLightmapGridStreamingManager>(this)
```

<a id="sym-1347006"></a>

## FVolumetricLightmapGridManager::~FVolumetricLightmapGridManager

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 154 · function

```
FVolumetricLightmapGridManager::~FVolumetricLightmapGridManager()
```

AST · строки 154–157

```
156 Вызывает check(LoadedCells.IsEmpty())
```

<a id="sym-1347007"></a>

## FVolumetricLightmapGridManager::GetNumPendingRequests

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 159 · function

```
int32 FVolumetricLightmapGridManager::GetNumPendingRequests()
```

AST · строки 159–163

```
161 Объявляет — FScopeLock PendingRequestsLock(&PendingRequestsCriticalSection);
162 Возвращает PendingCellRequests.Num()
```

<a id="sym-1347008"></a>

## FVolumetricLightmapGridManager::WaitForPendingRequest

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 165 · function

```
int32 FVolumetricLightmapGridManager::WaitForPendingRequest(float TimeLimit)
```

AST · строки 165–179

```
167 Объявляет — bool bTimedOut = TimedExecution(PendingCellRequests, TimeLimit, [this](float TimeLimit, FCellRequest& Request) -> ETimedExecutionControl { if (Request.IORequest && Request.IORequest->WaitCompletion(TimeLimit)) { ProcessRequests(); return ETimedExecutionControl::Restart; // Restart iteration once requests have been processded since PendingCellRequests is modified by ProcessRequests() } return ETimedExecutionControl::Continue; });
178 Возвращает PendingCellRequests.Num()
```

<a id="sym-1347009"></a>

## FVolumetricLightmapGridManager::WaitForPendingRequest::__anonc384224a0102

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 168 · function

```
ETimedExecutionControl FVolumetricLightmapGridManager::WaitForPendingRequest::__anonc384224a0102(float TimeLimit, FCellRequest& Request)
```

Лямбда AST · строки 168–176

```
167 Захват лямбды — [this]
169 Если (Request.IORequest && Request.IORequest->WaitCompletion(TimeLimit))
171   Вызывает ProcessRequests()
172   Возвращает ETimedExecutionControl::Restart
175 Возвращает ETimedExecutionControl::Continue
```

<a id="sym-1347010"></a>

## FVolumetricLightmapGridManager::ReleaseCellData

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 182 · function

```
void FVolumetricLightmapGridManager::ReleaseCellData(FLoadedCellData * LoadedCell,FSceneInterface * InScene)
```

AST · строки 182–199

```
184 Если (LoadedCell->Data)
186   Объявляет — FVolumetricLightMapGridCell* Cell = LoadedCell->Cell;
187   Вызывает UE_LOGF(LogVolumetricLightmapStreaming, Log, "Releasing cell data for streaming cell %i (%p, %ls)", Cell->CellID, Cell, *World->GetFullName())
189   Объявляет — FPrecomputedVolumetricLightmapData* Data = LoadedCell->Data;
190   Записывает в LoadedCell->Data значение nullptr
192   Вызывает ENQUEUE_RENDER_COMMAND(DeleteVolumetricLightDataCommand) ([Data] (FRHICommandListBase&) { Data->ReleaseResource(); delete(Data); })
```

<a id="sym-1347011"></a>

## FVolumetricLightmapGridManager::ReleaseCellData::__anonc384224a0202

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 194 · function

```
FVolumetricLightmapGridManager::ReleaseCellData::__anonc384224a0202(FRHICommandListBase&)
```

Лямбда AST · строки 194–197

```
193 Захват лямбды — [Data]
195 Вызывает Data->ReleaseResource()
196 Операция — delete(Data)
```

<a id="sym-1347012"></a>

## FVolumetricLightmapGridManager::RemoveFromScene

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 201 · function

```
void FVolumetricLightmapGridManager::RemoveFromScene(FSceneInterface * InScene)
```

AST · строки 201–222

```
204 Вызывает WaitForPendingRequest(0.0f)
206 Перебор — for (auto& It : LoadedCells)
208   Объявляет — FLoadedCellData& LoadedCell = It.Value;
209   Объявляет — FVolumetricLightMapGridCell* GridCell = It.Key;
211   Если (LoadedCell.Lightmap)
213     Вызывает LoadedCell.Lightmap->RemoveFromScene(InScene)
216   Вызывает ReleaseCellData(&LoadedCell, InScene)
219 Вызывает LoadedCells.Reset()
221 Вызывает StreamingManager.Reset()
```

<a id="sym-1347013"></a>

## FVolumetricLightmapGridManager::RequestVolumetricLightMapCell

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 224 · function

```
void FVolumetricLightmapGridManager::RequestVolumetricLightMapCell(FCellRequest & InCellRequest)
```

AST с фрагментами · строки 224–298

```
226 Объявляет — FVolumetricLightMapGridCell* Cell = InCellRequest.Cell;
227 Вызывает check(Cell)
230 Вызывает check(!InCellRequest.Data)
232 Если (!Cell->BulkData.GetElementCount())
234   Записывает в InCellRequest.Status значение FCellRequest::Ready
235   Завершает вызов без значения
238 Объявляет — FBulkDataIORequestCallBack RequestCallback = [Cell, this](bool bWasCancelled, IBulkDataIORequest* IORequest) { if (!bWasCancelled) { void* Memory = IORequest->GetReadResults(); if (Memory) { FMemoryView MemoryView(Memory, IORequest->GetSize()); FVersionedMemoryReaderView FileDataAr(MemoryView, true); FPrecomputedVolumetricLightmapData* Data = nullptr; FileDataAr << Data; { FScopeLock PendingRequestsLock(&PendingRequestsCriticalSection); FCellRequest* Request = PendingCellRequests.FindByPredicate([Cell](FCellRequest& Request) { return Request.Cell == Cell; }); check(Request); UE_LOGF(LogVolumetricLightmapStreaming, Log, "IO Request Callback for streaming cell %i (%p, %ls)", Cell->CellID, Cell, *this->World->GetFullName()); check(Data); check(!Request->Data); // redundant check added because this runs in the async thread Request->Data = Data; } FMemory::Free(Memory); } } else { check(!IORequest->GetReadResults()); } };
274 Вызывает TRACE_IOSTORE_METADATA_SCOPE_TAG("PrecomputedVolumetricLightmap")
276 Если (!Cell->BulkData.IsBulkDataLoaded())
278   Вызывает UE_LOGF(LogVolumetricLightmapStreaming, Log, "Request streaming for cell %i (%p, %ls)", Cell->CellID, Cell, *World->GetFullName())
279   Записывает в InCellRequest.IORequest значение Cell->BulkData.CreateStreamingRequest(AIOP_Normal, &RequestCallback, nullptr)
280   Записывает в InCellRequest.Status значение FCellRequest::Requested
282 Ветка препроцессора — #if WITH_EDITOR
283   Операция — else { UE_LOGF(LogVolumetricLightmapStreaming, Log, "Loading streaming cell %i (%p, %ls) without streaming it", Cell->CellID, Cell, *World->GetFullName())
287   Вызывает Grid->LoadVolumetricLightMapCell(*Cell, InCellRequest.Data)
288   Записывает в InCellRequest.Status значение FCellRequest::Ready
289   Фрагмент с неоднозначным синтаксисом — }
290   Ветка препроцессора — #else
291     Операция — else { // We should never end up in this state in non-editor builds check(false)
295     Записывает в InCellRequest.Status значение FCellRequest::Ready
296   Фрагмент с неоднозначным синтаксисом — }
```

<a id="sym-1347014"></a>

## FVolumetricLightmapGridManager::RequestVolumetricLightMapCell::__anonc384224a0302

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 239 · function

```
FVolumetricLightmapGridManager::RequestVolumetricLightMapCell::__anonc384224a0302(bool bWasCancelled, IBulkDataIORequest* IORequest)
```

Лямбда AST · строки 239–272

```
238 Захват лямбды — [Cell, this]
240 Если (!bWasCancelled)
242   Объявляет — void* Memory = IORequest->GetReadResults();
243   Если (Memory)
245     Объявляет — FMemoryView MemoryView(Memory, IORequest->GetSize());
247     Объявляет — FVersionedMemoryReaderView FileDataAr(MemoryView, true);
248     Объявляет — FPrecomputedVolumetricLightmapData* Data = nullptr;
250     Операция — FileDataAr << Data
253     Объявляет — FScopeLock PendingRequestsLock(&PendingRequestsCriticalSection);
255     Объявляет — FCellRequest* Request = PendingCellRequests.FindByPredicate([Cell](FCellRequest& Request) { return Request.Cell == Cell; });
256     Вызывает check(Request)
258     Вызывает UE_LOGF(LogVolumetricLightmapStreaming, Log, "IO Request Callback for streaming cell %i (%p, %ls)", Cell->CellID, Cell, *this->World->GetFullName())
260     Вызывает check(Data)
261     Вызывает check(!Request->Data)
262     Записывает в Request->Data значение Data
265     Вызывает FMemory::Free(Memory)
268 Иначе
270   Вызывает check(!IORequest->GetReadResults())
```

<a id="sym-1347015"></a>

## FVolumetricLightmapGridManager::RequestVolumetricLightMapCell::__anonc384224a0302::__anonc384224a0402

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 255 · function

```
FVolumetricLightmapGridManager::RequestVolumetricLightMapCell::__anonc384224a0302::__anonc384224a0402(FCellRequest& Request)
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — [Cell]
255 Возвращает Request.Cell == Cell
```

<a id="sym-1347016"></a>

## FVolumetricLightmapGridManager::UpdateBounds

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 300 · function

```
void FVolumetricLightmapGridManager::UpdateBounds(const FBox & InBounds)
```

AST · строки 300–385

```
302 Вызывает UE_LOGF(LogVolumetricLightmapStreaming, Verbose, "Updating bounds: %ls, for : %ls", *InBounds.ToString(), *World->GetFullName())
304 Объявляет — FScopeLock PendingRequestsLock(&PendingRequestsCriticalSection);
307 Вызывает check(Grid)
310 Объявляет — TArray<FVolumetricLightMapGridCell*> IntersectingCells = Grid->GetIntersectingCells(InBounds, true);
313 Объявляет — TArray<FVolumetricLightMapGridCell*> CellsToRequest;
315 Объявляет — TSet<FVolumetricLightMapGridCell*> CellsToRemove;
316 Вызывает LoadedCells.GetKeys(CellsToRemove)
318 Перебор — for (FVolumetricLightMapGridCell* Cell : IntersectingCells)
320   Если (FLoadedCellData* LoadedCell = LoadedCells.Find(Cell))
322     Вызывает CellsToRemove.Remove(Cell)
324   Иначе
326     Вызывает CellsToRequest.Add(Cell)
331 Перебор — for (FVolumetricLightMapGridCell* Cell : CellsToRequest)
333   Если (!PendingCellRequests.ContainsByPredicate([Cell](FCellRequest& Request) { return Request.Cell == Cell; }))
335     Объявляет — FCellRequest Request { .Cell = Cell };
337     Вызывает RequestVolumetricLightMapCell(Request)
339     Вызывает PendingCellRequests.Add(Request)
343 Ветка препроцессора — #if DO_CHECK
346   Перебор — for (FVolumetricLightMapGridCell* Cell : CellsToRemove)
348     Вызывает check(!PendingCellRequests.FindByPredicate([Cell](FCellRequest& InRequest) { return InRequest.Cell == Cell; }))
368 Перебор — for (FVolumetricLightMapGridCell* Cell : CellsToRemove)
370   Объявляет — FLoadedCellData& LoadedCell = LoadedCells[Cell];
371   Если (LoadedCell.Lightmap)
373     Вызывает LoadedCell.Lightmap->RemoveFromScene(World->Scene)
376   Вызывает verify(LoadedCells.Remove(Cell) > 0)
378   Вызывает ReleaseCellData(&LoadedCell, World->Scene)
382 Записывает в Bounds значение InBounds
384 Вызывает ProcessRequests()
```

<a id="sym-1347017"></a>

## FVolumetricLightmapGridManager::UpdateBounds::__anonc384224a0502

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 333 · function

```
FVolumetricLightmapGridManager::UpdateBounds::__anonc384224a0502(FCellRequest& Request)
```

Лямбда AST · строки 333–333

```
333 Захват лямбды — [Cell]
333 Возвращает Request.Cell == Cell
```

<a id="sym-1347018"></a>

## FVolumetricLightmapGridManager::UpdateBounds::__anonc384224a0602

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 348 · function

```
FVolumetricLightmapGridManager::UpdateBounds::__anonc384224a0602(FCellRequest& InRequest)
```

Лямбда AST · строки 348–348

```
348 Захват лямбды — [Cell]
348 Возвращает InRequest.Cell == Cell
```

<a id="sym-1347019"></a>

## FVolumetricLightmapGridManager::ProcessRequests

Source/Runtime/Engine/Private/PrecomputedVolumetricLightmapStreaming.cpp, строка 387 · function

```
int32 FVolumetricLightmapGridManager::ProcessRequests()
```

AST · строки 387–449

```
389 Объявляет — FScopeLock PendingRequestsLock(&PendingRequestsCriticalSection);
391 Объявляет — TArray<FCellRequest*> CellsToAdd;
395 Объявляет — TArray<FCellRequest> UpdatedRequests;
397 Перебор — for (FCellRequest& Request : PendingCellRequests)
399   Если (Request.Status == FCellRequest::Ready)
401     Вызывает check(Request.Data)
402     Вызывает check(!Request.IORequest)
403     Вызывает CellsToAdd.Add(&Request)
405   Иначе
405     Если (Request.Status == FCellRequest::Requested)
407       Если (Request.IORequest->PollCompletion())
409         Вызывает check(Request.Data)
410         Вызывает CellsToAdd.Add(&Request)
412         Операция — delete Request.IORequest
413         Записывает в Request.IORequest значение nullptr
414         Записывает в Request.Status значение FCellRequest::Ready
416       Иначе
418         Вызывает UpdatedRequests.Add(Request)
421     Иначе
423       Вызывает checkf(false, TEXT("Unexpected request status\n"))
428 Перебор — for (FCellRequest* FCellRequest : CellsToAdd)
430   Объявляет — FLoadedCellData LoadedCell { .Data = FCellRequest->Data, .Cell = FCellRequest->Cell };
432   Если (LoadedCell.Data)
434     Записывает в LoadedCell.Lightmap значение new FPrecomputedVolumetricLightmap()
435     Вызывает LoadedCell.Lightmap->AddToScene(World->Scene, Registry, LoadedCell.Data, false)
437   Иначе
439     Вызывает check(LoadedCell.Cell->BulkData.GetElementCount() == 0)
442   Вызывает LoadedCells.Add(LoadedCell.Cell, LoadedCell)
446 Записывает в PendingCellRequests значение MoveTemp(UpdatedRequests)
448 Возвращает PendingCellRequests.Num()
```

<a id="sym-1347020"></a>

## FPreviewScene::FPreviewScene

Source/Runtime/Engine/Private/PreviewScene.cpp, строка 28 · function

```
FPreviewScene::FPreviewScene(FPreviewScene::ConstructionValues CVS)
```

AST · строки 28–103

```
29 Инициализирует — : PreviewWorld(nullptr) , bForceAllUsedMipsResident(CVS.bForceMipsResident)
32 Объявляет — EObjectFlags NewObjectFlags = RF_NoFlags;
33 Если (CVS.bTransactional)
35   Записывает в NewObjectFlags значение RF_Transactional
38 Записывает в PreviewWorld значение NewObject<UWorld>(GetTransientPackage(), NAME_None, NewObjectFlags)
39 Записывает в PreviewWorld->WorldType значение CVS.bEditor ? EWorldType::EditorPreview : EWorldType::GamePreview
41 Объявляет — FWorldContext& WorldContext = GEngine->CreateNewWorldContext(PreviewWorld->WorldType);
42 Вызывает WorldContext.SetCurrentWorld(PreviewWorld)
44 Вызывает PreviewWorld->InitializeNewWorld(UWorld::InitializationValues() .AllowAudioPlayback(CVS.bAllowAudioPlayback) .CreatePhysicsScene(CVS.bCreatePhysicsScene) .RequiresHitProxies(CVS.bEditor) // Only Need hit proxies in an editor scene .CreateNavigation(false) .CreateAISystem(false) .ShouldSimulatePhysics(CVS.bShouldSimulatePhysics) .SetTransactional(CVS.bTransactional) .SetDefaultGameMode(CVS.DefaultGameMode) .ForceUseMovementComponentInNonGameWorld(CVS.bForceUseMovementComponentInNonGameWorld) .AllowLumenPrimitiveTrackingInPreviewWorld(CVS.bAllowLumenPrimitiveTrackingInPreviewWorld))
56 Объявляет — FURL URL = FURL();
60 Если (CVS.OwningGameInstance && PreviewWorld->WorldType == EWorldType::GamePreview)
62   Вызывает PreviewWorld->SetGameInstance(CVS.OwningGameInstance)
64   Объявляет — FWorldContext& PreviewWorldContext = GEngine->GetWorldContextFromWorldChecked(PreviewWorld);
65   Записывает в PreviewWorldContext.OwningGameInstance значение CVS.OwningGameInstance
66   Записывает в PreviewWorldContext.GameViewport значение CVS.OwningGameInstance->GetGameViewportClient()
67   Вызывает PreviewWorldContext.AddRef(PreviewWorld)
71   Если (CVS.DefaultGameMode)
73     Вызывает PreviewWorld->SetGameMode(URL)
75     Объявляет — AGameModeBase* Mode = PreviewWorld->GetAuthGameMode<AGameModeBase>();
76     Вызывает ensure(Mode)
80 Вызывает PreviewWorld->InitializeActorsForPlay(URL)
82 Если (CVS.bDefaultLighting)
84   Записывает в DirectionalLight значение NewObject<UDirectionalLightComponent>(GetTransientPackage(), NAME_None, RF_Transient)
85   Записывает в DirectionalLight->Intensity значение CVS.LightBrightness
86   Записывает в DirectionalLight->LightColor значение FColor::White
87   Записывает в DirectionalLight->bTransmission значение true
88   Вызывает AddComponent(DirectionalLight, FTransform(CVS.LightRotation))
90   Записывает в SkyLight значение NewObject<USkyLightComponent>(GetTransientPackage(), NAME_None, RF_Transient)
91   Записывает в SkyLight->bLowerHemisphereIsBlack значение false
92   Записывает в SkyLight->SourceType значение ESkyLightSourceType::SLS_SpecifiedCubemap
93   Записывает в SkyLight->Intensity значение CVS.SkyBrightness
94   Записывает в SkyLight->Mobility значение EComponentMobility::Movable
95   Вызывает AddComponent(SkyLight, FTransform::Identity)
97   Записывает в LineBatcher значение NewObject<ULineBatchComponent>(GetTransientPackage())
98   Записывает в LineBatcher->bCalculateAccurateBounds значение false
99   Вызывает AddComponent(LineBatcher, FTransform::Identity)
102 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FPreviewScene::Uninitialize)
```

<a id="sym-1347021"></a>

## FPreviewScene::~FPreviewScene

Source/Runtime/Engine/Private/PreviewScene.cpp, строка 105 · function

```
FPreviewScene::~FPreviewScene()
```

AST · строки 105–109

```
107 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
108 Вызывает Uninitialize()
```

<a id="sym-1347022"></a>

## FPreviewScene::Uninitialize

Source/Runtime/Engine/Private/PreviewScene.cpp, строка 111 · function

```
void FPreviewScene::Uninitialize()
```

AST · строки 111–175

```
114 Если (GEngine)
116   Объявляет — UWorld* World = GetWorld();
117   Если (World)
119     Если (FAudioDeviceHandle AudioDevice = World->GetAudioDevice())
121       Вызывает AudioDevice->Flush(GetWorld(), false)
127 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < Components.Num(); ComponentIndex++)
129   Объявляет — UActorComponent* Component = Components[ComponentIndex];
131   Если (bForceAllUsedMipsResident)
134     Объявляет — UMeshComponent* pMesh = Cast<UMeshComponent>(Component);
135     Если (pMesh != NULL)
137       Вызывает pMesh->SetTextureForceResidentFlag(false)
141   Ветка препроцессора — #if WITH_EDITOR
142     Если (UMeshComponent* pMesh = Cast<UMeshComponent>(Component))
144       Вызывает pMesh->SetMarkTextureAsEditorStreamingPool(false)
148   Вызывает Component->UnregisterComponent()
153 Вызывает Components.Empty()
155 Объявляет — UWorld* LocalPreviewWorld = PreviewWorld;
156 Записывает в PreviewWorld значение nullptr
159 Если (LocalPreviewWorld && GEngine)
161   Вызывает LocalPreviewWorld->CleanupWorld()
162   Вызывает GEngine->DestroyWorldContext(LocalPreviewWorld)
164   Вызывает LocalPreviewWorld->ReleasePhysicsScene()
166   Если (PreviewScene::Private::bForceGCOnPreviewSceneExit)
172     Вызывает GEngine->ForceGarbageCollection(true /*bFullPurge*/)
```

<a id="sym-1347023"></a>

## FPreviewScene::AddComponent

Source/Runtime/Engine/Private/PreviewScene.cpp, строка 177 · function

```
void FPreviewScene::AddComponent(UActorComponent * Component,const FTransform & LocalToWorld,bool bAttachToRoot)
```

AST · строки 177–216

```
179 Вызывает Components.AddUnique(Component)
181 Объявляет — USceneComponent* SceneComp = Cast<USceneComponent>(Component);
182 Если (SceneComp && SceneComp->GetAttachParent() == NULL)
184   Вызывает SceneComp->SetRelativeTransform(LocalToWorld)
187 Вызывает Component->RegisterComponentWithWorld(GetWorld())
189 Если (bForceAllUsedMipsResident)
192   Объявляет — UMeshComponent* pMesh = Cast<UMeshComponent>(Component);
193   Если (pMesh != NULL)
195     Вызывает pMesh->SetTextureForceResidentFlag(true)
199 Ветка препроцессора — #if WITH_EDITOR
200   Если (UMeshComponent* pMesh = Cast<UMeshComponent>(Component))
202     Вызывает pMesh->SetMarkTextureAsEditorStreamingPool(true)
207 Объявляет — UStaticMeshComponent* pStaticMesh = Cast<UStaticMeshComponent>(Component);
208 Если (pStaticMesh != nullptr)
210   Записывает в pStaticMesh->bEvaluateWorldPositionOffset значение true
211   Записывает в pStaticMesh->bEvaluateWorldPositionOffsetInRayTracing значение true
215 Вызывает GetScene()->UpdateSpeedTreeWind(0.0)
```

<a id="sym-1347024"></a>

## FPreviewScene::RemoveComponent

Source/Runtime/Engine/Private/PreviewScene.cpp, строка 218 · function

```
void FPreviewScene::RemoveComponent(UActorComponent * Component)
```

AST · строки 218–232

```
220 Вызывает Component->UnregisterComponent()
221 Вызывает Components.Remove(Component)
223 Если (bForceAllUsedMipsResident)
226   Объявляет — UMeshComponent* pMesh = Cast<UMeshComponent>(Component);
227   Если (pMesh != NULL)
229     Вызывает pMesh->SetTextureForceResidentFlag(false)
```

<a id="sym-1347025"></a>

## FPreviewScene::AddReferencedObjects

Source/Runtime/Engine/Private/PreviewScene.cpp, строка 234 · function

```
void FPreviewScene::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 234–238

```
236 Вызывает Collector.AddReferencedObjects( Components )
237 Вызывает Collector.AddReferencedObject( PreviewWorld )
```

<a id="sym-1347026"></a>

## FPreviewScene::GetReferencerName

Source/Runtime/Engine/Private/PreviewScene.cpp, строка 240 · function

```
FString FPreviewScene::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPreviewScene". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает TEXT("FPreviewScene")
```

<a id="sym-1347027"></a>

## FPreviewScene::UpdateCaptureContents

Source/Runtime/Engine/Private/PreviewScene.cpp, строка 245 · function

```
void FPreviewScene::UpdateCaptureContents()
```

AST · строки 245–253

```
249 Объявляет — const bool bInsideTick = true;
251 Вызывает USkyLightComponent::UpdateSkyCaptureContents(PreviewWorld)
252 Вызывает UReflectionCaptureComponent::UpdateReflectionCaptureContents(PreviewWorld, nullptr, false, false, bInsideTick)
```

<a id="sym-1347028"></a>

## FPreviewScene::ClearLineBatcher

Source/Runtime/Engine/Private/PreviewScene.cpp, строка 255 · function

```
void FPreviewScene::ClearLineBatcher()
```

AST · строки 255–261

```
257 Если (LineBatcher != NULL)
259   Вызывает LineBatcher->Flush()
```

<a id="sym-1347029"></a>

## FPreviewScene::GetLightDirection

Source/Runtime/Engine/Private/PreviewScene.cpp, строка 264 · function

```
FRotator FPreviewScene::GetLightDirection()
```

AST · строки 264–272

```
266 Если (DirectionalLight != NULL)
268   Возвращает DirectionalLight->GetComponentTransform().GetUnitAxis( EAxis::X ).Rotation()
271 Возвращает FRotator::ZeroRotator
```

<a id="sym-1347030"></a>

## FPreviewScene::SetLightDirection

Source/Runtime/Engine/Private/PreviewScene.cpp, строка 275 · function

```
void FPreviewScene::SetLightDirection(const FRotator & InLightDir)
```

AST · строки 275–288

```
277 Если (DirectionalLight != NULL)
279   Ветка препроцессора — #if WITH_EDITOR
280     Вызывает DirectionalLight->PreEditChange(NULL)
282   Вызывает DirectionalLight->SetAbsolute(true, true, true)
283   Вызывает DirectionalLight->SetRelativeRotation(InLightDir)
284   Ветка препроцессора — #if WITH_EDITOR
285     Вызывает DirectionalLight->PostEditChange()
```

<a id="sym-1347031"></a>

## FPreviewScene::SetLightBrightness

Source/Runtime/Engine/Private/PreviewScene.cpp, строка 290 · function

```
void FPreviewScene::SetLightBrightness(float LightBrightness)
```

AST · строки 290–302

```
292 Если (DirectionalLight != NULL)
294   Ветка препроцессора — #if WITH_EDITOR
295     Вызывает DirectionalLight->PreEditChange(NULL)
297   Записывает в DirectionalLight->Intensity значение LightBrightness
298   Ветка препроцессора — #if WITH_EDITOR
299     Вызывает DirectionalLight->PostEditChange()
```

<a id="sym-1347032"></a>

## FPreviewScene::SetLightColor

Source/Runtime/Engine/Private/PreviewScene.cpp, строка 304 · function

```
void FPreviewScene::SetLightColor(const FColor & LightColor)
```

AST · строки 304–316

```
306 Если (DirectionalLight != NULL)
308   Ветка препроцессора — #if WITH_EDITOR
309     Вызывает DirectionalLight->PreEditChange(NULL)
311   Записывает в DirectionalLight->LightColor значение LightColor
312   Ветка препроцессора — #if WITH_EDITOR
313     Вызывает DirectionalLight->PostEditChange()
```

<a id="sym-1347033"></a>

## FPreviewScene::SetSkyBrightness

Source/Runtime/Engine/Private/PreviewScene.cpp, строка 318 · function

```
void FPreviewScene::SetSkyBrightness(float SkyBrightness)
```

AST · строки 318–324

```
320 Если (SkyLight != NULL)
322   Вызывает SkyLight->SetIntensity(SkyBrightness)
```

<a id="sym-1347034"></a>

## FPreviewScene::SetSkyCubemap

Source/Runtime/Engine/Private/PreviewScene.cpp, строка 326 · function

```
void FPreviewScene::SetSkyCubemap(UTextureCube * Cubemap)
```

AST · строки 326–332

```
328 Если (SkyLight != NULL)
330   Вызывает SkyLight->SetCubemap(Cubemap)
```

<a id="sym-1347035"></a>

## FPreviewScene::LoadSettings

Source/Runtime/Engine/Private/PreviewScene.cpp, строка 334 · function

```
void FPreviewScene::LoadSettings(const TCHAR * Section)
```

AST · строки 334–341

```
336 Объявляет — FRotator LightDir;
337 Если ( GConfig->GetRotator( Section, TEXT("LightDir"), LightDir, GEditorPerProjectIni ) )
339   Вызывает SetLightDirection( LightDir )
```

<a id="sym-1347036"></a>

## FPreviewScene::SaveSettings

Source/Runtime/Engine/Private/PreviewScene.cpp, строка 343 · function

```
void FPreviewScene::SaveSettings(const TCHAR * Section)
```

AST · строки 343–346

```
345 Вызывает GConfig->SetRotator( Section, TEXT("LightDir"), GetLightDirection(), GEditorPerProjectIni )
```

<a id="sym-1347037"></a>

## FPreviewScene::GetBackgroundColor

Source/Runtime/Engine/Private/PreviewScene.cpp, строка 348 · function

```
FLinearColor FPreviewScene::GetBackgroundColor() const
```

Возвращает результат FLinearColor с аргументами 0.05f, 0.05f, 0.05f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает FLinearColor(0.05f, 0.05f, 0.05f)
```

<a id="sym-1347038"></a>

## UPrimaryAssetLabel::UPrimaryAssetLabel

Source/Runtime/Engine/Private/PrimaryAssetLabel.cpp, строка 21 · function

```
UPrimaryAssetLabel::UPrimaryAssetLabel()
```

AST · строки 21–30

```
23 Записывает в bLabelAssetsInMyDirectory значение false
24 Записывает в bIsRuntimeLabel значение false
25 Записывает в bIncludeRedirectors значение true
28 Записывает в Rules.bApplyRecursively значение false
29 Записывает в Rules.Priority значение 0
```

<a id="sym-1347039"></a>

## UPrimaryAssetLabel::UpdateAssetBundleData

Source/Runtime/Engine/Private/PrimaryAssetLabel.cpp, строка 33 · function

```
void UPrimaryAssetLabel::UpdateAssetBundleData()
```

AST · строки 33–96

```
35 Вызывает Super::UpdateAssetBundleData()
37 Если (!UAssetManager::IsInitialized())
39   Завершает вызов без значения
42 Объявляет — UAssetManager& Manager = UAssetManager::Get();
43 Объявляет — IAssetRegistry& AssetRegistry = Manager.GetAssetRegistry();
45 Если (bLabelAssetsInMyDirectory)
47   Объявляет — FName PackagePath = FName(*FPackageName::GetLongPackagePath(GetOutermost()->GetName()));
49   Объявляет — TArray<FAssetData> DirectoryAssets;
50   Объявляет — FARFilter Filter;
51   Записывает в Filter.bRecursivePaths значение true
52   Вызывает Filter.PackagePaths.Add(PackagePath)
53   Записывает в Filter.bIncludeOnlyOnDiskAssets значение IsRunningCookCommandlet()
54   Вызывает AssetRegistry.GetAssets(Filter, DirectoryAssets)
56   Объявляет — TArray<FTopLevelAssetPath> NewPaths;
58   Перебор — for (const FAssetData& AssetData : DirectoryAssets)
60     Объявляет — FSoftObjectPath AssetRef = Manager.GetAssetPathForData(AssetData);
62     Если (!AssetRef.IsNull() && (bIncludeRedirectors || !AssetData.IsRedirector()))
64       Вызывает NewPaths.Add(AssetRef.GetAssetPath())
69   Вызывает AssetBundleData.SetBundleAssets(DirectoryBundle, MoveTemp(NewPaths))
72 Если (AssetCollection.CollectionName != NAME_None)
74   Объявляет — TArray<FTopLevelAssetPath> NewPaths;
75   Объявляет — TArray<FSoftObjectPath> CollectionAssets;
76   Объявляет — const TSharedRef<ICollectionContainer>& CollectionContainer = FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer();
77   Вызывает CollectionContainer->GetAssetsInCollection(AssetCollection.CollectionName, ECollectionShareType::CST_All, CollectionAssets)
78   Цикл — for (int32 Index = 0; Index < CollectionAssets.Num(); ++Index)
80     Объявляет — FAssetData FoundAsset = Manager.GetAssetRegistry().GetAssetByObjectPath(CollectionAssets[Index]);
81     Объявляет — FSoftObjectPath AssetRef = Manager.GetAssetPathForData(FoundAsset);
83     Если (!AssetRef.IsNull() && (bIncludeRedirectors || !FoundAsset.IsRedirector()))
85       Вызывает NewPaths.Add(AssetRef.GetAssetPath())
90   Вызывает AssetBundleData.SetBundleAssets(CollectionBundle, MoveTemp(NewPaths))
94 Объявляет — FPrimaryAssetId PrimaryAssetId = GetPrimaryAssetId();
95 Вызывает Manager.SetPrimaryAssetRules(PrimaryAssetId, Rules)
```

<a id="sym-1347040"></a>

## UPrimitiveComponent::SetRigidBodyReplicatedTarget

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 46 · function

```
void UPrimitiveComponent::SetRigidBodyReplicatedTarget(FRigidBodyState & UpdatedState,FName BoneName,int32 ServerFrame,int32 ServerHandle)
```

AST · строки 46–74

```
48 Если (!CanBeUsedInPhysicsReplication(BoneName))
50   Завершает вызов без значения
53 Если (UWorld* World = GetWorld())
55   Если (FPhysScene* PhysScene = World->GetPhysicsScene())
57     Если (IPhysicsReplication* PhysicsReplication = PhysScene->GetPhysicsReplication())
61       Если (PrimitiveComponentCVars::bReplicatePhysicsObject == false)
63         Объявляет — FBodyInstance* BI = GetBodyInstance(BoneName);
64         Если (BI == nullptr || !BI->IsValidBodyInstance())
66           Завершает вызов без значения
70       Вызывает PhysicsReplication->SetReplicatedTarget(this, BoneName, UpdatedState, ServerFrame)
```

<a id="sym-1347041"></a>

## UPrimitiveComponent::RegisterAsFocalPointInPhysicsReplicationLOD

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 76 · function

```
void UPrimitiveComponent::RegisterAsFocalPointInPhysicsReplicationLOD() const
```

AST · строки 76–88

```
78 Если (UWorld* World = GetWorld())
80   Если (FPhysScene* PhysScene = World->GetPhysicsScene())
82     Если (IPhysicsReplicationLOD* PhysicsReplicationLOD = PhysScene->GetPhysicsReplicationLOD())
84       Вызывает PhysicsReplicationLOD->RegisterFocalPoint_External(this)
```

<a id="sym-1347042"></a>

## UPrimitiveComponent::UnregisterAsFocalPointInPhysicsReplicationLOD

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 90 · function

```
void UPrimitiveComponent::UnregisterAsFocalPointInPhysicsReplicationLOD() const
```

AST · строки 90–102

```
92 Если (UWorld* World = GetWorld())
94   Если (FPhysScene* PhysScene = World->GetPhysicsScene())
96     Если (IPhysicsReplicationLOD* PhysicsReplicationLOD = PhysScene->GetPhysicsReplicationLOD())
98       Вызывает PhysicsReplicationLOD->UnregisterFocalPoint_External(this)
```

<a id="sym-1347043"></a>

## UPrimitiveComponent::GetRigidBodyState

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 104 · function

```
bool UPrimitiveComponent::GetRigidBodyState(FRigidBodyState & OutState,FName BoneName)
```

AST · строки 104–134

```
109 Объявляет — FBodyInstance* BI = GetBodyInstance(BoneName);
110 Если (BI)
112   Возвращает BI->GetRigidBodyState(OutState)
118 Если (PrimitiveComponentCVars::bReplicatePhysicsObject)
120   Если (Chaos::FPhysicsObject* PhysicsObject = GetPhysicsObjectByName(BoneName))
122     Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(PhysicsObject);
123     Объявляет — const FTransform Transform = Interface->GetTransform(PhysicsObject);
124     Записывает в OutState.Position значение Transform.GetLocation()
125     Записывает в OutState.Quaternion значение Transform.GetRotation()
126     Записывает в OutState.LinVel значение Interface->GetV(PhysicsObject)
127     Записывает в OutState.AngVel значение FMath::RadiansToDegrees(Interface->GetW(PhysicsObject))
128     Записывает в OutState.Flags значение (Interface->AreAllSleeping({ PhysicsObject }) ? ERigidBodyFlags::Sleeping : ERigidBodyFlags::None)
129     Возвращает true
133 Возвращает false
```

<a id="sym-1347044"></a>

## UPrimitiveComponent::GetWalkableSlopeOverride

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 136 · function

```
const struct FWalkableSlopeOverride & UPrimitiveComponent::GetWalkableSlopeOverride() const
```

Возвращает результат BodyInstance.GetWalkableSlopeOverride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 136–139

```
138 Возвращает BodyInstance.GetWalkableSlopeOverride()
```

<a id="sym-1347045"></a>

## UPrimitiveComponent::SetWalkableSlopeOverride

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 141 · function

```
void UPrimitiveComponent::SetWalkableSlopeOverride(const FWalkableSlopeOverride & NewOverride)
```

Передаёт управление BodyInstance.SetWalkableSlopeOverride с аргументами NewOverride. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает BodyInstance.SetWalkableSlopeOverride(NewOverride)
```

<a id="sym-1347046"></a>

## UPrimitiveComponent::WarnInvalidPhysicsOperations_Internal

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 146 · function

```
void UPrimitiveComponent::WarnInvalidPhysicsOperations_Internal(const FText & ActionText,const FBodyInstance * BI,FName BoneName) const
```

AST · строки 146–173

```
148 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
149   Если (!CheckStaticMobilityAndWarn(ActionText))
151     Если (BI)
153       Объявляет — ECollisionEnabled::Type CollisionEnabled = BI->GetCollisionEnabled();
155       Объявляет — FString Identity = GetReadableName();
156       Если (BoneName != NAME_None)
158         Обновляет Identity операцией += с " (bone:" + BoneName.ToString() + ")"
161       Если (BI->bSimulatePhysics == false)
164         Вызывает FMessageLog("PIE").Warning(FText::Format(LOCTEXT("InvalidPhysicsOperationSimulatePhysics", "{0} has to have 'Simulate Physics' enabled if you'd like to {1}. "), FText::FromString(Identity), ActionText))
166       Иначе
166         Если (CollisionEnabled == ECollisionEnabled::NoCollision || CollisionEnabled == ECollisionEnabled::QueryOnly)
168           Вызывает FMessageLog("PIE").Warning(FText::Format(LOCTEXT("InvalidPhysicsOperationCollisionDisabled", "{0} has to have 'CollisionEnabled' set to 'Query and Physics' or 'Physics only' if you'd like to {1}. "), FText::FromString(Identity), ActionText))
```

<a id="sym-1347047"></a>

## UPrimitiveComponent::SetSimulatePhysics

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 176 · function

```
void UPrimitiveComponent::SetSimulatePhysics(bool bSimulate)
```

Передаёт управление BodyInstance.SetInstanceSimulatePhysics с аргументами bSimulate. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает BodyInstance.SetInstanceSimulatePhysics(bSimulate)
```

<a id="sym-1347048"></a>

## UPrimitiveComponent::SetStaticWhenNotMoveable

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 181 · function

```
void UPrimitiveComponent::SetStaticWhenNotMoveable(bool bInStaticWhenNotMoveable)
```

AST · строки 181–188

```
183 Если (bStaticWhenNotMoveable != bInStaticWhenNotMoveable)
185   Записывает в bStaticWhenNotMoveable значение bInStaticWhenNotMoveable
186   Вызывает RecreatePhysicsState()
```

<a id="sym-1347049"></a>

## UPrimitiveComponent::SetConstraintMode

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 190 · function

```
void UPrimitiveComponent::SetConstraintMode(EDOFMode::Type ConstraintMode)
```

AST · строки 190–200

```
192 Объявляет — FBodyInstance * RootBI = GetBodyInstance(NAME_None, false);
194 Если (RootBI == NULL || !IsValidChecked(this))
196   Завершает вызов без значения
199 Вызывает RootBI->SetDOFLock(ConstraintMode)
```

<a id="sym-1347050"></a>

## UPrimitiveComponent::AddImpulse

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 202 · function

```
void UPrimitiveComponent::AddImpulse(FVector Impulse,FName BoneName,bool bVelChange)
```

AST · строки 202–227

```
204 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
206   Вызывает WarnInvalidPhysicsOperations(LOCTEXT("AddImpulse", "AddImpulse"), BI, BoneName)
207   Вызывает BI->AddImpulse(Impulse, bVelChange)
209 Иначе
209   Если (BoneName == NAME_None)
211     Объявляет — TArray<Chaos::FPhysicsObjectHandle> PhysicsObjects = GetAllPhysicsObjects();
212     Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite(PhysicsObjects);
214     Записывает в PhysicsObjects значение PhysicsObjects.FilterByPredicate( [&Interface](Chaos::FPhysicsObject* Object) { return !Interface->AreAllDisabled({ &Object, 1 }); } )
219     Вызывает Interface->SetLinearImpulseVelocity(PhysicsObjects, Impulse, bVelChange)
221   Иначе
221     Если (Chaos::FPhysicsObject* Object = GetPhysicsObjectByName(BoneName))
223       Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite({ &Object, 1 });
224       Вызывает Interface->SetLinearImpulseVelocity({ &Object, 1 }, Impulse, bVelChange)
```

<a id="sym-1347051"></a>

## UPrimitiveComponent::AddImpulse::__anon0533b6c70102

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 215 · function

```
UPrimitiveComponent::AddImpulse::__anon0533b6c70102(Chaos::FPhysicsObject* Object)
```

Лямбда AST · строки 215–217

```
215 Захват лямбды — [&Interface]
216 Возвращает !Interface->AreAllDisabled({ &Object, 1 })
```

<a id="sym-1347052"></a>

## UPrimitiveComponent::AddAngularImpulseInRadians

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 229 · function

```
void UPrimitiveComponent::AddAngularImpulseInRadians(FVector Impulse,FName BoneName,bool bVelChange)
```

AST · строки 229–236

```
231 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
233   Вызывает WarnInvalidPhysicsOperations(LOCTEXT("AddAngularImpulse", "AddAngularImpulse"), BI, BoneName)
234   Вызывает BI->AddAngularImpulseInRadians(Impulse, bVelChange)
```

<a id="sym-1347053"></a>

## UPrimitiveComponent::AddImpulseAtLocation

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 238 · function

```
void UPrimitiveComponent::AddImpulseAtLocation(FVector Impulse,FVector Location,FName BoneName)
```

AST · строки 238–245

```
240 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
242   Вызывает WarnInvalidPhysicsOperations(LOCTEXT("AddImpulseAtLocation", "AddImpulseAtLocation"), BI, BoneName)
243   Вызывает BI->AddImpulseAtPosition(Impulse, Location)
```

<a id="sym-1347054"></a>

## UPrimitiveComponent::AddVelocityChangeImpulseAtLocation

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 247 · function

```
void UPrimitiveComponent::AddVelocityChangeImpulseAtLocation(FVector Impulse,FVector Location,FName BoneName)
```

AST · строки 247–254

```
249 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
251   Вызывает WarnInvalidPhysicsOperations(LOCTEXT("AddImpulseAtLocation", "AddImpulseAtLocation"), BI, BoneName)
252   Вызывает BI->AddVelocityChangeImpulseAtLocation(Impulse, Location)
```

<a id="sym-1347055"></a>

## UPrimitiveComponent::AddRadialImpulse

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 256 · function

```
void UPrimitiveComponent::AddRadialImpulse(FVector Origin,float Radius,float Strength,ERadialImpulseFalloff Falloff,bool bVelChange)
```

AST · строки 256–281

```
258 Если (bIgnoreRadialImpulse)
260   Завершает вызов без значения
263 Объявляет — FBodyInstance* BI = GetBodyInstance();
264 Если (BI)
266   Вызывает BI->AddRadialImpulseToBody(Origin, Radius, Strength, Falloff, bVelChange)
268 Иначе
270   Объявляет — TArray<Chaos::FPhysicsObjectHandle> PhysicsObjects = GetAllPhysicsObjects();
271   Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite(PhysicsObjects);
273   Записывает в PhysicsObjects значение PhysicsObjects.FilterByPredicate( [&Interface](Chaos::FPhysicsObject* Object) { return !Interface->AreAllDisabled({ &Object, 1 }); } )
279   Вызывает Interface->AddRadialImpulse(PhysicsObjects, Origin, Radius, Strength, Falloff, /*bApplyStrain*/true, /*bInvalidate*/true, bVelChange, /*MinValue*/0.f, /*MaxValue*/1.f)
```

<a id="sym-1347056"></a>

## UPrimitiveComponent::AddRadialImpulse::__anon0533b6c70202

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 274 · function

```
UPrimitiveComponent::AddRadialImpulse::__anon0533b6c70202(Chaos::FPhysicsObject* Object)
```

Лямбда AST · строки 274–276

```
274 Захват лямбды — [&Interface]
275 Возвращает !Interface->AreAllDisabled({ &Object, 1 })
```

<a id="sym-1347057"></a>

## UPrimitiveComponent::AddForce

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 284 · function

```
void UPrimitiveComponent::AddForce(FVector Force,FName BoneName,bool bAccelChange)
```

AST · строки 284–325

```
286 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
288   Вызывает WarnInvalidPhysicsOperations(LOCTEXT("AddForce", "AddForce"), BI, BoneName)
289   Вызывает BI->AddForce(Force, true, bAccelChange)
291 Иначе
291   Если (BoneName == NAME_None)
293     Объявляет — TArray<Chaos::FPhysicsObjectHandle> PhysicsObjects = GetAllPhysicsObjects();
294     Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite(PhysicsObjects);
296     Записывает в PhysicsObjects значение PhysicsObjects.FilterByPredicate( [&Interface](Chaos::FPhysicsObject* Object) { return !Interface->AreAllDisabled({ &Object, 1 }); } )
302     Если (bAccelChange)
304       Объявляет — const float Mass = Interface->GetMass(PhysicsObjects);
305       Вызывает Interface->AddForce(PhysicsObjects, Force * Mass, /*bInvalidate*/true)
307     Иначе
309       Вызывает Interface->AddForce(PhysicsObjects, Force, /*bInvalidate*/true)
312   Иначе
312     Если (Chaos::FPhysicsObject* Object = GetPhysicsObjectByName(BoneName))
314       Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite({ &Object, 1 });
315       Если (bAccelChange)
317         Объявляет — const float Mass = Interface->GetMass({ &Object, 1 });
318         Вызывает Interface->AddForce({ &Object, 1 }, Force * Mass, /*bInvalidate*/true)
320       Иначе
322         Вызывает Interface->AddForce({ &Object, 1 }, Force, /*bInvalidate*/true)
```

<a id="sym-1347058"></a>

## UPrimitiveComponent::AddForce::__anon0533b6c70302

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 297 · function

```
UPrimitiveComponent::AddForce::__anon0533b6c70302(Chaos::FPhysicsObject* Object)
```

Лямбда AST · строки 297–299

```
297 Захват лямбды — [&Interface]
298 Возвращает !Interface->AreAllDisabled({ &Object, 1 })
```

<a id="sym-1347059"></a>

## UPrimitiveComponent::AddForceAtLocation

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 327 · function

```
void UPrimitiveComponent::AddForceAtLocation(FVector Force,FVector Location,FName BoneName)
```

AST · строки 327–334

```
329 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
331   Вызывает WarnInvalidPhysicsOperations(LOCTEXT("AddForceAtLocation", "AddForceAtLocation"), BI, BoneName)
332   Вызывает BI->AddForceAtPosition(Force, Location)
```

<a id="sym-1347060"></a>

## UPrimitiveComponent::AddForceAtLocationLocal

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 336 · function

```
void UPrimitiveComponent::AddForceAtLocationLocal(FVector Force,FVector Location,FName BoneName)
```

AST · строки 336–343

```
338 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
340   Вызывает WarnInvalidPhysicsOperations(LOCTEXT("AddForceAtLocationLocal", "AddForceAtLocationLocal"), BI, BoneName)
341   Вызывает BI->AddForceAtPosition(Force, Location, /* bAllowSubstepping = */ true, /* bIsForceLocal = */ true)
```

<a id="sym-1347061"></a>

## UPrimitiveComponent::AddRadialForce

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 345 · function

```
void UPrimitiveComponent::AddRadialForce(FVector Origin,float Radius,float Strength,ERadialImpulseFalloff Falloff,bool bAccelChange)
```

AST · строки 345–357

```
347 Если (bIgnoreRadialForce)
349   Завершает вызов без значения
352 Объявляет — FBodyInstance* BI = GetBodyInstance();
353 Если (BI)
355   Вызывает BI->AddRadialForceToBody(Origin, Radius, Strength, Falloff, bAccelChange)
```

<a id="sym-1347062"></a>

## UPrimitiveComponent::AddTorqueInRadians

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 359 · function

```
void UPrimitiveComponent::AddTorqueInRadians(FVector Torque,FName BoneName,bool bAccelChange)
```

AST · строки 359–383

```
361 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
363   Вызывает WarnInvalidPhysicsOperations(LOCTEXT("AddTorque", "AddTorque"), BI, BoneName)
364   Вызывает BI->AddTorqueInRadians(Torque, true, bAccelChange)
366 Иначе
366   Если (BoneName == NAME_None)
368     Объявляет — TArray<Chaos::FPhysicsObjectHandle> PhysicsObjects = GetAllPhysicsObjects();
369     Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite(PhysicsObjects);
371     Записывает в PhysicsObjects значение PhysicsObjects.FilterByPredicate( [&Interface](Chaos::FPhysicsObject* Object) { return !Interface->AreAllDisabled({ &Object, 1 }); } )
376     Вызывает Interface->AddTorque(PhysicsObjects, Torque, /*bInvalidate*/true, bAccelChange)
378   Иначе
378     Если (Chaos::FPhysicsObject* Object = GetPhysicsObjectByName(BoneName))
380       Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite({ &Object, 1 });
381       Вызывает Interface->AddTorque({ &Object, 1 }, Torque, /*bInvalidate*/true, bAccelChange)
```

<a id="sym-1347063"></a>

## UPrimitiveComponent::AddTorqueInRadians::__anon0533b6c70402

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 372 · function

```
UPrimitiveComponent::AddTorqueInRadians::__anon0533b6c70402(Chaos::FPhysicsObject* Object)
```

Лямбда AST · строки 372–374

```
372 Захват лямбды — [&Interface]
373 Возвращает !Interface->AreAllDisabled({ &Object, 1 })
```

<a id="sym-1347064"></a>

## UPrimitiveComponent::SetPhysicsLinearVelocity

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 385 · function

```
void UPrimitiveComponent::SetPhysicsLinearVelocity(FVector NewVel,bool bAddToCurrent,FName BoneName)
```

AST · строки 385–409

```
387 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
389   Вызывает WarnInvalidPhysicsOperations(LOCTEXT("SetPhysicsLinearVelocity", "SetPhysicsLinearVelocity"), nullptr, BoneName)
390   Вызывает BI->SetLinearVelocity(NewVel, bAddToCurrent)
392 Иначе
392   Если (BoneName == NAME_None)
394     Объявляет — TArray<Chaos::FPhysicsObjectHandle> PhysicsObjects = GetAllPhysicsObjects();
395     Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite(PhysicsObjects);
397     Записывает в PhysicsObjects значение PhysicsObjects.FilterByPredicate( [&Interface](Chaos::FPhysicsObject* Object) { return !Interface->AreAllDisabled({ &Object, 1 }); } )
402     Вызывает Interface->SetLinearVelocity(PhysicsObjects, NewVel, bAddToCurrent)
404   Иначе
404     Если (Chaos::FPhysicsObject* Object = GetPhysicsObjectByName(BoneName))
406       Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite({ &Object, 1 });
407       Вызывает Interface->SetLinearVelocity({ &Object, 1 }, NewVel, bAddToCurrent)
```

<a id="sym-1347065"></a>

## UPrimitiveComponent::SetPhysicsLinearVelocity::__anon0533b6c70502

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 398 · function

```
UPrimitiveComponent::SetPhysicsLinearVelocity::__anon0533b6c70502(Chaos::FPhysicsObject* Object)
```

Лямбда AST · строки 398–400

```
398 Захват лямбды — [&Interface]
399 Возвращает !Interface->AreAllDisabled({ &Object, 1 })
```

<a id="sym-1347066"></a>

## UPrimitiveComponent::GetPhysicsLinearVelocity

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 411 · function

```
FVector UPrimitiveComponent::GetPhysicsLinearVelocity(FName BoneName) const
```

AST · строки 411–423

```
413 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
415   Возвращает BI->GetUnrealWorldVelocity()
417 Иначе
417   Если (Chaos::FConstPhysicsObjectHandle Handle = GetPhysicsObjectByName(BoneName))
419     Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(Handle);
420     Возвращает Interface->GetV(Handle)
422 Возвращает FVector(0,0,0)
```

<a id="sym-1347067"></a>

## UPrimitiveComponent::GetPhysicsLinearVelocityAtPoint

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 425 · function

```
FVector UPrimitiveComponent::GetPhysicsLinearVelocityAtPoint(FVector Point,FName BoneName) const
```

AST · строки 425–437

```
427 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
429   Возвращает BI->GetUnrealWorldVelocityAtPoint(Point)
431 Иначе
431   Если (Chaos::FConstPhysicsObjectHandle Handle = GetPhysicsObjectByName(BoneName))
433     Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(Handle);
434     Возвращает Interface->GetVAtPoint(Handle, Point)
436 Возвращает FVector(0, 0, 0)
```

<a id="sym-1347068"></a>

## UPrimitiveComponent::SetAllPhysicsLinearVelocity

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 439 · function

```
void UPrimitiveComponent::SetAllPhysicsLinearVelocity(FVector NewVel,bool bAddToCurrent)
```

Передаёт управление SetPhysicsLinearVelocity с аргументами NewVel, bAddToCurrent, NAME_None. Сам вызов записан как отдельная инструкция.

AST · строки 439–442

```
441 Вызывает SetPhysicsLinearVelocity(NewVel, bAddToCurrent, NAME_None)
```

<a id="sym-1347069"></a>

## UPrimitiveComponent::SetPhysicsAngularVelocityInRadians

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 444 · function

```
void UPrimitiveComponent::SetPhysicsAngularVelocityInRadians(FVector NewAngVel,bool bAddToCurrent,FName BoneName)
```

AST · строки 444–468

```
446 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
448   Вызывает WarnInvalidPhysicsOperations(LOCTEXT("SetPhysicsAngularVelocity", "SetPhysicsAngularVelocity"), nullptr, BoneName)
449   Вызывает BI->SetAngularVelocityInRadians(NewAngVel, bAddToCurrent)
451 Иначе
451   Если (BoneName == NAME_None)
453     Объявляет — TArray<Chaos::FPhysicsObjectHandle> PhysicsObjects = GetAllPhysicsObjects();
454     Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite(PhysicsObjects);
456     Записывает в PhysicsObjects значение PhysicsObjects.FilterByPredicate( [&Interface](Chaos::FPhysicsObject* Object) { return !Interface->AreAllDisabled({ &Object, 1 }); } )
461     Вызывает Interface->SetAngularVelocityInRadians(PhysicsObjects, NewAngVel, bAddToCurrent)
463   Иначе
463     Если (Chaos::FPhysicsObject* Object = GetPhysicsObjectByName(BoneName))
465       Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite({ &Object, 1 });
466       Вызывает Interface->SetAngularVelocityInRadians({ &Object, 1 }, NewAngVel, bAddToCurrent)
```

<a id="sym-1347070"></a>

## UPrimitiveComponent::SetPhysicsAngularVelocityInRadians::__anon0533b6c70602

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 457 · function

```
UPrimitiveComponent::SetPhysicsAngularVelocityInRadians::__anon0533b6c70602(Chaos::FPhysicsObject* Object)
```

Лямбда AST · строки 457–459

```
457 Захват лямбды — [&Interface]
458 Возвращает !Interface->AreAllDisabled({ &Object, 1 })
```

<a id="sym-1347071"></a>

## UPrimitiveComponent::SetPhysicsMaxAngularVelocityInRadians

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 470 · function

```
void UPrimitiveComponent::SetPhysicsMaxAngularVelocityInRadians(float NewMaxAngVel,bool bAddToCurrent,FName BoneName)
```

AST · строки 470–477

```
472 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
474   Вызывает WarnInvalidPhysicsOperations(LOCTEXT("SetPhysicsMaxAngularVelocity", "SetPhysicsMaxAngularVelocity"), nullptr, BoneName)
475   Вызывает BI->SetMaxAngularVelocityInRadians(NewMaxAngVel, bAddToCurrent)
```

<a id="sym-1347072"></a>

## UPrimitiveComponent::GetPhysicsAngularVelocityInRadians

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 479 · function

```
FVector UPrimitiveComponent::GetPhysicsAngularVelocityInRadians(FName BoneName) const
```

AST · строки 479–491

```
481 Если (FBodyInstance* const BI = GetBodyInstance(BoneName))
483   Возвращает BI->GetUnrealWorldAngularVelocityInRadians()
485 Иначе
485   Если (Chaos::FConstPhysicsObjectHandle Handle = GetPhysicsObjectByName(BoneName))
487     Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(Handle);
488     Возвращает Interface->GetW(Handle)
490 Возвращает FVector(0,0,0)
```

<a id="sym-1347073"></a>

## UPrimitiveComponent::GetCenterOfMass

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 493 · function

```
FVector UPrimitiveComponent::GetCenterOfMass(FName BoneName) const
```

AST · строки 493–506

```
495 Если (FBodyInstance* ComponentBodyInstance = GetBodyInstance(BoneName))
497   Возвращает ComponentBodyInstance->GetCOMPosition()
499 Иначе
499   Если (Chaos::FConstPhysicsObjectHandle Handle = GetPhysicsObjectByName(BoneName))
501     Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(Handle);
502     Возвращает Interface->GetWorldCoM(Handle)
505 Возвращает FVector::ZeroVector
```

<a id="sym-1347074"></a>

## UPrimitiveComponent::SetCenterOfMass

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 508 · function

```
void UPrimitiveComponent::SetCenterOfMass(FVector CenterOfMassOffset,FName BoneName)
```

AST · строки 508–516

```
510 Если (FBodyInstance* ComponentBodyInstance = GetBodyInstance(BoneName))
512   Вызывает WarnInvalidPhysicsOperations(LOCTEXT("SetCenterOfMass", "SetCenterOfMass"), nullptr, BoneName)
513   Записывает в ComponentBodyInstance->COMNudge значение CenterOfMassOffset
514   Вызывает ComponentBodyInstance->UpdateMassProperties()
```

<a id="sym-1347075"></a>

## UPrimitiveComponent::SetAllPhysicsAngularVelocityInRadians

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 518 · function

```
void UPrimitiveComponent::SetAllPhysicsAngularVelocityInRadians(FVector const & NewAngVel,bool bAddToCurrent)
```

Передаёт управление SetPhysicsAngularVelocityInRadians с аргументами NewAngVel, bAddToCurrent, NAME_None. Сам вызов записан как отдельная инструкция.

AST · строки 518–521

```
520 Вызывает SetPhysicsAngularVelocityInRadians(NewAngVel, bAddToCurrent, NAME_None)
```

<a id="sym-1347076"></a>

## UPrimitiveComponent::SetAllPhysicsPosition

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 524 · function

```
void UPrimitiveComponent::SetAllPhysicsPosition(FVector NewPos)
```

Передаёт управление SetWorldLocation с аргументами NewPos. Сам вызов записан как отдельная инструкция.

AST · строки 524–527

```
526 Вызывает SetWorldLocation(NewPos)
```

<a id="sym-1347077"></a>

## UPrimitiveComponent::SetAllPhysicsRotation

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 530 · function

```
void UPrimitiveComponent::SetAllPhysicsRotation(FRotator NewRot)
```

Передаёт управление SetWorldRotation с аргументами NewRot. Сам вызов записан как отдельная инструкция.

AST · строки 530–533

```
532 Вызывает SetWorldRotation(NewRot)
```

<a id="sym-1347078"></a>

## UPrimitiveComponent::SetAllPhysicsRotation

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 535 · function

```
void UPrimitiveComponent::SetAllPhysicsRotation(const FQuat & NewRot)
```

Передаёт управление SetWorldRotation с аргументами NewRot. Сам вызов записан как отдельная инструкция.

AST · строки 535–538

```
537 Вызывает SetWorldRotation(NewRot)
```

<a id="sym-1347079"></a>

## UPrimitiveComponent::WakeRigidBody

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 540 · function

```
void UPrimitiveComponent::WakeRigidBody(FName BoneName)
```

AST · строки 540–564

```
542 Объявляет — FBodyInstance* BI = GetBodyInstance(BoneName);
543 Если (BI)
545   Вызывает BI->WakeInstance()
547 Иначе
547   Если (BoneName == NAME_None)
549     Объявляет — TArray<Chaos::FPhysicsObject*> PhysicsObjects = GetAllPhysicsObjects();
550     Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite(PhysicsObjects);
552     Записывает в PhysicsObjects значение PhysicsObjects.FilterByPredicate( [&Interface](Chaos::FPhysicsObject* Object) { return !Interface->AreAllDisabled({ &Object, 1 }); } )
557     Вызывает Interface->WakeUp(PhysicsObjects)
559   Иначе
559     Если (Chaos::FPhysicsObject* Object = GetPhysicsObjectByName(BoneName))
561       Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite({ &Object, 1 });
562       Вызывает Interface->WakeUp({ &Object, 1 })
```

<a id="sym-1347080"></a>

## UPrimitiveComponent::WakeRigidBody::__anon0533b6c70702

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 553 · function

```
UPrimitiveComponent::WakeRigidBody::__anon0533b6c70702(Chaos::FPhysicsObject* Object)
```

Лямбда AST · строки 553–555

```
553 Захват лямбды — [&Interface]
554 Возвращает !Interface->AreAllDisabled({ &Object, 1 })
```

<a id="sym-1347081"></a>

## UPrimitiveComponent::WakeAllRigidBodies

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 566 · function

```
void UPrimitiveComponent::WakeAllRigidBodies()
```

Передаёт управление WakeRigidBody с аргументами NAME_None. Сам вызов записан как отдельная инструкция.

AST · строки 566–569

```
568 Вызывает WakeRigidBody(NAME_None)
```

<a id="sym-1347082"></a>

## UPrimitiveComponent::SetEnableGravity

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 571 · function

```
void UPrimitiveComponent::SetEnableGravity(bool bGravityEnabled)
```

AST · строки 571–578

```
573 Объявляет — FBodyInstance* BI = GetBodyInstance();
574 Если (BI)
576   Вызывает BI->SetEnableGravity(bGravityEnabled)
```

<a id="sym-1347083"></a>

## UPrimitiveComponent::IsGravityEnabled

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 580 · function

```
bool UPrimitiveComponent::IsGravityEnabled() const
```

AST · строки 580–589

```
582 Объявляет — FBodyInstance* BI = GetBodyInstance();
583 Если (BI)
585   Возвращает BI->bEnableGravity
588 Возвращает false
```

<a id="sym-1347084"></a>

## UPrimitiveComponent::SetUpdateKinematicFromSimulation

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 591 · function

```
void UPrimitiveComponent::SetUpdateKinematicFromSimulation(bool bUpdateKinematicFromSimulation)
```

AST · строки 591–598

```
593 Объявляет — FBodyInstance* BI = GetBodyInstance();
594 Если (BI)
596   Вызывает BI->SetUpdateKinematicFromSimulation(bUpdateKinematicFromSimulation)
```

<a id="sym-1347085"></a>

## UPrimitiveComponent::GetUpdateKinematicFromSimulation

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 600 · function

```
bool UPrimitiveComponent::GetUpdateKinematicFromSimulation() const
```

AST · строки 600–609

```
602 Объявляет — FBodyInstance* BI = GetBodyInstance();
603 Если (BI)
605   Возвращает BI->bUpdateKinematicFromSimulation
608 Возвращает false
```

<a id="sym-1347086"></a>

## UPrimitiveComponent::SetGyroscopicTorqueEnabled

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 611 · function

```
void UPrimitiveComponent::SetGyroscopicTorqueEnabled(bool bEnable)
```

AST · строки 611–618

```
613 Объявляет — FBodyInstance* BI = GetBodyInstance();
614 Если (BI)
616   Вызывает BI->SetGyroscopicTorqueEnabled(bEnable)
```

<a id="sym-1347087"></a>

## UPrimitiveComponent::GetGyroscopicTorqueEnabled

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 620 · function

```
bool UPrimitiveComponent::GetGyroscopicTorqueEnabled() const
```

AST · строки 620–628

```
622 Объявляет — FBodyInstance* BI = GetBodyInstance();
623 Если (BI)
625   Возвращает BI->bGyroscopicTorqueEnabled
627 Возвращает false
```

<a id="sym-1347088"></a>

## UPrimitiveComponent::SetLinearDamping

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 630 · function

```
void UPrimitiveComponent::SetLinearDamping(float InDamping)
```

AST · строки 630–644

```
632 Объявляет — FBodyInstance* BI = GetBodyInstance();
633 Если (BI)
635   Записывает в BI->LinearDamping значение InDamping
636   Вызывает BI->UpdateDampingProperties()
639 Иначе
639   Если (Chaos::FPhysicsObject* Object = GetPhysicsObjectByName(NAME_None))
641     Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite({ &Object, 1 });
642     Вызывает Interface->SetLinearEtherDrag({ &Object, 1 }, InDamping)
```

<a id="sym-1347089"></a>

## UPrimitiveComponent::GetLinearDamping

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 646 · function

```
float UPrimitiveComponent::GetLinearDamping() const
```

AST · строки 646–656

```
649 Объявляет — FBodyInstance* BI = GetBodyInstance();
650 Если (BI)
652   Возвращает BI->LinearDamping
655 Возвращает 0.f
```

<a id="sym-1347090"></a>

## UPrimitiveComponent::SetAngularDamping

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 658 · function

```
void UPrimitiveComponent::SetAngularDamping(float InDamping)
```

AST · строки 658–672

```
660 Объявляет — FBodyInstance* BI = GetBodyInstance();
661 Если (BI)
663   Записывает в BI->AngularDamping значение InDamping
664   Вызывает BI->UpdateDampingProperties()
667 Иначе
667   Если (Chaos::FPhysicsObject* Object = GetPhysicsObjectByName(NAME_None))
669     Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite({ &Object, 1 });
670     Вызывает Interface->SetAngularEtherDrag({ &Object, 1 }, InDamping)
```

<a id="sym-1347091"></a>

## UPrimitiveComponent::GetAngularDamping

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 674 · function

```
float UPrimitiveComponent::GetAngularDamping() const
```

AST · строки 674–683

```
676 Объявляет — FBodyInstance* BI = GetBodyInstance();
677 Если (BI)
679   Возвращает BI->AngularDamping
682 Возвращает 0.f
```

<a id="sym-1347092"></a>

## UPrimitiveComponent::SetMassScale

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 685 · function

```
void UPrimitiveComponent::SetMassScale(FName BoneName,float InMassScale)
```

AST · строки 685–692

```
687 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
689   Вызывает WarnInvalidPhysicsOperations(LOCTEXT("SetMassScale", "SetMassScale"), nullptr, BoneName)
690   Вызывает BI->SetMassScale(InMassScale)
```

<a id="sym-1347093"></a>

## UPrimitiveComponent::GetMassScale

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 694 · function

```
float UPrimitiveComponent::GetMassScale(FName BoneName) const
```

AST · строки 694–702

```
696 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
698   Возвращает BI->MassScale
701 Возвращает 0.0f
```

<a id="sym-1347094"></a>

## UPrimitiveComponent::SetAllMassScale

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 704 · function

```
void UPrimitiveComponent::SetAllMassScale(float InMassScale)
```

Передаёт управление SetMassScale с аргументами NAME_None, InMassScale. Сам вызов записан как отдельная инструкция.

AST · строки 704–707

```
706 Вызывает SetMassScale(NAME_None, InMassScale)
```

<a id="sym-1347095"></a>

## UPrimitiveComponent::SetMassOverrideInKg

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 709 · function

```
void UPrimitiveComponent::SetMassOverrideInKg(FName BoneName,float MassInKg,bool bOverrideMass)
```

AST · строки 709–717

```
711 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
713   Вызывает WarnInvalidPhysicsOperations(LOCTEXT("SetCenterOfMass", "SetCenterOfMass"), nullptr, BoneName)
714   Вызывает BI->SetMassOverride(MassInKg, bOverrideMass)
715   Вызывает BI->UpdateMassProperties()
```

<a id="sym-1347096"></a>

## UPrimitiveComponent::GetMass

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 719 · function

```
float UPrimitiveComponent::GetMass() const
```

AST · строки 719–745

```
721 Если (FBodyInstance* BI = GetBodyInstance())
723   Вызывает WarnInvalidPhysicsOperations(LOCTEXT("GetMass", "GetMass"), BI, NAME_None)
724   Возвращает BI->GetBodyMass()
726 Иначе
728   Объявляет — TArray<Chaos::FPhysicsObject*> PhysicsObjects = GetAllPhysicsObjects();
729   Если (!PhysicsObjects.IsEmpty())
731     Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite(PhysicsObjects);
734     Записывает в PhysicsObjects значение PhysicsObjects.FilterByPredicate( [&Interface](Chaos::FPhysicsObject* Object) { return !Interface->AreAllDisabled({ &Object, 1 }); })
740     Возвращает Interface->GetMass(PhysicsObjects)
744 Возвращает 0.0f
```

<a id="sym-1347097"></a>

## UPrimitiveComponent::GetMass::__anon0533b6c70802

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 736 · function

```
UPrimitiveComponent::GetMass::__anon0533b6c70802(Chaos::FPhysicsObject* Object)
```

Лямбда AST · строки 736–738

```
735 Захват лямбды — [&Interface]
737 Возвращает !Interface->AreAllDisabled({ &Object, 1 })
```

<a id="sym-1347098"></a>

## UPrimitiveComponent::GetInertiaTensor

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 747 · function

```
FVector UPrimitiveComponent::GetInertiaTensor(FName BoneName) const
```

AST · строки 747–755

```
749 Если (FBodyInstance* BI = GetBodyInstance(BoneName))
751   Возвращает BI->GetBodyInertiaTensor()
754 Возвращает FVector::ZeroVector
```

<a id="sym-1347099"></a>

## UPrimitiveComponent::ScaleByMomentOfInertia

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 757 · function

```
FVector UPrimitiveComponent::ScaleByMomentOfInertia(FVector InputVector,FName BoneName) const
```

AST · строки 757–764

```
759 Объявляет — const FVector LocalInertiaTensor = GetInertiaTensor(BoneName);
760 Объявляет — const FVector InputVectorLocal = GetComponentTransform().InverseTransformVectorNoScale(InputVector);
761 Объявляет — const FVector LocalScaled = InputVectorLocal * LocalInertiaTensor;
762 Объявляет — const FVector WorldScaled = GetComponentTransform().TransformVectorNoScale(LocalScaled);
763 Возвращает WorldScaled
```

<a id="sym-1347100"></a>

## UPrimitiveComponent::CalculateMass

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 766 · function

```
float UPrimitiveComponent::CalculateMass(FName)
```

AST · строки 766–782

```
768 Если (BodyInstance.bOverrideMass)
770   Возвращает BodyInstance.GetMassOverride()
773 Если (BodyInstance.BodySetup.IsValid())
775   Возвращает BodyInstance.GetBodySetup()->CalculateMass(this)
777 Иначе
777   Если (UBodySetup * BodySetup = GetBodySetup())
779     Возвращает BodySetup->CalculateMass(this)
781 Возвращает 0.0f
```

<a id="sym-1347101"></a>

## UPrimitiveComponent::GetMaxDepenetrationVelocity

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 784 · function

```
float UPrimitiveComponent::GetMaxDepenetrationVelocity(FName BoneName)
```

AST · строки 784–795

```
786 Объявляет — FBodyInstance* BI = GetBodyInstance(BoneName);
787 Если (BI)
789   Возвращает BI->GetMaxDepenetrationVelocity()
794 Возвращает -1.0f
```

<a id="sym-1347102"></a>

## UPrimitiveComponent::SetMaxDepenetrationVelocity

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 797 · function

```
void UPrimitiveComponent::SetMaxDepenetrationVelocity(FName BoneName,float InMaxDepenetrationVelocity)
```

AST · строки 797–805

```
799 Объявляет — FBodyInstance* BI = GetBodyInstance(BoneName);
800 Если (BI)
802   Вызывает BI->SetMaxDepenetrationVelocity(InMaxDepenetrationVelocity)
```

<a id="sym-1347103"></a>

## UPrimitiveComponent::SetUseCCD

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 807 · function

```
void UPrimitiveComponent::SetUseCCD(bool bInUseCCD,FName BoneName)
```

AST · строки 807–814

```
809 Объявляет — FBodyInstance* BI = GetBodyInstance(BoneName);
810 Если (BI)
812   Вызывает BI->SetUseCCD(bInUseCCD)
```

<a id="sym-1347104"></a>

## UPrimitiveComponent::SetAllUseCCD

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 816 · function

```
void UPrimitiveComponent::SetAllUseCCD(bool bInUseCCD)
```

Передаёт управление SetUseCCD с аргументами bInUseCCD, NAME_None. Сам вызов записан как отдельная инструкция.

AST · строки 816–819

```
818 Вызывает SetUseCCD(bInUseCCD, NAME_None)
```

<a id="sym-1347105"></a>

## UPrimitiveComponent::SetUseMACD

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 822 · function

```
void UPrimitiveComponent::SetUseMACD(bool bInUseMACD,FName BoneName)
```

AST · строки 822–829

```
824 Объявляет — FBodyInstance* BI = GetBodyInstance(BoneName);
825 Если (BI)
827   Вызывает BI->SetUseMACD(bInUseMACD)
```

<a id="sym-1347106"></a>

## UPrimitiveComponent::SetAllUseMACD

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 831 · function

```
void UPrimitiveComponent::SetAllUseMACD(bool bInUseMACD)
```

Передаёт управление SetUseMACD с аргументами bInUseMACD, NAME_None. Сам вызов записан как отдельная инструкция.

AST · строки 831–834

```
833 Вызывает SetUseMACD(bInUseMACD, NAME_None)
```

<a id="sym-1347107"></a>

## UPrimitiveComponent::SetAllowPartialIslandSleep

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 836 · function

```
void UPrimitiveComponent::SetAllowPartialIslandSleep(bool bInAllowPartialIslandSleep,FName BoneName)
```

AST · строки 836–843

```
838 Объявляет — FBodyInstance* BI = GetBodyInstance(BoneName);
839 Если (BI)
841   Вызывает BI->SetAllowPartialIslandSleep(bInAllowPartialIslandSleep)
```

<a id="sym-1347108"></a>

## UPrimitiveComponent::SetAllAllowPartialIslandSleep

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 845 · function

```
void UPrimitiveComponent::SetAllAllowPartialIslandSleep(bool bInAllowPartialIslandSleep)
```

Передаёт управление SetAllowPartialIslandSleep с аргументами bInAllowPartialIslandSleep, NAME_None. Сам вызов записан как отдельная инструкция.

AST · строки 845–848

```
847 Вызывает SetAllowPartialIslandSleep(bInAllowPartialIslandSleep, NAME_None)
```

<a id="sym-1347109"></a>

## UPrimitiveComponent::PutRigidBodyToSleep

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 850 · function

```
void UPrimitiveComponent::PutRigidBodyToSleep(FName BoneName)
```

AST · строки 850–874

```
852 Объявляет — FBodyInstance* BI = GetBodyInstance(BoneName);
853 Если (BI)
855   Вызывает BI->PutInstanceToSleep()
857 Иначе
857   Если (BoneName == NAME_None)
859     Объявляет — TArray<Chaos::FPhysicsObject*> PhysicsObjects = GetAllPhysicsObjects();
860     Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite(PhysicsObjects);
862     Записывает в PhysicsObjects значение PhysicsObjects.FilterByPredicate( [&Interface](Chaos::FPhysicsObject* Object) { return !Interface->AreAllDisabled({ &Object, 1 }); } )
867     Вызывает Interface->PutToSleep(PhysicsObjects)
869   Иначе
869     Если (Chaos::FPhysicsObject* Object = GetPhysicsObjectByName(BoneName))
871       Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite({ &Object, 1 });
872       Вызывает Interface->PutToSleep({ &Object, 1 })
```

<a id="sym-1347110"></a>

## UPrimitiveComponent::PutRigidBodyToSleep::__anon0533b6c70902

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 863 · function

```
UPrimitiveComponent::PutRigidBodyToSleep::__anon0533b6c70902(Chaos::FPhysicsObject* Object)
```

Лямбда AST · строки 863–865

```
863 Захват лямбды — [&Interface]
864 Возвращает !Interface->AreAllDisabled({ &Object, 1 })
```

<a id="sym-1347111"></a>

## UPrimitiveComponent::PutAllRigidBodiesToSleep

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 876 · function

```
void UPrimitiveComponent::PutAllRigidBodiesToSleep()
```

Передаёт управление PutRigidBodyToSleep с аргументами NAME_None. Сам вызов записан как отдельная инструкция.

AST · строки 876–879

```
878 Вызывает PutRigidBodyToSleep(NAME_None)
```

<a id="sym-1347112"></a>

## UPrimitiveComponent::RigidBodyIsAwake

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 882 · function

```
bool UPrimitiveComponent::RigidBodyIsAwake(FName BoneName) const
```

AST · строки 882–891

```
884 Объявляет — FBodyInstance* BI = GetBodyInstance(BoneName);
885 Если (BI)
887   Возвращает BI->IsInstanceAwake()
890 Возвращает false
```

<a id="sym-1347113"></a>

## UPrimitiveComponent::IsAnyRigidBodyAwake

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 893 · function

```
bool UPrimitiveComponent::IsAnyRigidBodyAwake()
```

Возвращает результат RigidBodyIsAwake с аргументами NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–896

```
895 Возвращает RigidBodyIsAwake(NAME_None)
```

<a id="sym-1347114"></a>

## UPrimitiveComponent::SetNotifyRigidBodyCollision

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 899 · function

```
void UPrimitiveComponent::SetNotifyRigidBodyCollision(bool bNewNotifyRigidBodyCollision)
```

AST · строки 899–903

```
901 Вызывает BodyInstance.SetInstanceNotifyRBCollision(bNewNotifyRigidBodyCollision)
902 Вызывает OnComponentCollisionSettingsChanged()
```

<a id="sym-1347115"></a>

## UPrimitiveComponent::SetPhysMaterialOverride

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 907 · function

```
void UPrimitiveComponent::SetPhysMaterialOverride(UPhysicalMaterial * NewPhysMaterial)
```

Передаёт управление BodyInstance.SetPhysMaterialOverride с аргументами NewPhysMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 907–910

```
909 Вызывает BodyInstance.SetPhysMaterialOverride(NewPhysMaterial)
```

<a id="sym-1347116"></a>

## UPrimitiveComponent::GetComponentTransformFromBodyInstance

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 912 · function

```
FTransform UPrimitiveComponent::GetComponentTransformFromBodyInstance(FBodyInstance * UseBI)
```

Возвращает результат UseBI->GetUnrealWorldTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 912–915

```
914 Возвращает UseBI->GetUnrealWorldTransform()
```

<a id="sym-1347117"></a>

## UPrimitiveComponent::SyncComponentToRBPhysics

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 917 · function

```
void UPrimitiveComponent::SyncComponentToRBPhysics()
```

AST · строки 917–957

```
919 Если (!IsRegistered())
921   Вызывает UE_LOGF(LogPhysics, Log, "SyncComponentToRBPhysics : Component not registered (%ls)", *GetPathName())
922   Завершает вызов без значения
926 Объявляет — FBodyInstance* UseBI = GetBodyInstance();
927 Если (UseBI == NULL || !UseBI->IsValidBodyInstance())
929   Вызывает UE_LOGF(LogPhysics, Log, "SyncComponentToRBPhysics : Missing or invalid BodyInstance (%ls)", *GetPathName())
930   Завершает вызов без значения
933 Объявляет — AActor* Owner = GetOwner();
934 Если (Owner != NULL)
936   Если (!IsValid(Owner) || !Owner->CheckStillInWorld())
938     Завершает вызов без значения
942 Если (!IsValidChecked(this) || !IsSimulatingPhysics() || !RigidBodyIsAwake())
944   Завершает вызов без значения
948 Объявляет — const FTransform NewTransform = GetComponentTransformFromBodyInstance(UseBI);
949 Если (!NewTransform.EqualsNoScale(GetComponentTransform()))
951   Объявляет — const FVector MoveBy = NewTransform.GetLocation() - GetComponentTransform().GetLocation();
952   Объявляет — const FRotator NewRotation = NewTransform.Rotator();
955   Вызывает MoveComponent(MoveBy, NewRotation, false, NULL, MOVECOMP_SkipPhysicsMove)
```

<a id="sym-1347118"></a>

## GetRootWelded

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 960 · function

```
UPrimitiveComponent * GetRootWelded(const UPrimitiveComponent * PrimComponent,FName ParentSocketName=NAME_None,FName * OutSocketName=NULL,bool bAboutToWeld=false)
```

AST · строки 960–998

```
962 Объявляет — UPrimitiveComponent * Result = NULL;
963 Объявляет — UPrimitiveComponent * RootComponent = Cast<UPrimitiveComponent>(PrimComponent->GetAttachParent());
966 Если (FBodyInstance* BI = PrimComponent->GetBodyInstance(ParentSocketName, false))
968   Если (bAboutToWeld == false && BI->WeldParent == nullptr && BI->bAutoWeld == false)
970     Возвращает NULL
974 Объявляет — FName PrevSocketName = ParentSocketName;
975 Объявляет — FName SocketName = NAME_None;
976 Объявляет — FBodyInstance* RootBI = NULL;
977 Цикл — for (; RootComponent; RootComponent = Cast<UPrimitiveComponent>(RootComponent->GetAttachParent()))
979   Записывает в Result значение RootComponent
980   Записывает в SocketName значение PrevSocketName
981   Записывает в PrevSocketName значение RootComponent->GetAttachSocketName()
983   Записывает в RootBI значение RootComponent->GetBodyInstance(SocketName, false)
984   Если (RootBI && (!RootBI->IsValidBodyInstance() || RootBI->WeldParent != nullptr))
986     Переходит к следующей итерации — continue;
989   Выходит из ближайшего цикла или switch — break;
992 Если (OutSocketName)
994   Записывает в *OutSocketName значение SocketName
997 Возвращает Result
```

<a id="sym-1347119"></a>

## UPrimitiveComponent::GetWeldedBodies

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1000 · function

```
void UPrimitiveComponent::GetWeldedBodies(TArray<FBodyInstance * > & OutWeldedBodies,TArray<FName> & OutLabels,bool bIncludingAutoWeld)
```

AST · строки 1000–1018

```
1002 Вызывает OutWeldedBodies.Add(&BodyInstance)
1003 Вызывает OutLabels.Add(NAME_None)
1005 Перебор — for (USceneComponent * Child : GetAttachChildren())
1007   Если (UPrimitiveComponent * PrimChild = Cast<UPrimitiveComponent>(Child))
1009     Если (FBodyInstance* BI = PrimChild->GetBodyInstance(NAME_None, false))
1011       Если (BI->WeldParent != nullptr || (bIncludingAutoWeld && BI->bAutoWeld))
1013         Вызывает PrimChild->GetWeldedBodies(OutWeldedBodies, OutLabels, bIncludingAutoWeld)
```

<a id="sym-1347120"></a>

## GetRootBodyAndBoneName

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1020 · function

```
void GetRootBodyAndBoneName(const UPrimitiveComponent * RootComponent,const FName & SocketName,FBodyInstance * & OutRootBI,FName & OutBoneName)
```

AST · строки 1020–1038

```
1022 Объявляет — FBodyInstance* RootBI = RootComponent->GetBodyInstance(SocketName, false);
1023 Объявляет — FName BoneName = SocketName;
1026 Если (!RootBI && RootComponent->IsA<USkeletalMeshComponent>())
1028   Объявляет — const USkeletalMeshComponent* RootSkeletal = Cast<USkeletalMeshComponent>(RootComponent);
1029   Если (const USkeletalMeshSocket* Socket = RootSkeletal->GetSocketByName(SocketName))
1031     Записывает в BoneName значение Socket->BoneName
1032     Записывает в RootBI значение RootComponent->GetBodyInstance(BoneName, false)
1036 Записывает в OutRootBI значение RootBI
1037 Записывает в OutBoneName значение BoneName
```

<a id="sym-1347121"></a>

## UPrimitiveComponent::WeldToImplementation

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1040 · function

```
bool UPrimitiveComponent::WeldToImplementation(USceneComponent * InParent,FName ParentSocketName,bool bWeldSimulatedChild,bool bWeldToKinematicParent)
```

AST с фрагментами · строки 1040–1120

```
1042 Вызывает SCOPE_CYCLE_COUNTER(STAT_WeldPhysics)
1045 Если (GetAttachParent() != InParent || GetAttachSocketName() != ParentSocketName)
1047   Возвращает false
1051 Объявляет — FBodyInstance* BI = GetBodyInstance(NAME_None, false);
1052 Если (BI == NULL)
1054   Возвращает false
1057 Если (BI->ShouldInstanceSimulatingPhysics() && bWeldSimulatedChild == false)
1059   Возвращает false
1063 Объявляет — ECollisionEnabled::Type CollisionType = BI->GetCollisionEnabled();
1064 Если (CollisionType == ECollisionEnabled::QueryOnly || CollisionType == ECollisionEnabled::NoCollision)
1066   Возвращает false
1069 Вызывает UnWeldFromParent()
1071 Объявляет — FName SocketName;
1072 Объявляет — UPrimitiveComponent * RootComponent = GetRootWelded(this, ParentSocketName, &SocketName, true);
1074 Если (RootComponent)
1076   Объявляет — FBodyInstance* RootBI = nullptr;
1077   Объявляет — FName BoneName;
1078   Вызывает GetRootBodyAndBoneName(RootComponent, SocketName, RootBI, BoneName)
1080   Если (RootBI)
1082     Если (BI->WeldParent == RootBI)
1084       Возвращает true
1093     Если ((RootComponent->IsSimulatingPhysics(BoneName) == false) && (bWeldToKinematicParent == false))
1095       Объявляет — void* OriginalWeldParent = nullptr;
1098       Операция — UE_AUTORTFM_OPEN { OriginalWeldParent = FPlatformAtomics::InterlockedExchangePtr((void**)&BI->WeldParent, nullptr); }
1101       Вызывает AutoRTFM::OnAbort([BI, OriginalWeldParent] { void* Old = FPlatformAtomics::InterlockedExchangePtr((void**)&BI->WeldParent, OriginalWeldParent); ensure(nullptr == Old); })
1107       Вызывает SetSimulatePhysics(false)
1108       Возвращает false
1112     Объявляет — FTransform RelativeTM = RootComponent == GetAttachParent() ? GetRelativeTransform() : GetComponentToWorld().GetRelativeTransform(RootComponent->GetComponentToWorld());
1113     Вызывает RootBI->Weld(BI, GetComponentToWorld())
1115     Возвращает true
1119 Возвращает false
```

<a id="sym-1347122"></a>

## UPrimitiveComponent::WeldToImplementation::__anon0533b6c70a02

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1102 · function

```
UPrimitiveComponent::WeldToImplementation::__anon0533b6c70a02
```

Лямбда AST · строки 1102–1105

```
1101 Захват лямбды — [BI, OriginalWeldParent]
1103 Объявляет — void* Old = FPlatformAtomics::InterlockedExchangePtr((void**)&BI->WeldParent, OriginalWeldParent);
1104 Вызывает ensure(nullptr == Old)
```

<a id="sym-1347123"></a>

## UPrimitiveComponent::WeldTo

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1122 · function

```
void UPrimitiveComponent::WeldTo(USceneComponent * InParent,FName InSocketName,bool bWeldToKinematicParent)
```

AST · строки 1122–1132

```
1125 Если (GetAttachParent() != InParent || GetAttachSocketName() != InSocketName)
1127   Вызывает AttachToComponent(InParent, FAttachmentTransformRules::KeepWorldTransform, InSocketName)
1130 Объявляет — const bool bWeldSimulatedChild = true;
1131 Вызывает WeldToImplementation(InParent, InSocketName, bWeldSimulatedChild, bWeldToKinematicParent)
```

<a id="sym-1347124"></a>

## UPrimitiveComponent::UnWeldFromParent

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1134 · function

```
void UPrimitiveComponent::UnWeldFromParent()
```

AST с фрагментами · строки 1134–1238

```
1136 Объявляет — FBodyInstance* NewRootBI = GetBodyInstance(NAME_None, false);
1137 Объявляет — UWorld* CurrentWorld = GetWorld();
1138 Если (NewRootBI == NULL || NewRootBI->WeldParent == nullptr || CurrentWorld == nullptr || CurrentWorld->GetPhysicsScene() == nullptr || !IsValidChecked(this) || IsUnreachable())
1140   Завершает вызов без значения
1145 Если (GExitPurge)
1147   Завершает вызов без значения
1150 Вызывает SCOPE_CYCLE_COUNTER(STAT_UnweldPhysics)
1152 Объявляет — FName SocketName;
1153 Объявляет — UPrimitiveComponent * RootComponent = GetRootWelded(this, GetAttachSocketName(), &SocketName);
1155 Если (RootComponent)
1157   Объявляет — FBodyInstance* RootBI = nullptr;
1158   Объявляет — FName BoneName;
1159   Вызывает GetRootBodyAndBoneName(RootComponent, SocketName, RootBI, BoneName)
1161   Если (RootBI != nullptr)
1163     Объявляет — bool bRootIsBeingDeleted = !IsValidChecked(RootComponent) || RootComponent->IsUnreachable();
1164     Объявляет — const FBodyInstance* PrevWeldParent = NewRootBI->WeldParent;
1165     Вызывает RootBI->UnWeld(NewRootBI)
1168     Объявляет — void* OriginalWeldParent = nullptr;
1171     Операция — UE_AUTORTFM_OPEN { OriginalWeldParent = FPlatformAtomics::InterlockedExchangePtr((void**)&NewRootBI->WeldParent, nullptr); }
1174     Вызывает AutoRTFM::OnAbort([NewRootBI, OriginalWeldParent] { void* Old = FPlatformAtomics::InterlockedExchangePtr((void**)&NewRootBI->WeldParent, OriginalWeldParent); ensure(nullptr == Old); })
1181     Объявляет — bool bHasBodySetup = GetBodySetup() != nullptr;
1184     Если (!bRootIsBeingDeleted && bHasBodySetup && NewRootBI->IsValidBodyInstance() == false)
1186       Объявляет — bool bPrevAutoWeld = NewRootBI->bAutoWeld;
1187       Записывает в NewRootBI->bAutoWeld значение false
1188       Вызывает NewRootBI->InitBody(GetBodySetup(), GetComponentToWorld(), this, CurrentWorld->GetPhysicsScene())
1189       Записывает в NewRootBI->bAutoWeld значение bPrevAutoWeld
1192     Если (PrevWeldParent == nullptr)
1194       Завершает вызов без значения
1198     Объявляет — TArray<FBodyInstance*> ChildrenBodies;
1199     Объявляет — TArray<FName> ChildrenLabels;
1200     Вызывает GetWeldedBodies(ChildrenBodies, ChildrenLabels)
1202     Цикл — for (int32 ChildIdx = 0; ChildIdx < ChildrenBodies.Num(); ++ChildIdx)
1204       Объявляет — FBodyInstance* ChildBI = ChildrenBodies[ChildIdx];
1205       Вызывает checkSlow(ChildBI)
1206       Если (ChildBI != NewRootBI)
1208         Если (!bRootIsBeingDeleted)
1210           Вызывает RootBI->UnWeld(ChildBI)
1215         Объявляет — void* OriginalWeldParent = nullptr;
1219         Операция — UE_AUTORTFM_OPEN { OriginalWeldParent = FPlatformAtomics::InterlockedExchangePtr((void**)&ChildBI->WeldParent, nullptr); }
1222         Вызывает AutoRTFM::OnAbort([ChildBI, OriginalWeldParent] { void* Old = FPlatformAtomics::InterlockedExchangePtr((void**)&ChildBI->WeldParent, OriginalWeldParent); ensure(nullptr == Old); })
1231     Если (!bRootIsBeingDeleted && NewRootBI->IsInstanceSimulatingPhysics())
1233       Вызывает NewRootBI->ApplyWeldOnChildren()
```

<a id="sym-1347125"></a>

## UPrimitiveComponent::UnWeldFromParent::__anon0533b6c70b02

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1175 · function

```
UPrimitiveComponent::UnWeldFromParent::__anon0533b6c70b02
```

Лямбда AST · строки 1175–1178

```
1174 Захват лямбды — [NewRootBI, OriginalWeldParent]
1176 Объявляет — void* Old = FPlatformAtomics::InterlockedExchangePtr((void**)&NewRootBI->WeldParent, OriginalWeldParent);
1177 Вызывает ensure(nullptr == Old)
```

<a id="sym-1347126"></a>

## UPrimitiveComponent::UnWeldFromParent::__anon0533b6c70c02

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1223 · function

```
UPrimitiveComponent::UnWeldFromParent::__anon0533b6c70c02
```

Лямбда AST · строки 1223–1226

```
1222 Захват лямбды — [ChildBI, OriginalWeldParent]
1224 Объявляет — void* Old = FPlatformAtomics::InterlockedExchangePtr((void**)&ChildBI->WeldParent, OriginalWeldParent);
1225 Вызывает ensure(nullptr == Old)
```

<a id="sym-1347127"></a>

## UPrimitiveComponent::UnWeldChildren

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1240 · function

```
void UPrimitiveComponent::UnWeldChildren()
```

AST · строки 1240–1252

```
1242 Перебор — for (TObjectPtr<USceneComponent> ChildComponent : GetAttachChildren())
1244   Если (ChildComponent.GetResidence() == EResidence::Local)
1246     Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(ChildComponent))
1248       Вызывает PrimComp->UnWeldFromParent()
```

<a id="sym-1347128"></a>

## UPrimitiveComponent::GetBodyInstance

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1254 · function

```
FBodyInstance * UPrimitiveComponent::GetBodyInstance(FName BoneName,bool bGetWelded,int32 Index) const
```

AST · строки 1254–1257

```
1256 Возвращает const_cast<FBodyInstance*>((bGetWelded && BodyInstance.WeldParent) ? BodyInstance.WeldParent : &BodyInstance)
```

<a id="sym-1347129"></a>

## UPrimitiveComponent::GetBodyInstanceAsyncPhysicsTickHandle

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1259 · function

```
FBodyInstanceAsyncPhysicsTickHandle UPrimitiveComponent::GetBodyInstanceAsyncPhysicsTickHandle(FName BoneName,bool bGetWelded,int32 Index) const
```

AST · строки 1259–1270

```
1261 Если (FBodyInstance* BI = GetBodyInstance(BoneName, bGetWelded, Index))
1263   Возвращает BI->GetBodyInstanceAsyncPhysicsTickHandle()
1265 Иначе
1267   Возвращает FBodyInstanceAsyncPhysicsTickHandle()
```

<a id="sym-1347130"></a>

## UPrimitiveComponent::GetSquaredDistanceToCollision

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1272 · function

```
bool UPrimitiveComponent::GetSquaredDistanceToCollision(const FVector & Point,float & OutSquaredDistance,FVector & OutClosestPointOnCollision) const
```

AST · строки 1272–1283

```
1274 Записывает в OutClosestPointOnCollision значение Point
1276 Объявляет — FBodyInstance* BodyInst = GetBodyInstance();
1277 Если (BodyInst != nullptr)
1279   Возвращает BodyInst->GetSquaredDistanceToBody(Point, OutSquaredDistance, OutClosestPointOnCollision)
1282 Возвращает false
```

<a id="sym-1347131"></a>

## UPrimitiveComponent::GetClosestPointOnCollision

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1285 · function

```
float UPrimitiveComponent::GetClosestPointOnCollision(const FVector & Point,FVector & OutPointOnBody,FName BoneName) const
```

AST · строки 1285–1295

```
1287 Записывает в OutPointOnBody значение Point
1289 Если (FBodyInstance* BodyInst = GetBodyInstance(BoneName, /*bGetWelded=*/ false))
1291   Возвращает BodyInst->GetDistanceToBody(Point, OutPointOnBody)
1294 Возвращает -1.f
```

<a id="sym-1347132"></a>

## UPrimitiveComponent::IsSimulatingPhysics

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1297 · function

```
bool UPrimitiveComponent::IsSimulatingPhysics(FName BoneName) const
```

AST · строки 1297–1331

```
1299 Если (FBodyInstance* BodyInst = GetBodyInstance(BoneName))
1301   Возвращает BodyInst->IsInstanceSimulatingPhysics()
1303 Иначе
1305   Объявляет — TArray<Chaos::FPhysicsObjectHandle> PhysicsObjects;
1306   Если (BoneName != NAME_None)
1308     Вызывает PhysicsObjects.Add(GetPhysicsObjectByName(BoneName))
1310   Иначе
1312     Записывает в PhysicsObjects значение GetAllPhysicsObjects()
1315   Если (PhysicsObjects.IsEmpty())
1317     Возвращает false
1320   Объявляет — FLockedReadPhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockRead(PhysicsObjects);
1322   Вызывает PhysicsObjects.RemoveAllSwap( [&Interface](Chaos::FPhysicsObjectHandle Object) { return Interface->AreAllDisabled({ &Object, 1 }); }, EAllowShrinking::No)
1329   Возвращает Interface->AreAllDynamicOrSleeping(PhysicsObjects)
```

<a id="sym-1347133"></a>

## UPrimitiveComponent::IsSimulatingPhysics::__anon0533b6c70d02

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1324 · function

```
UPrimitiveComponent::IsSimulatingPhysics::__anon0533b6c70d02(Chaos::FPhysicsObjectHandle Object)
```

Лямбда AST · строки 1324–1326

```
1323 Захват лямбды — [&Interface]
1325 Возвращает Interface->AreAllDisabled({ &Object, 1 })
```

<a id="sym-1347134"></a>

## UPrimitiveComponent::GetComponentVelocity

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1333 · function

```
FVector UPrimitiveComponent::GetComponentVelocity() const
```

AST · строки 1333–1345

```
1335 Если (IsSimulatingPhysics())
1337   Объявляет — FBodyInstance* BodyInst = GetBodyInstance();
1338   Если (BodyInst != NULL)
1340     Возвращает BodyInst->GetUnrealWorldVelocity()
1344 Возвращает Super::GetComponentVelocity()
```

<a id="sym-1347135"></a>

## UPrimitiveComponent::SetCollisionObjectType

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1347 · function

```
void UPrimitiveComponent::SetCollisionObjectType(ECollisionChannel Channel)
```

Передаёт управление BodyInstance.SetObjectType с аргументами Channel. Сам вызов записан как отдельная инструкция.

AST · строки 1347–1350

```
1349 Вызывает BodyInstance.SetObjectType(Channel)
```

<a id="sym-1347136"></a>

## UPrimitiveComponent::SetCollisionResponseToChannel

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1352 · function

```
void UPrimitiveComponent::SetCollisionResponseToChannel(ECollisionChannel Channel,ECollisionResponse NewResponse)
```

AST · строки 1352–1358

```
1354 Если (BodyInstance.SetResponseToChannel(Channel, NewResponse))
1356   Вызывает OnComponentCollisionSettingsChanged()
```

<a id="sym-1347137"></a>

## UPrimitiveComponent::SetCollisionResponseToAllChannels

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1360 · function

```
void UPrimitiveComponent::SetCollisionResponseToAllChannels(enum ECollisionResponse NewResponse)
```

AST · строки 1360–1366

```
1362 Если (BodyInstance.SetResponseToAllChannels(NewResponse))
1364   Вызывает OnComponentCollisionSettingsChanged()
```

<a id="sym-1347138"></a>

## UPrimitiveComponent::SetCollisionResponseToChannels

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1368 · function

```
void UPrimitiveComponent::SetCollisionResponseToChannels(const FCollisionResponseContainer & NewReponses)
```

AST · строки 1368–1374

```
1370 Если (BodyInstance.SetResponseToChannels(NewReponses))
1372   Вызывает OnComponentCollisionSettingsChanged()
```

<a id="sym-1347139"></a>

## UPrimitiveComponent::SetCollisionEnabled

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1376 · function

```
void UPrimitiveComponent::SetCollisionEnabled(ECollisionEnabled::Type NewType)
```

AST · строки 1376–1394

```
1378 Объявляет — ECollisionEnabled::Type CurrentType = BodyInstance.GetCollisionEnabled();
1380 Если (CurrentType != NewType)
1382   Вызывает BodyInstance.SetCollisionEnabled(NewType)
1384   Вызывает EnsurePhysicsStateCreated()
1385   Вызывает OnComponentCollisionSettingsChanged()
1387   Если (IsRegistered() && BodyInstance.bSimulatePhysics && !IsWelded())
1390     Вызывает BodyInstance.ApplyWeldOnChildren()
```

<a id="sym-1347140"></a>

## UPrimitiveComponent::SetCollisionProfileName

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1397 · function

```
void UPrimitiveComponent::SetCollisionProfileName(FName InCollisionProfileName,bool bUpdateOverlaps)
```

AST · строки 1397–1421

```
1399 Вызывает SCOPE_CYCLE_COUNTER(STAT_PrimComp_SetCollisionProfileName)
1401 Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
1402 Если (ThreadContext.ConstructedObject == this)
1406   Вызывает BodyInstance.SetCollisionProfileNameDeferred(InCollisionProfileName)
1408 Иначе
1408   Если (InCollisionProfileName != BodyInstance.GetCollisionProfileName())
1410     Объявляет — ECollisionEnabled::Type OldCollisionEnabled = BodyInstance.GetCollisionEnabled();
1411     Вызывает BodyInstance.SetCollisionProfileName(InCollisionProfileName)
1413     Объявляет — ECollisionEnabled::Type NewCollisionEnabled = BodyInstance.GetCollisionEnabled();
1415     Если (OldCollisionEnabled != NewCollisionEnabled)
1417       Вызывает EnsurePhysicsStateCreated()
1419     Вызывает OnComponentCollisionSettingsChanged(bUpdateOverlaps)
```

<a id="sym-1347141"></a>

## UPrimitiveComponent::GetCollisionProfileName

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1423 · function

```
FName UPrimitiveComponent::GetCollisionProfileName() const
```

Возвращает результат BodyInstance.GetCollisionProfileName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1423–1426

```
1425 Возвращает BodyInstance.GetCollisionProfileName()
```

<a id="sym-1347142"></a>

## UPrimitiveComponent::OnActorEnableCollisionChanged

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1428 · function

```
void UPrimitiveComponent::OnActorEnableCollisionChanged()
```

AST · строки 1428–1432

```
1430 Вызывает BodyInstance.UpdatePhysicsFilterData()
1431 Вызывает OnComponentCollisionSettingsChanged(false)
```

<a id="sym-1347143"></a>

## UPrimitiveComponent::OnComponentCollisionSettingsChanged

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1434 · function

```
void UPrimitiveComponent::OnComponentCollisionSettingsChanged(bool bUpdateOverlaps)
```

AST · строки 1434–1459

```
1436 Если (IsRegistered() && !IsTemplate())
1439   Если (IsQueryCollisionEnabled())
1441     Вызывает ClearSkipUpdateOverlaps()
1444   Если (bUpdateOverlaps)
1446     Вызывает UpdateOverlaps()
1450   Объявляет — const bool bNewNavRelevant = IsNavigationRelevant();
1451   Если (bNavigationRelevant != bNewNavRelevant)
1453     Записывает в bNavigationRelevant значение bNewNavRelevant
1454     Вызывает FNavigationSystem::UpdateComponentData(*this)
1457   Вызывает OnComponentCollisionSettingsChangedEvent.Broadcast(this)
```

<a id="sym-1347144"></a>

## UPrimitiveComponent::K2_LineTraceComponent

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1461 · function

```
bool UPrimitiveComponent::K2_LineTraceComponent(FVector TraceStart,FVector TraceEnd,bool bTraceComplex,bool bShowTrace,bool bPersistentShowTrace,FVector & HitLocation,FVector & HitNormal,FName & BoneName,FHitResult & OutHit)
```

AST · строки 1461–1491

```
1463 Объявляет — FCollisionQueryParams LineParams(SCENE_QUERY_STAT(KismetTraceComponent), bTraceComplex);
1464 Объявляет — const bool bDidHit = LineTraceComponent(OutHit, TraceStart, TraceEnd, LineParams);
1466 Если ( bDidHit )
1469   Записывает в HitLocation значение OutHit.Location
1470   Записывает в HitNormal значение OutHit.Normal
1471   Записывает в BoneName значение OutHit.BoneName
1473 Иначе
1476   Записывает в HitLocation значение FVector::ZeroVector
1477   Записывает в HitNormal значение FVector::ZeroVector
1478   Записывает в BoneName значение NAME_None
1481 Если ( bShowTrace )
1483   Вызывает DrawDebugLine(GetWorld(), TraceStart, bDidHit ? HitLocation : TraceEnd, FColor(255, 128, 0), bPersistentShowTrace, -1.0f, 0, 2.0f)
1484   Если (bDidHit)
1486     Вызывает DrawDebugLine(GetWorld(), HitLocation, TraceEnd, FColor(0, 128, 255), bPersistentShowTrace, -1.0f, 0, 2.0f)
1490 Возвращает bDidHit
```

<a id="sym-1347145"></a>

## UPrimitiveComponent::K2_SphereTraceComponent

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1493 · function

```
bool UPrimitiveComponent::K2_SphereTraceComponent(FVector TraceStart,FVector TraceEnd,float SphereRadius,bool bTraceComplex,bool bShowTrace,bool bPersistentShowTrace,FVector & HitLocation,FVector & HitNormal,FName & BoneName,FHitResult & OutHit)
```

AST · строки 1493–1525

```
1495 Объявляет — FCollisionShape SphereShape;
1496 Вызывает SphereShape.SetSphere(SphereRadius)
1497 Объявляет — bool bDidHit = SweepComponent(OutHit, TraceStart, TraceEnd, FQuat::Identity, SphereShape, bTraceComplex);
1499 Если (bDidHit)
1502   Записывает в HitLocation значение OutHit.Location
1503   Записывает в HitNormal значение OutHit.Normal
1504   Записывает в BoneName значение OutHit.BoneName
1506 Иначе
1509   Записывает в HitLocation значение FVector::ZeroVector
1510   Записывает в HitNormal значение FVector::ZeroVector
1511   Записывает в BoneName значение NAME_None
1514 Если (bShowTrace)
1516   Вызывает DrawDebugLine(GetWorld(), TraceStart, bDidHit ? HitLocation : TraceEnd, FColor(255, 128, 0), bPersistentShowTrace, -1.0f, 0, 2.0f)
1517   Если (bDidHit)
1519     Вызывает DrawDebugLine(GetWorld(), HitLocation, TraceEnd, FColor(0, 128, 255), bPersistentShowTrace, -1.0f, 0, 2.0f)
1520     Вызывает DrawDebugSphere(GetWorld(), HitLocation, SphereRadius, 16, FColor(255, 0, 0), bPersistentShowTrace, -1.0f, 0, 0.25f)
1524 Возвращает bDidHit
```

<a id="sym-1347146"></a>

## UPrimitiveComponent::K2_BoxOverlapComponent

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1527 · function

```
bool UPrimitiveComponent::K2_BoxOverlapComponent(FVector InBoxCentre,const FBox InBox,bool bTraceComplex,bool bShowTrace,bool bPersistentShowTrace,FVector & HitLocation,FVector & HitNormal,FName & BoneName,FHitResult & OutHit)
```

AST · строки 1527–1546

```
1529 Объявляет — FCollisionShape QueryBox = FCollisionShape::MakeBox(InBox.GetExtent());
1531 Объявляет — TArray<FOverlapResult> OverlapResult;
1532 Объявляет — bool bHit = OverlapComponentWithResult(InBoxCentre, FQuat::Identity, QueryBox, OverlapResult);
1533 Если (bHit && !OverlapResult.IsEmpty())
1535   Записывает в OutHit значение ConvertOverlapToHitResult(OverlapResult[0])
1538 Если (bShowTrace)
1540   Объявляет — FColor BoxColor = bHit ? FColor::Red : FColor::Green;
1542   Вызывает DrawDebugBox(GetWorld(), InBoxCentre, QueryBox.GetExtent(), FQuat::Identity, BoxColor, bPersistentShowTrace, -1.0f, 0, 0.4f)
1545 Возвращает bHit
```

<a id="sym-1347147"></a>

## UPrimitiveComponent::K2_SphereOverlapComponent

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1548 · function

```
bool UPrimitiveComponent::K2_SphereOverlapComponent(FVector InSphereCentre,float InSphereRadius,bool bTraceComplex,bool bShowTrace,bool bPersistentShowTrace,FVector & HitLocation,FVector & HitNormal,FName & BoneName,FHitResult & OutHit)
```

AST · строки 1548–1567

```
1550 Объявляет — FCollisionShape QuerySphere = FCollisionShape::MakeSphere(InSphereRadius);
1552 Объявляет — TArray<FOverlapResult> OverlapResult;
1553 Объявляет — bool bHit = OverlapComponentWithResult(InSphereCentre, FQuat::Identity, QuerySphere, OverlapResult);
1554 Если (bHit && !OverlapResult.IsEmpty())
1556   Записывает в OutHit значение ConvertOverlapToHitResult(OverlapResult[0])
1559 Если (bShowTrace)
1561   Объявляет — FColor SphereColor = bHit ? FColor::Red : FColor::Green;
1563   Вызывает DrawDebugSphere(GetWorld(), InSphereCentre, QuerySphere.GetSphereRadius(), 16, SphereColor, bPersistentShowTrace, -1.0f, 0, 0.4f)
1566 Возвращает bHit
```

<a id="sym-1347148"></a>

## UPrimitiveComponent::GetCollisionEnabled

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1569 · function

```
ECollisionEnabled::Type UPrimitiveComponent::GetCollisionEnabled() const
```

AST · строки 1569–1578

```
1571 Объявляет — AActor* Owner = GetOwner();
1572 Если (Owner && !Owner->GetActorEnableCollision())
1574   Возвращает ECollisionEnabled::NoCollision
1577 Возвращает BodyInstance.GetCollisionEnabled(false)
```

<a id="sym-1347149"></a>

## UPrimitiveComponent::GetCollisionResponseToChannel

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1580 · function

```
ECollisionResponse UPrimitiveComponent::GetCollisionResponseToChannel(ECollisionChannel Channel) const
```

Возвращает результат BodyInstance.GetResponseToChannel с аргументами Channel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1580–1583

```
1582 Возвращает BodyInstance.GetResponseToChannel(Channel)
```

<a id="sym-1347150"></a>

## UPrimitiveComponent::GetCollisionResponseToChannels

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1585 · function

```
const FCollisionResponseContainer & UPrimitiveComponent::GetCollisionResponseToChannels() const
```

Возвращает результат BodyInstance.GetResponseToChannels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1585–1588

```
1587 Возвращает BodyInstance.GetResponseToChannels()
```

<a id="sym-1347151"></a>

## UPrimitiveComponent::UpdatePhysicsToRBChannels

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1590 · function

```
void UPrimitiveComponent::UpdatePhysicsToRBChannels()
```

AST · строки 1590–1596

```
1592 Если (BodyInstance.IsValidBodyInstance())
1594   Вызывает BodyInstance.UpdatePhysicsFilterData()
```

<a id="sym-1347152"></a>

## UPrimitiveComponent::GetPhysicsObjectById

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1598 · function

```
Chaos::FPhysicsObject * UPrimitiveComponent::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

AST · строки 1598–1606

```
1600 Если (!BodyInstance.IsValidBodyInstance())
1602   Возвращает nullptr
1605 Возвращает BodyInstance.GetPhysicsActor()->GetPhysicsObject()
```

<a id="sym-1347153"></a>

## UPrimitiveComponent::GetPhysicsObjectByName

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1608 · function

```
Chaos::FPhysicsObject * UPrimitiveComponent::GetPhysicsObjectByName(const FName & Name) const
```

Возвращает результат GetPhysicsObjectById с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1608–1611

```
1610 Возвращает GetPhysicsObjectById(0)
```

<a id="sym-1347154"></a>

## UPrimitiveComponent::GetAllPhysicsObjects

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1613 · function

```
TArray<Chaos::FPhysicsObject * > UPrimitiveComponent::GetAllPhysicsObjects() const
```

AST · строки 1613–1617

```
1615 Объявляет — TArray<Chaos::FPhysicsObject*> Bodies = { GetPhysicsObjectById(INDEX_NONE) };
1616 Возвращает Bodies
```

<a id="sym-1347155"></a>

## UPrimitiveComponent::GetIdFromGTParticle

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1619 · function

```
Chaos::FPhysicsObjectId UPrimitiveComponent::GetIdFromGTParticle(Chaos::FGeometryParticle * Particle) const
```

AST · строки 1619–1622

```
1621 Возвращает 0
```

<a id="sym-1347156"></a>

## UPrimitiveComponent::ResolvePhysicsBodyInstanceOwner

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1624 · function

```
IPhysicsBodyInstanceOwner * UPrimitiveComponent::ResolvePhysicsBodyInstanceOwner(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1624–1627

```
1626 Возвращает this
```

<a id="sym-1347157"></a>

## UPrimitiveComponent::GetSourceObjectOwner

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1629 · function

```
UObject * UPrimitiveComponent::GetSourceObjectOwner() const
```

Возвращает результат GetOwner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1629–1632

```
1631 Возвращает GetOwner()
```

<a id="sym-1347158"></a>

## UPrimitiveComponent::GetPhysicsMaterialOverride

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1634 · function

```
UPhysicalMaterial * UPrimitiveComponent::GetPhysicsMaterialOverride() const
```

Возвращает результат BodyInstance.GetPhysMaterialOverride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1634–1637

```
1636 Возвращает BodyInstance.GetPhysMaterialOverride()
```

<a id="sym-1347159"></a>

## UPrimitiveComponent::GetPhysicsMaterialBase

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1639 · function

```
UMaterialInterface * UPrimitiveComponent::GetPhysicsMaterialBase() const
```

AST · строки 1639–1642

```
1641 Возвращает IsA<UMeshComponent>() ? GetMaterial(0) : nullptr
```

<a id="sym-1347160"></a>

## UPrimitiveComponent::IsPhysicsOwnerMovable

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1644 · function

```
bool UPrimitiveComponent::IsPhysicsOwnerMovable() const
```

Результат определяет оператор == для левого операнда Mobility и правого операнда EComponentMobility::Movable.

AST · строки 1644–1647

```
1646 Возвращает Mobility == EComponentMobility::Movable
```

<a id="sym-1347161"></a>

## UPrimitiveComponent::IsPhysicsOwnerSimulatingPhysics

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1649 · function

```
bool UPrimitiveComponent::IsPhysicsOwnerSimulatingPhysics() const
```

AST · строки 1649–1660

```
1651 Объявляет — bool bBaseIsSimulatingPhysics = false;
1652 Объявляет — const USceneComponent* AttachParentComponent = this;
1653 Цикл с условием — while (!bBaseIsSimulatingPhysics && AttachParentComponent)
1655   Записывает в bBaseIsSimulatingPhysics значение AttachParentComponent->IsSimulatingPhysics()
1656   Записывает в AttachParentComponent значение AttachParentComponent->GetAttachParent()
1659 Возвращает bBaseIsSimulatingPhysics
```

<a id="sym-1347162"></a>

## UPrimitiveComponent::GetPhysicsOwnerVelocity

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1662 · function

```
FVector UPrimitiveComponent::GetPhysicsOwnerVelocity() const
```

Возвращает результат GetComponentVelocity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1662–1665

```
1664 Возвращает GetComponentVelocity()
```

<a id="sym-1347163"></a>

## UPrimitiveComponent::GetPhysicsOwnerAttachmentRoot

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1667 · function

```
UObject * UPrimitiveComponent::GetPhysicsOwnerAttachmentRoot() const
```

Возвращает результат GetAttachmentRoot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1667–1670

```
1669 Возвращает GetAttachmentRoot()
```

<a id="sym-1347164"></a>

## UPrimitiveComponent::IsPhysicsObjectWorldGeometry

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1672 · function

```
bool UPrimitiveComponent::IsPhysicsObjectWorldGeometry() const
```

Возвращает результат IsWorldGeometry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1672–1675

```
1674 Возвращает IsWorldGeometry()
```

<a id="sym-1347165"></a>

## UPrimitiveComponent::GetPhysicsOwnerSocketTransform

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1677 · function

```
FTransform UPrimitiveComponent::GetPhysicsOwnerSocketTransform(FName InSocketName) const
```

Возвращает результат GetSocketTransform с аргументами InSocketName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1677–1680

```
1679 Возвращает GetSocketTransform(InSocketName)
```

<a id="sym-1347166"></a>

## UPrimitiveComponent::DoesSocketExistOnPhysicsOwner

Source/Runtime/Engine/Private/PrimitiveComponentPhysics.cpp, строка 1682 · function

```
bool UPrimitiveComponent::DoesSocketExistOnPhysicsOwner(FName InSocketName) const
```

Возвращает результат DoesSocketExist с аргументами InSocketName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1682–1685

```
1684 Возвращает DoesSocketExist(InSocketName)
```

<a id="sym-1347167"></a>

## DrawPlane10x10

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 23 · function

```
void DrawPlane10x10(class FPrimitiveDrawInterface * PDI,const FMatrix & ObjectToWorld,float Radii,FVector2D UVMin,FVector2D UVMax,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup)
```

AST · строки 23–65

```
26 Объявляет — const uint32 TileCount = 10;
28 Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
32 Объявляет — float Step = 2.0f / TileCount;
34 Цикл — for(int32 y = 0; y < TileCount; ++y)
37   Объявляет — float y0 = y * Step - 1.0f;
38   Объявляет — float y1 = (y + 1) * Step - 1.0f;
40   Объявляет — float V0 = FMath::Lerp(UVMin.Y, UVMax.Y, y0 * 0.5f + 0.5f);
41   Объявляет — float V1 = FMath::Lerp(UVMin.Y, UVMax.Y, y1 * 0.5f + 0.5f);
43   Цикл — for(int32 x = 0; x < TileCount; ++x)
46     Объявляет — float x0 = x * Step - 1.0f;
47     Объявляет — float x1 = (x + 1) * Step - 1.0f;
49     Объявляет — float U0 = FMath::Lerp(UVMin.X, UVMax.X, x0 * 0.5f + 0.5f);
50     Объявляет — float U1 = FMath::Lerp(UVMin.X, UVMax.X, x1 * 0.5f + 0.5f);
53     Вызывает MeshBuilder.AddVertex(FVector3f(x0, y0, 0), FVector2f(U0, V0), FVector3f(1, 0, 0), FVector3f(0, 1, 0), FVector3f(0, 0, 1), FColor::White)
54     Вызывает MeshBuilder.AddVertex(FVector3f(x0, y1, 0), FVector2f(U0, V1), FVector3f(1, 0, 0), FVector3f(0, 1, 0), FVector3f(0, 0, 1), FColor::White)
55     Вызывает MeshBuilder.AddVertex(FVector3f(x1, y1, 0), FVector2f(U1, V1), FVector3f(1, 0, 0), FVector3f(0, 1, 0), FVector3f(0, 0, 1), FColor::White)
56     Вызывает MeshBuilder.AddVertex(FVector3f(x1, y0, 0), FVector2f(U1, V0), FVector3f(1, 0, 0), FVector3f(0, 1, 0), FVector3f(0, 0, 1), FColor::White)
58     Объявляет — int Index = (x + y * TileCount) * 4;
59     Вызывает MeshBuilder.AddTriangle(Index + 0, Index + 1, Index + 2)
60     Вызывает MeshBuilder.AddTriangle(Index + 0, Index + 2, Index + 3)
64 Вызывает MeshBuilder.Draw(PDI, FScaleMatrix(Radii) * ObjectToWorld, MaterialRenderProxy, DepthPriorityGroup, 0.f)
```

<a id="sym-1347168"></a>

## DrawTriangle

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 67 · function

```
void DrawTriangle(class FPrimitiveDrawInterface * PDI,const FVector & A,const FVector & B,const FVector & C,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup)
```

AST · строки 67–93

```
69 Объявляет — FVector2f UVs[4] = { FVector2f(0,0), FVector2f(0,1), FVector2f(1,1), FVector2f(1,0), };
77 Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
79 Объявляет — FVector3f Normal = FVector3f(0, 0, 1);
80 Объявляет — FVector3f Tangent = FVector3f(1, 0, 0);
82 Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex((FVector3f)A, Tangent, Normal, UVs[0],FColor::White))
84 Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex((FVector3f)B, Tangent, Normal, UVs[1], FColor::White))
85 Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex((FVector3f)C, Tangent, Normal, UVs[2], FColor::White))
87 Вызывает MeshBuilder.AddTriangle(0, 1, 2)
88 Вызывает MeshBuilder.Draw(PDI, FMatrix::Identity, MaterialRenderProxy, DepthPriorityGroup, false, false)
90 Вызывает PDI->DrawLine(A, B, FColor::Yellow, DepthPriorityGroup, 1.f)
91 Вызывает PDI->DrawLine(A, C, FColor::Yellow, DepthPriorityGroup, 1.f)
92 Вызывает PDI->DrawLine(B, C, FColor::Yellow, DepthPriorityGroup, 1.f)
```

<a id="sym-1347169"></a>

## GetBoxMesh

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 95 · function

```
void GetBoxMesh(const FMatrix & BoxToWorld,const FVector & Radii,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup,int32 ViewIndex,FMeshElementCollector & Collector,HHitProxy * HitProxy)
```

AST · строки 95–146

```
98 Объявляет — FVector3f Positions[4] = { FVector3f(-1, -1, +1), FVector3f(-1, +1, +1), FVector3f(+1, +1, +1), FVector3f(+1, -1, +1) };
105 Объявляет — FVector2f UVs[4] = { FVector2f(0, 0), FVector2f(0, 1), FVector2f(1, 1), FVector2f(1, 0), };
114 Объявляет — FRotator3f FaceRotations[6];
115 Записывает в FaceRotations[0] значение FRotator3f(0, 0, 0)
116 Записывает в FaceRotations[1] значение FRotator3f(90.f, 0, 0)
117 Записывает в FaceRotations[2] значение FRotator3f(-90.f, 0, 0)
118 Записывает в FaceRotations[3] значение FRotator3f(0, 0, 90.f)
119 Записывает в FaceRotations[4] значение FRotator3f(0, 0, -90.f)
120 Записывает в FaceRotations[5] значение FRotator3f(180.f, 0, 0)
122 Объявляет — FDynamicMeshBuilder MeshBuilder(Collector.GetFeatureLevel());
124 Цикл — for (int32 f = 0; f < 6; f++)
126   Объявляет — FMatrix44f FaceTransform = FRotationMatrix44f(FaceRotations[f]) * FScaleMatrix44f(FVector3f(Radii));
128   Объявляет — int32 VertexIndices[4];
129   Цикл — for (int32 VertexIndex = 0; VertexIndex < 4; VertexIndex++)
131     Записывает в VertexIndices[VertexIndex] значение MeshBuilder.AddVertex( FaceTransform.TransformPosition( Positions[VertexIndex] ), UVs[VertexIndex], FaceTransform.TransformVector(FVector3f(1, 0, 0)), FaceTransform.TransformVector(FVector3f(0, 1, 0)), FaceTransform.TransformVector(FVector3f(0, 0, 1)), FColor::White )
141   Вызывает MeshBuilder.AddTriangle(VertexIndices[0], VertexIndices[1], VertexIndices[2])
142   Вызывает MeshBuilder.AddTriangle(VertexIndices[0], VertexIndices[2], VertexIndices[3])
145 Вызывает MeshBuilder.GetMesh(BoxToWorld, MaterialRenderProxy, DepthPriorityGroup, false, false, true, ViewIndex, Collector, HitProxy)
```

<a id="sym-1347170"></a>

## DrawBox

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 148 · function

```
void DrawBox(FPrimitiveDrawInterface * PDI,const FMatrix & BoxToWorld,const FVector & Radii,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup)
```

AST · строки 148–198

```
151 Объявляет — FVector3f Positions[4] = { FVector3f(-1, -1, +1), FVector3f(-1, +1, +1), FVector3f(+1, +1, +1), FVector3f(+1, -1, +1) };
158 Объявляет — FVector2f UVs[4] = { FVector2f(0, 0), FVector2f(0, 1), FVector2f(1, 1), FVector2f(1, 0), };
167 Объявляет — FRotator3f FaceRotations[6];
168 Записывает в FaceRotations[0] значение FRotator3f(0, 0, 0)
169 Записывает в FaceRotations[1] значение FRotator3f(90.f, 0, 0)
170 Записывает в FaceRotations[2] значение FRotator3f(-90.f, 0, 0)
171 Записывает в FaceRotations[3] значение FRotator3f(0, 0, 90.f)
172 Записывает в FaceRotations[4] значение FRotator3f(0, 0, -90.f)
173 Записывает в FaceRotations[5] значение FRotator3f(180.f, 0, 0)
175 Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
177 Цикл — for(int32 f = 0; f < 6; f++)
179   Объявляет — FMatrix44f FaceTransform = FRotationMatrix44f(FaceRotations[f]) * FScaleMatrix44f(FVector3f(Radii));
181   Объявляет — int32 VertexIndices[4];
182   Цикл — for (int32 VertexIndex = 0; VertexIndex < 4; VertexIndex++)
184     Записывает в VertexIndices[VertexIndex] значение MeshBuilder.AddVertex( FaceTransform.TransformPosition( Positions[VertexIndex] ), UVs[VertexIndex], FaceTransform.TransformVector(FVector3f(1, 0, 0)), FaceTransform.TransformVector(FVector3f(0, 1, 0)), FaceTransform.TransformVector(FVector3f(0, 0, 1)), FColor::White)
193   Вызывает MeshBuilder.AddTriangle(VertexIndices[0], VertexIndices[1], VertexIndices[2])
194   Вызывает MeshBuilder.AddTriangle(VertexIndices[0], VertexIndices[2], VertexIndices[3])
197 Вызывает MeshBuilder.Draw(PDI, BoxToWorld, MaterialRenderProxy, DepthPriorityGroup, 0.f)
```

<a id="sym-1347171"></a>

## GetOrientedHalfSphereMesh

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 200 · function

```
void GetOrientedHalfSphereMesh(const FVector & Center,const FRotator & Orientation,const FVector & Radii,int32 NumSides,int32 NumRings,float StartAngle,float EndAngle,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,bool bDisableBackfaceCulling,int32 ViewIndex,FMeshElementCollector & Collector,bool bUseSelectionOutline,HHitProxy * HitProxy)
```

AST · строки 200–282

```
204 Объявляет — FDynamicMeshBuilder MeshBuilder(Collector.GetFeatureLevel());
207 Объявляет — int32 NumVerts = (NumSides + 1) * (NumRings + 1);
208 Объявляет — FDynamicMeshVertex* Verts = (FDynamicMeshVertex*)FMemory::Malloc(NumVerts * sizeof(FDynamicMeshVertex));
211 Объявляет — FDynamicMeshVertex* ArcVerts = (FDynamicMeshVertex*)FMemory::Malloc((NumRings + 1) * sizeof(FDynamicMeshVertex));
213 Цикл — for (int32 i = 0; i<NumRings + 1; i++)
215   Объявляет — FDynamicMeshVertex* ArcVert = &ArcVerts[i];
217   Объявляет — float angle = StartAngle + ((float)i / NumRings) * (EndAngle-StartAngle);
220   Записывает в ArcVert->Position.X значение 0.0f
221   Записывает в ArcVert->Position.Y значение FMath::Sin(angle)
222   Записывает в ArcVert->Position.Z значение FMath::Cos(angle)
224   Вызывает ArcVert->SetTangents( FVector3f(1, 0, 0), FVector3f(0.0f, -ArcVert->Position.Z, ArcVert->Position.Y), ArcVert->Position )
230   Записывает в ArcVert->TextureCoordinate[0].X значение 0.0f
231   Записывает в ArcVert->TextureCoordinate[0].Y значение ((float)i / NumRings)
235 Цикл — for (int32 s = 0; s<NumSides + 1; s++)
237   Объявляет — FRotator3f ArcRotator(0, 360.f * (float)s / NumSides, 0);
238   Объявляет — FRotationMatrix44f ArcRot(ArcRotator);
239   Объявляет — float XTexCoord = ((float)s / NumSides);
241   Цикл — for (int32 v = 0; v<NumRings + 1; v++)
243     Объявляет — int32 VIx = (NumRings + 1)*s + v;
245     Записывает в Verts[VIx].Position значение ArcRot.TransformPosition(ArcVerts[v].Position)
247     Вызывает Verts[VIx].SetTangents( ArcRot.TransformVector(ArcVerts[v].TangentX.ToFVector3f()), ArcRot.TransformVector(ArcVerts[v].GetTangentY()), ArcRot.TransformVector(ArcVerts[v].TangentZ.ToFVector3f()) )
253     Записывает в Verts[VIx].TextureCoordinate[0].X значение XTexCoord
254     Записывает в Verts[VIx].TextureCoordinate[0].Y значение ArcVerts[v].TextureCoordinate[0].Y
259 Цикл — for (int32 VertIdx = 0; VertIdx < NumVerts; VertIdx++)
261   Вызывает MeshBuilder.AddVertex(Verts[VertIdx])
265 Цикл — for (int32 s = 0; s<NumSides; s++)
267   Объявляет — int32 a0start = (s + 0) * (NumRings + 1);
268   Объявляет — int32 a1start = (s + 1) * (NumRings + 1);
270   Цикл — for (int32 r = 0; r<NumRings; r++)
272     Вызывает MeshBuilder.AddTriangle(a0start + r + 0, a1start + r + 0, a0start + r + 1)
273     Вызывает MeshBuilder.AddTriangle(a1start + r + 0, a1start + r + 1, a0start + r + 1)
278 Вызывает FMemory::Free(Verts)
279 Вызывает FMemory::Free(ArcVerts)
281 Вызывает MeshBuilder.GetMesh(FScaleMatrix(Radii) * FRotationMatrix(Orientation) * FTranslationMatrix(Center), MaterialRenderProxy, DepthPriority, bDisableBackfaceCulling, false, bUseSelectionOutline, ViewIndex, Collector, HitProxy)
```

<a id="sym-1347172"></a>

## GetHalfSphereMesh

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 284 · function

```
void GetHalfSphereMesh(const FVector & Center,const FVector & Radii,int32 NumSides,int32 NumRings,float StartAngle,float EndAngle,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,bool bDisableBackfaceCulling,int32 ViewIndex,FMeshElementCollector & Collector,bool bUseSelectionOutline,HHitProxy * HitProxy)
```

Передаёт управление GetOrientedHalfSphereMesh с аргументами Center, FRotator::ZeroRotator, Radii, NumSides, NumRings, StartAngle, EndAngle, MaterialRenderProxy, DepthPriority, bDisableBackfaceCulling, ViewIndex, Collector, bUseSelectionOutline, HitProxy. Сам вызов записан как отдельная инструкция.

AST · строки 284–288

```
287 Вызывает GetOrientedHalfSphereMesh(Center, FRotator::ZeroRotator, Radii, NumSides, NumRings, StartAngle, EndAngle, MaterialRenderProxy, DepthPriority, bDisableBackfaceCulling, ViewIndex, Collector, bUseSelectionOutline, HitProxy)
```

<a id="sym-1347173"></a>

## GetSphereMesh

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 290 · function

```
void GetSphereMesh(const FVector & Center,const FVector & Radii,int32 NumSides,int32 NumRings,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,bool bDisableBackfaceCulling,int32 ViewIndex,FMeshElementCollector & Collector)
```

Передаёт управление GetSphereMesh с аргументами Center, Radii, NumSides, NumRings, MaterialRenderProxy, DepthPriority, bDisableBackfaceCulling, ViewIndex, Collector, true, NULL. Сам вызов записан как отдельная инструкция.

AST · строки 290–294

```
293 Вызывает GetSphereMesh(Center, Radii, NumSides, NumRings, MaterialRenderProxy, DepthPriority, bDisableBackfaceCulling, ViewIndex, Collector, true, NULL)
```

<a id="sym-1347174"></a>

## GetSphereMesh

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 296 · function

```
void GetSphereMesh(const FVector & Center,const FVector & Radii,int32 NumSides,int32 NumRings,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,bool bDisableBackfaceCulling,int32 ViewIndex,FMeshElementCollector & Collector,bool bUseSelectionOutline,HHitProxy * HitProxy)
```

Передаёт управление GetHalfSphereMesh с аргументами Center, Radii, NumSides, NumRings, 0, UE_PI, MaterialRenderProxy, DepthPriority, bDisableBackfaceCulling, ViewIndex, Collector, bUseSelectionOutline, HitProxy. Сам вызов записан как отдельная инструкция.

AST · строки 296–300

```
299 Вызывает GetHalfSphereMesh(Center, Radii, NumSides, NumRings, 0, UE_PI, MaterialRenderProxy, DepthPriority, bDisableBackfaceCulling, ViewIndex, Collector, bUseSelectionOutline, HitProxy)
```

<a id="sym-1347175"></a>

## DrawSphere

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 302 · function

```
void DrawSphere(FPrimitiveDrawInterface * PDI,const FVector & Center,const FRotator & Orientation,const FVector & Radii,int32 NumSides,int32 NumRings,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,bool bDisableBackfaceCulling)
```

AST · строки 302–383

```
305 Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
308 Объявляет — int32 NumVerts = (NumSides+1) * (NumRings+1);
309 Объявляет — FDynamicMeshVertex* Verts = (FDynamicMeshVertex*)FMemory::Malloc( NumVerts * sizeof(FDynamicMeshVertex) );
312 Объявляет — FDynamicMeshVertex* ArcVerts = (FDynamicMeshVertex*)FMemory::Malloc( (NumRings+1) * sizeof(FDynamicMeshVertex) );
314 Цикл — for(int32 i=0; i<NumRings+1; i++)
316   Объявляет — FDynamicMeshVertex* ArcVert = &ArcVerts[i];
318   Объявляет — float angle = ((float)i/NumRings) * UE_PI;
321   Записывает в ArcVert->Position.X значение 0.0f
322   Записывает в ArcVert->Position.Y значение FMath::Sin(angle)
323   Записывает в ArcVert->Position.Z значение FMath::Cos(angle)
325   Вызывает ArcVert->SetTangents( FVector3f(1,0,0), FVector3f(0.0f,-ArcVert->Position.Z,ArcVert->Position.Y), ArcVert->Position )
331   Записывает в ArcVert->TextureCoordinate[0].X значение 0.0f
332   Записывает в ArcVert->TextureCoordinate[0].Y значение ((float)i/NumRings)
336 Цикл — for(int32 s=0; s<NumSides+1; s++)
338   Объявляет — FRotator3f ArcRotator(0, 360.f * (float)s/NumSides, 0);
339   Объявляет — FRotationMatrix44f ArcRot( ArcRotator );
340   Объявляет — float XTexCoord = ((float)s/NumSides);
342   Цикл — for(int32 v=0; v<NumRings+1; v++)
344     Объявляет — int32 VIx = (NumRings+1)*s + v;
346     Записывает в Verts[VIx].Position значение ArcRot.TransformPosition( ArcVerts[v].Position )
348     Вызывает Verts[VIx].SetTangents( ArcRot.TransformVector( ArcVerts[v].TangentX.ToFVector3f()), ArcRot.TransformVector( ArcVerts[v].GetTangentY() ), ArcRot.TransformVector( ArcVerts[v].TangentZ.ToFVector3f()) )
354     Записывает в Verts[VIx].TextureCoordinate[0].X значение XTexCoord
355     Записывает в Verts[VIx].TextureCoordinate[0].Y значение ArcVerts[v].TextureCoordinate[0].Y
360 Цикл — for(int32 VertIdx=0; VertIdx < NumVerts; VertIdx++)
362   Вызывает MeshBuilder.AddVertex(Verts[VertIdx])
366 Цикл — for(int32 s=0; s<NumSides; s++)
368   Объявляет — int32 a0start = (s+0) * (NumRings+1);
369   Объявляет — int32 a1start = (s+1) * (NumRings+1);
371   Цикл — for(int32 r=0; r<NumRings; r++)
373     Вызывает MeshBuilder.AddTriangle(a0start + r + 0, a1start + r + 0, a0start + r + 1)
374     Вызывает MeshBuilder.AddTriangle(a1start + r + 0, a1start + r + 1, a0start + r + 1)
379 Вызывает FMemory::Free(Verts)
380 Вызывает FMemory::Free(ArcVerts)
382 Вызывает MeshBuilder.Draw(PDI, FScaleMatrix( Radii ) * FRotationMatrix(Orientation) * FTranslationMatrix( Center ), MaterialRenderProxy, DepthPriority,bDisableBackfaceCulling)
```

<a id="sym-1347176"></a>

## CalcConeVert

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 385 · function

```
FVector CalcConeVert(float Angle1,float Angle2,float AzimuthAngle)
```

AST · строки 385–421

```
387 Объявляет — float ang1 = FMath::Clamp<float>(Angle1, 0.01f, (float)UE_PI - 0.01f);
388 Объявляет — float ang2 = FMath::Clamp<float>(Angle2, 0.01f, (float)UE_PI - 0.01f);
390 Объявляет — float sinX_2 = FMath::Sin(0.5f * ang1);
391 Объявляет — float sinY_2 = FMath::Sin(0.5f * ang2);
393 Объявляет — float sinSqX_2 = sinX_2 * sinX_2;
394 Объявляет — float sinSqY_2 = sinY_2 * sinY_2;
396 Объявляет — float tanX_2 = FMath::Tan(0.5f * ang1);
397 Объявляет — float tanY_2 = FMath::Tan(0.5f * ang2);
400 Объявляет — float phi = FMath::Atan2(FMath::Sin(AzimuthAngle)*sinY_2, FMath::Cos(AzimuthAngle)*sinX_2);
401 Объявляет — float sinPhi = FMath::Sin(phi);
402 Объявляет — float cosPhi = FMath::Cos(phi);
403 Объявляет — float sinSqPhi = sinPhi*sinPhi;
404 Объявляет — float cosSqPhi = cosPhi*cosPhi;
406 Объявляет — float rSq, r, Sqr, alpha, beta;
408 Записывает в rSq значение sinSqX_2*sinSqY_2 / (sinSqX_2*sinSqPhi + sinSqY_2*cosSqPhi)
409 Записывает в r значение FMath::Sqrt(rSq)
410 Записывает в Sqr значение FMath::Sqrt(1 - rSq)
411 Записывает в alpha значение r*cosPhi
412 Записывает в beta значение r*sinPhi
414 Объявляет — FVector ConeVert;
416 Записывает в ConeVert.X значение (1 - 2 * rSq)
417 Записывает в ConeVert.Y значение 2 * Sqr*alpha
418 Записывает в ConeVert.Z значение 2 * Sqr*beta
420 Возвращает ConeVert
```

<a id="sym-1347177"></a>

## BuildConeVerts

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 423 · function

```
void BuildConeVerts(float Angle1,float Angle2,float Scale,float XOffset,uint32 NumSides,TArray<FDynamicMeshVertex> & OutVerts,TArray<uint32> & OutIndices)
```

AST · строки 423–479

```
425 Объявляет — TArray<FVector> ConeVerts;
426 Вызывает ConeVerts.AddUninitialized(NumSides)
428 Цикл — for (uint32 i = 0; i < NumSides; i++)
430   Объявляет — float Fraction = (float)i / (float)(NumSides);
431   Объявляет — float Azi = 2.f* UE_PI*Fraction;
432   Записывает в ConeVerts[i] значение (CalcConeVert(Angle1, Angle2, Azi) * Scale) + FVector(XOffset,0,0)
435 Цикл — for (uint32 i = 0; i < NumSides; i++)
438   Объявляет — FVector TriTangentZ = ConeVerts[(i + 1) % NumSides] ^ ConeVerts[i];
439   Объявляет — FVector TriTangentY = ConeVerts[i];
440   Объявляет — FVector TriTangentX = TriTangentZ ^ TriTangentY;
443   Объявляет — FDynamicMeshVertex V0, V1, V2;
445   Записывает в V0.Position значение FVector3f(0) + FVector3f(XOffset,0,0)
446   Записывает в V0.TextureCoordinate[0].X значение 0.0f
447   Записывает в V0.TextureCoordinate[0].Y значение (float)i / NumSides
448   Вызывает V0.SetTangents((FVector3f)TriTangentX, (FVector3f)TriTangentY, (FVector3f)FVector(-1, 0, 0))
449   Объявляет — int32 I0 = OutVerts.Add(V0);
451   Записывает в V1.Position значение (FVector3f)ConeVerts[i]
452   Записывает в V1.TextureCoordinate[0].X значение 1.0f
453   Записывает в V1.TextureCoordinate[0].Y значение (float)i / NumSides
454   Объявляет — FVector TriTangentZPrev = ConeVerts[i] ^ ConeVerts[i == 0 ? NumSides - 1 : i - 1];
455   Вызывает V1.SetTangents((FVector3f)TriTangentX, (FVector3f)TriTangentY, (FVector3f)(TriTangentZPrev + TriTangentZ).GetSafeNormal())
456   Объявляет — int32 I1 = OutVerts.Add(V1);
458   Записывает в V2.Position значение (FVector3f)ConeVerts[(i + 1) % NumSides]
459   Записывает в V2.TextureCoordinate[0].X значение 1.0f
460   Записывает в V2.TextureCoordinate[0].Y значение (float)((i + 1) % NumSides) / NumSides
461   Объявляет — FVector TriTangentZNext = ConeVerts[(i + 2) % NumSides] ^ ConeVerts[(i + 1) % NumSides];
462   Вызывает V2.SetTangents((FVector3f)TriTangentX, (FVector3f)TriTangentY, (FVector3f)(TriTangentZNext + TriTangentZ).GetSafeNormal())
463   Объявляет — int32 I2 = OutVerts.Add(V2);
466   Если (Scale >= 0.f)
468     Вызывает OutIndices.Add(I0)
469     Вызывает OutIndices.Add(I1)
470     Вызывает OutIndices.Add(I2)
472   Иначе
474     Вызывает OutIndices.Add(I0)
475     Вызывает OutIndices.Add(I2)
476     Вызывает OutIndices.Add(I1)
```

<a id="sym-1347178"></a>

## DrawCone

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 481 · function

```
void DrawCone(FPrimitiveDrawInterface * PDI,const FMatrix & ConeToWorld,float Angle1,float Angle2,uint32 NumSides,bool bDrawSideLines,const FLinearColor & SideLineColor,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority)
```

AST · строки 481–506

```
483 Объявляет — TArray<FDynamicMeshVertex> MeshVerts;
484 Объявляет — TArray<uint32> MeshIndices;
485 Вызывает BuildConeVerts(Angle1, Angle2, 1.f, 0.f, NumSides, MeshVerts, MeshIndices)
487 Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
488 Вызывает MeshBuilder.AddVertices(MeshVerts)
489 Вызывает MeshBuilder.AddTriangles(MeshIndices)
490 Вызывает MeshBuilder.Draw(PDI, ConeToWorld, MaterialRenderProxy, DepthPriority, 0.f)
492 Если (bDrawSideLines)
494   Объявляет — TArray<FVector> ConeVerts;
495   Вызывает ConeVerts.AddUninitialized(NumSides)
498   Цикл — for(int32 i=0; i<4; i++)
500     Объявляет — float Fraction = (float)i / (float)(4);
501     Объявляет — float Azi = 2.f* UE_PI*Fraction;
502     Объявляет — FVector ConeVert = CalcConeVert(Angle1, Angle2, Azi);
503     Вызывает PDI->DrawLine( ConeToWorld.GetOrigin(), ConeToWorld.TransformPosition(ConeVert), SideLineColor, DepthPriority )
```

<a id="sym-1347179"></a>

## BuildDiscVerts

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 508 · function

```
void BuildDiscVerts(const FVector & Center,const FVector & XAxis,const FVector & YAxis,double Radius,uint32 Sides,TArray<FDynamicMeshVertex> & OutVerts,TArray<uint32> & OutIndices)
```

AST · строки 508–556

```
510 Объявляет — const float AngleDelta = 2.0f * UE_PI / Sides;
511 Объявляет — FVector LastVertex = Center + XAxis * Radius;
512 Объявляет — FVector ZAxis = XAxis ^ YAxis;
514 Объявляет — FVector2D TC = FVector2D(0.0f, 0.0f);
515 Объявляет — float TCStep = 1.0f / Sides;
517 Объявляет — int32 BaseVertIndex = OutVerts.Num();
519 Цикл — for (uint32 SideIndex = 0; SideIndex < Sides; SideIndex++)
521   Объявляет — const FVector Vertex = Center + (XAxis * FMath::Cos(AngleDelta * (SideIndex + 1)) + YAxis * FMath::Sin(AngleDelta * (SideIndex + 1))) * Radius;
522   Объявляет — FVector Normal = Vertex - Center;
523   Вызывает Normal.Normalize()
525   Объявляет — FDynamicMeshVertex MeshVertex;
527   Записывает в MeshVertex.Position значение FVector3f(Vertex)
528   Записывает в MeshVertex.TextureCoordinate[0] значение FVector2f(TC)
530   Вызывает MeshVertex.SetTangents( (FVector3f)-ZAxis, FVector3f((-ZAxis) ^ Normal), (FVector3f)Normal )
536   Вызывает OutVerts.Add(MeshVertex)
538   Записывает в LastVertex значение Vertex
539   Обновляет TC.X операцией += с TCStep
545 Цикл — for (uint32 SideIndex = 1; SideIndex < Sides; SideIndex++)
547   Объявляет — int32 V0 = BaseVertIndex;
548   Объявляет — int32 V1 = BaseVertIndex + SideIndex;
549   Объявляет — int32 V2 = BaseVertIndex + ((SideIndex + 1) % Sides);
552   Вызывает OutIndices.Add(V0)
553   Вызывает OutIndices.Add(V1)
554   Вызывает OutIndices.Add(V2)
```

<a id="sym-1347180"></a>

## GetDiscMesh

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 558 · function

```
void GetDiscMesh(const FVector & Center,const FVector & XAxis,const FVector & YAxis,double Radius,int32 Sides,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,int32 ViewIndex,FMeshElementCollector & Collector,HHitProxy * HitProxy)
```

Передаёт управление GetDiscMesh с аргументами FMatrix::Identity, Center, XAxis, YAxis, Radius, Sides, MaterialRenderProxy, DepthPriority, ViewIndex, Collector, HitProxy. Сам вызов записан как отдельная инструкция.

AST · строки 558–561

```
560 Вызывает GetDiscMesh(FMatrix::Identity, Center, XAxis, YAxis, Radius, Sides, MaterialRenderProxy, DepthPriority, ViewIndex, Collector, HitProxy)
```

<a id="sym-1347181"></a>

## GetDiscMesh

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 563 · function

```
void GetDiscMesh(const FMatrix & ToWorld,const FVector & Center,const FVector & XAxis,const FVector & YAxis,double Radius,int32 Sides,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,int32 ViewIndex,FMeshElementCollector & Collector,HHitProxy * HitProxy)
```

AST · строки 563–574

```
565 Объявляет — TArray<FDynamicMeshVertex> MeshVerts;
566 Объявляет — TArray<uint32> MeshIndices;
567 Вызывает BuildDiscVerts(Center, XAxis, YAxis, Radius, Sides, MeshVerts, MeshIndices)
569 Объявляет — FDynamicMeshBuilder MeshBuilder(Collector.GetFeatureLevel());
570 Вызывает MeshBuilder.AddVertices(MeshVerts)
571 Вызывает MeshBuilder.AddTriangles(MeshIndices)
573 Вызывает MeshBuilder.GetMesh(ToWorld, MaterialRenderProxy, DepthPriority, false, false, true, ViewIndex, Collector, HitProxy)
```

<a id="sym-1347182"></a>

## BuildCylinderVerts

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 576 · function

```
void BuildCylinderVerts(const FVector & Base,const FVector & XAxis,const FVector & YAxis,const FVector & ZAxis,double Radius,double HalfHeight,uint32 Sides,TArray<FDynamicMeshVertex> & OutVerts,TArray<uint32> & OutIndices)
```

Передаёт управление BuildTaperedCylinderVerts с аргументами Base, XAxis, YAxis, ZAxis, Radius, Radius, HalfHeight, Sides, OutVerts, OutIndices. Сам вызов записан как отдельная инструкция.

AST · строки 576–580

```
579 Вызывает BuildTaperedCylinderVerts(Base, XAxis, YAxis, ZAxis, Radius, Radius, HalfHeight, Sides, OutVerts, OutIndices)
```

<a id="sym-1347183"></a>

## BuildTaperedCylinderVerts

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 582 · function

```
void BuildTaperedCylinderVerts(const FVector & Base,const FVector & XAxis,const FVector & YAxis,const FVector & ZAxis,double BaseRadius,double TopRadius,double HalfHeight,uint32 Sides,TArray<FDynamicMeshVertex> & OutVerts,TArray<uint32> & OutIndices)
```

AST · строки 582–682

```
584 Объявляет — const float AngleDelta = 2.0f * UE_PI / Sides;
585 Объявляет — FVector LastVertex = Base + XAxis * BaseRadius;
587 Объявляет — FVector2D TC = FVector2D(0.0f, 0.0f);
588 Объявляет — float TCStep = 1.0f / Sides;
590 Объявляет — FVector TopOffset = HalfHeight * ZAxis;
592 Объявляет — int32 BaseVertIndex = OutVerts.Num();
595 Цикл — for (uint32 SideIndex = 0; SideIndex < Sides; SideIndex++)
597   Объявляет — const FVector Vertex = Base + (XAxis * FMath::Cos(AngleDelta * (SideIndex + 1)) + YAxis * FMath::Sin(AngleDelta * (SideIndex + 1))) * BaseRadius;
598   Объявляет — FVector Normal = Vertex - Base;
599   Вызывает Normal.Normalize()
601   Объявляет — FDynamicMeshVertex MeshVertex;
603   Записывает в MeshVertex.Position значение FVector3f(Vertex - TopOffset)
604   Записывает в MeshVertex.TextureCoordinate[0] значение FVector2f(TC)
606   Вызывает MeshVertex.SetTangents( (FVector3f)-ZAxis, FVector3f((-ZAxis) ^ Normal), (FVector3f)Normal )
612   Вызывает OutVerts.Add(MeshVertex)
614   Записывает в LastVertex значение Vertex
615   Обновляет TC.X операцией += с TCStep
618 Записывает в LastVertex значение Base + XAxis * BaseRadius
619 Записывает в TC значение FVector2D(0.0f, 1.0f)
622 Цикл — for (uint32 SideIndex = 0; SideIndex < Sides; SideIndex++)
624   Объявляет — const FVector Vertex = Base + (XAxis * FMath::Cos(AngleDelta * (SideIndex + 1)) + YAxis * FMath::Sin(AngleDelta * (SideIndex + 1))) * TopRadius;
625   Объявляет — FVector Normal = Vertex - Base;
626   Вызывает Normal.Normalize()
628   Объявляет — FDynamicMeshVertex MeshVertex;
630   Записывает в MeshVertex.Position значение FVector3f(Vertex + TopOffset)
631   Записывает в MeshVertex.TextureCoordinate[0] значение FVector2f(TC)
633   Вызывает MeshVertex.SetTangents( (FVector3f)-ZAxis, FVector3f((-ZAxis) ^ Normal), (FVector3f)Normal )
639   Вызывает OutVerts.Add(MeshVertex)
641   Записывает в LastVertex значение Vertex
642   Обновляет TC.X операцией += с TCStep
648 Цикл — for (uint32 SideIndex = 1; SideIndex < Sides; SideIndex++)
650   Объявляет — int32 V0 = BaseVertIndex;
651   Объявляет — int32 V1 = BaseVertIndex + SideIndex;
652   Объявляет — int32 V2 = BaseVertIndex + ((SideIndex + 1) % Sides);
655   Вызывает OutIndices.Add(V0)
656   Вызывает OutIndices.Add(V1)
657   Вызывает OutIndices.Add(V2)
660   Вызывает OutIndices.Add(Sides + V2)
661   Вызывает OutIndices.Add(Sides + V1)
662   Вызывает OutIndices.Add(Sides + V0)
667 Цикл — for (uint32 SideIndex = 0; SideIndex < Sides; SideIndex++)
669   Объявляет — int32 V0 = BaseVertIndex + SideIndex;
670   Объявляет — int32 V1 = BaseVertIndex + ((SideIndex + 1) % Sides);
671   Объявляет — int32 V2 = V0 + Sides;
672   Объявляет — int32 V3 = V1 + Sides;
674   Вызывает OutIndices.Add(V0)
675   Вызывает OutIndices.Add(V2)
676   Вызывает OutIndices.Add(V1)
678   Вызывает OutIndices.Add(V2)
679   Вызывает OutIndices.Add(V3)
680   Вызывает OutIndices.Add(V1)
```

<a id="sym-1347184"></a>

## GetCylinderMesh

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 684 · function

```
void GetCylinderMesh(const FVector & Start,const FVector & End,double Radius,int32 Sides,const FMaterialRenderProxy * MaterialInstance,uint8 DepthPriority,int32 ViewIndex,FMeshElementCollector & Collector,HHitProxy * HitProxy)
```

AST · строки 684–698

```
686 Объявляет — FVector Dir = End - Start;
687 Объявляет — double Length = Dir.Size();
689 Если (Length > UE_SMALL_NUMBER)
691   Объявляет — FVector Z = Dir.GetUnsafeNormal();
692   Объявляет — FVector X, Y;
693   Вызывает Z.GetUnsafeNormal().FindBestAxisVectors(X, Y)
695   Вызывает GetCylinderMesh(FMatrix::Identity, Z * Length*0.5 + Start, X, Y, Z, Radius, Length * 0.5f, Sides, MaterialInstance, DepthPriority, ViewIndex, Collector, HitProxy)
```

<a id="sym-1347185"></a>

## GetCylinderMesh

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 700 · function

```
void GetCylinderMesh(const FVector & Base,const FVector & XAxis,const FVector & YAxis,const FVector & ZAxis,double Radius,double HalfHeight,int32 Sides,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,int32 ViewIndex,FMeshElementCollector & Collector,HHitProxy * HitProxy)
```

Передаёт управление GetCylinderMesh с аргументами  FMatrix::Identity, Base, XAxis, YAxis, ZAxis, Radius, HalfHeight, Sides, MaterialRenderProxy, DepthPriority, ViewIndex, Collector, HitProxy . Сам вызов записан как отдельная инструкция.

AST · строки 700–704

```
703 Вызывает GetCylinderMesh( FMatrix::Identity, Base, XAxis, YAxis, ZAxis, Radius, HalfHeight, Sides, MaterialRenderProxy, DepthPriority, ViewIndex, Collector, HitProxy )
```

<a id="sym-1347186"></a>

## GetCylinderMesh

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 706 · function

```
void GetCylinderMesh(const FMatrix & CylToWorld,const FVector & Base,const FVector & XAxis,const FVector & YAxis,const FVector & ZAxis,double Radius,double HalfHeight,uint32 Sides,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,int32 ViewIndex,FMeshElementCollector & Collector,HHitProxy * HitProxy)
```

AST · строки 706–718

```
708 Объявляет — TArray<FDynamicMeshVertex> MeshVerts;
709 Объявляет — TArray<uint32> MeshIndices;
710 Вызывает BuildCylinderVerts(Base, XAxis, YAxis, ZAxis, Radius, HalfHeight, Sides, MeshVerts, MeshIndices)
713 Объявляет — FDynamicMeshBuilder MeshBuilder(Collector.GetFeatureLevel());
714 Вызывает MeshBuilder.AddVertices(MeshVerts)
715 Вызывает MeshBuilder.AddTriangles(MeshIndices)
717 Вызывает MeshBuilder.GetMesh(CylToWorld, MaterialRenderProxy, DepthPriority, false, false, true, ViewIndex, Collector, HitProxy)
```

<a id="sym-1347187"></a>

## GetConeMesh

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 720 · function

```
void GetConeMesh(const FMatrix & LocalToWorld,float AngleWidth,float AngleHeight,uint32 NumSides,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,int32 ViewIndex,FMeshElementCollector & Collector,HHitProxy * HitProxy)
```

AST · строки 720–729

```
722 Объявляет — TArray<FDynamicMeshVertex> MeshVerts;
723 Объявляет — TArray<uint32> MeshIndices;
724 Вызывает BuildConeVerts(AngleWidth * UE_PI / 180, AngleHeight * UE_PI / 180, 1.f, 0.f, NumSides, MeshVerts, MeshIndices)
725 Объявляет — FDynamicMeshBuilder MeshBuilder(Collector.GetFeatureLevel());
726 Вызывает MeshBuilder.AddVertices(MeshVerts)
727 Вызывает MeshBuilder.AddTriangles(MeshIndices)
728 Вызывает MeshBuilder.GetMesh(LocalToWorld, MaterialRenderProxy, DepthPriority, false, false, true, ViewIndex, Collector, HitProxy)
```

<a id="sym-1347188"></a>

## GetCapsuleMesh

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 731 · function

```
void GetCapsuleMesh(const FVector & Origin,const FVector & XAxis,const FVector & YAxis,const FVector & ZAxis,const FLinearColor & Color,double Radius,double HalfHeight,int32 NumSides,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,bool bDisableBackfaceCulling,int32 ViewIndex,FMeshElementCollector & Collector,HHitProxy * HitProxy)
```

AST · строки 731–742

```
733 Объявляет — const double HalfAxis = FMath::Max<double>(HalfHeight - Radius, 1.f);
734 Объявляет — const FVector BottomEnd = Origin + Radius * ZAxis;
735 Объявляет — const FVector TopEnd = BottomEnd + (2 * HalfAxis) * ZAxis;
736 Объявляет — const double CylinderHalfHeight = (TopEnd - BottomEnd).Size() * 0.5;
737 Объявляет — const FVector CylinderLocation = BottomEnd + CylinderHalfHeight * ZAxis;
739 Вызывает GetOrientedHalfSphereMesh(TopEnd, FRotationMatrix::MakeFromXY(XAxis, YAxis).Rotator(), FVector(Radius), NumSides, NumSides, 0, UE_PI / 2, MaterialRenderProxy, DepthPriority, bDisableBackfaceCulling, ViewIndex, Collector, false, HitProxy)
740 Вызывает GetCylinderMesh(CylinderLocation, XAxis, YAxis, ZAxis, Radius, CylinderHalfHeight, NumSides, MaterialRenderProxy, DepthPriority, ViewIndex, Collector, HitProxy)
741 Вызывает GetOrientedHalfSphereMesh(BottomEnd, FRotationMatrix::MakeFromXY(XAxis, YAxis).Rotator(), FVector(Radius), NumSides, NumSides, UE_PI / 2, UE_PI, MaterialRenderProxy, DepthPriority, bDisableBackfaceCulling, ViewIndex, Collector, false, HitProxy)
```

<a id="sym-1347189"></a>

## DrawCylinder

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 744 · function

```
void DrawCylinder(FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & XAxis,const FVector & YAxis,const FVector & ZAxis,double Radius,double HalfHeight,uint32 Sides,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority)
```

Передаёт управление DrawCylinder с аргументами  PDI, FMatrix::Identity, Base, XAxis, YAxis, ZAxis, Radius, HalfHeight, Sides, MaterialRenderProxy, DepthPriority . Сам вызов записан как отдельная инструкция.

AST · строки 744–748

```
747 Вызывает DrawCylinder( PDI, FMatrix::Identity, Base, XAxis, YAxis, ZAxis, Radius, HalfHeight, Sides, MaterialRenderProxy, DepthPriority )
```

<a id="sym-1347190"></a>

## DrawCylinder

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 750 · function

```
void DrawCylinder(FPrimitiveDrawInterface * PDI,const FMatrix & CylToWorld,const FVector & Base,const FVector & XAxis,const FVector & YAxis,const FVector & ZAxis,double Radius,double HalfHeight,uint32 Sides,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority)
```

AST · строки 750–762

```
752 Объявляет — TArray<FDynamicMeshVertex> MeshVerts;
753 Объявляет — TArray<uint32> MeshIndices;
754 Вызывает BuildCylinderVerts(Base, XAxis, YAxis, ZAxis, Radius, HalfHeight, Sides, MeshVerts, MeshIndices)
757 Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
758 Вызывает MeshBuilder.AddVertices(MeshVerts)
759 Вызывает MeshBuilder.AddTriangles(MeshIndices)
761 Вызывает MeshBuilder.Draw(PDI, CylToWorld, MaterialRenderProxy, DepthPriority,0.f)
```

<a id="sym-1347191"></a>

## DrawCylinder

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 764 · function

```
void DrawCylinder(class FPrimitiveDrawInterface * PDI,const FVector & Start,const FVector & End,double Radius,int32 Sides,const FMaterialRenderProxy * MaterialInstance,uint8 DepthPriority)
```

AST · строки 764–777

```
766 Объявляет — FVector Dir = End - Start;
767 Объявляет — double Length = Dir.Size();
769 Если (Length > UE_SMALL_NUMBER)
771   Объявляет — FVector Z = Dir.GetUnsafeNormal();
772   Объявляет — FVector X, Y;
773   Вызывает Z.GetUnsafeNormal().FindBestAxisVectors(X, Y)
775   Вызывает DrawCylinder(PDI, FMatrix::Identity, Z * Length*0.5 + Start, X, Y, Z, Radius, Length * 0.5f, Sides, MaterialInstance, DepthPriority)
```

<a id="sym-1347192"></a>

## DrawTorus

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 779 · function

```
void DrawTorus(FPrimitiveDrawInterface * PDI,const FMatrix & Transform,const FVector & XAxis,const FVector & YAxis,double OuterRadius,double InnerRadius,int32 OuterSegments,int32 InnerSegments,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,bool bPartial,float Angle,bool bEndCaps)
```

Передаёт управление DrawTorus с аргументами PDI, Transform, XAxis, YAxis, FColor::White, OuterRadius, InnerRadius, OuterSegments, InnerSegments, MaterialRenderProxy, DepthPriority, bPartial, Angle, bEndCaps. Сам вызов записан как отдельная инструкция.

AST · строки 779–782

```
781 Вызывает DrawTorus(PDI, Transform, XAxis, YAxis, FColor::White, OuterRadius, InnerRadius, OuterSegments, InnerSegments, MaterialRenderProxy, DepthPriority, bPartial, Angle, bEndCaps)
```

<a id="sym-1347193"></a>

## DrawTorus

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 784 · function

```
void DrawTorus(FPrimitiveDrawInterface * PDI,const FMatrix & Transform,const FVector & XAxis,const FVector & YAxis,FColor Color,double OuterRadius,double InnerRadius,int32 OuterSegments,int32 InnerSegments,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,bool bPartial,float Angle,bool bEndCaps)
```

AST · строки 784–893

```
788 Если (OuterSegments < 3)
790   Записывает в OuterSegments значение 3
793 Если (InnerSegments < 3)
795   Записывает в InnerSegments значение 3
798 Объявляет — const float AngleDelta = (bPartial ? Angle : 2.0f * UE_PI) / OuterSegments;
799 Объявляет — FVector LastVertex = XAxis * OuterRadius;
801 Объявляет — int32 OuterSlices = bPartial ? (bEndCaps ? OuterSegments + 3 : OuterSegments + 1) : OuterSegments;
802 Объявляет — const float InnerAngleDelta = 2.0f * UE_PI / InnerSegments;
804 Объявляет — FVector ZAxis = XAxis ^ YAxis;
805 Вызывает ZAxis.Normalize()
807 Объявляет — FVector2f TC = FVector2f(0.0f, 0.0f);
808 Объявляет — float TCStepX = 1.0f / InnerSegments;
809 Объявляет — float TCStepY = 1.0f / OuterSegments;
811 Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
813 Цикл — for (int32 OuterIndex = 0; OuterIndex < OuterSlices; OuterIndex++)
815   Объявляет — float OuterAngle = AngleDelta * OuterIndex;
817   Объявляет — FVector UnitDir = (XAxis * FMath::Cos(OuterAngle) + YAxis * FMath::Sin(OuterAngle));
818   Объявляет — FVector InnerCenter = UnitDir * OuterRadius;
820   Записывает в TC.X значение 0.0f
821   Записывает в TC.Y значение TCStepY * OuterIndex
823   Объявляет — bool bIsEndCapVertex = (bPartial && bEndCaps && (OuterIndex == 0 || OuterIndex == OuterSlices - 1));
825   Цикл — for (int32 InnerIndex = 0; InnerIndex < InnerSegments; InnerIndex++)
827     Объявляет — float InnerAngle = InnerAngleDelta * (InnerIndex + 1);
829     Объявляет — FVector Vertex = InnerCenter;
830     Объявляет — FVector Dir = UnitDir * FMath::Cos(InnerAngle) + ZAxis * FMath::Sin(InnerAngle);
832     Если (!bIsEndCapVertex)
834       Обновляет Vertex операцией += с Dir * InnerRadius
837     Объявляет — FDynamicMeshVertex MeshVertex;
838     Записывает в MeshVertex.Color значение Color
839     Записывает в MeshVertex.Position значение FVector3f(Vertex)
840     Записывает в MeshVertex.TextureCoordinate[0] значение TC
841     Обновляет MeshVertex.TextureCoordinate[0].X операцией += с TCStepX * InnerIndex
845     Обновляет Dir операцией *= с -1.0
847     Объявляет — FVector TangentX = UnitDir * FMath::Sin(InnerAngle) + ZAxis * FMath::Cos(InnerAngle);
848     Объявляет — FVector TangentY = Dir ^ TangentX;
849     Объявляет — FVector TangentZ = Dir;
850     Вызывает MeshVertex.SetTangents((FVector3f)TangentX, (FVector3f)TangentY, (FVector3f)TangentZ)
852     Вызывает MeshBuilder.AddVertex(MeshVertex)
857 Объявляет — int32 NumVertices = OuterSlices * InnerSegments;
858 Объявляет — int32 LoopSegments = bPartial ? OuterSlices - 1 : OuterSlices;
860 Цикл — for (int32 OuterIndex = 0; OuterIndex < LoopSegments; OuterIndex++)
862   Объявляет — int32 BaseVertexIndex = OuterIndex * InnerSegments;
864   Объявляет — bool bIsEndCap = (bPartial && bEndCaps && (OuterIndex == 0 || OuterIndex == OuterSlices - 1));
866   Цикл — for (int32 InnerIndex = 0; InnerIndex < InnerSegments; InnerIndex++)
868     Объявляет — int32 V0 = BaseVertexIndex + InnerIndex;
869     Объявляет — int32 V1 = BaseVertexIndex + ((InnerIndex + 1) % InnerSegments);
870     Объявляет — int32 V2 = (V0 + InnerSegments) % NumVertices;
871     Объявляет — int32 V3 = (V1 + InnerSegments) % NumVertices;
873     Если (bIsEndCap)
875       Если (OuterIndex == 0)
877         Вызывает MeshBuilder.AddTriangle(V0, V2, V3)
879       Иначе
881         Вызывает MeshBuilder.AddTriangle(V0, V1, V2)
884     Иначе
886       Вызывает MeshBuilder.AddTriangle(V0, V2, V1)
887       Вызывает MeshBuilder.AddTriangle(V2, V3, V1)
892 Вызывает MeshBuilder.Draw(PDI, Transform, MaterialRenderProxy, DepthPriority, 0.f)
```

<a id="sym-1347194"></a>

## DrawDisc

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 896 · function

```
void DrawDisc(class FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & XAxis,const FVector & YAxis,FColor Color,double Radius,int32 NumSides,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority)
```

AST · строки 896–943

```
898 Вызывает check (NumSides >= 3)
900 Объявляет — const float AngleDelta = 2.0f * UE_PI / NumSides;
902 Объявляет — FVector2D TC = FVector2D(0.0f, 0.0f);
903 Объявляет — float TCStep = 1.0f / NumSides;
905 Объявляет — FVector ZAxis = (XAxis) ^ YAxis;
907 Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
910 Цикл — for(int32 SideIndex = 0;SideIndex < NumSides;SideIndex++)
912   Объявляет — const FVector Vertex = Base + (XAxis * FMath::Cos(AngleDelta * (SideIndex)) + YAxis * FMath::Sin(AngleDelta * (SideIndex))) * Radius;
913   Объявляет — FVector Normal = Vertex - Base;
914   Вызывает Normal.Normalize()
916   Объявляет — FDynamicMeshVertex MeshVertex;
917   Записывает в MeshVertex.Position значение (FVector3f)Vertex
918   Записывает в MeshVertex.Color значение Color
919   Записывает в MeshVertex.TextureCoordinate[0] значение FVector2f(TC)
920   Обновляет MeshVertex.TextureCoordinate[0].X операцией += с TCStep * SideIndex
922   Вызывает MeshVertex.SetTangents( (FVector3f)-ZAxis, FVector3f((-ZAxis) ^ Normal), (FVector3f)Normal )
928   Вызывает MeshBuilder.AddVertex(MeshVertex)
932 Цикл — for(int32 SideIndex = 0; SideIndex < NumSides-1; SideIndex++)
934   Объявляет — int32 V0 = 0;
935   Объявляет — int32 V1 = SideIndex;
936   Объявляет — int32 V2 = (SideIndex + 1);
938   Вызывает MeshBuilder.AddTriangle(V0, V1, V2)
939   Вызывает MeshBuilder.AddTriangle(V0, V2, V1)
942 Вызывает MeshBuilder.Draw(PDI, FMatrix::Identity, MaterialRenderProxy, DepthPriority,0.f)
```

<a id="sym-1347195"></a>

## DrawFlatArrow

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 945 · function

```
void DrawFlatArrow(class FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & XAxis,const FVector & YAxis,FColor Color,float Length,int32 Width,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority,float Thickness)
```

AST · строки 945–1008

```
947 Объявляет — float DistanceFromBaseToHead = Length/3.0f;
948 Объявляет — float DistanceFromBaseToTip = DistanceFromBaseToHead*2.0f;
949 Объявляет — float WidthOfBase = Width;
950 Объявляет — float WidthOfHead = 2*Width;
952 Объявляет — FVector ArrowPoints[7];
954 Записывает в ArrowPoints[0] значение Base - YAxis*(WidthOfBase*.5f)
955 Записывает в ArrowPoints[1] значение Base + YAxis*(WidthOfBase*.5f)
957 Записывает в ArrowPoints[2] значение ArrowPoints[0] + XAxis*DistanceFromBaseToHead
958 Записывает в ArrowPoints[3] значение ArrowPoints[1] + XAxis*DistanceFromBaseToHead
960 Записывает в ArrowPoints[4] значение ArrowPoints[2] - YAxis*(WidthOfBase*.5f)
961 Записывает в ArrowPoints[5] значение ArrowPoints[3] + YAxis*(WidthOfBase*.5f)
963 Записывает в ArrowPoints[6] значение Base + XAxis*Length
967 Объявляет — const bool bThickLines = Thickness != 0.0f;
968 Объявляет — const bool bDepthBiased = false;
969 Вызывает PDI->AddReserveLines(DepthPriority, 7, bDepthBiased, bThickLines)
971 Вызывает PDI->DrawLine(ArrowPoints[0], ArrowPoints[1], Color, DepthPriority, Thickness)
973 Вызывает PDI->DrawLine(ArrowPoints[0], ArrowPoints[2], Color, DepthPriority, Thickness)
974 Вызывает PDI->DrawLine(ArrowPoints[1], ArrowPoints[3], Color, DepthPriority, Thickness)
976 Вызывает PDI->DrawLine(ArrowPoints[2], ArrowPoints[4], Color, DepthPriority, Thickness)
977 Вызывает PDI->DrawLine(ArrowPoints[3], ArrowPoints[5], Color, DepthPriority, Thickness)
979 Вызывает PDI->DrawLine(ArrowPoints[4], ArrowPoints[6], Color, DepthPriority, Thickness)
980 Вызывает PDI->DrawLine(ArrowPoints[5], ArrowPoints[6], Color, DepthPriority, Thickness)
984 Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
987 Цикл — for(int32 i = 0; i< 7; ++i)
989   Объявляет — FDynamicMeshVertex MeshVertex;
990   Записывает в MeshVertex.Position значение (FVector3f)ArrowPoints[i]
991   Записывает в MeshVertex.Color значение Color
992   Записывает в MeshVertex.TextureCoordinate[0] значение FVector2f(0.0f, 0.0f)
992   Операция — ;
993   Вызывает MeshVertex.SetTangents(FVector3f(XAxis^YAxis), (FVector3f)YAxis, (FVector3f)XAxis)
994   Вызывает MeshBuilder.AddVertex(MeshVertex)
999 Вызывает MeshBuilder.AddTriangle(0, 2, 1)
1000 Вызывает MeshBuilder.AddTriangle(0, 1, 2)
1001 Вызывает MeshBuilder.AddTriangle(1, 2, 3)
1002 Вызывает MeshBuilder.AddTriangle(1, 3, 2)
1003 Вызывает MeshBuilder.AddTriangle(4, 5, 6)
1004 Вызывает MeshBuilder.AddTriangle(4, 6, 5)
1007 Вызывает MeshBuilder.Draw(PDI, FMatrix::Identity, MaterialRenderProxy, DepthPriority, 0.f)
```

<a id="sym-1347196"></a>

## DrawWireBox

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1012 · function

```
void DrawWireBox(FPrimitiveDrawInterface * PDI,const FBox & Box,const FLinearColor & Color,uint8 DepthPriority,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 1012–1037

```
1014 Объявляет — FVector B[2],P,Q;
1015 Объявляет — int32 i,j;
1017 Записывает в B[0] значение Box.Min
1018 Записывает в B[1] значение Box.Max
1020 Цикл — for( i=0; i<2; i++ )
1020   Цикл — for( j=0; j<2; j++ )
1022     Записывает в P.X значение B[i].X
1022     Записывает в Q.X значение B[i].X
1023     Записывает в P.Y значение B[j].Y
1023     Записывает в Q.Y значение B[j].Y
1024     Записывает в P.Z значение B[0].Z
1024     Записывает в Q.Z значение B[1].Z
1025     Вызывает PDI->DrawLine(P, Q, Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
1027     Записывает в P.Y значение B[i].Y
1027     Записывает в Q.Y значение B[i].Y
1028     Записывает в P.Z значение B[j].Z
1028     Записывает в Q.Z значение B[j].Z
1029     Записывает в P.X значение B[0].X
1029     Записывает в Q.X значение B[1].X
1030     Вызывает PDI->DrawLine(P, Q, Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
1032     Записывает в P.Z значение B[i].Z
1032     Записывает в Q.Z значение B[i].Z
1033     Записывает в P.X значение B[j].X
1033     Записывает в Q.X значение B[j].X
1034     Записывает в P.Y значение B[0].Y
1034     Записывает в Q.Y значение B[1].Y
1035     Вызывает PDI->DrawLine(P, Q, Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
```

<a id="sym-1347197"></a>

## DrawWireBox

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1040 · function

```
void DrawWireBox(FPrimitiveDrawInterface * PDI,const FMatrix & Matrix,const FBox & Box,const FLinearColor & Color,uint8 DepthPriority,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 1040–1071

```
1042 Объявляет — FVector B[ 2 ];
1043 Записывает в B[ 0 ] значение Box.Min
1044 Записывает в B[ 1 ] значение Box.Max
1046 Цикл — for( int i = 0; i < 2; i++ )
1048   Цикл — for( int j = 0; j < 2; j++ )
1050     Объявляет — FVector P, Q;
1052     Записывает в P.X значение B[ i ].X
1052     Записывает в Q.X значение B[ i ].X
1053     Записывает в P.Y значение B[ j ].Y
1053     Записывает в Q.Y значение B[ j ].Y
1054     Записывает в P.Z значение B[ 0 ].Z
1054     Записывает в Q.Z значение B[ 1 ].Z
1055     Записывает в P значение Matrix.TransformPosition( P )
1055     Записывает в Q значение Matrix.TransformPosition( Q )
1056     Вызывает PDI->DrawLine(P, Q, Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
1058     Записывает в P.Y значение B[ i ].Y
1058     Записывает в Q.Y значение B[ i ].Y
1059     Записывает в P.Z значение B[ j ].Z
1059     Записывает в Q.Z значение B[ j ].Z
1060     Записывает в P.X значение B[ 0 ].X
1060     Записывает в Q.X значение B[ 1 ].X
1061     Записывает в P значение Matrix.TransformPosition( P )
1061     Записывает в Q значение Matrix.TransformPosition( Q )
1062     Вызывает PDI->DrawLine(P, Q, Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
1064     Записывает в P.Z значение B[ i ].Z
1064     Записывает в Q.Z значение B[ i ].Z
1065     Записывает в P.X значение B[ j ].X
1065     Записывает в Q.X значение B[ j ].X
1066     Записывает в P.Y значение B[ 0 ].Y
1066     Записывает в Q.Y значение B[ 1 ].Y
1067     Записывает в P значение Matrix.TransformPosition( P )
1067     Записывает в Q значение Matrix.TransformPosition( Q )
1068     Вызывает PDI->DrawLine(P, Q, Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
```

<a id="sym-1347198"></a>

## DrawCircle

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1074 · function

```
void DrawCircle(FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & X,const FVector & Y,const FLinearColor & Color,double Radius,int32 NumSides,uint8 DepthPriority,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 1074–1085

```
1076 Объявляет — const float AngleDelta = 2.0f * UE_PI / NumSides;
1077 Объявляет — FVector LastVertex = Base + X * Radius;
1079 Цикл — for(int32 SideIndex = 0; SideIndex < NumSides; SideIndex++)
1081   Объявляет — const FVector Vertex = Base + (X * FMath::Cos(AngleDelta * (SideIndex + 1)) + Y * FMath::Sin(AngleDelta * (SideIndex + 1))) * Radius;
1082   Вызывает PDI->DrawTranslucentLine(LastVertex, Vertex, Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
1083   Записывает в LastVertex значение Vertex
```

<a id="sym-1347199"></a>

## DrawArc

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1087 · function

```
void DrawArc(FPrimitiveDrawInterface * PDI,const FVector Base,const FVector X,const FVector Y,const float MinAngle,const float MaxAngle,const double Radius,const int32 Sections,const FLinearColor & Color,uint8 DepthPriority)
```

AST · строки 1087–1102

```
1089 Объявляет — float AngleStep = (MaxAngle - MinAngle)/((float)(Sections));
1090 Объявляет — float CurrentAngle = MinAngle;
1092 Объявляет — FVector LastVertex = Base + Radius * ( FMath::Cos(CurrentAngle * (UE_PI/180.0f)) * X + FMath::Sin(CurrentAngle * (UE_PI/180.0f)) * Y );
1093 Обновляет CurrentAngle операцией += с AngleStep
1095 Цикл — for(int32 i=0; i<Sections; i++)
1097   Объявляет — FVector ThisVertex = Base + Radius * ( FMath::Cos(CurrentAngle * (UE_PI/180.0f)) * X + FMath::Sin(CurrentAngle * (UE_PI/180.0f)) * Y );
1098   Вызывает PDI->DrawTranslucentLine( LastVertex, ThisVertex, Color, DepthPriority )
1099   Записывает в LastVertex значение ThisVertex
1100   Обновляет CurrentAngle операцией += с AngleStep
```

<a id="sym-1347200"></a>

## DrawRectangleMesh

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1103 · function

```
void DrawRectangleMesh(FPrimitiveDrawInterface * PDI,const FVector & Center,const FVector & XAxis,const FVector & YAxis,FColor Color,float Width,float Height,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority)
```

AST · строки 1103–1148

```
1106 Объявляет — FVector XOffset = XAxis * Width * 0.5f;
1107 Объявляет — FVector YOffset = YAxis * Height * 0.5f;
1110 Объявляет — FVector Positions[4] = { Center - XOffset - YOffset, Center + XOffset - YOffset, Center + XOffset + YOffset, Center - XOffset + YOffset };
1118 Объявляет — FVector2f UVs[4] = { FVector2f(0.0f,0.0f), FVector2f(0.0f,1.0f), FVector2f(1.0f,1.0f), FVector2f(1.0f,0.0f), };
1126 Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
1128 Объявляет — int32 VertexIndices[4];
1129 Цикл — for (int32 VertexIndex = 0; VertexIndex < 4; VertexIndex++)
1131   Записывает в VertexIndices[VertexIndex] значение MeshBuilder.AddVertex( (FVector3f)Positions[VertexIndex], UVs[VertexIndex], FVector3f(1.0f, 0.0f, 0.0f), FVector3f(0.0f, 1.0f, 0.0f), FVector3f(0.0f, 0.0f, 1.0f), Color )
1141 Вызывает MeshBuilder.AddTriangle(VertexIndices[0], VertexIndices[1], VertexIndices[2])
1142 Вызывает MeshBuilder.AddTriangle(VertexIndices[0], VertexIndices[2], VertexIndices[3])
1144 Вызывает MeshBuilder.AddTriangle(VertexIndices[0], VertexIndices[2], VertexIndices[1])
1145 Вызывает MeshBuilder.AddTriangle(VertexIndices[0], VertexIndices[3], VertexIndices[2])
1147 Вызывает MeshBuilder.Draw(PDI, FMatrix::Identity, MaterialRenderProxy, DepthPriority, 0.f)
```

<a id="sym-1347201"></a>

## DrawRectangle

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1150 · function

```
void DrawRectangle(class FPrimitiveDrawInterface * PDI,const FVector & Center,const FVector & XAxis,const FVector & YAxis,FColor Color,float Width,float Height,uint8 DepthPriority,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 1150–1176

```
1152 Объявляет — FVector XOffset = XAxis * Width * 0.5f;
1153 Объявляет — FVector YOffset = YAxis * Height * 0.5f;
1156 Объявляет — FVector Positions[4] = { Center - XOffset - YOffset, Center + XOffset - YOffset, Center + XOffset + YOffset, Center - XOffset + YOffset };
1164 Объявляет — FVector2D UVs[4] = { FVector2D(0.0f,0.0f), FVector2D(0.0f,1.0f), FVector2D(1.0f,1.0f), FVector2D(1.0f,0.0f), };
1172 Вызывает PDI->DrawLine(Positions[0], Positions[1], Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
1173 Вызывает PDI->DrawLine(Positions[1], Positions[2], Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
1174 Вызывает PDI->DrawLine(Positions[2], Positions[3], Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
1175 Вызывает PDI->DrawLine(Positions[3], Positions[0], Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
```

<a id="sym-1347202"></a>

## DrawWireSphere

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1178 · function

```
void DrawWireSphere(class FPrimitiveDrawInterface * PDI,const FVector & Base,const FLinearColor & Color,double Radius,int32 NumSides,uint8 DepthPriority,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 1178–1183

```
1180 Вызывает DrawCircle(PDI, Base, FVector(1, 0, 0), FVector(0, 1, 0), Color, Radius, NumSides, DepthPriority, Thickness, DepthBias, bScreenSpace)
1181 Вызывает DrawCircle(PDI, Base, FVector(1, 0, 0), FVector(0, 0, 1), Color, Radius, NumSides, DepthPriority, Thickness, DepthBias, bScreenSpace)
1182 Вызывает DrawCircle(PDI, Base, FVector(0, 1, 0), FVector(0, 0, 1), Color, Radius, NumSides, DepthPriority, Thickness, DepthBias, bScreenSpace)
```

<a id="sym-1347203"></a>

## DrawWireSphereAutoSides

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1185 · function

```
void DrawWireSphereAutoSides(class FPrimitiveDrawInterface * PDI,const FVector & Base,const FLinearColor & Color,double Radius,uint8 DepthPriority,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 1185–1190

```
1188 Объявляет — int32 NumSides = FMath::Clamp<int32>(Radius/4.f, 16, 64);
1189 Вызывает DrawWireSphere(PDI, Base, Color, Radius, NumSides, DepthPriority, Thickness, DepthBias, bScreenSpace)
```

<a id="sym-1347204"></a>

## DrawWireSphere

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1192 · function

```
void DrawWireSphere(class FPrimitiveDrawInterface * PDI,const FTransform & Transform,const FLinearColor & Color,double Radius,int32 NumSides,uint8 DepthPriority,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 1192–1197

```
1194 Вызывает DrawCircle(PDI, Transform.GetLocation(), Transform.GetScaledAxis(EAxis::X), Transform.GetScaledAxis(EAxis::Y), Color, Radius, NumSides, DepthPriority, Thickness, DepthBias, bScreenSpace)
1195 Вызывает DrawCircle(PDI, Transform.GetLocation(), Transform.GetScaledAxis(EAxis::X), Transform.GetScaledAxis(EAxis::Z), Color, Radius, NumSides, DepthPriority, Thickness, DepthBias, bScreenSpace)
1196 Вызывает DrawCircle(PDI, Transform.GetLocation(), Transform.GetScaledAxis(EAxis::Y), Transform.GetScaledAxis(EAxis::Z), Color, Radius, NumSides, DepthPriority, Thickness, DepthBias, bScreenSpace)
```

<a id="sym-1347205"></a>

## DrawWireSphereAutoSides

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1199 · function

```
void DrawWireSphereAutoSides(class FPrimitiveDrawInterface * PDI,const FTransform & Transform,const FLinearColor & Color,double Radius,uint8 DepthPriority,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 1199–1204

```
1202 Объявляет — int32 NumSides = FMath::Clamp<int32>(Radius/4.f, 16, 64);
1203 Вызывает DrawWireSphere(PDI, Transform, Color, Radius, NumSides, DepthPriority, Thickness, DepthBias, bScreenSpace)
```

<a id="sym-1347206"></a>

## DrawWireCylinder

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1206 · function

```
void DrawWireCylinder(FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & X,const FVector & Y,const FVector & Z,const FLinearColor & Color,double Radius,double HalfHeight,int32 NumSides,uint8 DepthPriority,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 1206–1221

```
1208 Объявляет — const float AngleDelta = 2.0f * UE_PI / NumSides;
1209 Объявляет — FVector LastVertex = Base + X * Radius;
1211 Цикл — for(int32 SideIndex = 0;SideIndex < NumSides;SideIndex++)
1213   Объявляет — const FVector Vertex = Base + (X * FMath::Cos(AngleDelta * (SideIndex + 1)) + Y * FMath::Sin(AngleDelta * (SideIndex + 1))) * Radius;
1215   Вызывает PDI->DrawLine(LastVertex - Z * HalfHeight, Vertex - Z * HalfHeight, Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
1216   Вызывает PDI->DrawLine(LastVertex + Z * HalfHeight, Vertex + Z * HalfHeight, Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
1217   Вызывает PDI->DrawLine(LastVertex - Z * HalfHeight, LastVertex + Z * HalfHeight, Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
1219   Записывает в LastVertex значение Vertex
```

<a id="sym-1347207"></a>

## DrawHalfCircle

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1223 · function

```
void DrawHalfCircle(FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & X,const FVector & Y,const FLinearColor & Color,double Radius,int32 NumSides,uint8 DepthPriority,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 1223–1234

```
1225 Объявляет — const float AngleDelta = (float)UE_PI / ((float)NumSides);
1226 Объявляет — FVector LastVertex = Base + X * Radius;
1228 Цикл — for(int32 SideIndex = 0; SideIndex < NumSides; SideIndex++)
1230   Объявляет — const FVector Vertex = Base + (X * FMath::Cos(AngleDelta * (SideIndex + 1)) + Y * FMath::Sin(AngleDelta * (SideIndex + 1))) * Radius;
1231   Вызывает PDI->DrawTranslucentLine(LastVertex, Vertex, Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
1232   Записывает в LastVertex значение Vertex
```

<a id="sym-1347208"></a>

## DrawWireCapsule

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1236 · function

```
void DrawWireCapsule(FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & X,const FVector & Y,const FVector & Z,const FLinearColor & Color,double Radius,double HalfHeight,int32 NumSides,uint8 DepthPriority,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 1236–1284

```
1238 Объявляет — const FVector Origin = Base;
1239 Объявляет — const FVector XAxis = X.GetSafeNormal();
1240 Объявляет — const FVector YAxis = Y.GetSafeNormal();
1241 Объявляет — const FVector ZAxis = Z.GetSafeNormal();
1244 Объявляет — const double XScale = X.Size();
1245 Объявляет — const double YScale = Y.Size();
1246 Объявляет — const double ZScale = Z.Size();
1247 Объявляет — double CapsuleRadius = Radius * FMath::Max(XScale,YScale);
1248 Обновляет HalfHeight операцией *= с ZScale
1249 Записывает в CapsuleRadius значение FMath::Clamp(CapsuleRadius, 0.f, HalfHeight)
1250 Обновляет HalfHeight операцией -= с CapsuleRadius
1251 Записывает в HalfHeight значение FMath::Max( 0.0f, HalfHeight )
1254 Объявляет — const FVector TopEnd = Origin + (HalfHeight * ZAxis);
1255 Объявляет — const FVector BottomEnd = Origin - (HalfHeight * ZAxis);
1257 Вызывает DrawCircle(PDI, TopEnd, XAxis, YAxis, Color, CapsuleRadius, NumSides, DepthPriority, Thickness, DepthBias, bScreenSpace)
1258 Вызывает DrawCircle(PDI, BottomEnd, XAxis, YAxis, Color, CapsuleRadius, NumSides, DepthPriority, Thickness, DepthBias, bScreenSpace)
1261 Вызывает DrawHalfCircle(PDI, TopEnd, YAxis, ZAxis, Color, CapsuleRadius, NumSides / 2, DepthPriority, Thickness, DepthBias, bScreenSpace)
1262 Вызывает DrawHalfCircle(PDI, TopEnd, XAxis, ZAxis, Color, CapsuleRadius, NumSides / 2, DepthPriority, Thickness, DepthBias, bScreenSpace)
1264 Объявляет — const FVector NegZAxis = -ZAxis;
1266 Вызывает DrawHalfCircle(PDI, BottomEnd, YAxis, NegZAxis, Color, CapsuleRadius, NumSides / 2, DepthPriority, Thickness, DepthBias, bScreenSpace)
1267 Вызывает DrawHalfCircle(PDI, BottomEnd, XAxis, NegZAxis, Color, CapsuleRadius, NumSides / 2, DepthPriority, Thickness, DepthBias, bScreenSpace)
1270 Объявляет — const int32 NumCylinderLines = 4;
1273 Объявляет — const float AngleDelta = 2.0f * UE_PI / NumCylinderLines;
1274 Объявляет — FVector LastVertex = Base + XAxis * CapsuleRadius;
1276 Цикл — for( int32 SideIndex = 0; SideIndex < NumCylinderLines; SideIndex++ )
1278   Объявляет — const FVector Vertex = Base + (XAxis * FMath::Cos(AngleDelta * (SideIndex + 1)) + YAxis * FMath::Sin(AngleDelta * (SideIndex + 1))) * CapsuleRadius;
1280   Вызывает PDI->DrawTranslucentLine(LastVertex - ZAxis * HalfHeight, LastVertex + ZAxis * HalfHeight, Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
1282   Записывает в LastVertex значение Vertex
```

<a id="sym-1347209"></a>

## DrawWireCone

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1286 · function

```
void DrawWireCone(FPrimitiveDrawInterface * PDI,TArray<FVector> & Verts,const FTransform & Transform,double ConeLength,double ConeAngle,int32 ConeSides,const FLinearColor & Color,uint8 DepthPriority,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 1286–1326

```
1288 Объявляет — static const float TwoPI = 2.0f * UE_PI;
1289 Объявляет — static const float ToRads = UE_PI / 180.0f;
1290 Объявляет — static const float MaxAngle = 89.0f * ToRads + 0.001f;
1291 Объявляет — const float ClampedConeAngle = FMath::Clamp(ConeAngle * ToRads, 0.001f, MaxAngle);
1292 Объявляет — const float SinClampedConeAngle = FMath::Sin( ClampedConeAngle );
1293 Объявляет — const float CosClampedConeAngle = FMath::Cos( ClampedConeAngle );
1294 Объявляет — const FVector ConeDirection(1,0,0);
1295 Объявляет — const FVector ConeUpVector(0,1,0);
1296 Объявляет — const FVector ConeLeftVector(0,0,1);
1298 Вызывает Verts.AddUninitialized( ConeSides )
1300 Цикл — for ( int32 i = 0 ; i < Verts.Num() ; ++i )
1302   Объявляет — const float Theta = static_cast<float>( (TwoPI * i) / Verts.Num() );
1303   Записывает в Verts[i] значение (ConeDirection * (ConeLength * CosClampedConeAngle)) + ((SinClampedConeAngle * ConeLength * FMath::Cos( Theta )) * ConeUpVector) + ((SinClampedConeAngle * ConeLength * FMath::Sin( Theta )) * ConeLeftVector)
1309 Цикл — for ( int32 i = 0 ; i < Verts.Num() ; ++i )
1311   Записывает в Verts[i] значение Transform.TransformPosition( Verts[i] )
1315 Цикл — for ( int32 i = 0 ; i < Verts.Num(); ++i )
1317   Вызывает PDI->DrawTranslucentLine(Transform.GetLocation(), Verts[i], Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
1321 Цикл — for ( int32 i = 0 ; i < Verts.Num()-1 ; ++i )
1323   Вызывает PDI->DrawTranslucentLine(Verts[i], Verts[i + 1], Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
1325 Вызывает PDI->DrawTranslucentLine(Verts[Verts.Num() - 1], Verts[0], Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
```

<a id="sym-1347210"></a>

## DrawWireCone

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1328 · function

```
void DrawWireCone(FPrimitiveDrawInterface * PDI,TArray<FVector> & Verts,const FMatrix & Transform,double ConeLength,double ConeAngle,int32 ConeSides,const FLinearColor & Color,uint8 DepthPriority,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 1328–1331

```
1330 Вызывает DrawWireCone(PDI, Verts, FTransform(Transform), ConeLength, ConeAngle, ConeSides, Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
```

<a id="sym-1347211"></a>

## DrawWireSphereCappedCone

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1333 · function

```
void DrawWireSphereCappedCone(FPrimitiveDrawInterface * PDI,const FTransform & Transform,double ConeLength,double ConeAngle,int32 ConeSides,int32 ArcFrequency,int32 CapSegments,const FLinearColor & Color,uint8 DepthPriority)
```

AST · строки 1333–1353

```
1336 Если ((ConeSides & 0x1) != 0)
1338   Операция — ++ConeSides
1341 Объявляет — TArray<FVector> Verts;
1342 Вызывает DrawWireCone(PDI, Verts, Transform, ConeLength, ConeAngle, ConeSides, Color, DepthPriority, 0)
1345 Объявляет — int32 ArcCount = (int32)(Verts.Num() / 2);
1346 Цикл — for ( int32 i = 0; i < ArcCount; i += ArcFrequency )
1348   Объявляет — const FVector X = Transform.GetUnitAxis( EAxis::X );
1349   Объявляет — FVector Y = Verts[i] - Verts[ArcCount + i];
1349   Вызывает Y.Normalize()
1351   Вызывает DrawArc(PDI, Transform.GetTranslation(), X, Y, -ConeAngle, ConeAngle, ConeLength, CapSegments, Color, DepthPriority)
```

<a id="sym-1347212"></a>

## DrawWireChoppedCone

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1356 · function

```
void DrawWireChoppedCone(FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & X,const FVector & Y,const FVector & Z,const FLinearColor & Color,double Radius,double TopRadius,double HalfHeight,int32 NumSides,uint8 DepthPriority)
```

AST · строки 1356–1374

```
1358 Объявляет — const float AngleDelta = 2.0f * UE_PI / NumSides;
1359 Объявляет — FVector LastVertex = Base + X * Radius;
1360 Объявляет — FVector LastTopVertex = Base + X * TopRadius;
1362 Цикл — for(int32 SideIndex = 0;SideIndex < NumSides;SideIndex++)
1364   Объявляет — const FVector Vertex = Base + (X * FMath::Cos(AngleDelta * (SideIndex + 1)) + Y * FMath::Sin(AngleDelta * (SideIndex + 1))) * Radius;
1365   Объявляет — const FVector TopVertex = Base + (X * FMath::Cos(AngleDelta * (SideIndex + 1)) + Y * FMath::Sin(AngleDelta * (SideIndex + 1))) * TopRadius;
1367   Вызывает PDI->DrawLine(LastVertex - Z * HalfHeight,Vertex - Z * HalfHeight,Color,DepthPriority)
1368   Вызывает PDI->DrawLine(LastTopVertex + Z * HalfHeight,TopVertex + Z * HalfHeight,Color,DepthPriority)
1369   Вызывает PDI->DrawLine(LastVertex - Z * HalfHeight,LastTopVertex + Z * HalfHeight,Color,DepthPriority)
1371   Записывает в LastVertex значение Vertex
1372   Записывает в LastTopVertex значение TopVertex
```

<a id="sym-1347213"></a>

## DrawOrientedWireBox

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1376 · function

```
void DrawOrientedWireBox(FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & X,const FVector & Y,const FVector & Z,FVector Extent,const FLinearColor & Color,uint8 DepthPriority,float Thickness,float DepthBias,bool bScreenSpace)
```

AST · строки 1376–1410

```
1378 Объявляет — FVector B[2],P,Q;
1380 Объявляет — FMatrix M(X, Y, Z, Base);
1381 Записывает в B[0] значение -Extent
1382 Записывает в B[1] значение Extent
1384 Цикл — for (int32 i = 0; i < 2; i++)
1386   Цикл — for (int32 j = 0; j < 2; j++)
1388     Записывает в P.X значение B[i].X
1388     Записывает в Q.X значение B[i].X
1389     Записывает в P.Y значение B[j].Y
1389     Записывает в Q.Y значение B[j].Y
1390     Записывает в P.Z значение B[0].Z
1390     Записывает в Q.Z значение B[1].Z
1391     Записывает в P значение M.TransformPosition(P)
1392     Записывает в Q значение M.TransformPosition(Q)
1393     Вызывает PDI->DrawTranslucentLine(P, Q, Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
1395     Записывает в P.Y значение B[i].Y
1395     Записывает в Q.Y значение B[i].Y
1396     Записывает в P.Z значение B[j].Z
1396     Записывает в Q.Z значение B[j].Z
1397     Записывает в P.X значение B[0].X
1397     Записывает в Q.X значение B[1].X
1398     Записывает в P значение M.TransformPosition(P)
1399     Записывает в Q значение M.TransformPosition(Q)
1400     Вызывает PDI->DrawTranslucentLine(P, Q, Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
1402     Записывает в P.Z значение B[i].Z
1402     Записывает в Q.Z значение B[i].Z
1403     Записывает в P.X значение B[j].X
1403     Записывает в Q.X значение B[j].X
1404     Записывает в P.Y значение B[0].Y
1404     Записывает в Q.Y значение B[1].Y
1405     Записывает в P значение M.TransformPosition(P)
1406     Записывает в Q значение M.TransformPosition(Q)
1407     Вызывает PDI->DrawTranslucentLine(P, Q, Color, DepthPriority, Thickness, DepthBias, bScreenSpace)
```

<a id="sym-1347214"></a>

## DrawCoordinateSystem

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1413 · function

```
void DrawCoordinateSystem(FPrimitiveDrawInterface * PDI,FVector const & AxisLoc,FRotator const & AxisRot,float Scale,uint8 DepthPriority,float Thickness)
```

AST · строки 1413–1423

```
1415 Объявляет — FRotationMatrix R(AxisRot);
1416 Объявляет — FVector const X = R.GetScaledAxis( EAxis::X );
1417 Объявляет — FVector const Y = R.GetScaledAxis( EAxis::Y );
1418 Объявляет — FVector const Z = R.GetScaledAxis( EAxis::Z );
1420 Вызывает PDI->DrawLine(AxisLoc, AxisLoc + X*Scale, FLinearColor::Red, DepthPriority, Thickness )
1421 Вызывает PDI->DrawLine(AxisLoc, AxisLoc + Y*Scale, FLinearColor::Green, DepthPriority, Thickness )
1422 Вызывает PDI->DrawLine(AxisLoc, AxisLoc + Z*Scale, FLinearColor::Blue, DepthPriority, Thickness )
```

<a id="sym-1347215"></a>

## DrawCoordinateSystem

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1426 · function

```
void DrawCoordinateSystem(FPrimitiveDrawInterface * PDI,FVector const & AxisLoc,FRotator const & AxisRot,float Scale,const FLinearColor & InColor,uint8 DepthPriority,float Thickness)
```

AST · строки 1426–1436

```
1428 Объявляет — FRotationMatrix R(AxisRot);
1429 Объявляет — FVector const X = R.GetScaledAxis(EAxis::X);
1430 Объявляет — FVector const Y = R.GetScaledAxis(EAxis::Y);
1431 Объявляет — FVector const Z = R.GetScaledAxis(EAxis::Z);
1433 Вызывает PDI->DrawLine(AxisLoc, AxisLoc + X * Scale, InColor, DepthPriority, Thickness)
1434 Вызывает PDI->DrawLine(AxisLoc, AxisLoc + Y * Scale, InColor, DepthPriority, Thickness)
1435 Вызывает PDI->DrawLine(AxisLoc, AxisLoc + Z * Scale, InColor, DepthPriority, Thickness)
```

<a id="sym-1347216"></a>

## DrawDirectionalArrow

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1439 · function

```
void DrawDirectionalArrow(FPrimitiveDrawInterface * PDI,const FMatrix & ArrowToWorld,const FLinearColor & InColor,float Length,float ArrowSize,uint8 DepthPriority,float Thickness)
```

AST · строки 1439–1446

```
1441 Вызывает PDI->DrawLine(ArrowToWorld.TransformPosition(FVector(Length,0,0)),ArrowToWorld.TransformPosition(FVector::ZeroVector),InColor,DepthPriority,Thickness)
1442 Вызывает PDI->DrawLine(ArrowToWorld.TransformPosition(FVector(Length,0,0)),ArrowToWorld.TransformPosition(FVector(Length-ArrowSize,+ArrowSize,+ArrowSize)),InColor,DepthPriority,Thickness)
1443 Вызывает PDI->DrawLine(ArrowToWorld.TransformPosition(FVector(Length,0,0)),ArrowToWorld.TransformPosition(FVector(Length-ArrowSize,+ArrowSize,-ArrowSize)),InColor,DepthPriority,Thickness)
1444 Вызывает PDI->DrawLine(ArrowToWorld.TransformPosition(FVector(Length,0,0)),ArrowToWorld.TransformPosition(FVector(Length-ArrowSize,-ArrowSize,+ArrowSize)),InColor,DepthPriority,Thickness)
1445 Вызывает PDI->DrawLine(ArrowToWorld.TransformPosition(FVector(Length,0,0)),ArrowToWorld.TransformPosition(FVector(Length-ArrowSize,-ArrowSize,-ArrowSize)),InColor,DepthPriority,Thickness)
```

<a id="sym-1347217"></a>

## DrawConnectedArrow

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1448 · function

```
void DrawConnectedArrow(class FPrimitiveDrawInterface * PDI,const FMatrix & ArrowToWorld,const FLinearColor & Color,float ArrowHeight,float ArrowWidth,uint8 DepthPriority,float Thickness,int32 NumSpokes)
```

AST · строки 1448–1462

```
1450 Объявляет — float RotPerSpoke = (2.0f * UE_PI) / (float)NumSpokes;
1451 Объявляет — FQuat Rotator(FVector(1.0f, 0.0f, 0.0f), RotPerSpoke);
1453 Объявляет — FVector Origin = ArrowToWorld.GetOrigin();
1454 Объявляет — FVector SpokePoint = FVector(-ArrowHeight, ArrowWidth, 0);
1455 Цикл — for(int32 CurrSpoke = 0 ; CurrSpoke < NumSpokes ; ++CurrSpoke)
1457   Вызывает PDI->DrawLine(Origin, ArrowToWorld.TransformPosition(SpokePoint), Color, DepthPriority, Thickness)
1458   Объявляет — FVector PrevPoint = SpokePoint;
1459   Записывает в SpokePoint значение Rotator.RotateVector(SpokePoint)
1460   Вызывает PDI->DrawLine(ArrowToWorld.TransformPosition(PrevPoint), ArrowToWorld.TransformPosition(SpokePoint), Color, DepthPriority, Thickness)
```

<a id="sym-1347218"></a>

## DrawWireStar

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1464 · function

```
void DrawWireStar(FPrimitiveDrawInterface * PDI,const FVector & Position,float Size,const FLinearColor & Color,uint8 DepthPriority)
```

AST · строки 1464–1469

```
1466 Вызывает PDI->DrawLine(Position + Size * FVector(1,0,0), Position - Size * FVector(1,0,0), Color, DepthPriority)
1467 Вызывает PDI->DrawLine(Position + Size * FVector(0,1,0), Position - Size * FVector(0,1,0), Color, DepthPriority)
1468 Вызывает PDI->DrawLine(Position + Size * FVector(0,0,1), Position - Size * FVector(0,0,1), Color, DepthPriority)
```

<a id="sym-1347219"></a>

## DrawDashedLine

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1471 · function

```
void DrawDashedLine(FPrimitiveDrawInterface * PDI,const FVector & Start,const FVector & End,const FLinearColor & Color,double DashSize,uint8 DepthPriority,float DepthBias)
```

AST · строки 1471–1501

```
1473 Объявляет — FVector LineDir = End - Start;
1474 Объявляет — double LineLeft = (End - Start).Size();
1475 Если (LineLeft)
1477   Обновляет LineDir операцией /= с LineLeft
1480 Объявляет — const int32 nLines = FMath::CeilToInt32(LineLeft / (DashSize*2));
1481 Вызывает PDI->AddReserveLines(DepthPriority, nLines, DepthBias != 0)
1483 Объявляет — const FVector Dash = (DashSize * LineDir);
1485 Объявляет — FVector DrawStart = Start;
1486 Цикл с условием — while (LineLeft > DashSize)
1488   Объявляет — const FVector DrawEnd = DrawStart + Dash;
1490   Вызывает PDI->DrawLine(DrawStart, DrawEnd, Color, DepthPriority, 0.0f, DepthBias)
1492   Обновляет LineLeft операцией -= с 2*DashSize
1493   Записывает в DrawStart значение DrawEnd + Dash
1495 Если (LineLeft > 0.0f)
1497   Объявляет — const FVector DrawEnd = End;
1499   Вызывает PDI->DrawLine(DrawStart, DrawEnd, Color, DepthPriority, 0.0f, DepthBias)
```

<a id="sym-1347220"></a>

## DrawWireDiamond

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1503 · function

```
void DrawWireDiamond(FPrimitiveDrawInterface * PDI,const FMatrix & DiamondMatrix,float Size,const FLinearColor & InColor,uint8 DepthPriority,float Thickness)
```

AST · строки 1503–1530

```
1505 Объявляет — const FVector TopPoint = DiamondMatrix.TransformPosition( FVector(0,0,1) * Size );
1506 Объявляет — const FVector BottomPoint = DiamondMatrix.TransformPosition( FVector(0,0,-1) * Size );
1508 Объявляет — const float OneOverRootTwo = FMath::Sqrt(0.5f);
1510 Объявляет — FVector SquarePoints[4];
1511 Записывает в SquarePoints[0] значение DiamondMatrix.TransformPosition( FVector(1,1,0) * Size * OneOverRootTwo )
1512 Записывает в SquarePoints[1] значение DiamondMatrix.TransformPosition( FVector(1,-1,0) * Size * OneOverRootTwo )
1513 Записывает в SquarePoints[2] значение DiamondMatrix.TransformPosition( FVector(-1,-1,0) * Size * OneOverRootTwo )
1514 Записывает в SquarePoints[3] значение DiamondMatrix.TransformPosition( FVector(-1,1,0) * Size * OneOverRootTwo )
1516 Вызывает PDI->DrawLine(TopPoint, SquarePoints[0], InColor, DepthPriority, Thickness)
1517 Вызывает PDI->DrawLine(TopPoint, SquarePoints[1], InColor, DepthPriority, Thickness)
1518 Вызывает PDI->DrawLine(TopPoint, SquarePoints[2], InColor, DepthPriority, Thickness)
1519 Вызывает PDI->DrawLine(TopPoint, SquarePoints[3], InColor, DepthPriority, Thickness)
1521 Вызывает PDI->DrawLine(BottomPoint, SquarePoints[0], InColor, DepthPriority, Thickness)
1522 Вызывает PDI->DrawLine(BottomPoint, SquarePoints[1], InColor, DepthPriority, Thickness)
1523 Вызывает PDI->DrawLine(BottomPoint, SquarePoints[2], InColor, DepthPriority, Thickness)
1524 Вызывает PDI->DrawLine(BottomPoint, SquarePoints[3], InColor, DepthPriority, Thickness)
1526 Вызывает PDI->DrawLine(SquarePoints[0], SquarePoints[1], InColor, DepthPriority, Thickness)
1527 Вызывает PDI->DrawLine(SquarePoints[1], SquarePoints[2], InColor, DepthPriority, Thickness)
1528 Вызывает PDI->DrawLine(SquarePoints[2], SquarePoints[3], InColor, DepthPriority, Thickness)
1529 Вызывает PDI->DrawLine(SquarePoints[3], SquarePoints[0], InColor, DepthPriority, Thickness)
```

<a id="sym-1347221"></a>

## ApplySelectionIntensity

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1532 · function

```
FLinearColor ApplySelectionIntensity(const FLinearColor & FinalColor,bool bSelected,bool bHovered,bool bUseOverlayIntensity)
```

AST · строки 1532–1547

```
1534 Объявляет — static const float BaseIntensity = 0.5f;
1535 Объявляет — static const float SelectedIntensity = 0.5f;
1536 Объявляет — static const float HoverIntensity = 0.15f;
1538 Объявляет — const float OverlayIntensity = bUseOverlayIntensity ? GEngine->SelectionHighlightIntensity : 1.0f;
1539 Объявляет — float ResultingIntensity = bSelected ? SelectedIntensity : (bHovered ? HoverIntensity : 0.0f);
1541 Записывает в ResultingIntensity значение (ResultingIntensity * OverlayIntensity) + BaseIntensity
1543 Объявляет — FLinearColor ret = FinalColor * FMath::Pow(ResultingIntensity, 2.2f);
1544 Записывает в ret.A значение FinalColor.A
1546 Возвращает ret
```

<a id="sym-1347222"></a>

## GetSelectionColor

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1549 · function

```
FLinearColor GetSelectionColor(const FLinearColor & BaseColor,bool bSelected,bool bHovered,bool bUseOverlayIntensity)
```

AST · строки 1549–1559

```
1551 Объявляет — FLinearColor FinalColor = BaseColor;
1552 Если ( bSelected )
1554   Записывает в FinalColor значение GEngine->GetSelectedMaterialColor()
1557 Возвращает ApplySelectionIntensity(FinalColor, bSelected, bHovered, bUseOverlayIntensity )
```

<a id="sym-1347223"></a>

## GetViewSelectionColor

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1561 · function

```
FLinearColor GetViewSelectionColor(const FLinearColor & BaseColor,const FSceneView & View,bool bSelected,bool bHovered,bool bUseOverlayIntensity,bool bIndividuallySelected)
```

AST · строки 1561–1576

```
1563 Объявляет — FLinearColor FinalColor = BaseColor;
1564 Ветка препроцессора — #if WITH_EDITOR
1565   Если (View.bHasSelectedComponents && !bIndividuallySelected)
1567     Записывает в FinalColor значение GEngine->GetSubduedSelectionOutlineColor()
1569   Иначе
1569     Если ( bSelected )
1571       Записывает в FinalColor значение GEngine->GetSelectedMaterialColor()
1575 Возвращает ApplySelectionIntensity(FinalColor, bSelected, bHovered, bUseOverlayIntensity )
```

<a id="sym-1347224"></a>

## IsRichView

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1578 · function

```
bool IsRichView(const FSceneViewFamily & ViewFamily)
```

AST · строки 1578–1609

```
1581 Если ( !ViewFamily.EngineShowFlags.LOD || // Force FDrawBasePassDynamicMeshAction to be used since it has access to the view and can implement the show flags !ViewFamily.EngineShowFlags.VolumetricLightmap || !ViewFamily.EngineShowFlags.IndirectLightingCache || (!ViewFamily.EngineShowFlags.Lighting && ViewFamily.EngineShowFlags.UnlitRichView) || !ViewFamily.EngineShowFlags.Materials)
1588   Возвращает true
1592 Если ( ViewFamily.UseDebugViewPS() || ViewFamily.EngineShowFlags.LightComplexity || ViewFamily.EngineShowFlags.StationaryLightOverlap || ViewFamily.EngineShowFlags.BSPSplit || ViewFamily.EngineShowFlags.LightMapDensity || ViewFamily.EngineShowFlags.MeshEdges || ViewFamily.EngineShowFlags.LightInfluences || ViewFamily.EngineShowFlags.Wireframe || ViewFamily.EngineShowFlags.ActorColoration || ViewFamily.EngineShowFlags.LODColoration || ViewFamily.EngineShowFlags.HLODColoration || ViewFamily.EngineShowFlags.MassProperties )
1605   Возвращает true
1608 Возвращает false
```

<a id="sym-1347225"></a>

## ApplyViewModeOverrides

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1611 · function

```
void ApplyViewModeOverrides(int32 ViewIndex,const FEngineShowFlags & EngineShowFlags,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,bool bSelected,FMeshBatch & Mesh,FMeshElementCollector & Collector)
```

AST с фрагментами · строки 1611–1840

```
1621 Ветка препроцессора — #if !UE_BUILD_TEST
1624   Если (!AllowDebugViewmodes())
1626     Завершает вызов без значения
1629   Объявляет — const bool bMaterialModifiesMeshPosition = Mesh.MaterialRenderProxy->GetIncompleteMaterialWithFallback(FeatureLevel).MaterialModifiesMeshPosition_RenderThread();
1631   Если (EngineShowFlags.Wireframe)
1635     Объявляет — FLinearColor BaseColor( PrimitiveSceneProxy->GetWireframeColor() );
1636     Если (EngineShowFlags.ActorColoration)
1638       Записывает в BaseColor значение PrimitiveSceneProxy->GetPrimitiveColor()
1641     Если (bMaterialModifiesMeshPosition)
1644       Объявляет — auto WireframeMaterialInstance = new FOverrideSelectionColorMaterialRenderProxy( Mesh.MaterialRenderProxy, GetSelectionColor(BaseColor, bSelected, PrimitiveSceneProxy->IsHovered(), /*bUseOverlayIntensity=*/false) );
1649       Записывает в Mesh.bWireframe значение true
1650       Записывает в Mesh.MaterialRenderProxy значение WireframeMaterialInstance
1651       Вызывает Collector.RegisterOneFrameMaterialProxy(WireframeMaterialInstance)
1653     Иначе
1655       Объявляет — auto WireframeMaterialInstance = new FColoredMaterialRenderProxy( GEngine->WireframeMaterial->GetRenderProxy(), GetSelectionColor(BaseColor, bSelected, PrimitiveSceneProxy->IsHovered(), /*bUseOverlayIntensity=*/false) );
1660       Записывает в Mesh.bWireframe значение true
1661       Записывает в Mesh.MaterialRenderProxy значение WireframeMaterialInstance
1662       Вызывает Collector.RegisterOneFrameMaterialProxy(WireframeMaterialInstance)
1665   Иначе
1665     Если (!EngineShowFlags.Materials)
1668       Объявляет — const FMaterial& Mat = Mesh.MaterialRenderProxy->GetIncompleteMaterialWithFallback(FeatureLevel);
1669       Если (Mat.GetShadingModels().IsLit() // Don't render translucency in 'lighting only', since the viewmode works by overriding with an opaque material
			// This would cause a mismatch of the material's blend mode with the primitive's view relevance, // And make faint particles block the view && !IsTranslucentBlendMode(Mat.GetBlendMode()))
1676         Объявляет — bool bTextureMapped = false;
1677         Объявляет — FVector2D LMResolution;
1679         Если (EngineShowFlags.LightMapDensity && Mesh.LCI)
1681           Объявляет — auto Interaction = Mesh.LCI->GetLightMapInteraction(FeatureLevel);
1682           Объявляет — auto Texture = Interaction.GetTexture(AllowHighQualityLightmaps(FeatureLevel));
1684           Если (Interaction.GetType() == LMIT_Texture && Texture)
1686             Записывает в LMResolution.X значение Texture->GetSizeX()
1687             Записывает в LMResolution.Y значение Texture->GetSizeY()
1688             Записывает в bTextureMapped значение true
1692         Если (bTextureMapped == false)
1694           Объявляет — FMaterialRenderProxy* RenderProxy = GEngine->LevelColorationLitMaterial->GetRenderProxy();
1695           Объявляет — auto LightingOnlyMaterialInstance = new FColoredMaterialRenderProxy( RenderProxy, GEngine->LightingOnlyBrightness );
1700           Записывает в Mesh.MaterialRenderProxy значение LightingOnlyMaterialInstance
1701           Вызывает Collector.RegisterOneFrameMaterialProxy(LightingOnlyMaterialInstance)
1703         Иначе
1705           Объявляет — FMaterialRenderProxy* RenderProxy = GEngine->LightingTexelDensityMaterial->GetRenderProxy();
1706           Объявляет — auto LightingDensityMaterialInstance = new FLightingDensityMaterialRenderProxy( RenderProxy, GEngine->LightingOnlyBrightness, LMResolution );
1712           Записывает в Mesh.MaterialRenderProxy значение LightingDensityMaterialInstance
1713           Вызывает Collector.RegisterOneFrameMaterialProxy(LightingDensityMaterialInstance)
1717     Иначе
1719       Если (EngineShowFlags.ActorColoration)
1721         Объявляет — const FLinearColor SelectionColor = GetSelectionColor(PrimitiveSceneProxy->GetPrimitiveColor(), bSelected, PrimitiveSceneProxy->IsHovered());
1722         Объявляет — FMaterialRenderProxy* LevelColorationMaterialInstance = nullptr;
1724         Если (bMaterialModifiesMeshPosition)
1727           Записывает в LevelColorationMaterialInstance значение new FOverrideSelectionColorMaterialRenderProxy(Mesh.MaterialRenderProxy, SelectionColor)
1729         Иначе
1731           Объявляет — const UMaterial* LevelColorationMaterial = EngineShowFlags.Lighting ? GEngine->LevelColorationLitMaterial : GEngine->LevelColorationUnlitMaterial;
1733           Записывает в LevelColorationMaterialInstance значение new FColoredMaterialRenderProxy(LevelColorationMaterial->GetRenderProxy(), SelectionColor)
1736         Записывает в Mesh.MaterialRenderProxy значение LevelColorationMaterialInstance
1737         Вызывает Collector.RegisterOneFrameMaterialProxy(LevelColorationMaterialInstance)
1739       Ветка препроцессора — #if WITH_EDITOR
1740         Объявляет — else if (EngineShowFlags.RandomColor)
1742         Объявляет — FRandomStream RandomStream(GetTypeHash(PrimitiveSceneProxy->GetPrimitiveComponentId().PrimIDValue) + GetTypeHash(Mesh.MeshIdInPrimitive));
1744         Объявляет — const uint8 R = static_cast<uint8>(RandomStream.FRandRange(64, 255));
1745         Объявляет — const uint8 G = static_cast<uint8>(RandomStream.FRandRange(64, 255));
1746         Объявляет — const uint8 B = static_cast<uint8>(RandomStream.FRandRange(64, 255));
1747         Объявляет — FLinearColor RandomColor(FColor(R, G, B, 255));
1748         Объявляет — FMaterialRenderProxy* LevelColorationMaterialInstance = nullptr;
1750         Если (TObjectPtr<UMaterialInterface> RandomMaterial = GEngine->RandomColorMaterial)
1752           Записывает в LevelColorationMaterialInstance значение new FColoredMaterialRenderProxy( RandomMaterial->GetRenderProxy(), GetSelectionColor(RandomColor, bSelected, PrimitiveSceneProxy->IsHovered(), /*bUseOverlayIntensity=*/true), TEXT("Diffuse"))
1757         Иначе
1759           Объявляет — const UMaterial* LevelColorationMaterial = EngineShowFlags.Lighting ? GEngine->LevelColorationLitMaterial : GEngine->LevelColorationUnlitMaterial;
1762           Записывает в LevelColorationMaterialInstance значение new FColoredMaterialRenderProxy( LevelColorationMaterial->GetRenderProxy(), GetSelectionColor(RandomColor, bSelected, PrimitiveSceneProxy->IsHovered(), /*bUseOverlayIntensity=*/true))
1767         Записывает в Mesh.MaterialRenderProxy значение LevelColorationMaterialInstance
1768         Вызывает Collector.RegisterOneFrameMaterialProxy(LevelColorationMaterialInstance)
1770         Объявляет — else if (EngineShowFlags.Clay)
1772         Если (TObjectPtr<UMaterialInterface> ClayMaterial = GEngine->ClayMaterial)
1774           Объявляет — FMaterialRenderProxy* LevelColorationMaterialInstance = new FColoredMaterialRenderProxy( ClayMaterial->GetRenderProxy(), GetSelectionColor(FLinearColor(1, 1, 1, 1), bSelected, PrimitiveSceneProxy->IsHovered(), /*bUseOverlayIntensity=*/true));
1778           Записывает в Mesh.MaterialRenderProxy значение LevelColorationMaterialInstance
1779           Вызывает Collector.RegisterOneFrameMaterialProxy(LevelColorationMaterialInstance)
1782         Объявляет — else if (EngineShowFlags.Zebra)
1784         Если (TObjectPtr<UMaterialInstanceDynamic> ZebraMaterial = GEngine->ZebraMaterialInstance)
1786           Объявляет — FMaterialRenderProxy* LevelColorationMaterialInstance = new FColoredMaterialRenderProxy( ZebraMaterial->GetRenderProxy(), GetSelectionColor(FLinearColor(0, 0, 0, 0), bSelected, PrimitiveSceneProxy->IsHovered(), /*bUseOverlayIntensity=*/true));
1790           Записывает в Mesh.MaterialRenderProxy значение LevelColorationMaterialInstance
1791           Вызывает Collector.RegisterOneFrameMaterialProxy(LevelColorationMaterialInstance)
1794         Объявляет — else if (EngineShowFlags.FrontBackFace)
1796         Если (TObjectPtr<UMaterialInterface> FrontBackFaceMaterial = GEngine->FrontBackFaceMaterial)
1798           Объявляет — FMaterialRenderProxy* LevelColorationMaterialInstance = new FColoredMaterialRenderProxy( FrontBackFaceMaterial->GetRenderProxy(), GetSelectionColor(FLinearColor(0, 0, 0, 0), bSelected, PrimitiveSceneProxy->IsHovered(), /*bUseOverlayIntensity=*/false));
1802           Записывает в Mesh.MaterialRenderProxy значение LevelColorationMaterialInstance
1803           Вызывает Collector.RegisterOneFrameMaterialProxy(LevelColorationMaterialInstance)
1807       Объявляет — else if (EngineShowFlags.BSPSplit && PrimitiveSceneProxy->ShowInBSPSplitViewmode())
1811       Объявляет — FLinearColor BSPSplitColor;
1812       Объявляет — FRandomStream RandomStream(GetTypeHash(PrimitiveSceneProxy->GetPrimitiveComponentId().PrimIDValue));
1813       Записывает в BSPSplitColor.R значение RandomStream.GetFraction()
1814       Записывает в BSPSplitColor.G значение RandomStream.GetFraction()
1815       Записывает в BSPSplitColor.B значение RandomStream.GetFraction()
1816       Записывает в BSPSplitColor.A значение 1.0f
1819       Объявляет — const UMaterial* BSPSplitMaterial = EngineShowFlags.Lighting ? GEngine->LevelColorationLitMaterial : GEngine->LevelColorationUnlitMaterial;
1822       Объявляет — auto BSPSplitMaterialInstance = new FColoredMaterialRenderProxy( BSPSplitMaterial->GetRenderProxy(), GetSelectionColor(BSPSplitColor,bSelected,PrimitiveSceneProxy->IsHovered()) );
1826       Записывает в Mesh.MaterialRenderProxy значение BSPSplitMaterialInstance
1827       Вызывает Collector.RegisterOneFrameMaterialProxy(BSPSplitMaterialInstance)
1829       Объявляет — else if (PrimitiveSceneProxy->HasStaticLighting() && !PrimitiveSceneProxy->HasValidSettingsForStaticLighting())
1831       Объявляет — auto InvalidSettingsMaterialInstance = new FColoredMaterialRenderProxy( GEngine->InvalidLightmapSettingsMaterial->GetRenderProxy(), GetSelectionColor(PrimitiveSceneProxy->GetPrimitiveColor(),bSelected,PrimitiveSceneProxy->IsHovered()) );
1835       Записывает в Mesh.MaterialRenderProxy значение InvalidSettingsMaterialInstance
1836       Вызывает Collector.RegisterOneFrameMaterialProxy(InvalidSettingsMaterialInstance)
```

<a id="sym-1347226"></a>

## IsUVOutOfBounds

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1843 · function

```
bool IsUVOutOfBounds(FVector2D UV)
```

AST · строки 1843–1848

```
1845 Объявляет — const float FudgeFactor = 1.0f/1024.0f;
1846 Возвращает (UV.X < -FudgeFactor || UV.X > (1.0f+FudgeFactor)) || (UV.Y < -FudgeFactor || UV.Y > (1.0f+FudgeFactor))
```

<a id="sym-1347227"></a>

## DrawUVsInternal

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1851 · function

```
void DrawUVsInternal(FViewport * InViewport,FCanvas * InCanvas,int32 InTextYPos,const int32 LODLevel,int32 UVChannel,TArray<FVector2D> SelectedEdgeTexCoords,VertexBufferType & VertexBuffer,IndexBufferType & Indices)
```

AST · строки 1851–1924

```
1854 Вызывает InCanvas->DrawShadowedString( 6, InTextYPos, *FText::Format( NSLOCTEXT("UnrealEd", "UVOverlay_F", "Showing UV channel {0} for LOD {1}"), FText::AsNumber(UVChannel), FText::AsNumber(LODLevel) ).ToString(), GEngine->GetSmallFont(), FLinearColor::White )
1861 Обновляет InTextYPos операцией += с 18
1863 Если ( ( ( uint32 )UVChannel < VertexBuffer.GetNumTexCoords() ) )
1866   Объявляет — const uint32 BorderWidth = 5;
1867   Объявляет — const uint32 MinY = InTextYPos + BorderWidth;
1868   Объявляет — const uint32 MinX = BorderWidth;
1869   Объявляет — const FVector2D UVBoxOrigin(MinX, MinY);
1870   Объявляет — const FVector2D BoxOrigin( MinX - 1, MinY - 1 );
1871   Объявляет — const uint32 UVBoxScale = FMath::Min(InViewport->GetSizeXY().X / InCanvas->GetDPIScale() - MinX, InViewport->GetSizeXY().Y / InCanvas->GetDPIScale() - MinY) - BorderWidth;
1872   Объявляет — const uint32 BoxSize = UVBoxScale + 2;
1873   Объявляет — FCanvasTileItem BoxBackgroundTileItem(BoxOrigin, GWhiteTexture, FVector2D(BoxSize, BoxSize), FLinearColor(0, 0, 0, 0.4f));
1874   Записывает в BoxBackgroundTileItem.BlendMode значение SE_BLEND_AlphaComposite
1875   Вызывает InCanvas->DrawItem(BoxBackgroundTileItem)
1876   Объявляет — FCanvasBoxItem BoxItem( BoxOrigin, FVector2D( BoxSize, BoxSize ) );
1877   Вызывает BoxItem.SetColor( FLinearColor::Black )
1878   Вызывает InCanvas->DrawItem( BoxItem )
1882   Объявляет — uint32 NumIndices = Indices.Num();
1883   Объявляет — FCanvasLineItem LineItem;
1884   Цикл — for (uint32 i = 0; i < NumIndices - 2; i += 3)
1886     Объявляет — FVector2D UVs[3];
1887     Объявляет — bool bOutOfBounds[3];
1889     Цикл — for (int32 Corner = 0; Corner < 3; Corner++)
1891       Записывает в UVs[Corner] значение FVector2D(VertexBuffer.GetVertexUV(Indices[i + Corner], UVChannel))
1892       Записывает в bOutOfBounds[Corner] значение IsUVOutOfBounds(UVs[Corner])
1895     Цикл — for (int32 Edge = 0; Edge < 3; Edge++)
1897       Объявляет — int32 Corner1 = Edge;
1898       Объявляет — int32 Corner2 = (Edge + 1) % 3;
1899       Объявляет — FLinearColor Color = (bOutOfBounds[Corner1] || bOutOfBounds[Corner2]) ? FLinearColor(0.6f, 0.0f, 0.0f) : (SelectedEdgeTexCoords.Num() > 0 ? FLinearColor(0.4f, 0.4f, 0.4f) : FLinearColor::White);
1900       Вызывает LineItem.SetColor(Color)
1901       Вызывает LineItem.Draw(InCanvas, UVs[Corner1] * UVBoxScale + UVBoxOrigin, UVs[Corner2] * UVBoxScale + UVBoxOrigin)
1908   Объявляет — FCanvasLineItem LineItem;
1909   Если (SelectedEdgeTexCoords.Num() > 0)
1911     Вызывает LineItem.SetColor(FLinearColor::Yellow)
1912     Записывает в LineItem.LineThickness значение 2.0f
1913     Цикл — for (int32 UVIndex = 0; UVIndex < SelectedEdgeTexCoords.Num(); UVIndex += 2)
1915       Объявляет — FVector2D UVs[2];
1916       Записывает в UVs[0] значение (SelectedEdgeTexCoords[UVIndex])
1917       Записывает в UVs[1] значение (SelectedEdgeTexCoords[UVIndex + 1])
1919       Вызывает LineItem.Draw(InCanvas, UVs[0] * UVBoxScale + UVBoxOrigin, UVs[1] * UVBoxScale + UVBoxOrigin)
```

<a id="sym-1347228"></a>

## DrawUVs

Source/Runtime/Engine/Private/PrimitiveDrawingUtils.cpp, строка 1926 · function

```
void DrawUVs(FViewport * InViewport,FCanvas * InCanvas,int32 InTextYPos,const int32 LODLevel,int32 UVChannel,TArray<FVector2D> SelectedEdgeTexCoords,FStaticMeshRenderData * StaticMeshRenderData,FSkeletalMeshLODRenderData * SkeletalMeshRenderData)
```

AST · строки 1926–1943

```
1928 Если (StaticMeshRenderData)
1930   Объявляет — FIndexArrayView IndexBuffer = StaticMeshRenderData->LODResources[LODLevel].IndexBuffer.GetArrayView();
1931   Вызывает DrawUVsInternal(InViewport, InCanvas, InTextYPos, LODLevel, UVChannel, SelectedEdgeTexCoords, StaticMeshRenderData->LODResources[LODLevel].VertexBuffers.StaticMeshVertexBuffer, IndexBuffer)
1933 Иначе
1933   Если (SkeletalMeshRenderData)
1935     Объявляет — TArray<uint32> IndexBuffer;
1936     Вызывает SkeletalMeshRenderData->MultiSizeIndexContainer.GetIndexBuffer(IndexBuffer)
1937     Вызывает DrawUVsInternal(InViewport, InCanvas, InTextYPos, LODLevel, UVChannel, SelectedEdgeTexCoords, SkeletalMeshRenderData->StaticVertexBuffers.StaticMeshVertexBuffer, IndexBuffer)
1939   Иначе
1941     Вызывает check(false)
```

<a id="sym-1347229"></a>

## FPrimitiveSceneInfoData::SetLastRenderTime

Source/Runtime/Engine/Private/PrimitiveSceneInfoData.cpp, строка 10 · function

```
void FPrimitiveSceneInfoData::SetLastRenderTime(float InLastRenderTime,bool bUpdateLastRenderTimeOnScreen) const
```

AST · строки 10–23

```
12 Вызывает SetLastRenderTime(InLastRenderTime)
14 Если (bUpdateLastRenderTimeOnScreen)
16   Вызывает SetLastRenderTimeOnScreen(InLastRenderTime)
19 Если (OwnerLastRenderTimePtr)
21   Вызывает OwnerLastRenderTimePtr->SetLastRenderTime(InLastRenderTime)
```

<a id="sym-1347230"></a>

## __anon780311a10102

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 49 · function

```
__anon780311a10102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — []
50 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1347231"></a>

## __anon780311a10202

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 71 · function

```
__anon780311a10202(IConsoleVariable* InVariable)
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — []
72 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1347232"></a>

## __anon780311a10302

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 85 · function

```
__anon780311a10302(IConsoleVariable* InVariable)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — []
86 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1347233"></a>

## IsParallelGatherDynamicMeshElementsEnabled

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 106 · function

```
bool IsParallelGatherDynamicMeshElementsEnabled()
```

AST · строки 106–111

```
108 Возвращает GParallelGatherDynamicMeshElements && // parallel GDME creates RHI resources on a task threads which is not supported by some RHIs (eg. OpenGL) GSupportsParallelRenderingTasksWithSeparateRHIThread
```

<a id="sym-1347234"></a>

## __anon780311a10402

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 127 · function

```
__anon780311a10402(IConsoleVariable* InVariable)
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — []
128 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1347235"></a>

## IsParallelGatherDynamicRayTracingInstancesEnabled

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 133 · function

```
bool IsParallelGatherDynamicRayTracingInstancesEnabled()
```

AST · строки 133–138

```
135 Возвращает GParallelGatherDynamicRayTracingInstances && // parallel GDRTI creates RHI resources on a task threads which is not supported by some RHIs (eg. OpenGL) GSupportsParallelRenderingTasksWithSeparateRHIThread
```

<a id="sym-1347236"></a>

## FPrimitiveSceneProxy::ShouldRenderCustomDepth

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 140 · function

```
bool FPrimitiveSceneProxy::ShouldRenderCustomDepth() const
```

AST · строки 140–143

```
142 Возвращает IsCustomDepthPassEnabled() && bRenderCustomDepth
```

<a id="sym-1347237"></a>

## IsAllowingApproximateOcclusionQueries

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 145 · function

```
bool IsAllowingApproximateOcclusionQueries()
```

AST · строки 145–148

```
147 Возвращает CVarApproximateOcclusionQueries.GetValueOnAnyThread() != 0
```

<a id="sym-1347238"></a>

## ShouldOptimizedWPOAffectNonNaniteShaderSelection

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 150 · function

```
bool ShouldOptimizedWPOAffectNonNaniteShaderSelection()
```

AST · строки 150–153

```
152 Возвращает CVarOptimizedWPOAffectNonNaniteShaderSelection.GetValueOnAnyThread() != 0
```

<a id="sym-1347239"></a>

## CacheShadowDepthsFromPrimitivesUsingWPO

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 155 · function

```
bool CacheShadowDepthsFromPrimitivesUsingWPO()
```

AST · строки 155–158

```
157 Возвращает CVarCacheWPOPrimitives.GetValueOnAnyThread() != 0
```

<a id="sym-1347240"></a>

## SupportsCachingMeshDrawCommands

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 160 · function

```
bool SupportsCachingMeshDrawCommands(const FMeshBatch & MeshBatch)
```

AST · строки 160–171

```
162 Возвращает // Cached mesh commands only allow for a single mesh element per batch. (MeshBatch.Elements.Num() == 1) && // View dependent arguments can't be cached (MeshBatch.bViewDependentArguments == 0) && // Vertex factory needs to support caching. MeshBatch.VertexFactory->GetType()->SupportsCachingMeshDrawCommands()
```

<a id="sym-1347241"></a>

## SupportsCachingMeshDrawCommands

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 173 · function

```
bool SupportsCachingMeshDrawCommands(const FMeshBatch & MeshBatch,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 173–194

```
175 Если (SupportsCachingMeshDrawCommands(MeshBatch))
179   Объявляет — const FMaterial& Material = MeshBatch.MaterialRenderProxy->GetIncompleteMaterialWithFallback(FeatureLevel);
180   Объявляет — const FMaterialShaderMap* ShaderMap = Material.GetRenderingThreadShaderMap();
181   Если (ShaderMap)
183     Объявляет — const FUniformExpressionSet& ExpressionSet = ShaderMap->GetUniformExpressionSet();
184     Если (ExpressionSet.HasExternalTextureExpressions())
186       Возвращает false
190   Возвращает true
193 Возвращает false
```

<a id="sym-1347242"></a>

## SupportsNaniteRendering

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 196 · function

```
bool SupportsNaniteRendering(const FVertexFactory * RESTRICT VertexFactory,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy)
```

AST · строки 196–200

```
199 Возвращает VertexFactory->GetType()->SupportsNaniteRendering()
```

<a id="sym-1347243"></a>

## SupportsNaniteRendering

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 202 · function

```
bool SupportsNaniteRendering(const FVertexFactory * RESTRICT VertexFactory,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy * MaterialRenderProxy,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 202–215

```
204 Если (FeatureLevel >= ERHIFeatureLevel::SM5 && SupportsNaniteRendering(VertexFactory, PrimitiveSceneProxy))
206   Объявляет — const FMaterial& Material = MaterialRenderProxy->GetIncompleteMaterialWithFallback(FeatureLevel);
207   Объявляет — const FMaterialShaderMap* ShaderMap = Material.GetRenderingThreadShaderMap();
209   Возвращает (Material.IsUsedWithNanite() || Material.IsSpecialEngineMaterial()) && Nanite::IsSupportedBlendMode(Material) && Nanite::IsSupportedMaterialDomain(Material.GetMaterialDomain())
214 Возвращает false
```

<a id="sym-1347244"></a>

## SupportsNaniteRendering

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 218 · function

```
bool SupportsNaniteRendering(const FVertexFactoryType * RESTRICT VertexFactoryType,const class FMaterial & Material,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 218–229

```
220 Если (FeatureLevel >= ERHIFeatureLevel::SM5 && VertexFactoryType->SupportsNaniteRendering())
222   Объявляет — const FMaterialShaderMap* ShaderMap = Material.GetGameThreadShaderMap();
223   Возвращает (Material.IsUsedWithNanite() || Material.IsSpecialEngineMaterial()) && Nanite::IsSupportedBlendMode(Material) && Nanite::IsSupportedMaterialDomain(Material.GetMaterialDomain())
228 Возвращает false
```

<a id="sym-1347245"></a>

## VertexDeformationOutputsVelocity

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 232 · function

```
bool VertexDeformationOutputsVelocity()
```

AST · строки 232–238

```
234 Объявляет — static const auto CVarVelocityOutputPass = IConsoleManager::Get().FindConsoleVariable(TEXT("r.VelocityOutputPass"));
235 Объявляет — const bool bVertexDeformationOutputsVelocityDefault = CVarVelocityOutputPass && CVarVelocityOutputPass->GetInt() != 2;
236 Объявляет — const int32 VertexDeformationOutputsVelocity = CVarVelocityEnableVertexDeformation.GetValueOnAnyThread();
237 Возвращает VertexDeformationOutputsVelocity == 1 || (VertexDeformationOutputsVelocity == 2 && bVertexDeformationOutputsVelocityDefault)
```

<a id="sym-1347246"></a>

## PadBounds

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 240 · function

```
FBoxSphereBounds PadBounds(const FBoxSphereBounds & InBounds,float PadAmount)
```

AST · строки 240–247

```
242 Объявляет — FBoxSphereBounds Result = InBounds;
243 Обновляет Result.BoxExtent операцией += с FVector(PadAmount)
244 Обновляет Result.SphereRadius операцией += с PadAmount * UE_SQRT_3
246 Возвращает Result
```

<a id="sym-1347247"></a>

## GetLocalBoundsPadExtent

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 249 · function

```
FVector GetLocalBoundsPadExtent(const FMatrix & LocalToWorld,float PadAmount)
```

AST · строки 249–263

```
251 Если (FMath::Abs(PadAmount) < UE_SMALL_NUMBER)
253   Возвращает FVector::ZeroVector
256 Объявляет — FVector InvScale = LocalToWorld.GetScaleVector();
257 Записывает в InvScale значение FVector( InvScale.X > 0.0 ? 1.0 / InvScale.X : 0.0, InvScale.Y > 0.0 ? 1.0 / InvScale.Y : 0.0, InvScale.Z > 0.0 ? 1.0 / InvScale.Z : 0.0)
262 Возвращает FVector(PadAmount) * InvScale
```

<a id="sym-1347248"></a>

## PadLocalBounds

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 265 · function

```
FBoxSphereBounds PadLocalBounds(const FBoxSphereBounds & InBounds,const FMatrix & LocalToWorld,float PadAmount)
```

AST · строки 265–274

```
267 Объявляет — const FVector PadExtent = GetLocalBoundsPadExtent(LocalToWorld, PadAmount);
269 Объявляет — FBoxSphereBounds Result = InBounds;
270 Обновляет Result.BoxExtent операцией += с PadExtent
271 Обновляет Result.SphereRadius операцией += с PadExtent.Length()
273 Возвращает Result
```

<a id="sym-1347249"></a>

## PadLocalRenderBounds

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 276 · function

```
FRenderBounds PadLocalRenderBounds(const FRenderBounds & InBounds,const FMatrix & LocalToWorld,float PadAmount)
```

AST · строки 276–285

```
278 Объявляет — const FVector3f PadExtent = FVector3f(GetLocalBoundsPadExtent(LocalToWorld, PadAmount));
280 Объявляет — FRenderBounds Result = InBounds;
281 Обновляет Result.Min операцией -= с PadExtent
282 Обновляет Result.Max операцией += с PadExtent
284 Возвращает Result
```

<a id="sym-1347250"></a>

## FPrimitiveSceneProxyDesc::FPrimitiveSceneProxyDesc

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 287 · function

```
FPrimitiveSceneProxyDesc::FPrimitiveSceneProxyDesc(const UPrimitiveComponent * InComponent)
```

AST · строки 287–291

```
288 Инициализирует — : FPrimitiveSceneProxyDesc()
290 Вызывает InitializeFromPrimitiveComponent(InComponent)
```

<a id="sym-1347251"></a>

## FPrimitiveSceneProxy::FPrimitiveSceneProxy

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 295 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPrimitiveSceneProxy::FPrimitiveSceneProxy()
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1347252"></a>

## FPrimitiveSceneProxy::FPrimitiveSceneProxy

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 296 · prototype

```
FPrimitiveSceneProxy::FPrimitiveSceneProxy(FPrimitiveSceneProxy const &)
```

Явное объявление · строки 296–296

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1347253"></a>

## FPrimitiveSceneProxy::FPrimitiveSceneProxy

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 297 · prototype

```
FPrimitiveSceneProxy::FPrimitiveSceneProxy(FPrimitiveSceneProxy &&)
```

Явное объявление · строки 297–297

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1347254"></a>

## FPrimitiveSceneProxy::operator =

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 298 · prototype

```
FPrimitiveSceneProxy & FPrimitiveSceneProxy::operator =(const FPrimitiveSceneProxy &)
```

Явное объявление · строки 298–298

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1347255"></a>

## FPrimitiveSceneProxy::operator =

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 299 · prototype

```
FPrimitiveSceneProxy & FPrimitiveSceneProxy::operator =(FPrimitiveSceneProxy &&)
```

Явное объявление · строки 299–299

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1347256"></a>

## FPrimitiveSceneProxy::FPrimitiveSceneProxy

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 302 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FPrimitiveSceneProxy::FPrimitiveSceneProxy(const UPrimitiveComponent * InComponent,FName InResourceName)
```

AST · строки 302–305

```
303 Инициализирует — : FPrimitiveSceneProxy(FPrimitiveSceneProxyDesc(InComponent), InResourceName)
304 Пустое тело функции.
```

<a id="sym-1347257"></a>

## FPrimitiveSceneProxy::FPrimitiveSceneProxy

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 307 · function

```
FPrimitiveSceneProxy::FPrimitiveSceneProxy(const FPrimitiveSceneProxyDesc & InProxyDesc,FName InResourceName)
```

Границы Ctags · строки 307–650

```
460 Вызывает check(Scene)
463 Если (ULevel* Level = InProxyDesc.GetLevel())
465   Записывает в bShouldNotifyOnWorldAddRemove значение Level->bRequireFullVisibilityToRender
466   Если (bShouldNotifyOnWorldAddRemove)
468     Вызывает SetForceHidden(!Level->bIsVisible)
471   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
472     Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(InProxyDesc.Component))
474       Вызывает SetPrimitiveColor(FActorPrimitiveColorHandler::Get().GetPrimitiveColor(PrimitiveComponent))
476     Иначе
478       Вызывает SetPrimitiveColor(FLinearColor::White)
483 Ветка препроцессора — #if STATS
485   Если (UObject const* StatObject = InProxyDesc.AdditionalStatObject())
487     Записывает в StatId значение StatObject->GetStatID(true)
489   Иначе
491     Записывает в StatId значение InProxyDesc.GetStatID(true)
496 Ветка препроцессора — #if MESH_DRAW_COMMAND_STATS
497   Записывает в MeshDrawCommandStatsCategory значение InProxyDesc.GetMeshDrawCommandStatsCategory()
500 Если (bNeedsUnbuiltPreviewLighting && !bHasValidSettingsForStaticLighting)
504   Записывает в bNeedsUnbuiltPreviewLighting значение false
508 Обновляет DrawInGame операцией &= с !InProxyDesc.IsHidden()
509 Ветка препроцессора — #if WITH_EDITOR
510   Обновляет DrawInEditor операцией &= с !InProxyDesc.IsHiddenEd()
513 Если (bOnlyOwnerSee || bOwnerNoSee || bUseViewOwnerDepthPriorityGroup || bIsFirstPersonWorldSpaceRepresentation)
515   Записывает в Owners значение MoveTemp(InProxyDesc.ActorOwners)
518 Ветка препроцессора — #if WITH_EDITOR
520   Записывает в HiddenEditorViews значение InProxyDesc.GetHiddenEditorViews()
521   Записывает в DrawInAnyEditMode значение InProxyDesc.IsOwnerEditorOnly()
522   Записывает в bIsFoliage значение InProxyDesc.IsOwnedByFoliage()
527 Если (UseVirtualTexturing(GetScene().GetShaderPlatform()))
529   Перебор — for (URuntimeVirtualTexture* RuntimeVirtualTexture : InProxyDesc.GetRuntimeVirtualTextures())
531     Если (RuntimeVirtualTexture != nullptr)
533       Вызывает RuntimeVirtualTextures.Add(RuntimeVirtualTexture->GetUniqueID())
534       Вызывает RuntimeVirtualTextureMaterialTypes.AddUnique(RuntimeVirtualTexture->GetMaterialType())
540 Объявляет — const bool bRequestVirtualTexture = InProxyDesc.GetRuntimeVirtualTextures().Num() > 0;
541 Если (bRequestVirtualTexture)
543   Объявляет — ERuntimeVirtualTextureMainPassType MainPassType = InProxyDesc.GetVirtualTextureRenderPassType();
544   Записывает в bVirtualTextureMainPassDrawNever значение MainPassType == ERuntimeVirtualTextureMainPassType::Never
545   Записывает в bVirtualTextureMainPassDrawAlways значение MainPassType == ERuntimeVirtualTextureMainPassType::Always
549 Объявляет — const bool bUseVirtualTexture = RuntimeVirtualTextures.Num() > 0;
550 Если (bUseVirtualTexture && InProxyDesc.GetVirtualTextureMainPassMaxDrawDistance() > 0.f)
552   Записывает в MaxDrawDistance значение FMath::Min(MaxDrawDistance, InProxyDesc.GetVirtualTextureMainPassMaxDrawDistance())
555 Ветка препроцессора — #if WITH_EDITOR
556   Объявляет — const bool bGetDebugMaterials = true;
557   Вызывает InProxyDesc.GetUsedMaterials(UsedMaterialsForVerification, bGetDebugMaterials)
560   Если (InProxyDesc.GetPrimitiveComponentInterface())
562     Вызывает FObjectCacheEventSink::NotifyUsedMaterialsChanged_Concurrent(InProxyDesc.GetPrimitiveComponentInterface(), UsedMaterialsForVerification)
566 Записывает в bAnyMaterialHasWorldPositionOffset значение false
567 Записывает в bAnyMaterialHasPixelAnimation значение false
568 Записывает в bAnyMaterialUsesTemporalResponsiveness значение false
569 Записывает в bAnyMaterialUsesMotionVectorWorldOffset значение false
572 Объявляет — EShaderPlatform ShaderPlatform = GetScene().GetShaderPlatform();
574 Объявляет — TArray<UMaterialInterface*> UsedMaterials;
575 Вызывает InProxyDesc.GetUsedMaterials(UsedMaterials)
576 Перебор — for (const UMaterialInterface* MaterialInterface : UsedMaterials)
578   Если (MaterialInterface && MaterialInterface->IsUsingWorldPositionOffset_Concurrent(ShaderPlatform))
580     Записывает в bAnyMaterialHasWorldPositionOffset значение true
581     Выходит из ближайшего цикла или switch — break;
585 Если (VelocityEncodeHasPixelAnimation(GetScene().GetShaderPlatform()) // Currently, only TSR checks the HasPixelAnimation flag but setting it will force velocity writes even if TSR is not used && SupportsTSR(GetScene().GetShaderPlatform()))
589   Перебор — for (const UMaterialInterface* MaterialInterface : UsedMaterials)
591     Если (MaterialInterface)
593       Если (MaterialInterface->HasPixelAnimation() && IsOpaqueOrMaskedBlendMode(MaterialInterface->GetBlendMode()))
595         Записывает в bAnyMaterialHasPixelAnimation значение true
596         Выходит из ближайшего цикла или switch — break;
601   Перебор — for (const UMaterialInterface* MaterialInterface : UsedMaterials)
603     Если (MaterialInterface && MaterialInterface->IsUsingTemporalResponsiveness_Concurrent(ShaderPlatform))
605       Записывает в bAnyMaterialUsesTemporalResponsiveness значение true
606       Выходит из ближайшего цикла или switch — break;
611 Перебор — for (const UMaterialInterface* MaterialInterface : UsedMaterials)
613   Если (MaterialInterface && MaterialInterface->IsUsingMotionVectorWorldOffset_Concurrent(ShaderPlatform))
615     Записывает в bAnyMaterialUsesMotionVectorWorldOffset значение true
616     Выходит из ближайшего цикла или switch — break;
621 Записывает в bAlwaysHasVelocity значение CVarVelocityForceOutput.GetValueOnAnyThread()
622 Если (!bAlwaysHasVelocity && InProxyDesc.SupportsWorldPositionOffsetVelocity() && VertexDeformationOutputsVelocity() && bAnyMaterialHasWorldPositionOffset)
624   Записывает в bHasWorldPositionOffsetVelocity значение true
627 Ветка препроцессора — #if UE_WITH_PSO_PRECACHING
628   Записывает в PSOPrecacheRequestsToBoostOnDraw значение InProxyDesc.MaterialPSOPrecacheRequestIDsToBoostOnDraw
635 Если (bIsFirstPerson)
637   Записывает в bCastDynamicShadow значение false
638   Записывает в bCastStaticShadow значение false
639   Записывает в bCastVolumetricTranslucentShadow значение false
640   Записывает в bCastFarShadow значение false
645 Иначе
645   Если (bIsFirstPersonWorldSpaceRepresentation)
647     Записывает в bOwnerNoSee значение true
648     Записывает в bCastHiddenShadow значение false
```

<a id="sym-1347258"></a>

## FPrimitiveSceneProxy::OnLevelAddedToWorld_RenderThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 652 · function

```
void FPrimitiveSceneProxy::OnLevelAddedToWorld_RenderThread()
```

AST · строки 652–656

```
654 Вызывает check(bShouldNotifyOnWorldAddRemove)
655 Вызывает SetForceHidden(false)
```

<a id="sym-1347259"></a>

## FPrimitiveSceneProxy::OnLevelRemovedFromWorld_RenderThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 658 · function

```
void FPrimitiveSceneProxy::OnLevelRemovedFromWorld_RenderThread()
```

AST · строки 658–662

```
660 Вызывает check(bShouldNotifyOnWorldAddRemove)
661 Вызывает SetForceHidden(true)
```

<a id="sym-1347260"></a>

## FPrimitiveSceneProxy::SetUsedMaterialForVerification

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 665 · function

```
void FPrimitiveSceneProxy::SetUsedMaterialForVerification(const TArray<UMaterialInterface * > & InUsedMaterialsForVerification)
```

Выполняет присваивание UsedMaterialsForVerification из InUsedMaterialsForVerification. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 665–668

```
667 Записывает в UsedMaterialsForVerification значение InUsedMaterialsForVerification
```

<a id="sym-1347261"></a>

## FPrimitiveSceneProxy::~FPrimitiveSceneProxy

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 671 · function

```
FPrimitiveSceneProxy::~FPrimitiveSceneProxy()
```

AST · строки 671–688

```
680 Если (FSimpleStreamableAssetManager::IsEnabled())
682   Объявляет — const FSSAMPrimitiveHandle Captured = SSAMPrimitiveHandle.Exchange(FSSAMPrimitiveHandle{});
683   Если (Captured.IsValid() && !Captured.IsStale())
685     Вызывает FSimpleStreamableAssetManager::RecoverMissedUnregister(Captured)
```

<a id="sym-1347262"></a>

## FPrimitiveSceneProxy::CreateHitProxies

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 691 · function

```
HHitProxy * FPrimitiveSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 691–694

```
693 Возвращает FPrimitiveSceneProxy::CreateHitProxies(Component->GetPrimitiveComponentInterface(), OutHitProxies)
```

<a id="sym-1347263"></a>

## FPrimitiveSceneProxy::CreateHitProxies

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 696 · function

```
HHitProxy * FPrimitiveSceneProxy::CreateHitProxies(IPrimitiveComponent * ComponentInterface,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

Возвращает результат ComponentInterface->CreatePrimitiveHitProxies с аргументами OutHitProxies. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 696–699

```
698 Возвращает ComponentInterface->CreatePrimitiveHitProxies(OutHitProxies)
```

<a id="sym-1347264"></a>

## FActorPrimitiveComponentInterface::CreatePrimitiveHitProxies

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 701 · function

```
HHitProxy * FActorPrimitiveComponentInterface::CreatePrimitiveHitProxies(TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 701–728

```
703 Объявляет — UPrimitiveComponent* Component = UPrimitiveComponent::GetPrimitiveComponent(this);
705 Если (Component->GetOwner())
707   Объявляет — HHitProxy* ActorHitProxy;
709   Если (Component->GetOwner()->IsA(ABrush::StaticClass()) && Component->IsA(UBrushComponent::StaticClass()))
711     Записывает в ActorHitProxy значение new HActor(Component->GetOwner(), Component, HPP_Wireframe)
713   Иначе
715     Ветка препроцессора — #if WITH_EDITORONLY_DATA
716       Записывает в ActorHitProxy значение new HActor(Component->GetOwner(), Component, Component->HitProxyPriority)
717       Ветка препроцессора — #else
718         Записывает в ActorHitProxy значение new HActor(Component->GetOwner(), Component)
721   Вызывает OutHitProxies.Add(ActorHitProxy)
722   Возвращает ActorHitProxy
724 Иначе
726   Возвращает NULL
```

<a id="sym-1347265"></a>

## FPrimitiveSceneProxy::GetMeshCardsToWorld

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 730 · function

```
FMatrix FPrimitiveSceneProxy::GetMeshCardsToWorld(int32 InstanceIndex) const
```

AST · строки 730–744

```
732 Если (const FInstanceSceneDataBuffers* InstanceData = GetInstanceSceneDataBuffers())
735   Вызывает check(!InstanceData->IsInstanceDataGPUOnly())
737   Объявляет — const int32 PrimitiveInstanceIndex = FMath::Clamp(InstanceIndex, 0, InstanceData->GetNumInstances() - 1);
738   Возвращает InstanceData->GetInstanceToWorld(PrimitiveInstanceIndex)
740 Иначе
742   Возвращает GetLocalToWorld()
```

<a id="sym-1347266"></a>

## FPrimitiveSceneProxy::GetViewRelevance

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 746 · function

```
FPrimitiveViewRelevance FPrimitiveSceneProxy::GetViewRelevance(const FSceneView * View) const
```

Возвращает результат FPrimitiveViewRelevance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 746–749

```
748 Возвращает FPrimitiveViewRelevance()
```

<a id="sym-1347267"></a>

## FPrimitiveSceneProxy::CreateUniformBuffer

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 751 · function

```
void FPrimitiveSceneProxy::CreateUniformBuffer()
```

AST · строки 751–757

```
753 Если (!UniformBuffer && DoesVFRequirePrimitiveUniformBuffer())
755   Записывает в UniformBuffer значение TUniformBufferRef<FPrimitiveUniformShaderParameters>::CreateEmptyUniformBufferImmediate(UniformBuffer_MultiFrame)
```

<a id="sym-1347268"></a>

## FPrimitiveSceneProxy::UpdateUniformBuffer

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 759 · function

```
void FPrimitiveSceneProxy::UpdateUniformBuffer(FRHICommandList & RHICmdList)
```

AST · строки 759–779

```
765 Если (DoesVFRequirePrimitiveUniformBuffer())
768   Объявляет — FPrimitiveUniformShaderParametersBuilder Builder = FPrimitiveUniformShaderParametersBuilder{};
769   Вызывает BuildUniformShaderParameters(Builder)
771   Объявляет — FPrimitiveUniformShaderParameters PrimitiveParams = Builder.Build();
773   Вызывает check(UniformBuffer)
774   Если (UniformBuffer.IsValid())
776     Вызывает UniformBuffer.UpdateUniformBufferImmediate(RHICmdList, PrimitiveParams)
```

<a id="sym-1347269"></a>

## FPrimitiveSceneProxy::BuildUniformShaderParameters

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 781 · function

```
void FPrimitiveSceneProxy::BuildUniformShaderParameters(FPrimitiveUniformShaderParametersBuilder & Builder) const
```

AST · строки 781–788

```
783 Записывает в Builder значение FPrimitiveUniformShaderParametersBuilder{}.Defaults()
785 Вызывает BuildUniformShaderParametersInternal(Builder)
787 Вызывает Scene->BuildPrimitiveUniformShaderParameters_RenderThread(PrimitiveSceneInfo, Builder)
```

<a id="sym-1347270"></a>

## FPrimitiveSceneProxy::BuildUniformShaderParametersInternal

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 790 · function

```
void FPrimitiveSceneProxy::BuildUniformShaderParametersInternal(FPrimitiveUniformShaderParametersBuilder & Builder) const
```

AST · строки 790–902

```
792 Объявляет — FBoxSphereBounds PreSkinnedLocalBounds;
793 Вызывает GetPreSkinnedLocalBounds(PreSkinnedLocalBounds)
795 Ветка препроцессора — #if RHI_RAYTRACING
796   Объявляет — const bool bHasRayTracingRepresentation = IsRayTracingEnabled() ? HasRayTracingRepresentation() && IsVisibleInRayTracing() : HasDistanceFieldRepresentation();
799   Ветка препроцессора — #else
800     Объявляет — const bool bHasRayTracingRepresentation = HasDistanceFieldRepresentation();
804 Вызывает Builder.ActorWorldPosition(ActorPosition) .WorldBounds(Bounds) .LocalBounds(LocalBounds) .PreSkinnedLocalBounds(PreSkinnedLocalBounds) .ReceivesDecals(bReceivesDecals) .EvaluateWorldPositionOffset(EvaluateWorldPositionOffset() && AnyMaterialHasWorldPositionOffset()) .MaxWorldPositionOffsetExtent(GetMaxWorldPositionOffsetExtent()) .HasAlwaysEvaluateWPOMaterials(AnyMaterialAlwaysEvaluatesWorldPositionOffset()) .MinMaxMaterialDisplacement(GetMinMaxMaterialDisplacement()) .LightingChannelMask(GetLightingChannelMask()) .LightmapUVIndex(GetLightMapCoordinateIndex()) .CustomPrimitiveData(GetCustomPrimitiveData()) .HasRayTracingRepresentation(bHasRayTracingRepresentation) .HasCapsuleRepresentation(HasDynamicIndirectShadowCasterRepresentation()) .UseSingleSampleShadowFromStationaryLights(UseSingleSampleShadowFromStationaryLights()) .CastContactShadow(CastsContactShadow()) .CastHiddenShadow(CastsHiddenShadow()) .CastShadow(CastsDynamicShadow()) .Holdout(Holdout()) .DisableMaterialInvalidations(ShadowCacheInvalidationBehavior == EShadowCacheInvalidationBehavior::Rigid || ShadowCacheInvalidationBehavior == EShadowCacheInvalidationBehavior::Static) .AllowInstanceCullingOcclusionQueries(AllowInstanceCullingOcclusionQueries()) .VisibleInGame(IsDrawnInGame()) .VisibleInEditor(IsDrawnInEditor()) .VisibleInMainPass(ShouldRenderInMainPass()) .VisibleInReflectionCaptures(IsVisibleInReflectionCaptures()) .VisibleInRealTimeSkyCaptures(IsVisibleInRealTimeSkyCaptures()) .VisibleInRayTracing(IsVisibleInRayTracing()) .VisibleInLumenScene(IsVisibleInLumenScene() || IsLandscapeNaniteProxy()) .VisibleInSceneCaptureOnly(IsVisibleInSceneCaptureOnly()) .HiddenInSceneCapture(IsHiddenInSceneCapture()) .ForceHidden(IsForceHidden()) .PrimitiveComponentId(GetPrimitiveComponentId().PrimIDValue) .EditorColors(GetWireframeColor(), GetPrimitiveColor()) .SplineMesh(IsSplineMesh()) .SkinnedMesh(IsSkinnedMesh()) .HasPixelAnimation(AnyMaterialHasPixelAnimation()) .RayTracingFarField(IsRayTracingFarField()) .RayTracingHasGroupId(GetRayTracingGroupId() != FPrimitiveSceneProxy::InvalidRayTracingGroupId) .MeshPaintTextureDescriptor(GetMeshPaintTextureDescriptor()) .MaterialCacheDescriptor(GetMaterialCacheDescriptor()) .IsFirstPerson(IsFirstPerson()) .EnableObjectWorldPositionFix(!HasInstanceDataBuffers() && GEnableObjectWorldPositionFix) .AnimationMinScreenSize(GetAnimationMinScreenSize())
848 Если (IsNaniteMesh())
850   Объявляет — const Nanite::FSceneProxyBase* NaniteProxy = static_cast<const Nanite::FSceneProxyBase*>(this);
852   Объявляет — Nanite::FResourcePrimitiveInfo NaniteResourcePrimitiveInfo = NaniteProxy->GetResourcePrimitiveInfo();
853   Объявляет — uint32 NaniteFilterFlags = uint32(NaniteProxy->GetFilterFlags());
854   Объявляет — uint32 NaniteRayTracingDataOffset = NaniteProxy->GetRayTracingDataOffset();
855   Объявляет — bool bReverseCulling = NaniteProxy->IsCullingReversedByComponent();
856   Объявляет — float PixelProgrammableDistance = NaniteProxy->GetPixelProgrammableDistance();
857   Объявляет — float MaterialDisplacementFadeOutSize = NaniteProxy->GetMaterialDisplacementFadeOutSize();
859   Вызывает Builder.NaniteResourceID(NaniteResourcePrimitiveInfo.ResourceID) .NaniteHierarchyOffset(NaniteResourcePrimitiveInfo.HierarchyOffset) .NaniteAssemblyInfo(NaniteResourcePrimitiveInfo.AssemblyTransformOffset, NaniteResourcePrimitiveInfo.AssemblyTransformCount) .NaniteFilterFlags(NaniteFilterFlags) .NaniteRayTracingDataOffset(NaniteRayTracingDataOffset) .ReverseCulling(bReverseCulling) .PixelProgrammableDistance(PixelProgrammableDistance) .MaterialDisplacementFadeOutSize(MaterialDisplacementFadeOutSize) .HasPerClusterDisplacementFallbackRaster(NaniteProxy->HasPerClusterDisplacementFallbackRaster())
871 Объявляет — FVector2f InstanceDrawDistanceMinMax;
872 Если (GetInstanceDrawDistanceMinMax(InstanceDrawDistanceMinMax))
874   Вызывает Builder.InstanceDrawDistance(InstanceDrawDistanceMinMax)
878 Объявляет — FVector2f InstancingFadeOutParams = FVector2f::ZeroVector;
879 Вызывает GetInstancingFadeOutParams(InstancingFadeOutParams)
880 Вызывает Builder.InstancingFadeOutParams(InstancingFadeOutParams)
882 Объявляет — float WPODisableDistance;
883 Если (GetInstanceWorldPositionOffsetDisableDistance(WPODisableDistance))
885   Вызывает Builder.InstanceWorldPositionOffsetDisableDistance(WPODisableDistance)
888 Если (HasInstanceDataBuffers())
890   Объявляет — const FInstanceSceneDataBuffers* InstanceSceneDataBuffers = GetInstanceSceneDataBuffers();
891   Если (GetInstanceDataHeader().NumInstances > 0)
894     Вызывает Builder.InstanceLocalBounds(InstanceSceneDataBuffers->GetInstanceLocalBounds(0))
898 Если (ShouldRenderCustomDepth())
900   Вызывает Builder.CustomDepthStencil(GetCustomDepthStencilValue(), GetStencilWriteMask())
```

<a id="sym-1347271"></a>

## FPrimitiveSceneProxy::SetTransform

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 904 · function

```
void FPrimitiveSceneProxy::SetTransform(FRHICommandListBase & RHICmdList,const FMatrix & InLocalToWorld,const FBoxSphereBounds & InBounds,const FBoxSphereBounds & InLocalBounds,FVector InActorPosition)
```

AST · строки 904–926

```
907 Записывает в LocalToWorld значение InLocalToWorld
908 Записывает в bIsLocalToWorldDeterminantNegative значение LocalToWorld.Determinant() < 0.0f
912 Объявляет — const float PadAmount = GetAbsMaxDisplacement();
913 Записывает в Bounds значение PadBounds(InBounds, PadAmount)
914 Записывает в LocalBounds значение PadLocalBounds(InLocalBounds, LocalToWorld, PadAmount)
915 Записывает в ActorPosition значение InActorPosition
918 Если (PrimitiveSceneInfo)
920   Записывает в PrimitiveSceneInfo->bNeedsCachedReflectionCaptureUpdate значение true
921   Вызывает Scene->RequestUniformBufferUpdate(*PrimitiveSceneInfo)
925 Вызывает OnTransformChanged(RHICmdList)
```

<a id="sym-1347272"></a>

## FPrimitiveSceneProxy::UpdateInstances_RenderThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 928 · function

```
void FPrimitiveSceneProxy::UpdateInstances_RenderThread(FRHICommandListBase & RHICmdList,const FBoxSphereBounds & InBounds,const FBoxSphereBounds & InLocalBounds)
```

AST · строки 928–936

```
930 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FPrimitiveSceneProxy::UpdateInstances_RenderThread")
932 Записывает в Bounds значение InBounds
933 Записывает в LocalBounds значение InLocalBounds
935 Записывает в bAlwaysHasVelocity значение CVarVelocityForceOutput.GetValueOnAnyThread() || GetInstanceDataHeader().Flags.bHasPerInstanceDynamicData || GetInstanceDataHeader().Flags.bHasPerInstanceSkinningData
```

<a id="sym-1347273"></a>

## FPrimitiveSceneProxy::WouldSetTransformBeRedundant_AnyThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 938 · function

```
bool FPrimitiveSceneProxy::WouldSetTransformBeRedundant_AnyThread(const FMatrix & InLocalToWorld,const FBoxSphereBounds & InBounds,const FBoxSphereBounds & InLocalBounds,const FVector & InActorPosition) const
```

AST · строки 938–971

```
946 Если (ActorPosition != InActorPosition)
948   Возвращает false
953 Объявляет — const float PadAmount = GetAbsMaxDisplacement();
955 Если (LocalBounds != PadLocalBounds(InLocalBounds, InLocalToWorld, PadAmount))
957   Возвращает false
960 Если (Bounds != PadBounds(InBounds, PadAmount))
962   Возвращает false
965 Если (LocalToWorld != InLocalToWorld)
967   Возвращает false
970 Возвращает true
```

<a id="sym-1347274"></a>

## FPrimitiveSceneProxy::ApplyWorldOffset

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 973 · function

```
void FPrimitiveSceneProxy::ApplyWorldOffset(FRHICommandListBase & RHICmdList,FVector InOffset)
```

AST · строки 973–981

```
975 Объявляет — FBoxSphereBounds NewBounds = FBoxSphereBounds(Bounds.Origin + InOffset, Bounds.BoxExtent, Bounds.SphereRadius);
976 Объявляет — FBoxSphereBounds NewLocalBounds = LocalBounds;
977 Объявляет — FVector NewActorPosition = ActorPosition + InOffset;
978 Объявляет — FMatrix NewLocalToWorld = LocalToWorld.ConcatTranslation(InOffset);
980 Вызывает SetTransform(RHICmdList, NewLocalToWorld, NewBounds, NewLocalBounds, NewActorPosition)
```

<a id="sym-1347275"></a>

## FPrimitiveSceneProxy::ApplyLateUpdateTransform

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 983 · function

```
void FPrimitiveSceneProxy::ApplyLateUpdateTransform(FRHICommandListBase & RHICmdList,const FMatrix & LateUpdateTransform)
```

AST · строки 983–987

```
985 Объявляет — const FMatrix AdjustedLocalToWorld = LocalToWorld * LateUpdateTransform;
986 Вызывает SetTransform(RHICmdList, AdjustedLocalToWorld, Bounds, LocalBounds, ActorPosition)
```

<a id="sym-1347276"></a>

## FPrimitiveSceneProxy::UseSingleSampleShadowFromStationaryLights

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 989 · function

```
bool FPrimitiveSceneProxy::UseSingleSampleShadowFromStationaryLights() const
```

AST · строки 989–994

```
991 Возвращает bSingleSampleShadowFromStationaryLights || CVarForceSingleSampleShadowingFromStationary.GetValueOnRenderThread() != 0 || LightmapType == ELightmapType::ForceVolumetric
```

<a id="sym-1347277"></a>

## FPrimitiveSceneProxy::IsInstanceDataGPUOnly

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 996 · function

```
bool FPrimitiveSceneProxy::IsInstanceDataGPUOnly() const
```

AST · строки 996–999

```
998 Возвращает GetInstanceDataHeader().bInstanceDataIsGPUOnly
```

<a id="sym-1347278"></a>

## FPrimitiveSceneProxy::UseEditorCompositing

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1001 · function

```
bool FPrimitiveSceneProxy::UseEditorCompositing(const FSceneView * View) const
```

AST · строки 1001–1004

```
1003 Возвращает GIsEditor && bUseEditorCompositing && !View->bIsGameView
```

<a id="sym-1347279"></a>

## FPrimitiveSceneProxy::SetDebugMassData

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1007 · function

```
void FPrimitiveSceneProxy::SetDebugMassData(const TArray<FDebugMassData> & InDebugMassData)
```

Выполняет присваивание DebugMassData из InDebugMassData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1007–1010

```
1009 Записывает в DebugMassData значение InDebugMassData
```

<a id="sym-1347280"></a>

## FPrimitiveSceneProxy::SetSelection_RenderThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1017 · function

```
void FPrimitiveSceneProxy::SetSelection_RenderThread(const bool bInParentSelected,const bool bInIndividuallySelected)
```

AST · строки 1017–1038

```
1019 Вызывает check(IsInParallelRenderingThread())
1021 Объявляет — const bool bWasSelected = IsSelected();
1022 Записывает в bParentSelected значение bInParentSelected
1023 Записывает в bIndividuallySelected значение bInIndividuallySelected
1024 Объявляет — const bool bIsSelected = IsSelected();
1026 Если (bWantsEditorEffects == true)
1028   Вызывает GetScene().UpdatePrimitiveSelectedState_RenderThread(GetPrimitiveSceneInfo(), true)
1029   Завершает вызов без значения
1033 Если ((bWasSelected && !bIsSelected) || (bIsSelected && !bWasSelected))
1036   Вызывает GetScene().UpdatePrimitiveSelectedState_RenderThread(GetPrimitiveSceneInfo(), bIsSelected)
```

<a id="sym-1347281"></a>

## FPrimitiveSceneProxy::SetSelection_GameThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1045 · function

```
void FPrimitiveSceneProxy::SetSelection_GameThread(const bool bInParentSelected,const bool bInIndividuallySelected)
```

AST · строки 1045–1056

```
1047 Вызывает check(IsInParallelGameThread() || IsInGameThread())
1050 Объявляет — FPrimitiveSceneProxy* PrimitiveSceneProxy = this;
1051 Вызывает ENQUEUE_RENDER_COMMAND(SetNewSelection)( [PrimitiveSceneProxy, bInParentSelected, bInIndividuallySelected](FRHICommandListImmediate& RHICmdList) { PrimitiveSceneProxy->SetSelection_RenderThread(bInParentSelected, bInIndividuallySelected); })
```

<a id="sym-1347282"></a>

## FPrimitiveSceneProxy::SetSelection_GameThread::__anon780311a10502

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1053 · function

```
FPrimitiveSceneProxy::SetSelection_GameThread::__anon780311a10502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1053–1055

```
1052 Захват лямбды — [PrimitiveSceneProxy, bInParentSelected, bInIndividuallySelected]
1054 Вызывает PrimitiveSceneProxy->SetSelection_RenderThread(bInParentSelected, bInIndividuallySelected)
```

<a id="sym-1347283"></a>

## FPrimitiveSceneProxy::SetLevelInstanceEditingState_RenderThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1058 · function

```
void FPrimitiveSceneProxy::SetLevelInstanceEditingState_RenderThread(const bool bInEditingState)
```

AST · строки 1058–1062

```
1060 Вызывает check(IsInRenderingThread())
1061 Записывает в bLevelInstanceEditingState значение bInEditingState
```

<a id="sym-1347284"></a>

## FPrimitiveSceneProxy::SetLevelInstanceEditingState_GameThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1064 · function

```
void FPrimitiveSceneProxy::SetLevelInstanceEditingState_GameThread(const bool bInEditingState)
```

AST · строки 1064–1075

```
1066 Вызывает check(IsInGameThread())
1069 Объявляет — FPrimitiveSceneProxy* PrimitiveSceneProxy = this;
1070 Вызывает ENQUEUE_RENDER_COMMAND(SetNewLevelInstanceEditingState)( [PrimitiveSceneProxy, bInEditingState](FRHICommandListImmediate& RHICmdList) { PrimitiveSceneProxy->SetLevelInstanceEditingState_RenderThread(bInEditingState); })
```

<a id="sym-1347285"></a>

## FPrimitiveSceneProxy::SetLevelInstanceEditingState_GameThread::__anon780311a10602

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1072 · function

```
FPrimitiveSceneProxy::SetLevelInstanceEditingState_GameThread::__anon780311a10602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1072–1074

```
1071 Захват лямбды — [PrimitiveSceneProxy, bInEditingState]
1073 Вызывает PrimitiveSceneProxy->SetLevelInstanceEditingState_RenderThread(bInEditingState)
```

<a id="sym-1347286"></a>

## FPrimitiveSceneProxy::SetCustomDepthEnabled_GameThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1082 · function

```
void FPrimitiveSceneProxy::SetCustomDepthEnabled_GameThread(const bool bInRenderCustomDepth)
```

AST · строки 1082–1091

```
1084 Вызывает check(IsInGameThread())
1086 Вызывает ENQUEUE_RENDER_COMMAND(FSetCustomDepthEnabled)( [this, bInRenderCustomDepth](FRHICommandList& RHICmdList) { this->SetCustomDepthEnabled_RenderThread(bInRenderCustomDepth); })
```

<a id="sym-1347287"></a>

## FPrimitiveSceneProxy::SetCustomDepthEnabled_GameThread::__anon780311a10702

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1088 · function

```
FPrimitiveSceneProxy::SetCustomDepthEnabled_GameThread::__anon780311a10702(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1088–1090

```
1087 Захват лямбды — [this, bInRenderCustomDepth]
1089 Вызывает this->SetCustomDepthEnabled_RenderThread(bInRenderCustomDepth)
```

<a id="sym-1347288"></a>

## FPrimitiveSceneProxy::SetCustomDepthEnabled_RenderThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1098 · function

```
void FPrimitiveSceneProxy::SetCustomDepthEnabled_RenderThread(const bool bInRenderCustomDepth)
```

AST · строки 1098–1117

```
1100 Вызывает check(IsInRenderingThread())
1101 Если (bRenderCustomDepth != bInRenderCustomDepth)
1103   Записывает в bRenderCustomDepth значение bInRenderCustomDepth
1105   Если (PrimitiveSceneInfo)
1107     Вызывает Scene->RequestUniformBufferUpdate(*PrimitiveSceneInfo)
1109     Если (IsNaniteMesh())
1113       Вызывает Scene->RefreshNaniteRasterBins(*PrimitiveSceneInfo)
```

<a id="sym-1347289"></a>

## FPrimitiveSceneProxy::SetIsDrawn_RenderThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1124 · function

```
void FPrimitiveSceneProxy::SetIsDrawn_RenderThread(bool bIsDrawn)
```

AST · строки 1124–1139

```
1126 Вызывает check(IsInRenderingThread())
1128 Если ((DrawInGame != DrawInEditor) || (DrawInGame != bIsDrawn))
1130   Записывает в DrawInGame значение bIsDrawn
1131   Записывает в DrawInEditor значение bIsDrawn
1133   Если (PrimitiveSceneInfo)
1135     Вызывает Scene->RequestUniformBufferUpdate(*PrimitiveSceneInfo)
1136     Вызывает Scene->RequestGPUSceneUpdate(*PrimitiveSceneInfo, EPrimitiveDirtyState::ChangedOther)
```

<a id="sym-1347290"></a>

## FPrimitiveSceneProxy::SetCustomDepthStencilValue_GameThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1146 · function

```
void FPrimitiveSceneProxy::SetCustomDepthStencilValue_GameThread(const int32 InCustomDepthStencilValue)
```

AST · строки 1146–1155

```
1148 Вызывает check(IsInGameThread())
1150 Вызывает ENQUEUE_RENDER_COMMAND(FSetCustomDepthStencilValue)( [this, InCustomDepthStencilValue](FRHICommandList& RHICmdList) { this->SetCustomDepthStencilValue_RenderThread(InCustomDepthStencilValue); })
```

<a id="sym-1347291"></a>

## FPrimitiveSceneProxy::SetCustomDepthStencilValue_GameThread::__anon780311a10802

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1152 · function

```
FPrimitiveSceneProxy::SetCustomDepthStencilValue_GameThread::__anon780311a10802(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1152–1154

```
1151 Захват лямбды — [this, InCustomDepthStencilValue]
1153 Вызывает this->SetCustomDepthStencilValue_RenderThread(InCustomDepthStencilValue)
```

<a id="sym-1347292"></a>

## FPrimitiveSceneProxy::SetCustomDepthStencilValue_RenderThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1162 · function

```
void FPrimitiveSceneProxy::SetCustomDepthStencilValue_RenderThread(const int32 InCustomDepthStencilValue)
```

AST · строки 1162–1175

```
1164 Вызывает check(IsInRenderingThread())
1165 Если (CustomDepthStencilValue != InCustomDepthStencilValue)
1167   Записывает в CustomDepthStencilValue значение InCustomDepthStencilValue
1169   Если (PrimitiveSceneInfo)
1171     Вызывает Scene->RequestUniformBufferUpdate(*PrimitiveSceneInfo)
1172     Вызывает Scene->RequestGPUSceneUpdate(*PrimitiveSceneInfo, EPrimitiveDirtyState::ChangedOther)
```

<a id="sym-1347293"></a>

## FPrimitiveSceneProxy::SetDistanceFieldSelfShadowBias_RenderThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1177 · function

```
void FPrimitiveSceneProxy::SetDistanceFieldSelfShadowBias_RenderThread(float NewBias)
```

Выполняет присваивание DistanceFieldSelfShadowBias из NewBias. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1177–1180

```
1179 Записывает в DistanceFieldSelfShadowBias значение NewBias
```

<a id="sym-1347294"></a>

## FPrimitiveSceneProxy::SetDrawDistance_RenderThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1182 · function

```
void FPrimitiveSceneProxy::SetDrawDistance_RenderThread(float InMinDrawDistance,float InMaxDrawDistance,float InVirtualTextureMaxDrawDistance)
```

AST · строки 1182–1191

```
1184 Записывает в MinDrawDistance значение InMinDrawDistance
1185 Записывает в MaxDrawDistance значение InMaxDrawDistance > 0.0f ? InMaxDrawDistance : FLT_MAX
1187 Если (WritesVirtualTexture() && InVirtualTextureMaxDrawDistance > 0.f)
1189   Записывает в MaxDrawDistance значение FMath::Min(MaxDrawDistance, InVirtualTextureMaxDrawDistance)
```

<a id="sym-1347295"></a>

## FPrimitiveSceneProxy::GetPreSkinnedLocalBounds

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1193 · function

```
void FPrimitiveSceneProxy::GetPreSkinnedLocalBounds(FBoxSphereBounds & OutBounds) const
```

AST · строки 1193–1199

```
1198 Записывает в OutBounds значение PadLocalBounds(LocalBounds, GetLocalToWorld(), -GetAbsMaxDisplacement())
```

<a id="sym-1347296"></a>

## FPrimitiveSceneProxy::SetHovered_RenderThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1205 · function

```
void FPrimitiveSceneProxy::SetHovered_RenderThread(const bool bInHovered)
```

AST · строки 1205–1209

```
1207 Вызывает check(IsInRenderingThread())
1208 Записывает в bHovered значение bInHovered
```

<a id="sym-1347297"></a>

## FPrimitiveSceneProxy::SetHovered_GameThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1216 · function

```
void FPrimitiveSceneProxy::SetHovered_GameThread(const bool bInHovered)
```

AST · строки 1216–1227

```
1218 Вызывает check(IsInGameThread())
1221 Объявляет — FPrimitiveSceneProxy* PrimitiveSceneProxy = this;
1222 Вызывает ENQUEUE_RENDER_COMMAND(SetNewHovered)( [PrimitiveSceneProxy, bInHovered](FRHICommandListImmediate& RHICmdList) { PrimitiveSceneProxy->SetHovered_RenderThread(bInHovered); })
```

<a id="sym-1347298"></a>

## FPrimitiveSceneProxy::SetHovered_GameThread::__anon780311a10902

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1224 · function

```
FPrimitiveSceneProxy::SetHovered_GameThread::__anon780311a10902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1224–1226

```
1223 Захват лямбды — [PrimitiveSceneProxy, bInHovered]
1225 Вызывает PrimitiveSceneProxy->SetHovered_RenderThread(bInHovered)
```

<a id="sym-1347299"></a>

## FPrimitiveSceneProxy::SetLightingChannels_GameThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1229 · function

```
void FPrimitiveSceneProxy::SetLightingChannels_GameThread(FLightingChannels LightingChannels)
```

AST · строки 1229–1248

```
1231 Вызывает check(IsInGameThread())
1233 Объявляет — FPrimitiveSceneProxy* PrimitiveSceneProxy = this;
1234 Объявляет — const uint8 LocalLightingChannelMask = GetLightingChannelMaskForStruct(LightingChannels);
1235 Вызывает ENQUEUE_RENDER_COMMAND(SetLightingChannelsCmd)( [PrimitiveSceneProxy, LocalLightingChannelMask, Scene = Scene, PrimitiveSceneInfo = PrimitiveSceneInfo](FRHICommandListImmediate& RHICmdList) { PrimitiveSceneProxy->LightingChannelMask = LocalLightingChannelMask; Scene->UpdateCachedRayTracingState(PrimitiveSceneProxy, EPrimitiveDirtyRayTracingState::Default | EPrimitiveDirtyRayTracingState::LightingChannelMask); if (PrimitiveSceneInfo) { Scene->RequestUniformBufferUpdate(*PrimitiveSceneInfo); Scene->RequestGPUSceneUpdate(*PrimitiveSceneInfo, EPrimitiveDirtyState::ChangedOther); } })
```

<a id="sym-1347300"></a>

## FPrimitiveSceneProxy::SetLightingChannels_GameThread::__anon780311a10a02

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1237 · function

```
FPrimitiveSceneProxy::SetLightingChannels_GameThread::__anon780311a10a02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1237–1247

```
1236 Захват лямбды — [PrimitiveSceneProxy, LocalLightingChannelMask, Scene = Scene, PrimitiveSceneInfo = PrimitiveSceneInfo]
1238 Записывает в PrimitiveSceneProxy->LightingChannelMask значение LocalLightingChannelMask
1240 Вызывает Scene->UpdateCachedRayTracingState(PrimitiveSceneProxy, EPrimitiveDirtyRayTracingState::Default | EPrimitiveDirtyRayTracingState::LightingChannelMask)
1242 Если (PrimitiveSceneInfo)
1244   Вызывает Scene->RequestUniformBufferUpdate(*PrimitiveSceneInfo)
1245   Вызывает Scene->RequestGPUSceneUpdate(*PrimitiveSceneInfo, EPrimitiveDirtyState::ChangedOther)
```

<a id="sym-1347301"></a>

## FPrimitiveSceneProxy::PadInstanceLocalBounds

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1250 · function

```
FRenderBounds FPrimitiveSceneProxy::PadInstanceLocalBounds(const FRenderBounds & InBounds)
```

AST · строки 1250–1254

```
1253 Возвращает PadLocalRenderBounds(InBounds, GetLocalToWorld(), GetAbsMaxDisplacement())
```

<a id="sym-1347302"></a>

## FPrimitiveSceneProxy::FDebugMassData::DrawDebugMass

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1257 · function

```
void FPrimitiveSceneProxy::FDebugMassData::DrawDebugMass(class FPrimitiveDrawInterface * PDI,const FTransform & ElemTM) const
```

Границы Ctags · строки 1257–1283

```
1259 Объявляет — const FQuat MassOrientationToWorld = ElemTM.GetRotation() * LocalTensorOrientation;
1260 Объявляет — const FVector COMWorldPosition = ElemTM.TransformPosition(LocalCenterOfMass);
1262 Объявляет — const float Size = 15.f;
1263 Объявляет — const FVector XAxis = MassOrientationToWorld * FVector(1.f, 0.f, 0.f);
1264 Объявляет — const FVector YAxis = MassOrientationToWorld * FVector(0.f, 1.f, 0.f);
1265 Объявляет — const FVector ZAxis = MassOrientationToWorld * FVector(0.f, 0.f, 1.f);
1267 Вызывает DrawCircle(PDI, COMWorldPosition, XAxis, YAxis, FColor(255, 255, 100), Size, 25, SDPG_World)
1268 Вызывает DrawCircle(PDI, COMWorldPosition, ZAxis, YAxis, FColor(255, 255, 100), Size, 25, SDPG_World)
1270 Объявляет — const float InertiaSize = FMath::Max(MassSpaceInertiaTensor.Size(), UE_KINDA_SMALL_NUMBER);
1271 Объявляет — const float XSize = Size * MassSpaceInertiaTensor.X / InertiaSize;
1272 Объявляет — const float YSize = Size * MassSpaceInertiaTensor.Y / InertiaSize;
1273 Объявляет — const float ZSize = Size * MassSpaceInertiaTensor.Z / InertiaSize;
1275 Объявляет — const float Thickness = 2.f * FMath::Sqrt(3.f);
1276 Объявляет — const float XThickness = Thickness * MassSpaceInertiaTensor.X / InertiaSize;
1277 Объявляет — const float YThickness = Thickness * MassSpaceInertiaTensor.Y / InertiaSize;
1278 Объявляет — const float ZThickness = Thickness * MassSpaceInertiaTensor.Z / InertiaSize;
1280 Вызывает PDI->DrawLine(COMWorldPosition + XAxis * Size, COMWorldPosition - Size * XAxis, FColor(255, 0, 0), SDPG_World, XThickness)
1281 Вызывает PDI->DrawLine(COMWorldPosition + YAxis * Size, COMWorldPosition - Size * YAxis, FColor(0, 255, 0), SDPG_World, YThickness)
1282 Вызывает PDI->DrawLine(COMWorldPosition + ZAxis * Size, COMWorldPosition - Size * ZAxis, FColor(0, 0, 255), SDPG_World, ZThickness)
```

<a id="sym-1347303"></a>

## FPrimitiveSceneProxy::GetMaterialCacheDescriptor

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1286 · function

```
uint32 FPrimitiveSceneProxy::GetMaterialCacheDescriptor() const
```

AST · строки 1286–1290

```
1288 Вызывает ensureMsgf(!bSupportsMaterialCache || MaterialCacheDescriptor.TagOffset != UINT16_MAX, TEXT("Primitive writes to material cache with an unallocated descriptor"))
1289 Возвращает MaterialCacheDescriptor.Opaque
```

<a id="sym-1347304"></a>

## FPrimitiveSceneProxy::GetInstanceSceneDataBuffers

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1292 · function

```
const FInstanceSceneDataBuffers * FPrimitiveSceneProxy::GetInstanceSceneDataBuffers(EInstanceBufferAccessFlags AccessFlags) const
```

AST · строки 1292–1302

```
1294 Если (AccessFlags == EInstanceBufferAccessFlags::SynchronizeUpdateTask)
1296   Если (FInstanceDataUpdateTaskInfo *UpdateTaskInfo = GetInstanceDataUpdateTaskInfo())
1298     Вызывает UpdateTaskInfo->WaitForUpdateCompletion()
1301 Возвращает InstanceSceneDataBuffersInternal
```

<a id="sym-1347305"></a>

## FPrimitiveSceneProxy::GetInstanceDataHeader

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1304 · function

```
FInstanceDataBufferHeader FPrimitiveSceneProxy::GetInstanceDataHeader() const
```

AST · строки 1304–1316

```
1306 Если (FInstanceDataUpdateTaskInfo *UpdateTaskInfo = GetInstanceDataUpdateTaskInfo())
1308   Возвращает UpdateTaskInfo->GetHeader()
1311 Если (InstanceSceneDataBuffersInternal)
1313   Возвращает InstanceSceneDataBuffersInternal->GetHeader()
1315 Возвращает FInstanceDataBufferHeader::SinglePrimitiveHeader
```

<a id="sym-1347306"></a>

## FPrimitiveSceneProxy::SetupInstanceSceneDataBuffers

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1318 · function

```
void FPrimitiveSceneProxy::SetupInstanceSceneDataBuffers(const FInstanceSceneDataBuffers * InInstanceSceneDataBuffers)
```

AST · строки 1318–1322

```
1320 Вызывает check(InstanceSceneDataBuffersInternal == nullptr)
1321 Записывает в InstanceSceneDataBuffersInternal значение InInstanceSceneDataBuffers
```

<a id="sym-1347307"></a>

## FPrimitiveSceneProxy::DrawInRuntimeVirtualTextureOnly

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1324 · function

```
bool FPrimitiveSceneProxy::DrawInRuntimeVirtualTextureOnly(bool bEditor) const
```

AST · строки 1324–1339

```
1326 Если (bVirtualTextureMainPassDrawAlways)
1328   Возвращает false
1330 Иначе
1330   Если (bVirtualTextureMainPassDrawNever)
1332     Возвращает true
1335 Объявляет — uint8 bHideMaskEditor, bHideMaskGame;
1336 Вызывает Scene->GetRuntimeVirtualTextureHidePrimitiveMask(bHideMaskEditor, bHideMaskGame)
1337 Объявляет — const uint8 bHideMask = bEditor ? bHideMaskEditor : bHideMaskGame;
1338 Возвращает bHideMask != 0
```

<a id="sym-1347308"></a>

## FPrimitiveSceneProxy::EnableGPUSceneSupportFlags

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1341 · function

```
void FPrimitiveSceneProxy::EnableGPUSceneSupportFlags()
```

AST · строки 1341–1351

```
1343 Объявляет — const EShaderPlatform ShaderPlatform = GetScene().GetShaderPlatform();
1344 Объявляет — const bool bUseGPUScene = UseGPUScene(ShaderPlatform);
1345 Объявляет — const bool bMobilePath = IsMobilePlatform(ShaderPlatform);
1348 Записывает в bVFRequiresPrimitiveUniformBuffer значение !bUseGPUScene
1350 Записывает в bSupportsGPUScene значение bMobilePath ? false : bUseGPUScene
```

<a id="sym-1347309"></a>

## FPrimitiveSceneProxy::SetHiddenEdViews_GameThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1356 · function

```
void FPrimitiveSceneProxy::SetHiddenEdViews_GameThread(uint64 InHiddenEditorViews)
```

AST · строки 1356–1366

```
1358 Вызывает check(IsInGameThread())
1360 Объявляет — FPrimitiveSceneProxy* PrimitiveSceneProxy = this;
1361 Вызывает ENQUEUE_RENDER_COMMAND(SetEditorVisibility)( [PrimitiveSceneProxy, InHiddenEditorViews](FRHICommandListImmediate& RHICmdList) { PrimitiveSceneProxy->SetHiddenEdViews_RenderThread(InHiddenEditorViews); })
```

<a id="sym-1347310"></a>

## FPrimitiveSceneProxy::SetHiddenEdViews_GameThread::__anon780311a10b02

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1363 · function

```
FPrimitiveSceneProxy::SetHiddenEdViews_GameThread::__anon780311a10b02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1363–1365

```
1362 Захват лямбды — [PrimitiveSceneProxy, InHiddenEditorViews]
1364 Вызывает PrimitiveSceneProxy->SetHiddenEdViews_RenderThread(InHiddenEditorViews)
```

<a id="sym-1347311"></a>

## FPrimitiveSceneProxy::SetHiddenEdViews_RenderThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1371 · function

```
void FPrimitiveSceneProxy::SetHiddenEdViews_RenderThread(uint64 InHiddenEditorViews)
```

AST · строки 1371–1377

```
1373 Ветка препроцессора — #if WITH_EDITOR
1374   Вызывает check(IsInRenderingThread())
1375   Записывает в HiddenEditorViews значение InHiddenEditorViews
```

<a id="sym-1347312"></a>

## FPrimitiveSceneProxy::SetIsBeingMovedByEditor_GameThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1380 · function

```
void FPrimitiveSceneProxy::SetIsBeingMovedByEditor_GameThread(bool bIsBeingMoved)
```

AST · строки 1380–1391

```
1382 Вызывает check(IsInGameThread())
1384 Объявляет — FPrimitiveSceneProxy* PrimitiveSceneProxy = this;
1385 Вызывает ENQUEUE_RENDER_COMMAND(SetIsBeingMovedByEditor)( [PrimitiveSceneProxy, bIsBeingMoved](FRHICommandListImmediate& RHICmdList) { PrimitiveSceneProxy->bIsBeingMovedByEditor = bIsBeingMoved; PrimitiveSceneProxy->GetScene().UpdatePrimitiveVelocityState_RenderThread(PrimitiveSceneProxy->GetPrimitiveSceneInfo(), bIsBeingMoved); })
```

<a id="sym-1347313"></a>

## FPrimitiveSceneProxy::SetIsBeingMovedByEditor_GameThread::__anon780311a10c02

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1387 · function

```
FPrimitiveSceneProxy::SetIsBeingMovedByEditor_GameThread::__anon780311a10c02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1387–1390

```
1386 Захват лямбды — [PrimitiveSceneProxy, bIsBeingMoved]
1388 Записывает в PrimitiveSceneProxy->bIsBeingMovedByEditor значение bIsBeingMoved
1389 Вызывает PrimitiveSceneProxy->GetScene().UpdatePrimitiveVelocityState_RenderThread(PrimitiveSceneProxy->GetPrimitiveSceneInfo(), bIsBeingMoved)
```

<a id="sym-1347314"></a>

## FPrimitiveSceneProxy::SetSelectionOverride_GameThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1393 · function

```
void FPrimitiveSceneProxy::SetSelectionOverride_GameThread(bool bForceSelection)
```

AST · строки 1393–1403

```
1395 Вызывает check(IsInGameThread())
1397 Вызывает ENQUEUE_RENDER_COMMAND(SetSelectionOutlineColorIndex)( [this, bForceSelection](FRHICommandListImmediate&) { bWantsEditorEffects = bForceSelection; SetSelection_RenderThread(bParentSelected, bIndividuallySelected); })
```

<a id="sym-1347315"></a>

## FPrimitiveSceneProxy::SetSelectionOverride_GameThread::__anon780311a10d02

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1399 · function

```
FPrimitiveSceneProxy::SetSelectionOverride_GameThread::__anon780311a10d02(FRHICommandListImmediate&)
```

Лямбда AST · строки 1399–1402

```
1398 Захват лямбды — [this, bForceSelection]
1400 Записывает в bWantsEditorEffects значение bForceSelection
1401 Вызывает SetSelection_RenderThread(bParentSelected, bIndividuallySelected)
```

<a id="sym-1347316"></a>

## FPrimitiveSceneProxy::SetSelectionOutlineColorIndex_GameThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1405 · function

```
void FPrimitiveSceneProxy::SetSelectionOutlineColorIndex_GameThread(uint8 ColorIndex)
```

AST · строки 1405–1417

```
1407 Вызывает check(IsInGameThread())
1408 Объявляет — constexpr int IndexBits = 3;
1409 Объявляет — constexpr int MaxIndex = (1 << IndexBits) - 1;
1410 Вызывает check(ColorIndex <= MaxIndex)
1412 Вызывает ENQUEUE_RENDER_COMMAND(SetSelectionOutlineColorIndex)( [this, ColorIndex](FRHICommandListImmediate&) { SelectionOutlineColorIndex = ColorIndex; })
```

<a id="sym-1347317"></a>

## FPrimitiveSceneProxy::SetSelectionOutlineColorIndex_GameThread::__anon780311a10e02

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1414 · function

```
FPrimitiveSceneProxy::SetSelectionOutlineColorIndex_GameThread::__anon780311a10e02(FRHICommandListImmediate&)
```

Лямбда AST · строки 1414–1416

```
1413 Захват лямбды — [this, ColorIndex]
1415 Записывает в SelectionOutlineColorIndex значение ColorIndex
```

<a id="sym-1347318"></a>

## FPrimitiveSceneProxy::SetOverlayColor_GameThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1419 · function

```
void FPrimitiveSceneProxy::SetOverlayColor_GameThread(FColor InOverlayColor)
```

AST · строки 1419–1428

```
1421 Вызывает check(IsInGameThread())
1423 Вызывает ENQUEUE_RENDER_COMMAND(SetSelectionOutlineColorIndex)( [this, InOverlayColor](FRHICommandListImmediate&) { OverlayColor = InOverlayColor; })
```

<a id="sym-1347319"></a>

## FPrimitiveSceneProxy::SetOverlayColor_GameThread::__anon780311a10f02

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1425 · function

```
FPrimitiveSceneProxy::SetOverlayColor_GameThread::__anon780311a10f02(FRHICommandListImmediate&)
```

Лямбда AST · строки 1425–1427

```
1424 Захват лямбды — [this, InOverlayColor]
1426 Записывает в OverlayColor значение InOverlayColor
```

<a id="sym-1347320"></a>

## FPrimitiveSceneProxy::SetPrimitiveColor_GameThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1432 · function

```
void FPrimitiveSceneProxy::SetPrimitiveColor_GameThread(const FLinearColor & InPrimitiveColor)
```

AST · строки 1432–1450

```
1434 Вызывает check(IsInGameThread())
1436 Вызывает ENQUEUE_RENDER_COMMAND(SetSelectionOutlineColorIndex)( [this, InPrimitiveColor](FRHICommandListImmediate&) { if (PrimitiveColor != InPrimitiveColor) { PrimitiveColor = InPrimitiveColor; if (PrimitiveSceneInfo) { Scene->RequestUniformBufferUpdate(*PrimitiveSceneInfo); Scene->RequestGPUSceneUpdate(*PrimitiveSceneInfo, EPrimitiveDirtyState::ChangedOther); } } })
```

<a id="sym-1347321"></a>

## FPrimitiveSceneProxy::SetPrimitiveColor_GameThread::__anon780311a11002

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1438 · function

```
FPrimitiveSceneProxy::SetPrimitiveColor_GameThread::__anon780311a11002(FRHICommandListImmediate&)
```

Лямбда AST · строки 1438–1449

```
1437 Захват лямбды — [this, InPrimitiveColor]
1439 Если (PrimitiveColor != InPrimitiveColor)
1441   Записывает в PrimitiveColor значение InPrimitiveColor
1443   Если (PrimitiveSceneInfo)
1445     Вызывает Scene->RequestUniformBufferUpdate(*PrimitiveSceneInfo)
1446     Вызывает Scene->RequestGPUSceneUpdate(*PrimitiveSceneInfo, EPrimitiveDirtyState::ChangedOther)
```

<a id="sym-1347322"></a>

## FPrimitiveSceneProxy::ResetSceneVelocity_GameThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1453 · function

```
void FPrimitiveSceneProxy::ResetSceneVelocity_GameThread()
```

AST · строки 1453–1463

```
1455 Вызывает check(IsInGameThread())
1457 Объявляет — FPrimitiveSceneProxy* PrimitiveSceneProxy = this;
1458 Вызывает ENQUEUE_RENDER_COMMAND(ResetSceneVelocity)( [PrimitiveSceneProxy](FRHICommandListImmediate& RHICmdList) { PrimitiveSceneProxy->GetScene().UpdatePrimitiveVelocityState_RenderThread(PrimitiveSceneProxy->GetPrimitiveSceneInfo(), false); })
```

<a id="sym-1347323"></a>

## FPrimitiveSceneProxy::ResetSceneVelocity_GameThread::__anon780311a11102

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1460 · function

```
FPrimitiveSceneProxy::ResetSceneVelocity_GameThread::__anon780311a11102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1460–1462

```
1459 Захват лямбды — [PrimitiveSceneProxy]
1461 Вызывает PrimitiveSceneProxy->GetScene().UpdatePrimitiveVelocityState_RenderThread(PrimitiveSceneProxy->GetPrimitiveSceneInfo(), false)
```

<a id="sym-1347324"></a>

## FPrimitiveSceneProxy::SetEvaluateWorldPositionOffset_GameThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1465 · function

```
void FPrimitiveSceneProxy::SetEvaluateWorldPositionOffset_GameThread(bool bEvaluate)
```

AST · строки 1465–1486

```
1467 Вызывает check(IsInGameThread())
1469 Объявляет — FPrimitiveSceneProxy* PrimitiveSceneProxy = this;
1470 Вызывает ENQUEUE_RENDER_COMMAND(SetEvaluateWorldPositionOffset) ([PrimitiveSceneProxy, bEvaluate, Scene = Scene, PrimitiveSceneInfo = PrimitiveSceneInfo](FRHICommandList& RHICmdList) { if (PrimitiveSceneProxy->bEvaluateWorldPositionOffset != bEvaluate) { PrimitiveSceneProxy->bEvaluateWorldPositionOffset = bEvaluate; if (PrimitiveSceneInfo) { Scene->RequestUniformBufferUpdate(*PrimitiveSceneInfo); Scene->RequestGPUSceneUpdate(*PrimitiveSceneInfo, EPrimitiveDirtyState::ChangedOther); } PrimitiveSceneProxy->OnEvaluateWorldPositionOffsetChanged_RenderThread(); } })
```

<a id="sym-1347325"></a>

## FPrimitiveSceneProxy::SetEvaluateWorldPositionOffset_GameThread::__anon780311a11202

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1472 · function

```
FPrimitiveSceneProxy::SetEvaluateWorldPositionOffset_GameThread::__anon780311a11202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1472–1485

```
1471 Захват лямбды — [PrimitiveSceneProxy, bEvaluate, Scene = Scene, PrimitiveSceneInfo = PrimitiveSceneInfo]
1473 Если (PrimitiveSceneProxy->bEvaluateWorldPositionOffset != bEvaluate)
1475   Записывает в PrimitiveSceneProxy->bEvaluateWorldPositionOffset значение bEvaluate
1477   Если (PrimitiveSceneInfo)
1479     Вызывает Scene->RequestUniformBufferUpdate(*PrimitiveSceneInfo)
1480     Вызывает Scene->RequestGPUSceneUpdate(*PrimitiveSceneInfo, EPrimitiveDirtyState::ChangedOther)
1483   Вызывает PrimitiveSceneProxy->OnEvaluateWorldPositionOffsetChanged_RenderThread()
```

<a id="sym-1347326"></a>

## FPrimitiveSceneProxy::GetDepthPriorityGroup

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1488 · function

```
ESceneDepthPriorityGroup FPrimitiveSceneProxy::GetDepthPriorityGroup(const FSceneView * View) const
```

AST · строки 1488–1493

```
1490 Возвращает (bUseViewOwnerDepthPriorityGroup && IsOwnedBy(View->ViewActor)) ? (ESceneDepthPriorityGroup)ViewOwnerDepthPriorityGroup : (ESceneDepthPriorityGroup)StaticDepthPriorityGroup
```

<a id="sym-1347327"></a>

## FPrimitiveSceneProxy::SetCollisionEnabled_GameThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1495 · function

```
void FPrimitiveSceneProxy::SetCollisionEnabled_GameThread(const bool bNewEnabled)
```

AST · строки 1495–1506

```
1497 Вызывает check(IsInGameThread())
1500 Объявляет — FPrimitiveSceneProxy* PrimSceneProxy = this;
1501 Вызывает ENQUEUE_RENDER_COMMAND(SetCollisionEnabled)( [PrimSceneProxy, bNewEnabled](FRHICommandListImmediate& RHICmdList) { PrimSceneProxy->SetCollisionEnabled_RenderThread(bNewEnabled); })
```

<a id="sym-1347328"></a>

## FPrimitiveSceneProxy::SetCollisionEnabled_GameThread::__anon780311a11302

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1503 · function

```
FPrimitiveSceneProxy::SetCollisionEnabled_GameThread::__anon780311a11302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1503–1505

```
1502 Захват лямбды — [PrimSceneProxy, bNewEnabled]
1504 Вызывает PrimSceneProxy->SetCollisionEnabled_RenderThread(bNewEnabled)
```

<a id="sym-1347329"></a>

## FPrimitiveSceneProxy::SetCollisionEnabled_RenderThread

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1508 · function

```
void FPrimitiveSceneProxy::SetCollisionEnabled_RenderThread(const bool bNewEnabled)
```

AST · строки 1508–1512

```
1510 Вызывает check(IsInRenderingThread())
1511 Записывает в bCollisionEnabled значение bNewEnabled
```

<a id="sym-1347330"></a>

## FPrimitiveSceneProxy::IsShown

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1515 · function

```
bool FPrimitiveSceneProxy::IsShown(const FSceneView * View) const
```

AST с фрагментами · строки 1515–1606

```
1518 Если (IsForceHidden())
1520   Возвращает false
1523 Ветка препроцессора — #if WITH_EDITOR
1525   Если (View->Family->EngineShowFlags.Game)
1527     Если (DrawInAnyEditMode)
1529       Возвращает false
1533   Если (bIsFoliage && !View->Family->EngineShowFlags.InstancedFoliage)
1535     Возвращает false
1539   Если (View->Family->EngineShowFlags.Editor)
1541     Если (!DrawInEditor)
1543       Возвращает false
1547     Если ((HiddenEditorViews & View->EditorViewBitflag) != 0)
1549       Возвращает false
1553     Объявляет — const bool bCollisionView = (View->Family->EngineShowFlags.CollisionVisibility || View->Family->EngineShowFlags.CollisionPawn);
1554     Если (bCollisionView && !IsCollisionEnabled())
1556       Возвращает false
1559     Если (DrawInRuntimeVirtualTextureOnly(true) && !View->bIsVirtualTexture && !View->Family->EngineShowFlags.VirtualTexturePrimitives && !IsSelected())
1561       Возвращает false
1564   Фрагмент с неоднозначным синтаксисом — else
1568 Если (!DrawInGame #if WITH_EDITOR || (!View->bIsGameView && View->Family->EngineShowFlags.Game && !DrawInEditor) // ..."G" mode in editor viewport. covers the case when the primitive must be rendered for the voxelization pass, but the user has chosen to hide the primitive from view. #endif )
1574   Возвращает false
1577 Если (DrawInRuntimeVirtualTextureOnly(false) && !View->bIsVirtualTexture)
1579   Возвращает false
1582 Объявляет — const bool bOwnersContain = View->ViewActor.IsPartOf(Owners);
1583 Если (bOnlyOwnerSee && !bOwnersContain)
1585   Возвращает false
1588 Если (bOwnerNoSee && bOwnersContain)
1590   Возвращает false
1594 Если (View->bIsSceneCapture)
1596   Если (IsHiddenInSceneCapture())
1597     Возвращает false
1599 Иначе
1601   Если (IsVisibleInSceneCaptureOnly())
1602     Возвращает false
1605 Возвращает true
```

<a id="sym-1347331"></a>

## FPrimitiveSceneProxy::IsShadowCast

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1609 · function

```
bool FPrimitiveSceneProxy::IsShadowCast(const FSceneView * View) const
```

AST · строки 1609–1689

```
1611 Вызывает check(PrimitiveSceneInfo)
1613 Если (!CastsStaticShadow() && !CastsDynamicShadow())
1615   Возвращает false
1618 Если (!CastsHiddenShadow())
1621   Если (!DrawInGame)
1623     Возвращает false
1626   Если (!View->HiddenPrimitives.IsEmpty() && View->HiddenPrimitives.Contains(PrimitiveComponentId))
1628     Возвращает false
1631   Если (View->ShowOnlyPrimitives.IsSet() && !View->ShowOnlyPrimitives->Contains(PrimitiveComponentId))
1633     Возвращает false
1636   Ветка препроцессора — #if WITH_EDITOR
1638     Если ( View->Family->EngineShowFlags.Editor )
1640       Если (!DrawInEditor)
1642         Возвращает false
1646       Если ((HiddenEditorViews & View->EditorViewBitflag) != 0)
1648         Возвращает false
1654   Если (IsForceHidden())
1656     Возвращает false
1659   Если (DrawInRuntimeVirtualTextureOnly(View->Family->EngineShowFlags.Editor) && !View->bIsVirtualTexture)
1661     Возвращает false
1666   Объявляет — const bool bOwnersContain = View->ViewActor.IsPartOf(Owners);
1667   Если (bOnlyOwnerSee && !bOwnersContain)
1669     Возвращает false
1672   Если (bOwnerNoSee && bOwnersContain)
1674     Возвращает false
1677   Если (View->bIsSceneCapture && IsHiddenInSceneCapture())
1679     Возвращает false
1683 Если (!View->bIsSceneCapture && IsVisibleInSceneCaptureOnly())
1685   Возвращает false
1688 Возвращает true
```

<a id="sym-1347332"></a>

## FPrimitiveSceneProxy::UpdateVisibleInLumenScene

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1691 · function

```
void FPrimitiveSceneProxy::UpdateVisibleInLumenScene()
```

AST · строки 1691–1735

```
1693 Объявляет — bool bLumenUsesHardwareRayTracing = false;
1694 Ветка препроцессора — #if RHI_RAYTRACING
1695   Объявляет — static const auto LumenUseHardwareRayTracingCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Lumen.HardwareRayTracing"));
1696   Объявляет — static const auto LumenUseFarFieldCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.LumenScene.FarField"));
1697   Объявляет — static const auto LumenUseFarFieldOcclusionOnlyCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.LumenScene.FarField.OcclusionOnly"));
1698   Записывает в bLumenUsesHardwareRayTracing значение IsRayTracingEnabled() && (GRHISupportsRayTracingShaders || GRHISupportsInlineRayTracing) && LumenUseHardwareRayTracingCVar->GetValueOnAnyThread() != 0
1703 Объявляет — bool bAffectsLumen = AffectsDynamicIndirectLighting();
1704 Объявляет — bool bCanBeTraced = false;
1705 Если (bLumenUsesHardwareRayTracing)
1707   Ветка препроцессора — #if RHI_RAYTRACING
1708     Если (IsRayTracingAllowed() && HasRayTracingRepresentation())
1710       Если ((IsVisibleInRayTracing() && (IsDrawnInGame() || AffectsIndirectLightingWhileHidden())) || (IsRayTracingFarField() && LumenUseFarFieldCVar->GetValueOnAnyThread() != 0))
1713         Записывает в bCanBeTraced значение true
1716       Если (IsRayTracingFarField() && LumenUseFarFieldOcclusionOnlyCVar->GetValueOnAnyThread() != 0)
1718         Записывает в bAffectsLumen значение false
1723 Иначе
1725   Если (DoesProjectSupportDistanceFields() && AffectsDistanceFieldLighting() && (SupportsDistanceFieldRepresentation() || SupportsHeightfieldRepresentation()))
1727     Если (IsDrawnInGame() || AffectsIndirectLightingWhileHidden())
1729       Записывает в bCanBeTraced значение true
1734 Записывает в bVisibleInLumenScene значение bAffectsLumen && bCanBeTraced
```

<a id="sym-1347333"></a>

## FPrimitiveSceneProxy::RenderBounds

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1737 · function

```
void FPrimitiveSceneProxy::RenderBounds(FPrimitiveDrawInterface * PDI,const FEngineShowFlags & EngineShowFlags,const FBoxSphereBounds & InBounds,bool bRenderInEditor) const
```

AST · строки 1737–1754

```
1743 Если (EngineShowFlags.Bounds && (EngineShowFlags.Game || bRenderInEditor))
1746   Объявляет — const ESceneDepthPriorityGroup DrawBoundsDPG = SDPG_World;
1747   Вызывает DrawWireBox(PDI,InBounds.GetBox(), FColor(72,72,255), DrawBoundsDPG)
1748   Вызывает DrawCircle(PDI, InBounds.Origin, FVector(1, 0, 0), FVector(0, 1, 0), FColor::Yellow, InBounds.SphereRadius, 32, DrawBoundsDPG)
1749   Вызывает DrawCircle(PDI, InBounds.Origin, FVector(1, 0, 0), FVector(0, 0, 1), FColor::Yellow, InBounds.SphereRadius, 32, DrawBoundsDPG)
1750   Вызывает DrawCircle(PDI, InBounds.Origin, FVector(0, 1, 0), FVector(0, 0, 1), FColor::Yellow, InBounds.SphereRadius, 32, DrawBoundsDPG)
1752   Вызывает DrawWireBox(PDI, GetLocalToWorld(), GetLocalBounds().GetBox(), FColor(255, 72, 72), DrawBoundsDPG)
```

<a id="sym-1347334"></a>

## FPrimitiveSceneProxy::VerifyUsedMaterial

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1756 · function

```
bool FPrimitiveSceneProxy::VerifyUsedMaterial(const FMaterialRenderProxy * MaterialRenderProxy) const
```

AST · строки 1756–1776

```
1759 Ветка препроцессора — #if WITH_EDITOR
1760   Если (bVerifyUsedMaterials)
1762     Объявляет — const UMaterialInterface* MaterialInterface = MaterialRenderProxy->GetMaterialInterface();
1764     Если (MaterialInterface && !UsedMaterialsForVerification.Contains(MaterialInterface) && MaterialInterface != UMaterial::GetDefaultMaterial(MD_Surface) && MaterialInterface != GEngine->NaniteHiddenSectionMaterial)
1770       Вызывает ensureMsgf(false, TEXT("PrimitiveComponent tried to render with Material %s, which was not present in the component's GetUsedMaterials results\n    Owner: %s, Resource: %s"), *MaterialInterface->GetName(), *GetOwnerName().ToString(), *GetResourceName().ToString())
1771       Возвращает false
1775 Возвращает true
```

<a id="sym-1347335"></a>

## FPrimitiveSceneProxy::DrawArc

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1778 · function

```
void FPrimitiveSceneProxy::DrawArc(FPrimitiveDrawInterface * PDI,const FVector & Start,const FVector & End,const float Height,const uint32 Segments,const FLinearColor & Color,uint8 DepthPriorityGroup,const float Thickness,const bool bScreenSpace)
```

AST · строки 1778–1807

```
1780 Если (Segments == 0)
1782   Завершает вызов без значения
1785 Объявляет — const float ARC_PTS_SCALE = 1.0f / (float)Segments;
1786 Объявляет — const float DepthBias = 0.0f;
1788 Объявляет — const float X0 = Start.X;
1789 Объявляет — const float Y0 = Start.Y;
1790 Объявляет — const float Z0 = Start.Z;
1791 Объявляет — const float Dx = End.X - X0;
1792 Объявляет — const float Dy = End.Y - Y0;
1793 Объявляет — const float Dz = End.Z - Z0;
1794 Объявляет — const float Length = FMath::Sqrt(Dx*Dx + Dy*Dy + Dz*Dz);
1795 Объявляет — float Px = X0, Py = Y0, Pz = Z0;
1796 Цикл — for (uint32 i = 1; i <= Segments; ++i)
1798   Объявляет — const float U = i * ARC_PTS_SCALE;
1799   Объявляет — const float X = X0 + Dx * U;
1800   Объявляет — const float Y = Y0 + Dy * U;
1801   Объявляет — const float Z = Z0 + Dz * U + (Length*Height) * (1-(U*2-1)*(U*2-1));
1803   Вызывает PDI->DrawLine( FVector(Px, Py, Pz), FVector(X, Y, Z), Color, SDPG_World, Thickness, DepthBias, bScreenSpace)
1805   Записывает в Px значение X
1805   Записывает в Py значение Y
1805   Записывает в Pz значение Z
```

<a id="sym-1347336"></a>

## FPrimitiveSceneProxy::DrawArrowHead

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1809 · function

```
void FPrimitiveSceneProxy::DrawArrowHead(FPrimitiveDrawInterface * PDI,const FVector & Tip,const FVector & Origin,const float Size,const FLinearColor & Color,uint8 DepthPriorityGroup,const float Thickness,const bool bScreenSpace)
```

AST · строки 1809–1817

```
1811 Объявляет — const FVector Forward = (Origin - Tip).GetUnsafeNormal();
1812 Объявляет — const FVector Right = FVector::CrossProduct(Forward, FVector::UpVector);
1813 Объявляет — const float HalfWidth = Size / 3.0f;
1814 Объявляет — const float DepthBias = 0.0f;
1815 Вызывает PDI->DrawLine(Tip, Tip + Forward * Size + Right * HalfWidth, Color, DepthPriorityGroup, Thickness, DepthBias, bScreenSpace)
1816 Вызывает PDI->DrawLine(Tip, Tip + Forward * Size - Right * HalfWidth, Color, DepthPriorityGroup, Thickness, DepthBias, bScreenSpace)
```

<a id="sym-1347337"></a>

## FPrimitiveSceneProxy::GetPrimitiveDistance

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1821 · function

```
bool FPrimitiveSceneProxy::GetPrimitiveDistance(int32 LODIndex,int32 SectionIndex,const FVector & ViewOrigin,float & PrimitiveDistance) const
```

AST · строки 1821–1844

```
1823 Объявляет — const bool bUseNewMetrics = CVarStreamingUseNewMetrics.GetValueOnRenderThread() != 0;
1825 Объявляет — const FBoxSphereBounds& PrimBounds = GetBounds();
1827 Объявляет — FVector ViewToObject = PrimBounds.Origin - ViewOrigin;
1829 Объявляет — float DistSqMinusRadiusSq = 0;
1830 Если (bUseNewMetrics)
1832   Записывает в ViewToObject значение ViewToObject.GetAbs()
1833   Объявляет — FVector BoxViewToObject = ViewToObject.ComponentMin(PrimBounds.BoxExtent);
1834   Записывает в DistSqMinusRadiusSq значение FVector::DistSquared(BoxViewToObject, ViewToObject)
1836 Иначе
1838   Объявляет — float Distance = ViewToObject.Size();
1839   Записывает в DistSqMinusRadiusSq значение FMath::Square(Distance) - FMath::Square(PrimBounds.SphereRadius)
1842 Записывает в PrimitiveDistance значение FMath::Sqrt(FMath::Max<float>(1.f, DistSqMinusRadiusSq))
1843 Возвращает true
```

<a id="sym-1347338"></a>

## FPrimitiveSceneProxy::GetMeshUVDensities

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1846 · function

```
bool FPrimitiveSceneProxy::GetMeshUVDensities(int32 LODIndex,int32 SectionIndex,FVector4 & WorldUVDensities) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1846–1849

```
1848 Возвращает false
```

<a id="sym-1347339"></a>

## FPrimitiveSceneProxy::GetMaterialTextureScales

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1851 · function

```
bool FPrimitiveSceneProxy::GetMaterialTextureScales(int32 LODIndex,int32 SectionIndex,const FMaterialRenderProxy * MaterialRenderProxy,FVector4f * OneOverScales,FIntVector4 * UVChannelIndices) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1851–1854

```
1853 Возвращает false
```

<a id="sym-1347340"></a>

## FPrimitiveSceneProxy::BoostPrecachedPSORequestsOnDraw

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1859 · function

```
void FPrimitiveSceneProxy::BoostPrecachedPSORequestsOnDraw()
```

AST · строки 1859–1866

```
1861 Если (!PSOPrecacheRequestsToBoostOnDraw.IsEmpty())
1863   Объявляет — TArray<FMaterialPSOPrecacheRequestID> LocalPSOPrecacheRequestsToBoostOnDraw = MoveTemp(PSOPrecacheRequestsToBoostOnDraw);
1864   Вызывает BoostPSOPriorityOnDraw(LocalPSOPrecacheRequestsToBoostOnDraw)
```

<a id="sym-1347341"></a>

## FPrimitiveSceneProxy::GetRayTracingPrimitiveFlags

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1870 · function

```
ERayTracingPrimitiveFlags FPrimitiveSceneProxy::GetRayTracingPrimitiveFlags()
```

AST · строки 1870–1945

```
1872 Если (!IsRayTracingRelevant())
1875   Возвращает ERayTracingPrimitiveFlags::UnsupportedProxyType
1878 Если (!HasRayTracingRepresentation())
1880   Возвращает ERayTracingPrimitiveFlags::Exclude
1887 Если (!(IsVisibleInRayTracing() && ShouldRenderInMainPass() && (IsDrawnInGame() || AffectsIndirectLightingWhileHidden() || CastsHiddenShadow())) && !IsRayTracingFarField())
1889   Возвращает ERayTracingPrimitiveFlags::Exclude
1892 Объявляет — static const auto RayTracingStaticMeshesCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.RayTracing.Geometry.StaticMeshes"));
1894 Если ((bIsStaticMesh || bIsNaniteMesh) && RayTracingStaticMeshesCVar && RayTracingStaticMeshesCVar->GetValueOnRenderThread() <= 0)
1896   Возвращает ERayTracingPrimitiveFlags::Exclude
1899 Объявляет — static const auto RayTracingSkeletalMeshesCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.RayTracing.Geometry.SkeletalMeshes"));
1901 Если (bSkinnedMesh && RayTracingSkeletalMeshesCVar && RayTracingSkeletalMeshesCVar->GetValueOnRenderThread() <= 0)
1903   Возвращает ERayTracingPrimitiveFlags::Exclude
1906 Объявляет — static const auto RayTracingHISMCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.RayTracing.Geometry.HierarchicalInstancedStaticMesh"));
1908 Если (bIsHierarchicalInstancedStaticMesh && RayTracingHISMCVar && RayTracingHISMCVar->GetValueOnRenderThread() <= 0)
1910   Возвращает ERayTracingPrimitiveFlags::Exclude
1913 Объявляет — static const auto RayTracingLandscapeGrassCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.RayTracing.Geometry.LandscapeGrass"));
1915 Если (bIsLandscapeGrass && RayTracingLandscapeGrassCVar && RayTracingLandscapeGrassCVar->GetValueOnRenderThread() <= 0)
1917   Возвращает ERayTracingPrimitiveFlags::Exclude
1920 Если (IsFirstPerson())
1923   Возвращает ERayTracingPrimitiveFlags::Exclude
1927 Объявляет — ERayTracingPrimitiveFlags ResultFlags = ERayTracingPrimitiveFlags::None;
1929 Если (IsRayTracingStaticRelevant())
1931   Обновляет ResultFlags операцией |= с ERayTracingPrimitiveFlags::ComputeLOD
1933 Иначе
1936   Обновляет ResultFlags операцией |= с ERayTracingPrimitiveFlags::Dynamic
1939 Если (IsRayTracingFarField())
1941   Обновляет ResultFlags операцией |= с ERayTracingPrimitiveFlags::FarField
1944 Возвращает ResultFlags
```

<a id="sym-1347342"></a>

## FPrimitiveSceneProxy::GetStaticRayTracingInstances

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1947 · function

```
void FPrimitiveSceneProxy::GetStaticRayTracingInstances(FStaticRayTracingInstances & OutRayTracingInstances)
```

AST · строки 1947–1957

```
1949 Ветка препроцессора — #if DO_CHECK
1950   Объявляет — ERayTracingPrimitiveFlags Flags = GetRayTracingPrimitiveFlags();
1952   Если (EnumHasAnyFlags(Flags, ERayTracingPrimitiveFlags::CacheInstances))
1954     Вызывает checkf(false, TEXT("Proxy classes returning ERayTracingPrimitiveFlags::CacheInstances must override GetStaticRayTracingInstances(...)"))
```

<a id="sym-1347343"></a>

## FPrimitiveSceneProxy::GetCachedRayTracingInstance

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1959 · function

```
ERayTracingPrimitiveFlags FPrimitiveSceneProxy::GetCachedRayTracingInstance(FRayTracingInstance & OutRayTracingInstance)
```

AST · строки 1959–1969

```
1961 Объявляет — ERayTracingPrimitiveFlags Flags = GetRayTracingPrimitiveFlags();
1962 Объявляет — FStaticRayTracingInstances StaticRayTracingInstances;
1963 Вызывает GetStaticRayTracingInstances(StaticRayTracingInstances)
1964 Если (StaticRayTracingInstances.LODs.Num() > 0 && StaticRayTracingInstances.LODs[0].Instances.Num() > 0)
1966   Записывает в OutRayTracingInstance значение StaticRayTracingInstances.LODs[0].Instances[0]
1968 Возвращает Flags
```

<a id="sym-1347344"></a>

## FPrimitiveSceneProxy::GetRayTracingProxyType

Source/Runtime/Engine/Private/PrimitiveSceneProxy.cpp, строка 1971 · function

```
ERayTracingProxyType FPrimitiveSceneProxy::GetRayTracingProxyType() const
```

AST · строки 1971–1995

```
1973 Объявляет — ERayTracingProxyType ProxyType = ERayTracingProxyType::None;
1974 Если (bIsStaticMesh || bIsNaniteMesh)
1976   Вызывает EnumAddFlags(ProxyType, ERayTracingProxyType::StaticMesh)
1978 Если (bIsHierarchicalInstancedStaticMesh)
1980   Вызывает EnumAddFlags(ProxyType, ERayTracingProxyType::HierarchicalInstancedStaticMesh)
1982 Если (bIsLandscapeGrass)
1984   Вызывает EnumAddFlags(ProxyType, ERayTracingProxyType::LandscapeGrass)
1986 Если (bSkinnedMesh)
1988   Вызывает EnumAddFlags(ProxyType, ERayTracingProxyType::SkeletalMesh)
1990 Если (bInstancedSkinnedMesh)
1992   Вызывает EnumAddFlags(ProxyType, ERayTracingProxyType::InstanceSkeletalMesh)
1994 Возвращает ProxyType
```

<a id="sym-1347345"></a>

## FPrimitiveSceneProxyDesc::FPrimitiveSceneProxyDesc

Source/Runtime/Engine/Private/PrimitiveSceneProxyDesc.cpp, строка 12 · function

```
FPrimitiveSceneProxyDesc::FPrimitiveSceneProxyDesc()
```

AST · строки 12–80

```
14 Записывает в CastShadow значение false
15 Записывает в bReceivesDecals значение true
16 Записывает в bOnlyOwnerSee значение false
17 Записывает в bOwnerNoSee значение false
18 Записывает в bLevelInstanceEditingState значение false
19 Записывает в bUseViewOwnerDepthPriorityGroup значение false
20 Записывает в bVisibleInReflectionCaptures значение true
21 Записывает в bVisibleInRealTimeSkyCaptures значение true
22 Записывает в bVisibleInRayTracing значение true
23 Записывает в bVisibleInReflections значение true
24 Записывает в bRenderInDepthPass значение true
25 Записывает в bRenderInMainPass значение true
26 Записывает в bTreatAsBackgroundForOcclusion значение false
27 Записывает в bCastDynamicShadow значение true
28 Записывает в bCastStaticShadow значение true
29 Записывает в bEmissiveLightSource значение false
30 Записывает в bAffectDynamicIndirectLighting значение true
31 Записывает в bAffectIndirectLightingWhileHidden значение false
32 Записывает в bAffectDistanceFieldLighting значение true
33 Записывает в bCastVolumetricTranslucentShadow значение false
34 Записывает в bCastContactShadow значение true
35 Записывает в bCastHiddenShadow значение false
36 Записывает в bCastShadowAsTwoSided значение false
37 Записывает в bSelfShadowOnly значение false
38 Записывает в bCastInsetShadow значение false
39 Записывает в bCastCinematicShadow значение false
40 Записывает в bCastFarShadow значение false
41 Записывает в bLightAttachmentsAsGroup значение false
42 Записывает в bSingleSampleShadowFromStationaryLights значение false
43 Записывает в bUseAsOccluder значение false
44 Записывает в bSelectable значение true
45 Записывает в bHasPerInstanceHitProxies значение false
46 Записывает в bUseEditorCompositing значение false
47 Записывает в bIsBeingMovedByEditor значение false
48 Записывает в bReceiveMobileCSMShadows значение true
49 Записывает в bRenderCustomDepth значение false
50 Записывает в bVisibleInSceneCaptureOnly значение false
51 Записывает в bHiddenInSceneCapture значение false
52 Записывает в bForceMipStreaming значение false
53 Записывает в bRayTracingFarField значение false
54 Записывает в bIsVisible значение true
55 Записывает в bIsVisibleEditor значение true
56 Записывает в bSelected значение false
57 Записывает в bIndividuallySelected значение false
58 Записывает в bCollisionEnabled значение false
59 Записывает в bIsHidden значение false
60 Записывает в bIsHiddenEd значение false
61 Записывает в bSupportsWorldPositionOffsetVelocity значение true
62 Записывает в bIsOwnerEditorOnly значение false
63 Записывает в bIsInstancedStaticMesh значение false
64 Записывает в bHoldout значение false
65 Записывает в bIsFirstPerson значение false
66 Записывает в bIsFirstPersonWorldSpaceRepresentation значение false
67 Записывает в bLumenHeightfield значение false
69 Записывает в bHasStaticLighting значение false
70 Записывает в bHasValidSettingsForStaticLighting значение false
71 Записывает в bIsPrecomputedLightingValid значение false
72 Записывает в bShadowIndirectOnly значение false
73 Записывает в bUsePSOPrecacheFallbackMaterial значение false
74 Записывает в bShouldRenderSelected значение false
75 Записывает в bWantsEditorEffects значение false
77 Ветка препроцессора — #if WITH_EDITOR
78   Записывает в bIsOwnedByFoliage значение false
```

<a id="sym-1347346"></a>

## FPrimitiveSceneProxyDesc::~FPrimitiveSceneProxyDesc

Source/Runtime/Engine/Private/PrimitiveSceneProxyDesc.cpp, строка 82 · prototype

```
FPrimitiveSceneProxyDesc::~FPrimitiveSceneProxyDesc()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1347347"></a>

## FPrimitiveSceneProxyDesc::InitializeFromPrimitiveComponent

Source/Runtime/Engine/Private/PrimitiveSceneProxyDesc.cpp, строка 84 · function

```
void FPrimitiveSceneProxyDesc::InitializeFromPrimitiveComponent(const UPrimitiveComponent * InComponent)
```

AST · строки 84–233

```
86 Записывает в CastShadow значение InComponent->CastShadow
87 Записывает в bReceivesDecals значение InComponent->bReceivesDecals
88 Записывает в bOnlyOwnerSee значение InComponent->bOnlyOwnerSee
89 Записывает в bOwnerNoSee значение InComponent->bOwnerNoSee
90 Записывает в bLevelInstanceEditingState значение InComponent->GetLevelInstanceEditingState()
91 Записывает в bUseViewOwnerDepthPriorityGroup значение InComponent->bUseViewOwnerDepthPriorityGroup
92 Записывает в bVisibleInReflectionCaptures значение InComponent->bVisibleInReflectionCaptures
93 Записывает в bVisibleInRealTimeSkyCaptures значение InComponent->bVisibleInRealTimeSkyCaptures
94 Записывает в bVisibleInRayTracing значение InComponent->bVisibleInRayTracing
95 Записывает в bVisibleInReflections значение InComponent->bVisibleInReflections
96 Записывает в bRenderInDepthPass значение InComponent->bRenderInDepthPass
97 Записывает в bRenderInMainPass значение InComponent->bRenderInMainPass
98 Записывает в bTreatAsBackgroundForOcclusion значение InComponent->bTreatAsBackgroundForOcclusion
99 Записывает в bCastDynamicShadow значение InComponent->bCastDynamicShadow
100 Записывает в bCastStaticShadow значение InComponent->bCastStaticShadow
101 Записывает в bEmissiveLightSource значение InComponent->bEmissiveLightSource
102 Записывает в bAffectDynamicIndirectLighting значение InComponent->bAffectDynamicIndirectLighting
103 Записывает в bAffectIndirectLightingWhileHidden значение InComponent->bAffectIndirectLightingWhileHidden
104 Записывает в bAffectDistanceFieldLighting значение InComponent->bAffectDistanceFieldLighting
105 Записывает в bCastVolumetricTranslucentShadow значение InComponent->bCastVolumetricTranslucentShadow
106 Записывает в bCastContactShadow значение InComponent->bCastContactShadow
107 Записывает в bCastHiddenShadow значение InComponent->bCastHiddenShadow
108 Записывает в bCastShadowAsTwoSided значение InComponent->bCastShadowAsTwoSided
109 Записывает в bSelfShadowOnly значение InComponent->bSelfShadowOnly
110 Записывает в bCastInsetShadow значение InComponent->bCastInsetShadow
111 Записывает в bCastCinematicShadow значение InComponent->bCastCinematicShadow
112 Записывает в bCastFarShadow значение InComponent->bCastFarShadow
113 Записывает в bLightAttachmentsAsGroup значение InComponent->bLightAttachmentsAsGroup
114 Записывает в bSingleSampleShadowFromStationaryLights значение InComponent->bSingleSampleShadowFromStationaryLights
115 Записывает в bUseAsOccluder значение InComponent->bUseAsOccluder
116 Записывает в bSelectable значение InComponent->bSelectable
117 Записывает в bHasPerInstanceHitProxies значение InComponent->bHasPerInstanceHitProxies
118 Записывает в bUseEditorCompositing значение InComponent->bUseEditorCompositing
119 Записывает в bIsBeingMovedByEditor значение InComponent->bIsBeingMovedByEditor
120 Записывает в bReceiveMobileCSMShadows значение InComponent->bReceiveMobileCSMShadows
121 Записывает в bRenderCustomDepth значение InComponent->bRenderCustomDepth
122 Записывает в bVisibleInSceneCaptureOnly значение InComponent->bVisibleInSceneCaptureOnly
123 Записывает в bHiddenInSceneCapture значение InComponent->bHiddenInSceneCapture
124 Записывает в bForceMipStreaming значение InComponent->bForceMipStreaming
125 Записывает в bRayTracingFarField значение InComponent->bRayTracingFarField
126 Записывает в bHoldout значение InComponent->bHoldout
127 Записывает в bWantsEditorEffects значение InComponent->bWantsEditorEffects
128 Записывает в bIsFirstPerson значение InComponent->FirstPersonPrimitiveType == EFirstPersonPrimitiveType::FirstPerson
129 Записывает в bIsFirstPersonWorldSpaceRepresentation значение InComponent->FirstPersonPrimitiveType == EFirstPersonPrimitiveType::WorldSpaceRepresentation
130 Записывает в bLumenHeightfield значение InComponent->bLumenHeightfield
132 Записывает в bIsVisible значение InComponent->IsVisible()
133 Записывает в bIsVisibleEditor значение InComponent->GetVisibleFlag()
134 Записывает в bSelected значение InComponent->IsSelected()
135 Записывает в bIndividuallySelected значение InComponent->IsComponentIndividuallySelected()
136 Записывает в bShouldRenderSelected значение InComponent->ShouldRenderSelected()
137 Записывает в bCollisionEnabled значение InComponent->IsCollisionEnabled()
139 Если (const AActor* ActorOwner = InComponent->GetOwner())
141   Записывает в bIsHidden значение ActorOwner->IsHidden()
142   Ветка препроцессора — #if WITH_EDITOR
143     Записывает в bIsHiddenEd значение ActorOwner->IsHiddenEd()
144     Записывает в bIsOwnedByFoliage значение FFoliageHelper::IsOwnedByFoliage(ActorOwner)
147   Если (bOnlyOwnerSee || bOwnerNoSee || bUseViewOwnerDepthPriorityGroup || bIsFirstPersonWorldSpaceRepresentation)
150     Цикл — for (const AActor* CurrentOwner = ActorOwner; CurrentOwner; CurrentOwner = CurrentOwner->GetOwner())
152       Вызывает ActorOwners.Add(CurrentOwner->GetUniqueID())
156     Вызывает UPrimitiveComponentUtilities::ForEachVisibilityOwner(InComponent, [this](TObjectPtr<const AActor> VisibilityOwner) { ActorOwners.Add(VisibilityOwner->GetUniqueID()); })
162   Записывает в bIsOwnerEditorOnly значение InComponent->GetOwner()->IsEditorOnly()
164 Записывает в bSupportsWorldPositionOffsetVelocity значение InComponent->SupportsWorldPositionOffsetVelocity()
165 Записывает в bIsInstancedStaticMesh значение Cast<UInstancedStaticMeshComponent>(InComponent) != nullptr
167 Записывает в Mobility значение InComponent->Mobility
167 Операция — ;
168 Записывает в TranslucencySortPriority значение InComponent->TranslucencySortPriority
169 Записывает в TranslucencySortDistanceOffset значение InComponent->TranslucencySortDistanceOffset
170 Записывает в LightmapType значение InComponent->GetLightmapType()
171 Записывает в ViewOwnerDepthPriorityGroup значение InComponent->ViewOwnerDepthPriorityGroup
172 Записывает в CustomDepthStencilValue значение InComponent->CustomDepthStencilValue
173 Записывает в CustomDepthStencilWriteMask значение InComponent->CustomDepthStencilWriteMask
174 Записывает в LightingChannels значение InComponent->LightingChannels
175 Записывает в RayTracingGroupCullingPriority значение InComponent->RayTracingGroupCullingPriority
176 Записывает в IndirectLightingCacheQuality значение InComponent->IndirectLightingCacheQuality
177 Записывает в ShadowCacheInvalidationBehavior значение InComponent->ShadowCacheInvalidationBehavior
178 Записывает в DepthPriorityGroup значение InComponent->GetStaticDepthPriorityGroup()
180 Записывает в VirtualTextureLodBias значение InComponent->VirtualTextureLodBias
181 Записывает в VirtualTextureCullMips значение InComponent->VirtualTextureCullMips
182 Записывает в VirtualTextureMinCoverage значение InComponent->VirtualTextureMinCoverage
183 Записывает в ComponentId значение InComponent->GetPrimitiveSceneId()
184 Записывает в VisibilityId значение InComponent->VisibilityId
185 Записывает в CachedMaxDrawDistance значение InComponent->CachedMaxDrawDistance
186 Записывает в MinDrawDistance значение InComponent->MinDrawDistance
187 Записывает в BoundsScale значение InComponent->BoundsScale
188 Записывает в RayTracingGroupId значение InComponent->GetRayTracingGroupId()
190 Записывает в bHasStaticLighting значение InComponent->HasStaticLighting()
191 Записывает в bHasValidSettingsForStaticLighting значение InComponent->HasValidSettingsForStaticLighting(false)
192 Записывает в bIsPrecomputedLightingValid значение InComponent->IsPrecomputedLightingValid()
193 Записывает в bShadowIndirectOnly значение InComponent->GetShadowIndirectOnly()
195 Записывает в Component значение const_cast<UPrimitiveComponent*>(InComponent)
196 Записывает в Owner значение InComponent->GetOwner()
198 Ветка препроцессора — #if !WITH_STATE_STREAM
199   Записывает в World значение InComponent->GetWorld()
202 Записывает в CustomPrimitiveData значение &InComponent->GetCustomPrimitiveData()
203 Записывает в Scene значение InComponent->GetScene()
204 Записывает в PrimitiveComponentInterface значение InComponent->GetPrimitiveComponentInterface()
206 Если (Scene)
208   Записывает в FeatureLevel значение Scene->GetFeatureLevel()
210 Иначе
212   Записывает в FeatureLevel значение ERHIFeatureLevel::Num
215 Ветка препроцессора — #if WITH_EDITOR
216   Записывает в HiddenEditorViews значение InComponent->GetHiddenEditorViews()
217   Записывает в OverlayColor значение InComponent->OverlayColor
220 Записывает в AdditionalStatObjectPtr значение InComponent->AdditionalStatObject()
221 Записывает в StatId значение AdditionalStatObjectPtr ? AdditionalStatObjectPtr->GetStatID(true) : InComponent->GetStatID(true)
223 Объявляет — TArray<URuntimeVirtualTexture*> const& VirtualTextures = InComponent->GetRuntimeVirtualTextures();
224 Записывает в RuntimeVirtualTextures значение MakeArrayView(const_cast<URuntimeVirtualTexture**>(VirtualTextures.GetData()), VirtualTextures.Num())
225 Записывает в VirtualTextureRenderPassType значение InComponent->GetVirtualTextureRenderPassType()
226 Записывает в VirtualTextureMainPassMaxDrawDistance значение InComponent->GetVirtualTextureMainPassMaxDrawDistance()
228 Вызывает SetPSOPrecacheComponentData(InComponent->GetPSOPrecacheComponentData())
230 Ветка препроцессора — #if MESH_DRAW_COMMAND_STATS
231   Записывает в MeshDrawCommandStatsCategory значение InComponent->GetMeshDrawCommandStatsCategory()
```

<a id="sym-1347348"></a>

## FPrimitiveSceneProxyDesc::InitializeFromPrimitiveComponent::__anonee50e7c00102

Source/Runtime/Engine/Private/PrimitiveSceneProxyDesc.cpp, строка 157 · function

```
FPrimitiveSceneProxyDesc::InitializeFromPrimitiveComponent::__anonee50e7c00102(TObjectPtr<const AActor> VisibilityOwner)
```

Лямбда AST · строки 157–159

```
156 Захват лямбды — [this]
158 Вызывает ActorOwners.Add(VisibilityOwner->GetUniqueID())
```

<a id="sym-1347349"></a>

## FPrimitiveSceneProxyDesc::GetUsedMaterials

Source/Runtime/Engine/Private/PrimitiveSceneProxyDesc.cpp, строка 235 · function

```
void FPrimitiveSceneProxyDesc::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

AST · строки 235–242

```
238 Объявляет — const UPrimitiveComponent* AsComponent = Cast<UPrimitiveComponent>(Component);
239 Вызывает check(AsComponent)
241 Возвращает AsComponent->GetUsedMaterials(OutMaterials, bGetDebugMaterials)
```

<a id="sym-1347350"></a>

## FPrimitiveSceneProxyDesc::SetPSOPrecacheComponentData

Source/Runtime/Engine/Private/PrimitiveSceneProxyDesc.cpp, строка 244 · function

```
void FPrimitiveSceneProxyDesc::SetPSOPrecacheComponentData(const FPSOPrecacheComponentData & PSOPrecacheComponentData)
```

AST · строки 244–254

```
246 Ветка препроцессора — #if UE_WITH_PSO_PRECACHING
247   Записывает в bUsePSOPrecacheFallbackMaterial значение PSOPrecacheComponentData.UsePSOPrecacheFallbackMaterial()
248   Вызывает check(!PSOPrecacheComponentData.UsePSOPrecacheFallbackMaterial() || !PSOPrecacheComponentData.GetMaterialPSOPrecacheRequestIDs().IsEmpty())
249   Если (ShouldBoostPSOPrecachePriorityOnDraw() && PSOPrecacheComponentData.IsPSOPrecaching())
251     Записывает в MaterialPSOPrecacheRequestIDsToBoostOnDraw значение PSOPrecacheComponentData.GetMaterialPSOPrecacheRequestIDs()
```

<a id="sym-1347351"></a>

## FPrimitiveUniformShaderParametersBuilder::InstanceDrawDistance

Source/Runtime/Engine/Private/PrimitiveUniformShaderParameters.cpp, строка 13 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::InstanceDrawDistance(FVector2f DistanceMinMax)
```

Границы Ctags · строки 13–19

```
15 Обновляет DistanceMinMax операцией *= с GetCachedScalabilityCVars().ViewDistanceScale
16 Записывает в Parameters.InstanceDrawDistanceMinMaxSquared значение FMath::Square(DistanceMinMax)
17 Записывает в bHasInstanceDrawDistanceCull значение true
18 Возвращает *this
```

<a id="sym-1347352"></a>

## FPrimitiveUniformShaderParametersBuilder::InstanceWorldPositionOffsetDisableDistance

Source/Runtime/Engine/Private/PrimitiveUniformShaderParameters.cpp, строка 21 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::InstanceWorldPositionOffsetDisableDistance(float WPODisableDistance)
```

Границы Ctags · строки 21–28

```
23 Обновляет WPODisableDistance операцией *= с GetCachedScalabilityCVars().ViewDistanceScale
24 Записывает в bHasWPODisableDistance значение true
25 Записывает в Parameters.InstanceWPODisableDistanceSquared значение WPODisableDistance * WPODisableDistance
27 Возвращает *this
```

<a id="sym-1347353"></a>

## FPrimitiveUniformShaderParametersBuilder::PixelProgrammableDistance

Source/Runtime/Engine/Private/PrimitiveUniformShaderParameters.cpp, строка 30 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::PixelProgrammableDistance(float PixelProgrammableDistance)
```

Границы Ctags · строки 30–36

```
32 Обновляет PixelProgrammableDistance операцией *= с GetCachedScalabilityCVars().ViewDistanceScale
33 Записывает в Parameters.PixelProgrammableDistanceSquared значение PixelProgrammableDistance * PixelProgrammableDistance
35 Возвращает *this
```

<a id="sym-1347354"></a>

## FPrimitiveUniformShaderParametersBuilder::NaniteAssemblyInfo

Source/Runtime/Engine/Private/PrimitiveUniformShaderParameters.cpp, строка 38 · function

```
FPrimitiveUniformShaderParametersBuilder & FPrimitiveUniformShaderParametersBuilder::NaniteAssemblyInfo(uint32 TransformOffset,uint32 TransformCount)
```

Границы Ctags · строки 38–45

```
40 Вызывает check(TransformCount < NANITE_HIERARCHY_MAX_ASSEMBLY_TRANSFORMS)
41 Записывает в Parameters.NaniteAssemblyTransformOffset значение TransformOffset
42 Записывает в Parameters.NaniteAssemblyTransformCount значение TransformCount
44 Возвращает *this
```

<a id="sym-1347355"></a>

## FSinglePrimitiveStructured::InitRHI

Source/Runtime/Engine/Private/PrimitiveUniformShaderParameters.cpp, строка 47 · function

```
void FSinglePrimitiveStructured::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 47–72

```
49 Вызывает SCOPED_LOADTIMER(FSinglePrimitiveStructuredBuffer_InitRHI)
52 Объявляет — const static FLazyName ClassName(TEXT("FSinglePrimitiveStructured"));
53 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("PrimitiveSceneDataTexture"), FPrimitiveSceneShaderData::DataStrideInFloat4s, 1, PF_A32B32G32R32F) .SetFlags(ETextureCreateFlags::ShaderResource | ETextureCreateFlags::UAV) .SetClassName(ClassName);
58 Записывает в PrimitiveSceneDataTextureRHI значение RHICmdList.CreateTexture(Desc)
59 Записывает в PrimitiveSceneDataTextureSRV значение RHICmdList.CreateShaderResourceView(PrimitiveSceneDataTextureRHI, FRHIViewDesc::CreateTextureSRV().SetDimensionFromTexture(PrimitiveSceneDataTextureRHI))
63 Объявляет — const FRHIBufferCreateDesc Desc = FRHIBufferCreateDesc::CreateStructured<FVector4f>(TEXT("SkyIrradianceEnvironmentMap"), 8) .AddUsage(BUF_Static | BUF_ShaderResource) .DetermineInitialState();
67 Записывает в SkyIrradianceEnvironmentMapRHI значение RHICmdList.CreateBuffer(Desc)
68 Записывает в SkyIrradianceEnvironmentMapSRV значение RHICmdList.CreateShaderResourceView(SkyIrradianceEnvironmentMapRHI, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(SkyIrradianceEnvironmentMapRHI))
71 Вызывает UploadToGPU(RHICmdList)
```

<a id="sym-1347356"></a>

## FSinglePrimitiveStructured::UploadToGPU

Source/Runtime/Engine/Private/PrimitiveUniformShaderParameters.cpp, строка 74 · function

```
void FSinglePrimitiveStructured::UploadToGPU(FRHICommandListBase & RHICmdList)
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-1347357"></a>

## FPrimitiveSceneShaderData::FPrimitiveSceneShaderData

Source/Runtime/Engine/Private/PrimitiveUniformShaderParameters.cpp, строка 80 · function

```
FPrimitiveSceneShaderData::FPrimitiveSceneShaderData(const FPrimitiveSceneProxy * RESTRICT Proxy)
```

AST · строки 80–84

```
81 Инициализирует — : Data(InPlace, NoInit)
83 Вызывает FPrimitiveSceneShaderData::BuildDataFromProxy(Proxy, Data.GetData())
```

<a id="sym-1347358"></a>

## FPrimitiveSceneShaderData::BuildDataFromProxy

Source/Runtime/Engine/Private/PrimitiveUniformShaderParameters.cpp, строка 86 · function

```
void FPrimitiveSceneShaderData::BuildDataFromProxy(const FPrimitiveSceneProxy * RESTRICT Proxy,FVector4f * RESTRICT OutData)
```

AST · строки 86–91

```
88 Объявляет — FPrimitiveUniformShaderParametersBuilder Builder = FPrimitiveUniformShaderParametersBuilder{};
89 Вызывает Proxy->BuildUniformShaderParameters(Builder)
90 Вызывает Setup(Builder.Build(), OutData)
```

<a id="sym-1347359"></a>

## FAsFloat::FAsFloat

Source/Runtime/Engine/Private/PrimitiveUniformShaderParameters.cpp, строка 98 · function

```
FAsFloat::FAsFloat(uint32 InValue)
```

Границы Ctags · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1347360"></a>

## FAsFloat::FAsFloat

Source/Runtime/Engine/Private/PrimitiveUniformShaderParameters.cpp, строка 99 · function

```
FAsFloat::FAsFloat(float InValue)
```

Границы Ctags · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1347361"></a>

## Store4

Source/Runtime/Engine/Private/PrimitiveUniformShaderParameters.cpp, строка 104 · function

```
void Store4(FVector4f * Data,int32 Offset,FAsFloat X,FAsFloat Y,FAsFloat Z,FAsFloat W)
```

AST · строки 104–108

```
106 Объявляет — VectorRegister4f VR = MakeVectorRegisterFloat(X.FloatValue, Y.FloatValue, Z.FloatValue, W.FloatValue);
107 Вызывает VectorStoreAligned(VR, &Data[Offset].X)
```

<a id="sym-1347362"></a>

## Store4

Source/Runtime/Engine/Private/PrimitiveUniformShaderParameters.cpp, строка 110 · function

```
void Store4(FVector4f * Data,int32 Offset,const FVector3f & XYZ,FAsFloat W)
```

Передаёт управление Store4 с аргументами Data, Offset, XYZ.X, XYZ.Y, XYZ.Z, W.FloatValue. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает Store4(Data, Offset, XYZ.X, XYZ.Y, XYZ.Z, W.FloatValue)
```

<a id="sym-1347363"></a>

## StoreTransposed

Source/Runtime/Engine/Private/PrimitiveUniformShaderParameters.cpp, строка 115 · function

```
void StoreTransposed(FVector4f * Data,int32 StartOffset,const FMatrix44f & Matrix)
```

AST · строки 115–120

```
117 Вызывает Store4(Data, StartOffset + 0, Matrix.M[0][0], Matrix.M[1][0], Matrix.M[2][0], Matrix.M[3][0])
118 Вызывает Store4(Data, StartOffset + 1, Matrix.M[0][1], Matrix.M[1][1], Matrix.M[2][1], Matrix.M[3][1])
119 Вызывает Store4(Data, StartOffset + 2, Matrix.M[0][2], Matrix.M[1][2], Matrix.M[2][2], Matrix.M[3][2])
```

<a id="sym-1347364"></a>

## FPrimitiveSceneShaderData::Setup

Source/Runtime/Engine/Private/PrimitiveUniformShaderParameters.cpp, строка 122 · function

```
void FPrimitiveSceneShaderData::Setup(const FPrimitiveUniformShaderParameters & PrimitiveUniformShaderParameters,FVector4f * RESTRICT OutData)
```

AST · строки 122–204

```
124 Операция — static_assert(NUM_LIGHTING_CHANNELS == 3, "The FPrimitiveSceneShaderData packing currently assumes a maximum of 3 lighting channels.");
128 Вызывает Store4(OutData, 0, PrimitiveUniformShaderParameters.Flags, PrimitiveUniformShaderParameters.InstanceSceneDataOffset, PrimitiveUniformShaderParameters.NumInstanceSceneDataEntries, (uint32)PrimitiveUniformShaderParameters.SingleCaptureIndex | ((PrimitiveUniformShaderParameters.VisibilityFlags & 0xFFFFu) << 16u))
134 Вызывает Store4(OutData, 1, PrimitiveUniformShaderParameters.PositionHigh.X, PrimitiveUniformShaderParameters.PositionHigh.Y, PrimitiveUniformShaderParameters.PositionHigh.Z, PrimitiveUniformShaderParameters.PrimitiveComponentId)
141 Вызывает StoreTransposed(OutData, 2, PrimitiveUniformShaderParameters.LocalToRelativeWorld)
142 Вызывает StoreTransposed(OutData, 5, PrimitiveUniformShaderParameters.RelativeWorldToLocal)
143 Вызывает StoreTransposed(OutData, 8, PrimitiveUniformShaderParameters.PreviousLocalToRelativeWorld)
144 Вызывает StoreTransposed(OutData, 11, PrimitiveUniformShaderParameters.PreviousRelativeWorldToLocal)
145 Вызывает StoreTransposed(OutData, 14, PrimitiveUniformShaderParameters.WorldToPreviousWorld)
148 Записывает в OutData[17] значение FVector4f(PrimitiveUniformShaderParameters.InvNonUniformScale, PrimitiveUniformShaderParameters.ObjectBoundsX)
149 Записывает в OutData[18] значение PrimitiveUniformShaderParameters.ObjectWorldPositionHighAndRadius
150 Записывает в OutData[19] значение FVector4f(PrimitiveUniformShaderParameters.ObjectWorldPositionLow, PrimitiveUniformShaderParameters.MinMaterialDisplacement)
151 Записывает в OutData[20] значение FVector4f(PrimitiveUniformShaderParameters.ActorWorldPositionHigh, PrimitiveUniformShaderParameters.MaxMaterialDisplacement)
153 Вызывает Store4(OutData, 21, PrimitiveUniformShaderParameters.ActorWorldPositionLow, PrimitiveUniformShaderParameters.LightmapUVIndex)
154 Вызывает Store4(OutData, 22, PrimitiveUniformShaderParameters.ObjectOrientation, PrimitiveUniformShaderParameters.LightmapDataIndex)
156 Записывает в OutData[23] значение PrimitiveUniformShaderParameters.NonUniformScale
158 Вызывает Store4(OutData, 24, PrimitiveUniformShaderParameters.PreSkinnedLocalBoundsMin, PrimitiveUniformShaderParameters.NaniteResourceID)
159 Вызывает Store4(OutData, 25, PrimitiveUniformShaderParameters.PreSkinnedLocalBoundsMax, PrimitiveUniformShaderParameters.NaniteHierarchyOffset)
161 Записывает в OutData[26] значение FVector4f(PrimitiveUniformShaderParameters.LocalObjectBoundsMin, PrimitiveUniformShaderParameters.ObjectBoundsY)
162 Записывает в OutData[27] значение FVector4f(PrimitiveUniformShaderParameters.LocalObjectBoundsMax, PrimitiveUniformShaderParameters.ObjectBoundsZ)
164 Вызывает Store4(OutData, 28, PrimitiveUniformShaderParameters.InstanceLocalBoundsCenter, PrimitiveUniformShaderParameters.InstancePayloadDataOffset)
165 Вызывает Store4(OutData, 29, PrimitiveUniformShaderParameters.InstanceLocalBoundsExtent, (PrimitiveUniformShaderParameters.InstancePayloadDataStride & 0x00FFFFFFu) | (PrimitiveUniformShaderParameters.InstancePayloadExtensionSize << 24u))
167 Вызывает Store4(OutData, 30, PrimitiveUniformShaderParameters.WireframeAndPrimitiveColor.X, PrimitiveUniformShaderParameters.WireframeAndPrimitiveColor.Y, PrimitiveUniformShaderParameters.PackedNaniteFlags, 0u /*unused*/ )
173 Вызывает Store4(OutData, 31, PrimitiveUniformShaderParameters.InstanceDrawDistanceMinMaxSquared.X, PrimitiveUniformShaderParameters.InstanceDrawDistanceMinMaxSquared.Y, PrimitiveUniformShaderParameters.InstanceWPODisableDistanceSquared, PrimitiveUniformShaderParameters.NaniteRayTracingDataOffset)
179 Вызывает Store4(OutData, 32, PrimitiveUniformShaderParameters.MaxWPOExtent, PrimitiveUniformShaderParameters.CustomStencilValueAndMask, PrimitiveUniformShaderParameters.PixelProgrammableDistanceSquared, PrimitiveUniformShaderParameters.MaterialDisplacementFadeOutSize)
185 Вызывает Store4(OutData, 33, PrimitiveUniformShaderParameters.MeshPaintTextureDescriptor.X, PrimitiveUniformShaderParameters.MeshPaintTextureDescriptor.Y, PrimitiveUniformShaderParameters.NaniteAssemblyTransformOffset, PrimitiveUniformShaderParameters.NaniteAssemblyTransformCount)
191 Вызывает Store4(OutData, 34, PrimitiveUniformShaderParameters.MaterialCacheDescriptor, // Note: AnimationMinScreenSize could be packed to fewer bits as it needs to represent values in the range 0-1, and special case -1. PrimitiveUniformShaderParameters.AnimationMinScreenSize, PrimitiveUniformShaderParameters.InstancingFadeOutParams.X, PrimitiveUniformShaderParameters.InstancingFadeOutParams.Y)
199 Объявляет — const int32 CustomPrimitiveDataStartIndex = 35;
200 Цикл — for (int32 DataIndex = 0; DataIndex < FCustomPrimitiveData::NumCustomPrimitiveDataFloat4s; ++DataIndex)
202   Записывает в OutData[CustomPrimitiveDataStartIndex + DataIndex] значение PrimitiveUniformShaderParameters.CustomPrimitiveData[DataIndex]
```

<a id="sym-1347365"></a>

## FPrimitiveSceneShaderData::Setup

Source/Runtime/Engine/Private/PrimitiveUniformShaderParameters.cpp, строка 206 · function

```
void FPrimitiveSceneShaderData::Setup(const FPrimitiveUniformShaderParameters & PrimitiveUniformShaderParameters)
```

AST · строки 206–209

```
208 Вызывает FPrimitiveSceneShaderData::Setup(PrimitiveUniformShaderParameters, Data.GetData())
```

<a id="sym-1347366"></a>

## CreatePrimitiveUniformBufferImmediate

Source/Runtime/Engine/Private/PrimitiveUniformShaderParameters.cpp, строка 211 · function

```
TUniformBufferRef<FPrimitiveUniformShaderParameters> CreatePrimitiveUniformBufferImmediate(const FMatrix & LocalToWorld,const FBoxSphereBounds & WorldBounds,const FBoxSphereBounds & LocalBounds,const FBoxSphereBounds & PreSkinnedLocalBounds,bool bReceivesDecals,bool bOutputVelocity)
```

AST · строки 211–234

```
220 Вызывает check(IsInRenderingThread())
221 Возвращает TUniformBufferRef<FPrimitiveUniformShaderParameters>::CreateUniformBufferImmediate( FPrimitiveUniformShaderParametersBuilder{} .Defaults() .LocalToWorld(LocalToWorld) .ActorWorldPosition(WorldBounds.Origin) .WorldBounds(WorldBounds) .LocalBounds(LocalBounds) .PreSkinnedLocalBounds(PreSkinnedLocalBounds) .ReceivesDecals(bReceivesDecals) .OutputVelocity(bOutputVelocity) .Build(), UniformBuffer_MultiFrame )
```

<a id="sym-1347367"></a>

## GetIdentityPrimitiveParameters

Source/Runtime/Engine/Private/PrimitiveUniformShaderParameters.cpp, строка 236 · function

```
FPrimitiveUniformShaderParameters GetIdentityPrimitiveParameters()
```

AST · строки 236–247

```
240 Возвращает FPrimitiveUniformShaderParametersBuilder{} .Defaults() .LocalToWorld(FMatrix(FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 1, 0), FPlane(0, 0, 0, 1))) .ActorWorldPosition(FVector(0.0, 0.0, 0.0)) .WorldBounds(FBoxSphereBounds(EForceInit::ForceInit)) .LocalBounds(FBoxSphereBounds(EForceInit::ForceInit)) .Build()
```

<a id="sym-1347368"></a>

## UE::LogObjectState

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 26 · function

```
void UE::LogObjectState(const UObject * Object,FOutputDevice * OutputDevice,bool bVerbose=false,const TCHAR * Preamble=TEXT (""))
```

AST · строки 26–63

```
28 Объявляет — TStringBuilder<32> NameBuilder;
29 Объявляет — TStringBuilder<32> ClassNameBuilder;
30 Объявляет — TStringBuilder<256> PathBuilder;
32 Если (Object)
34   Вызывает Object->GetFName().ToString(NameBuilder)
35   Вызывает Object->GetPathName(/*StopOuter*/nullptr, PathBuilder)
37 Иначе
39   Вызывает NameBuilder.Append(TEXT("<NULL>"))
40   Вызывает PathBuilder.Append(TEXT(""))
43 Объявляет — const UClass* ObjectClass = Object ? Object->GetClass() : nullptr;
44 Если (ObjectClass)
46   Вызывает ObjectClass->GetFName().ToString(ClassNameBuilder)
48 Иначе
50   Вызывает ClassNameBuilder.Append(TEXT("<NULL Class>"))
53 Вызывает OutputDevice->Logf(TEXT("%s'%.*s' [%.*s] (%.*s)"), Preamble, NameBuilder.Len(), NameBuilder.GetData(), ClassNameBuilder.Len(), ClassNameBuilder.GetData(), PathBuilder.Len(), PathBuilder.GetData())
56 Если (bVerbose)
58   Объявляет — EObjectFlags ObjectFlags = Object ? Object->GetFlags() : EObjectFlags::RF_NoFlags;
59   Вызывает OutputDevice->Logf(TEXT("\tFlags: %s"), *LexToString(ObjectFlags))
61   Вызывает OutputDevice->Logf(TEXT("\tAddress: 0x%p"), Object)
```

<a id="sym-1347369"></a>

## UE::PrintObjectsInOuter

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 65 · function

```
void UE::PrintObjectsInOuter(UObject * Object,EPrintObjectFlag Flags,FOutputDevice * InOutputDevice)
```

AST · строки 65–90

```
67 Объявляет — FOutputDevice* OutputDevice = InOutputDevice ? InOutputDevice : GLog;
68 Если (OutputDevice)
70   Если (Object)
72     Объявляет — TArray<UObject*> ChildObjects;
73     Вызывает GetObjectsWithOuter(Object, ChildObjects, EGetObjectsFlags::IncludeNestedObjects)
75     Объявляет — bool bVerbose = EnumHasAnyFlags(Flags, EPrintObjectFlag::Verbose);
77     Объявляет — FString Preamble = FString::Printf(TEXT("Printing %d object(s) under: "), ChildObjects.Num());
78     Вызывает LogObjectState(Object, OutputDevice, bVerbose, *Preamble)
80     Перебор — for (UObject* ChildObject : ChildObjects)
82       Вызывает LogObjectState(ChildObject, OutputDevice, bVerbose)
85   Иначе
87     Вызывает OutputDevice->Logf(TEXT("PrintObjectsInOuter: NULL object"))
```

<a id="sym-1347370"></a>

## UE::PrintObjectsWithName

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 92 · function

```
void UE::PrintObjectsWithName(const TCHAR * ObjectName,EPrintObjectFlag Flags,FOutputDevice * InOutputDevice)
```

AST · строки 92–123

```
94 Объявляет — FOutputDevice* OutputDevice = InOutputDevice ? InOutputDevice : GLog;
95 Если (OutputDevice)
97   Если (ObjectName)
99     Объявляет — TArray<UObject*> Objects;
100     Объявляет — bool bDidFindAny = StaticFindAllObjectsSafe(Objects, UObject::StaticClass(), ObjectName);
102     Если (bDidFindAny)
104       Вызывает OutputDevice->Logf(TEXT("Printing %d object(s) with name: '%s'"), Objects.Num(), ObjectName)
106       Объявляет — bool bVerbose = EnumHasAnyFlags(Flags, EPrintObjectFlag::Verbose);
108       Перебор — for (UObject* Object : Objects)
110         Вызывает LogObjectState(Object, OutputDevice, bVerbose)
113     Иначе
115       Вызывает OutputDevice->Logf(TEXT("PrintObjectsWithName: failed to find any objects with name: '%s'"), ObjectName)
118   Иначе
120     Вызывает OutputDevice->Logf(TEXT("PrintObjectsWithName: NULL object name"))
```

<a id="sym-1347371"></a>

## UE::PrintStructProperties

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 125 · function

```
void UE::PrintStructProperties(UStruct * Struct,void * StructData,EPrintObjectFlag Flags,FOutputDevice * InOutputDevice)
```

AST · строки 125–209

```
127 Объявляет — FOutputDevice* OutputDevice = InOutputDevice ? InOutputDevice : GLog;
128 Если (!OutputDevice)
130   Завершает вызов без значения
133 Если (!Struct)
135   Вызывает OutputDevice->Logf(TEXT("PrintStructProperties: NULL struct"))
137 Если (!StructData)
139   Вызывает OutputDevice->Logf(TEXT("PrintStructProperties: NULL StructData"))
142 Если (Struct && StructData)
144   Вызывает OutputDevice->Logf(TEXT("Printing properties for struct of type: '%s'"), *Struct->GetName())
147   Объявляет — TSet<TTuple<const FProperty*, void*>> VisitedPropOwners;
149   Объявляет — bool bIncludeinitializationState = EnumHasAnyFlags(Flags, EPrintObjectFlag::PropertyInitializationState);
151   Вызывает Struct->Visit(StructData, [&VisitedPropOwners, bIncludeinitializationState, OutputDevice](const FPropertyVisitorContext& Context)->EPropertyVisitorControlFlow { const FPropertyVisitorPath& PropertyPath = Context.Path; const FPropertyVisitorData& Data = Context.Data; const FProperty* Property = PropertyPath.Top().Property; void* Owner = Data.ParentStructData; TTuple<const FProperty*, void*> PropOwner(Property, Owner); if (!Property || VisitedPropOwners.Contains(PropOwner)) { return EPropertyVisitorControlFlow::StepOver; } const UStruct* OwnerType = PropertyPath.Top().ParentStructType; UObject* OwnerObject = nullptr; if (OwnerType && OwnerType->IsChildOf<UObject>()) { OwnerObject = static_cast<UObject*>(Owner); } void* PropData = Property->ContainerPtrToValuePtr<void>(Owner); FString PropValueAsString; Property->ExportText_Direct(PropValueAsString, PropData, PropData, OwnerObject, PPF_None); FString OwnerPath = OwnerObject ? OwnerObject->GetPathName() : FString(); FString InitializationStateText; if (bIncludeinitializationState) { #if WITH_EDITORONLY_DATA UE::FInitializedPropertyValueState InitializedState(OwnerType, Owner); if (InitializedState.IsTracking()) { bool bIsInitialized = !Property->HasAnyPropertyFlags(CPF_RequiredParm) || InitializedState.IsSet(Property); if (bIsInitialized) { InitializationStateText = TEXT(", (initialized)"); } else { InitializationStateText = TEXT(", (uninitialized)"); } } #endif } OutputDevice->Logf(TEXT("%s.%s: [%s] %s%s"), *OwnerPath, *Property->GetName(), *Property->GetClass()->GetName(), *PropValueAsString, *InitializationStateText); VisitedPropOwners.Add(PropOwner); return EPropertyVisitorControlFlow::StepOver; })
```

<a id="sym-1347372"></a>

## UE::PrintStructProperties::__anon1653156d0102

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 152 · function

```
EPropertyVisitorControlFlow UE::PrintStructProperties::__anon1653156d0102(const FPropertyVisitorContext& Context)
```

Лямбда AST · строки 152–207

```
151 Захват лямбды — [&VisitedPropOwners, bIncludeinitializationState, OutputDevice]
153 Объявляет — const FPropertyVisitorPath& PropertyPath = Context.Path;
154 Объявляет — const FPropertyVisitorData& Data = Context.Data;
155 Объявляет — const FProperty* Property = PropertyPath.Top().Property;
156 Объявляет — void* Owner = Data.ParentStructData;
157 Объявляет — TTuple<const FProperty*, void*> PropOwner(Property, Owner);
159 Если (!Property || VisitedPropOwners.Contains(PropOwner))
161   Возвращает EPropertyVisitorControlFlow::StepOver
164 Объявляет — const UStruct* OwnerType = PropertyPath.Top().ParentStructType;
166 Объявляет — UObject* OwnerObject = nullptr;
168 Если (OwnerType && OwnerType->IsChildOf<UObject>())
170   Записывает в OwnerObject значение static_cast<UObject*>(Owner)
173 Объявляет — void* PropData = Property->ContainerPtrToValuePtr<void>(Owner);
174 Объявляет — FString PropValueAsString;
175 Вызывает Property->ExportText_Direct(PropValueAsString, PropData, PropData, OwnerObject, PPF_None)
177 Объявляет — FString OwnerPath = OwnerObject ? OwnerObject->GetPathName() : FString();
179 Объявляет — FString InitializationStateText;
181 Если (bIncludeinitializationState)
183   Ветка препроцессора — #if WITH_EDITORONLY_DATA
184     Объявляет — UE::FInitializedPropertyValueState InitializedState(OwnerType, Owner);
186     Если (InitializedState.IsTracking())
188       Объявляет — bool bIsInitialized = !Property->HasAnyPropertyFlags(CPF_RequiredParm) || InitializedState.IsSet(Property);
190       Если (bIsInitialized)
192         Записывает в InitializationStateText значение TEXT(", (initialized)")
194       Иначе
196         Записывает в InitializationStateText значение TEXT(", (uninitialized)")
202 Вызывает OutputDevice->Logf(TEXT("%s.%s: [%s] %s%s"), *OwnerPath, *Property->GetName(), *Property->GetClass()->GetName(), *PropValueAsString, *InitializationStateText)
204 Вызывает VisitedPropOwners.Add(PropOwner)
206 Возвращает EPropertyVisitorControlFlow::StepOver
```

<a id="sym-1347373"></a>

## UE::PrintObjectProperties

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 211 · function

```
void UE::PrintObjectProperties(UObject * Object,EPrintObjectFlag Flags,FOutputDevice * InOutputDevice)
```

AST · строки 211–314

```
213 Объявляет — FOutputDevice* OutputDevice = InOutputDevice ? InOutputDevice : GLog;
214 Если (!OutputDevice)
216   Завершает вызов без значения
219 Если (Object)
221   Объявляет — bool bVerbose = EnumHasAnyFlags(Flags, EPrintObjectFlag::Verbose);
222   Объявляет — bool bIncludeInitializationState = EnumHasAnyFlags(Flags, EPrintObjectFlag::PropertyInitializationState);
223   Объявляет — bool bIncludePropertyAddresses = bVerbose;
225   Вызывает LogObjectState(Object, OutputDevice, bVerbose, TEXT("Printing properties of object "))
228   Объявляет — TSet<TTuple<const FProperty*, void*>> VisitedPropOwners;
230   Объявляет — FString ObjectPath = Object->GetPathName();
232   Вызывает Object->GetClass()->Visit(Object, [&VisitedPropOwners, Object, &ObjectPath, bIncludeInitializationState, bIncludePropertyAddresses, OutputDevice](const FPropertyVisitorContext& Context)->EPropertyVisitorControlFlow { const FPropertyVisitorPath& PropertyPath = Context.Path; const FPropertyVisitorData& Data = Context.Data; const FProperty* Property = PropertyPath.Top().Property; void* Owner = Data.ParentStructData; TTuple<const FProperty*, void*> PropOwner(Property, Owner); if (!Property || VisitedPropOwners.Contains(PropOwner)) { return EPropertyVisitorControlFlow::StepOver; } const UStruct* OwnerType = PropertyPath.Top().ParentStructType; bool bIsInRootObject = true; if (OwnerType && OwnerType->IsChildOf<UObject>()) { UObject* OwnerObject = static_cast<UObject*>(Owner); if (OwnerObject) { void* PropData = Property->ContainerPtrToValuePtr<void>(OwnerObject); FString PropValueAsString; Property->ExportText_Direct(PropValueAsString, PropData, PropData, OwnerObject, PPF_None); FString OwnerPath = OwnerObject->GetPathName(); FString OwnerRelPath = OwnerPath.Contains(ObjectPath) ? OwnerPath.RightChop(ObjectPath.Len()) : OwnerPath; FString InitializationStateText; if (bIncludeInitializationState) { #if WITH_EDITORONLY_DATA UE::FInitializedPropertyValueState InitializedState(OwnerObject); if (InitializedState.IsTracking()) { bool bIsInitialized = !Property->HasAnyPropertyFlags(CPF_RequiredParm) || InitializedState.IsSet(Property); if (bIsInitialized) { InitializationStateText = TEXT(", (initialized)"); } else { InitializationStateText = TEXT(", (uninitialized)"); } } #endif } FString PropAddrText; if (bIncludePropertyAddresses) { PropAddrText = FString::Printf(TEXT(", (0x%p)"), PropData); } OutputDevice->Logf(TEXT("%s.%s: [%s] %s%s%s"), *OwnerRelPath, *Property->GetName(), *Property->GetClass()->GetName(), *PropValueAsString, *InitializationStateText, *PropAddrText); bIsInRootObject = OwnerObject->IsInOuter(Object); } } VisitedPropOwners.Add(PropOwner); if (bIsInRootObject) { return EPropertyVisitorControlFlow::StepInto; } else { // Don't step into external object references. return EPropertyVisitorControlFlow::StepOver; } })
310 Иначе
312   Вызывает OutputDevice->Logf(TEXT("PrintObjectProperties: NULL object"))
```

<a id="sym-1347374"></a>

## UE::PrintObjectProperties::__anon1653156d0202

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 233 · function

```
EPropertyVisitorControlFlow UE::PrintObjectProperties::__anon1653156d0202(const FPropertyVisitorContext& Context)
```

Лямбда AST · строки 233–308

```
232 Захват лямбды — [&VisitedPropOwners, Object, &ObjectPath, bIncludeInitializationState, bIncludePropertyAddresses, OutputDevice]
234 Объявляет — const FPropertyVisitorPath& PropertyPath = Context.Path;
235 Объявляет — const FPropertyVisitorData& Data = Context.Data;
236 Объявляет — const FProperty* Property = PropertyPath.Top().Property;
237 Объявляет — void* Owner = Data.ParentStructData;
238 Объявляет — TTuple<const FProperty*, void*> PropOwner(Property, Owner);
240 Если (!Property || VisitedPropOwners.Contains(PropOwner))
242   Возвращает EPropertyVisitorControlFlow::StepOver
245 Объявляет — const UStruct* OwnerType = PropertyPath.Top().ParentStructType;
247 Объявляет — bool bIsInRootObject = true;
249 Если (OwnerType && OwnerType->IsChildOf<UObject>())
251   Объявляет — UObject* OwnerObject = static_cast<UObject*>(Owner);
253   Если (OwnerObject)
255     Объявляет — void* PropData = Property->ContainerPtrToValuePtr<void>(OwnerObject);
256     Объявляет — FString PropValueAsString;
257     Вызывает Property->ExportText_Direct(PropValueAsString, PropData, PropData, OwnerObject, PPF_None)
259     Объявляет — FString OwnerPath = OwnerObject->GetPathName();
260     Объявляет — FString OwnerRelPath = OwnerPath.Contains(ObjectPath) ? OwnerPath.RightChop(ObjectPath.Len()) : OwnerPath;
262     Объявляет — FString InitializationStateText;
263     Если (bIncludeInitializationState)
265       Ветка препроцессора — #if WITH_EDITORONLY_DATA
266         Объявляет — UE::FInitializedPropertyValueState InitializedState(OwnerObject);
268         Если (InitializedState.IsTracking())
270           Объявляет — bool bIsInitialized = !Property->HasAnyPropertyFlags(CPF_RequiredParm) || InitializedState.IsSet(Property);
272           Если (bIsInitialized)
274             Записывает в InitializationStateText значение TEXT(", (initialized)")
276           Иначе
278             Записывает в InitializationStateText значение TEXT(", (uninitialized)")
284     Объявляет — FString PropAddrText;
285     Если (bIncludePropertyAddresses)
287       Записывает в PropAddrText значение FString::Printf(TEXT(", (0x%p)"), PropData)
290     Вызывает OutputDevice->Logf(TEXT("%s.%s: [%s] %s%s%s"), *OwnerRelPath, *Property->GetName(), *Property->GetClass()->GetName(), *PropValueAsString, *InitializationStateText, *PropAddrText)
293     Записывает в bIsInRootObject значение OwnerObject->IsInOuter(Object)
297 Вызывает VisitedPropOwners.Add(PropOwner)
299 Если (bIsInRootObject)
301   Возвращает EPropertyVisitorControlFlow::StepInto
303 Иначе
306   Возвращает EPropertyVisitorControlFlow::StepOver
```

<a id="sym-1347375"></a>

## UE::PrintObjectOverrides

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 316 · function

```
void UE::PrintObjectOverrides(UObject * Object,EPrintObjectFlag Flags,FOutputDevice * InOutputDevice)
```

AST · строки 316–348

```
318 Объявляет — FOutputDevice* OutputDevice = InOutputDevice ? InOutputDevice : GLog;
319 Если (!OutputDevice)
321   Завершает вызов без значения
324 Если (Object)
326   Объявляет — bool bVerbose = EnumHasAnyFlags(Flags, EPrintObjectFlag::Verbose);
328   Вызывает LogObjectState(Object, OutputDevice, bVerbose, TEXT("Printing overrides for object "))
330   Объявляет — FOverridableManager& OverridableManager = FOverridableManager::Get();
332   Объявляет — const FOverriddenPropertySet* Overrides = OverridableManager.GetOverriddenProperties(Object);
334   Если (Overrides)
336     Объявляет — FString OverrideStr = Overrides->ToDebugString();
337     Вызывает OutputDevice->Logf(TEXT("%s"), *OverrideStr)
339   Иначе
341     Вызывает OutputDevice->Logf(TEXT("No overrides found for object: %s"), *Object->GetPathName())
344 Иначе
346   Вызывает OutputDevice->Logf(TEXT("PrintObjectOverrides: NULL object"))
```

<a id="sym-1347376"></a>

## UE::PrintObjectArchetype

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 350 · function

```
void UE::PrintObjectArchetype(UObject * Object,EPrintObjectFlag Flags,FOutputDevice * InOutputDevice)
```

AST · строки 350–384

```
352 Объявляет — FOutputDevice* OutputDevice = InOutputDevice ? InOutputDevice : GLog;
353 Если (OutputDevice)
355   Если (Object)
357     Объявляет — UObject* Archetype = Object->GetArchetype();
359     Объявляет — bool bVerbose = EnumHasAnyFlags(Flags, EPrintObjectFlag::Verbose);
360     Объявляет — bool bShowFullChain = EnumHasAnyFlags(Flags, EPrintObjectFlag::FullArchetypeChain);
362     Если (!bShowFullChain)
364       Вызывает LogObjectState(Object, OutputDevice, bVerbose, TEXT("Printing archetype for object: "))
365       Вызывает LogObjectState(Archetype, OutputDevice, bVerbose)
367     Иначе
369       Вызывает LogObjectState(Object, OutputDevice, bVerbose, TEXT("Printing archetype chain for object: "))
371       Цикл с условием — while (Archetype != nullptr)
373         Вызывает LogObjectState(Archetype, OutputDevice, bVerbose)
375         Записывает в Archetype значение Archetype->GetArchetype()
379   Иначе
381     Вызывает OutputDevice->Logf(TEXT("PrintObjectArchetype: NULL object"))
```

<a id="sym-1347377"></a>

## UE::PrintObjectIDO

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 386 · function

```
void UE::PrintObjectIDO(UObject * Object,EPrintObjectFlag Flags,FOutputDevice * InOutputDevice)
```

AST · строки 386–420

```
388 Объявляет — FOutputDevice* OutputDevice = InOutputDevice ? InOutputDevice : GLog;
389 Если (OutputDevice)
391   Ветка препроцессора — #if WITH_EDITORONLY_DATA
392     Если (Object)
394       Объявляет — FString ObjectPath = Object->GetPathName();
396       Объявляет — UObject* IDO = UE::FPropertyBagRepository::Get().FindInstanceDataObject(Object);
398       Объявляет — bool bVerbose = EnumHasAnyFlags(Flags, EPrintObjectFlag::Verbose);
400       Если (IDO)
402         Объявляет — UObject* Archetype = Object->GetArchetype();
404         Вызывает LogObjectState(Object, OutputDevice, bVerbose, TEXT("Printing IDO (Instance Data Object) for object: "))
405         Вызывает LogObjectState(IDO, OutputDevice, bVerbose)
407       Иначе
409         Вызывает LogObjectState(Object, OutputDevice, bVerbose, TEXT("PrintObjectIDO: No IDO (Instance Data Object) found for object: "))
412     Иначе
414       Вызывает OutputDevice->Logf(TEXT("PrintObjectIDO: NULL object"))
416     Ветка препроцессора — #else
417       Вызывает OutputDevice->Logf(TEXT("PrintObjectIDO: IDOs (Instance Data Objects) not supported in the current build"))
```

<a id="sym-1347378"></a>

## UE::PrintClassDefaultObject

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 422 · function

```
void UE::PrintClassDefaultObject(const UClass * Class,EPrintObjectFlag Flags,FOutputDevice * InOutputDevice)
```

AST · строки 422–448

```
424 Объявляет — FOutputDevice* OutputDevice = InOutputDevice ? InOutputDevice : GLog;
425 Если (OutputDevice)
427   Если (Class)
429     Объявляет — UObject* CDO = Class->GetDefaultObject(/*bCreateIfNeeded*/false);
431     Объявляет — bool bVerbose = EnumHasAnyFlags(Flags, EPrintObjectFlag::Verbose);
433     Если (CDO)
435       Вызывает LogObjectState(Class, OutputDevice, bVerbose, TEXT("Printing Class Default Object for class: "))
436       Вызывает LogObjectState(CDO, OutputDevice, bVerbose)
438     Иначе
440       Вызывает LogObjectState(Class, OutputDevice, bVerbose, TEXT("PrintClassDefaultObject: No Class Default Object found for class: "))
443   Иначе
445     Вызывает OutputDevice->Logf(TEXT("PrintClassDefaultObject: NULL class"))
```

<a id="sym-1347379"></a>

## UE::PrintStructHierarchy

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 450 · function

```
void UE::PrintStructHierarchy(const UStruct * Struct,EPrintObjectFlag Flags,FOutputDevice * InOutputDevice)
```

AST · строки 450–477

```
452 Объявляет — FOutputDevice* OutputDevice = InOutputDevice ? InOutputDevice : GLog;
453 Если (OutputDevice)
455   Если (Struct)
457     Объявляет — bool bVerbose = EnumHasAnyFlags(Flags, EPrintObjectFlag::Verbose);
459     Объявляет — const UStruct* CurrentStruct = Struct;
461     Объявляет — TStringBuilder<16> PaddingBuilder;
463     Цикл с условием — while (CurrentStruct)
465       Вызывает LogObjectState(CurrentStruct, OutputDevice, bVerbose, *PaddingBuilder)
467       Записывает в CurrentStruct значение CurrentStruct->GetSuperStruct()
469       Вызывает PaddingBuilder.Append(TEXT("  "))
472   Иначе
474     Вызывает OutputDevice->Logf(TEXT("PrintStructHierarchy: NULL struct"))
```

<a id="sym-1347380"></a>

## UE::ParseObjectIdAndFlags

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 479 · function

```
void UE::ParseObjectIdAndFlags(const TArray<FString> & Args,FString & OutObjectIdentifier,EPrintObjectFlag & OutFlags)
```

AST · строки 479–502

```
481 Записывает в OutFlags значение EPrintObjectFlag::None
483 Перебор — for (FString Arg : Args)
485   Если (Arg.Equals(TEXT("Verbose=true"), ESearchCase::IgnoreCase))
487     Вызывает EnumAddFlags(OutFlags, EPrintObjectFlag::Verbose)
489   Иначе
489     Если (Arg.Equals(TEXT("InitState=true"), ESearchCase::IgnoreCase))
491       Вызывает EnumAddFlags(OutFlags, EPrintObjectFlag::PropertyInitializationState)
493     Иначе
493       Если (Arg.Equals(TEXT("ArchetypeChain=true"), ESearchCase::IgnoreCase))
495         Вызывает EnumAddFlags(OutFlags, EPrintObjectFlag::FullArchetypeChain)
497       Иначе
499         Записывает в OutObjectIdentifier значение Arg
```

<a id="sym-1347381"></a>

## UE::LogHelp

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 504 · function

```
void UE::LogHelp(FOutputDevice & OutputDevice)
```

AST · строки 504–510

```
506 Вызывает OutputDevice.Logf(TEXT("Optional flags:"))
507 Вызывает OutputDevice.Logf(TEXT("Verbose=true - Include verbose information"))
508 Вызывает OutputDevice.Logf(TEXT("InitState=true - Include the initialization state for properties (only relevant for functions that print properties)."))
509 Вызывает OutputDevice.Logf(TEXT("ArchetypeChain=true - Show the full archetype hierarchy (only relevant for functions that print archetypes)."))
```

<a id="sym-1347382"></a>

## UE::__anon1653156d0302

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 517 · function

```
UE::__anon1653156d0302(const TArray<FString>& Args, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 517–540

```
516 Захват лямбды — []
518 Если (Args.Num() > 0)
520   Объявляет — FString ObjectPath;
521   Объявляет — EPrintObjectFlag Flags;
522   Вызывает ParseObjectIdAndFlags(Args, ObjectPath, Flags)
524   Объявляет — UObject* Object = FindFirstObjectSafe<UObject>(*ObjectPath);
526   Если (Object)
528     Вызывает PrintObjectsInOuter(Object, Flags, &OutputDevice)
530   Иначе
532     Вызывает OutputDevice.Logf(TEXT("PrintObjectsInOuter: failed to find any objects for path: '%s'"), *ObjectPath)
535 Иначе
537   Вызывает OutputDevice.Logf(TEXT("PrintObjectsInOuter: no object path specified (example usage: Obj.DumpObjectsInOuter /MyLevel/MyLevel.MyLevel:PersistentLevel)"))
538   Вызывает LogHelp(OutputDevice)
```

<a id="sym-1347383"></a>

## UE::__anon1653156d0402

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 546 · function

```
UE::__anon1653156d0402(const TArray<FString>& Args, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 546–560

```
545 Захват лямбды — []
547 Если (Args.Num() > 0)
549   Объявляет — FString ObjectName;
550   Объявляет — EPrintObjectFlag Flags;
551   Вызывает ParseObjectIdAndFlags(Args, ObjectName, Flags)
553   Вызывает PrintObjectsWithName(*ObjectName, Flags, &OutputDevice)
555 Иначе
557   Вызывает OutputDevice.Logf(TEXT("PrintObjectsWithName: no object name specified (example usage: Obj.DumpObjectsWithName PersistentLevel)"))
558   Вызывает LogHelp(OutputDevice)
```

<a id="sym-1347384"></a>

## UE::__anon1653156d0502

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 566 · function

```
UE::__anon1653156d0502(const TArray<FString>& Args, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 566–589

```
565 Захват лямбды — []
567 Если (Args.Num() > 0)
569   Объявляет — FString ObjectPath;
570   Объявляет — EPrintObjectFlag Flags;
571   Вызывает ParseObjectIdAndFlags(Args, ObjectPath, Flags)
573   Объявляет — UObject* Object = FindFirstObjectSafe<UObject>(*ObjectPath);
575   Если (Object)
577     Вызывает PrintObjectProperties(Object, Flags, &OutputDevice)
579   Иначе
581     Вызывает OutputDevice.Logf(TEXT("PrintObjectProperties: failed to find any objects for path: '%s'"), *ObjectPath)
584 Иначе
586   Вызывает OutputDevice.Logf(TEXT("PrintObjectProperties: no object path specified (example usage: Obj.DumpProperties /MyLevel/MyLevel.MyLevel:PersistentLevel.MyActor)"))
587   Вызывает LogHelp(OutputDevice)
```

<a id="sym-1347385"></a>

## UE::__anon1653156d0602

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 595 · function

```
UE::__anon1653156d0602(const TArray<FString>& Args, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 595–618

```
594 Захват лямбды — []
596 Если (Args.Num() > 0)
598   Объявляет — FString ObjectPath;
599   Объявляет — EPrintObjectFlag Flags;
600   Вызывает ParseObjectIdAndFlags(Args, ObjectPath, Flags)
602   Объявляет — UObject* Object = FindFirstObjectSafe<UObject>(*ObjectPath);
604   Если (Object)
606     Вызывает PrintObjectOverrides(Object, Flags, &OutputDevice)
608   Иначе
610     Вызывает OutputDevice.Logf(TEXT("PrintObjectOverrides: failed to find any objects for path: '%s'"), *ObjectPath)
613 Иначе
615   Вызывает OutputDevice.Logf(TEXT("PrintObjectOverrides: no object path specified (example usage: Obj.DumpOverrides /MyLevel/MyLevel.MyLevel:PersistentLevel.MyActor)"))
616   Вызывает LogHelp(OutputDevice)
```

<a id="sym-1347386"></a>

## UE::__anon1653156d0702

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 624 · function

```
UE::__anon1653156d0702(const TArray<FString>& Args, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 624–647

```
623 Захват лямбды — []
625 Если (Args.Num() > 0)
627   Объявляет — FString ObjectPath;
628   Объявляет — EPrintObjectFlag Flags;
629   Вызывает ParseObjectIdAndFlags(Args, ObjectPath, Flags)
631   Объявляет — UObject* Object = FindFirstObjectSafe<UObject>(*ObjectPath);
633   Если (Object)
635     Вызывает PrintObjectArchetype(Object, Flags, &OutputDevice)
637   Иначе
639     Вызывает OutputDevice.Logf(TEXT("PrintObjectArchetype: failed to find any objects for path: '%s'"), *ObjectPath)
642 Иначе
644   Вызывает OutputDevice.Logf(TEXT("PrintObjectArchetype: no object path specified (example usage: Obj.DumpArchetype /MyLevel/MyLevel.MyLevel:PersistentLevel.MyActor)"))
645   Вызывает LogHelp(OutputDevice)
```

<a id="sym-1347387"></a>

## UE::__anon1653156d0802

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 653 · function

```
UE::__anon1653156d0802(const TArray<FString>& Args, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 653–676

```
652 Захват лямбды — []
654 Если (Args.Num() > 0)
656   Объявляет — FString ObjectPath;
657   Объявляет — EPrintObjectFlag Flags;
658   Вызывает ParseObjectIdAndFlags(Args, ObjectPath, Flags)
660   Объявляет — UObject* Object = FindFirstObjectSafe<UObject>(*ObjectPath);
662   Если (Object)
664     Вызывает PrintObjectIDO(Object, Flags, &OutputDevice)
666   Иначе
668     Вызывает OutputDevice.Logf(TEXT("PrintObjectIDO: failed to find any objects for path: '%s'"), *ObjectPath)
671 Иначе
673   Вызывает OutputDevice.Logf(TEXT("PrintObjectIDO: no object path specified (example usage: Obj.DumpArchetype /MyLevel/MyLevel.MyLevel:PersistentLevel.MyActor)"))
674   Вызывает LogHelp(OutputDevice)
```

<a id="sym-1347388"></a>

## UE::__anon1653156d0902

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 682 · function

```
UE::__anon1653156d0902(const TArray<FString>& Args, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 682–705

```
681 Захват лямбды — []
683 Если (Args.Num() > 0)
685   Объявляет — FString ClassPath;
686   Объявляет — EPrintObjectFlag Flags;
687   Вызывает ParseObjectIdAndFlags(Args, ClassPath, Flags)
689   Объявляет — UClass* Class = FindFirstObjectSafe<UClass>(*ClassPath);
691   Если (Class)
693     Вызывает PrintClassDefaultObject(Class, Flags, &OutputDevice)
695   Иначе
697     Вызывает OutputDevice.Logf(TEXT("PrintClassDefaultObject: failed to find any classes for path: '%s'"), *ClassPath)
700 Иначе
702   Вызывает OutputDevice.Logf(TEXT("PrintClassDefaultObject: no class name or path specified (example usage: Obj.DumpCDO MyActor)"))
703   Вызывает LogHelp(OutputDevice)
```

<a id="sym-1347389"></a>

## UE::__anon1653156d0a02

Source/Runtime/Engine/Private/PrintObjectUtils.cpp, строка 711 · function

```
UE::__anon1653156d0a02(const TArray<FString>& Args, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 711–734

```
710 Захват лямбды — []
712 Если (Args.Num() > 0)
714   Объявляет — FString StructPath;
715   Объявляет — EPrintObjectFlag Flags;
716   Вызывает ParseObjectIdAndFlags(Args, StructPath, Flags)
718   Объявляет — UStruct* Struct = FindFirstObjectSafe<UStruct>(*StructPath);
720   Если (Struct)
722     Вызывает PrintStructHierarchy(Struct, Flags, &OutputDevice)
724   Иначе
726     Вызывает OutputDevice.Logf(TEXT("PrintStructHierarchy: failed to find any types for path: '%s'"), *StructPath)
729 Иначе
731   Вызывает OutputDevice.Logf(TEXT("PrintStructHierarchy: no struct name or path specified (example usage: Obj.DumpStructHierarchy MyActor)"))
732   Вызывает LogHelp(OutputDevice)
```

<a id="sym-1347390"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/ProfilingDebugging/HealthSnapshot.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHealthSnapshot,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1347391"></a>

## FHealthSnapshot::FHealthSnapshot

Source/Runtime/Engine/Private/ProfilingDebugging/HealthSnapshot.cpp, строка 31 · function

```
FHealthSnapshot::FHealthSnapshot(const TCHAR * InTitle)
```

AST · строки 31–44

```
32 Инициализирует — : LLMTotalMemoryMB(0) , MeasuredPerfTime(0) , HitchesPerMinute(0) , AvgHitchTime(0) , MVP(0) , AvgFPS(0)
39 Вызывает SCOPE_TIME_GUARD_MS(TEXT("Health Snapshot"), 4)
41 Записывает в Title значение InTitle
43 Вызывает CaptureMemoryStats()
```

<a id="sym-1347392"></a>

## FHealthSnapshot::FHealthSnapshot

Source/Runtime/Engine/Private/ProfilingDebugging/HealthSnapshot.cpp, строка 46 · function

```
FHealthSnapshot::FHealthSnapshot(const TCHAR * InTitle,const FPerformanceTrackingChart * GameplayFPSChart)
```

AST · строки 46–50

```
47 Инициализирует — : FHealthSnapshot(InTitle)
49 Вызывает CapturePerformanceStats(GameplayFPSChart)
```

<a id="sym-1347393"></a>

## FHealthSnapshot::CaptureMemoryStats

Source/Runtime/Engine/Private/ProfilingDebugging/HealthSnapshot.cpp, строка 52 · function

```
void FHealthSnapshot::CaptureMemoryStats()
```

AST · строки 52–99

```
54 Объявляет — const float InvToMb = 1.0 / (1024 * 1024);
56 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
57   Если (FLowLevelMemTracker::Get().IsEnabled())
59     Записывает в LLMTotalMemoryMB значение FLowLevelMemTracker::Get().GetTagAmountForTracker(ELLMTracker::Default, ELLMTag::TrackedTotal) * InvToMb
63 Объявляет — FPlatformMemoryStats MemoryStats = FPlatformMemory::GetStats();
66 Записывает в PhysicalMemoryMB.Size значение MemoryStats.TotalPhysical * InvToMb
67 Записывает в PhysicalMemoryMB.Used значение MemoryStats.UsedPhysical * InvToMb
68 Записывает в PhysicalMemoryMB.Peak значение MemoryStats.PeakUsedPhysical * InvToMb
71 Объявляет — FGenericMemoryStats MallocStats;
72 Если (UE::Private::GMalloc)
74   Объявляет — static SIZE_T MaxAllocated = 0;
75   Объявляет — SIZE_T Allocated = 0;
77   Вызывает UE::Private::GMalloc->GetAllocatorStats(MallocStats)
78   Объявляет — const SIZE_T *MallocTotalAllocated = nullptr;
79   Если ((MallocTotalAllocated = MallocStats.Find(TEXT("TotalAllocated"))) != nullptr)
81     Записывает в Allocated значение *MallocTotalAllocated
84   Если (Allocated > 0)
86     Записывает в MaxAllocated значение FMath::Max(MaxAllocated, Allocated)
87     Записывает в CPUMemoryMB.Used значение Allocated * InvToMb
88     Записывает в CPUMemoryMB.Peak значение MaxAllocated * InvToMb
92 Записывает в PlatformMemoryStats значение MemoryStats.GetPlatformSpecificStats()
94 Если (FPlatformProperties::SupportsTextureStreaming() && IStreamingManager::Get().IsTextureStreamingEnabled())
96   Записывает в StreamingMemoryMB.Used значение IStreamingManager::Get().GetTextureStreamingManager().GetRequiredPoolSize() * InvToMb
97   Записывает в StreamingMemoryMB.Peak значение IStreamingManager::Get().GetTextureStreamingManager().GetMaxEverRequired() * InvToMb
```

<a id="sym-1347394"></a>

## FHealthSnapshot::CapturePerformanceStats

Source/Runtime/Engine/Private/ProfilingDebugging/HealthSnapshot.cpp, строка 101 · function

```
void FHealthSnapshot::CapturePerformanceStats(const FPerformanceTrackingChart * GameplayFPSChart)
```

AST · строки 101–169

```
103 Если (GameplayFPSChart)
105   Объявляет — const double TotalTime = GameplayFPSChart->GetTotalTime();
106   Объявляет — const int64 FramesCounted = GameplayFPSChart->GetNumFrames();
107   Объявляет — const double TargetFPS = 1000.0 / FEnginePerformanceTargets::GetTargetFrameTimeThresholdMS();
108   Объявляет — const int64 TotalTargetFrames = TargetFPS * TotalTime;
110   Объявляет — const int32 MissedFrames = FMath::Max<int32>(TotalTargetFrames - FramesCounted, 0);
111   Объявляет — const float PctMissedFrames = (float)((MissedFrames * 100.0) / (double)TotalTargetFrames);
113   Записывает в MeasuredPerfTime значение GameplayFPSChart->AccumulatedChartTime
115   Записывает в MVP значение PctMissedFrames
116   Записывает в AvgFPS значение FramesCounted / TotalTime
117   Записывает в HitchesPerMinute значение GameplayFPSChart->GetAvgHitchesPerMinute()
118   Записывает в AvgHitchTime значение GameplayFPSChart->GetAvgHitchFrameLength()
120   Записывает в DrawCalls.Max значение GameplayFPSChart->MaxDrawCalls
121   Записывает в DrawCalls.Min значение GameplayFPSChart->MinDrawCalls
122   Записывает в DrawCalls.Avg значение FramesCounted > 0 ? (GameplayFPSChart->TotalDrawCalls / FramesCounted) : 0
123   Записывает в PrimitivesDrawn.Max значение GameplayFPSChart->MaxDrawnPrimitives
124   Записывает в PrimitivesDrawn.Min значение GameplayFPSChart->MinDrawnPrimitives
125   Записывает в PrimitivesDrawn.Avg значение FramesCounted > 0 ? GameplayFPSChart->TotalDrawnPrimitives / FramesCounted : 0
127   Записывает в FrameTime.Min значение GameplayFPSChart->FrametimeHistogram.GetMinOfAllMeasures()
128   Записывает в FrameTime.Max значение GameplayFPSChart->FrametimeHistogram.GetMaxOfAllMeasures()
129   Записывает в FrameTime.Avg значение GameplayFPSChart->FrametimeHistogram.GetAverageOfAllMeasures()
131   Записывает в DynamicResolution.Min значение GameplayFPSChart->DynamicResHistogram.GetMinOfAllMeasures()
132   Записывает в DynamicResolution.Max значение GameplayFPSChart->DynamicResHistogram.GetMaxOfAllMeasures()
133   Записывает в DynamicResolution.Avg значение GameplayFPSChart->DynamicResHistogram.GetAverageOfAllMeasures()
135   Записывает в PhysicalMemory.Max значение GameplayFPSChart->MaxPhysicalMemory
136   Записывает в PhysicalMemory.Min значение GameplayFPSChart->MinPhysicalMemory
137   Записывает в VirtualMemory.Max значение GameplayFPSChart->MaxVirtualMemory
138   Записывает в VirtualMemory.Min значение GameplayFPSChart->MinVirtualMemory
139   Если (FramesCounted > 0)
141     Записывает в PhysicalMemory.Avg значение GameplayFPSChart->TotalPhysicalMemoryUsed / static_cast<uint64>(FramesCounted)
142     Записывает в VirtualMemory.Avg значение GameplayFPSChart->TotalVirtualMemoryUsed / static_cast<uint64>(FramesCounted)
146   Записывает в GameThread.PercentFramesBound значение FramesCounted > 0 ? (GameplayFPSChart->NumFramesBound_GameThread * 100.0) / FramesCounted : 0
149   Записывает в GameThread.HitchesPerMinute значение GameplayFPSChart->TotalGameThreadBoundHitchCount / (MeasuredPerfTime / 60)
152   Записывает в GameThread.AvgTime значение FramesCounted > 0 ? GameplayFPSChart->TotalFrameTime_GameThread / FramesCounted : 0
155   Записывает в RenderThread.PercentFramesBound значение FramesCounted > 0 ? (GameplayFPSChart->NumFramesBound_RenderThread * 100.0) / FramesCounted : 0
156   Записывает в RenderThread.HitchesPerMinute значение GameplayFPSChart->TotalRenderThreadBoundHitchCount / (MeasuredPerfTime / 60)
157   Записывает в RenderThread.AvgTime значение FramesCounted > 0 ? GameplayFPSChart->TotalFrameTime_RenderThread / FramesCounted : 0
160   Записывает в RHIThread.PercentFramesBound значение FramesCounted > 0 ? (GameplayFPSChart->NumFramesBound_RHIThread * 100.0) / FramesCounted : 0
161   Записывает в RHIThread.HitchesPerMinute значение GameplayFPSChart->TotalRHIThreadBoundHitchCount / (MeasuredPerfTime / 60)
162   Записывает в RHIThread.AvgTime значение FramesCounted > 0 ? GameplayFPSChart->TotalFrameTime_RHIThread / FramesCounted : 0
165   Записывает в GPU.PercentFramesBound значение FramesCounted > 0 ? (GameplayFPSChart->NumFramesBound_GPU * 100.0) / FramesCounted : 0
166   Записывает в GPU.HitchesPerMinute значение GameplayFPSChart->TotalGPUBoundHitchCount / (MeasuredPerfTime / 60)
167   Записывает в GPU.AvgTime значение FramesCounted > 0 ? GameplayFPSChart->TotalFrameTime_GPU / FramesCounted : 0
```

<a id="sym-1347395"></a>

## FHealthSnapshot::Dump

Source/Runtime/Engine/Private/ProfilingDebugging/HealthSnapshot.cpp, строка 171 · function

```
void FHealthSnapshot::Dump(FOutputDevice & Ar)
```

AST · строки 171–187

```
173 Если (HealthSnapshot::GLogHealthSnapshot)
175   Ветка препроцессора — #if !NO_LOGGING
176     Объявляет — const FName CategoryName(LogHealthSnapshot.GetCategoryName());
177     Ветка препроцессора — #else
178       Объявляет — const FName CategoryName("LogHealthSnapshot");
181   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("======= Snapshot: %s ======="), *Title)
183   Вызывает DumpStats(Ar, CategoryName)
185   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("========================================================="))
```

<a id="sym-1347396"></a>

## FHealthSnapshot::DumpStats

Source/Runtime/Engine/Private/ProfilingDebugging/HealthSnapshot.cpp, строка 189 · function

```
void FHealthSnapshot::DumpStats(FOutputDevice & Ar,FName CategoryName)
```

AST · строки 189–222

```
191 Если (MeasuredPerfTime > 0)
193   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("MeasuredPerfTime: %.02f secs"), MeasuredPerfTime)
194   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("MVP: %.02f%%, AvgFPS:%.2f, HitchesPerMinute: %.2f, Avg Hitch %.02fms"), MVP, AvgFPS, HitchesPerMinute, AvgHitchTime * 1000)
195   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("DynRes: Avg: %.02f%%, Max: %.02f%%, Min: %.02f%%"), DynamicResolution.Avg, DynamicResolution.Max, DynamicResolution.Min)
196   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("FT: Avg: %.02fms, Max: %.02fms, Min: %.02fms"), FrameTime.Avg * 1000, FrameTime.Max * 1000, FrameTime.Min * 1000)
197   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("GT:  Avg %.02fms, Hitches/Min: %.02f, Bound Frames: %.02f%%"), GameThread.AvgTime * 1000, GameThread.HitchesPerMinute, GameThread.PercentFramesBound)
198   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("RT:  Avg %.02fms, Hitches/Min: %.02f, Bound Frames: %.02f%%"), RenderThread.AvgTime * 1000, RenderThread.HitchesPerMinute, RenderThread.PercentFramesBound)
199   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("RHIT: Avg %.02fms, Hitches/Min: %.02f, Bound Frames: %.02f%%"), RHIThread.AvgTime * 1000, RHIThread.HitchesPerMinute, RHIThread.PercentFramesBound)
200   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("GPU: Avg %.02fms, Hitches/Min: %.02f, Bound Frames: %.02f%%"), GPU.AvgTime * 1000, GPU.HitchesPerMinute, GPU.PercentFramesBound)
201   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("DrawCalls: Avg: %d, Max: %d, Min: %d"), DrawCalls.Avg, DrawCalls.Max, DrawCalls.Min)
202   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("DrawnPrims: Avg: %d, Max: %d, Min: %d"), PrimitivesDrawn.Avg, PrimitivesDrawn.Max, PrimitivesDrawn.Min)
203   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("PhysicalMemoryMB: Avg: %llu, Max: %llu, Min: %llu"), PhysicalMemory.Avg, PhysicalMemory.Max, PhysicalMemory.Min)
204   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("VirtualMemoryMB: Avg: %llu, Max: %llu, Min: %llu"), VirtualMemory.Avg, VirtualMemory.Max, VirtualMemory.Min)
207 Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("CPU Memory: Used %.2fMB, Peak %.2fMB"), CPUMemoryMB.Used, CPUMemoryMB.Peak)
208 Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Physical Memory: Used %.2fMB, Peak %.2fMB"), PhysicalMemoryMB.Used, PhysicalMemoryMB.Peak)
209 Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Streaming Memory: Used %.2fMB, Peak %.2fMB"), StreamingMemoryMB.Used, StreamingMemoryMB.Peak)
211 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
212   Если (FLowLevelMemTracker::Get().IsEnabled())
214     Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Low Level Memory : TrackedTotal %.2fMB"), LLMTotalMemoryMB)
218 Цикл — for (int32 StatIdx = 0; StatIdx < PlatformMemoryStats.Num(); ++StatIdx)
220   Вызывает Ar.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("%s: Used %.2f MB"), PlatformMemoryStats[StatIdx].Name, PlatformMemoryStats[StatIdx].Value / (1024.f * 1024.f))
```

<a id="sym-1347397"></a>

## UHealthSnapshotBlueprintLibrary::UHealthSnapshotBlueprintLibrary

Source/Runtime/Engine/Private/ProfilingDebugging/HealthSnapshot.cpp, строка 224 · function

```
UHealthSnapshotBlueprintLibrary::UHealthSnapshotBlueprintLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 224–227

```
225 Инициализирует — : Super(ObjectInitializer)
226 Пустое тело функции.
```

<a id="sym-1347398"></a>

## UHealthSnapshotBlueprintLibrary::StartPerformanceSnapshots

Source/Runtime/Engine/Private/ProfilingDebugging/HealthSnapshot.cpp, строка 229 · function

```
void UHealthSnapshotBlueprintLibrary::StartPerformanceSnapshots()
```

AST · строки 229–239

```
231 Если (PerformanceChart.IsValid())
233   Вызывает StopPerformanceSnapshots()
236 Записывает в PerformanceChart значение MakeShareable(new FPerformanceTrackingChart(FDateTime::Now(), TEXT("HealthSnapshots")))
237 Вызывает GEngine->AddPerformanceDataConsumer(PerformanceChart)
238 Вызывает PerformanceChart->StartCharting()
```

<a id="sym-1347399"></a>

## UHealthSnapshotBlueprintLibrary::StopPerformanceSnapshots

Source/Runtime/Engine/Private/ProfilingDebugging/HealthSnapshot.cpp, строка 241 · function

```
void UHealthSnapshotBlueprintLibrary::StopPerformanceSnapshots()
```

AST · строки 241–248

```
243 Если (PerformanceChart.IsValid())
245   Вызывает GEngine->RemovePerformanceDataConsumer(PerformanceChart)
246   Вызывает PerformanceChart.Reset()
```

<a id="sym-1347400"></a>

## UHealthSnapshotBlueprintLibrary::LogPerformanceSnapshot

Source/Runtime/Engine/Private/ProfilingDebugging/HealthSnapshot.cpp, строка 250 · function

```
void UHealthSnapshotBlueprintLibrary::LogPerformanceSnapshot(const FString SnapshotTitle,bool bResetStats)
```

AST · строки 250–269

```
252 Объявляет — FHealthSnapshot Snapshot(TEXT(""));
254 Если (PerformanceChart.IsValid())
256   Записывает в Snapshot значение FHealthSnapshot(*SnapshotTitle, PerformanceChart.Get())
258   Если (bResetStats)
260     Вызывает PerformanceChart->Reset(FDateTime::Now())
263 Иначе
265   Записывает в Snapshot значение FHealthSnapshot(*SnapshotTitle)
268 Вызывает Snapshot.Dump(*GLog)
```

<a id="sym-1347401"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLevelStreamingProfiling,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1347402"></a>

## ULevelStreamingProfilingSubsystem::ULevelStreamingProfilingSubsystem

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 54 · function

```
ULevelStreamingProfilingSubsystem::ULevelStreamingProfilingSubsystem(const FObjectInitializer & ObjectInitializer)
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-1347403"></a>

## ULevelStreamingProfilingSubsystem::~ULevelStreamingProfilingSubsystem

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 58 · function

```
ULevelStreamingProfilingSubsystem::~ULevelStreamingProfilingSubsystem()
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-1347404"></a>

## ULevelStreamingProfilingSubsystem::GetLateStreamingDistanceSquared

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 62 · function

```
double ULevelStreamingProfilingSubsystem::GetLateStreamingDistanceSquared()
```

AST · строки 62–65

```
64 Возвращает GLateStreamingDistanceSquared
```

<a id="sym-1347405"></a>

## ULevelStreamingProfilingSubsystem::DoesSupportWorldType

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 67 · function

```
bool ULevelStreamingProfilingSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

AST · строки 67–70

```
69 Возвращает WorldType == EWorldType::PIE || WorldType == EWorldType::Game
```

<a id="sym-1347406"></a>

## ULevelStreamingProfilingSubsystem::ShouldCreateSubsystem

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 72 · function

```
bool ULevelStreamingProfilingSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 72–85

```
75 Объявляет — TArray<UClass*> DerivedClasses;
76 Вызывает GetDerivedClasses(ULevelStreamingProfilingSubsystem::StaticClass(), DerivedClasses, true)
77 Если (DerivedClasses.Num() > 0)
79   Если (!Algo::AnyOf(DerivedClasses, [Class=GetClass()](UClass* DerivedClass) { return Class == DerivedClass; }))
81     Возвращает false
84 Возвращает GLevelStreamingProfilingEnabled && Super::ShouldCreateSubsystem(Outer)
```

<a id="sym-1347407"></a>

## ULevelStreamingProfilingSubsystem::ShouldCreateSubsystem::__anonad2a24f80102

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 79 · function

```
ULevelStreamingProfilingSubsystem::ShouldCreateSubsystem::__anonad2a24f80102(UClass* DerivedClass)
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [Class=GetClass()]
79 Возвращает Class == DerivedClass
```

<a id="sym-1347408"></a>

## ULevelStreamingProfilingSubsystem::PostInitialize

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 87 · function

```
void ULevelStreamingProfilingSubsystem::PostInitialize()
```

AST · строки 87–100

```
89 Вызывает Super::PostInitialize()
91 Записывает в Handle_OnLevelStreamingTargetStateChanged значение FLevelStreamingDelegates::OnLevelStreamingTargetStateChanged.AddUObject(this, &ULevelStreamingProfilingSubsystem::OnLevelStreamingTargetStateChanged)
92 Записывает в Handle_OnLevelStreamingStateChanged значение FLevelStreamingDelegates::OnLevelStreamingStateChanged.AddUObject(this, &ULevelStreamingProfilingSubsystem::OnLevelStreamingStateChanged)
93 Записывает в Handle_OnLevelBeginAddToWorld значение FLevelStreamingDelegates::OnLevelBeginMakingVisible.AddUObject(this, &ULevelStreamingProfilingSubsystem::OnLevelStartedAddToWorld)
94 Записывает в Handle_OnLevelBeginRemoveFromWorld значение FLevelStreamingDelegates::OnLevelBeginMakingInvisible.AddUObject(this, &ULevelStreamingProfilingSubsystem::OnLevelStartedRemoveFromWorld)
96 Если (GStartProfilingAutomatically)
98   Вызывает StartTracking()
```

<a id="sym-1347409"></a>

## ULevelStreamingProfilingSubsystem::Deinitialize

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 102 · function

```
void ULevelStreamingProfilingSubsystem::Deinitialize()
```

AST · строки 102–126

```
104 Если (IsTracking())
106   Вызывает StopTrackingAndReport()
109 Если (!ReportWritingTask.IsCompleted())
111   Вызывает UE_LOGF(LogLevelStreamingProfiling, Log, "Waiting for report writing task to complete during Deinitialize for safety")
112   Вызывает ReportWritingTask.Wait()
115 Вызывает FLevelStreamingDelegates::OnLevelStreamingTargetStateChanged.Remove(Handle_OnLevelStreamingTargetStateChanged)
116 Вызывает FLevelStreamingDelegates::OnLevelStreamingStateChanged.Remove(Handle_OnLevelStreamingStateChanged)
117 Вызывает FLevelStreamingDelegates::OnLevelBeginMakingVisible.Remove(Handle_OnLevelBeginAddToWorld)
118 Вызывает FLevelStreamingDelegates::OnLevelBeginMakingInvisible.Remove(Handle_OnLevelBeginRemoveFromWorld)
120 Вызывает Handle_OnLevelStreamingTargetStateChanged.Reset()
121 Вызывает Handle_OnLevelStreamingStateChanged.Reset()
122 Вызывает Handle_OnLevelBeginAddToWorld.Reset()
123 Вызывает Handle_OnLevelBeginRemoveFromWorld.Reset()
125 Вызывает Super::Deinitialize()
```

<a id="sym-1347410"></a>

## ULevelStreamingProfilingSubsystem::EnumToString

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 128 · function

```
const TCHAR * ULevelStreamingProfilingSubsystem::EnumToString(ULevelStreamingProfilingSubsystem::ELevelState State)
```

AST · строки 128–147

```
130 Операция — using ELevelState = ULevelStreamingProfilingSubsystem::ELevelState;
131 Выбор ветви — switch (State)
133   Ветка ELevelState::None
133     Возвращает TEXT("None")
134   Ветка ELevelState::QueuedForLoading
134     Возвращает TEXT("QueuedForLoading")
135   Ветка ELevelState::Loading
135     Возвращает TEXT("Loading")
136   Ветка ELevelState::Loaded
136     Возвращает TEXT("Loaded")
137   Ветка ELevelState::QueuedForAddToWorld
137     Возвращает TEXT("QueuedForAddToWorld")
138   Ветка ELevelState::AddingToWorld
138     Возвращает TEXT("AddingToWorld")
139   Ветка ELevelState::AddedToWorld
139     Возвращает TEXT("AddedToWorld")
140   Ветка ELevelState::QueuedForRemoveFromWorld
140     Возвращает TEXT("QueuedForRemoveFromWorld")
141   Ветка ELevelState::RemovingFromWorld
141     Возвращает TEXT("RemovingFromWorld")
142   Ветка ELevelState::RemovedFromWorld
142     Возвращает TEXT("RemovedFromWorld")
143   Ветка default
144     Вызывает check(false)
145     Возвращает TEXT("Unknown")
```

<a id="sym-1347411"></a>

## ULevelStreamingProfilingSubsystem::GetLevelStats

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 149 · function

```
TConstArrayView<ULevelStreamingProfilingSubsystem::FLevelStats> ULevelStreamingProfilingSubsystem::GetLevelStats() const
```

AST · строки 149–152

```
151 Возвращает LevelStats
```

<a id="sym-1347412"></a>

## ULevelStreamingProfilingSubsystem::MakeActiveLevel

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 154 · function

```
TUniquePtr<ULevelStreamingProfilingSubsystem::FActiveLevel> ULevelStreamingProfilingSubsystem::MakeActiveLevel(const ULevelStreaming * StreamingLevel,ELevelState InitialState,ULevel * LoadedLevel)
```

AST · строки 154–194

```
156 Объявляет — TUniquePtr<FActiveLevel> Level = MakeUnique<FActiveLevel>(LevelStats.AddDefaulted());
157 Записывает в Level->State значение ELevelState::None
158 Записывает в Level->StateStartTime значение FPlatformTime::Seconds()
159 Если (LoadedLevel)
161   Объявляет — UPackage* Package = LoadedLevel->GetPackage();
162   Записывает в LevelStats[Level->StatsIndex].PackageNameInMemory значение Package->GetFName()
163   Записывает в LevelStats[Level->StatsIndex].PackageNameOnDisk значение Package->GetLoadedPath().GetPackageFName()
165 Иначе
167   Выбор ветви — switch (InitialState)
169     Ветка ELevelState::Loaded
170     Ветка ELevelState::QueuedForAddToWorld
171     Ветка ELevelState::AddingToWorld
172     Ветка ELevelState::AddedToWorld
173     Ветка ELevelState::QueuedForRemoveFromWorld
174     Ветка ELevelState::RemovingFromWorld
175     Ветка ELevelState::RemovedFromWorld
176       Вызывает UE_LOGF(LogLevelStreamingProfiling, Error, "Entered initial state %ls without loaded level. %ls %ls", EnumToString(InitialState), *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName() )
181       Выходит из ближайшего цикла или switch — break;
182     Ветка default
183       Выходит из ближайшего цикла или switch — break;
186 Если (const UWorldPartitionRuntimeCell* Cell = Cast<const UWorldPartitionRuntimeCell>(StreamingLevel->GetWorldPartitionCell()))
188   Записывает в LevelStats[Level->StatsIndex].CellBounds значение Cell->GetCellBounds()
189   Записывает в LevelStats[Level->StatsIndex].ContentBounds значение Cell->GetContentBounds()
190   Записывает в LevelStats[Level->StatsIndex].bIsHLOD значение Cell->GetIsHLOD()
192 Вызывает UpdateLevelState(*Level, StreamingLevel, InitialState, Level->StateStartTime)
193 Возвращает MoveTemp(Level)
```

<a id="sym-1347413"></a>

## ULevelStreamingProfilingSubsystem::UpdateLevelState

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 196 · function

```
void ULevelStreamingProfilingSubsystem::UpdateLevelState(ULevelStreamingProfilingSubsystem::FActiveLevel & Level,const ULevelStreaming * StreamingLevel,ULevelStreamingProfilingSubsystem::ELevelState NewState,double Time)
```

AST · строки 196–203

```
198 Объявляет — ELevelState OldState = Level.State;
199 Записывает в Level.State значение NewState
200 Записывает в Level.StateStartTime значение Time
202 Вызывает UpdateTrackingData(Level.StatsIndex, LevelStats[Level.StatsIndex], StreamingLevel, OldState, NewState)
```

<a id="sym-1347414"></a>

## ULevelStreamingProfilingSubsystem::StartTracking

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 205 · function

```
void ULevelStreamingProfilingSubsystem::StartTracking()
```

AST · строки 205–226

```
207 Если (!ReportWritingTask.IsCompleted())
209   Вызывает UE_LOGF(LogLevelStreamingProfiling, Warning, "StartTracking called while writing previous report - waiting for completion.")
210   Вызывает ReportWritingTask.Wait()
213 Если (bIsTracking)
215   Вызывает UE_LOGF(LogLevelStreamingProfiling, Warning, "StartTracking called while already tracking")
217 Иначе
219   Записывает в bIsTracking значение true
221   Вызывает UE_LOGF(LogLevelStreamingProfiling, Log, "Starting to track level streaming events")
223   Вызывает LevelStats.Reset()
224   Вызывает ActiveLevels.Reset()
```

<a id="sym-1347415"></a>

## ULevelStreamingProfilingSubsystem::StopTrackingAndReport

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 228 · function

```
void ULevelStreamingProfilingSubsystem::StopTrackingAndReport()
```

AST · строки 228–324

```
230 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_LevelStreamingProfilingSubsystem_StopTrackingAndReport)
231 Если (!bIsTracking)
233   Вызывает UE_LOGF(LogLevelStreamingProfiling, Warning, "StopTrackingAndReport called without StartTracking")
234   Завершает вызов без значения
237 Записывает в bIsTracking значение false
238 Вызывает UE_LOGF(LogLevelStreamingProfiling, Log, "Reporting level streaming stats")
240 Записывает в ReportWritingTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [this]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_LevelStreamingProfilingSubsystem_ReportWritingTask); FString OutDir = FPaths::ProfilingDir() / TEXT("LevelStreaming"); IFileManager::Get().MakeDirectory(*OutDir, true); FString Filename = OutDir / FString::Printf(TEXT("LevelStreaming_(%s).tsv"), *FDateTime::Now().ToString(TEXT("%Y%m%d_%H%M%S"))); TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(*Filename)); if (Ar.IsValid()) { TUtf8StringBuilder<1024> Builder; FUtf8StringView EOL = UTF8TEXTVIEW("\n"); auto Write = [&Ar, &Builder, EOL]() { Ar->Serialize(Builder.GetData(), Builder.Len()); Ar->Serialize((void*)EOL.GetData(), EOL.Len()); Builder.Reset(); }; auto AddDouble = [&Builder](TOptional<double> Field, double UnitsMultiplier) { Builder << '\t'; if (Field) { Builder.Appendf("%.1f", Field.GetValue() * UnitsMultiplier); } }; auto AddVector = [&Builder](TOptional<FVector> Field) { Builder << '\t'; if (Field) { Builder.Appendf("%.0f,%.0f,%.0f", Field->X, Field->Y, Field->Z); } }; auto AddBounds = [&Builder](const FBox& Field) { Builder << '\t'; if (Field.IsValid) { Builder.Appendf("%.0f,%.0f,%.0f,%.0f,%.0f,%.0f", Field.Min.X, Field.Min.Y, Field.Min.Z, Field.Max.X, Field.Max.Y, Field.Max.Z); } }; Builder << "NameOnDisk\tNameInMemory\tTimeQueuedForLoadingMS\tTimeLoadingMS\tTimeQueuedForAddToWorldMS\tTimeAddingToWorldMS\tTimeInWorldS\tTimeQueuedForRemoveFromWorldMS\tTimeRemovingFromWorldMS\tStreamInDistance_Cell\tStreamInDistance_Content\tStreamInSourceLocation\tCellBounds\tContentBounds\tbIsHLOD"; AugmentReportHeader(Builder); Write(); for (int32 i=0; i < LevelStats.Num(); ++i) { const FLevelStats& Stats = LevelStats[i]; if (!Stats.bValid) { continue; } Builder << Stats.PackageNameOnDisk; Builder << '\t' << Stats.PackageNameInMemory; AddDouble(Stats.TimeQueuedForLoading, 1000.0); AddDouble(Stats.TimeLoading, 1000.0); AddDouble(Stats.TimeQueueudForAddToWorld, 1000.0); AddDouble(Stats.TimeAddingToWorld, 1000.0); AddDouble(Stats.TimeInWorld, 1.0); AddDouble(Stats.TimeQueuedForRemoveFromWorld, 1000.0); AddDouble(Stats.TimeRemovingFromWorld, 1000.0); AddDouble(Stats.FinalStreamInDistance_Cell, 1.0); AddDouble(Stats.FinalStreamInDistance_Content, 1.0); AddVector(Stats.FinalStreamInLocation); AddBounds(Stats.CellBounds); AddBounds(Stats.ContentBounds); Builder << '\t' << (int32)Stats.bIsHLOD; AugmentReportRow(Builder, i); Write(); } #if CSV_PROFILER_STATS // Write a metadata row like CSV files TMap<FString, FString> Metadata = FCsvProfiler::Get()->GetMetadataMapCopy(); if (Metadata.Num() > 0) { for (const TPair<FString, FString>& Pair : Metadata) { Builder << '[' << Pair.Key << "]\t" << Pair.Value << '\t'; } Write(); } #endif PostReport(); } }, UE::Tasks::ETaskPriority::BackgroundLow)
```

<a id="sym-1347416"></a>

## ULevelStreamingProfilingSubsystem::StopTrackingAndReport::__anonad2a24f80202

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 242 · function

```
ULevelStreamingProfilingSubsystem::StopTrackingAndReport::__anonad2a24f80202()
```

Лямбда AST · строки 242–323

```
241 Захват лямбды — [this]
243 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_LevelStreamingProfilingSubsystem_ReportWritingTask)
244 Объявляет — FString OutDir = FPaths::ProfilingDir() / TEXT("LevelStreaming");
245 Вызывает IFileManager::Get().MakeDirectory(*OutDir, true)
247 Объявляет — FString Filename = OutDir / FString::Printf(TEXT("LevelStreaming_(%s).tsv"), *FDateTime::Now().ToString(TEXT("%Y%m%d_%H%M%S")));
248 Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(*Filename));
249 Если (Ar.IsValid())
251   Объявляет — TUtf8StringBuilder<1024> Builder;
252   Объявляет — FUtf8StringView EOL = UTF8TEXTVIEW("\n");
253   Объявляет — auto Write = [&Ar, &Builder, EOL]() { Ar->Serialize(Builder.GetData(), Builder.Len()); Ar->Serialize((void*)EOL.GetData(), EOL.Len()); Builder.Reset(); };
258   Объявляет — auto AddDouble = [&Builder](TOptional<double> Field, double UnitsMultiplier) { Builder << '\t'; if (Field) { Builder.Appendf("%.1f", Field.GetValue() * UnitsMultiplier); } };
266   Объявляет — auto AddVector = [&Builder](TOptional<FVector> Field) { Builder << '\t'; if (Field) { Builder.Appendf("%.0f,%.0f,%.0f", Field->X, Field->Y, Field->Z); } };
274   Объявляет — auto AddBounds = [&Builder](const FBox& Field) { Builder << '\t'; if (Field.IsValid) { Builder.Appendf("%.0f,%.0f,%.0f,%.0f,%.0f,%.0f", Field.Min.X, Field.Min.Y, Field.Min.Z, Field.Max.X, Field.Max.Y, Field.Max.Z); } };
282   Операция — Builder << "NameOnDisk\tNameInMemory\tTimeQueuedForLoadingMS\tTimeLoadingMS\tTimeQueuedForAddToWorldMS\tTimeAddingToWorldMS\tTimeInWorldS\tTimeQueuedForRemoveFromWorldMS\tTimeRemovingFromWorldMS\tStreamInDistance_Cell\tStreamInDistance_Content\tStreamInSourceLocation\tCellBounds\tContentBounds\tbIsHLOD"
283   Вызывает AugmentReportHeader(Builder)
284   Вызывает Write()
285   Цикл — for (int32 i=0; i < LevelStats.Num(); ++i)
287     Объявляет — const FLevelStats& Stats = LevelStats[i];
288     Если (!Stats.bValid)
288       Переходит к следующей итерации — continue;
289     Операция — Builder << Stats.PackageNameOnDisk
290     Операция — Builder << '\t' << Stats.PackageNameInMemory
291     Вызывает AddDouble(Stats.TimeQueuedForLoading, 1000.0)
292     Вызывает AddDouble(Stats.TimeLoading, 1000.0)
293     Вызывает AddDouble(Stats.TimeQueueudForAddToWorld, 1000.0)
294     Вызывает AddDouble(Stats.TimeAddingToWorld, 1000.0)
295     Вызывает AddDouble(Stats.TimeInWorld, 1.0)
296     Вызывает AddDouble(Stats.TimeQueuedForRemoveFromWorld, 1000.0)
297     Вызывает AddDouble(Stats.TimeRemovingFromWorld, 1000.0)
298     Вызывает AddDouble(Stats.FinalStreamInDistance_Cell, 1.0)
299     Вызывает AddDouble(Stats.FinalStreamInDistance_Content, 1.0)
300     Вызывает AddVector(Stats.FinalStreamInLocation)
301     Вызывает AddBounds(Stats.CellBounds)
302     Вызывает AddBounds(Stats.ContentBounds)
303     Операция — Builder << '\t' << (int32)Stats.bIsHLOD
304     Вызывает AugmentReportRow(Builder, i)
305     Вызывает Write()
308   Ветка препроцессора — #if CSV_PROFILER_STATS
310     Объявляет — TMap<FString, FString> Metadata = FCsvProfiler::Get()->GetMetadataMapCopy();
311     Если (Metadata.Num() > 0)
313       Перебор — for (const TPair<FString, FString>& Pair : Metadata)
315         Операция — Builder << '[' << Pair.Key << "]\t" << Pair.Value << '\t'
317       Вызывает Write()
321   Вызывает PostReport()
```

<a id="sym-1347417"></a>

## ULevelStreamingProfilingSubsystem::StopTrackingAndReport::__anonad2a24f80202::__anonad2a24f80302

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 253 · function

```
ULevelStreamingProfilingSubsystem::StopTrackingAndReport::__anonad2a24f80202::__anonad2a24f80302()
```

Лямбда AST · строки 253–257

```
253 Захват лямбды — [&Ar, &Builder, EOL]
254 Вызывает Ar->Serialize(Builder.GetData(), Builder.Len())
255 Вызывает Ar->Serialize((void*)EOL.GetData(), EOL.Len())
256 Вызывает Builder.Reset()
```

<a id="sym-1347418"></a>

## ULevelStreamingProfilingSubsystem::StopTrackingAndReport::__anonad2a24f80202::__anonad2a24f80402

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 258 · function

```
ULevelStreamingProfilingSubsystem::StopTrackingAndReport::__anonad2a24f80202::__anonad2a24f80402(TOptional<double> Field, double UnitsMultiplier)
```

Лямбда AST · строки 258–264

```
258 Захват лямбды — [&Builder]
259 Операция — Builder << '\t'
260 Если (Field)
262   Вызывает Builder.Appendf("%.1f", Field.GetValue() * UnitsMultiplier)
```

<a id="sym-1347419"></a>

## ULevelStreamingProfilingSubsystem::StopTrackingAndReport::__anonad2a24f80202::__anonad2a24f80502

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 266 · function

```
ULevelStreamingProfilingSubsystem::StopTrackingAndReport::__anonad2a24f80202::__anonad2a24f80502(TOptional<FVector> Field)
```

Лямбда AST · строки 266–272

```
266 Захват лямбды — [&Builder]
267 Операция — Builder << '\t'
268 Если (Field)
270   Вызывает Builder.Appendf("%.0f,%.0f,%.0f", Field->X, Field->Y, Field->Z)
```

<a id="sym-1347420"></a>

## ULevelStreamingProfilingSubsystem::StopTrackingAndReport::__anonad2a24f80202::__anonad2a24f80602

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 274 · function

```
ULevelStreamingProfilingSubsystem::StopTrackingAndReport::__anonad2a24f80202::__anonad2a24f80602(const FBox& Field)
```

Лямбда AST · строки 274–280

```
274 Захват лямбды — [&Builder]
275 Операция — Builder << '\t'
276 Если (Field.IsValid)
278   Вызывает Builder.Appendf("%.0f,%.0f,%.0f,%.0f,%.0f,%.0f", Field.Min.X, Field.Min.Y, Field.Min.Z, Field.Max.X, Field.Max.Y, Field.Max.Z)
```

<a id="sym-1347421"></a>

## ULevelStreamingProfilingSubsystem::OnLevelStreamingTargetStateChanged

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 326 · function

```
void ULevelStreamingProfilingSubsystem::OnLevelStreamingTargetStateChanged(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LevelIfLoaded,ELevelStreamingState CurrentState,ELevelStreamingTargetState PrevTarget,ELevelStreamingTargetState NewTarget)
```

AST · строки 326–375

```
328 Если (World != GetWorld())
330   Завершает вызов без значения
333 Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "OnLevelStreamingTargetStateChanged: %ls %ls. %ls: %ls -> %ls (LoadedLevel: %ls)", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName(), ::EnumToString(CurrentState), ::EnumToString(PrevTarget), ::EnumToString(NewTarget), LevelIfLoaded ? TEXT("NOT NULL") : TEXT("NULL") )
342 Выбор ветви — switch (NewTarget)
344   Ветка ELevelStreamingTargetState::LoadedNotVisible
345     Выбор ветви — switch (CurrentState)
347       Ветка ELevelStreamingState::LoadedNotVisible
348         Возвращает OnLevelUnqueuedForRemoveFromWorld(World, StreamingLevel, LevelIfLoaded)
349       Ветка ELevelStreamingState::LoadedVisible
350         Возвращает OnLevelQueuedForRemoveFromWorld(World, StreamingLevel, LevelIfLoaded)
351       Ветка ELevelStreamingState::Unloaded
352         Возвращает OnLevelQueuedForLoading(World, StreamingLevel)
353       Ветка ELevelStreamingState::MakingVisible
354         Завершает вызов без значения
355       Ветка default
356         Вызывает UE_LOGF(LogLevelStreamingProfiling, Warning, "Unexpected desired state LoadedNotVisible in current state %ls", ::EnumToString(CurrentState))
357         Завершает вызов без значения
359   Ветка ELevelStreamingTargetState::LoadedVisible
360     Выбор ветви — switch (CurrentState)
362       Ветка ELevelStreamingState::LoadedVisible
363         Возвращает OnLevelUnqueuedForAddToWorld(World, StreamingLevel, LevelIfLoaded)
364       Ветка ELevelStreamingState::LoadedNotVisible
365         Возвращает OnLevelQueuedForAddToWorld(World, StreamingLevel, LevelIfLoaded)
366       Ветка default
367         Вызывает UE_LOGF(LogLevelStreamingProfiling, Warning, "Unexpected desired state LoadedVisible in current state %ls", ::EnumToString(CurrentState))
368         Завершает вызов без значения
370   Ветка ELevelStreamingTargetState::Unloaded
371     Завершает вызов без значения
372   Ветка ELevelStreamingTargetState::UnloadedAndRemoved
373     Завершает вызов без значения
```

<a id="sym-1347422"></a>

## ULevelStreamingProfilingSubsystem::RecordLevelStreamingCountsToCSV

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 378 · function

```
void ULevelStreamingProfilingSubsystem::RecordLevelStreamingCountsToCSV()
```

AST · строки 378–393

```
380 Если (FCsvProfiler::Get()->IsCapturing())
382   Объявляет — int32 NumLevelsLoading = WorldLevelStreamingStats.LevelsLoading.Num();
383   Объявляет — int32 NumLevelsMakingVisible = 0;
384   Вызывает Algo::ForEach(WorldLevelStreamingStats.LevelsMakingVisible, [&NumLevelsMakingVisible, this](const ULevelStreaming* LevelStreaming) { NumLevelsMakingVisible += GetWorld()->IsLevelMakingVisible(LevelStreaming->GetLoadedLevel()) ? 1 : 0; })
385   Объявляет — int32 NumLevelsMakingInvisible = WorldLevelStreamingStats.LevelsMakingInvisible.Num();
387   Вызывает CSV_CUSTOM_STAT(LevelStreaming, NumLevelsLoading, NumLevelsLoading, ECsvCustomStatOp::Set)
388   Вызывает CSV_CUSTOM_STAT(LevelStreaming, NumLevelsMakingVisible, NumLevelsMakingVisible, ECsvCustomStatOp::Set)
389   Вызывает CSV_CUSTOM_STAT(LevelStreaming, NumLevelsMakingInvisible, NumLevelsMakingInvisible, ECsvCustomStatOp::Set)
390   Вызывает CSV_CUSTOM_STAT(LevelStreaming, NumLevelsPendingPurge, FLevelStreamingGCHelper::GetNumLevelsPendingPurge(), ECsvCustomStatOp::Set)
391   Вызывает CSV_CUSTOM_STAT(LevelStreaming, NumActorsPendingPurge, FLevelStreamingGCHelper::GetNumActorsPendingPurge(), ECsvCustomStatOp::Set)
```

<a id="sym-1347423"></a>

## ULevelStreamingProfilingSubsystem::RecordLevelStreamingCountsToCSV::__anonad2a24f80702

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 384 · function

```
ULevelStreamingProfilingSubsystem::RecordLevelStreamingCountsToCSV::__anonad2a24f80702(const ULevelStreaming* LevelStreaming)
```

Лямбда AST · строки 384–384

```
384 Захват лямбды — [&NumLevelsMakingVisible, this]
384 Обновляет NumLevelsMakingVisible операцией += с GetWorld()->IsLevelMakingVisible(LevelStreaming->GetLoadedLevel()) ? 1 : 0
```

<a id="sym-1347424"></a>

## ULevelStreamingProfilingSubsystem::OnLevelStreamingStateChanged

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 396 · function

```
void ULevelStreamingProfilingSubsystem::OnLevelStreamingStateChanged(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LevelIfLoaded,ELevelStreamingState PrevState,ELevelStreamingState NewState)
```

AST · строки 396–487

```
398 Если (World != GetWorld())
400   Завершает вызов без значения
403 Ветка препроцессора — #if (CSV_PROFILER_STATS && !UE_BUILD_SHIPPING)
404   Если (NewState != PrevState)
406     Вызывает WorldLevelStreamingStats.Remove(StreamingLevel)
407     Если (NewState == ELevelStreamingState::Loading)
409       Вызывает WorldLevelStreamingStats.LevelsLoading.Add(StreamingLevel)
411     Иначе
411       Если (NewState == ELevelStreamingState::MakingVisible)
413         Вызывает WorldLevelStreamingStats.LevelsMakingVisible.Add(StreamingLevel)
415       Иначе
415         Если (NewState == ELevelStreamingState::MakingInvisible)
417           Вызывает WorldLevelStreamingStats.LevelsMakingInvisible.Add(StreamingLevel)
422 Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "OnLevelStreamingStateChanged: %ls %ls. %ls -> %ls (LoadedLevel: %ls)", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName(), ::EnumToString(PrevState), ::EnumToString(NewState), LevelIfLoaded ? TEXT("NOT NULL") : TEXT("NULL") )
429 Выбор ветви — switch (NewState)
431   Ветка ELevelStreamingState::Removed
432     Вызывает OnStreamingLevelRemoved(World, StreamingLevel)
433     Выходит из ближайшего цикла или switch — break;
434   Ветка ELevelStreamingState::Unloaded
435     Если (PrevState == ELevelStreamingState::Loading)
437       Вызывает OnLevelFinishedAsyncLoading(World, StreamingLevel, nullptr)
439     Иначе
441       Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Ignoring transition to Unloaded from previous state %ls", ::EnumToString(PrevState))
443     Выходит из ближайшего цикла или switch — break;
444   Ветка ELevelStreamingState::FailedToLoad
445     Вызывает OnLevelFinishedAsyncLoading(World, StreamingLevel, LevelIfLoaded)
446     Выходит из ближайшего цикла или switch — break;
447   Ветка ELevelStreamingState::Loading
448     Вызывает OnLevelStartedAsyncLoading(World, StreamingLevel)
449     Выходит из ближайшего цикла или switch — break;
450   Ветка ELevelStreamingState::LoadedNotVisible
451     Выбор ветви — switch (PrevState)
453       Ветка ELevelStreamingState::LoadedNotVisible
454       Ветка ELevelStreamingState::Loading
455       Ветка ELevelStreamingState::Unloaded
456         Если (LevelIfLoaded)
458           Вызывает OnLevelFinishedAsyncLoading(World, StreamingLevel, LevelIfLoaded)
460         Иначе
462           Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Ignoring transition to LoadedNotVisible from previous state %ls because LoadedLevel is not yet available", ::EnumToString(PrevState))
465         Выходит из ближайшего цикла или switch — break;
466       Ветка default
467         Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Ignoring transition to LoadedNotVisible from previous state %ls", ::EnumToString(PrevState))
468         Выходит из ближайшего цикла или switch — break;
469       Ветка ELevelStreamingState::MakingInvisible
470         Вызывает OnLevelFinishedRemoveFromWorld(World, StreamingLevel, LevelIfLoaded)
472     Выходит из ближайшего цикла или switch — break;
473   Ветка ELevelStreamingState::LoadedVisible
474     Если (PrevState == ELevelStreamingState::MakingVisible)
476       Вызывает OnLevelFinishedAddToWorld(World, StreamingLevel, LevelIfLoaded)
478     Иначе
480       Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Ignoring transition to LoadedVisible from previous state %ls", ::EnumToString(PrevState))
482     Выходит из ближайшего цикла или switch — break;
483   Ветка ELevelStreamingState::MakingVisible
484   Ветка ELevelStreamingState::MakingInvisible
485     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1347425"></a>

## ULevelStreamingProfilingSubsystem::OnLevelQueuedForLoading

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 489 · function

```
void ULevelStreamingProfilingSubsystem::OnLevelQueuedForLoading(UWorld * World,const ULevelStreaming * StreamingLevel)
```

AST · строки 489–506

```
491 Если (!bIsTracking)
493   Завершает вызов без значения
495 Объявляет — TUniquePtr<FActiveLevel>& Level = ActiveLevels.FindOrAdd(StreamingLevel);
496 Если (Level.IsValid())
499   Вызывает UE_LOGF(LogLevelStreamingProfiling, Error, "Streaming level %ls queued for loading while already active.", *StreamingLevel->GetWorldAssetPackageName())
502 Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls: %ls queued for loading", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName())
505 Записывает в Level значение MakeActiveLevel(StreamingLevel, ELevelState::QueuedForLoading)
```

<a id="sym-1347426"></a>

## ULevelStreamingProfilingSubsystem::OnLevelUnqueuedForLoading

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 508 · function

```
void ULevelStreamingProfilingSubsystem::OnLevelUnqueuedForLoading(UWorld * World,const ULevelStreaming * StreamingLevel)
```

AST · строки 508–524

```
510 Если (!bIsTracking)
512   Завершает вызов без значения
514 Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls: %ls unqueued for loading", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName())
517 Объявляет — int32 NumRemoved = ActiveLevels.Remove(StreamingLevel);
518 Если (NumRemoved == 0)
520   Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls: %ls unqueued for loading when it wasn't tracked", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName())
```

<a id="sym-1347427"></a>

## ULevelStreamingProfilingSubsystem::OnStreamingLevelRemoved

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 526 · function

```
void ULevelStreamingProfilingSubsystem::OnStreamingLevelRemoved(UWorld * World,const ULevelStreaming * StreamingLevel)
```

AST · строки 526–539

```
528 Если (!bIsTracking)
530   Завершает вызов без значения
532 Объявляет — int32 NumRemoved = ActiveLevels.Remove(StreamingLevel);
533 Если (NumRemoved != 0)
535   Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls: %ls removed entirely", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName())
```

<a id="sym-1347428"></a>

## ULevelStreamingProfilingSubsystem::OnLevelStartedAsyncLoading

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 541 · function

```
void ULevelStreamingProfilingSubsystem::OnLevelStartedAsyncLoading(UWorld * World,const ULevelStreaming * StreamingLevel)
```

AST · строки 541–568

```
543 Если (!bIsTracking)
545   Завершает вызов без значения
548 Объявляет — TUniquePtr<FActiveLevel>& Level = ActiveLevels.FindOrAdd(StreamingLevel);
549 Если (!Level.IsValid())
551   Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls started loading while untracked.", *StreamingLevel->GetWorldAssetPackageName())
553   Записывает в Level значение MakeActiveLevel(StreamingLevel, ELevelState::QueuedForLoading)
556 Если (Level->State != ELevelState::QueuedForLoading)
558   Вызывает UE_LOGF(LogLevelStreamingProfiling, Error, "Streaming level %ls started loading in unexpected state %ls", *StreamingLevel->GetWorldAssetPackageName(), EnumToString(Level->State))
561 Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls: %ls started async loading", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName())
564 Объявляет — double Time = FPlatformTime::Seconds();
565 Записывает в LevelStats[Level->StatsIndex].bValid значение true
566 Записывает в LevelStats[Level->StatsIndex].TimeQueuedForLoading значение Time - Level->StateStartTime
567 Вызывает UpdateLevelState(*Level, StreamingLevel, ELevelState::Loading, FPlatformTime::Seconds())
```

<a id="sym-1347429"></a>

## ULevelStreamingProfilingSubsystem::OnLevelFinishedAsyncLoading

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 570 · function

```
void ULevelStreamingProfilingSubsystem::OnLevelFinishedAsyncLoading(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LoadedLevel)
```

AST · строки 570–620

```
572 Если (!bIsTracking)
574   Завершает вызов без значения
576 Объявляет — TUniquePtr<FActiveLevel>& Level = ActiveLevels.FindOrAdd(StreamingLevel);
577 Если (!Level.IsValid())
579   Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls finished loading while untracked.", *StreamingLevel->GetWorldAssetPackageName())
581   Записывает в Level значение MakeActiveLevel(StreamingLevel, ELevelState::Loading, LoadedLevel)
584 Объявляет — double Time = FPlatformTime::Seconds();
585 Если (Level->State == ELevelState::QueuedForLoading)
587   Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls: %ls finished async loading while queued - must have been found in memory.", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName())
591   Записывает в LevelStats[Level->StatsIndex].bValid значение true
592   Записывает в LevelStats[Level->StatsIndex].TimeQueuedForLoading значение Time - Level->StateStartTime
593   Вызывает UpdateLevelState(*Level, StreamingLevel, ELevelState::Loading, Time)
595 Иначе
595   Если (Level->State != ELevelState::Loading)
597     Вызывает UE_LOGF(LogLevelStreamingProfiling, Error, "Streaming level %ls finished loading in unexpected state %ls", *StreamingLevel->GetWorldAssetPackageName(), EnumToString(Level->State))
601 Если (!LoadedLevel)
603   Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls: %ls cancelled or failed async loading", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName())
606   Записывает в LevelStats[Level->StatsIndex].TimeLoading значение Time - Level->StateStartTime
607   Записывает в LevelStats[Level->StatsIndex].bValid значение true
608   Вызывает UpdateLevelState(*Level, StreamingLevel, ELevelState::None, Time)
609   Завершает вызов без значения
612 Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls: %ls finished async loading", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName())
615 Записывает в LevelStats[Level->StatsIndex].PackageNameOnDisk значение LoadedLevel->GetOutermost()->GetLoadedPath().GetPackageFName()
616 Записывает в LevelStats[Level->StatsIndex].PackageNameInMemory значение LoadedLevel->GetOutermost()->GetFName()
617 Записывает в LevelStats[Level->StatsIndex].bValid значение true
618 Записывает в LevelStats[Level->StatsIndex].TimeLoading значение Time - Level->StateStartTime
619 Вызывает UpdateLevelState(*Level, StreamingLevel, ELevelState::Loaded, Time)
```

<a id="sym-1347430"></a>

## ULevelStreamingProfilingSubsystem::OnLevelQueuedForAddToWorld

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 622 · function

```
void ULevelStreamingProfilingSubsystem::OnLevelQueuedForAddToWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LoadedLevel)
```

AST · строки 622–662

```
624 Если (!bIsTracking)
626   Завершает вызов без значения
629 Объявляет — TUniquePtr<FActiveLevel>& Level = ActiveLevels.FindOrAdd(StreamingLevel);
630 Если (!Level.IsValid())
633   Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls queued for adding to world while untracked.", *StreamingLevel->GetWorldAssetPackageName())
635   Записывает в Level значение MakeActiveLevel(StreamingLevel, ELevelState::Loaded, LoadedLevel)
638 Если (Level->State == ELevelState::RemovedFromWorld)
641   Объявляет — int32 OldIndex = Level->StatsIndex;
642   Записывает в Level->StatsIndex значение LevelStats.AddDefaulted()
643   Записывает в LevelStats[Level->StatsIndex] значение LevelStats[OldIndex]
644   Записывает в LevelStats[Level->StatsIndex].TimeQueueudForAddToWorld значение 0.0
645   Записывает в LevelStats[Level->StatsIndex].TimeAddingToWorld значение 0.0
646   Записывает в LevelStats[Level->StatsIndex].TimeInWorld значение 0.0
647   Записывает в LevelStats[Level->StatsIndex].TimeQueuedForRemoveFromWorld значение 0.0
648   Записывает в LevelStats[Level->StatsIndex].TimeRemovingFromWorld значение 0.0
650 Иначе
650   Если (Level->State != ELevelState::Loaded)
652     Вызывает UE_LOGF(LogLevelStreamingProfiling, Error, "Streaming level %ls queued for adding to world in unexpected state %ls", *StreamingLevel->GetWorldAssetPackageName(), EnumToString(Level->State))
656 Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls: %ls queued for adding to world", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName())
659 Объявляет — double Time = FPlatformTime::Seconds();
660 Записывает в LevelStats[Level->StatsIndex].bValid значение true
661 Вызывает UpdateLevelState(*Level, StreamingLevel, ELevelState::QueuedForAddToWorld, Time)
```

<a id="sym-1347431"></a>

## ULevelStreamingProfilingSubsystem::OnLevelUnqueuedForAddToWorld

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 664 · function

```
void ULevelStreamingProfilingSubsystem::OnLevelUnqueuedForAddToWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LoadedLevel)
```

AST · строки 664–692

```
666 Если (!bIsTracking)
668   Завершает вызов без значения
671 Объявляет — TUniquePtr<FActiveLevel>& Level = ActiveLevels.FindOrAdd(StreamingLevel);
672 Если (!Level.IsValid())
675   Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls unqueued for adding to world while untracked.", *StreamingLevel->GetWorldAssetPackageName())
677   Записывает в Level значение MakeActiveLevel(StreamingLevel, ELevelState::Loaded, LoadedLevel)
680 Если (Level->State != ELevelState::QueuedForAddToWorld)
682   Вызывает UE_LOGF(LogLevelStreamingProfiling, Error, "Streaming level %ls unqueud for adding to world in unexpected state %ls", *StreamingLevel->GetWorldAssetPackageName(), EnumToString(Level->State))
686 Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls: %ls unqueued for adding to world", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName())
689 Объявляет — double Time = FPlatformTime::Seconds();
690 Записывает в LevelStats[Level->StatsIndex].bValid значение true
691 Вызывает UpdateLevelState(*Level, StreamingLevel, ELevelState::Loaded, Time)
```

<a id="sym-1347432"></a>

## ULevelStreamingProfilingSubsystem::OnLevelStartedAddToWorld

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 694 · function

```
void ULevelStreamingProfilingSubsystem::OnLevelStartedAddToWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LoadedLevel)
```

AST · строки 694–723

```
696 Если (!bIsTracking || World != GetWorld())
698   Завершает вызов без значения
701 Объявляет — TUniquePtr<FActiveLevel>& Level = ActiveLevels.FindOrAdd(StreamingLevel);
702 Если (!Level.IsValid())
705   Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls started adding to world while untracked.", *StreamingLevel->GetWorldAssetPackageName())
707   Записывает в Level значение MakeActiveLevel(StreamingLevel, ELevelState::QueuedForAddToWorld, LoadedLevel)
710 Если (Level->State != ELevelState::QueuedForAddToWorld)
712   Вызывает UE_LOGF(LogLevelStreamingProfiling, Error, "Streaming level %ls started adding to world in unexpected state %ls", *StreamingLevel->GetWorldAssetPackageName(), EnumToString(Level->State))
716 Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls: %ls started adding to world", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName())
719 Объявляет — double Time = FPlatformTime::Seconds();
720 Записывает в LevelStats[Level->StatsIndex].bValid значение true
721 Записывает в LevelStats[Level->StatsIndex].TimeQueueudForAddToWorld значение Time - Level->StateStartTime
722 Вызывает UpdateLevelState(*Level, StreamingLevel, ELevelState::AddingToWorld, Time)
```

<a id="sym-1347433"></a>

## ULevelStreamingProfilingSubsystem::OnLevelFinishedAddToWorld

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 725 · function

```
void ULevelStreamingProfilingSubsystem::OnLevelFinishedAddToWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LoadedLevel)
```

AST · строки 725–801

```
727 Если (!bIsTracking)
729   Завершает вызов без значения
732 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FortStreamingProfiling.OnLevelFinishedAddToWorld)
734 Объявляет — TUniquePtr<FActiveLevel>& Level = ActiveLevels.FindOrAdd(StreamingLevel);
735 Если (!Level.IsValid())
738   Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls finished adding to world while untracked.", *StreamingLevel->GetWorldAssetPackageName())
740   Записывает в Level значение MakeActiveLevel(StreamingLevel, ELevelState::AddingToWorld, LoadedLevel)
743 Если (Level->State != ELevelState::AddingToWorld)
745   Вызывает UE_LOGF(LogLevelStreamingProfiling, Error, "Streaming level %ls finished adding to world in unexpected state %ls", *StreamingLevel->GetWorldAssetPackageName(), EnumToString(Level->State))
749 Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls: %ls finished adding to world", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName())
752 Объявляет — double Time = FPlatformTime::Seconds();
753 Записывает в LevelStats[Level->StatsIndex].bValid значение true
754 Записывает в LevelStats[Level->StatsIndex].TimeAddingToWorld значение Time - Level->StateStartTime
755 Записывает в Level->TimeAddedToWorld значение Time
757 Если (World && World->GetWorldPartition())
759   Объявляет — FBox CellBounds = LevelStats[Level->StatsIndex].CellBounds;
760   Если (CellBounds.IsValid)
762     Объявляет — double MinDistance = MAX_dbl;
763     Записывает в MinDistance значение MAX_dbl
764     Объявляет — FVector Location;
765     Перебор — for (const FWorldPartitionStreamingSource& Source : World->GetWorldPartition()->GetStreamingSources())
767       Объявляет — double Distance = CellBounds.ComputeSquaredDistanceToPoint(Source.Location);
768       Если (Distance < MinDistance)
770         Записывает в MinDistance значение Distance
771         Записывает в Location значение Source.Location
774     Если (MinDistance != MAX_dbl)
776       Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls %ls streamed in at distance %.0f from cell bounds", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName(), MinDistance)
778       Записывает в LevelStats[Level->StatsIndex].FinalStreamInDistance_Cell значение FMath::Sqrt(MinDistance)
779       Записывает в LevelStats[Level->StatsIndex].FinalStreamInLocation значение Location
783   Объявляет — FBox ContentBounds = LevelStats[Level->StatsIndex].ContentBounds;
784   Если (ContentBounds.IsValid)
786     Объявляет — double MinDistance = MAX_dbl;
787     Перебор — for (const FWorldPartitionStreamingSource& Source : World->GetWorldPartition()->GetStreamingSources())
789       Объявляет — double Distance = ContentBounds.ComputeSquaredDistanceToPoint(Source.Location);
790       Записывает в MinDistance значение FMath::Min(Distance, MinDistance)
792     Если (MinDistance != MAX_dbl)
794       Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls %ls streamed in at distance %.0f from content bounds", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName(), MinDistance)
796       Записывает в LevelStats[Level->StatsIndex].FinalStreamInDistance_Content значение FMath::Sqrt(MinDistance)
800 Вызывает UpdateLevelState(*Level, StreamingLevel, ELevelState::AddedToWorld, Time)
```

<a id="sym-1347434"></a>

## ULevelStreamingProfilingSubsystem::OnLevelQueuedForRemoveFromWorld

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 803 · function

```
void ULevelStreamingProfilingSubsystem::OnLevelQueuedForRemoveFromWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LoadedLevel)
```

AST · строки 803–831

```
805 Если (!bIsTracking)
807   Завершает вызов без значения
810 Объявляет — TUniquePtr<FActiveLevel>& Level = ActiveLevels.FindOrAdd(StreamingLevel);
811 Если (!Level.IsValid())
814   Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls queued for removing from world while untracked.", *StreamingLevel->GetWorldAssetPackageName())
816   Записывает в Level значение MakeActiveLevel(StreamingLevel, ELevelState::AddedToWorld, LoadedLevel)
819 Если (Level->State != ELevelState::AddedToWorld)
821   Вызывает UE_LOGF(LogLevelStreamingProfiling, Error, "Streaming level %ls queued for removing from world in unexpected state %ls", *StreamingLevel->GetWorldAssetPackageName(), EnumToString(Level->State))
825 Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls: %ls queued for removing from world", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName())
828 Объявляет — double Time = FPlatformTime::Seconds();
829 Записывает в LevelStats[Level->StatsIndex].bValid значение true
830 Вызывает UpdateLevelState(*Level, StreamingLevel, ELevelState::QueuedForRemoveFromWorld, Time)
```

<a id="sym-1347435"></a>

## ULevelStreamingProfilingSubsystem::OnLevelUnqueuedForRemoveFromWorld

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 833 · function

```
void ULevelStreamingProfilingSubsystem::OnLevelUnqueuedForRemoveFromWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LoadedLevel)
```

AST · строки 833–861

```
835 Если (!bIsTracking)
837   Завершает вызов без значения
840 Объявляет — TUniquePtr<FActiveLevel>& Level = ActiveLevels.FindOrAdd(StreamingLevel);
841 Если (!Level.IsValid())
844   Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls unqueued for removing from world while untracked.", *StreamingLevel->GetWorldAssetPackageName())
846   Записывает в Level значение MakeActiveLevel(StreamingLevel, ELevelState::QueuedForRemoveFromWorld, LoadedLevel)
849 Если (Level->State != ELevelState::QueuedForRemoveFromWorld)
851   Вызывает UE_LOGF(LogLevelStreamingProfiling, Error, "Streaming level %ls unqueued for removing from world in unexpected state %ls", *StreamingLevel->GetWorldAssetPackageName(), EnumToString(Level->State))
855 Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls: %ls unqueued for removing from world", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName())
858 Объявляет — double Time = FPlatformTime::Seconds();
859 Записывает в LevelStats[Level->StatsIndex].bValid значение true
860 Вызывает UpdateLevelState(*Level, StreamingLevel, ELevelState::AddedToWorld, Time)
```

<a id="sym-1347436"></a>

## ULevelStreamingProfilingSubsystem::OnLevelStartedRemoveFromWorld

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 863 · function

```
void ULevelStreamingProfilingSubsystem::OnLevelStartedRemoveFromWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel *)
```

AST · строки 863–894

```
865 Если (!bIsTracking || World != GetWorld())
867   Завершает вызов без значения
870 Объявляет — TUniquePtr<FActiveLevel>& Level = ActiveLevels.FindOrAdd(StreamingLevel);
871 Если (!Level.IsValid())
874   Завершает вызов без значения
877 Если (Level->State != ELevelState::QueuedForRemoveFromWorld)
879   Вызывает UE_LOGF(LogLevelStreamingProfiling, Error, "Streaming level %ls started removing from world in unexpected state %ls", *StreamingLevel->GetWorldAssetPackageName(), EnumToString(Level->State))
883 Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls: %ls started removing from world", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName())
886 Объявляет — double Time = FPlatformTime::Seconds();
887 Записывает в LevelStats[Level->StatsIndex].bValid значение true
888 Записывает в LevelStats[Level->StatsIndex].TimeQueuedForRemoveFromWorld значение Time - Level->StateStartTime
889 Если (Level->TimeAddedToWorld)
891   Записывает в LevelStats[Level->StatsIndex].TimeInWorld значение Time - Level->TimeAddedToWorld.GetValue()
893 Вызывает UpdateLevelState(*Level, StreamingLevel, ELevelState::RemovingFromWorld, Time)
```

<a id="sym-1347437"></a>

## ULevelStreamingProfilingSubsystem::OnLevelFinishedRemoveFromWorld

Source/Runtime/Engine/Private/ProfilingDebugging/LevelStreamingProfilingSubsystem.cpp, строка 896 · function

```
void ULevelStreamingProfilingSubsystem::OnLevelFinishedRemoveFromWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel *)
```

AST · строки 896–923

```
898 Если (!bIsTracking)
900   Завершает вызов без значения
903 Объявляет — TUniquePtr<FActiveLevel>& Level = ActiveLevels.FindOrAdd(StreamingLevel);
904 Если (!Level.IsValid())
907   Завершает вызов без значения
910 Если (Level->State != ELevelState::RemovingFromWorld)
912   Вызывает UE_LOGF(LogLevelStreamingProfiling, Error, "Streaming level %ls started removing from world in unexpected state %ls", *StreamingLevel->GetWorldAssetPackageName(), EnumToString(Level->State))
916 Вызывает UE_LOGF(LogLevelStreamingProfiling, Verbose, "Streaming level %ls: %ls finished removing from world", *StreamingLevel->GetName(), *StreamingLevel->GetWorldAssetPackageName())
919 Объявляет — double Time = FPlatformTime::Seconds();
920 Записывает в LevelStats[Level->StatsIndex].bValid значение true
921 Записывает в LevelStats[Level->StatsIndex].TimeRemovingFromWorld значение Time - Level->StateStartTime
922 Вызывает UpdateLevelState(*Level, StreamingLevel, ELevelState::RemovedFromWorld, Time)
```

<a id="sym-1347438"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/ProfilingDebugging/MallocLeakReporter.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLeakDetector,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1347439"></a>

## FMallocLeakReporter::Get

Source/Runtime/Engine/Private/ProfilingDebugging/MallocLeakReporter.cpp, строка 11 · function

```
FMallocLeakReporter & FMallocLeakReporter::Get()
```

Границы Ctags · строки 11–15

```
13 Объявляет — static FMallocLeakReporter Singleton;
14 Возвращает Singleton
```

<a id="sym-1347440"></a>

## FMallocLeakReporter::FMallocLeakReporter

Source/Runtime/Engine/Private/ProfilingDebugging/MallocLeakReporter.cpp, строка 17 · function

```
FMallocLeakReporter::FMallocLeakReporter()
```

AST · строки 17–30

```
18 Инициализирует — : Enabled(false) , ReportCount(0)
22 Записывает в DefaultLeakReportOptions.OnlyNonDeleters значение true
23 Записывает в DefaultLeakReportOptions.RateFilter значение 0.1f
24 Записывает в DefaultLeakReportOptions.SizeFilter значение 512 * 1024
25 Записывает в DefaultLeakReportOptions.SortBy значение FMallocLeakReportOptions::ESortOption::SortRate
28 Записывает в DefaultAllocReportOptions.SizeFilter значение 1024 * 1024
29 Записывает в DefaultAllocReportOptions.SortBy значение FMallocLeakReportOptions::ESortOption::SortSize
```

<a id="sym-1347441"></a>

## FMallocLeakReporter::Start

Source/Runtime/Engine/Private/ProfilingDebugging/MallocLeakReporter.cpp, строка 32 · function

```
void FMallocLeakReporter::Start(int32 FilterSize,float ReportOnTime)
```

AST · строки 32–68

```
35 Если (Enabled)
37   Вызывает Stop()
40 Ветка препроцессора — #if !MALLOC_LEAKDETECTION || PLATFORM_USES_FIXED_GMalloc_CLASS
42   Вызывает UE_LOGF(LogLeakDetector, Error, "Cannot track leaks, MALLOC_LEAKDETECTION=%d, PLATFORM_USES_FIXED_GMalloc_CLASS=%d (should be set as 1 & 0 in your Game<Config>Target.cs file)", MALLOC_LEAKDETECTION, PLATFORM_USES_FIXED_GMalloc_CLASS)
45   Ветка препроцессора — #else
46     Вызывает UE_LOGF(LogLeakDetector, Log, "Started Tracking Allocations > %d KiB", FilterSize / 1024)
47     Вызывает FMallocLeakDetection::Get().SetAllocationCollection(true, FilterSize)
50     Записывает в CheckpointTicker значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this](const float TimeDelta) { Checkpoint(); return Enabled; }), 120.0f)
57     Если (ReportOnTime > 0.0f)
59       Записывает в ReportTicker значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this](const float TimeDelta) { WriteReports(); return true; }), ReportOnTime)
66     Записывает в Enabled значение true
```

<a id="sym-1347442"></a>

## FMallocLeakReporter::Start::__anone4baefc50102

Source/Runtime/Engine/Private/ProfilingDebugging/MallocLeakReporter.cpp, строка 51 · function

```
FMallocLeakReporter::Start::__anone4baefc50102(const float TimeDelta)
```

Лямбда AST · строки 51–54

```
50 Захват лямбды — [this]
52 Вызывает Checkpoint()
53 Возвращает Enabled
```

<a id="sym-1347443"></a>

## FMallocLeakReporter::Start::__anone4baefc50202

Source/Runtime/Engine/Private/ProfilingDebugging/MallocLeakReporter.cpp, строка 60 · function

```
FMallocLeakReporter::Start::__anone4baefc50202(const float TimeDelta)
```

Лямбда AST · строки 60–63

```
59 Захват лямбды — [this]
61 Вызывает WriteReports()
62 Возвращает true
```

<a id="sym-1347444"></a>

## FMallocLeakReporter::Stop

Source/Runtime/Engine/Private/ProfilingDebugging/MallocLeakReporter.cpp, строка 70 · function

```
void FMallocLeakReporter::Stop()
```

AST · строки 70–89

```
72 Если (!Enabled)
74   Завершает вызов без значения
77 Ветка препроцессора — #if MALLOC_LEAKDETECTION
78   Вызывает UE_LOGF(LogLeakDetector, Log, "Stopped tracking allocations")
79   Вызывает FMallocLeakDetection::Get().SetAllocationCollection(false)
81   Вызывает FTSTicker::RemoveTicker(CheckpointTicker)
82   Вызывает FTSTicker::RemoveTicker(ReportTicker)
84   Вызывает CheckpointTicker.Reset()
85   Вызывает ReportTicker.Reset()
87   Записывает в Enabled значение false
```

<a id="sym-1347445"></a>

## FMallocLeakReporter::Clear

Source/Runtime/Engine/Private/ProfilingDebugging/MallocLeakReporter.cpp, строка 91 · function

```
void FMallocLeakReporter::Clear()
```

AST · строки 91–96

```
93 Ветка препроцессора — #if MALLOC_LEAKDETECTION
94   Вызывает FMallocLeakDetection::Get().ClearData()
```

<a id="sym-1347446"></a>

## FMallocLeakReporter::Checkpoint

Source/Runtime/Engine/Private/ProfilingDebugging/MallocLeakReporter.cpp, строка 98 · function

```
void FMallocLeakReporter::Checkpoint()
```

AST · строки 98–105

```
100 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMallocLeakDetection_Checkpoint)
102 Ветка препроцессора — #if MALLOC_LEAKDETECTION
103   Вызывает FMallocLeakDetection::Get().CheckpointLinearFit()
```

<a id="sym-1347447"></a>

## FMallocLeakReporter::WriteReports

Source/Runtime/Engine/Private/ProfilingDebugging/MallocLeakReporter.cpp, строка 107 · function

```
int32 FMallocLeakReporter::WriteReports(const uint32 ReportFlags)
```

AST · строки 107–147

```
109 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMallocLeakReporter_WriteReports)
111 Объявляет — FString MapName = FPaths::GetBaseFilename(GWorld->GetName());
113 Объявляет — FString BaseName = FString::Printf(TEXT("%03d_%s"), ReportCount++, *MapName);
114 Объявляет — FString LeakName = BaseName + TEXT("_Leaks.txt");
115 Объявляет — FString AllocName = BaseName + TEXT("_Allocs.txt");
118 Объявляет — int32 LeakCount = WriteReport(*LeakName, DefaultLeakReportOptions);
120 Если (LeakCount > 0)
122   Вызывает UE_LOGF(LogLeakDetector, Log, "Found %d leaks, report written to %ls", LeakCount, *LeakName)
124   Вызывает ReportDelegate.Broadcast(ReportCount, LeakCount)
126 Иначе
128   Вызывает UE_LOGF(LogLeakDetector, Log, "No leaks found")
132 Если (ReportFlags & EReportOption::ReportAllocs)
134   Вызывает WriteReport(*AllocName, DefaultAllocReportOptions)
138 Ветка препроцессора — #if !UE_BUILD_SHIPPING
139   Если (ReportFlags & EReportOption::ReportMemReport)
141     Объявляет — FString Args = FString::Printf(TEXT(" -full -name=%s"), *BaseName);
142     Вызывает GEngine->HandleMemReportCommand(*Args, *GLog, GWorld)
146 Возвращает LeakCount
```

<a id="sym-1347448"></a>

## FMallocLeakReporter::WriteReport

Source/Runtime/Engine/Private/ProfilingDebugging/MallocLeakReporter.cpp, строка 149 · function

```
int32 FMallocLeakReporter::WriteReport(const TCHAR * ReportName,const FMallocLeakReportOptions & Options)
```

AST · строки 149–157

```
151 Ветка препроцессора — #if MALLOC_LEAKDETECTION
152   Возвращает FMallocLeakDetection::Get().DumpOpenCallstacks(ReportName, Options)
153   Ветка препроцессора — #else
154     Вызывает UE_LOGF(LogLeakDetector, Log, "Cannot report leaks. MALLOC_LEAKDETECTION=0")
155     Возвращает 0
```

<a id="sym-1347449"></a>

## __anone4baefc50302

Source/Runtime/Engine/Private/ProfilingDebugging/MallocLeakReporter.cpp, строка 166 · function

```
__anone4baefc50302(const TArray<FString>& Args)
```

Лямбда AST · строки 166–177

```
166 Захват лямбды — []
167 Объявляет — FString ArgString = FString::Join(Args, TEXT(" "));
168 Объявляет — int32 Size = 0;
169 Объявляет — float ReportTime = 0;
170 Вызывает FParse::Value(*ArgString, TEXT("size="), Size)
171 Вызывает FParse::Value(*ArgString, TEXT("report="), ReportTime)
174 Вызывает FMallocLeakReporter::Get().Start(Size * 1024, ReportTime)
176 Вызывает UE_LOGF(LogConsoleResponse, Display, "Tracking allocations >= %d KiB and reporting every %f seconds", Size, ReportTime)
```

<a id="sym-1347450"></a>

## __anone4baefc50402

Source/Runtime/Engine/Private/ProfilingDebugging/MallocLeakReporter.cpp, строка 183 · function

```
__anone4baefc50402()
```

Лямбда AST · строки 183–186

```
183 Захват лямбды — []
184 Вызывает FMallocLeakReporter::Get().Stop()
185 Вызывает UE_LOGF(LogConsoleResponse, Display, "Stopped tracking allocations.")
```

<a id="sym-1347451"></a>

## __anone4baefc50502

Source/Runtime/Engine/Private/ProfilingDebugging/MallocLeakReporter.cpp, строка 192 · function

```
__anone4baefc50502()
```

Лямбда AST · строки 192–195

```
192 Захват лямбды — []
193 Вызывает FMallocLeakReporter::Get().Clear()
194 Вызывает UE_LOGF(LogConsoleResponse, Display, "Cleared recorded data.")
```

<a id="sym-1347452"></a>

## __anone4baefc50602

Source/Runtime/Engine/Private/ProfilingDebugging/MallocLeakReporter.cpp, строка 201 · function

```
__anone4baefc50602()
```

Лямбда AST · строки 201–204

```
201 Захват лямбды — []
202 Вызывает FMallocLeakReporter::Get().WriteReports()
203 Вызывает UE_LOGF(LogConsoleResponse, Display, "Wrote out memory reports")
```

<a id="sym-1347453"></a>

## __anon8d2387e20102

Source/Runtime/Engine/Private/ProfilingDebugging/StreamableManagerProfiling.cpp, строка 26 · function

```
__anon8d2387e20102(IConsoleVariable* CVar)
```

Лямбда AST · строки 26–28

```
25 Захват лямбды — []
27 Вызывает FStreamableManagerProfiling::TryInitialize()
```

<a id="sym-1347454"></a>

## FStreamableManagerProfiling::TryInitialize

Source/Runtime/Engine/Private/ProfilingDebugging/StreamableManagerProfiling.cpp, строка 50 · function

```
void FStreamableManagerProfiling::TryInitialize()
```

AST · строки 50–76

```
52 Если (!GStreamableManagerProfilingEnabled)
54   Если (bIsInitialized)
56     Вызывает FCoreDelegates::OnAsyncLoadingFlushUpdate.Remove(OnAsyncLoadingFlushedHandle)
57     Вызывает FCoreUObjectDelegates::PreLoadMap.Remove(OnPreMapLoadHandle)
58     Вызывает OnAsyncLoadingFlushedHandle.Reset()
59     Вызывает OnPreMapLoadHandle.Reset()
61     Записывает в bIsInitialized значение false
62     Вызывает Reset()
65 Иначе
67   Если (!bIsInitialized)
69     Записывает в OnAsyncLoadingFlushedHandle значение FCoreDelegates::OnAsyncLoadingFlushUpdate.AddStatic(&FStreamableManagerProfiling::OnAsyncLoadingFlushed)
70     Записывает в OnPreMapLoadHandle значение FCoreUObjectDelegates::PreLoadMap.AddStatic(&FStreamableManagerProfiling::HandlePreLoadMap)
72     Вызывает Reset()
73     Записывает в bIsInitialized значение true
```

<a id="sym-1347455"></a>

## FStreamableManagerProfiling::OnStreamableQueuedForAsyncLoad

Source/Runtime/Engine/Private/ProfilingDebugging/StreamableManagerProfiling.cpp, строка 78 · function

```
void FStreamableManagerProfiling::OnStreamableQueuedForAsyncLoad()
```

AST · строки 78–85

```
80 Если (bIsInitialized)
82   Вызывает StreamablesInFlight.fetch_add(1, std::memory_order_relaxed)
83   Вызывает TotalStreamablesQueued.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1347456"></a>

## FStreamableManagerProfiling::OnStreamableCompleted

Source/Runtime/Engine/Private/ProfilingDebugging/StreamableManagerProfiling.cpp, строка 87 · function

```
void FStreamableManagerProfiling::OnStreamableCompleted(double Time)
```

AST · строки 87–97

```
89 Если (bIsInitialized)
91   Вызывает check(FStreamableManagerProfiling::StreamablesInFlight)
92   Вызывает StreamablesInFlight.fetch_sub(1, std::memory_order_relaxed)
94   Вызывает AtomicDoubleFetchAdd(TotalStreamableProcessingTime, Time)
95   Вызывает TotalStreamableProcessingTimeCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1347457"></a>

## FStreamableManagerProfiling::OnStreamablesCancelled

Source/Runtime/Engine/Private/ProfilingDebugging/StreamableManagerProfiling.cpp, строка 99 · function

```
void FStreamableManagerProfiling::OnStreamablesCancelled(int32 NumCancelled)
```

AST · строки 99–105

```
101 Если (bIsInitialized)
103   Вызывает TotalStreamablesCancelled.fetch_add(NumCancelled, std::memory_order_relaxed)
```

<a id="sym-1347458"></a>

## FStreamableManagerProfiling::OnJITLoaderCreated

Source/Runtime/Engine/Private/ProfilingDebugging/StreamableManagerProfiling.cpp, строка 107 · function

```
void FStreamableManagerProfiling::OnJITLoaderCreated()
```

AST · строки 107–113

```
109 Если (bIsInitialized)
111   Вызывает JITLoadersActive.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1347459"></a>

## FStreamableManagerProfiling::OnJITLoaderDestroyed

Source/Runtime/Engine/Private/ProfilingDebugging/StreamableManagerProfiling.cpp, строка 115 · function

```
void FStreamableManagerProfiling::OnJITLoaderDestroyed()
```

AST · строки 115–121

```
117 Если (bIsInitialized)
119   Вызывает JITLoadersActive.fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-1347460"></a>

## FStreamableManagerProfiling::OnAsyncLoadingFlushed

Source/Runtime/Engine/Private/ProfilingDebugging/StreamableManagerProfiling.cpp, строка 123 · function

```
void FStreamableManagerProfiling::OnAsyncLoadingFlushed()
```

AST · строки 123–144

```
125 Вызывает check(IsInGameThread())
126 Вызывает check(bIsInitialized)
128 Объявляет — const float AvgStreamableProcessingTime = TotalStreamableProcessingTime.load(std::memory_order_relaxed) / FMath::Max(TotalStreamableProcessingTimeCount.load(std::memory_order_relaxed), 1);
130 Вызывает TRACE_COUNTER_SET(JITLoadersActive, JITLoadersActive)
131 Вызывает TRACE_COUNTER_SET(StreamablesInFlight, StreamablesInFlight)
132 Вызывает TRACE_COUNTER_SET(TotalStreamablesQueued, TotalStreamablesQueued)
133 Вызывает TRACE_COUNTER_SET(TotalStreamablesCancelled, TotalStreamablesCancelled)
134 Вызывает TRACE_COUNTER_SET(AvgStreamableProcessingTime, AvgStreamableProcessingTime)
136 Вызывает CSV_CUSTOM_STAT(StreamableManager, JITLoadersActive, JITLoadersActive, ECsvCustomStatOp::Set)
137 Вызывает CSV_CUSTOM_STAT(StreamableManager, StreamablesInFlight, StreamablesInFlight, ECsvCustomStatOp::Set)
138 Вызывает CSV_CUSTOM_STAT(StreamableManager, TotalStreamablesQueued, TotalStreamablesQueued, ECsvCustomStatOp::Set)
139 Вызывает CSV_CUSTOM_STAT(StreamableManager, TotalStreamablesCancelled, TotalStreamablesCancelled, ECsvCustomStatOp::Set)
140 Вызывает CSV_CUSTOM_STAT(StreamableManager, AvgStreamableProcessingTime, AvgStreamableProcessingTime, ECsvCustomStatOp::Set)
142 Записывает в TotalStreamableProcessingTime значение 0.0
143 Записывает в TotalStreamableProcessingTimeCount значение 0
```

<a id="sym-1347461"></a>

## FStreamableManagerProfiling::HandlePreLoadMap

Source/Runtime/Engine/Private/ProfilingDebugging/StreamableManagerProfiling.cpp, строка 146 · function

```
void FStreamableManagerProfiling::HandlePreLoadMap(const FString & MapName)
```

AST · строки 146–154

```
148 Вызывает check(IsInGameThread())
149 Вызывает check(bIsInitialized)
152 Записывает в TotalStreamablesQueued значение 0
153 Записывает в TotalStreamablesCancelled значение 0
```

<a id="sym-1347462"></a>

## FStreamableManagerProfiling::Reset

Source/Runtime/Engine/Private/ProfilingDebugging/StreamableManagerProfiling.cpp, строка 156 · function

```
void FStreamableManagerProfiling::Reset()
```

AST · строки 156–164

```
158 Записывает в JITLoadersActive значение 0
159 Записывает в StreamablesInFlight значение 0
160 Записывает в TotalStreamablesQueued значение 0
161 Записывает в TotalStreamablesCancelled значение 0
162 Записывает в TotalStreamableProcessingTime значение 0.0
163 Записывает в TotalStreamableProcessingTimeCount значение 0
```

<a id="sym-1347463"></a>

## FTraceHitches::Exec_Runtime

Source/Runtime/Engine/Private/ProfilingDebugging/TraceHitches.cpp, строка 24 · function

```
bool FTraceHitches::Exec_Runtime(UWorld *,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 24–32

```
26 Если (FParse::Command(&Cmd, TEXT("snapshothitches")))
28   Вызывает HandleCommand(Cmd, Ar)
29   Возвращает true
31 Возвращает false
```

<a id="sym-1347464"></a>

## FTraceHitches::HandleCommand

Source/Runtime/Engine/Private/ProfilingDebugging/TraceHitches.cpp, строка 34 · function

```
void FTraceHitches::HandleCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 34–71

```
36 Ветка препроцессора — #if 0
37   Объявляет — bool bIsTest = FString(Cmd).Find(TEXT("-test")) != INDEX_NONE;
38   Если (bIsTest)
40     Вызывает FPlatformProcess::Sleep(1.0f)
41     Завершает вызов без значения
45 Объявляет — static bool bIsActive = false;
46 Объявляет — bool bIsStart = FString(Cmd).Find(TEXT("-start")) != INDEX_NONE;
47 Объявляет — bool bIsStop = FString(Cmd).Find(TEXT("-stop")) != INDEX_NONE;
49 Если (bIsStart && bIsActive)
50   Завершает вызов без значения
52 Если (bIsStop && !bIsActive)
53   Завершает вызов без значения
55 Объявляет — FStatsThreadState& Stats = FStatsThreadState::GetLocalState();
56 Если (bIsStart)
60   Вызывает FTraceAuxiliary::DisableChannels(TEXT("Screenshot"))
61   Записывает в SnapshotHitchesHandle значение Stats.NewFrameDelegate.AddStatic(&FTraceHitches::SnapshotFrameOnHitch)
62   Вызывает UE_LOGF(LogEngine, Display, "Enabled automatic hitch snapshots")
63   Записывает в bIsActive значение true
65 Иначе
65   Если (bIsStop)
67     Вызывает Stats.NewFrameDelegate.Remove(SnapshotHitchesHandle)
68     Вызывает UE_LOGF(LogEngine, Display, "Disabled automatic hitch snapshots")
69     Записывает в bIsActive значение false
```

<a id="sym-1347465"></a>

## FTraceHitches::SnapshotFrameOnHitch

Source/Runtime/Engine/Private/ProfilingDebugging/TraceHitches.cpp, строка 73 · function

```
void FTraceHitches::SnapshotFrameOnHitch(int64 Frame)
```

AST · строки 73–103

```
77 Объявляет — static int64 LastHitchFrame = -ScreenshotFrameLag;
78 Если ( LastHitchFrame + ScreenshotFrameLag > Frame )
80   Завершает вызов без значения
83 Объявляет — FStatsThreadState& Stats = FStatsThreadState::GetLocalState();
85 Объявляет — const double GameThreadTime = FPlatformTime::ToSeconds((uint64)Stats.GetFastThreadFrameTime(Frame, EThreadType::Game));
86 Объявляет — const double RenderThreadTime = FPlatformTime::ToSeconds((uint64)Stats.GetFastThreadFrameTime(Frame, EThreadType::Renderer));
87 Объявляет — const float HitchThresholdSecs = GHitchThresholdMS * 0.001f;
89 Если ((GameThreadTime > HitchThresholdSecs) || (RenderThreadTime > HitchThresholdSecs))
91   Вызывает TRACE_BOOKMARK(TEXT("Hitch detected"))
92   Объявляет — FString OutputPathRel = FPaths::Combine(FPaths::ProfilingDir(), TEXT("Hitches"), FApp::GetInstanceId().ToString());
93   Объявляет — FString OutputPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*OutputPathRel);
94   Объявляет — FString SnapshotFile = FPaths::Combine(OutputPath, FString::Printf(TEXT("Frame-%lld.utrace"), Frame));
95   Объявляет — FString ScreenshotFile = FPaths::Combine(OutputPath, FString::Printf(TEXT("Frame-%lld.png"), Frame));
97   Вызывает FTraceAuxiliary::WriteSnapshot(*SnapshotFile)
98   Вызывает FScreenshotRequest::RequestScreenshot(ScreenshotFile, true, false, false)
99   Вызывает UE_LOGF(LogEngine, Display, "Hitch detected on frame %lld, snapshot saved in '%ls'.", Frame, *SnapshotFile)
101   Записывает в LastHitchFrame значение Frame
```

<a id="sym-1347466"></a>

## TraceScreenshotCommandCallback

Source/Runtime/Engine/Private/ProfilingDebugging/TraceScreenshot.cpp, строка 18 · function

```
void TraceScreenshotCommandCallback(const TArray<FString> & Args)
```

AST · строки 18–63

```
20 Объявляет — FString Name;
21 Объявляет — bool bShowUI = false;
23 Если (Args.Num() == 1)
25   Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
28   Если (FCString::Stricmp(*Args[0], TEXT("true")) == 0 || FCString::Stricmp(*Args[0], TEXT("on")) == 0 || FCString::Stricmp(*Args[0], TEXT("yes")) == 0 || FCString::Stricmp(*Args[0], TEXT("1")) == 0 || FCString::Stricmp(*Args[0], *CoreTexts.True.ToString()) == 0 || FCString::Stricmp(*Args[0], *CoreTexts.Yes.ToString()) == 0)
35     Записывает в bShowUI значение true
37   Иначе
37     Если (FCString::Stricmp(*Args[0], TEXT("false")) == 0 || FCString::Stricmp(*Args[0], TEXT("off")) == 0 || FCString::Stricmp(*Args[0], TEXT("no")) == 0 || FCString::Stricmp(*Args[0], TEXT("0")) == 0 || FCString::Stricmp(*Args[0], *CoreTexts.False.ToString()) == 0 || FCString::Stricmp(*Args[0], *CoreTexts.No.ToString()) == 0)
44       Записывает в bShowUI значение false
46     Иначе
48       Записывает в Name значение Args[0]
51 Иначе
51   Если (Args.Num() == 2)
53     Записывает в Name значение Args[0]
54     Записывает в bShowUI значение FCString::ToBool(*Args[1])
56   Иначе
56     Если (Args.Num() > 2)
58       Вызывает UE_LOGF(LogConsoleResponse, Warning, "Invalid arguments. Usage: Trace.Screenshot [Name] [bShowUI]")
59       Завершает вызов без значения
62 Вызывает FTraceScreenshot::RequestScreenshot(Name, bShowUI, LogConsoleResponse)
```

<a id="sym-1347467"></a>

## FTraceScreenshot::RequestScreenshot

Source/Runtime/Engine/Private/ProfilingDebugging/TraceScreenshot.cpp, строка 73 · function

```
void FTraceScreenshot::RequestScreenshot(FString Name,bool bShowUI,const FLogCategoryAlias & LogCategory)
```

AST · строки 73–97

```
75 Если (!SHOULD_TRACE_SCREENSHOT())
77   Вызывает UE_LOG_REF(LogCategory, Error, TEXT("Could not trace screenshot because the screenshot trace channel is off. Turn it on using \"Trace.Enable Screenshot\"."))
78   Завершает вызов без значения
81 Записывает в bSuppressWritingToFile значение true
83 Если (Name.IsEmpty())
85   Записывает в Name значение FDateTime::Now().ToString(TEXT("Screenshot_%Y%m%d_%H%M%S"))
87 Объявляет — constexpr bool bAddUniqueSuffix = false;
88 Вызывает FScreenshotRequest::RequestScreenshot(Name, bShowUI, bAddUniqueSuffix)
90 Ветка препроцессора — #if WITH_EDITOR
92   Если (GEditor && !GEditor->IsPlayingSessionInEditor())
94     Вызывает GEditor->RedrawAllViewports(/*bInvalidateHitProxies =*/false)
```

<a id="sym-1347468"></a>

## ImageUtilsImageResize

Source/Runtime/Engine/Private/ProfilingDebugging/TraceScreenshot.cpp, строка 99 · function

```
void ImageUtilsImageResize(int32 SrcWidth,int32 SrcHeight,const TArray<FColor> & SrcData,int32 DstWidth,int32 DstHeight,TArray<FColor> & DstData,bool bLinearSpace)
```

AST · строки 99–103

```
101 Объявляет — const bool bOpaqueAlpha = true;
102 Вызывает FImageUtils::ImageResize(SrcWidth, SrcHeight, SrcData, DstWidth, DstHeight, DstData, bLinearSpace, bOpaqueAlpha)
```

<a id="sym-1347469"></a>

## ImageUtilsCompressImageArrayWrapper

Source/Runtime/Engine/Private/ProfilingDebugging/TraceScreenshot.cpp, строка 105 · function

```
void ImageUtilsCompressImageArrayWrapper(int32 ImageWidth,int32 ImageHeight,const TArrayView64<const FColor> & SrcData,TArray64<uint8> & DstData)
```

Передаёт управление FImageUtils::PNGCompressImageArray с аргументами ImageWidth, ImageHeight, SrcData, DstData. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает FImageUtils::PNGCompressImageArray(ImageWidth, ImageHeight, SrcData, DstData)
```

<a id="sym-1347470"></a>

## ImageUtilsImageResize

Source/Runtime/Engine/Private/ProfilingDebugging/TraceScreenshot.cpp, строка 110 · function

```
void ImageUtilsImageResize(int32 SrcWidth,int32 SrcHeight,const TArray64<FLinearColor> & SrcData,int32 DstWidth,int32 DstHeight,TArray64<FLinearColor> & DstData,bool)
```

Передаёт управление FImageUtils::ImageResize с аргументами SrcWidth, SrcHeight, SrcData, DstWidth, DstHeight, DstData. Сам вызов записан как отдельная инструкция.

AST · строки 110–114

```
113 Вызывает FImageUtils::ImageResize(SrcWidth, SrcHeight, SrcData, DstWidth, DstHeight, DstData)
```

<a id="sym-1347471"></a>

## ImageUtilsCompressImageArrayWrapper

Source/Runtime/Engine/Private/ProfilingDebugging/TraceScreenshot.cpp, строка 116 · function

```
void ImageUtilsCompressImageArrayWrapper(int32 ImageWidth,int32 ImageHeight,const TArrayView64<const FLinearColor> & SrcData,TArray64<uint8> & DstData)
```

AST · строки 116–120

```
118 Объявляет — FImageView TmpImageView(SrcData.GetData(), ImageWidth, ImageHeight);
119 Вызывает FImageUtils::CompressImage(DstData, TEXT(".exr"), TmpImageView)
```

<a id="sym-1347472"></a>

## TraceScreenshotInternal

Source/Runtime/Engine/Private/ProfilingDebugging/TraceScreenshot.cpp, строка 124 · function

```
void TraceScreenshotInternal(int32 InSizeX,int32 InSizeY,const TArray<FColorType> & InImageData,const FString & InScreenshotName,int32 DesiredX,TChannelType OpaqueAlphaValue)
```

AST · строки 124–173

```
127 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ScreenshotTracing_Prepare)
128 Объявляет — FString ScreenshotName = FPaths::GetBaseFilename(InScreenshotName);
130 Если (ScreenshotName.IsEmpty())
132   Записывает в ScreenshotName значение FDateTime::Now().ToString(TEXT("Screenshot_%Y%m%d_%H%M%S"))
135 Вызывает UE_LOGF(LogCore, Display, "Tracing Screenshot \"%ls\" taken with size: %d x %d", *ScreenshotName, InSizeX, InSizeY)
137 Объявляет — uint64 Cycles = FPlatformTime::Cycles64();
138 Объявляет — FResizedColorArrayType* ImageCopy = new FResizedColorArrayType(InImageData);
140 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [ImageCopy, Cycles, ScreenshotName, InSizeX, InSizeY, DesiredX, OpaqueAlphaValue] { TRACE_CPUPROFILER_EVENT_SCOPE(ScreenshotTracing_Execute); // Set full alpha on the bitmap for (FColorType& Pixel : *ImageCopy) { Pixel.A = OpaqueAlphaValue; } TArray64<uint8> CompressedBitmap; if (DesiredX > 0 && InSizeX != DesiredX) { int32 ResizedX = FMath::Min(640, InSizeX); int32 ResizedY = (InSizeY * ResizedX) / InSizeX; FResizedColorArrayType ResizedImage; ResizedImage.SetNum(ResizedX * ResizedY); ImageUtilsImageResize(InSizeX, InSizeY, *ImageCopy, ResizedX, ResizedY, ResizedImage, true); ImageUtilsCompressImageArrayWrapper(ResizedX, ResizedY, TArrayView64<const FColorType>(ResizedImage.GetData(), ResizedImage.Num()), CompressedBitmap); TRACE_SCREENSHOT(*ScreenshotName, Cycles, ResizedX, ResizedY, CompressedBitmap); } else { ImageUtilsCompressImageArrayWrapper(InSizeX, InSizeY, TArrayView64<const FColorType>(ImageCopy->GetData(), ImageCopy->Num()), CompressedBitmap); TRACE_SCREENSHOT(*ScreenshotName, Cycles, InSizeX, InSizeY, CompressedBitmap); } delete ImageCopy; })
```

<a id="sym-1347473"></a>

## TraceScreenshotInternal::__anon33d60b8a0102

Source/Runtime/Engine/Private/ProfilingDebugging/TraceScreenshot.cpp, строка 142 · function

```
TraceScreenshotInternal::__anon33d60b8a0102
```

Лямбда AST · строки 142–171

```
141 Захват лямбды — [ImageCopy, Cycles, ScreenshotName, InSizeX, InSizeY, DesiredX, OpaqueAlphaValue]
143 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ScreenshotTracing_Execute)
146 Перебор — for (FColorType& Pixel : *ImageCopy)
148   Записывает в Pixel.A значение OpaqueAlphaValue
151 Объявляет — TArray64<uint8> CompressedBitmap;
152 Если (DesiredX > 0 && InSizeX != DesiredX)
154   Объявляет — int32 ResizedX = FMath::Min(640, InSizeX);
155   Объявляет — int32 ResizedY = (InSizeY * ResizedX) / InSizeX;
157   Объявляет — FResizedColorArrayType ResizedImage;
158   Вызывает ResizedImage.SetNum(ResizedX * ResizedY)
159   Вызывает ImageUtilsImageResize(InSizeX, InSizeY, *ImageCopy, ResizedX, ResizedY, ResizedImage, true)
161   Вызывает ImageUtilsCompressImageArrayWrapper(ResizedX, ResizedY, TArrayView64<const FColorType>(ResizedImage.GetData(), ResizedImage.Num()), CompressedBitmap)
162   Вызывает TRACE_SCREENSHOT(*ScreenshotName, Cycles, ResizedX, ResizedY, CompressedBitmap)
164 Иначе
166   Вызывает ImageUtilsCompressImageArrayWrapper(InSizeX, InSizeY, TArrayView64<const FColorType>(ImageCopy->GetData(), ImageCopy->Num()), CompressedBitmap)
167   Вызывает TRACE_SCREENSHOT(*ScreenshotName, Cycles, InSizeX, InSizeY, CompressedBitmap)
170 Операция — delete ImageCopy
```

<a id="sym-1347474"></a>

## FTraceScreenshot::TraceScreenshot

Source/Runtime/Engine/Private/ProfilingDebugging/TraceScreenshot.cpp, строка 175 · function

```
void FTraceScreenshot::TraceScreenshot(int32 InSizeX,int32 InSizeY,const TArray<FColor> & InImageData,const FString & InScreenshotName,int32 DesiredX)
```

AST · строки 175–179

```
177 Вызывает TraceScreenshotInternal<FColor, TArray<FColor>, uint8>(InSizeX, InSizeY, InImageData, InScreenshotName, DesiredX, 255)
178 Вызывает Reset()
```

<a id="sym-1347475"></a>

## FTraceScreenshot::TraceScreenshot

Source/Runtime/Engine/Private/ProfilingDebugging/TraceScreenshot.cpp, строка 181 · function

```
void FTraceScreenshot::TraceScreenshot(int32 InSizeX,int32 InSizeY,const TArray<FLinearColor> & InImageData,const FString & InScreenshotName,int32 DesiredX)
```

AST · строки 181–185

```
183 Вызывает TraceScreenshotInternal<FLinearColor, TArray64<FLinearColor>, float>(InSizeX, InSizeY, InImageData, InScreenshotName, DesiredX, 1.0f)
184 Вызывает Reset()
```

<a id="sym-1347476"></a>

## FTraceScreenshot::Reset

Source/Runtime/Engine/Private/ProfilingDebugging/TraceScreenshot.cpp, строка 187 · function

```
void FTraceScreenshot::Reset()
```

Выполняет присваивание bSuppressWritingToFile из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 187–190

```
189 Записывает в bSuppressWritingToFile значение false
```

<a id="sym-1347477"></a>

## FWorldStreamingPackageIdNameMap::~FWorldStreamingPackageIdNameMap

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 14 · function

```
FWorldStreamingPackageIdNameMap::~FWorldStreamingPackageIdNameMap()
```

Передаёт управление BuildTask.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает BuildTask.Wait()
```

<a id="sym-1347478"></a>

## FWorldStreamingPackageIdNameMap::Get

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 19 · function

```
FWorldStreamingPackageIdNameMap & FWorldStreamingPackageIdNameMap::Get()
```

Границы Ctags · строки 19–29

```
21 Вызывает check(IsInGameThread())
22 Объявляет — static TSharedRef<FWorldStreamingPackageIdNameMap> Instance = []() { TSharedRef<FWorldStreamingPackageIdNameMap> NewInstance = MakeShared<FWorldStreamingPackageIdNameMap>(); NewInstance->RegisterDelegates(); return NewInstance; }();
28 Возвращает Instance.Get()
```

<a id="sym-1347479"></a>

## FWorldStreamingPackageIdNameMap::Get::__anon06bcfed80102

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 23 · function

```
FWorldStreamingPackageIdNameMap::Get::__anon06bcfed80102()
```

Лямбда AST · строки 23–27

```
22 Захват лямбды — []
24 Объявляет — TSharedRef<FWorldStreamingPackageIdNameMap> NewInstance = MakeShared<FWorldStreamingPackageIdNameMap>();
25 Вызывает NewInstance->RegisterDelegates()
26 Возвращает NewInstance
```

<a id="sym-1347480"></a>

## FWorldStreamingPackageIdNameMap::RegisterDelegates

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 31 · function

```
void FWorldStreamingPackageIdNameMap::RegisterDelegates()
```

AST · строки 31–35

```
34 Вызывает FPackageName::OnContentPathMounted().AddSP(this, &FWorldStreamingPackageIdNameMap::OnContentPathMounted)
```

<a id="sym-1347481"></a>

## FWorldStreamingPackageIdNameMap::BuildDatabaseAsync

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 37 · function

```
void FWorldStreamingPackageIdNameMap::BuildDatabaseAsync()
```

AST · строки 37–73

```
39 Вызывает check(IsInGameThread())
41 Если (bBuildTaskInFlight || IsReady())
43   Завершает вызов без значения
46 Записывает в bBuildTaskInFlight значение true
47 Объявляет — TWeakPtr<FWorldStreamingPackageIdNameMap> WeakThis = AsShared();
48 Записывает в BuildTask значение UE::Tasks::Launch( UE_SOURCE_LOCATION, [WeakThis]() { if (TSharedPtr<FWorldStreamingPackageIdNameMap> PinnedThis = WeakThis.Pin()) { PinnedThis->BuildDatabase(); } AsyncTask(ENamedThreads::GameThread, [WeakThis]() { if (TSharedPtr<FWorldStreamingPackageIdNameMap> PinnedThis = WeakThis.Pin()) { PinnedThis->bBuildTaskInFlight = false; if (PinnedThis->IsReady()) { PinnedThis->OnDatabaseReady.Broadcast(); } else { PinnedThis->BuildDatabaseAsync(); } } }); })
```

<a id="sym-1347482"></a>

## FWorldStreamingPackageIdNameMap::BuildDatabaseAsync::__anon06bcfed80202

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 51 · function

```
FWorldStreamingPackageIdNameMap::BuildDatabaseAsync::__anon06bcfed80202()
```

Лямбда AST · строки 51–72

```
50 Захват лямбды — [WeakThis]
52 Если (TSharedPtr<FWorldStreamingPackageIdNameMap> PinnedThis = WeakThis.Pin())
54   Вызывает PinnedThis->BuildDatabase()
57 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis]() { if (TSharedPtr<FWorldStreamingPackageIdNameMap> PinnedThis = WeakThis.Pin()) { PinnedThis->bBuildTaskInFlight = false; if (PinnedThis->IsReady()) { PinnedThis->OnDatabaseReady.Broadcast(); } else { PinnedThis->BuildDatabaseAsync(); } } })
```

<a id="sym-1347483"></a>

## FWorldStreamingPackageIdNameMap::BuildDatabaseAsync::__anon06bcfed80202::__anon06bcfed80302

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 58 · function

```
FWorldStreamingPackageIdNameMap::BuildDatabaseAsync::__anon06bcfed80202::__anon06bcfed80302()
```

Лямбда AST · строки 58–71

```
57 Захват лямбды — [WeakThis]
59 Если (TSharedPtr<FWorldStreamingPackageIdNameMap> PinnedThis = WeakThis.Pin())
61   Записывает в PinnedThis->bBuildTaskInFlight значение false
62   Если (PinnedThis->IsReady())
64     Вызывает PinnedThis->OnDatabaseReady.Broadcast()
66   Иначе
68     Вызывает PinnedThis->BuildDatabaseAsync()
```

<a id="sym-1347484"></a>

## FWorldStreamingPackageIdNameMap::IsReady

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 75 · function

```
bool FWorldStreamingPackageIdNameMap::IsReady() const
```

AST · строки 75–79

```
78 Возвращает DatabaseGeneration.load(std::memory_order_seq_cst) == MountedContentGeneration.load(std::memory_order_seq_cst)
```

<a id="sym-1347485"></a>

## FWorldStreamingPackageIdNameMap::GetPackageNameFromId

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 81 · function

```
bool FWorldStreamingPackageIdNameMap::GetPackageNameFromId(FPackageId InPackageId,FName & OutFullName) const
```

AST · строки 81–96

```
83 Вызывает check(IsInGameThread())
84 Если (!ensure(IsReady()))
86   Возвращает false
89 Если (const FName* Found = Database.Find(InPackageId))
91   Записывает в OutFullName значение *Found
92   Возвращает true
95 Возвращает false
```

<a id="sym-1347486"></a>

## FWorldStreamingPackageIdNameMap::BuildDatabase

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 98 · function

```
void FWorldStreamingPackageIdNameMap::BuildDatabase()
```

AST · строки 98–117

```
100 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWorldStreamingPackageIdNameMap::BuildDatabase)
102 Вызывает check(!IsReady())
104 Объявляет — const uint32 StartGeneration = MountedContentGeneration.load(std::memory_order_seq_cst);
106 Вызывает FPakPlatformFile::ForeachPackageInIostoreWhile( [this](FName PackageName) { Database.FindOrAdd(FPackageId::FromName(PackageName), PackageName); return true; })
116 Вызывает DatabaseGeneration.store(StartGeneration, std::memory_order_seq_cst)
```

<a id="sym-1347487"></a>

## FWorldStreamingPackageIdNameMap::BuildDatabase::__anon06bcfed80402

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 108 · function

```
FWorldStreamingPackageIdNameMap::BuildDatabase::__anon06bcfed80402(FName PackageName)
```

Лямбда AST · строки 108–111

```
107 Захват лямбды — [this]
109 Вызывает Database.FindOrAdd(FPackageId::FromName(PackageName), PackageName)
110 Возвращает true
```

<a id="sym-1347488"></a>

## FWorldStreamingPackageIdNameMap::InvalidateDatabase

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 119 · function

```
void FWorldStreamingPackageIdNameMap::InvalidateDatabase()
```

Передаёт управление MountedContentGeneration.fetch_add с аргументами 1, std::memory_order_seq_cst. Сам вызов записан как отдельная инструкция.

AST · строки 119–124

```
123 Вызывает MountedContentGeneration.fetch_add(1, std::memory_order_seq_cst)
```

<a id="sym-1347489"></a>

## FWorldStreamingPackageIdNameMap::OnContentPathMounted

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 126 · function

```
void FWorldStreamingPackageIdNameMap::OnContentPathMounted(const FString & InContentPath,const FString & InRootPath)
```

Передаёт управление InvalidateDatabase без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает InvalidateDatabase()
```

<a id="sym-1347490"></a>

## FWorldStreamingPackageDependencyCache::Get

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 131 · function

```
FWorldStreamingPackageDependencyCache & FWorldStreamingPackageDependencyCache::Get()
```

Границы Ctags · строки 131–141

```
133 Вызывает check(IsInGameThread())
134 Объявляет — static TSharedRef<FWorldStreamingPackageDependencyCache> Instance = []() { TSharedRef<FWorldStreamingPackageDependencyCache> NewInstance = MakeShared<FWorldStreamingPackageDependencyCache>(); NewInstance->RegisterDelegates(); return NewInstance; }();
140 Возвращает Instance.Get()
```

<a id="sym-1347491"></a>

## FWorldStreamingPackageDependencyCache::Get::__anon06bcfed80502

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 135 · function

```
FWorldStreamingPackageDependencyCache::Get::__anon06bcfed80502()
```

Лямбда AST · строки 135–139

```
134 Захват лямбды — []
136 Объявляет — TSharedRef<FWorldStreamingPackageDependencyCache> NewInstance = MakeShared<FWorldStreamingPackageDependencyCache>();
137 Вызывает NewInstance->RegisterDelegates()
138 Возвращает NewInstance
```

<a id="sym-1347492"></a>

## FWorldStreamingPackageDependencyCache::RegisterDelegates

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 143 · function

```
void FWorldStreamingPackageDependencyCache::RegisterDelegates()
```

AST · строки 143–147

```
145 Вызывает FPackageName::OnContentPathMounted().AddSP(this, &FWorldStreamingPackageDependencyCache::OnContentPathMounted)
146 Вызывает FPackageName::OnContentPathDismounted().AddSP(this, &FWorldStreamingPackageDependencyCache::OnContentPathDismounted)
```

<a id="sym-1347493"></a>

## FWorldStreamingPackageDependencyCache::GetDependencies

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 149 · function

```
bool FWorldStreamingPackageDependencyCache::GetDependencies(FPackageId InPackageId,TSet<FPackageId> & OutDependencies)
```

AST · строки 149–191

```
151 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWorldStreamingPackageDependencyCache::GetDependencies)
153 Вызывает check(IsInGameThread())
155 Вызывает OutDependencies.Reset()
157 Объявляет — const TSet<FPackageId>* DirectDependencies = Dependencies.Find(InPackageId);
158 Если (DirectDependencies == nullptr)
160   Объявляет — FPackageStoreReadScope ReadScope(FPackageStore::Get());
161   Если (!InsertPackage(InPackageId))
163     Возвращает false
165   Записывает в DirectDependencies значение Dependencies.Find(InPackageId)
168 Объявляет — TArray<FPackageId> PackagesToProcess;
169 Перебор — for (const FPackageId& DependencyId : *DirectDependencies)
171   Вызывает PackagesToProcess.Add(DependencyId)
174 Цикл с условием — while (!PackagesToProcess.IsEmpty())
176   Объявляет — FPackageId DependencyId = PackagesToProcess.Pop(EAllowShrinking::No);
177   Если (!OutDependencies.Contains(DependencyId))
179     Вызывает OutDependencies.Add(DependencyId)
180     Если (const TSet<FPackageId>* TransitiveDependencies = Dependencies.Find(DependencyId))
182       Перебор — for (const FPackageId& TransitiveId : *TransitiveDependencies)
184         Вызывает PackagesToProcess.Add(TransitiveId)
190 Возвращает true
```

<a id="sym-1347494"></a>

## FWorldStreamingPackageDependencyCache::ResetDatabase

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 193 · function

```
void FWorldStreamingPackageDependencyCache::ResetDatabase()
```

AST · строки 193–197

```
195 Вызывает check(IsInGameThread())
196 Вызывает Dependencies.Empty()
```

<a id="sym-1347495"></a>

## FWorldStreamingPackageDependencyCache::OnContentPathMounted

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 199 · function

```
void FWorldStreamingPackageDependencyCache::OnContentPathMounted(const FString & InContentPath,const FString & InRootPath)
```

AST · строки 199–210

```
202 Объявляет — TWeakPtr<FWorldStreamingPackageDependencyCache> WeakThis = AsShared();
203 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis]() { if (TSharedPtr<FWorldStreamingPackageDependencyCache> PinnedThis = WeakThis.Pin()) { PinnedThis->ResetDatabase(); } })
```

<a id="sym-1347496"></a>

## FWorldStreamingPackageDependencyCache::OnContentPathMounted::__anon06bcfed80602

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 204 · function

```
FWorldStreamingPackageDependencyCache::OnContentPathMounted::__anon06bcfed80602()
```

Лямбда AST · строки 204–209

```
203 Захват лямбды — [WeakThis]
205 Если (TSharedPtr<FWorldStreamingPackageDependencyCache> PinnedThis = WeakThis.Pin())
207   Вызывает PinnedThis->ResetDatabase()
```

<a id="sym-1347497"></a>

## FWorldStreamingPackageDependencyCache::OnContentPathDismounted

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 212 · function

```
void FWorldStreamingPackageDependencyCache::OnContentPathDismounted(const FString & InContentPath,const FString & InRootPath)
```

AST · строки 212–222

```
214 Объявляет — TWeakPtr<FWorldStreamingPackageDependencyCache> WeakThis = AsShared();
215 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis]() { if (TSharedPtr<FWorldStreamingPackageDependencyCache> PinnedThis = WeakThis.Pin()) { PinnedThis->ResetDatabase(); } })
```

<a id="sym-1347498"></a>

## FWorldStreamingPackageDependencyCache::OnContentPathDismounted::__anon06bcfed80702

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 216 · function

```
FWorldStreamingPackageDependencyCache::OnContentPathDismounted::__anon06bcfed80702()
```

Лямбда AST · строки 216–221

```
215 Захват лямбды — [WeakThis]
217 Если (TSharedPtr<FWorldStreamingPackageDependencyCache> PinnedThis = WeakThis.Pin())
219   Вызывает PinnedThis->ResetDatabase()
```

<a id="sym-1347499"></a>

## FWorldStreamingPackageDependencyCache::InsertPackage

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.cpp, строка 224 · function

```
bool FWorldStreamingPackageDependencyCache::InsertPackage(FPackageId InRootPackageId)
```

AST · строки 224–258

```
226 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWorldStreamingPackageDependencyCache::InsertPackage)
228 Объявляет — TArray<FPackageId> PackagesToProcess;
229 Вызывает PackagesToProcess.Add(InRootPackageId)
230 Объявляет — bool bSuccess = false;
232 Цикл с условием — while (!PackagesToProcess.IsEmpty())
234   Объявляет — const FPackageId PackageId = PackagesToProcess.Pop(EAllowShrinking::No);
236   Если (Dependencies.Contains(PackageId))
238     Записывает в bSuccess значение true
239     Переходит к следующей итерации — continue;
242   Объявляет — FPackageStoreEntry PackageEntry;
243   Объявляет — const EPackageStoreEntryStatus Status = FPackageStore::Get().GetPackageStoreEntry(PackageId, NAME_None, PackageEntry);
244   Если (Status == EPackageStoreEntryStatus::Ok)
246     Объявляет — const TArrayView<const FPackageId> ImportedPackageIds = PackageEntry.ImportedPackageIds;
247     Объявляет — TSet<FPackageId>& PackageDependencies = Dependencies.FindOrAdd(PackageId);
248     Перебор — for (FPackageId ImportedPackageId : ImportedPackageIds)
250       Вызывает PackageDependencies.Add(ImportedPackageId)
252     Вызывает PackagesToProcess.Append(ImportedPackageIds)
253     Записывает в bSuccess значение true
257 Возвращает bSuccess
```

<a id="sym-1347500"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.h, строка 14 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnWorldStreamingPackageIdNameMapReady)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorldStreamingPackageIdNameMapReady). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1347501"></a>

## FWorldStreamingPackageIdNameMap::Get

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.h, строка 24 · prototype

```
FWorldStreamingPackageIdNameMap & FWorldStreamingPackageIdNameMap::Get()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347478)

<a id="sym-1347502"></a>

## FWorldStreamingPackageIdNameMap::BuildDatabaseAsync

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.h, строка 26 · prototype

```
void FWorldStreamingPackageIdNameMap::BuildDatabaseAsync()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347481)

<a id="sym-1347503"></a>

## FWorldStreamingPackageIdNameMap::IsReady

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.h, строка 27 · prototype

```
bool FWorldStreamingPackageIdNameMap::IsReady() const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347484)

<a id="sym-1347504"></a>

## FWorldStreamingPackageIdNameMap::GetPackageNameFromId

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.h, строка 28 · prototype

```
bool FWorldStreamingPackageIdNameMap::GetPackageNameFromId(FPackageId InPackageId,FName & OutFullName) const
```

[Разбор связанной реализации](symbols-1348.md#sym-1347485)

<a id="sym-1347505"></a>

## FWorldStreamingPackageIdNameMap::~FWorldStreamingPackageIdNameMap

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.h, строка 32 · prototype

```
FWorldStreamingPackageIdNameMap::~FWorldStreamingPackageIdNameMap()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347477)

<a id="sym-1347506"></a>

## FWorldStreamingPackageIdNameMap::RegisterDelegates

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.h, строка 35 · prototype

```
void FWorldStreamingPackageIdNameMap::RegisterDelegates()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347480)

<a id="sym-1347507"></a>

## FWorldStreamingPackageIdNameMap::BuildDatabase

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.h, строка 36 · prototype

```
void FWorldStreamingPackageIdNameMap::BuildDatabase()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347486)

<a id="sym-1347508"></a>

## FWorldStreamingPackageIdNameMap::InvalidateDatabase

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.h, строка 37 · prototype

```
void FWorldStreamingPackageIdNameMap::InvalidateDatabase()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347488)

<a id="sym-1347509"></a>

## FWorldStreamingPackageIdNameMap::OnContentPathMounted

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.h, строка 38 · prototype

```
void FWorldStreamingPackageIdNameMap::OnContentPathMounted(const FString & InContentPath,const FString & InRootPath)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347489)

<a id="sym-1347510"></a>

## FWorldStreamingPackageDependencyCache::Get

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.h, строка 60 · prototype

```
FWorldStreamingPackageDependencyCache & FWorldStreamingPackageDependencyCache::Get()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347490)

<a id="sym-1347511"></a>

## FWorldStreamingPackageDependencyCache::GetDependencies

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.h, строка 62 · prototype

```
bool FWorldStreamingPackageDependencyCache::GetDependencies(FPackageId InPackageId,TSet<FPackageId> & OutDependencies)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347493)

<a id="sym-1347512"></a>

## FWorldStreamingPackageDependencyCache::RegisterDelegates

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.h, строка 65 · prototype

```
void FWorldStreamingPackageDependencyCache::RegisterDelegates()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347492)

<a id="sym-1347513"></a>

## FWorldStreamingPackageDependencyCache::ResetDatabase

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.h, строка 66 · prototype

```
void FWorldStreamingPackageDependencyCache::ResetDatabase()
```

[Разбор связанной реализации](symbols-1348.md#sym-1347494)

<a id="sym-1347514"></a>

## FWorldStreamingPackageDependencyCache::OnContentPathMounted

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.h, строка 67 · prototype

```
void FWorldStreamingPackageDependencyCache::OnContentPathMounted(const FString & InContentPath,const FString & InRootPath)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347495)

<a id="sym-1347515"></a>

## FWorldStreamingPackageDependencyCache::OnContentPathDismounted

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.h, строка 68 · prototype

```
void FWorldStreamingPackageDependencyCache::OnContentPathDismounted(const FString & InContentPath,const FString & InRootPath)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347497)

<a id="sym-1347516"></a>

## FWorldStreamingPackageDependencyCache::InsertPackage

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingPackageDependencyUtil.h, строка 69 · prototype

```
bool FWorldStreamingPackageDependencyCache::InsertPackage(FPackageId InRootPackageId)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347499)

<a id="sym-1347517"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogWorldStreamingTrace)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1347518"></a>

## UE_TRACE_MINIMAL_CHANNEL_DEFINE

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 42 · function

```
WorldStreamingChannel UE_TRACE_MINIMAL_CHANNEL_DEFINE(WorldStreamingPriorityChannel)
```

Границы Ctags · строки 42–164

```
138 Ветка препроцессора — #if UE_TRACE_WORLD_STREAMING_ENABLED
139   Если (!UE_TRACE_MINIMAL_CHANNELEXPR_IS_ENABLED(WorldStreamingChannel))
141     Возвращает false
144   Объявляет — const UWorld* World = Cast<UWorld>(Outer);
145   Если (!World)
147     Возвращает false
150   Если (FPackageName::IsTempPackage(World->GetPackage()->GetName()))
152     Возвращает false
155   Если (IsRunningDedicatedServer() || World->IsNetMode(NM_DedicatedServer))
157     Возвращает false
160   Возвращает Super::ShouldCreateSubsystem(Outer)
161   Ветка препроцессора — #else
162     Возвращает false
```

<a id="sym-1347519"></a>

## UWorldStreamingTraceSubsystem::DoesSupportWorldType

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 166 · function

```
bool UWorldStreamingTraceSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

AST · строки 166–169

```
168 Возвращает WorldType == EWorldType::Game || WorldType == EWorldType::PIE
```

<a id="sym-1347520"></a>

## UWorldStreamingTraceSubsystem::Initialize

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 172 · function

```
void UWorldStreamingTraceSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 172–207

```
174 Вызывает Super::Initialize(Collection)
176 Вызывает UE_LOGF(LogWorldStreamingTrace, Log, "WorldStreaming trace is experimental; data captured now may not display correctly in future engine versions.")
178 Объявляет — const UWorld* World = GetWorld();
179 Объявляет — const uint64 Cycle = FPlatformTime::Cycles64();
180 Объявляет — const FString MapName = World->GetMapName();
181 Объявляет — const uint64 InstanceId = WorldInstanceCounter++;
182 Объявляет — const uint8 NetMode = static_cast<uint8>(World->GetNetMode());
183 Объявляет — const FString WorldPackageName = World->GetPackage()->GetName();
185 Объявляет — FXxHash64Builder Builder;
186 Вызывает Builder.Update(*MapName, MapName.Len() * sizeof(TCHAR))
187 Вызывает Builder.Update(&InstanceId, sizeof(InstanceId))
188 Записывает в WorldId значение Builder.Finalize().Hash
190 Операция — UE_TRACE_MINIMAL_LOG(WorldStreaming, WorldInitialization, WorldStreamingChannel) << WorldInitialization.WorldId(WorldId) << WorldInitialization.Cycle(Cycle) << WorldInitialization.MapName(*MapName, MapName.Len()) << WorldInitialization.NetMode(NetMode)
196 Объявляет — const TArray<uint64> EmptyTags;
197 Вызывает EnsureContainerDescribed(WorldId, /*InParentId=*/0, *MapName, *WorldPackageName, FBox(ForceInit), EmptyTags)
198 Вызывает TraceContainerStateChange(WorldId, UE::WorldStreamingTrace::EStreamingContainerState::Active)
200 Ветка препроцессора — #if UE_TRACE_WORLD_STREAMING_DEPENDENCIES_ENABLED
201   Если (UE_TRACE_MINIMAL_CHANNELEXPR_IS_ENABLED(WorldStreamingDependenciesChannel))
203     Вызывает FWorldStreamingPackageIdNameMap::Get().OnDatabaseReady.AddUObject(this, &UWorldStreamingTraceSubsystem::OnNameMappingBuildComplete)
204     Вызывает TraceDependenciesForPackage(WorldId, World->GetPackage()->GetFName())
```

<a id="sym-1347521"></a>

## UWorldStreamingTraceSubsystem::Deinitialize

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 209 · function

```
void UWorldStreamingTraceSubsystem::Deinitialize()
```

AST · строки 209–224

```
211 Ветка препроцессора — #if UE_TRACE_WORLD_STREAMING_DEPENDENCIES_ENABLED
212   Вызывает FWorldStreamingPackageIdNameMap::Get().OnDatabaseReady.RemoveAll(this)
215 Объявляет — const uint64 Cycle = FPlatformTime::Cycles64();
217 Вызывает TraceContainerStateChange(WorldId, UE::WorldStreamingTrace::EStreamingContainerState::Unloaded)
219 Операция — UE_TRACE_MINIMAL_LOG(WorldStreaming, WorldDeinitialization, WorldStreamingChannel) << WorldDeinitialization.WorldId(WorldId) << WorldDeinitialization.Cycle(Cycle)
223 Вызывает Super::Deinitialize()
```

<a id="sym-1347522"></a>

## UWorldStreamingTraceSubsystem::TraceContainerStateChange

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 226 · function

```
void UWorldStreamingTraceSubsystem::TraceContainerStateChange(uint64 InContainerId,UE::WorldStreamingTrace::EStreamingContainerState InState)
```

AST · строки 226–236

```
228 Вызывает check(IsInGameThread())
229 Объявляет — const uint64 Cycle = FPlatformTime::Cycles64();
231 Операция — UE_TRACE_MINIMAL_LOG(WorldStreaming, ContainerStateChange, WorldStreamingChannel) << ContainerStateChange.Id(InContainerId) << ContainerStateChange.Cycle(Cycle) << ContainerStateChange.WorldId(WorldId) << ContainerStateChange.NewState(static_cast<uint8>(InState))
```

<a id="sym-1347523"></a>

## UWorldStreamingTraceSubsystem::EnsureContainerDescribed

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 238 · function

```
void UWorldStreamingTraceSubsystem::EnsureContainerDescribed(uint64 InContainerId,uint64 InParentId,FStringView InName,FStringView InPackageName,const FBox & InBounds,const TArray<uint64> & InTags)
```

AST · строки 238–246

```
240 Вызывает check(IsInGameThread())
241 Если (!KnownContainers.Contains(InContainerId))
243   Вызывает KnownContainers.Add(InContainerId)
244   Вызывает TraceContainerDescription(InContainerId, InParentId, InName, InPackageName, InBounds, InTags)
```

<a id="sym-1347524"></a>

## UWorldStreamingTraceSubsystem::TraceContainerDescription

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 248 · function

```
void UWorldStreamingTraceSubsystem::TraceContainerDescription(uint64 InContainerId,uint64 InParentId,FStringView InName,FStringView InPackageName,const FBox & InBounds,const TArray<uint64> & InTags)
```

AST · строки 248–264

```
250 Объявляет — const double BoundsData[6] = { InBounds.Min.X, InBounds.Min.Y, InBounds.Min.Z, InBounds.Max.X, InBounds.Max.Y, InBounds.Max.Z };
255 Операция — UE_TRACE_MINIMAL_LOG(WorldStreaming, ContainerDescription, WorldStreamingChannel) << ContainerDescription.Id(InContainerId) << ContainerDescription.WorldId(WorldId) << ContainerDescription.ParentId(InParentId) << ContainerDescription.Name(InName.GetData(), InName.Len()) << ContainerDescription.PackageName(InPackageName.GetData(), InPackageName.Len()) << ContainerDescription.bBoundsValid(InBounds.IsValid ? 1 : 0) << ContainerDescription.Bounds(BoundsData, 6) << ContainerDescription.Tags(InTags.GetData(), InTags.Num())
```

<a id="sym-1347525"></a>

## UWorldStreamingTraceSubsystem::IsContainerDescribed

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 266 · function

```
bool UWorldStreamingTraceSubsystem::IsContainerDescribed(uint64 InContainerId) const
```

AST · строки 266–270

```
268 Вызывает check(IsInGameThread())
269 Возвращает KnownContainers.Contains(InContainerId)
```

<a id="sym-1347526"></a>

## UWorldStreamingTraceSubsystem::IsStreamingSourceDescribed

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 272 · function

```
bool UWorldStreamingTraceSubsystem::IsStreamingSourceDescribed(uint64 InStreamingSourceId) const
```

AST · строки 272–276

```
274 Вызывает check(IsInGameThread())
275 Возвращает KnownStreamingSources.Contains(InStreamingSourceId)
```

<a id="sym-1347527"></a>

## UWorldStreamingTraceSubsystem::TraceStreamingSourceUpdate

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 278 · function

```
void UWorldStreamingTraceSubsystem::TraceStreamingSourceUpdate(uint64 InStreamingSourceId,const FVector & InLocation)
```

AST · строки 278–309

```
280 Вызывает check(IsInGameThread())
281 Объявляет — FVector LastLocation;
282 Объявляет — bool bFirstUpdate = false;
283 Если (FVector* LastLocationPtr = StreamingSourceLocations.Find(InStreamingSourceId))
285   Записывает в LastLocation значение *LastLocationPtr
287 Иначе
289   Записывает в bFirstUpdate значение true
290   Вызывает StreamingSourceLocations.Add(InStreamingSourceId, InLocation)
293 Вызывает ActiveStreamingSources.Add(InStreamingSourceId)
295 Объявляет — const bool bExceededLocationChangeThreshold = FVector::DistSquared(InLocation, LastLocation) >= FMath::Square(GWorldStreamingTraceSourceLocationChangeThreshold);
296 Если (bFirstUpdate || bExceededLocationChangeThreshold)
298   Записывает в StreamingSourceLocations[InStreamingSourceId] значение InLocation
300   Объявляет — const uint64 Cycle = FPlatformTime::Cycles64();
301   Объявляет — const double LocationData[3] = { InLocation.X, InLocation.Y, InLocation.Z };
303   Операция — UE_TRACE_MINIMAL_LOG(WorldStreaming, StreamingSourceUpdate, WorldStreamingChannel) << StreamingSourceUpdate.Id(InStreamingSourceId) << StreamingSourceUpdate.Cycle(Cycle) << StreamingSourceUpdate.WorldId(WorldId) << StreamingSourceUpdate.Location(LocationData, 3)
```

<a id="sym-1347528"></a>

## UWorldStreamingTraceSubsystem::EnsureStreamingSourceDescribed

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 311 · function

```
void UWorldStreamingTraceSubsystem::EnsureStreamingSourceDescribed(uint64 InStreamingSourceId,FStringView InName)
```

AST · строки 311–319

```
313 Вызывает check(IsInGameThread())
314 Если (!KnownStreamingSources.Contains(InStreamingSourceId))
316   Вызывает KnownStreamingSources.Add(InStreamingSourceId)
317   Вызывает TraceStreamingSourceDescription(InStreamingSourceId, InName)
```

<a id="sym-1347529"></a>

## UWorldStreamingTraceSubsystem::TraceStreamingSourceDescription

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 321 · function

```
void UWorldStreamingTraceSubsystem::TraceStreamingSourceDescription(uint64 InStreamingSourceId,FStringView InName)
```

AST · строки 321–327

```
323 Операция — UE_TRACE_MINIMAL_LOG(WorldStreaming, StreamingSourceDescription, WorldStreamingChannel) << StreamingSourceDescription.Id(InStreamingSourceId) << StreamingSourceDescription.WorldId(WorldId) << StreamingSourceDescription.Name(InName.GetData(), InName.Len())
```

<a id="sym-1347530"></a>

## UWorldStreamingTraceSubsystem::FlushInactiveStreamingSources

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 329 · function

```
void UWorldStreamingTraceSubsystem::FlushInactiveStreamingSources()
```

AST · строки 329–348

```
331 Вызывает check(IsInGameThread())
332 Цикл — for (TMap<uint64, FVector>::TIterator It(StreamingSourceLocations); It; ++It)
334   Если (!ActiveStreamingSources.Contains(It->Key))
336     Объявляет — const uint64 Cycle = FPlatformTime::Cycles64();
338     Операция — UE_TRACE_MINIMAL_LOG(WorldStreaming, StreamingSourceDeactivation, WorldStreamingChannel) << StreamingSourceDeactivation.Id(It->Key) << StreamingSourceDeactivation.Cycle(Cycle) << StreamingSourceDeactivation.WorldId(WorldId)
343     Вызывает It.RemoveCurrent()
347 Вызывает ActiveStreamingSources.Reset()
```

<a id="sym-1347531"></a>

## UWorldStreamingTraceSubsystem::EnsureTagGroupDescribed

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 350 · function

```
void UWorldStreamingTraceSubsystem::EnsureTagGroupDescribed(uint64 InTagGroupId,FStringView InTagGroupName)
```

AST · строки 350–358

```
352 Вызывает check(IsInGameThread())
353 Если (!KnownTagGroups.Contains(InTagGroupId))
355   Вызывает KnownTagGroups.Add(InTagGroupId)
356   Вызывает TraceTagGroupDescription(InTagGroupId, InTagGroupName)
```

<a id="sym-1347532"></a>

## UWorldStreamingTraceSubsystem::EnsureTagDescribed

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 360 · function

```
void UWorldStreamingTraceSubsystem::EnsureTagDescribed(uint64 InTagId,uint64 InTagGroupId,uint64 InParentId,FStringView InName)
```

AST · строки 360–368

```
362 Вызывает check(IsInGameThread())
363 Если (!KnownTags.Contains(InTagId))
365   Вызывает KnownTags.Add(InTagId)
366   Вызывает TraceTagDescription(InTagId, InTagGroupId, InParentId, InName)
```

<a id="sym-1347533"></a>

## UWorldStreamingTraceSubsystem::TraceTagGroupDescription

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 370 · function

```
void UWorldStreamingTraceSubsystem::TraceTagGroupDescription(uint64 InTagGroupId,FStringView InTagGroupName)
```

AST · строки 370–375

```
372 Операция — UE_TRACE_MINIMAL_LOG(WorldStreaming, TagGroupDescription, WorldStreamingChannel) << TagGroupDescription.Id(InTagGroupId) << TagGroupDescription.Name(InTagGroupName.GetData(), InTagGroupName.Len())
```

<a id="sym-1347534"></a>

## UWorldStreamingTraceSubsystem::TraceTagDescription

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 377 · function

```
void UWorldStreamingTraceSubsystem::TraceTagDescription(uint64 InTagId,uint64 InTagGroupId,uint64 InParentId,FStringView InName)
```

AST · строки 377–384

```
379 Операция — UE_TRACE_MINIMAL_LOG(WorldStreaming, TagDescription, WorldStreamingChannel) << TagDescription.Id(InTagId) << TagDescription.GroupId(InTagGroupId) << TagDescription.ParentId(InParentId) << TagDescription.Name(InName.GetData(), InName.Len())
```

<a id="sym-1347535"></a>

## UWorldStreamingTraceSubsystem::ShouldTraceContainerPriorityThisFrame

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 387 · function

```
bool UWorldStreamingTraceSubsystem::ShouldTraceContainerPriorityThisFrame(const UWorld * InWorld)
```

AST · строки 387–403

```
389 Вызывает check(IsInGameThread())
390 Если (!UE_TRACE_MINIMAL_CHANNELEXPR_IS_ENABLED(WorldStreamingPriorityChannel))
392   Возвращает false
395 Объявляет — UWorldStreamingTraceSubsystem* Subsystem = UWorld::GetSubsystem<UWorldStreamingTraceSubsystem>(InWorld);
396 Если (!Subsystem)
398   Возвращает false
401 Объявляет — const double Now = FPlatformTime::Seconds();
402 Возвращает (Now - Subsystem->LastPriorityEmitTime) >= GWorldStreamingTracePriorityUpdateInterval
```

<a id="sym-1347536"></a>

## UWorldStreamingTraceSubsystem::TraceContainerPriorityBatch

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 405 · function

```
void UWorldStreamingTraceSubsystem::TraceContainerPriorityBatch(TArrayView<const uint64> InContainerIds,TArrayView<const float> InPriorities)
```

AST · строки 405–425

```
407 Вызывает check(IsInGameThread())
408 Вызывает check(InContainerIds.Num() == InPriorities.Num())
410 Если (InContainerIds.Num() == 0)
412   Завершает вызов без значения
416 Записывает в LastPriorityEmitTime значение FPlatformTime::Seconds()
418 Объявляет — const uint64 Cycle = FPlatformTime::Cycles64();
420 Операция — UE_TRACE_MINIMAL_LOG(WorldStreaming, ContainerPriorityUpdate, WorldStreamingPriorityChannel) << ContainerPriorityUpdate.WorldId(WorldId) << ContainerPriorityUpdate.Cycle(Cycle) << ContainerPriorityUpdate.ContainerIds(InContainerIds.GetData(), InContainerIds.Num()) << ContainerPriorityUpdate.Priorities(InPriorities.GetData(), InPriorities.Num())
```

<a id="sym-1347537"></a>

## UWorldStreamingTraceSubsystem::TraceDependenciesForPackage

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 429 · function

```
void UWorldStreamingTraceSubsystem::TraceDependenciesForPackage(uint64 InContainerId,FName InPackageName)
```

AST · строки 429–455

```
431 Вызывает check(IsInGameThread())
432 Если (!UE_TRACE_MINIMAL_CHANNELEXPR_IS_ENABLED(WorldStreamingDependenciesChannel) || InPackageName.IsNone() || !FPackageStore::Get().HasAnyBackendsMounted())
434   Завершает вызов без значения
437 Объявляет — const FPackageId PackageId = FPackageId::FromName(InPackageName);
438 Объявляет — TSet<FPackageId> Dependencies;
439 Если (!FWorldStreamingPackageDependencyCache::Get().GetDependencies(PackageId, Dependencies))
441   Вызывает UE_LOGF(LogWorldStreamingTrace, Log, "Package '%ls' - dependency lookup failed", *InPackageName.ToString())
442   Завершает вызов без значения
445 Объявляет — TArray<uint64> DependencyIds;
446 Вызывает DependencyIds.Reserve(Dependencies.Num() + 1)
447 Вызывает DependencyIds.Add(PackageId.Value())
448 Перебор — for (const FPackageId& DependencyId : Dependencies)
450   Вызывает DependencyIds.Add(DependencyId.Value())
453 Вызывает TraceContainerDependencies(InContainerId, DependencyIds)
454 Вызывает ResolveAndEnsurePackageNamesMapped(DependencyIds)
```

<a id="sym-1347538"></a>

## UWorldStreamingTraceSubsystem::TraceContainerDependencies

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 457 · function

```
void UWorldStreamingTraceSubsystem::TraceContainerDependencies(uint64 InContainerId,TArrayView<const uint64> InDependencyIds)
```

AST · строки 457–463

```
459 Операция — UE_TRACE_MINIMAL_LOG(WorldStreaming, ContainerDependencies, WorldStreamingDependenciesChannel) << ContainerDependencies.Id(InContainerId) << ContainerDependencies.WorldId(WorldId) << ContainerDependencies.DependencyIds(InDependencyIds.GetData(), InDependencyIds.Num())
```

<a id="sym-1347539"></a>

## UWorldStreamingTraceSubsystem::ResolveAndEnsurePackageNamesMapped

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 465 · function

```
void UWorldStreamingTraceSubsystem::ResolveAndEnsurePackageNamesMapped(TArrayView<const uint64> InPackageIds)
```

AST · строки 465–495

```
467 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldStreamingTraceSubsystem::ResolveAndEnsurePackageNamesMapped)
469 Вызывает check(IsInGameThread())
471 Объявляет — TArray<uint64> PackageIdsNeedingNames;
472 Перебор — for (const uint64 PackageId : InPackageIds)
474   Если (!KnownPackageMappings.Contains(PackageId))
476     Вызывает KnownPackageMappings.Add(PackageId)
477     Вызывает PackageIdsNeedingNames.Add(PackageId)
481 Если (PackageIdsNeedingNames.IsEmpty())
483   Завершает вызов без значения
486 Если (FWorldStreamingPackageIdNameMap::Get().IsReady())
488   Вызывает ResolveAndTracePackageNames(PackageIdsNeedingNames)
490 Иначе
492   Вызывает PendingNameMappingPackageIds.Append(PackageIdsNeedingNames.GetData(), PackageIdsNeedingNames.Num())
493   Вызывает FWorldStreamingPackageIdNameMap::Get().BuildDatabaseAsync()
```

<a id="sym-1347540"></a>

## UWorldStreamingTraceSubsystem::ResolveAndTracePackageNames

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 497 · function

```
void UWorldStreamingTraceSubsystem::ResolveAndTracePackageNames(TArrayView<const uint64> InPackageIds)
```

AST · строки 497–512

```
499 Вызывает check(IsInGameThread())
501 Перебор — for (const uint64 PackageId : InPackageIds)
503   Объявляет — FName PackageName;
504   Если (FWorldStreamingPackageIdNameMap::Get().GetPackageNameFromId(FPackageId::FromValue(PackageId), PackageName))
506     Объявляет — const FString PackageNameString = PackageName.ToString();
507     Операция — UE_TRACE_MINIMAL_LOG(WorldStreaming, PackageNameMapping, WorldStreamingDependenciesChannel) << PackageNameMapping.PackageId(PackageId) << PackageNameMapping.Name(*PackageNameString, PackageNameString.Len())
```

<a id="sym-1347541"></a>

## UWorldStreamingTraceSubsystem::OnNameMappingBuildComplete

Source/Runtime/Engine/Private/ProfilingDebugging/WorldStreamingTrace.cpp, строка 514 · function

```
void UWorldStreamingTraceSubsystem::OnNameMappingBuildComplete()
```

AST · строки 514–523

```
516 Вызывает check(IsInGameThread())
518 Если (!PendingNameMappingPackageIds.IsEmpty())
520   Вызывает ResolveAndTracePackageNames(PendingNameMappingPackageIds)
521   Вызывает PendingNameMappingPackageIds.Empty()
```

<a id="sym-1347542"></a>

## FPropertyAccessSystem::FResolveIndirectionsOnLoadContext::FResolveIndirectionsOnLoadContext

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 19 · function

```
FPropertyAccessSystem::FResolveIndirectionsOnLoadContext::FResolveIndirectionsOnLoadContext(TArrayView<FPropertyAccessSegment> InSegments,FPropertyAccessIndirectionChain & InAccess,FPropertyAccessLibrary & InLibrary)
```

AST · строки 19–24

```
20 Инициализирует — : Segments(InSegments) , Access(InAccess) , Library(InLibrary) , AccumulatedOffset(0)
24 Пустое тело функции.
```

<a id="sym-1347543"></a>

## FPropertyAccessSystem::GetPropertyOffset

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 34 · function

```
uint32 FPropertyAccessSystem::GetPropertyOffset(const FProperty * InProperty,int32 InArrayIndex=0)
```

AST · строки 34–37

```
36 Возвращает (uint32)(InProperty->GetOffset_ForInternal() + InProperty->GetElementSize() * InArrayIndex)
```

<a id="sym-1347544"></a>

## FPropertyAccessSystem::ResolveIndirectionsOnLoad

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 40 · function

```
bool FPropertyAccessSystem::ResolveIndirectionsOnLoad(FResolveIndirectionsOnLoadContext & InContext)
```

AST · строки 40–221

```
42 Цикл — for(int32 SegmentIndex = 0; SegmentIndex < InContext.Segments.Num(); ++SegmentIndex)
44   Объявляет — const FPropertyAccessSegment& Segment = InContext.Segments[SegmentIndex];
45   Объявляет — const bool bLastSegment = SegmentIndex == InContext.Segments.Num() - 1;
47   Если (Segment.Property.Get() == nullptr)
49     Возвращает false
52   Если (EnumHasAllFlags((EPropertyAccessSegmentFlags)Segment.Flags, EPropertyAccessSegmentFlags::Function))
54     Если (Segment.Function == nullptr)
56       Возвращает false
59     Объявляет — FPropertyAccessIndirection& Indirection = InContext.Indirections.AddDefaulted_GetRef();
61     Записывает в Indirection.Type значение Segment.Function->HasAnyFunctionFlags(FUNC_Native) ? EPropertyAccessIndirectionType::NativeFunction : EPropertyAccessIndirectionType::ScriptFunction
63     Выбор ветви — switch((EPropertyAccessSegmentFlags)Segment.Flags & ~EPropertyAccessSegmentFlags::ModifierFlags)
65       Ветка EPropertyAccessSegmentFlags::Struct
66       Ветка EPropertyAccessSegmentFlags::Leaf
67         Записывает в Indirection.ObjectType значение EPropertyAccessObjectType::None
68         Выходит из ближайшего цикла или switch — break;
69       Ветка EPropertyAccessSegmentFlags::Object
70         Записывает в Indirection.ObjectType значение EPropertyAccessObjectType::Object
71         Выходит из ближайшего цикла или switch — break;
72       Ветка EPropertyAccessSegmentFlags::WeakObject
73         Записывает в Indirection.ObjectType значение EPropertyAccessObjectType::WeakObject
74         Выходит из ближайшего цикла или switch — break;
75       Ветка EPropertyAccessSegmentFlags::SoftObject
76         Записывает в Indirection.ObjectType значение EPropertyAccessObjectType::SoftObject
77         Выходит из ближайшего цикла или switch — break;
78       Ветка default
79         Вызывает check(false)
80         Выходит из ближайшего цикла или switch — break;
83     Записывает в Indirection.Function значение Segment.Function
84     Записывает в Indirection.Property значение Segment.Function->GetReturnProperty()
85     Записывает в Indirection.ReturnBufferSize значение Segment.Property.Get()->GetSize()
86     Записывает в Indirection.ReturnBufferAlignment значение Segment.Property.Get()->GetMinAlignment()
88   Иначе
90     Объявляет — const int32 ArrayIndex = Segment.ArrayIndex == INDEX_NONE ? 0 : Segment.ArrayIndex;
91     Объявляет — const EPropertyAccessSegmentFlags UnmodifiedFlags = (EPropertyAccessSegmentFlags)Segment.Flags & ~EPropertyAccessSegmentFlags::ModifierFlags;
92     Выбор ветви — switch(UnmodifiedFlags)
94       Ветка EPropertyAccessSegmentFlags::Struct
95       Ветка EPropertyAccessSegmentFlags::Leaf
97         Объявляет — FPropertyAccessIndirection& Indirection = InContext.Indirections.AddDefaulted_GetRef();
99         Записывает в Indirection.Offset значение GetPropertyOffset(Segment.Property.Get(), ArrayIndex)
100         Записывает в Indirection.Type значение EPropertyAccessIndirectionType::Offset
101         Выходит из ближайшего цикла или switch — break;
103       Ветка EPropertyAccessSegmentFlags::Object
105         Объявляет — FPropertyAccessIndirection& Indirection = InContext.Indirections.AddDefaulted_GetRef();
107         Записывает в Indirection.Offset значение GetPropertyOffset(Segment.Property.Get(), ArrayIndex)
108         Записывает в Indirection.Type значение EPropertyAccessIndirectionType::Object
109         Записывает в Indirection.ObjectType значение EPropertyAccessObjectType::Object
110         Выходит из ближайшего цикла или switch — break;
112       Ветка EPropertyAccessSegmentFlags::WeakObject
114         Объявляет — FPropertyAccessIndirection& Indirection = InContext.Indirections.AddDefaulted_GetRef();
116         Записывает в Indirection.Offset значение GetPropertyOffset(Segment.Property.Get(), ArrayIndex)
117         Записывает в Indirection.Type значение EPropertyAccessIndirectionType::Object
118         Записывает в Indirection.ObjectType значение EPropertyAccessObjectType::WeakObject
119         Выходит из ближайшего цикла или switch — break;
121       Ветка EPropertyAccessSegmentFlags::SoftObject
123         Объявляет — FPropertyAccessIndirection& Indirection = InContext.Indirections.AddDefaulted_GetRef();
125         Записывает в Indirection.Offset значение GetPropertyOffset(Segment.Property.Get(), ArrayIndex)
126         Записывает в Indirection.Type значение EPropertyAccessIndirectionType::Object
127         Записывает в Indirection.ObjectType значение EPropertyAccessObjectType::SoftObject
128         Выходит из ближайшего цикла или switch — break;
130       Ветка EPropertyAccessSegmentFlags::Array
131       Ветка EPropertyAccessSegmentFlags::ArrayOfStructs
132       Ветка EPropertyAccessSegmentFlags::ArrayOfObjects
134         Объявляет — FPropertyAccessIndirection& Indirection = InContext.Indirections.AddDefaulted_GetRef();
136         Записывает в Indirection.Offset значение GetPropertyOffset(Segment.Property.Get())
137         Записывает в Indirection.Type значение EPropertyAccessIndirectionType::Array
138         Записывает в Indirection.Property значение CastFieldChecked<FArrayProperty>(Segment.Property.Get())
139         Записывает в Indirection.ArrayIndex значение ArrayIndex
140         Если (UnmodifiedFlags == EPropertyAccessSegmentFlags::ArrayOfObjects)
142           Если (!bLastSegment)
145             Объявляет — FPropertyAccessIndirection& ExtraIndirection = InContext.Indirections.AddDefaulted_GetRef();
147             Записывает в ExtraIndirection.Offset значение 0
148             Записывает в ExtraIndirection.Type значение EPropertyAccessIndirectionType::Object
150             Объявляет — FProperty* InnerProperty = CastFieldChecked<FArrayProperty>(Indirection.Property.Get())->Inner;
151             Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InnerProperty))
153               Записывает в ExtraIndirection.ObjectType значение EPropertyAccessObjectType::Object
155             Иначе
155               Если (FWeakObjectProperty* WeakObjectProperty = CastField<FWeakObjectProperty>(InnerProperty))
157                 Записывает в ExtraIndirection.ObjectType значение EPropertyAccessObjectType::WeakObject
159               Иначе
159                 Если (FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(InnerProperty))
161                   Записывает в ExtraIndirection.ObjectType значение EPropertyAccessObjectType::SoftObject
165         Выходит из ближайшего цикла или switch — break;
167       Ветка default
168         Вызывает check(false)
169         Выходит из ближайшего цикла или switch — break;
175 Цикл — for(int32 IndirectionIndex = 0; IndirectionIndex < InContext.Indirections.Num(); ++IndirectionIndex)
177   Объявляет — FPropertyAccessIndirection& StartIndirection = InContext.Indirections[IndirectionIndex];
178   Если (StartIndirection.Type == EPropertyAccessIndirectionType::Offset)
180     Цикл — for(int32 NextIndirectionIndex = IndirectionIndex + 1; NextIndirectionIndex < InContext.Indirections.Num(); ++NextIndirectionIndex)
182       Объявляет — FPropertyAccessIndirection& RunIndirection = InContext.Indirections[NextIndirectionIndex];
183       Если (RunIndirection.Type == EPropertyAccessIndirectionType::Offset)
185         Обновляет StartIndirection.Offset операцией += с RunIndirection.Offset
186         Вызывает InContext.Indirections.RemoveAt(NextIndirectionIndex)
188       Иначе
191         Выходит из ближайшего цикла или switch — break;
198 Записывает в InContext.Access.IndirectionStartIndex значение InContext.Library.Indirections.Num()
199 Вызывает InContext.Library.Indirections.Append(InContext.Indirections)
200 Записывает в InContext.Access.IndirectionEndIndex значение InContext.Library.Indirections.Num()
203 Объявляет — FPropertyAccessSegment& LastSegment = InContext.Segments.Last();
204 Выбор ветви — switch((EPropertyAccessSegmentFlags)LastSegment.Flags & ~EPropertyAccessSegmentFlags::ModifierFlags)
206   Ветка EPropertyAccessSegmentFlags::Struct
207   Ветка EPropertyAccessSegmentFlags::Leaf
208   Ветка EPropertyAccessSegmentFlags::Object
209   Ветка EPropertyAccessSegmentFlags::WeakObject
210   Ветка EPropertyAccessSegmentFlags::SoftObject
211     Записывает в InContext.Access.Property значение LastSegment.Property.Get()
212     Выходит из ближайшего цикла или switch — break;
213   Ветка EPropertyAccessSegmentFlags::Array
214   Ветка EPropertyAccessSegmentFlags::ArrayOfStructs
215   Ветка EPropertyAccessSegmentFlags::ArrayOfObjects
216     Записывает в InContext.Access.Property значение CastFieldChecked<FArrayProperty>(LastSegment.Property.Get())->Inner
217     Выходит из ближайшего цикла или switch — break;
220 Возвращает true
```

<a id="sym-1347545"></a>

## FPropertyAccessSystem::PatchPropertyOffsets

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 223 · function

```
void FPropertyAccessSystem::PatchPropertyOffsets(FPropertyAccessLibrary & InLibrary)
```

AST · строки 223–262

```
226 Объявляет — FScopeLock Lock(&PropertyAccess::CriticalSection);
228 Вызывает InLibrary.Indirections.Reset()
230 Объявляет — const int32 SrcCount = InLibrary.SrcPaths.Num();
231 Вызывает InLibrary.SrcAccesses.Reset()
232 Вызывает InLibrary.SrcAccesses.SetNum(SrcCount)
233 Объявляет — const int32 DestCount = InLibrary.DestPaths.Num();
234 Вызывает InLibrary.DestAccesses.Reset()
235 Вызывает InLibrary.DestAccesses.SetNum(DestCount)
239 Цикл — for(int32 SrcIndex = 0; SrcIndex < SrcCount; ++SrcIndex)
241   Объявляет — TArrayView<FPropertyAccessSegment> Segments(&InLibrary.PathSegments[InLibrary.SrcPaths[SrcIndex].PathSegmentStartIndex], InLibrary.SrcPaths[SrcIndex].PathSegmentCount);
242   Объявляет — FResolveIndirectionsOnLoadContext Context(Segments, InLibrary.SrcAccesses[SrcIndex], InLibrary);
243   Если (!ResolveIndirectionsOnLoad(Context))
245     Вызывает Context.Indirections.Empty()
246     Записывает в Context.Access.IndirectionStartIndex значение Context.Access.IndirectionEndIndex = INDEX_NONE
250 Цикл — for(int32 DestIndex = 0; DestIndex < DestCount; ++DestIndex)
252   Объявляет — TArrayView<FPropertyAccessSegment> Segments(&InLibrary.PathSegments[InLibrary.DestPaths[DestIndex].PathSegmentStartIndex], InLibrary.DestPaths[DestIndex].PathSegmentCount);
253   Объявляет — FResolveIndirectionsOnLoadContext Context(Segments, InLibrary.DestAccesses[DestIndex], InLibrary);
254   Если (!ResolveIndirectionsOnLoad(Context))
256     Вызывает Context.Indirections.Empty()
257     Записывает в Context.Access.IndirectionStartIndex значение Context.Access.IndirectionEndIndex = INDEX_NONE
261 Записывает в InLibrary.bHasBeenPostLoaded значение true
```

<a id="sym-1347546"></a>

## FPropertyAccessSystem::PerformCopy

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 264 · function

```
void FPropertyAccessSystem::PerformCopy(const FPropertyAccessCopy & Copy,const FProperty * InSrcProperty,const void * InSrcAddr,const FProperty * InDestProperty,void * InDestAddr,TFunctionRef<void (const FProperty *,void *)> InPostCopyOperation)
```

AST · строки 264–425

```
266 Выбор ветви — switch(Copy.Type)
268   Ветка EPropertyAccessCopyType::Plain
269     Вызывает checkSlow(InSrcProperty->PropertyFlags & CPF_IsPlainOldData)
270     Вызывает checkSlow(InDestProperty->PropertyFlags & CPF_IsPlainOldData)
271     Вызывает FMemory::Memcpy(InDestAddr, InSrcAddr, InSrcProperty->GetElementSize())
272     Выходит из ближайшего цикла или switch — break;
273   Ветка EPropertyAccessCopyType::Complex
274     Вызывает InSrcProperty->CopyCompleteValue(InDestAddr, InSrcAddr)
275     Выходит из ближайшего цикла или switch — break;
276   Ветка EPropertyAccessCopyType::Bool
277     Вызывает checkSlow(InSrcProperty->IsA<FBoolProperty>())
278     Вызывает checkSlow(InDestProperty->IsA<FBoolProperty>())
279     Вызывает static_cast<const FBoolProperty*>(InDestProperty)->SetPropertyValue(InDestAddr, static_cast<const FBoolProperty*>(InSrcProperty)->GetPropertyValue(InSrcAddr))
280     Выходит из ближайшего цикла или switch — break;
281   Ветка EPropertyAccessCopyType::Struct
282     Вызывает checkSlow(InSrcProperty->IsA<FStructProperty>())
283     Вызывает checkSlow(InDestProperty->IsA<FStructProperty>())
284     Вызывает static_cast<const FStructProperty*>(InDestProperty)->Struct->CopyScriptStruct(InDestAddr, InSrcAddr)
285     Выходит из ближайшего цикла или switch — break;
286   Ветка EPropertyAccessCopyType::Object
287     Вызывает checkSlow(InSrcProperty->IsA<FObjectPropertyBase>())
288     Вызывает checkSlow(InDestProperty->IsA<FObjectPropertyBase>())
289     Вызывает static_cast<const FObjectPropertyBase*>(InDestProperty)->SetObjectPropertyValue(InDestAddr, static_cast<const FObjectPropertyBase*>(InSrcProperty)->GetObjectPropertyValue(InSrcAddr))
290     Выходит из ближайшего цикла или switch — break;
291   Ветка EPropertyAccessCopyType::Name
292     Вызывает checkSlow(InSrcProperty->IsA<FNameProperty>())
293     Вызывает checkSlow(InDestProperty->IsA<FNameProperty>())
294     Вызывает static_cast<const FNameProperty*>(InDestProperty)->SetPropertyValue(InDestAddr, static_cast<const FNameProperty*>(InSrcProperty)->GetPropertyValue(InSrcAddr))
295     Выходит из ближайшего цикла или switch — break;
296   Ветка EPropertyAccessCopyType::Array
298     Вызывает checkSlow(InSrcProperty->IsA<FArrayProperty>())
299     Вызывает checkSlow(InDestProperty->IsA<FArrayProperty>())
300     Объявляет — const FArrayProperty* SrcArrayProperty = static_cast<const FArrayProperty*>(InSrcProperty);
301     Объявляет — const FArrayProperty* DestArrayProperty = static_cast<const FArrayProperty*>(InDestProperty);
302     Объявляет — FScriptArrayHelper SourceArrayHelper(SrcArrayProperty, InSrcAddr);
303     Объявляет — FScriptArrayHelper DestArrayHelper(DestArrayProperty, InDestAddr);
306     Объявляет — const int32 MinSize = FMath::Min(SourceArrayHelper.Num(), DestArrayHelper.Num());
307     Цикл — for(int32 ElementIndex = 0; ElementIndex < MinSize; ++ElementIndex)
309       Вызывает SrcArrayProperty->Inner->CopySingleValue(DestArrayHelper.GetRawPtr(ElementIndex), SourceArrayHelper.GetRawPtr(ElementIndex))
311     Выходит из ближайшего цикла или switch — break;
313   Ветка EPropertyAccessCopyType::PromoteBoolToByte
314     Вызывает checkSlow(InSrcProperty->IsA<FBoolProperty>())
315     Вызывает checkSlow(InDestProperty->IsA<FByteProperty>())
316     Вызывает static_cast<const FByteProperty*>(InDestProperty)->SetPropertyValue(InDestAddr, (uint8)static_cast<const FBoolProperty*>(InSrcProperty)->GetPropertyValue(InSrcAddr))
317     Выходит из ближайшего цикла или switch — break;
318   Ветка EPropertyAccessCopyType::PromoteBoolToInt32
319     Вызывает checkSlow(InSrcProperty->IsA<FBoolProperty>())
320     Вызывает checkSlow(InDestProperty->IsA<FIntProperty>())
321     Вызывает static_cast<const FIntProperty*>(InDestProperty)->SetPropertyValue(InDestAddr, (int32)static_cast<const FBoolProperty*>(InSrcProperty)->GetPropertyValue(InSrcAddr))
322     Выходит из ближайшего цикла или switch — break;
323   Ветка EPropertyAccessCopyType::PromoteBoolToInt64
324     Вызывает checkSlow(InSrcProperty->IsA<FBoolProperty>())
325     Вызывает checkSlow(InDestProperty->IsA<FInt64Property>())
326     Вызывает static_cast<const FInt64Property*>(InDestProperty)->SetPropertyValue(InDestAddr, (int64)static_cast<const FBoolProperty*>(InSrcProperty)->GetPropertyValue(InSrcAddr))
327     Выходит из ближайшего цикла или switch — break;
328   Ветка EPropertyAccessCopyType::PromoteBoolToFloat
329     Вызывает checkSlow(InSrcProperty->IsA<FBoolProperty>())
330     Вызывает checkSlow(InDestProperty->IsA<FFloatProperty>())
331     Вызывает static_cast<const FFloatProperty*>(InDestProperty)->SetPropertyValue(InDestAddr, (float)static_cast<const FBoolProperty*>(InSrcProperty)->GetPropertyValue(InSrcAddr))
332     Выходит из ближайшего цикла или switch — break;
333   Ветка EPropertyAccessCopyType::PromoteBoolToDouble
334     Вызывает checkSlow(InSrcProperty->IsA<FBoolProperty>())
335     Вызывает checkSlow(InDestProperty->IsA<FDoubleProperty>())
336     Вызывает static_cast<const FDoubleProperty*>(InDestProperty)->SetPropertyValue(InDestAddr, (double)static_cast<const FBoolProperty*>(InSrcProperty)->GetPropertyValue(InSrcAddr))
337     Выходит из ближайшего цикла или switch — break;
338   Ветка EPropertyAccessCopyType::PromoteByteToInt32
339     Вызывает checkSlow(InSrcProperty->IsA<FByteProperty>())
340     Вызывает checkSlow(InDestProperty->IsA<FIntProperty>())
341     Вызывает static_cast<const FIntProperty*>(InDestProperty)->SetPropertyValue(InDestAddr, (int32)static_cast<const FByteProperty*>(InSrcProperty)->GetPropertyValue(InSrcAddr))
342     Выходит из ближайшего цикла или switch — break;
343   Ветка EPropertyAccessCopyType::PromoteByteToInt64
344     Вызывает checkSlow(InSrcProperty->IsA<FByteProperty>())
345     Вызывает checkSlow(InDestProperty->IsA<FInt64Property>())
346     Вызывает static_cast<const FInt64Property*>(InDestProperty)->SetPropertyValue(InDestAddr, (int64)static_cast<const FByteProperty*>(InSrcProperty)->GetPropertyValue(InSrcAddr))
347     Выходит из ближайшего цикла или switch — break;
348   Ветка EPropertyAccessCopyType::PromoteByteToFloat
349     Вызывает checkSlow(InSrcProperty->IsA<FByteProperty>())
350     Вызывает checkSlow(InDestProperty->IsA<FFloatProperty>())
351     Вызывает static_cast<const FFloatProperty*>(InDestProperty)->SetPropertyValue(InDestAddr, (float)static_cast<const FByteProperty*>(InSrcProperty)->GetPropertyValue(InSrcAddr))
352     Выходит из ближайшего цикла или switch — break;
353   Ветка EPropertyAccessCopyType::PromoteByteToDouble
354     Вызывает checkSlow(InSrcProperty->IsA<FByteProperty>())
355     Вызывает checkSlow(InDestProperty->IsA<FDoubleProperty>())
356     Вызывает static_cast<const FDoubleProperty*>(InDestProperty)->SetPropertyValue(InDestAddr, (double)static_cast<const FByteProperty*>(InSrcProperty)->GetPropertyValue(InSrcAddr))
357     Выходит из ближайшего цикла или switch — break;
358   Ветка EPropertyAccessCopyType::PromoteInt32ToInt64
359     Вызывает checkSlow(InSrcProperty->IsA<FIntProperty>())
360     Вызывает checkSlow(InDestProperty->IsA<FInt64Property>())
361     Вызывает static_cast<const FInt64Property*>(InDestProperty)->SetPropertyValue(InDestAddr, (int64)static_cast<const FIntProperty*>(InSrcProperty)->GetPropertyValue(InSrcAddr))
362     Выходит из ближайшего цикла или switch — break;
363   Ветка EPropertyAccessCopyType::PromoteInt32ToFloat
364     Вызывает checkSlow(InSrcProperty->IsA<FIntProperty>())
365     Вызывает checkSlow(InDestProperty->IsA<FFloatProperty>())
366     Вызывает static_cast<const FFloatProperty*>(InDestProperty)->SetPropertyValue(InDestAddr, (float)static_cast<const FIntProperty*>(InSrcProperty)->GetPropertyValue(InSrcAddr))
367     Выходит из ближайшего цикла или switch — break;
368   Ветка EPropertyAccessCopyType::PromoteInt32ToDouble
369     Вызывает checkSlow(InSrcProperty->IsA<FIntProperty>())
370     Вызывает checkSlow(InDestProperty->IsA<FDoubleProperty>())
371     Вызывает static_cast<const FDoubleProperty*>(InDestProperty)->SetPropertyValue(InDestAddr, (double)static_cast<const FIntProperty*>(InSrcProperty)->GetPropertyValue(InSrcAddr))
372     Выходит из ближайшего цикла или switch — break;
373   Ветка EPropertyAccessCopyType::PromoteFloatToDouble
374     Вызывает checkSlow(InSrcProperty->IsA<FFloatProperty>())
375     Вызывает checkSlow(InDestProperty->IsA<FDoubleProperty>())
376     Вызывает static_cast<const FDoubleProperty*>(InDestProperty)->SetPropertyValue(InDestAddr, (double)static_cast<const FFloatProperty*>(InSrcProperty)->GetPropertyValue(InSrcAddr))
377     Выходит из ближайшего цикла или switch — break;
378   Ветка EPropertyAccessCopyType::DemoteDoubleToFloat
379     Вызывает checkSlow(InSrcProperty->IsA<FDoubleProperty>())
380     Вызывает checkSlow(InDestProperty->IsA<FFloatProperty>())
381     Вызывает static_cast<const FFloatProperty*>(InDestProperty)->SetPropertyValue(InDestAddr, (float)static_cast<const FDoubleProperty*>(InSrcProperty)->GetPropertyValue(InSrcAddr))
382     Выходит из ближайшего цикла или switch — break;
383   Ветка EPropertyAccessCopyType::PromoteArrayFloatToDouble
385     Вызывает checkSlow(InSrcProperty->IsA<FArrayProperty>())
386     Вызывает checkSlow(InDestProperty->IsA<FArrayProperty>())
387     Объявляет — const FArrayProperty* SrcArrayProperty = ExactCastField<const FArrayProperty>(InSrcProperty);
388     Объявляет — const FArrayProperty* DestArrayProperty = ExactCastField<const FArrayProperty>(InDestProperty);
389     Вызывает CopyAndCastFloatingPointArray<float, double>(SrcArrayProperty, InSrcAddr, DestArrayProperty, InDestAddr)
390     Выходит из ближайшего цикла или switch — break;
392   Ветка EPropertyAccessCopyType::DemoteArrayDoubleToFloat
394     Вызывает checkSlow(InSrcProperty->IsA<FArrayProperty>())
395     Вызывает checkSlow(InDestProperty->IsA<FArrayProperty>())
396     Объявляет — const FArrayProperty* SrcArrayProperty = ExactCastField<const FArrayProperty>(InSrcProperty);
397     Объявляет — const FArrayProperty* DestArrayProperty = ExactCastField<const FArrayProperty>(InDestProperty);
398     Вызывает CopyAndCastFloatingPointArray<double, float>(SrcArrayProperty, InSrcAddr, DestArrayProperty, InDestAddr)
399     Выходит из ближайшего цикла или switch — break;
401   Ветка EPropertyAccessCopyType::PromoteMapValueFloatToDouble
403     Вызывает checkSlow(InSrcProperty->IsA<FMapProperty>())
404     Вызывает checkSlow(InDestProperty->IsA<FMapProperty>())
405     Объявляет — const FMapProperty* SrcMapProperty = ExactCastField<const FMapProperty>(InSrcProperty);
406     Объявляет — const FMapProperty* DestMapProperty = ExactCastField<const FMapProperty>(InDestProperty);
407     Вызывает CopyAndCastFloatingPointMapValues<float, double>(SrcMapProperty, InSrcAddr, DestMapProperty, InDestAddr)
408     Выходит из ближайшего цикла или switch — break;
410   Ветка EPropertyAccessCopyType::DemoteMapValueDoubleToFloat
412     Вызывает checkSlow(InSrcProperty->IsA<FMapProperty>())
413     Вызывает checkSlow(InDestProperty->IsA<FMapProperty>())
414     Объявляет — const FMapProperty* SrcMapProperty = ExactCastField<const FMapProperty>(InSrcProperty);
415     Объявляет — const FMapProperty* DestMapProperty = ExactCastField<const FMapProperty>(InDestProperty);
416     Вызывает CopyAndCastFloatingPointMapValues<double, float>(SrcMapProperty, InSrcAddr, DestMapProperty, InDestAddr)
417     Выходит из ближайшего цикла или switch — break;
419   Ветка default
420     Вызывает check(false)
421     Выходит из ближайшего цикла или switch — break;
424 Вызывает InPostCopyOperation(InDestProperty, InDestAddr)
```

<a id="sym-1347547"></a>

## FPropertyAccessSystem::CallNativeAccessor

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 427 · function

```
void FPropertyAccessSystem::CallNativeAccessor(UObject * InObject,UFunction * InFunction,void * OutRetValue)
```

AST · строки 427–443

```
430 Вызывает check((InObject->GetFunctionCallspace(InFunction, nullptr) & FunctionCallspace::Local) != 0)
433 Вызывает check(InFunction->HasAnyFunctionFlags(FUNC_Native))
436 Вызывает check(InFunction->GetReturnProperty() != nullptr)
439 Вызывает check(InFunction->NumParms == 1)
441 Объявляет — FFrame Stack(InObject, InFunction, nullptr, nullptr, InFunction->ChildProperties);
442 Вызывает InFunction->Invoke(InObject, Stack, OutRetValue)
```

<a id="sym-1347548"></a>

## FPropertyAccessSystem::GetAccessAddress

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 449 · function

```
void FPropertyAccessSystem::GetAccessAddress(void * InContainer,const FPropertyAccessLibrary & InLibrary,const FPropertyAccessIndirectionChain & InAccess,PredicateType InAddressFunction)
```

AST · строки 449–593

```
452 Объявляет — TArray<uint8, TNonRelocatableInlineAllocator<64>> ArrayBuffer;
455 Объявляет — FProperty* BufferProperty = nullptr;
457 Объявляет — void* Address = InContainer;
459 Цикл — for(int32 IndirectionIndex = InAccess.IndirectionStartIndex; Address != nullptr && IndirectionIndex < InAccess.IndirectionEndIndex; ++IndirectionIndex)
461   Объявляет — const FPropertyAccessIndirection& Indirection = InLibrary.Indirections[IndirectionIndex];
463   Выбор ветви — switch(Indirection.Type)
465     Ветка EPropertyAccessIndirectionType::Offset
466       Записывает в Address значение static_cast<void*>(static_cast<uint8*>(Address) + Indirection.Offset)
467       Выходит из ближайшего цикла или switch — break;
468     Ветка EPropertyAccessIndirectionType::Object
470       Выбор ветви — switch(Indirection.ObjectType)
472         Ветка EPropertyAccessObjectType::Object
474           Объявляет — UObject* Object = *reinterpret_cast<UObject**>(static_cast<uint8*>(Address) + Indirection.Offset);
475           Записывает в Address значение static_cast<void*>(Object)
476           Выходит из ближайшего цикла или switch — break;
478         Ветка EPropertyAccessObjectType::WeakObject
480           Объявляет — TWeakObjectPtr<UObject>& WeakObjectPtr = *reinterpret_cast<TWeakObjectPtr<UObject>*>(static_cast<uint8*>(Address) + Indirection.Offset);
481           Объявляет — UObject* Object = WeakObjectPtr.Get();
482           Записывает в Address значение static_cast<void*>(Object)
483           Выходит из ближайшего цикла или switch — break;
485         Ветка EPropertyAccessObjectType::SoftObject
487           Объявляет — FSoftObjectPtr& SoftObjectPtr = *reinterpret_cast<FSoftObjectPtr*>(static_cast<uint8*>(Address) + Indirection.Offset);
488           Объявляет — UObject* Object = SoftObjectPtr.Get();
489           Записывает в Address значение static_cast<void*>(Object)
490           Выходит из ближайшего цикла или switch — break;
492         Ветка default
493           Записывает в Address значение nullptr
494           Вызывает checkNoEntry()
495           Выходит из ближайшего цикла или switch — break;
497       Выходит из ближайшего цикла или switch — break;
499     Ветка EPropertyAccessIndirectionType::Array
501       Если (FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Indirection.Property.Get()))
503         Объявляет — FScriptArrayHelper Helper(ArrayProperty, static_cast<uint8*>(Address) + Indirection.Offset);
504         Если (Helper.IsValidIndex(Indirection.ArrayIndex))
506           Записывает в Address значение static_cast<void*>(Helper.GetRawPtr(Indirection.ArrayIndex))
508         Иначе
510           Записывает в Address значение nullptr
513       Иначе
515         Записывает в Address значение nullptr
517       Выходит из ближайшего цикла или switch — break;
519     Ветка EPropertyAccessIndirectionType::ScriptFunction
520     Ветка EPropertyAccessIndirectionType::NativeFunction
522       Если (Indirection.Function != nullptr && Indirection.Function->GetReturnProperty() != nullptr)
524         Объявляет — UObject* CalleeObject = static_cast<UObject*>(Address);
527         Вызывает ArrayBuffer.SetNumUninitialized(Indirection.ReturnBufferSize + Indirection.ReturnBufferAlignment, EAllowShrinking::No)
528         Записывает в Address значение Align(ArrayBuffer.GetData(), Indirection.ReturnBufferAlignment)
531         Вызывает check(Indirection.Function->GetReturnProperty() == Indirection.Property.Get())
532         Вызывает Indirection.Property.Get()->InitializeValue(Address)
533         Записывает в BufferProperty значение Indirection.Property.Get()
535         Если (Indirection.Type == EPropertyAccessIndirectionType::NativeFunction)
537           Вызывает CallNativeAccessor(CalleeObject, Indirection.Function, Address)
539         Иначе
541           Вызывает CalleeObject->ProcessEvent(Indirection.Function, Address)
545         Выбор ветви — switch(Indirection.ObjectType)
547           Ветка EPropertyAccessObjectType::Object
549             Объявляет — UObject* Object = *static_cast<UObject**>(Address);
550             Записывает в Address значение static_cast<void*>(Object)
551             Выходит из ближайшего цикла или switch — break;
553           Ветка EPropertyAccessObjectType::WeakObject
555             Объявляет — TWeakObjectPtr<UObject>& WeakObjectPtr = *static_cast<TWeakObjectPtr<UObject>*>(Address);
556             Объявляет — UObject* Object = WeakObjectPtr.Get();
557             Записывает в Address значение static_cast<void*>(Object)
558             Выходит из ближайшего цикла или switch — break;
560           Ветка EPropertyAccessObjectType::SoftObject
562             Объявляет — FSoftObjectPtr& SoftObjectPtr = *reinterpret_cast<FSoftObjectPtr*>(Address);
563             Объявляет — UObject* Object = SoftObjectPtr.Get();
564             Записывает в Address значение static_cast<void*>(Object)
565             Выходит из ближайшего цикла или switch — break;
567           Ветка default
568             Выходит из ближайшего цикла или switch — break;
571       Иначе
573         Записывает в Address значение nullptr
575       Выходит из ближайшего цикла или switch — break;
577     Ветка default
578       Записывает в Address значение nullptr
579       Вызывает checkNoEntry()
580       Выходит из ближайшего цикла или switch — break;
584 Если (Address != nullptr)
586   Вызывает InAddressFunction(Address)
588   Если (BufferProperty != nullptr)
590     Вызывает BufferProperty->DestroyValue(Address)
```

<a id="sym-1347549"></a>

## FPropertyAccessSystem::GetAccessAddress

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 595 · function

```
void FPropertyAccessSystem::GetAccessAddress(void * InContainer,const FPropertyAccessLibrary & InLibrary,int32 InAccessIndex,TFunctionRef<void (const FProperty *,void *)> InFunction)
```

AST · строки 595–608

```
597 Если (InLibrary.DestAccesses.IsValidIndex(InAccessIndex))
599   Объявляет — const FPropertyAccessIndirectionChain& DestAccess = InLibrary.DestAccesses[InAccessIndex];
600   Если (FProperty* DestProperty = DestAccess.Property.Get())
602     Вызывает GetAccessAddress(InContainer, InLibrary, DestAccess, [&InFunction, DestProperty](void* InAddress) { InFunction(DestProperty, InAddress); })
```

<a id="sym-1347550"></a>

## FPropertyAccessSystem::GetAccessAddress::__anon476fabcf0102

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 603 · function

```
FPropertyAccessSystem::GetAccessAddress::__anon476fabcf0102(void* InAddress)
```

Лямбда AST · строки 603–605

```
602 Захват лямбды — [&InFunction, DestProperty]
604 Вызывает InFunction(DestProperty, InAddress)
```

<a id="sym-1347551"></a>

## FPropertyAccessSystem::ProcessCopy

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 611 · function

```
void FPropertyAccessSystem::ProcessCopy(UStruct * InStruct,void * InContainer,const FPropertyAccessLibrary & InLibrary,int32 InCopyIndex,int32 InBatchId,TFunctionRef<void (const FProperty *,void *)> InPostCopyOperation)
```

AST · строки 611–638

```
613 Если (InLibrary.bHasBeenPostLoaded)
615   Если (InLibrary.CopyBatchArray.IsValidIndex(InBatchId))
617     Объявляет — const FPropertyAccessCopy& Copy = InLibrary.CopyBatchArray[InBatchId].Copies[InCopyIndex];
618     Объявляет — const FPropertyAccessIndirectionChain& SrcAccess = InLibrary.SrcAccesses[Copy.AccessIndex];
619     Если (FProperty* SourceProperty = SrcAccess.Property.Get())
621       Вызывает GetAccessAddress(InContainer, InLibrary, SrcAccess, [InContainer, &InLibrary, &Copy, SourceProperty, &InPostCopyOperation](void* InSrcAddress) { for(int32 DestAccessIndex = Copy.DestAccessStartIndex; DestAccessIndex < Copy.DestAccessEndIndex; ++DestAccessIndex) { const FPropertyAccessIndirectionChain& DestAccess = InLibrary.DestAccesses[DestAccessIndex]; if(FProperty* DestProperty = DestAccess.Property.Get()) { GetAccessAddress(InContainer, InLibrary, DestAccess, [&InSrcAddress, &Copy, SourceProperty, DestProperty, &InPostCopyOperation](void* InDestAddress) { PerformCopy(Copy, SourceProperty, InSrcAddress, DestProperty, InDestAddress, InPostCopyOperation); }); } } })
```

<a id="sym-1347552"></a>

## FPropertyAccessSystem::ProcessCopy::__anon476fabcf0202

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 622 · function

```
FPropertyAccessSystem::ProcessCopy::__anon476fabcf0202(void* InSrcAddress)
```

Лямбда AST · строки 622–634

```
621 Захват лямбды — [InContainer, &InLibrary, &Copy, SourceProperty, &InPostCopyOperation]
623 Цикл — for(int32 DestAccessIndex = Copy.DestAccessStartIndex; DestAccessIndex < Copy.DestAccessEndIndex; ++DestAccessIndex)
625   Объявляет — const FPropertyAccessIndirectionChain& DestAccess = InLibrary.DestAccesses[DestAccessIndex];
626   Если (FProperty* DestProperty = DestAccess.Property.Get())
628     Вызывает GetAccessAddress(InContainer, InLibrary, DestAccess, [&InSrcAddress, &Copy, SourceProperty, DestProperty, &InPostCopyOperation](void* InDestAddress) { PerformCopy(Copy, SourceProperty, InSrcAddress, DestProperty, InDestAddress, InPostCopyOperation); })
```

<a id="sym-1347553"></a>

## FPropertyAccessSystem::ProcessCopy::__anon476fabcf0202::__anon476fabcf0302

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 629 · function

```
FPropertyAccessSystem::ProcessCopy::__anon476fabcf0202::__anon476fabcf0302(void* InDestAddress)
```

Лямбда AST · строки 629–631

```
628 Захват лямбды — [&InSrcAddress, &Copy, SourceProperty, DestProperty, &InPostCopyOperation]
630 Вызывает PerformCopy(Copy, SourceProperty, InSrcAddress, DestProperty, InDestAddress, InPostCopyOperation)
```

<a id="sym-1347554"></a>

## FPropertyAccessSystem::ProcessCopies

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 640 · function

```
void FPropertyAccessSystem::ProcessCopies(UStruct * InStruct,void * InContainer,const FPropertyAccessLibrary & InLibrary,int32 InBatchId)
```

AST · строки 640–655

```
642 Если (InLibrary.bHasBeenPostLoaded)
644   Если (InLibrary.CopyBatchArray.IsValidIndex(InBatchId))
648     Объявляет — const int32 NumCopies = InLibrary.CopyBatchArray[InBatchId].Copies.Num();
649     Цикл — for(int32 CopyIndex = 0; CopyIndex < NumCopies; ++CopyIndex)
651       Вызывает ProcessCopy(InStruct, InContainer, InLibrary, CopyIndex, InBatchId, [](const FProperty*, void*){})
```

<a id="sym-1347555"></a>

## FPropertyAccessSystem::ProcessCopies::__anon476fabcf0402

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 651 · function

```
FPropertyAccessSystem::ProcessCopies::__anon476fabcf0402(const FProperty*, void*)
```

Лямбда AST · строки 651–651

```
651 Захват лямбды — []
651 Пустое тело функции.
```

<a id="sym-1347556"></a>

## FPropertyAccessSystem::CopyAndCastFloatingPointArray

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 658 · function

```
void FPropertyAccessSystem::CopyAndCastFloatingPointArray(const FArrayProperty * SourceArrayProperty,const void * SourceAddress,const FArrayProperty * DestinationArrayProperty,void * DestinationAddress)
```

AST · строки 658–679

```
663 Вызывает checkSlow(SourceArrayProperty)
664 Вызывает checkSlow(SourceAddress)
665 Вызывает checkSlow(DestinationArrayProperty)
666 Вызывает checkSlow(DestinationAddress)
668 Объявляет — FScriptArrayHelper SourceArrayHelper(SourceArrayProperty, SourceAddress);
669 Объявляет — FScriptArrayHelper DestinationArrayHelper(DestinationArrayProperty, DestinationAddress);
671 Вызывает DestinationArrayHelper.Resize(SourceArrayHelper.Num())
672 Цикл — for (int32 i = 0; i < SourceArrayHelper.Num(); ++i)
674   Объявляет — const SourceType* SourceData = reinterpret_cast<const SourceType*>(SourceArrayHelper.GetRawPtr(i));
675   Объявляет — DestinationType* DestinationData = reinterpret_cast<DestinationType*>(DestinationArrayHelper.GetRawPtr(i));
677   Записывает в *DestinationData значение static_cast<DestinationType>(*SourceData)
```

<a id="sym-1347557"></a>

## FPropertyAccessSystem::CopyAndCastFloatingPointMapValues

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 682 · function

```
void FPropertyAccessSystem::CopyAndCastFloatingPointMapValues(const FMapProperty * SourceMapProperty,const void * SourceAddress,const FMapProperty * DestinationMapProperty,void * DestinationAddress)
```

AST · строки 682–703

```
687 Вызывает checkSlow(SourceMapProperty)
688 Вызывает checkSlow(SourceAddress)
689 Вызывает checkSlow(DestinationMapProperty)
690 Вызывает checkSlow(DestinationAddress)
692 Объявляет — FScriptMapHelper SourceMapHelper(SourceMapProperty, SourceAddress);
693 Объявляет — FScriptMapHelper DestinationMapHelper(DestinationMapProperty, DestinationAddress);
695 Вызывает DestinationMapHelper.EmptyValues()
696 Цикл — for (FScriptMapHelper::FIterator It(SourceMapHelper); It; ++It)
698   Объявляет — const void* KeyData = SourceMapHelper.GetKeyPtr(It);
699   Объявляет — const SourceType* SourceValueData = reinterpret_cast<const SourceType*>(SourceMapHelper.GetValuePtr(It));
700   Объявляет — DestinationType CastedType = static_cast<DestinationType>(*SourceValueData);
701   Вызывает DestinationMapHelper.AddPair(KeyData, &CastedType)
```

<a id="sym-1347558"></a>

## FPropertyAccessLibrary::FPropertyAccessLibrary

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 707 · prototype

```
FPropertyAccessLibrary::FPropertyAccessLibrary(const FPropertyAccessLibrary & Other)
```

Явное объявление · строки 707–707

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1347559"></a>

## FPropertyAccessLibrary::operator =

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 709 · function

```
const FPropertyAccessLibrary & FPropertyAccessLibrary::operator =(const FPropertyAccessLibrary & Other)
```

Границы Ctags · строки 709–724

```
712 Объявляет — FScopeLock Lock(&PropertyAccess::CriticalSection);
714 Записывает в PathSegments значение Other.PathSegments
715 Записывает в SrcPaths значение Other.SrcPaths
716 Записывает в DestPaths значение Other.DestPaths
717 Записывает в CopyBatchArray значение Other.CopyBatchArray
718 Записывает в SrcAccesses значение Other.SrcAccesses
719 Записывает в DestAccesses значение Other.DestAccesses
720 Записывает в Indirections значение Other.Indirections
721 Записывает в bHasBeenPostLoaded значение Other.bHasBeenPostLoaded
723 Возвращает *this
```

<a id="sym-1347560"></a>

## PropertyAccess::PostLoadLibrary

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 728 · function

```
void PropertyAccess::PostLoadLibrary(FPropertyAccessLibrary & InLibrary)
```

AST · строки 728–731

```
730 Вызывает ::FPropertyAccessSystem::PatchPropertyOffsets(InLibrary)
```

<a id="sym-1347561"></a>

## PropertyAccess::PatchPropertyOffsets

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 733 · function

```
void PropertyAccess::PatchPropertyOffsets(FPropertyAccessLibrary & InLibrary)
```

AST · строки 733–736

```
735 Вызывает ::FPropertyAccessSystem::PatchPropertyOffsets(InLibrary)
```

<a id="sym-1347562"></a>

## PropertyAccess::ProcessCopies

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 738 · function

```
void PropertyAccess::ProcessCopies(UObject * InObject,const FPropertyAccessLibrary & InLibrary,EPropertyAccessCopyBatch InBatchType)
```

AST · строки 738–741

```
740 Вызывает ProcessCopies(InObject, InLibrary, FCopyBatchId((__underlying_type(EPropertyAccessCopyBatch))InBatchType))
```

<a id="sym-1347563"></a>

## PropertyAccess::ProcessCopies

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 743 · function

```
void PropertyAccess::ProcessCopies(UObject * InObject,const FPropertyAccessLibrary & InLibrary,const FCopyBatchId & InBatchId)
```

AST · строки 743–746

```
745 Вызывает ::FPropertyAccessSystem::ProcessCopies(InObject->GetClass(), InObject, InLibrary, InBatchId.Id)
```

<a id="sym-1347564"></a>

## PropertyAccess::ProcessCopy

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 748 · function

```
void PropertyAccess::ProcessCopy(UObject * InObject,const FPropertyAccessLibrary & InLibrary,EPropertyAccessCopyBatch InBatchType,int32 InCopyIndex,TFunctionRef<void (const FProperty *,void *)> InPostCopyOperation)
```

AST · строки 748–751

```
750 Вызывает ProcessCopy(InObject, InLibrary, FCopyBatchId((__underlying_type(EPropertyAccessCopyBatch))InBatchType), InCopyIndex, InPostCopyOperation)
```

<a id="sym-1347565"></a>

## PropertyAccess::ProcessCopy

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 753 · function

```
void PropertyAccess::ProcessCopy(UObject * InObject,const FPropertyAccessLibrary & InLibrary,const FCopyBatchId & InBatchId,int32 InCopyIndex,TFunctionRef<void (const FProperty *,void *)> InPostCopyOperation)
```

AST · строки 753–756

```
755 Вызывает ::FPropertyAccessSystem::ProcessCopy(InObject->GetClass(), InObject, InLibrary, InCopyIndex, InBatchId.Id, InPostCopyOperation)
```

<a id="sym-1347566"></a>

## PropertyAccess::GetAccessAddress

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 758 · function

```
void PropertyAccess::GetAccessAddress(UObject * InObject,const FPropertyAccessLibrary & InLibrary,int32 InAccessIndex,TFunctionRef<void (const FProperty *,void *)> InFunction)
```

AST · строки 758–761

```
760 Вызывает ::FPropertyAccessSystem::GetAccessAddress(InObject, InLibrary, InAccessIndex, InFunction)
```

<a id="sym-1347567"></a>

## PropertyAccess::BindEvents

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 763 · function

```
void PropertyAccess::BindEvents(UObject * InObject,const FPropertyAccessLibrary & InLibrary)
```

AST · строки 763–765

```
764 Пустое тело функции.
```

<a id="sym-1347568"></a>

## PropertyAccess::GetEventId

Source/Runtime/Engine/Private/PropertyAccess.cpp, строка 767 · function

```
int32 PropertyAccess::GetEventId(const UClass * InClass,TArrayView<const FName> InPath)
```

AST · строки 767–770

```
769 Возвращает INDEX_NONE
```

<a id="sym-1347569"></a>

## UProxyLODMeshSimplificationSettings::UProxyLODMeshSimplificationSettings

Source/Runtime/Engine/Private/ProxyLODMeshSimplificationSettings.cpp, строка 15 · function

```
UProxyLODMeshSimplificationSettings::UProxyLODMeshSimplificationSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-1347570"></a>

## UProxyLODMeshSimplificationSettings::GetContainerName

Source/Runtime/Engine/Private/ProxyLODMeshSimplificationSettings.cpp, строка 20 · function

```
FName UProxyLODMeshSimplificationSettings::GetContainerName() const
```

AST · строки 20–24

```
22 Объявляет — static const FName ContainerName("Project");
23 Возвращает ContainerName
```

<a id="sym-1347571"></a>

## UProxyLODMeshSimplificationSettings::GetCategoryName

Source/Runtime/Engine/Private/ProxyLODMeshSimplificationSettings.cpp, строка 26 · function

```
FName UProxyLODMeshSimplificationSettings::GetCategoryName() const
```

AST · строки 26–30

```
28 Объявляет — static const FName EditorCategoryName("Editor");
29 Возвращает EditorCategoryName
```

<a id="sym-1347572"></a>

## UProxyLODMeshSimplificationSettings::SetProxyLODMeshReductionModuleName

Source/Runtime/Engine/Private/ProxyLODMeshSimplificationSettings.cpp, строка 32 · function

```
void UProxyLODMeshSimplificationSettings::SetProxyLODMeshReductionModuleName(FName InProxyLODMeshReductionModuleName)
```

AST · строки 32–36

```
34 Записывает в ProxyLODMeshReductionModuleName значение InProxyLODMeshReductionModuleName
35 Вызывает CVarProxyLODMeshReductionModule->Set(*ProxyLODMeshReductionModuleName.ToString())
```

<a id="sym-1347573"></a>

## UProxyLODMeshSimplificationSettings::PostInitProperties

Source/Runtime/Engine/Private/ProxyLODMeshSimplificationSettings.cpp, строка 38 · function

```
void UProxyLODMeshSimplificationSettings::PostInitProperties()
```

AST · строки 38–48

```
40 Вызывает Super::PostInitProperties()
42 Ветка препроцессора — #if WITH_EDITOR
43   Если (IsTemplate())
45     Вызывает ImportConsoleVariableValues()
```

<a id="sym-1347574"></a>

## UProxyLODMeshSimplificationSettings::PostEditChangeProperty

Source/Runtime/Engine/Private/ProxyLODMeshSimplificationSettings.cpp, строка 53 · function

```
void UProxyLODMeshSimplificationSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 53–61

```
55 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
57 Если (PropertyChangedEvent.Property)
59   Вызывает ExportValuesToConsoleVariables(PropertyChangedEvent.Property)
```

<a id="sym-1347575"></a>

## CacheOptimizeIndexBuffer

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 19 · function

```
void CacheOptimizeIndexBuffer(TArray<IndexDataType,Allocator> & Indices)
```

AST · строки 19–25

```
21 Объявляет — TArray<IndexDataType> TempIndices(Indices);
22 Объявляет — IMeshUtilities& MeshUtilities = FModuleManager::LoadModuleChecked<IMeshUtilities>("MeshUtilities");
23 Вызывает MeshUtilities.CacheOptimizeIndexBuffer(TempIndices)
24 Записывает в Indices значение TempIndices
```

<a id="sym-1347576"></a>

## AreIndexBuffersShaderResources

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 31 · function

```
bool AreIndexBuffersShaderResources(EShaderPlatform ShaderPlatform)
```

AST · строки 31–34

```
33 Возвращает AreBufferSRVsAlwaysCreatedByDefault(ShaderPlatform) || IsGPUSkinPassThroughSupported(ShaderPlatform)
```

<a id="sym-1347577"></a>

## FRawIndexBuffer::CacheOptimize

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 43 · function

```
void FRawIndexBuffer::CacheOptimize()
```

AST · строки 43–48

```
45 Ветка препроцессора — #if WITH_EDITOR
46   Вызывает CacheOptimizeIndexBuffer(Indices)
```

<a id="sym-1347578"></a>

## FRawIndexBuffer::InitRHI

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 50 · function

```
void FRawIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 50–67

```
52 Объявляет — uint32 Size = Indices.Num() * sizeof(uint16);
53 Если (Indices.Num() > 0)
56   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateIndex<uint16>(TEXT("FRawIndexBuffer"), Indices.Num()) .AddUsage(EBufferUsageFlags::Static) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask) .SetInitActionInitializer();
62   Объявляет — TRHIBufferInitializer<uint16> Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
63   Вызывает Initializer.WriteArray(MakeConstArrayView(Indices))
65   Записывает в IndexBufferRHI значение Initializer.Finalize()
```

<a id="sym-1347579"></a>

## operator <<

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 69 · function

```
FArchive & operator <<(FArchive & Ar,FRawIndexBuffer & I)
```

Границы Ctags · строки 69–73

```
71 Вызывает I.Indices.BulkSerialize( Ar )
72 Возвращает Ar
```

<a id="sym-1347580"></a>

## FRawIndexBuffer16or32::CacheOptimize

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 82 · function

```
void FRawIndexBuffer16or32::CacheOptimize()
```

AST · строки 82–87

```
84 Ветка препроцессора — #if WITH_EDITOR
85   Вызывает CacheOptimizeIndexBuffer(Indices)
```

<a id="sym-1347581"></a>

## FRawIndexBuffer16or32::ComputeIndexWidth

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 89 · function

```
void FRawIndexBuffer16or32::ComputeIndexWidth()
```

AST · строки 89–108

```
91 Если (GetFeatureLevel() < ERHIFeatureLevel::SM5)
93   Объявляет — const int32 NumIndices = Indices.Num();
94   Объявляет — bool bShouldUse32Bit = false;
95   Объявляет — int32 i = 0;
96   Цикл с условием — while (!bShouldUse32Bit && i < NumIndices)
98     Записывает в bShouldUse32Bit значение Indices[i] > MAX_uint16
99     Операция — i++
102   Записывает в b32Bit значение bShouldUse32Bit
104 Иначе
106   Записывает в b32Bit значение true
```

<a id="sym-1347582"></a>

## FRawIndexBuffer16or32::InitRHI

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 110 · function

```
void FRawIndexBuffer16or32::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 110–151

```
112 Объявляет — const int32 IndexStride = b32Bit ? sizeof(uint32) : sizeof(uint16);
113 Объявляет — const int32 NumIndices = Indices.Num();
114 Объявляет — const uint32 Size = NumIndices * IndexStride;
116 Если (Size > 0)
119   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateIndex(TEXT("FRawIndexBuffer"), Size, IndexStride) .AddUsage(EBufferUsageFlags::Static) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask) .SetInitActionInitializer();
126   Если (b32Bit)
128     Объявляет — TRHIBufferInitializer<uint32> Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
129     Вызывает Initializer.WriteArray(Indices)
130     Записывает в IndexBufferRHI значение Initializer.Finalize()
132   Иначе
134     Объявляет — TRHIBufferInitializer<uint16> Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
136     Цикл — for (int32 Index = 0; Index < NumIndices; ++Index)
138       Записывает в Initializer[Index] значение Indices[Index]
141     Записывает в IndexBufferRHI значение Initializer.Finalize()
147 Если (!GIsEditor && !IsRunningCommandlet())
149   Вызывает Indices.Empty()
```

<a id="sym-1347583"></a>

## operator <<

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 153 · function

```
FArchive & operator <<(FArchive & Ar,FRawIndexBuffer16or32 & I)
```

Границы Ctags · строки 153–157

```
155 Вызывает I.Indices.BulkSerialize( Ar )
156 Возвращает Ar
```

<a id="sym-1347584"></a>

## FRawStaticIndexBuffer::FRawStaticIndexBuffer

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 163 · function

```
FRawStaticIndexBuffer::FRawStaticIndexBuffer(bool InNeedsCPUAccess)
```

AST · строки 163–168

```
164 Инициализирует — : IndexStorage(InNeedsCPUAccess) , CachedNumIndices(-1) , b32Bit(false)
167 Пустое тело функции.
```

<a id="sym-1347585"></a>

## FRawStaticIndexBuffer::~FRawStaticIndexBuffer

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 170 · prototype

```
FRawStaticIndexBuffer::~FRawStaticIndexBuffer()
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1347586"></a>

## FRawStaticIndexBuffer::SetIndices

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 172 · function

```
void FRawStaticIndexBuffer::SetIndices(const TArray<uint32> & InIndices,EIndexBufferStride::Type DesiredStride)
```

AST · строки 172–217

```
174 Объявляет — int32 NumIndices = InIndices.Num();
175 Объявляет — bool bShouldUse32Bit = false;
178 Если (DesiredStride == EIndexBufferStride::Force32Bit)
180   Записывает в bShouldUse32Bit значение true
182 Иначе
182   Если (DesiredStride == EIndexBufferStride::AutoDetect)
184     Объявляет — int32 i = 0;
185     Цикл с условием — while (!bShouldUse32Bit && i < NumIndices)
187       Записывает в bShouldUse32Bit значение InIndices[i] > MAX_uint16
188       Операция — i++
193 Объявляет — int32 IndexStride = bShouldUse32Bit ? sizeof(uint32) : sizeof(uint16);
194 Вызывает IndexStorage.Empty(IndexStride * NumIndices)
195 Вызывает IndexStorage.AddUninitialized(IndexStride * NumIndices)
196 Записывает в CachedNumIndices значение NumIndices
199 Если (bShouldUse32Bit)
202   Вызывает check(IndexStorage.Num() == InIndices.Num() * InIndices.GetTypeSize())
203   Вызывает FMemory::Memcpy(IndexStorage.GetData(),InIndices.GetData(),IndexStorage.Num())
204   Записывает в b32Bit значение true
206 Иначе
209   Вызывает check(IndexStorage.Num() == InIndices.Num() * sizeof(uint16))
210   Объявляет — uint16* DestIndices16Bit = (uint16*)IndexStorage.GetData();
211   Цикл — for (int32 i = 0; i < NumIndices; ++i)
213     Записывает в DestIndices16Bit[i] значение InIndices[i]
215   Записывает в b32Bit значение false
```

<a id="sym-1347587"></a>

## FRawStaticIndexBuffer::InsertIndices

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 219 · function

```
void FRawStaticIndexBuffer::InsertIndices(const uint32 At,const uint32 * IndicesToAppend,const uint32 NumIndicesToAppend)
```

AST · строки 219–252

```
221 Если ( NumIndicesToAppend > 0 )
223   Объявляет — const uint32 IndexStride = b32Bit ? sizeof( uint32 ) : sizeof( uint16 );
225   Вызывает IndexStorage.InsertUninitialized( At * IndexStride, NumIndicesToAppend * IndexStride )
226   Записывает в CachedNumIndices значение IndexStorage.Num() / static_cast<int32>(IndexStride)
227   Объявляет — uint8* const DestIndices = &IndexStorage[ At * IndexStride ];
229   Если ( IndicesToAppend )
231     Если ( b32Bit )
234       Вызывает FMemory::Memcpy( DestIndices, IndicesToAppend, NumIndicesToAppend * IndexStride )
236     Иначе
239       Объявляет — uint16* DestIndices16Bit = (uint16*)DestIndices;
240       Цикл — for( uint32 Index = 0; Index < NumIndicesToAppend; ++Index )
242         Записывает в DestIndices16Bit[ Index ] значение IndicesToAppend[ Index ]
246   Иначе
249     Вызывает FMemory::Memset( DestIndices, 0, NumIndicesToAppend * IndexStride )
```

<a id="sym-1347588"></a>

## FRawStaticIndexBuffer::AppendIndices

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 254 · function

```
void FRawStaticIndexBuffer::AppendIndices(const uint32 * IndicesToAppend,const uint32 NumIndicesToAppend)
```

AST · строки 254–257

```
256 Вызывает InsertIndices( b32Bit ? IndexStorage.Num() / 4 : IndexStorage.Num() / 2, IndicesToAppend, NumIndicesToAppend )
```

<a id="sym-1347589"></a>

## FRawStaticIndexBuffer::RemoveIndicesAt

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 259 · function

```
void FRawStaticIndexBuffer::RemoveIndicesAt(const uint32 At,const uint32 NumIndicesToRemove)
```

AST · строки 259–267

```
261 Если ( NumIndicesToRemove > 0 )
263   Объявляет — const int32 IndexStride = b32Bit ? sizeof( uint32 ) : sizeof( uint16 );
264   Вызывает IndexStorage.RemoveAt( At * IndexStride, NumIndicesToRemove * IndexStride )
265   Записывает в CachedNumIndices значение IndexStorage.Num() / IndexStride
```

<a id="sym-1347590"></a>

## FRawStaticIndexBuffer::GetCopy

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 269 · function

```
void FRawStaticIndexBuffer::GetCopy(TArray<uint32> & OutIndices) const
```

AST · строки 269–291

```
271 Объявляет — int32 NumIndices = b32Bit ? (IndexStorage.Num() / 4) : (IndexStorage.Num() / 2);
272 Вызывает OutIndices.Empty(NumIndices)
273 Вызывает OutIndices.AddUninitialized(NumIndices)
275 Если (b32Bit)
278   Вызывает check(IndexStorage.Num() == OutIndices.Num() * OutIndices.GetTypeSize())
279   Вызывает FMemory::Memcpy(OutIndices.GetData(),IndexStorage.GetData(),IndexStorage.Num())
281 Иначе
284   Вызывает check(IndexStorage.Num() == OutIndices.Num() * sizeof(uint16))
285   Объявляет — const uint16* SrcIndices16Bit = (const uint16*)IndexStorage.GetData();
286   Цикл — for (int32 i = 0; i < NumIndices; ++i)
288     Записывает в OutIndices[i] значение SrcIndices16Bit[i]
```

<a id="sym-1347591"></a>

## FRawStaticIndexBuffer::ExpandTo32Bit

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 293 · function

```
void FRawStaticIndexBuffer::ExpandTo32Bit()
```

AST · строки 293–313

```
295 Если (b32Bit)
296   Завершает вызов без значения
298 Записывает в b32Bit значение true
299 Объявляет — bool bAllowCpuAccess = IndexStorage.GetAllowCPUAccess();
300 Объявляет — TResourceArray<uint8, INDEXBUFFER_ALIGNMENT> CopyIndex(bAllowCpuAccess);
301 Вызывает CopyIndex.Empty(sizeof(uint32) * CachedNumIndices)
302 Вызывает CopyIndex.AddUninitialized(sizeof(uint32) * CachedNumIndices)
304 Объявляет — uint16* SrcIndices16Bit = (uint16*)IndexStorage.GetData();
305 Объявляет — uint32* DstIndices32Bit = (uint32*)CopyIndex.GetData();
306 Цикл — for (int32 i = 0; i < CachedNumIndices; ++i)
308   Записывает в DstIndices32Bit[i] значение SrcIndices16Bit[i]
311 Вызывает IndexStorage.Empty()
312 Записывает в IndexStorage значение MoveTemp(CopyIndex)
```

<a id="sym-1347592"></a>

## FRawStaticIndexBuffer::AccessStream16

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 315 · function

```
const uint16 * FRawStaticIndexBuffer::AccessStream16() const
```

AST · строки 315–322

```
317 Если (!b32Bit)
319   Возвращает reinterpret_cast<const uint16*>(IndexStorage.GetData())
321 Возвращает nullptr
```

<a id="sym-1347593"></a>

## FRawStaticIndexBuffer::AccessStream32

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 324 · function

```
const uint32 * FRawStaticIndexBuffer::AccessStream32() const
```

AST · строки 324–331

```
326 Если (b32Bit)
328   Возвращает reinterpret_cast<const uint32*>(IndexStorage.GetData())
330 Возвращает nullptr
```

<a id="sym-1347594"></a>

## FRawStaticIndexBuffer::GetArrayView

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 333 · function

```
FIndexArrayView FRawStaticIndexBuffer::GetArrayView() const
```

AST · строки 333–337

```
335 Объявляет — int32 NumIndices = b32Bit ? (IndexStorage.Num() / 4) : (IndexStorage.Num() / 2);
336 Возвращает FIndexArrayView(IndexStorage.GetData(),NumIndices,b32Bit)
```

<a id="sym-1347595"></a>

## FRawStaticIndexBuffer::CreateRHIBuffer

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 339 · function

```
FBufferRHIRef FRawStaticIndexBuffer::CreateRHIBuffer(FRHICommandListBase & RHICmdList)
```

AST · строки 339–375

```
341 Объявляет — const uint32 IndexStride = b32Bit ? sizeof(uint32) : sizeof(uint16);
342 Объявляет — const uint32 SizeInBytes = IndexStorage.Num();
344 Если (GetNumIndices() > 0)
347   Объявляет — bool bIsShaderResource = AreIndexBuffersShaderResources(GMaxRHIShaderPlatform);
352   Обновляет bIsShaderResource операцией |= с IndexStorage.GetAllowCPUAccess()
354   Объявляет — const EBufferUsageFlags BufferFlags = EBufferUsageFlags::Static | (bIsShaderResource ? EBufferUsageFlags::ShaderResource : EBufferUsageFlags::None);
356   Объявляет — const static FLazyName ClassName32(TEXT("FRawStaticIndexBuffer32"));
357   Объявляет — const static FLazyName ClassName16(TEXT("FRawStaticIndexBuffer16"));
359   Объявляет — const TCHAR* BufferName = Is32Bit() ? TEXT("FRawStaticIndexBuffer32") : TEXT("FRawStaticIndexBuffer16");
362   Объявляет — FRHIBufferCreateDesc Desc = SizeInBytes ? (FRHIBufferCreateDesc::CreateIndex(BufferName, SizeInBytes, IndexStride).AddUsage(BufferFlags)) : FRHIBufferCreateDesc::CreateNull(BufferName);
367   Вызывает Desc.SetClassName(Is32Bit() ? ClassName32 : ClassName16)
368   Вызывает Desc.SetOwnerName(GetOwnerName())
369   Вызывает Desc.SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask)
370   Вызывает Desc.SetInitActionResourceArray(&IndexStorage)
372   Возвращает RHICmdList.CreateBuffer(Desc)
374 Возвращает nullptr
```

<a id="sym-1347596"></a>

## FRawStaticIndexBuffer::InitRHIForStreaming

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 377 · function

```
void FRawStaticIndexBuffer::InitRHIForStreaming(FRHIBuffer * IntermediateBuffer,FRHIResourceReplaceBatcher & Batcher)
```

AST · строки 377–383

```
379 Если (IndexBufferRHI && IntermediateBuffer)
381   Вызывает Batcher.EnqueueReplace(IndexBufferRHI, IntermediateBuffer)
```

<a id="sym-1347597"></a>

## FRawStaticIndexBuffer::ReleaseRHIForStreaming

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 385 · function

```
void FRawStaticIndexBuffer::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

AST · строки 385–391

```
387 Если (IndexBufferRHI)
389   Вызывает Batcher.EnqueueReplace(IndexBufferRHI, nullptr)
```

<a id="sym-1347598"></a>

## FRawStaticIndexBuffer::InitRHI

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 393 · function

```
void FRawStaticIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 393–397

```
395 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRawStaticIndexBuffer::InitRHI)
396 Записывает в IndexBufferRHI значение CreateRHIBuffer(RHICmdList)
```

<a id="sym-1347599"></a>

## FRawStaticIndexBuffer::Serialize

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 399 · function

```
void FRawStaticIndexBuffer::Serialize(FArchive & Ar,bool bNeedsCPUAccess)
```

AST · строки 399–437

```
401 Вызывает IndexStorage.SetAllowCPUAccess(bNeedsCPUAccess)
403 Если (Ar.UEVer() < VER_UE4_SUPPORT_32BIT_STATIC_MESH_INDICES)
405   Объявляет — TResourceArray<uint16,INDEXBUFFER_ALIGNMENT> LegacyIndices;
407   Записывает в b32Bit значение false
408   Вызывает LegacyIndices.BulkSerialize(Ar)
409   Объявляет — int32 NumIndices = LegacyIndices.Num();
410   Объявляет — int32 IndexStride = sizeof(uint16);
411   Вызывает IndexStorage.Empty(NumIndices * IndexStride)
412   Вызывает IndexStorage.AddUninitialized(NumIndices * IndexStride)
413   Вызывает FMemory::Memcpy(IndexStorage.GetData(),LegacyIndices.GetData(),IndexStorage.Num())
414   Записывает в CachedNumIndices значение IndexStorage.Num() / (b32Bit ? 4 : 2)
416 Иначе
418   Операция — Ar << b32Bit
419   Вызывает IndexStorage.BulkSerialize(Ar)
420   Записывает в CachedNumIndices значение IndexStorage.Num() / (b32Bit ? 4 : 2)
423   Объявляет — bool bShouldExpandTo32Bit = false;
425   Если (Ar.IsCooking() && CachedNumIndices > 0 && !b32Bit)
427     Записывает в bShouldExpandTo32Bit значение Ar.CookingTarget()->ShouldExpandTo32Bit((const uint16*)IndexStorage.GetData(), CachedNumIndices)
430   Операция — Ar << bShouldExpandTo32Bit
432   Если (Ar.IsLoading() && bShouldExpandTo32Bit && FPlatformMisc::Expand16BitIndicesTo32BitOnLoad())
434     Вызывает ExpandTo32Bit()
```

<a id="sym-1347600"></a>

## FRawStaticIndexBuffer::SerializeMetaData

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 439 · function

```
void FRawStaticIndexBuffer::SerializeMetaData(FArchive & Ar)
```

AST · строки 439–442

```
441 Операция — Ar << CachedNumIndices << b32Bit
```

<a id="sym-1347601"></a>

## FRawStaticIndexBuffer::ClearMetaData

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 444 · function

```
void FRawStaticIndexBuffer::ClearMetaData()
```

Выполняет присваивание CachedNumIndices из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 444–447

```
446 Записывает в CachedNumIndices значение -1
```

<a id="sym-1347602"></a>

## FRawStaticIndexBuffer::Discard

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 449 · function

```
void FRawStaticIndexBuffer::Discard()
```

AST · строки 449–453

```
451 Вызывает IndexStorage.SetAllowCPUAccess(false)
452 Вызывает IndexStorage.Discard()
```

<a id="sym-1347603"></a>

## FRawStaticIndexBuffer16or32Interface::IsSRVCreatedByDefault

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 455 · function

```
bool FRawStaticIndexBuffer16or32Interface::IsSRVCreatedByDefault(bool bAllowCPUAccess) const
```

AST · строки 455–464

```
458 Объявляет — bool bSRV = AreBufferSRVsAlwaysCreatedByDefault(GMaxRHIShaderPlatform);
462 Обновляет bSRV операцией |= с bAllowCPUAccess
463 Возвращает bSRV
```

<a id="sym-1347604"></a>

## FRawStaticIndexBuffer16or32Interface::IsShaderResource

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 466 · function

```
bool FRawStaticIndexBuffer16or32Interface::IsShaderResource(bool bAllowCPUAccess) const
```

AST · строки 466–476

```
470 Объявляет — bool bCanBeShaderResource = AreIndexBuffersShaderResources(GMaxRHIShaderPlatform);
474 Обновляет bCanBeShaderResource операцией |= с bAllowCPUAccess
475 Возвращает bCanBeShaderResource
```

<a id="sym-1347605"></a>

## FRawStaticIndexBuffer16or32Interface::IsSRVNeeded

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 479 · function

```
bool FRawStaticIndexBuffer16or32Interface::IsSRVNeeded(bool bAllowCPUAccess) const
```

AST · строки 479–488

```
482 Объявляет — bool bSRV = RHISupportsManualVertexFetch(GMaxRHIShaderPlatform) || IsGPUSkinPassThroughSupported(GMaxRHIShaderPlatform);
486 Обновляет bSRV операцией |= с bAllowCPUAccess
487 Возвращает bSRV
```

<a id="sym-1347606"></a>

## FRawStaticIndexBuffer16or32Interface::InitRHIForStreaming

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 490 · function

```
void FRawStaticIndexBuffer16or32Interface::InitRHIForStreaming(FRHIBuffer * IntermediateBuffer,size_t IndexSize,FRHIResourceReplaceBatcher & Batcher)
```

AST · строки 490–496

```
492 Если (IndexBufferRHI && IntermediateBuffer)
494   Вызывает Batcher.EnqueueReplace(IndexBufferRHI, IntermediateBuffer)
```

<a id="sym-1347607"></a>

## FRawStaticIndexBuffer16or32Interface::ReleaseRHIForStreaming

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 498 · function

```
void FRawStaticIndexBuffer16or32Interface::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

AST · строки 498–504

```
500 Если (IndexBufferRHI)
502   Вызывает Batcher.EnqueueReplace(IndexBufferRHI, nullptr)
```

<a id="sym-1347608"></a>

## FRawStaticIndexBuffer16or32Interface::CreateRHIIndexBufferInternal

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 506 · function

```
FBufferRHIRef FRawStaticIndexBuffer16or32Interface::CreateRHIIndexBufferInternal(FRHICommandListBase & RHICmdList,const TCHAR * InDebugName,const FName & InOwnerName,int32 IndexCount,size_t IndexSize,FResourceArrayInterface * ResourceArray,bool bIsShaderResource)
```

AST · строки 506–541

```
516 Объявляет — const uint32 Size = IndexCount * IndexSize;
518 Объявляет — FRHIBufferCreateDesc CreateDesc = Size ? (FRHIBufferCreateDesc::CreateIndex(InDebugName, Size, IndexSize).AddUsage(EBufferUsageFlags::Static)) : FRHIBufferCreateDesc::CreateNull(InDebugName);
522 Вызывает CreateDesc.SetClassName(InDebugName) .SetOwnerName(InOwnerName) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask)
526 Если (!CreateDesc.IsNull())
528   Если (bIsShaderResource)
531     Вызывает CreateDesc.AddUsage(EBufferUsageFlags::ShaderResource)
534   Если (ResourceArray)
536     Вызывает CreateDesc.SetInitActionResourceArray(ResourceArray)
540 Возвращает RHICmdList.CreateBuffer(CreateDesc)
```

<a id="sym-1347609"></a>

## FRawStaticIndexBuffer16or32::CacheOptimize

Source/Runtime/Engine/Private/RawIndexBuffer.cpp, строка 551 · function

```
void FRawStaticIndexBuffer16or32::CacheOptimize()
```

AST · строки 551–557

```
553 Ветка препроцессора — #if WITH_EDITOR
554   Вызывает CacheOptimizeIndexBuffer(Indices)
555   Записывает в CachedNumIndices значение Indices.Num()
```

<a id="sym-1347610"></a>

## FRayTracingVisualizationData::FRayTracingVisualizationData

Source/Runtime/Engine/Private/RayTracingVisualizationData.cpp, строка 22 · function

```
FRayTracingVisualizationData::FRayTracingVisualizationData()
```

AST · строки 22–96

```
25 Вызывает AddVisualizationMode(TEXT("Barycentrics"), LOCTEXT("Barycentrics", "Barycentrics"), FModeType::Standard, RAY_TRACING_DEBUG_VIZ_BARYCENTRICS, false)
29 Вызывает AddVisualizationMode(TEXT("PrimaryRays"), LOCTEXT("PrimaryRays", "Primary Rays"), FModeType::Standard, RAY_TRACING_DEBUG_VIZ_PRIMARY_RAYS, true)
32 Вызывает AddVisualizationMode(TEXT("Radiance"), LOCTEXT("Radiance", "Radiance"), FModeType::Other, RAY_TRACING_DEBUG_VIZ_RADIANCE, true)
33 Вызывает AddVisualizationMode(TEXT("WorldNormal"), LOCTEXT("WorldNormal", "World Normal"), FModeType::Standard, RAY_TRACING_DEBUG_VIZ_WORLD_NORMAL, false)
34 Вызывает AddVisualizationMode(TEXT("BaseColor"), LOCTEXT("BaseColor", "Base Color"), FModeType::Standard, RAY_TRACING_DEBUG_VIZ_BASE_COLOR, false)
35 Вызывает AddVisualizationMode(TEXT("DiffuseColor"), LOCTEXT("DiffuseColor", "Diffuse Color"), FModeType::Other, RAY_TRACING_DEBUG_VIZ_DIFFUSE_COLOR, false)
36 Вызывает AddVisualizationMode(TEXT("SpecularColor"), LOCTEXT("SpecularColor", "Specular Color"), FModeType::Other, RAY_TRACING_DEBUG_VIZ_SPECULAR_COLOR, false)
37 Вызывает AddVisualizationMode(TEXT("Opacity"), LOCTEXT("Opacity", "Opacity"), FModeType::Other, RAY_TRACING_DEBUG_VIZ_OPACITY, false)
38 Вызывает AddVisualizationMode(TEXT("Metallic"), LOCTEXT("Metallic", "Metallic"), FModeType::Other, RAY_TRACING_DEBUG_VIZ_METALLIC, false)
39 Вызывает AddVisualizationMode(TEXT("Specular"), LOCTEXT("Specular", "Specular"), FModeType::Other, RAY_TRACING_DEBUG_VIZ_SPECULAR, false)
40 Вызывает AddVisualizationMode(TEXT("Roughness"), LOCTEXT("Roughness", "Roughness"), FModeType::Other, RAY_TRACING_DEBUG_VIZ_ROUGHNESS, false)
41 Вызывает AddVisualizationMode(TEXT("Ior"), LOCTEXT("Ior", "Ior"), FModeType::Other, RAY_TRACING_DEBUG_VIZ_IOR, false)
42 Вызывает AddVisualizationMode(TEXT("ShadingModelID"), LOCTEXT("ShadingModelID", "Shading Model ID"), FModeType::Other, RAY_TRACING_DEBUG_VIZ_SHADING_MODEL, false)
43 Вызывает AddVisualizationMode(TEXT("BlendingMode"), LOCTEXT("BlendingMode", "Blending Mode"), FModeType::Other, RAY_TRACING_DEBUG_VIZ_BLENDING_MODE, false)
44 Вызывает AddVisualizationMode(TEXT("PrimitiveLightingChannelMask"), LOCTEXT("PrimitiveLightingChannelMask", "Primitive Lighting Channel Mask"), FModeType::Other, RAY_TRACING_DEBUG_VIZ_LIGHTING_CHANNEL_MASK, false)
45 Вызывает AddVisualizationMode(TEXT("CustomData"), LOCTEXT("CustomData", "Custom Data"), FModeType::Other, RAY_TRACING_DEBUG_VIZ_CUSTOM_DATA, false)
46 Вызывает AddVisualizationMode(TEXT("GBufferAO"), LOCTEXT("GBufferAO", "GBuffer AO"), FModeType::Other, RAY_TRACING_DEBUG_VIZ_GBUFFER_AO, false)
47 Вызывает AddVisualizationMode(TEXT("IndirectIrradiance"), LOCTEXT("IndirectIrradiance", "Indirect Irradiance"), FModeType::Other, RAY_TRACING_DEBUG_VIZ_INDIRECT_IRRADIANCE, true)
48 Вызывает AddVisualizationMode(TEXT("WorldPosition"), LOCTEXT("WorldPosition", "World Position"), FModeType::Other, RAY_TRACING_DEBUG_VIZ_WORLD_POSITION, false)
49 Вызывает AddVisualizationMode(TEXT("HitKind"), LOCTEXT("HitKind", "Hit Kind"), FModeType::Other, RAY_TRACING_DEBUG_VIZ_HITKIND, false)
50 Вызывает AddVisualizationMode(TEXT("WorldTangent"), LOCTEXT("WorldTangent", "World Tangent"), FModeType::Other, RAY_TRACING_DEBUG_VIZ_WORLD_TANGENT, false)
51 Вызывает AddVisualizationMode(TEXT("Anisotropy"), LOCTEXT("Anisotropy", "Anisotropy"), FModeType::Other, RAY_TRACING_DEBUG_VIZ_ANISOTROPY, false)
54 Вызывает AddVisualizationMode(TEXT("Instances"), LOCTEXT("Instances", "Instances"), FModeType::Standard, RAY_TRACING_DEBUG_VIZ_INSTANCES, false)
55 Вызывает AddVisualizationMode(TEXT("Triangles"), LOCTEXT("Triangles", "Triangles"), FModeType::Standard, RAY_TRACING_DEBUG_VIZ_TRIANGLES, false)
56 Если (GRHIGlobals.RayTracing.SupportsClusterOps)
58   Вызывает AddVisualizationMode(TEXT("Clusters"), LOCTEXT("Clusters", "Clusters"), FModeType::Standard, RAY_TRACING_DEBUG_VIZ_CLUSTERS, false)
60 Вызывает AddVisualizationMode(TEXT("DynamicInstances"), LOCTEXT("DynamicInstances", "Dynamic Instances"), FModeType::Standard, RAY_TRACING_DEBUG_VIZ_DYNAMIC_INSTANCES, false)
61 Вызывает AddVisualizationMode(TEXT("ProxyType"), LOCTEXT("ProxyType", "Proxy Type"), FModeType::Standard, RAY_TRACING_DEBUG_VIZ_PROXY_TYPE, false)
62 Вызывает AddVisualizationMode(TEXT("Picker"), LOCTEXT("Picker", "Picker"), FModeType::Standard, RAY_TRACING_DEBUG_VIZ_PICKER, false)
63 Вызывает AddVisualizationMode(TEXT("LightGridOccupancy"), LOCTEXT("LightGridOccupancy", "Light Grid Occupancy"), FModeType::Standard, RAY_TRACING_DEBUG_VIZ_LIGHT_GRID_COUNT, false)
66 Вызывает AddVisualizationMode(TEXT("InstanceOverlap"), LOCTEXT("InstanceOverlap", "Instance Overlap"), FModeType::Performance, RAY_TRACING_DEBUG_VIZ_INSTANCE_OVERLAP, false)
67 Вызывает AddVisualizationMode(TEXT("TriangleHitCount"), LOCTEXT("TriangleHitCount", "Triangle Hit Count"), FModeType::Performance, RAY_TRACING_DEBUG_VIZ_TRIANGLE_HITCOUNT, false)
68 Вызывает AddVisualizationMode(TEXT("HitCountPerInstance"), LOCTEXT("HitCountPerInstance", "Hit Count Per Instance"), FModeType::Performance, RAY_TRACING_DEBUG_VIZ_HITCOUNT_PER_INSTANCE, false)
70 Вызывает AddVisualizationMode(TEXT("Traversal Primary Node"), LOCTEXT("TraversalPrimaryNode", "Traversal Primary Node"), FModeType::Performance, RAY_TRACING_DEBUG_VIZ_TRAVERSAL_PRIMARY_NODE, false, /*bHiddenInEditor*/ true)
71 Вызывает AddVisualizationMode(TEXT("Traversal Primary Cluster"), LOCTEXT("TraversalPrimaryCluster", "Traversal Primary Cluster"), FModeType::Performance, RAY_TRACING_DEBUG_VIZ_TRAVERSAL_PRIMARY_CLUSTER, false, /*bHiddenInEditor*/ true)
72 Вызывает AddVisualizationMode(TEXT("Traversal Primary Triangle"), LOCTEXT("TraversalPrimaryTriangle", "Traversal Primary Triangle"), FModeType::Performance, RAY_TRACING_DEBUG_VIZ_TRAVERSAL_PRIMARY_TRIANGLE, false, /*bHiddenInEditor*/ true)
73 Вызывает AddVisualizationMode(TEXT("Traversal Primary All"), LOCTEXT("TraversalPrimaryAll", "Traversal Primary All"), FModeType::Performance, RAY_TRACING_DEBUG_VIZ_TRAVERSAL_PRIMARY_ALL, false, /*bHiddenInEditor*/ true)
74 Вызывает AddVisualizationMode(TEXT("Traversal Primary Statistics"), LOCTEXT("TraversalPrimaryStatistics", "Traversal Primary Statistics"), FModeType::Performance, RAY_TRACING_DEBUG_VIZ_TRAVERSAL_PRIMARY_STATISTICS, false, /*bHiddenInEditor*/ true)
76 Вызывает AddVisualizationMode(TEXT("Traversal Secondary Node"), LOCTEXT("TraversalSecondaryNode", "Traversal Secondary Node"), FModeType::Performance, RAY_TRACING_DEBUG_VIZ_TRAVERSAL_SECONDARY_NODE, false, /*bHiddenInEditor*/ true)
77 Вызывает AddVisualizationMode(TEXT("Traversal Secondary Cluster"), LOCTEXT("TraversalSecondaryCluster", "Traversal Secondary Cluster"), FModeType::Performance, RAY_TRACING_DEBUG_VIZ_TRAVERSAL_SECONDARY_CLUSTER, false, /*bHiddenInEditor*/ true)
78 Вызывает AddVisualizationMode(TEXT("Traversal Secondary Triangle"), LOCTEXT("TraversalSecondaryTriangle", "Traversal Secondary Triangle"), FModeType::Performance, RAY_TRACING_DEBUG_VIZ_TRAVERSAL_SECONDARY_TRIANGLE, false, /*bHiddenInEditor*/ true)
79 Вызывает AddVisualizationMode(TEXT("Traversal Secondary All"), LOCTEXT("TraversalSecondaryAll", "Traversal Secondary All"), FModeType::Performance, RAY_TRACING_DEBUG_VIZ_TRAVERSAL_SECONDARY_ALL, false, /*bHiddenInEditor*/ true)
80 Вызывает AddVisualizationMode(TEXT("Traversal Secondary Statistics"), LOCTEXT("TraversalSecondaryStatistics", "Traversal Secondary Statistics"), FModeType::Performance, RAY_TRACING_DEBUG_VIZ_TRAVERSAL_SECONDARY_STATISTICS, false, /*bHiddenInEditor*/ true)
82 Если (GRHISupportsShaderTimestamp)
84   Вызывает AddVisualizationMode(TEXT("Timing Traversal"), LOCTEXT("TimingTraversal", "Timing - Traversal"), FModeType::Timing, RAY_TRACING_DEBUG_VIZ_TIMING_TRAVERSAL, false)
85   Вызывает AddVisualizationMode(TEXT("Timing Material"), LOCTEXT("TimingMaterial", "Timing - Material"), FModeType::Timing, RAY_TRACING_DEBUG_VIZ_TIMING_MATERIAL, false)
86   Вызывает AddVisualizationMode(TEXT("Timing AHS"), LOCTEXT("TimingAHS", "Timing - Material (Alpha Only)"), FModeType::Timing, RAY_TRACING_DEBUG_VIZ_TIMING_ANY_HIT, false)
89 Если (Substrate::IsSubstrateEnabled())
91   Вызывает AddVisualizationMode(TEXT("SubstrateMaterialProperties"), LOCTEXT("SubstrateMaterialProperties", "Substrate Material Properties"), FModeType::Other, RAY_TRACING_DEBUG_VIZ_SUBSTRATE_DATA, true)
95 Вызывает ConfigureConsoleCommand()
```

<a id="sym-1347611"></a>

## FRayTracingVisualizationData::AddVisualizationMode

Source/Runtime/Engine/Private/RayTracingVisualizationData.cpp, строка 98 · function

```
void FRayTracingVisualizationData::AddVisualizationMode(const TCHAR * ModeString,const FText & ModeText,const FModeType ModeType,int32 ModeID,bool bTonemapped,bool bHiddenInEditor)
```

AST · строки 98–123

```
107 Если (!GRHIGlobals.RayTracing.SupportsShaders && !(GRHIGlobals.RayTracing.SupportsInlineRayTracing && RayTracingDebugModeSupportsInline(ModeID)))
109   Завершает вызов без значения
112 Объявляет — const FName ModeName = FName(ModeString);
114 Объявляет — FModeRecord& Record = ModeMap.Emplace(ModeName);
115 Записывает в Record.ModeString значение FString(ModeString)
116 Записывает в Record.ModeName значение ModeName
117 Записывает в Record.ModeText значение ModeText
118 Записывает в Record.ModeDesc значение FText::GetEmpty()
119 Записывает в Record.ModeType значение ModeType
120 Записывает в Record.ModeID значение ModeID
121 Записывает в Record.bTonemapped значение bTonemapped
122 Записывает в Record.bHiddenInEditor значение bHiddenInEditor
```

<a id="sym-1347612"></a>

## FRayTracingVisualizationData::GetModeDisplayName

Source/Runtime/Engine/Private/RayTracingVisualizationData.cpp, строка 125 · function

```
FText FRayTracingVisualizationData::GetModeDisplayName(const FName & InModeName) const
```

AST · строки 125–135

```
127 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
129   Возвращает Record->ModeText
131 Иначе
133   Возвращает FText::GetEmpty()
```

<a id="sym-1347613"></a>

## FRayTracingVisualizationData::GetModeID

Source/Runtime/Engine/Private/RayTracingVisualizationData.cpp, строка 137 · function

```
int32 FRayTracingVisualizationData::GetModeID(const FName & InModeName) const
```

AST · строки 137–147

```
139 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
141   Возвращает Record->ModeID
143 Иначе
145   Возвращает INDEX_NONE
```

<a id="sym-1347614"></a>

## FRayTracingVisualizationData::GetModeTonemapped

Source/Runtime/Engine/Private/RayTracingVisualizationData.cpp, строка 149 · function

```
bool FRayTracingVisualizationData::GetModeTonemapped(const FName & InModeName) const
```

AST · строки 149–159

```
151 Если (const FModeRecord* Record = ModeMap.Find(InModeName))
153   Возвращает Record->bTonemapped
155 Иначе
157   Возвращает false
```

<a id="sym-1347615"></a>

## FRayTracingVisualizationData::HasOverrides

Source/Runtime/Engine/Private/RayTracingVisualizationData.cpp, строка 161 · function

```
bool FRayTracingVisualizationData::HasOverrides() const
```

AST · строки 161–164

```
163 Возвращает GRayTracingVisualizeMode != NAME_None && GetModeID(GRayTracingVisualizeMode) != INDEX_NONE
```

<a id="sym-1347616"></a>

## FRayTracingVisualizationData::ApplyOverrides

Source/Runtime/Engine/Private/RayTracingVisualizationData.cpp, строка 166 · function

```
FName FRayTracingVisualizationData::ApplyOverrides(const FName & InModeName) const
```

AST · строки 166–170

```
168 Вызывает check(IsInParallelRenderingThread())
169 Возвращает HasOverrides() ? GRayTracingVisualizeMode : InModeName
```

<a id="sym-1347617"></a>

## FRayTracingVisualizationData::ConfigureConsoleCommand

Source/Runtime/Engine/Private/RayTracingVisualizationData.cpp, строка 172 · function

```
void FRayTracingVisualizationData::ConfigureConsoleCommand()
```

AST · строки 172–186

```
174 Объявляет — FString AvailableVisualizationModes;
175 Цикл — for (TModeMap::TConstIterator It = ModeMap.CreateConstIterator(); It; ++It)
177   Объявляет — const FModeRecord& Record = It.Value();
178   Обновляет AvailableVisualizationModes операцией += с FString("\n  ")
179   Обновляет AvailableVisualizationModes операцией += с Record.ModeString
182 Записывает в ConsoleDocumentationVisualizationMode значение TEXT("When the viewport view-mode is set to 'Ray Tracing Debug', this command specifies which of the various modes to display. Values entered other than the allowed values shown below will be ignored.")
183 Обновляет ConsoleDocumentationVisualizationMode операцией += с AvailableVisualizationModes
185 Вызывает CVarRayTracingVisualize->SetHelp(*ConsoleDocumentationVisualizationMode)
```

<a id="sym-1347618"></a>

## GetRayTracingVisualizationData

Source/Runtime/Engine/Private/RayTracingVisualizationData.cpp, строка 188 · function

```
FRayTracingVisualizationData & GetRayTracingVisualizationData()
```

Границы Ctags · строки 188–192

```
190 Объявляет — static FRayTracingVisualizationData GRayTracingVisualizationData;
191 Возвращает GRayTracingVisualizationData
```

<a id="sym-1347619"></a>

## ARectLight::ARectLight

Source/Runtime/Engine/Private/RectLight.cpp, строка 8 · function

```
ARectLight::ARectLight(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–15

```
9 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<URectLightComponent>(TEXT("LightComponent0")))
11 Записывает в RectLightComponent значение CastChecked<URectLightComponent>(GetLightComponent())
12 Записывает в RectLightComponent->Mobility значение EComponentMobility::Stationary
14 Записывает в RootComponent значение RectLightComponent
```

<a id="sym-1347620"></a>

## ARectLight::EditorApplyScale

Source/Runtime/Engine/Private/RectLight.cpp, строка 18 · function

```
void ARectLight::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

AST · строки 18–25

```
20 Объявляет — const FVector ModifiedScale = DeltaScale * ( AActor::bUsePercentageBasedScaling ? 10000.0f : 100.0f );
22 Вызывает FMath::ApplyScaleToFloat( RectLightComponent->AttenuationRadius, ModifiedScale, 1.0f )
24 Вызывает PostEditChange()
```

<a id="sym-1347621"></a>

## FRectLightSceneProxy::FRectLightSceneProxy

Source/Runtime/Engine/Private/RectLightSceneProxy.cpp, строка 12 · function

```
FRectLightSceneProxy::FRectLightSceneProxy(const URectLightComponent * Component)
```

AST · строки 12–15

```
13 Инициализирует — : FRectLightSceneProxy(URectLightComponent::BuildSceneProxyDesc(*Component))
14 Пустое тело функции.
```

<a id="sym-1347622"></a>

## FRectLightSceneProxy::FRectLightSceneProxy

Source/Runtime/Engine/Private/RectLightSceneProxy.cpp, строка 17 · function

```
FRectLightSceneProxy::FRectLightSceneProxy(const FRectLightSceneProxyDesc & LightDesc)
```

AST · строки 17–32

```
18 Инициализирует — : FLocalLightSceneProxy(LightDesc) , SourceWidth(FMath::Max(1, LightDesc.SourceWidth)) , SourceHeight(FMath::Max(1, LightDesc.SourceHeight)) , BarnDoorAngle(FMath::Clamp(LightDesc.BarnDoorAngle, 0.f, GetRectLightBarnDoorMaxAngle())) , BarnDoorLength(FMath::Max(0.1f, LightDesc.BarnDoorLength)) , SourceTexture(LightDesc.SourceTexture) , RectAtlasId(~0u) , LightFunctionConeAngleTangent(LightDesc.LightFunctionConeAngle > 0 ? FMath::Tan(FMath::Clamp(LightDesc.LightFunctionConeAngle, 0.0f, 89.0f) * (float)UE_PI / 180.0f) : 0.0f) , SourceTextureScaleOffset(FVector4f( FMath::Clamp(LightDesc.SourceTextureScale.X, 0.f, 1.f), FMath::Clamp(LightDesc.SourceTextureScale.Y, 0.f, 1.f), FMath::Clamp(LightDesc.SourceTextureOffset.X, 0.f, 1.f), FMath::Clamp(LightDesc.SourceTextureOffset.Y, 0.f, 1.f)))
31 Пустое тело функции.
```

<a id="sym-1347623"></a>

## FRectLightSceneProxy::~FRectLightSceneProxy

Source/Runtime/Engine/Private/RectLightSceneProxy.cpp, строка 34 · function

```
FRectLightSceneProxy::~FRectLightSceneProxy()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1347624"></a>

## FRectLightSceneProxy::IsRectLight

Source/Runtime/Engine/Private/RectLightSceneProxy.cpp, строка 36 · function

```
bool FRectLightSceneProxy::IsRectLight() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–39

```
38 Возвращает true
```

<a id="sym-1347625"></a>

## FRectLightSceneProxy::HasSourceTexture

Source/Runtime/Engine/Private/RectLightSceneProxy.cpp, строка 41 · function

```
bool FRectLightSceneProxy::HasSourceTexture() const
```

Результат определяет оператор != для левого операнда SourceTexture и правого операнда nullptr.

AST · строки 41–44

```
43 Возвращает SourceTexture != nullptr
```

<a id="sym-1347626"></a>

## FRectLightSceneProxy::GetLightShaderParameters

Source/Runtime/Engine/Private/RectLightSceneProxy.cpp, строка 47 · function

```
void FRectLightSceneProxy::GetLightShaderParameters(FLightRenderParameters & LightParameters,uint32 Flags) const
```

AST · строки 47–101

```
49 Объявляет — FLinearColor LightColor = GetColor();
50 Обновляет LightColor операцией /= с 0.5f * SourceWidth * SourceHeight
51 Записывает в LightParameters.WorldPosition значение GetOrigin()
52 Записывает в LightParameters.InvRadius значение InvRadius
53 Записывает в LightParameters.Color значение LightColor
54 Записывает в LightParameters.FalloffExponent значение 0.0f
56 Записывает в LightParameters.Direction значение FVector3f(-GetDirection())
57 Записывает в LightParameters.Tangent значение FVector3f(WorldToLight.M[0][2], WorldToLight.M[1][2], WorldToLight.M[2][2])
58 Записывает в LightParameters.SpotAngles значение FVector2f(-2.0f, 1.0f)
59 Записывает в LightParameters.SpecularScale значение FMath::Clamp(SpecularScale, 0.f, 1.f)
60 Записывает в LightParameters.DiffuseScale значение FMath::Clamp(DiffuseScale, 0.f, 1.f)
61 Записывает в LightParameters.SourceRadius значение SourceWidth * 0.5f
62 Записывает в LightParameters.SoftSourceRadius значение 0.0f
63 Записывает в LightParameters.SourceLength значение SourceHeight * 0.5f
64 Записывает в LightParameters.RectLightBarnCosAngle значение FMath::Cos(FMath::DegreesToRadians(BarnDoorAngle))
65 Записывает в LightParameters.RectLightBarnLength значение BarnDoorLength
66 Записывает в LightParameters.RectLightAtlasUVOffset значение FVector2f::ZeroVector
67 Записывает в LightParameters.RectLightAtlasUVScale значение FVector2f::ZeroVector
68 Записывает в LightParameters.RectLightAtlasMaxLevel значение FLightRenderParameters::GetRectLightAtlasInvalidMIPLevel()
69 Записывает в LightParameters.IESAtlasIndex значение INDEX_NONE
70 Записывает в LightParameters.InverseExposureBlend значение InverseExposureBlend
71 Записывает в LightParameters.LightFunctionAtlasLightIndex значение GetLightFunctionAtlasLightIndex()
72 Записывает в LightParameters.bAffectsTranslucentLighting значение AffectsTranslucentLighting() ? 1 : 0
74 Если (IESAtlasId != ~0)
76   Вызывает GetSceneInterface()->GetLightIESAtlasSlot(this, &LightParameters)
79 Если (RectAtlasId != ~0u)
81   Вызывает GetSceneInterface()->GetRectLightAtlasSlot(this, &LightParameters)
85 Если (!!(Flags & ELightShaderParameterFlags::RectAsSpotLight))
87   Объявляет — float ClampedOuterConeAngle = FMath::DegreesToRadians(89.001f);
88   Объявляет — float ClampedInnerConeAngle = FMath::DegreesToRadians(70.0f);
89   Объявляет — float CosOuterCone = FMath::Cos(ClampedOuterConeAngle);
90   Объявляет — float CosInnerCone = FMath::Cos(ClampedInnerConeAngle);
91   Объявляет — float InvCosConeDifference = 1.0f / (CosInnerCone - CosOuterCone);
93   Записывает в LightParameters.Color значение GetColor()
94   Записывает в LightParameters.FalloffExponent значение 8.0f
95   Записывает в LightParameters.SpotAngles значение FVector2f(CosOuterCone, InvCosConeDifference)
96   Записывает в LightParameters.SourceRadius значение (SourceWidth + SourceHeight) * 0.5 * 0.5f
97   Записывает в LightParameters.SourceLength значение 0.0f
98   Записывает в LightParameters.RectLightBarnCosAngle значение 0.0f
99   Записывает в LightParameters.RectLightBarnLength значение -2.0f
```

<a id="sym-1347627"></a>

## FRectLightSceneProxy::GetWholeSceneProjectedShadowInitializer

Source/Runtime/Engine/Private/RectLightSceneProxy.cpp, строка 107 · function

```
bool FRectLightSceneProxy::GetWholeSceneProjectedShadowInitializer(const FSceneViewFamily & ViewFamily,TArray<FWholeSceneProjectedShadowInitializer,TInlineAllocator<6>> & OutInitializers) const
```

AST · строки 107–127

```
109 Если (ViewFamily.GetFeatureLevel() >= ERHIFeatureLevel::SM5 && GAllowPointLightCubemapShadows != 0)
112   Объявляет — FWholeSceneProjectedShadowInitializer& OutInitializer = *new(OutInitializers) FWholeSceneProjectedShadowInitializer;
113   Записывает в OutInitializer.PreShadowTranslation значение -GetLightToWorld().GetOrigin()
114   Записывает в OutInitializer.WorldToLight значение GetWorldToLight().RemoveTranslation()
115   Записывает в OutInitializer.Scales значение FVector2D(1, 1)
116   Записывает в OutInitializer.SubjectBounds значение FBoxSphereBounds(FVector(0, 0, 0), FVector(Radius, Radius, Radius), Radius)
117   Записывает в OutInitializer.WAxis значение FVector4(0, 0, 1, 0)
118   Записывает в OutInitializer.MinLightW значение 0.1f
119   Записывает в OutInitializer.MaxDistanceToCastInLightW значение Radius
120   Записывает в OutInitializer.bOnePassPointLightShadow значение true
122   Записывает в OutInitializer.bRayTracedDistanceField значение UseRayTracedDistanceFieldShadows() && DoesPlatformSupportDistanceFieldShadowing(ViewFamily.GetShaderPlatform())
123   Возвращает true
126 Возвращает false
```

<a id="sym-1347628"></a>

## FRectLightSceneProxyDesc::Serialize

Source/Runtime/Engine/Private/RectLightSceneProxyDesc.cpp, строка 5 · function

```
void FRectLightSceneProxyDesc::Serialize(FArchive & Ar)
```

AST · строки 5–17

```
7 Вызывает FLocalLightSceneProxyDesc::Serialize(Ar)
9 Операция — Ar << SourceWidth
10 Операция — Ar << SourceHeight
11 Операция — Ar << BarnDoorAngle
12 Операция — Ar << BarnDoorLength
13 Операция — Ar << LightFunctionConeAngle
14 Операция — Ar << SourceTexture
15 Операция — Ar << SourceTextureScale
16 Операция — Ar << SourceTextureOffset
```

<a id="sym-1347629"></a>

## GenerateObjectsClusters

Source/Runtime/Engine/Private/ReferenceCluster.cpp, строка 6 · function

```
TArray<TArray<FGuid>> GenerateObjectsClusters(const TArray<TPair<FGuid,TArray<FGuid>>> & InObjects)
```

AST · строки 6–53

```
8 Объявляет — TArray<TArray<FGuid>> Result;
9 Вызывает Result.Reserve(InObjects.Num())
11 Объявляет — TMap<FGuid, TSet<FGuid>> Graph;
12 Вызывает Graph.Reserve(InObjects.Num())
14 Перебор — for (const auto& [Object, References] : InObjects)
16   Объявляет — TSet<FGuid>& ObjectReferences = Graph.FindOrAdd(Object);
17   Вызывает ObjectReferences.Reserve(References.Num())
19   Перебор — for (const FGuid& Reference : References)
21     Вызывает ObjectReferences.Add(Reference)
22     Вызывает Graph.FindOrAdd(Reference).FindOrAdd(Object)
26 Объявляет — TSet<FGuid> VisitedObjects;
27 Вызывает VisitedObjects.Reserve(InObjects.Num())
29 Объявляет — TArray<FGuid> ObjectStack;
30 Перебор — for (const auto& ObjectNode : Graph)
32   Если (!VisitedObjects.Contains(ObjectNode.Key))
34     Объявляет — TArray<FGuid>& NewCluster = Result.Emplace_GetRef();
36     Вызывает ObjectStack.Reset()
37     Вызывает ObjectStack.Add(ObjectNode.Key)
39     Цикл с условием — while (!ObjectStack.IsEmpty())
41       Объявляет — const FGuid Object = ObjectStack.Pop(EAllowShrinking::No);
42       Если (!VisitedObjects.Contains(Object))
44         Вызывает VisitedObjects.Add(Object)
45         Вызывает NewCluster.Add(Object)
46         Вызывает ObjectStack.Append(Graph[Object].Array())
52 Возвращает MoveTemp(Result)
```

<a id="sym-1347630"></a>

## SafeEnd

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 28 · function

```
int32 SafeEnd(int32 Offset,int32 Limit)
```

AST · строки 28–31

```
30 Возвращает (Offset <= MAX_int32 - Limit) ? Offset + Limit : MAX_int32
```

<a id="sym-1347631"></a>

## AppendAsUtf8

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 37 · function

```
void AppendAsUtf8(TArray<char> & Dest,const TCHAR * Source,int32 SourceLen)
```

AST · строки 37–43

```
39 Объявляет — int32 Utf8Len = FPlatformString::ConvertedLength<UTF8CHAR>(Source, SourceLen);
40 Объявляет — int32 OldNum = Dest.Num();
41 Вызывает Dest.SetNumUninitialized(OldNum + Utf8Len)
42 Вызывает FPlatformString::Convert(reinterpret_cast<UTF8CHAR*>(Dest.GetData()) + OldNum, Utf8Len, Source, SourceLen)
```

<a id="sym-1347632"></a>

## AppendJsonEscaped

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 46 · function

```
void AppendJsonEscaped(FStringBuilderBase & Builder,FStringView Str)
```

AST · строки 46–89

```
48 Цикл — for (int32 i = 0; i < Str.Len(); ++i)
50   Объявляет — TCHAR Ch = Str[i];
51   Выбор ветви — switch (Ch)
53     Ветка '\\'
53       Вызывает Builder.Append(TEXT("\\\\"))
53       Выходит из ближайшего цикла или switch — break;
54     Ветка '"'
54       Вызывает Builder.Append(TEXT("\\\""))
54       Выходит из ближайшего цикла или switch — break;
55     Ветка '\n'
55       Вызывает Builder.Append(TEXT("\\n"))
55       Выходит из ближайшего цикла или switch — break;
56     Ветка '\r'
56       Вызывает Builder.Append(TEXT("\\r"))
56       Выходит из ближайшего цикла или switch — break;
57     Ветка '\t'
57       Вызывает Builder.Append(TEXT("\\t"))
57       Выходит из ближайшего цикла или switch — break;
58     Ветка '\b'
58       Вызывает Builder.Append(TEXT("\\b"))
58       Выходит из ближайшего цикла или switch — break;
59     Ветка '\f'
59       Вызывает Builder.Append(TEXT("\\f"))
59       Выходит из ближайшего цикла или switch — break;
60     Ветка default
61       Если (Ch < 0x20)
63         Вызывает Builder.Appendf(TEXT("\\u%04x"), static_cast<uint32>(Ch))
65       Иначе
65         Если (Ch > 0x7E)
68           Объявляет — uint32 Codepoint = static_cast<uint32>(Ch);
69           Если (Codepoint <= 0xFFFF)
71             Вызывает Builder.Appendf(TEXT("\\u%04x"), Codepoint)
73           Иначе
76             Обновляет Codepoint операцией -= с 0x10000
77             Вызывает Builder.Appendf(TEXT("\\u%04x\\u%04x"), 0xD800 + (Codepoint >> 10), 0xDC00 + (Codepoint & 0x3FF))
82         Иначе
84           Вызывает Builder.AppendChar(Ch)
86       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1347633"></a>

## AppendJsonString

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 91 · function

```
void AppendJsonString(FStringBuilderBase & Builder,FStringView Str)
```

AST · строки 91–96

```
93 Вызывает Builder.AppendChar(TEXT('"'))
94 Вызывает AppendJsonEscaped(Builder, Str)
95 Вызывает Builder.AppendChar(TEXT('"'))
```

<a id="sym-1347634"></a>

## AppendCVarJson

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 100 · function

```
void AppendCVarJson(FStringBuilderBase & Builder,FStringView Name,IConsoleVariable * CVar)
```

AST · строки 100–119

```
102 Объявляет — FString Value = CVar->GetString();
103 Объявляет — FString HelpText = CVar->GetHelp();
104 Объявляет — int32 NewlineIdx;
105 Если (HelpText.FindChar('\n', NewlineIdx))
107   Вызывает HelpText.LeftInline(NewlineIdx)
109 Вызывает HelpText.TrimStartAndEndInline()
111 Вызывает Builder.Append(TEXT("\"name\":"))
112 Вызывает AppendJsonString(Builder, Name)
113 Вызывает Builder.Append(TEXT(",\"value\":"))
114 Вызывает AppendJsonString(Builder, Value)
115 Вызывает Builder.Append(TEXT(",\"source\":\""))
116 Вызывает Builder.Append(GetConsoleVariableSetByName(CVar->GetFlags()))
117 Вызывает Builder.Append(TEXT("\",\"help\":"))
118 Вызывает AppendJsonString(Builder, HelpText)
```

<a id="sym-1347635"></a>

## FRemoteConsoleLogCapture::FRemoteConsoleLogCapture

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 125 · function

```
FRemoteConsoleLogCapture::FRemoteConsoleLogCapture()
```

AST · строки 125–125

```
125 Инициализирует — : bSubscribed(false)
125 Пустое тело функции.
```

<a id="sym-1347636"></a>

## FRemoteConsoleLogCapture::~FRemoteConsoleLogCapture

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 126 · function

```
FRemoteConsoleLogCapture::~FRemoteConsoleLogCapture()
```

Передаёт управление Unsubscribe без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает Unsubscribe()
```

<a id="sym-1347637"></a>

## FRemoteConsoleLogCapture::Subscribe

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 131 · function

```
void FRemoteConsoleLogCapture::Subscribe()
```

AST · строки 131–139

```
133 Объявляет — FScopeLock Lock(&DrainLock);
134 Если (!bSubscribed)
136   Записывает в bSubscribed значение true
137   Вызывает GLog->AddOutputDevice(this)
```

<a id="sym-1347638"></a>

## FRemoteConsoleLogCapture::Unsubscribe

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 141 · function

```
void FRemoteConsoleLogCapture::Unsubscribe()
```

AST · строки 141–149

```
143 Объявляет — FScopeLock Lock(&DrainLock);
144 Если (bSubscribed)
146   Вызывает GLog->RemoveOutputDevice(this)
147   Записывает в bSubscribed значение false
```

<a id="sym-1347639"></a>

## FRemoteConsoleLogCapture::DrainInto

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 152 · function

```
bool FRemoteConsoleLogCapture::DrainInto(TArray<char> & OutBuffer)
```

AST · строки 152–161

```
154 Объявляет — FScopeLock Lock(&QueueLock);
155 Если (Utf8Queue.Num() == 0)
157   Возвращает false
159 Вызывает Swap(OutBuffer, Utf8Queue)
160 Возвращает true
```

<a id="sym-1347640"></a>

## FRemoteConsoleLogCapture::Serialize

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 164 · function

```
void FRemoteConsoleLogCapture::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

AST · строки 164–192

```
166 Если (!bSubscribed.load(std::memory_order_acquire))
168   Завершает вызов без значения
172 Объявляет — const TCHAR* VerbosityStr = ToString(Verbosity);
173 Объявляет — TStringBuilder<512> Builder;
174 Объявляет — TStringBuilder<64> CatName;
175 Вызывает Category.AppendString(CatName)
177 Вызывает Builder.Append(TEXT("{\"op\":\"log\",\"cat\":"))
178 Вызывает AppendJsonString(Builder, CatName.ToView())
179 Вызывает Builder.Append(TEXT(",\"v\":\""))
180 Вызывает Builder.Append(VerbosityStr)
181 Вызывает Builder.Append(TEXT("\",\"line\":"))
182 Вызывает AppendJsonString(Builder, FStringView(V))
183 Вызывает Builder.Append(TEXT("}\n"))
185 Объявляет — int32 Utf8Len = FPlatformString::ConvertedLength<UTF8CHAR>(Builder.GetData(), Builder.Len());
187 Объявляет — FScopeLock Lock(&QueueLock);
188 Если (Utf8Queue.Num() + Utf8Len <= MaxQueueBytes)
190   Вызывает AppendAsUtf8(Utf8Queue, Builder.GetData(), Builder.Len())
```

<a id="sym-1347641"></a>

## FRemoteConsoleServer::FRecvBuffer::Fill

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 206 · function

```
bool FRemoteConsoleServer::FRecvBuffer::Fill(ITransport & Transport,int32 TimeoutMs)
```

Границы Ctags · строки 206–234

```
208 Если (Pos > 0 && Pos < Len)
210   Вызывает FMemory::Memmove(Data.GetData(), Data.GetData() + Pos, Len - Pos)
211   Обновляет Len операцией -= с Pos
212   Записывает в Pos значение 0
214 Иначе
214   Если (Pos >= Len)
216     Записывает в Pos значение 0
217     Записывает в Len значение 0
220 Объявляет — constexpr int32 ReadSize = 4096;
221 Если (Data.Num() < Len + ReadSize)
223   Вызывает Data.SetNumUninitialized(Len + ReadSize)
226 Объявляет — int32 Received = Transport.Recv(Data.GetData() + Len, ReadSize, TimeoutMs);
227 Если (Received < 0)
229   Записывает в bDisconnected значение true
230   Возвращает false
232 Обновляет Len операцией += с Received
233 Возвращает true
```

<a id="sym-1347642"></a>

## FRemoteConsoleServer::FRecvBuffer::ReadLine

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 236 · function

```
bool FRemoteConsoleServer::FRecvBuffer::ReadLine(TAnsiStringBuilder<512> & OutLine,ITransport & Transport,int32 TimeoutMs)
```

Границы Ctags · строки 236–306

```
238 Вызывает OutLine.Reset()
239 Записывает в bLineTooLong значение false
241 Цикл с условием — while (true)
243   Цикл — for (int32 i = Pos; i < Len; ++i)
245     Если (Data[i] == '\n')
247       Объявляет — int32 LineEnd = i;
248       Если (LineEnd > Pos && Data[LineEnd - 1] == '\r')
250         Операция — LineEnd--
252       Вызывает OutLine.Append(Data.GetData() + Pos, LineEnd - Pos)
253       Записывает в Pos значение i + 1
254       Возвращает true
258   Если (Pos < Len)
260     Вызывает OutLine.Append(Data.GetData() + Pos, Len - Pos)
261     Записывает в Pos значение Len
265   Если (OutLine.Len() > MaxLineLength)
267     Вызывает OutLine.Reset()
268     Записывает в bLineTooLong значение true
270     Объявляет — int32 DrainBudget = MaxLineLength;
271     Цикл с условием — while (DrainBudget > 0)
273       Цикл — for (int32 i = Pos; i < Len; ++i)
275         Если (Data[i] == '\n')
277           Записывает в Pos значение i + 1
278           Возвращает false
281       Обновляет DrainBudget операцией -= с (Len - Pos)
282       Записывает в Pos значение Len
283       Если (!Fill(Transport, TimeoutMs))
285         Возвращает false
287       Если (Pos >= Len)
289         Возвращает false
293     Записывает в bDisconnected значение true
294     Возвращает false
297   Если (!Fill(Transport, TimeoutMs))
299     Возвращает false
301   Если (Pos >= Len)
303     Возвращает false
```

<a id="sym-1347643"></a>

## FRemoteConsoleServer::FRecvBuffer::HasData

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 308 · function

```
bool FRemoteConsoleServer::FRecvBuffer::HasData(ITransport & Transport)
```

Границы Ctags · строки 308–316

```
310 Если (Pos < Len)
312   Возвращает true
315 Возвращает Fill(Transport, 0) && Pos < Len
```

<a id="sym-1347644"></a>

## FRemoteConsoleServer::SendLine

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 319 · function

```
bool FRemoteConsoleServer::SendLine(ITransport & Transport,FStringBuilderBase & Builder)
```

AST · строки 319–328

```
321 Если (Builder.Len() == 0 || Builder.LastChar() != TEXT('\n'))
323   Вызывает Builder.AppendChar(TEXT('\n'))
326 Объявляет — FTCHARToUTF8 Utf8(Builder.GetData(), Builder.Len());
327 Возвращает Transport.Send(Utf8.Get(), Utf8.Length())
```

<a id="sym-1347645"></a>

## FRemoteConsoleServer::IsHandshake

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 331 · function

```
bool FRemoteConsoleServer::IsHandshake(FAnsiStringView Data)
```

AST · строки 331–334

```
333 Возвращает Data.Len() > 0 && Data[0] == '{' && Data.Contains(ANSITEXTVIEW("hello"))
```

<a id="sym-1347646"></a>

## FRemoteConsoleServer::HandleConnection

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 337 · function

```
void FRemoteConsoleServer::HandleConnection(ITransport & Transport)
```

AST · строки 337–544

```
339 Объявляет — FRecvBuffer Buffer;
340 Объявляет — FCompletionCache CompletionCache;
341 Объявляет — FRemoteConsoleLogCapture LogCapture;
343 Объявляет — TAnsiStringBuilder<512> Line;
344 Объявляет — TArray<char> LogBuffer;
345 Объявляет — TStringBuilder<1024> Response;
348 Если (!Buffer.ReadLine(Line, Transport, GReadLineTimeoutMs))
350   Завершает вызов без значения
357 Объявляет — TSharedPtr<FJsonObject> HelloObj;
358 Объявляет — TSharedRef<TJsonReader<ANSICHAR>> JsonReader = TJsonReaderFactory<ANSICHAR>::Create(Line.ToString());
360 Если (!FJsonSerializer::Deserialize(JsonReader, HelloObj) || !HelloObj.IsValid())
362   Вызывает Response.Reset()
363   Вызывает Response.Append(TEXT("{\"op\":\"error\",\"msg\":\"invalid JSON\"}"))
364   Вызывает SendLine(Transport, Response)
365   Завершает вызов без значения
367 Объявляет — FString Op;
368 Если (!HelloObj->TryGetStringField(TEXT("op"), Op) || Op != TEXT("hello"))
370   Вызывает Response.Reset()
371   Вызывает Response.Append(TEXT("{\"op\":\"error\",\"msg\":\"expected hello\"}"))
372   Вызывает SendLine(Transport, Response)
373   Завершает вызов без значения
375 Объявляет — int64 Id = 0;
376 Вызывает HelloObj->TryGetNumberField(TEXT("id"), Id)
378 Вызывает Response.Appendf(TEXT("{\"id\":%lld,\"op\":\"hello\",\"version\":1}"), Id)
379 Если (!SendLine(Transport, Response))
381   Завершает вызов без значения
383 Вызывает Response.Reset()
384 Вызывает Line.Reset()
388 Вызывает LogCapture.Subscribe()
390 Объявляет — double LastRecvTime = FPlatformTime::Seconds();
392 Цикл с условием — while (true)
395   Вызывает LogBuffer.Reset()
396   Объявляет — bool bHadLogs = LogCapture.DrainInto(LogBuffer);
397   Если (bHadLogs)
399     Если (!Transport.Send(LogBuffer.GetData(), LogBuffer.Num()))
401       Выходит из ближайшего цикла или switch — break;
406   Если (!Buffer.HasData(Transport))
408     Если (Buffer.bDisconnected)
410       Выходит из ближайшего цикла или switch — break;
413     Если (GConnectionTimeoutSeconds > 0.0)
415       Если ((FPlatformTime::Seconds() - LastRecvTime) > GConnectionTimeoutSeconds)
417         Выходит из ближайшего цикла или switch — break;
422     Если (!bHadLogs)
424       Вызывает FPlatformProcess::Sleep(GPollIntervalSeconds)
426     Переходит к следующей итерации — continue;
429   Записывает в LastRecvTime значение FPlatformTime::Seconds()
432   Если (!Buffer.ReadLine(Line, Transport, GReadLineTimeoutMs))
434     Если (Buffer.bDisconnected)
436       Выходит из ближайшего цикла или switch — break;
438     Если (Buffer.bLineTooLong)
440       Вызывает Response.Reset()
441       Вызывает Response.Append(TEXT("{\"op\":\"error\",\"msg\":\"line too long\"}"))
442       Если (!SendLine(Transport, Response))
444         Выходит из ближайшего цикла или switch — break;
447     Переходит к следующей итерации — continue;
449   Если (Line.Len() == 0)
451     Переходит к следующей итерации — continue;
455   Объявляет — FUTF8ToTCHAR Utf8Decoded(Line.ToString(), Line.Len());
456   Объявляет — FStringView JsonView(Utf8Decoded.Get(), Utf8Decoded.Length());
457   Объявляет — TSharedPtr<FJsonObject> RequestObj;
458   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::CreateFromView(JsonView);
459   Если (!FJsonSerializer::Deserialize(Reader, RequestObj) || !RequestObj.IsValid())
461     Вызывает Response.Reset()
462     Вызывает Response.Append(TEXT("{\"op\":\"error\",\"msg\":\"invalid JSON\"}"))
463     Если (!SendLine(Transport, Response))
465       Выходит из ближайшего цикла или switch — break;
467     Переходит к следующей итерации — continue;
471   Объявляет — int64 Id = 0;
472   Вызывает RequestObj->TryGetNumberField(TEXT("id"), Id)
473   Объявляет — FString Op;
474   Вызывает RequestObj->TryGetStringField(TEXT("op"), Op)
475   Вызывает Response.Reset()
476   Вызывает Response.Appendf(TEXT("{\"id\":%lld,\"op\":"), Id)
478   Если (Op == TEXT("exec"))
480     Объявляет — FString Command;
481     Вызывает RequestObj->TryGetStringField(TEXT("cmd"), Command)
482     Вызывает Response.Append(TEXT("\"exec\","))
485     Вызывает HandleExec(Command, Response)
487   Иначе
487     Если (Op == TEXT("complete"))
489       Объявляет — FString Prefix;
490       Вызывает RequestObj->TryGetStringField(TEXT("q"), Prefix)
491       Объявляет — int32 Offset = 0, Limit = 50;
492       Объявляет — double OffsetVal, LimitVal;
493       Если (RequestObj->TryGetNumberField(TEXT("offset"), OffsetVal))
495         Записывает в Offset значение static_cast<int32>(FMath::Clamp(OffsetVal, 0.0, static_cast<double>(MAX_int32)))
497       Если (RequestObj->TryGetNumberField(TEXT("limit"), LimitVal))
499         Записывает в Limit значение static_cast<int32>(FMath::Clamp(LimitVal, 0.0, static_cast<double>(MAX_int32)))
501       Если (Limit <= 0)
503         Записывает в Limit значение 50
505       Если (Limit > 10000)
507         Записывает в Limit значение 10000
509       Если (Offset < 0)
511         Записывает в Offset значение 0
514       Вызывает Response.Append(TEXT("\"complete\","))
515       Вызывает HandleComplete(Prefix, Offset, Limit, CompletionCache, Response)
517     Иначе
517       Если (Op == TEXT("getvar"))
519         Объявляет — FString VarName;
520         Вызывает RequestObj->TryGetStringField(TEXT("n"), VarName)
521         Вызывает Response.Append(TEXT("\"getvar\","))
522         Вызывает HandleGetVar(VarName, Response)
524       Иначе
524         Если (Op == TEXT("hello"))
526           Вызывает Response.Append(TEXT("\"error\",\"msg\":\"already connected\""))
528         Иначе
530           Вызывает Response.Append(TEXT("\"error\",\"msg\":\"unknown op: "))
531           Вызывает AppendJsonEscaped(Response, Op)
532           Вызывает Response.AppendChar(TEXT('"'))
535   Вызывает Response.AppendChar(TEXT('}'))
537   Если (!SendLine(Transport, Response))
539     Выходит из ближайшего цикла или switch — break;
543 Вызывает LogCapture.Unsubscribe()
```

<a id="sym-1347647"></a>

## FRemoteConsoleServer::HandleExec

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 547 · function

```
void FRemoteConsoleServer::HandleExec(const FString & Command,FStringBuilderBase & Response)
```

AST · строки 547–598

```
549 Если (GEngine == nullptr)
551   Вызывает Response.Append(TEXT("\"ok\":false,\"error\":\"engine not initialized\""))
552   Завершает вызов без значения
556 Операция — struct FExecControl { FEvent* DoneEvent; FString Cmd; std::atomic<bool> bAbandoned; FExecControl(const FString& InCmd) : DoneEvent(FPlatformProcess::GetSynchEventFromPool(true)) , Cmd(InCmd) , bAbandoned(false) {} ~FExecControl() { FPlatformProcess::ReturnSynchEventToPool(DoneEvent); } }
574 Объявляет — TSharedRef<FExecControl> Control = MakeShared<FExecControl>(Command);
576 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([Control] { if (Control->bAbandoned) { return; } if (GEngine) { GEngine->Exec( GEngine->GetWorldContexts().Num() > 0 ? GEngine->GetWorldContexts()[0].World() : nullptr, *Control->Cmd, *GLog); } Control->DoneEvent->Trigger(); }, TStatId(), nullptr, ENamedThreads::GameThread)
591 Если (!Control->DoneEvent->Wait(GExecTimeoutMs))
593   Записывает в Control->bAbandoned значение true
594   Вызывает Response.Append(TEXT("\"ok\":false,\"error\":\"command timed out (game thread busy)\""))
595   Завершает вызов без значения
597 Вызывает Response.Append(TEXT("\"ok\":true"))
```

<a id="sym-1347648"></a>

## FRemoteConsoleServer::HandleExec::FExecControl::FExecControl

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 562 · function

```
FRemoteConsoleServer::HandleExec::FExecControl::FExecControl(const FString & InCmd)
```

AST · строки 562–566

```
563 Инициализирует — : DoneEvent(FPlatformProcess::GetSynchEventFromPool(true)) , Cmd(InCmd) , bAbandoned(false)
566 Пустое тело функции.
```

<a id="sym-1347649"></a>

## FRemoteConsoleServer::HandleExec::FExecControl::~FExecControl

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 568 · function

```
FRemoteConsoleServer::HandleExec::FExecControl::~FExecControl()
```

Передаёт управление FPlatformProcess::ReturnSynchEventToPool с аргументами DoneEvent. Сам вызов записан как отдельная инструкция.

AST · строки 568–571

```
570 Вызывает FPlatformProcess::ReturnSynchEventToPool(DoneEvent)
```

<a id="sym-1347650"></a>

## FRemoteConsoleServer::HandleExec::__anon4e5d562e0102

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 577 · function

```
FRemoteConsoleServer::HandleExec::__anon4e5d562e0102
```

Лямбда AST · строки 577–589

```
576 Захват лямбды — [Control]
578 Если (Control->bAbandoned)
580   Завершает вызов без значения
582 Если (GEngine)
584   Вызывает GEngine->Exec( GEngine->GetWorldContexts().Num() > 0 ? GEngine->GetWorldContexts()[0].World() : nullptr, *Control->Cmd, *GLog)
588 Вызывает Control->DoneEvent->Trigger()
```

<a id="sym-1347651"></a>

## FRemoteConsoleServer::HandleComplete

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 601 · function

```
void FRemoteConsoleServer::HandleComplete(const FString & Prefix,int32 Offset,int32 Limit,FCompletionCache & Cache,FStringBuilderBase & Response)
```

AST · строки 601–854

```
604 Объявляет — TArray<FString>* NamesToUse = nullptr;
605 Объявляет — TArray<FString> TrieResults;
606 Объявляет — int32 TotalMatches = 0;
608 Объявляет — int32 CollectEnd = SafeEnd(Offset, Limit);
612 Операция — struct FTrieWalkControl { FEvent* DoneEvent; TArray<FString> Names; int32 Total = 0; bool bSuccess = false; FTrieWalkControl() : DoneEvent(FPlatformProcess::GetSynchEventFromPool(true)) {} ~FTrieWalkControl() { FPlatformProcess::ReturnSynchEventToPool(DoneEvent); } }
629 Объявляет — TSharedRef<FTrieWalkControl> TrieWalk = MakeShared<FTrieWalkControl>();
631 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [LowerPrefix = Prefix.ToLower(), Offset, CollectEnd, TrieWalk] { // Find UConsole on the game thread where it's safe to access. UConsole* Console = nullptr; if (GEngine) { for (const FWorldContext& Context : GEngine->GetWorldContexts()) { if (Context.GameViewport && Context.GameViewport->ViewportConsole) { Console = Context.GameViewport->ViewportConsole; break; } } } if (!Console) { TrieWalk->DoneEvent->Trigger(); return; } if (!Console->bAutoCompleteLocked && Console->AutoCompleteTree.ChildNodes.Num() == 0) { Console->BuildRuntimeAutoCompleteList(true); } if (Console->bAutoCompleteLocked || Console->AutoCompleteTree.ChildNodes.Num() == 0) { TrieWalk->DoneEvent->Trigger(); return; } FAutoCompleteNode* Node = &Console->AutoCompleteTree; bool bFound = true; for (int32 i = 0; i < LowerPrefix.Len(); ++i) { int32 Char = static_cast<int32>(LowerPrefix[i]); FAutoCompleteNode* Child = nullptr; for (FAutoCompleteNode* C : Node->ChildNodes) { if (C->IndexChar == Char) { Child = C; break; } } if (!Child) { bFound = false; break; } Node = Child; } if (bFound) { TrieWalk->Total = Node->AutoCompleteListIndices.Num(); int32 Start = FMath::Min(Offset, TrieWalk->Total); int32 End = FMath::Min(CollectEnd, TrieWalk->Total); for (int32 i = Start; i < End; ++i) { int32 Idx = Node->AutoCompleteListIndices[i]; if (Console->AutoCompleteList.IsValidIndex(Idx)) { TrieWalk->Names.Add(Console->AutoCompleteList[Idx].Command); } } TrieWalk->bSuccess = true; } TrieWalk->DoneEvent->Trigger(); }, TStatId(), nullptr, ENamedThreads::GameThread)
708 Вызывает TrieWalk->DoneEvent->Wait(GTrieWalkTimeoutMs)
710 Если (TrieWalk->bSuccess)
712   Записывает в TrieResults значение MoveTemp(TrieWalk->Names)
713   Записывает в TotalMatches значение TrieWalk->Total
714   Записывает в NamesToUse значение &TrieResults
718 Если (!NamesToUse)
721   Если (!Cache.IsValid(Prefix))
723     Вызывает Cache.SortedNames.Reset()
724     Записывает в Cache.Prefix значение Prefix
725     Записывает в Cache.Timestamp значение FPlatformTime::Seconds()
727     Вызывает IConsoleManager::Get().ForEachConsoleObjectThatStartsWith( FConsoleObjectVisitor::CreateLambda([&Cache](const TCHAR* Name, IConsoleObject* Obj) { Cache.SortedNames.Add(FString(Name)); }), *Prefix )
734     Вызывает Cache.SortedNames.Sort()
738   Объявляет — const TArray<FString>* FullList;
739   Если (!Prefix.Equals(Cache.Prefix, ESearchCase::IgnoreCase))
741     Перебор — for (const FString& Name : Cache.SortedNames)
743       Если (Name.StartsWith(Prefix, ESearchCase::IgnoreCase))
745         Вызывает TrieResults.Add(Name)
748     Записывает в FullList значение &TrieResults
750   Иначе
752     Записывает в FullList значение &Cache.SortedNames
755   Записывает в TotalMatches значение FullList->Num()
757   Объявляет — int32 PageStart = FMath::Min(Offset, TotalMatches);
758   Объявляет — int32 PageEnd = FMath::Min(SafeEnd(Offset, Limit), TotalMatches);
759   Если (FullList != &TrieResults)
761     Цикл — for (int32 i = PageStart; i < PageEnd; ++i)
763       Вызывает TrieResults.Add((*FullList)[i])
766   Иначе
766     Если (PageStart > 0 || PageEnd < TrieResults.Num())
769       Если (PageEnd < TrieResults.Num())
771         Вызывает TrieResults.SetNum(PageEnd)
773       Вызывает TrieResults.RemoveAt(0, PageStart)
775   Записывает в NamesToUse значение &TrieResults
784 Операция — struct FCompleteSharedState { TArray<FString> Names; TArray<FString> JsonEntries; FEvent* DoneEvent; FCompleteSharedState() : DoneEvent(FPlatformProcess::GetSynchEventFromPool(true)) {} ~FCompleteSharedState() { FPlatformProcess::ReturnSynchEventToPool(DoneEvent); } }
793 Объявляет — int32 Sent = 0;
795 Если (NamesToUse && NamesToUse->Num() > 0)
797   Объявляет — TSharedRef<FCompleteSharedState> State = MakeShared<FCompleteSharedState>();
798   Записывает в State->Names значение *NamesToUse
800   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [State] { State->JsonEntries.Reserve(State->Names.Num()); for (const FString& Name : State->Names) { TStringBuilder<512> Entry; IConsoleVariable* CVar = nullptr; if (!Name.Contains(TEXT(" "))) { IConsoleObject* Obj = IConsoleManager::Get().FindConsoleObject(*Name); CVar = Obj ? Obj->AsVariable() : nullptr; } if (CVar) { Entry.AppendChar(TEXT('{')); AppendCVarJson(Entry, Name, CVar); Entry.AppendChar(TEXT('}')); } else { Entry.Append(TEXT("{\"name\":")); AppendJsonString(Entry, Name); Entry.AppendChar(TEXT('}')); } State->JsonEntries.Add(FString(Entry.ToView())); } State->DoneEvent->Trigger(); }, TStatId(), nullptr, ENamedThreads::GameThread)
830   Если (State->DoneEvent->Wait(GExecTimeoutMs))
832     Записывает в Sent значение State->JsonEntries.Num()
833     Вызывает Response.Append(TEXT("\"results\":["))
834     Цикл — for (int32 i = 0; i < Sent; ++i)
836       Если (i > 0)
838         Вызывает Response.AppendChar(TEXT(','))
840       Вызывает Response.Append(State->JsonEntries[i])
843   Иначе
845     Вызывает Response.Append(TEXT("\"results\":["))
848 Иначе
850   Вызывает Response.Append(TEXT("\"results\":["))
853 Вызывает Response.Appendf(TEXT("],\"offset\":%d,\"count\":%d,\"total\":%d"), Offset, Sent, TotalMatches)
```

<a id="sym-1347652"></a>

## FRemoteConsoleServer::HandleComplete::FTrieWalkControl::FTrieWalkControl

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 619 · function

```
FRemoteConsoleServer::HandleComplete::FTrieWalkControl::FTrieWalkControl()
```

AST · строки 619–621

```
620 Инициализирует — : DoneEvent(FPlatformProcess::GetSynchEventFromPool(true))
621 Пустое тело функции.
```

<a id="sym-1347653"></a>

## FRemoteConsoleServer::HandleComplete::FTrieWalkControl::~FTrieWalkControl

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 623 · function

```
FRemoteConsoleServer::HandleComplete::FTrieWalkControl::~FTrieWalkControl()
```

Передаёт управление FPlatformProcess::ReturnSynchEventToPool с аргументами DoneEvent. Сам вызов записан как отдельная инструкция.

AST · строки 623–626

```
625 Вызывает FPlatformProcess::ReturnSynchEventToPool(DoneEvent)
```

<a id="sym-1347654"></a>

## FRemoteConsoleServer::HandleComplete::__anon4e5d562e0202

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 633 · function

```
FRemoteConsoleServer::HandleComplete::__anon4e5d562e0202
```

Лямбда AST · строки 633–706

```
632 Захват лямбды — [LowerPrefix = Prefix.ToLower(), Offset, CollectEnd, TrieWalk]
635 Объявляет — UConsole* Console = nullptr;
636 Если (GEngine)
638   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
640     Если (Context.GameViewport && Context.GameViewport->ViewportConsole)
642       Записывает в Console значение Context.GameViewport->ViewportConsole
643       Выходит из ближайшего цикла или switch — break;
648 Если (!Console)
650   Вызывает TrieWalk->DoneEvent->Trigger()
651   Завершает вызов без значения
654 Если (!Console->bAutoCompleteLocked && Console->AutoCompleteTree.ChildNodes.Num() == 0)
657   Вызывает Console->BuildRuntimeAutoCompleteList(true)
660 Если (Console->bAutoCompleteLocked || Console->AutoCompleteTree.ChildNodes.Num() == 0)
663   Вызывает TrieWalk->DoneEvent->Trigger()
664   Завершает вызов без значения
667 Объявляет — FAutoCompleteNode* Node = &Console->AutoCompleteTree;
668 Объявляет — bool bFound = true;
669 Цикл — for (int32 i = 0; i < LowerPrefix.Len(); ++i)
671   Объявляет — int32 Char = static_cast<int32>(LowerPrefix[i]);
672   Объявляет — FAutoCompleteNode* Child = nullptr;
673   Перебор — for (FAutoCompleteNode* C : Node->ChildNodes)
675     Если (C->IndexChar == Char)
677       Записывает в Child значение C
678       Выходит из ближайшего цикла или switch — break;
681   Если (!Child)
683     Записывает в bFound значение false
684     Выходит из ближайшего цикла или switch — break;
686   Записывает в Node значение Child
689 Если (bFound)
691   Записывает в TrieWalk->Total значение Node->AutoCompleteListIndices.Num()
692   Объявляет — int32 Start = FMath::Min(Offset, TrieWalk->Total);
693   Объявляет — int32 End = FMath::Min(CollectEnd, TrieWalk->Total);
694   Цикл — for (int32 i = Start; i < End; ++i)
696     Объявляет — int32 Idx = Node->AutoCompleteListIndices[i];
697     Если (Console->AutoCompleteList.IsValidIndex(Idx))
699       Вызывает TrieWalk->Names.Add(Console->AutoCompleteList[Idx].Command)
702   Записывает в TrieWalk->bSuccess значение true
705 Вызывает TrieWalk->DoneEvent->Trigger()
```

<a id="sym-1347655"></a>

## FRemoteConsoleServer::HandleComplete::__anon4e5d562e0302

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 729 · function

```
FRemoteConsoleServer::HandleComplete::__anon4e5d562e0302(const TCHAR* Name, IConsoleObject* Obj)
```

Лямбда AST · строки 729–731

```
728 Захват лямбды — [&Cache]
730 Вызывает Cache.SortedNames.Add(FString(Name))
```

<a id="sym-1347656"></a>

## FRemoteConsoleServer::HandleComplete::FCompleteSharedState::FCompleteSharedState

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 789 · function

```
FRemoteConsoleServer::HandleComplete::FCompleteSharedState::FCompleteSharedState()
```

AST · строки 789–789

```
789 Инициализирует — : DoneEvent(FPlatformProcess::GetSynchEventFromPool(true))
789 Пустое тело функции.
```

<a id="sym-1347657"></a>

## FRemoteConsoleServer::HandleComplete::FCompleteSharedState::~FCompleteSharedState

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 790 · function

```
FRemoteConsoleServer::HandleComplete::FCompleteSharedState::~FCompleteSharedState()
```

Передаёт управление FPlatformProcess::ReturnSynchEventToPool с аргументами DoneEvent. Сам вызов записан как отдельная инструкция.

AST · строки 790–790

```
790 Вызывает FPlatformProcess::ReturnSynchEventToPool(DoneEvent)
```

<a id="sym-1347658"></a>

## FRemoteConsoleServer::HandleComplete::__anon4e5d562e0402

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 802 · function

```
FRemoteConsoleServer::HandleComplete::__anon4e5d562e0402
```

Лямбда AST · строки 802–828

```
801 Захват лямбды — [State]
803 Вызывает State->JsonEntries.Reserve(State->Names.Num())
804 Перебор — for (const FString& Name : State->Names)
806   Объявляет — TStringBuilder<512> Entry;
807   Объявляет — IConsoleVariable* CVar = nullptr;
808   Если (!Name.Contains(TEXT(" ")))
810     Объявляет — IConsoleObject* Obj = IConsoleManager::Get().FindConsoleObject(*Name);
811     Записывает в CVar значение Obj ? Obj->AsVariable() : nullptr
813   Если (CVar)
815     Вызывает Entry.AppendChar(TEXT('{'))
816     Вызывает AppendCVarJson(Entry, Name, CVar)
817     Вызывает Entry.AppendChar(TEXT('}'))
819   Иначе
821     Вызывает Entry.Append(TEXT("{\"name\":"))
822     Вызывает AppendJsonString(Entry, Name)
823     Вызывает Entry.AppendChar(TEXT('}'))
825   Вызывает State->JsonEntries.Add(FString(Entry.ToView()))
827 Вызывает State->DoneEvent->Trigger()
```

<a id="sym-1347659"></a>

## FRemoteConsoleServer::HandleGetVar

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 857 · function

```
void FRemoteConsoleServer::HandleGetVar(const FString & VarName,FStringBuilderBase & Response)
```

AST · строки 857–899

```
861 Операция — struct FGetVarSharedState { FString VarName; FString ResultJson; FEvent* DoneEvent; FGetVarSharedState(const FString& InName) : VarName(InName), DoneEvent(FPlatformProcess::GetSynchEventFromPool(true)) {} ~FGetVarSharedState() { FPlatformProcess::ReturnSynchEventToPool(DoneEvent); } }
870 Объявляет — TSharedRef<FGetVarSharedState> State = MakeShared<FGetVarSharedState>(VarName);
872 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [State] { TStringBuilder<512> Builder; IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*State->VarName); if (CVar) { AppendCVarJson(Builder, State->VarName, CVar); } else { Builder.Append(TEXT("\"error\":\"CVar '")); AppendJsonEscaped(Builder, State->VarName); Builder.Append(TEXT("' not found\"")); } State->ResultJson = FString(Builder.ToView()); State->DoneEvent->Trigger(); }, TStatId(), nullptr, ENamedThreads::GameThread)
891 Если (State->DoneEvent->Wait(GExecTimeoutMs))
893   Вызывает Response.Append(State->ResultJson)
895 Иначе
897   Вызывает Response.Append(TEXT("\"error\":\"game thread timeout\""))
```

<a id="sym-1347660"></a>

## FRemoteConsoleServer::HandleGetVar::FGetVarSharedState::FGetVarSharedState

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 866 · function

```
FRemoteConsoleServer::HandleGetVar::FGetVarSharedState::FGetVarSharedState(const FString & InName)
```

AST · строки 866–866

```
866 Инициализирует — : VarName(InName), DoneEvent(FPlatformProcess::GetSynchEventFromPool(true))
866 Пустое тело функции.
```

<a id="sym-1347661"></a>

## FRemoteConsoleServer::HandleGetVar::FGetVarSharedState::~FGetVarSharedState

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 867 · function

```
FRemoteConsoleServer::HandleGetVar::FGetVarSharedState::~FGetVarSharedState()
```

Передаёт управление FPlatformProcess::ReturnSynchEventToPool с аргументами DoneEvent. Сам вызов записан как отдельная инструкция.

AST · строки 867–867

```
867 Вызывает FPlatformProcess::ReturnSynchEventToPool(DoneEvent)
```

<a id="sym-1347662"></a>

## FRemoteConsoleServer::HandleGetVar::__anon4e5d562e0502

Source/Runtime/Engine/Private/RemoteConsoleServer.cpp, строка 874 · function

```
FRemoteConsoleServer::HandleGetVar::__anon4e5d562e0502
```

Лямбда AST · строки 874–889

```
873 Захват лямбды — [State]
875 Объявляет — TStringBuilder<512> Builder;
876 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*State->VarName);
877 Если (CVar)
879   Вызывает AppendCVarJson(Builder, State->VarName, CVar)
881 Иначе
883   Вызывает Builder.Append(TEXT("\"error\":\"CVar '"))
884   Вызывает AppendJsonEscaped(Builder, State->VarName)
885   Вызывает Builder.Append(TEXT("' not found\""))
887 Записывает в State->ResultJson значение FString(Builder.ToView())
888 Вызывает State->DoneEvent->Trigger()
```

<a id="sym-1347663"></a>

## EDefaultBackBufferPixelFormat::Convert2PixelFormat

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 38 · function

```
EPixelFormat EDefaultBackBufferPixelFormat::Convert2PixelFormat(EDefaultBackBufferPixelFormat::Type InDefaultBackBufferPixelFormat)
```

AST · строки 38–43

```
40 Объявляет — const int32 ValidIndex = FMath::Clamp((int32)InDefaultBackBufferPixelFormat, 0, (int32)DBBPF_MAX - 1);
41 Объявляет — static EPixelFormat SPixelFormat[] = { PF_B8G8R8A8, PF_B8G8R8A8, PF_FloatRGBA, PF_FloatRGBA, PF_A2B10G10R10 };
42 Возвращает SPixelFormat[ValidIndex]
```

<a id="sym-1347664"></a>

## EDefaultBackBufferPixelFormat::NumberOfBitForAlpha

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 45 · function

```
int32 EDefaultBackBufferPixelFormat::NumberOfBitForAlpha(EDefaultBackBufferPixelFormat::Type InDefaultBackBufferPixelFormat)
```

AST · строки 45–59

```
47 Выбор ветви — switch (InDefaultBackBufferPixelFormat)
49   Ветка DBBPF_A16B16G16R16_DEPRECATED
50   Ветка DBBPF_B8G8R8A8
51   Ветка DBBPF_FloatRGB_DEPRECATED
52   Ветка DBBPF_FloatRGBA
53     Возвращает 8
54   Ветка DBBPF_A2B10G10R10
55     Возвращает 2
56   Ветка default
57     Возвращает 0
```

<a id="sym-1347665"></a>

## EDefaultBackBufferPixelFormat::FromInt

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 61 · function

```
EDefaultBackBufferPixelFormat::Type EDefaultBackBufferPixelFormat::FromInt(int32 InDefaultBackBufferPixelFormat)
```

AST · строки 61–66

```
63 Объявляет — const int32 ValidIndex = FMath::Clamp(InDefaultBackBufferPixelFormat, 0, (int32)DBBPF_MAX - 1);
64 Объявляет — static EDefaultBackBufferPixelFormat::Type SPixelFormat[] = { DBBPF_B8G8R8A8, DBBPF_B8G8R8A8, DBBPF_FloatRGBA, DBBPF_FloatRGBA, DBBPF_A2B10G10R10 };
65 Возвращает SPixelFormat[ValidIndex]
```

<a id="sym-1347666"></a>

## URendererSettings::URendererSettings

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 69 · function

```
URendererSettings::URendererSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 69–103

```
70 Инициализирует — : Super(ObjectInitializer)
72 Записывает в SectionName значение TEXT("Rendering")
73 Записывает в TranslucentSortAxis значение FVector(0.0f, -1.0f, 0.0f)
74 Записывает в bSupportStationarySkylight значение true
75 Записывает в bSupportPointLightWholeSceneShadows значение true
76 Записывает в MorphTargetMaxBlendWeight значение 5.f
77 Записывает в bSupportSkyAtmosphere значение true
78 Записывает в SkinningShaderSupport значение ESkinningShaderSupportMode::InlineShadersOnly
79 Записывает в GPUSimulationTextureSizeX значение 1024
80 Записывает в GPUSimulationTextureSizeY значение 1024
81 Записывает в bEnableRayTracing значение 0
82 Записывает в bUseHardwareRayTracingForLumen значение 0
83 Записывает в bEnableMegaLights значение 0
84 Записывает в bEnableRayTracingShadows значение 0
85 Записывает в bEnablePathTracing значение 0
86 Записывает в bEnableRayTracingTextureLOD значение 0
87 Записывает в DefaultBoneInfluenceLimit значение 0
88 Записывает в MaxSkinBones значение FGPUBaseSkinVertexFactory::GHardwareMaxGPUSkinBones
89 Записывает в WorkingColorSpaceChoice значение EWorkingColorSpace::sRGB
90 Записывает в RedChromaticityCoordinate значение FVector2D::ZeroVector
91 Записывает в GreenChromaticityCoordinate значение FVector2D::ZeroVector
92 Записывает в BlueChromaticityCoordinate значение FVector2D::ZeroVector
93 Записывает в WhiteChromaticityCoordinate значение FVector2D::ZeroVector
94 Записывает в bUseLegacyLuminanceFactors значение false
95 Записывает в bEnableVirtualTextureOpacityMask значение false
97 Ветка препроцессора — #if WITH_EDITOR
98   Если (IsTemplate())
100     Вызывает PreInitPropertiesFixup()
```

<a id="sym-1347667"></a>

## URendererSettings::PostInitProperties

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 105 · function

```
void URendererSettings::PostInitProperties()
```

AST · строки 105–122

```
107 Вызывает Super::PostInitProperties()
109 Вызывает SanitizeReflectionCaptureResolution()
111 Вызывает UpdateWorkingColorSpaceAndChromaticities()
114 Ветка препроцессора — #if WITH_EDITOR
115   Вызывает CheckForMissingShaderModels()
117   Если (IsTemplate())
119     Вызывает ImportConsoleVariableValues()
```

<a id="sym-1347668"></a>

## URendererSettings::PreEditChange

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 125 · function

```
void URendererSettings::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 125–130

```
127 Вызывает Super::PreEditChange(PropertyAboutToChange)
129 Записывает в PreEditReflectionCaptureResolution значение ReflectionCaptureResolution
```

<a id="sym-1347669"></a>

## UpdateDependentPropertyInConfigFile

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 132 · function

```
void UpdateDependentPropertyInConfigFile(URendererSettings * RendererSettings,FName PropertyName)
```

AST · строки 132–164

```
138 Вызывает check(RendererSettings->GetClass()->HasAnyClassFlags(CLASS_DefaultConfig))
140 Объявляет — FString RelativePath = RendererSettings->GetDefaultConfigFilename();
141 Объявляет — FString FullPath = FPaths::ConvertRelativePathToFull(RelativePath);
143 Объявляет — const bool bIsWriteable = !FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*FullPath);
145 Если (!bIsWriteable)
147   Вызывает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*FullPath, false)
150 Цикл — for (TFieldIterator<FProperty> PropIt(RendererSettings->GetClass()); PropIt; ++PropIt)
152   Объявляет — FProperty* Property = *PropIt;
153   Если (Property->GetFName() == PropertyName)
155     Вызывает RendererSettings->UpdateSinglePropertyInConfigFile(Property, RendererSettings->GetDefaultConfigFilename())
160 Если (!bIsWriteable)
162   Вызывает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*FullPath, true)
```

<a id="sym-1347670"></a>

## URendererSettings::PreInitPropertiesFixup

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 166 · function

```
void URendererSettings::PreInitPropertiesFixup()
```

AST · строки 166–180

```
168 Объявляет — int32 PropagateAlphaIntValue = 0;
169 Если (GConfig->GetInt(TEXT("/Script/Engine.RendererSettings"), TEXT("r.PostProcessing.PropagateAlpha"), PropagateAlphaIntValue, GEngineIni))
171   Объявляет — constexpr int32 LegacyAllowThroughTonemapper = 2;
172   Если (PropagateAlphaIntValue == LegacyAllowThroughTonemapper)
174     Вызывает UE_LOGF(LogEngine, Warning, "r.PostProcessing.PropagateAlpha config value under /Script/Engine.RendererSettings was automatically converted from 2 to True, please version the change.")
176     Записывает в bEnableAlphaChannelInPostProcessing значение true
177     Вызывает UpdateDependentPropertyInConfigFile(this, GET_MEMBER_NAME_CHECKED(URendererSettings, bEnableAlphaChannelInPostProcessing))
```

<a id="sym-1347671"></a>

## URendererSettings::FixAntiAliasingOnShadingPathChange

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 182 · function

```
void URendererSettings::FixAntiAliasingOnShadingPathChange(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 182–240

```
184 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(URendererSettings, MobileShadingPath))
186   Если (MobileShadingPath == EMobileShadingPath::Forward)
190   Иначе
192     Если (MobileAntiAliasing == EMobileAntiAliasingMethod::MSAA)
194       Записывает в MobileAntiAliasing значение EMobileAntiAliasingMethod::None
195       Вызывает UE_LOGF(LogTemp, Warning, "Disabling Mobile AA because MSAA is not compatible with Mobile Deferred Shading")
198   Вызывает UpdateDependentPropertyInConfigFile(this, GET_MEMBER_NAME_CHECKED(URendererSettings, MobileAntiAliasing))
199   Вызывает ExportValuesToConsoleVariables(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(URendererSettings, MobileAntiAliasing)))
202 Иначе
202   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(URendererSettings, bForwardShading))
204     Если (bForwardShading)
206       Записывает в DefaultFeatureAntiAliasing значение EAntiAliasingMethod::AAM_MSAA
208     Иначе
210       Записывает в DefaultFeatureAntiAliasing значение EAntiAliasingMethod::AAM_None
211       Вызывает UE_LOGF(LogTemp, Warning, "Disabling AA because MSAA is not compatible with Deferred Shading")
213     Вызывает UpdateDependentPropertyInConfigFile(this, GET_MEMBER_NAME_CHECKED(URendererSettings, DefaultFeatureAntiAliasing))
214     Вызывает ExportValuesToConsoleVariables(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(URendererSettings, DefaultFeatureAntiAliasing)))
218 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(URendererSettings, MobileAntiAliasing))
220   Если (MobileAntiAliasing == EMobileAntiAliasingMethod::MSAA && MobileShadingPath == EMobileShadingPath::Deferred)
222     Записывает в MobileAntiAliasing значение EMobileAntiAliasingMethod::None
223     Вызывает UpdateDependentPropertyInConfigFile(this, GET_MEMBER_NAME_CHECKED(URendererSettings, MobileAntiAliasing))
224     Вызывает ExportValuesToConsoleVariables(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(URendererSettings, MobileAntiAliasing)))
226     Вызывает UE_LOGF(LogTemp, Error, "MSAA can't be used with Mobile Deferred Rendering. Resetting Mobile AA to None.")
229 Иначе
229   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(URendererSettings, DefaultFeatureAntiAliasing))
231     Если (DefaultFeatureAntiAliasing == EAntiAliasingMethod::AAM_MSAA && !bForwardShading)
233       Записывает в DefaultFeatureAntiAliasing значение EAntiAliasingMethod::AAM_None
234       Вызывает UpdateDependentPropertyInConfigFile(this, GET_MEMBER_NAME_CHECKED(URendererSettings, DefaultFeatureAntiAliasing))
235       Вызывает ExportValuesToConsoleVariables(GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(URendererSettings, DefaultFeatureAntiAliasing)))
237       Вызывает UE_LOGF(LogTemp, Error, "MSAA can't be used with Deferred Rendering. Resetting AA to None.")
```

<a id="sym-1347672"></a>

## URendererSettings::PostEditChangeProperty

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 242 · function

```
void URendererSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 242–462

```
244 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
246 Вызывает SanitizeReflectionCaptureResolution()
248 Если (PropertyChangedEvent.Property)
251   Если ( PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, GPUSimulationTextureSizeX) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, GPUSimulationTextureSizeY) )
254     Объявляет — static const int32 MinGPUSimTextureSize = 32;
255     Объявляет — static const int32 MaxGPUSimTextureSize = 8192;
256     Записывает в GPUSimulationTextureSizeX значение FMath::RoundUpToPowerOfTwo( FMath::Clamp(GPUSimulationTextureSizeX, MinGPUSimTextureSize, MaxGPUSimTextureSize) )
257     Записывает в GPUSimulationTextureSizeY значение FMath::RoundUpToPowerOfTwo( FMath::Clamp(GPUSimulationTextureSizeY, MinGPUSimTextureSize, MaxGPUSimTextureSize) )
260   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, bEnableRayTracing) && bEnableRayTracing && SkinningShaderSupport==ESkinningShaderSupportMode::InlineShadersOnly)
264     Объявляет — FString FullPath = FPaths::ConvertRelativePathToFull(GetDefaultConfigFilename());
265     Вызывает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*FullPath, false)
267     Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("Skin Cache Disabled", "Ray Tracing requires enabling skin cache. Do you want to automatically enable skin cache now?")) == EAppReturnType::Yes)
269       Записывает в SkinningShaderSupport значение ESkinningShaderSupportMode::InlineAndSkinCacheShaders
270       Вызывает UpdateDependentPropertyInConfigFile(this, GET_MEMBER_NAME_CHECKED(URendererSettings, SkinningShaderSupport))
272     Иначе
274       Записывает в bEnableRayTracing значение 0
275       Вызывает UpdateDependentPropertyInConfigFile(this, GET_MEMBER_NAME_CHECKED(URendererSettings, bEnableRayTracing))
279   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, SkinningShaderSupport) && bEnableRayTracing && SkinningShaderSupport == ESkinningShaderSupportMode::InlineShadersOnly)
283     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("Ray Tracing Requires Skin Cache", "Ray Tracing is enabled and requires the use of skin cache shaders. The Skin Cache Shader Support has been reenabled."))
285     Записывает в SkinningShaderSupport значение ESkinningShaderSupportMode::InlineAndSkinCacheShaders
287     Вызывает UpdateDependentPropertyInConfigFile(this, GET_MEMBER_NAME_CHECKED(URendererSettings, SkinningShaderSupport))
290   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, DynamicGlobalIllumination) && DynamicGlobalIllumination == EDynamicGlobalIlluminationMethod::Lumen)
293     Если (Reflections != EReflectionMethod::Lumen)
295       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("Lumen Reflections automatically enabled", "Lumen Reflections are designed to work with Lumen Global Illumination, and have been automatically enabled."))
297       Записывает в Reflections значение EReflectionMethod::Lumen
299       Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ReflectionMethod"));
300       Вызывает CVar->Set((int32)Reflections, ECVF_SetByProjectSetting)
302       Вызывает UpdateDependentPropertyInConfigFile(this, GET_MEMBER_NAME_CHECKED(URendererSettings, Reflections))
305     Если (!bGenerateMeshDistanceFields)
307       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("'Generate Mesh Distance Fields' automatically enabled", "Lumen Global Illumination requires 'Generate Mesh Distance Fields'.  This has been enabled automatically, and requires an editor restart."))
309       Записывает в bGenerateMeshDistanceFields значение true
311       Вызывает UpdateDependentPropertyInConfigFile(this, GET_MEMBER_NAME_CHECKED(URendererSettings, bGenerateMeshDistanceFields))
315   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, SubstrateDebugAdvancedVisualizationShaders) && SubstrateDebugAdvancedVisualizationShaders)
318     Если (FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("Substrate advanced visualization shaders", "This will make the rendering slower and allocate more memory.\nPlease do not check-in.\nInstead you could add `r.Substrate.Debug.AdvancedVisualizationShaders=1` to your ConsoleVariables.ini.\nAre you sure you want to enable that feature now?")) == EAppReturnType::No)
320       Записывает в SubstrateDebugAdvancedVisualizationShaders значение false
321       Вызывает UpdateDependentPropertyInConfigFile(this, GET_MEMBER_NAME_CHECKED(URendererSettings, SubstrateDebugAdvancedVisualizationShaders))
325   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, VirtualTextureTileSize))
327     Записывает в VirtualTextureTileSize значение FMath::RoundUpToPowerOfTwo(VirtualTextureTileSize)
330   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, VirtualTextureTileBorderSize))
332     Записывает в VirtualTextureTileBorderSize значение FMath::RoundUpToPowerOfTwo(VirtualTextureTileBorderSize)
335   Если ((PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, bSupportSkyAtmosphere)))
337     Если (!bSupportSkyAtmosphere)
339       Записывает в bSupportSkyAtmosphereAffectsHeightFog значение 0
343   Если ((PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, MobileShadingPath)))
345     Если (MobileShadingPath.GetValue() == 1)
347       Записывает в bMobilePostProcessing значение 1
348       Вызывает UpdateDependentPropertyInConfigFile(this, GET_MEMBER_NAME_CHECKED(URendererSettings, bMobilePostProcessing))
352   Если ((PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, bEnableSubstrate)))
354     Если (bEnableSubstrate)
356       Объявляет — const EAppReturnType::Type Choice = FMessageDialog::Open(EAppMsgType::OkCancel, LOCTEXT("EnableSubstrateWarning", "Warning: Be aware that any materials saved when Substrate is enabled won't be rendered correctly if Substrate is disabled later on."));
357       Если (Choice == EAppReturnType::Cancel)
359         Записывает в bEnableSubstrate значение false
362     Иначе
364       Объявляет — const EAppReturnType::Type Choice = FMessageDialog::Open(EAppMsgType::OkCancel, LOCTEXT("DisableSubstrateWarning", "Warning: Disabling Substrate will cause all materials authored with Substrate nodes to appear incorrect, as they are not backward compatible with the legacy root node and GBuffer format."));
365       Если (Choice == EAppReturnType::Cancel)
367         Записывает в bEnableSubstrate значение true
372   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(URendererSettings, bEnableAlphaChannelInPostProcessing))
375     Обновляет bDeferredSupportPrimitiveAlphaHoldout операцией &= с bEnableAlphaChannelInPostProcessing
378   Вызывает ExportValuesToConsoleVariables(PropertyChangedEvent.Property)
380   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, ReflectionCaptureResolution) && PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
383     Если (GEditor != nullptr)
385       Если (GWorld != nullptr && GWorld->GetFeatureLevel() == ERHIFeatureLevel::ES3_1)
391         Вызывает GEditor->TogglePreviewPlatform()
393         Вызывает GEditor->TogglePreviewPlatform()
395       Иначе
397         Вызывает GEditor->BuildReflectionCaptures()
402   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, WorkingColorSpaceChoice))
404     Вызывает UpdateWorkingColorSpaceAndChromaticities()
406     Вызывает UpdateDependentPropertyInConfigFile(this, GET_MEMBER_NAME_CHECKED(URendererSettings, RedChromaticityCoordinate))
407     Вызывает UpdateDependentPropertyInConfigFile(this, GET_MEMBER_NAME_CHECKED(URendererSettings, GreenChromaticityCoordinate))
408     Вызывает UpdateDependentPropertyInConfigFile(this, GET_MEMBER_NAME_CHECKED(URendererSettings, BlueChromaticityCoordinate))
409     Вызывает UpdateDependentPropertyInConfigFile(this, GET_MEMBER_NAME_CHECKED(URendererSettings, WhiteChromaticityCoordinate))
412   Если ((PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, RedChromaticityCoordinate)) || (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, GreenChromaticityCoordinate)) || (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, BlueChromaticityCoordinate)) || (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, WhiteChromaticityCoordinate)))
417     Вызывает UpdateWorkingColorSpaceAndChromaticities()
420   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(URendererSettings, ShadowMapMethod))
422     Вызывает CheckForMissingShaderModels()
425   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(URendererSettings, bSupportHardwareVariableRateShading))
427     Если (!bSupportHardwareVariableRateShading)
429       Записывает в FoveationLevel значение EFixedFoveationLevels::Disabled
430       Вызывает UpdateDependentPropertyInConfigFile(this, GET_MEMBER_NAME_CHECKED(URendererSettings, FoveationLevel))
435   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(URendererSettings, bWaterSingleLayerDepthPrepass) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(URendererSettings, SingleLayerWaterVelocityOutputPass))
438     Объявляет — static IConsoleVariable* DepthPrepassCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Water.SingleLayer.DepthPrepass"));
439     Объявляет — static IConsoleVariable* VelocityOutputPassCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Water.SingleLayer.VelocityOutputPass"));
441     Если (DepthPrepassCVar && VelocityOutputPassCVar)
443       Объявляет — const bool bDepthPrepass = DepthPrepassCVar->GetInt() != 0;
444       Объявляет — const int32 VelocityMode = VelocityOutputPassCVar->GetInt();
446       Если (!bDepthPrepass && VelocityMode == /* DepthPrepass */1)
448         Записывает в SingleLayerWaterVelocityOutputPass значение ESingleLayerWaterVelocityOutputPass::BasePass
449         Вызывает UpdateDependentPropertyInConfigFile(this, GET_MEMBER_NAME_CHECKED(URendererSettings, SingleLayerWaterVelocityOutputPass))
450         Объявляет — FProperty* VelocityProp = GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(URendererSettings, SingleLayerWaterVelocityOutputPass));
451         Если (VelocityProp)
453           Вызывает ExportValuesToConsoleVariables(VelocityProp)
455         Вызывает UE_LOGF(LogTemp, Warning, "r.Water.SingleLayer.VelocityOutputPass set to 2 (base pass) because DepthPrepass is disabled.")
460   Вызывает FixAntiAliasingOnShadingPathChange(PropertyChangedEvent)
```

<a id="sym-1347673"></a>

## URendererSettings::CanEditChange

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 464 · function

```
bool URendererSettings::CanEditChange(const FProperty * InProperty) const
```

AST с фрагментами · строки 464–514

```
466 Если (!Super::CanEditChange(InProperty))
468   Возвращает false
472 Если ((InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, bEnablePathTracing)) || (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, bEnableMegaLights)) || (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, bEnableRayTracingShadows)) || (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, bEnableRayTracingTextureLOD)))
477   Возвращает bEnableRayTracing
480 Если ((InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, bSupportSkyAtmosphereAffectsHeightFog)))
482   Возвращает bSupportSkyAtmosphere
485 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, DynamicGlobalIllumination) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, Reflections) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, ShadowMapMethod))
489   Возвращает !bForwardShading
492 Если ((InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, bMobilePostProcessing)))
494   Возвращает MobileShadingPath.GetValue() == 0
497 Если ((InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, DefaultBackBufferPixelFormat)))
499   Возвращает !IsHDREnabled()
502 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // only allow changing ExtendDefaultLuminanceRange if it was disabled. // we don't want new projects disabling this setting but still allow existing projects to enable it. static bool bCanEditExtendDefaultLuminanceRange = !bExtendDefaultLuminanceRangeInAutoExposureSettings;
507 Если ((InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(URendererSettings, bExtendDefaultLuminanceRangeInAutoExposureSettings)))
509   Возвращает bCanEditExtendDefaultLuminanceRange
511 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return true;
```

<a id="sym-1347674"></a>

## URendererSettings::CheckForMissingShaderModels

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 516 · function

```
void URendererSettings::CheckForMissingShaderModels()
```

AST · строки 516–693

```
518 Объявляет — static bool bWarnedAboutMissingShaderModel = false;
520 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_LINUX || PLATFORM_MAC
521   Если (GIsEditor && (ShadowMapMethod == EShadowMapMethod::VirtualShadowMaps || bEnableRayTracing) && !bWarnedAboutMissingShaderModel)
523     Объявляет — auto CopySM6Format = [](const TCHAR* ShaderFormatName, const TArray<FString>& SrcArray, TArray<FString>& DstArray) { if (SrcArray.Contains(ShaderFormatName)) { DstArray.AddUnique(ShaderFormatName); } };
531     Объявляет — TArray<FString> D3D11TargetedShaderFormats;
532     Объявляет — TArray<FString> D3D12TargetedShaderFormats;
533     Объявляет — TArray<FString> WindowsVulkanTargetedShaderFormats;
534     Объявляет — TArray<FString> WindowsTargetedRHIs;
535     Объявляет — TArray<FString> LinuxVulkanTargetedShaderFormats;
536     Объявляет — TArray<FString> LinuxTargetedRHIs;
537     Объявляет — TArray<FString> MacTargetedShaderFormats;
538     Объявляет — TArray<FString> MacTargetedRHIs;
540     Ветка препроцессора — #if PLATFORM_WINDOWS
543       Вызывает GConfig->GetArray(TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), TEXT("TargetedRHIs"), WindowsTargetedRHIs, GEngineIni)
546       Если (IsVulkanPlatform(GMaxRHIShaderPlatform))
548         Вызывает GConfig->GetArray(TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), TEXT("VulkanTargetedShaderFormats"), WindowsVulkanTargetedShaderFormats, GEngineIni)
549         Вызывает CopySM6Format(TEXT("SF_VULKAN_SM6"), WindowsTargetedRHIs, WindowsVulkanTargetedShaderFormats)
551       Иначе
553         Вызывает GConfig->GetArray(TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), TEXT("D3D11TargetedShaderFormats"), D3D11TargetedShaderFormats, GEngineIni)
554         Вызывает GConfig->GetArray(TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), TEXT("D3D12TargetedShaderFormats"), D3D12TargetedShaderFormats, GEngineIni)
555         Вызывает CopySM6Format(TEXT("PCD3D_SM6"), WindowsTargetedRHIs, D3D12TargetedShaderFormats)
558       Ветка препроцессора — #elif PLATFORM_LINUX
560         Вызывает GConfig->GetArray(TEXT("/Script/LinuxTargetPlatform.LinuxTargetSettings"), TEXT("VulkanTargetedShaderFormats"), LinuxVulkanTargetedShaderFormats, GEngineIni)
561         Вызывает GConfig->GetArray(TEXT("/Script/LinuxTargetPlatform.LinuxTargetSettings"), TEXT("TargetedRHIs"), LinuxTargetedRHIs, GEngineIni)
562         Вызывает CopySM6Format(TEXT("SF_VULKAN_SM6"), LinuxTargetedRHIs, LinuxVulkanTargetedShaderFormats)
563         Ветка препроцессора — #elif PLATFORM_MAC
565           Вызывает GConfig->GetArray(TEXT("/Script/MacTargetPlatform.MacTargetSettings"), TEXT("TargetedRHIs"), MacTargetedRHIs, GEngineIni)
566           Вызывает CopySM6Format(TEXT("SF_METAL_SM6"), MacTargetedRHIs, MacTargetedShaderFormats)
569     Объявляет — const bool bProjectUsesD3D = (D3D11TargetedShaderFormats.Num() + D3D12TargetedShaderFormats.Num()) > 0;
570     Объявляет — const bool bProjectMissingD3DSM6 = (bProjectUsesD3D && !D3D12TargetedShaderFormats.Contains(TEXT("PCD3D_SM6")));
572     Объявляет — const bool bProjectUsesWindowsVulkan = (WindowsVulkanTargetedShaderFormats.Num() > 0);
573     Объявляет — const bool bProjectMissingWindowsVulkanSM6 = (bProjectUsesWindowsVulkan && !WindowsVulkanTargetedShaderFormats.Contains(TEXT("SF_VULKAN_SM6")));
575     Объявляет — const bool bProjectUsesLinuxVulkan = (LinuxTargetedRHIs.Num() > 0) || (LinuxVulkanTargetedShaderFormats.Num() > 0);
576     Объявляет — const bool bProjectMissingLinuxVulkanSM6 = (bProjectUsesLinuxVulkan && !LinuxVulkanTargetedShaderFormats.Contains(TEXT("SF_VULKAN_SM6")));
578     Объявляет — const bool bProjectUsesMetal = (MacTargetedRHIs.Num() > 0) || (MacTargetedShaderFormats.Num() > 0);
579     Объявляет — const bool bProjectMissingMacSM6 = (bProjectUsesMetal && !MacTargetedShaderFormats.Contains(TEXT("SF_METAL_SM6")));
581     Если (bProjectMissingD3DSM6 || bProjectMissingWindowsVulkanSM6 || bProjectMissingLinuxVulkanSM6 || bProjectMissingMacSM6)
583       Записывает в bWarnedAboutMissingShaderModel значение true
585       Объявляет — auto DismissNotification = [This = TStrongObjectPtr(this)] { if (URendererSettings* Settings = This.Get()) { if (TSharedPtr<SNotificationItem> NotificationPin = Settings->ShaderModelNotificationPtr.Pin()) { NotificationPin->SetCompletionState(SNotificationItem::CS_None); NotificationPin->ExpireAndFadeout(); Settings->ShaderModelNotificationPtr.Reset(); } } };
598       Объявляет — auto OpenProjectSettings = []() { FGlobalTabmanager::Get()->TryInvokeTab(FName("ProjectSettings")); };
603       Объявляет — FNotificationInfo Info(LOCTEXT("NeedProjectSettings", "Missing Project Settings!"));
604       Записывает в Info.bFireAndForget значение false
605       Записывает в Info.FadeOutDuration значение 0.0f
606       Записывает в Info.ExpireDuration значение 0.0f
607       Записывает в Info.WidthOverride значение FOptionalSize()
609       Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( LOCTEXT("GuidelineDismiss", "Dismiss"), LOCTEXT("GuidelineDismissTT", "Dismiss this notification."), FSimpleDelegate::CreateLambda(DismissNotification), SNotificationItem::CS_None))
615       Записывает в Info.Text значение LOCTEXT("NeedProjectSettings", "Missing Project Settings!")
616       Записывает в Info.HyperlinkText значение LOCTEXT("ProjectSettingsHyperlinkText", "Open Project Settings")
617       Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda(OpenProjectSettings)
619       Объявляет — const FText FeaturesNeedSM6[] = { LOCTEXT("VirtualShadowMapsNeedsSM6", "Shader Model 6 (SM6) is required to use Virtual Shadow Maps."), LOCTEXT("RayTracingNeedsSM6", "Shader Model 6 (SM6) is required to use Ray Tracing."), LOCTEXT("VirtualShadowMapsAndRayTracingNeedsSM6", "Shader Model 6 (SM6) is required to use Virtual Shadow Maps and Ray Tracing.") };
626       Объявляет — const uint32 FeatureNeedsSM6Index = (ShadowMapMethod == EShadowMapMethod::VirtualShadowMaps && bEnableRayTracing) ? 2 : (bEnableRayTracing ? 1 : 0);
628       Если (bProjectMissingD3DSM6)
630         Объявляет — const FText FeatureWontWork[] = { LOCTEXT("VirtualShadowMapsWontWork", "Virtual shadow maps will not work until this is enabled."), LOCTEXT("RayTracingWontWork", "Ray tracing will not work until this is enabled."), LOCTEXT("VirtualShadowMapsAndRayTracingWontWork", "Virtual shadow maps and ray tracing will not work until this is enabled."), };
637         Записывает в Info.SubText значение FText::Format( LOCTEXT("VirtualShadowMapsNeedsSM6Setting", "{0} Please enable this in:\n  Project Settings -> Platforms -> Windows -> D3D12 Targeted Shader Formats\n{1}"), FeaturesNeedSM6[FeatureNeedsSM6Index], FeatureWontWork[FeatureNeedsSM6Index] )
643       Иначе
643         Если (bProjectMissingWindowsVulkanSM6)
645           Объявляет — const FText FeatureWontWorkWindowsVulkan[] = { LOCTEXT("VirtualShadowMapsWontWorkWindowsVulkan", "Virtual shadow maps will not work in Vulkan on Windows until this is enabled."), LOCTEXT("RayTracingWontWorkWindowsVulkan", "Ray tracing will not work in Vulkan on Windows until this is enabled."), LOCTEXT("VirtualShadowMapsAndRayTracingWontWorkWindowsVulkan", "Virtual shadow maps and ray tracing will not work in Vulkan on Windows until this is enabled."), };
652           Записывает в Info.SubText значение FText::Format( LOCTEXT("VirtualShadowMapsNeedsVulkanSM6WindowsSetting", "{0} Please enable this in:\n  Project Settings -> Platforms -> Windows -> Vulkan Targeted Shader Formats\n{1}"), FeaturesNeedSM6[FeatureNeedsSM6Index], FeatureWontWorkWindowsVulkan[FeatureNeedsSM6Index] )
658         Иначе
658           Если (bProjectMissingLinuxVulkanSM6)
660             Объявляет — const FText FeatureWontWorkLinuxVulkan[] = { LOCTEXT("VirtualShadowMapsWontWorkLinuxVulkan", "Virtual shadow maps will not work in Vulkan on Linux until this is enabled.."), LOCTEXT("RayTracingWontWorkLinuxVulkan", "Ray tracing will not work in Vulkan on Linux until this is enabled."), LOCTEXT("VirtualShadowMapsAndRayTracingWontWorkLinuxVulkan", "Virtual shadow maps and ray tracing will not work in Vulkan on Linux until this is enabled."), };
667             Записывает в Info.SubText значение FText::Format( LOCTEXT("VirtualShadowMapsNeedsVulkanSM6LinuxSetting", "{0} Please enable this in:\n  Project Settings -> Platforms -> Linux -> Targeted RHIs\n{1}"), FeaturesNeedSM6[FeatureNeedsSM6Index], FeatureWontWorkLinuxVulkan[FeatureNeedsSM6Index] )
673           Иначе
673             Если (bProjectMissingMacSM6)
675               Объявляет — const FText FeatureWontWorkMac[] = { LOCTEXT("VirtualShadowMapsWontWorkMac", "Virtual shadow maps will not work on Mac until this is enabled.."), LOCTEXT("RayTracingWontWorkMac", "Ray tracing will not work on Mac until this is enabled.."), LOCTEXT("VirtualShadowMapsAndRayTracingWontWorkMac", "Virtual shadow maps and ray tracing will not work in Mac until this is enabled."), };
682               Записывает в Info.SubText значение FText::Format( LOCTEXT("VirtualShadowMapsNeedsMacSM6Setting", "{0} Please enable this in:\n  Project Settings -> Platforms -> Mac -> Targeted RHIs\n{1}"), FeaturesNeedSM6[FeatureNeedsSM6Index], FeatureWontWorkMac[FeatureNeedsSM6Index] )
689       Записывает в ShaderModelNotificationPtr значение FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1347675"></a>

## URendererSettings::CheckForMissingShaderModels::__anon68e9a1600102

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 524 · function

```
URendererSettings::CheckForMissingShaderModels::__anon68e9a1600102(const TCHAR* ShaderFormatName, const TArray<FString>& SrcArray, TArray<FString>& DstArray)
```

Лямбда AST · строки 524–529

```
523 Захват лямбды — []
525 Если (SrcArray.Contains(ShaderFormatName))
527   Вызывает DstArray.AddUnique(ShaderFormatName)
```

<a id="sym-1347676"></a>

## URendererSettings::CheckForMissingShaderModels::__anon68e9a1600202

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 586 · function

```
URendererSettings::CheckForMissingShaderModels::__anon68e9a1600202
```

Лямбда AST · строки 586–596

```
585 Захват лямбды — [This = TStrongObjectPtr(this)]
587 Если (URendererSettings* Settings = This.Get())
589   Если (TSharedPtr<SNotificationItem> NotificationPin = Settings->ShaderModelNotificationPtr.Pin())
591     Вызывает NotificationPin->SetCompletionState(SNotificationItem::CS_None)
592     Вызывает NotificationPin->ExpireAndFadeout()
593     Вызывает Settings->ShaderModelNotificationPtr.Reset()
```

<a id="sym-1347677"></a>

## URendererSettings::CheckForMissingShaderModels::__anon68e9a1600302

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 599 · function

```
URendererSettings::CheckForMissingShaderModels::__anon68e9a1600302()
```

Лямбда AST · строки 599–601

```
598 Захват лямбды — []
600 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("ProjectSettings"))
```

<a id="sym-1347678"></a>

## URendererSettings::SanitizeReflectionCaptureResolution

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 696 · function

```
void URendererSettings::SanitizeReflectionCaptureResolution()
```

AST · строки 696–739

```
698 Объявляет — const int32 MaxCubemapResolution = GetMaxCubeTextureDimension();
699 Объявляет — const int32 MinCubemapResolution = 8;
701 Записывает в ReflectionCaptureResolution значение FMath::Clamp(int32(FMath::RoundUpToPowerOfTwo(ReflectionCaptureResolution)), MinCubemapResolution, MaxCubemapResolution)
703 Ветка препроцессора — #if WITH_EDITOR
704   Если (FApp::CanEverRender() && !FApp::IsUnattended())
706     Объявляет — SIZE_T TexMemRequired = CalcTextureSize(ReflectionCaptureResolution, ReflectionCaptureResolution, PF_FloatRGBA, FMath::CeilLogTwo(ReflectionCaptureResolution) + 1) * CubeFace_MAX;
708     Объявляет — FTextureMemoryStats TextureMemStats;
709     Вызывает RHIGetTextureMemoryStats(TextureMemStats)
711     Объявляет — int64 DeviceWorkingMemory = TextureMemStats.GetTotalDeviceWorkingMemory();
713     Если (DeviceWorkingMemory > 0 && TexMemRequired > SIZE_T(DeviceWorkingMemory / 8))
715       Объявляет — FNumberFormattingOptions FmtOpts = FNumberFormattingOptions() .SetUseGrouping(false) .SetMaximumFractionalDigits(2) .SetMinimumFractionalDigits(0) .SetRoundingMode(HalfFromZero);
721       Объявляет — EAppReturnType::Type Response = FPlatformMisc::MessageBoxExt( EAppMsgType::YesNo, *FText::Format( LOCTEXT("MemAllocWarning_Message_ReflectionCubemap", "A resolution of {0} will require {1} of video memory PER reflection capture component. Are you sure?"), FText::AsNumber(ReflectionCaptureResolution, &FmtOpts), FText::AsMemory(TexMemRequired, &FmtOpts) ).ToString(), *LOCTEXT("MemAllocWarning_Title_ReflectionCubemap", "Memory Allocation Warning").ToString() );
731       Если (Response == EAppReturnType::No)
733         Записывает в ReflectionCaptureResolution значение PreEditReflectionCaptureResolution
736     Записывает в PreEditReflectionCaptureResolution значение ReflectionCaptureResolution
```

<a id="sym-1347679"></a>

## URendererSettings::UpdateWorkingColorSpaceAndChromaticities

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 741 · function

```
void URendererSettings::UpdateWorkingColorSpaceAndChromaticities()
```

AST · строки 741–791

```
743 Объявляет — using namespace UE::Color;
745 Если (!FApp::CanEverRenderOrProduceRenderData())
747   Завершает вызов без значения
750 Выбор ветви — switch (WorkingColorSpaceChoice)
752   Ветка EWorkingColorSpace::sRGB
753     Вызывает FColorSpace::SetWorking(FColorSpace(EColorSpace::sRGB))
754     Выходит из ближайшего цикла или switch — break;
755   Ветка EWorkingColorSpace::Rec2020
756     Вызывает FColorSpace::SetWorking(FColorSpace(EColorSpace::Rec2020))
757     Выходит из ближайшего цикла или switch — break;
758   Ветка EWorkingColorSpace::ACESAP0
759     Вызывает FColorSpace::SetWorking(FColorSpace(EColorSpace::ACESAP0))
760     Выходит из ближайшего цикла или switch — break;
761   Ветка EWorkingColorSpace::ACESAP1
762     Вызывает FColorSpace::SetWorking(FColorSpace(EColorSpace::ACESAP1))
763     Выходит из ближайшего цикла или switch — break;
764   Ветка EWorkingColorSpace::P3DCI
765     Вызывает FColorSpace::SetWorking(FColorSpace(EColorSpace::P3DCI))
766     Выходит из ближайшего цикла или switch — break;
767   Ветка EWorkingColorSpace::P3D65
768     Вызывает FColorSpace::SetWorking(FColorSpace(EColorSpace::P3D65))
769     Выходит из ближайшего цикла или switch — break;
770   Ветка EWorkingColorSpace::Custom
771     Вызывает FColorSpace::SetWorking(FColorSpace(RedChromaticityCoordinate, GreenChromaticityCoordinate, BlueChromaticityCoordinate, WhiteChromaticityCoordinate))
772     Выходит из ближайшего цикла или switch — break;
773   Ветка default
774     Вызывает check(false)
775     Выходит из ближайшего цикла или switch — break;
778 Если (WorkingColorSpaceChoice != EWorkingColorSpace::Custom)
780   Вызывает FColorSpace::GetWorking().GetChromaticities(RedChromaticityCoordinate, GreenChromaticityCoordinate, BlueChromaticityCoordinate, WhiteChromaticityCoordinate)
783 Объявляет — FColorSpace UpdatedColorSpace = FColorSpace::GetWorking();
785 Вызывает ENQUEUE_RENDER_COMMAND(WorkingColorSpaceCommand)( [UpdatedColorSpace](FRHICommandList& RHICmdList) { // Set or update the global uniform buffer for Working Color Space conversions. GDefaultWorkingColorSpaceUniformBuffer.Update(RHICmdList, UpdatedColorSpace); })
```

<a id="sym-1347680"></a>

## URendererSettings::UpdateWorkingColorSpaceAndChromaticities::__anon68e9a1600402

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 787 · function

```
URendererSettings::UpdateWorkingColorSpaceAndChromaticities::__anon68e9a1600402(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 787–790

```
786 Захват лямбды — [UpdatedColorSpace]
789 Вызывает GDefaultWorkingColorSpaceUniformBuffer.Update(RHICmdList, UpdatedColorSpace)
```

<a id="sym-1347681"></a>

## URendererOverrideSettings::URendererOverrideSettings

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 794 · function

```
URendererOverrideSettings::URendererOverrideSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 794–798

```
795 Инициализирует — : Super(ObjectInitializer)
797 Записывает в SectionName значение TEXT("Rendering Overrides")
```

<a id="sym-1347682"></a>

## URendererOverrideSettings::PostInitProperties

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 800 · function

```
void URendererOverrideSettings::PostInitProperties()
```

AST · строки 800–810

```
802 Вызывает Super::PostInitProperties()
804 Ветка препроцессора — #if WITH_EDITOR
805   Если (IsTemplate())
807     Вызывает ImportConsoleVariableValues()
```

<a id="sym-1347683"></a>

## URendererOverrideSettings::PostEditChangeProperty

Source/Runtime/Engine/Private/RendererSettings.cpp, строка 813 · function

```
void URendererOverrideSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 813–821

```
815 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
817 Если (PropertyChangedEvent.Property)
819   Вызывает ExportValuesToConsoleVariables(PropertyChangedEvent.Property)
```

<a id="sym-1347684"></a>

## Burley_ScatteringProfile

Source/Runtime/Engine/Private/Rendering/BurleyNormalizedSSS.cpp, строка 24 · function

```
FVector Burley_ScatteringProfile(float RadiusInMm,FLinearColor SurfaceAlbedo,FVector ScalingFactor,FLinearColor DiffuseMeanFreePathInMm)
```

Возвращает результат SubsurfaceScattering::BurleyNormalized::DiffusionProfile с аргументами RadiusInMm, SurfaceAlbedo, ScalingFactor,DiffuseMeanFreePathInMm. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает SubsurfaceScattering::BurleyNormalized::DiffusionProfile(RadiusInMm, SurfaceAlbedo, ScalingFactor,DiffuseMeanFreePathInMm)
```

<a id="sym-1347685"></a>

## Burley_TransmissionProfile

Source/Runtime/Engine/Private/Rendering/BurleyNormalizedSSS.cpp, строка 29 · function

```
FLinearColor Burley_TransmissionProfile(float RadiusInMm,FLinearColor SurfaceAlbedo,FVector ScalingFactor,FLinearColor DiffuseMeanFreePathInMm)
```

AST · строки 29–33

```
31 Объявляет — FVector Transmission = SubsurfaceScattering::BurleyNormalized::TransmissionProfile(RadiusInMm, SurfaceAlbedo, ScalingFactor,DiffuseMeanFreePathInMm);
32 Возвращает FLinearColor(Transmission.X, Transmission.Y, Transmission.Z)
```

<a id="sym-1347686"></a>

## MapFallOffColor2SurfaceAlbedoAndDiffuseMeanFreePath

Source/Runtime/Engine/Private/Rendering/BurleyNormalizedSSS.cpp, строка 37 · function

```
void MapFallOffColor2SurfaceAlbedoAndDiffuseMeanFreePath(float FalloffColor,float & SurfaceAlbedo,float & DiffuseMeanFreePath)
```

AST · строки 37–55

```
41 Объявляет — float X = FalloffColor;
42 Объявляет — float X2 = X * X;
43 Объявляет — float X4 = X2 * X2;
44 Ветка препроцессора — #if 0
46   Записывает в SurfaceAlbedo значение 5.883 * X4 * X2 - 19.88 * X4 * X + 26.08 * X4 - 16.59 * X2 * X + 5.143 * X2 + 0.2636 * X + 0.01098
48   Записывает в DiffuseMeanFreePath значение 4.78 * X4 * X2 - 5.178 * X4 * X + 5.2154 * X4 - 4.424 * X2 * X + 1.636 * X2 + 0.4067 * X + 0.006853
49   Ветка препроцессора — #else
51     Записывает в SurfaceAlbedo значение 0.906 * X + 0.00004
53     Записывает в DiffuseMeanFreePath значение 10.39 * X4 * X -15.18 * X4 + 8.332 * X2 * X -2.039 * X2 + 0.7279 * X - 0.0014
```

<a id="sym-1347687"></a>

## ComputeMirroredBSSSKernel

Source/Runtime/Engine/Private/Rendering/BurleyNormalizedSSS.cpp, строка 57 · function

```
void ComputeMirroredBSSSKernel(FLinearColor * TargetBuffer,uint32 TargetBufferSize,FLinearColor SurfaceAlbedo,FLinearColor DiffuseMeanFreePath,float ScatterRadius)
```

AST · строки 57–167

```
60 Вызывает check(TargetBuffer)
61 Вызывает check(TargetBufferSize > 0)
63 Объявляет — uint32 nNonMirroredSamples = TargetBufferSize;
64 Объявляет — int32 nTotalSamples = nNonMirroredSamples * 2 - 1;
66 Объявляет — FVector ScalingFactor = SubsurfaceScattering::BurleyNormalized::GetSearchLightDiffuseScalingFactor(SurfaceAlbedo);
69 Вызывает check(nTotalSamples < 64)
71 Объявляет — FLinearColor kernel[64];
73 Объявляет — const float Range = (nTotalSamples > 20 ? 3.0f : 2.0f);
75 Объявляет — const float Exponent = 2.0f;
78 Объявляет — float step = 2.0f * Range / (nTotalSamples - 1);
79 Цикл — for (int i = 0; i < nTotalSamples; i++)
81   Объявляет — float o = -Range + float(i) * step;
82   Объявляет — float sign = o < 0.0f ? -1.0f : 1.0f;
83   Записывает в kernel[i].A значение Range * sign * FMath::Abs(FMath::Pow(o, Exponent)) / FMath::Pow(Range, Exponent)
86 Записывает в kernel[nTotalSamples / 2].A значение 0.0f
90 Объявляет — const float SpaceScale = ScatterRadius * 10.0f;
93 Цикл — for (int32 i = 0; i < nTotalSamples; i++)
95   Объявляет — float w0 = i > 0 ? FMath::Abs(kernel[i].A - kernel[i - 1].A) : 0.0f;
96   Объявляет — float w1 = i < nTotalSamples - 1 ? FMath::Abs(kernel[i].A - kernel[i + 1].A) : 0.0f;
97   Объявляет — float area = (w0 + w1) / 2.0f;
98   Объявляет — FVector t = area * Burley_ScatteringProfile(FMath::Abs(kernel[i].A)*SpaceScale, SurfaceAlbedo, ScalingFactor,DiffuseMeanFreePath);
99   Записывает в kernel[i].R значение t.X
100   Записывает в kernel[i].G значение t.Y
101   Записывает в kernel[i].B значение t.Z
106 Объявляет — const float StepScale = 2.0f;
107 Цикл — for (int32 i = 0; i < nTotalSamples; i++)
109   Обновляет kernel[i].A операцией *= с StepScale
113 Объявляет — FLinearColor t = kernel[nTotalSamples / 2];
115 Цикл — for (int i = nTotalSamples / 2; i > 0; i--)
117   Записывает в kernel[i] значение kernel[i - 1]
119 Записывает в kernel[0] значение t
123 Объявляет — FVector sum = FVector(0, 0, 0);
125 Цикл — for (int i = 0; i < nTotalSamples; i++)
127   Обновляет sum.X операцией += с kernel[i].R
128   Обновляет sum.Y операцией += с kernel[i].G
129   Обновляет sum.Z операцией += с kernel[i].B
132 Цикл — for (int i = 0; i < nTotalSamples; i++)
134   Обновляет kernel[i].R операцией /= с sum.X
135   Обновляет kernel[i].G операцией /= с sum.Y
136   Обновляет kernel[i].B операцией /= с sum.Z
159 Записывает в TargetBuffer[0] значение kernel[0]
162 Цикл — for (uint32 i = 0; i < nNonMirroredSamples - 1; i++)
164   Записывает в TargetBuffer[i + 1] значение kernel[nNonMirroredSamples + i]
```

<a id="sym-1347688"></a>

## ComputeTransmissionProfileBurley

Source/Runtime/Engine/Private/Rendering/BurleyNormalizedSSS.cpp, строка 171 · function

```
void ComputeTransmissionProfileBurley(FLinearColor * TargetBuffer,uint32 TargetBufferSize,FLinearColor FalloffColor,float ExtinctionScale,FLinearColor SurfaceAlbedo,FLinearColor DiffuseMeanFreePathInMm,float WorldUnitScale,FLinearColor TransmissionTintColor)
```

AST · строки 171–218

```
176 Вызывает check(TargetBuffer)
177 Вызывает check(TargetBufferSize > 0)
188 Объявляет — const float SubsurfaceScatteringUnitInCm = 0.1f;
189 Объявляет — const float UnitScale = WorldUnitScale / SubsurfaceScatteringUnitInCm;
190 Объявляет — float InvUnitScale = 1.0 / UnitScale;
192 Объявляет — static float MaxTransmissionProfileDistance = 5.0f;
193 Объявляет — static float CmToMm = 10.0f;
195 Объявляет — FVector ScalingFactor = SubsurfaceScattering::BurleyNormalized::GetSearchLightDiffuseScalingFactor(SurfaceAlbedo);
197 Объявляет — const float InvSize = 1.0f / TargetBufferSize;
199 Цикл — for (uint32 i = 0; i < TargetBufferSize; ++i)
201   Объявляет — const float DistanceInMm = i * InvSize * (MaxTransmissionProfileDistance * CmToMm) * InvUnitScale;
202   Объявляет — const float OffsetInMm = (ProfileRadiusOffset * CmToMm) * InvUnitScale;
205   Объявляет — FLinearColor TransmissionProfile = Burley_TransmissionProfile(DistanceInMm + OffsetInMm, FLinearColor::White, ScalingFactor, DiffuseMeanFreePathInMm);
206   Записывает в TargetBuffer[i] значение TransmissionProfile * TransmissionTintColor
208   Записывает в TargetBuffer[i].A значение exp(-DistanceInMm * ExtinctionScale)
213 Объявляет — static bool bMakeLastPixelBlack = true;
214 Если (bMakeLastPixelBlack)
216   Записывает в TargetBuffer[TargetBufferSize - 1] значение FLinearColor::Black
```

<a id="sym-1347689"></a>

## ComputeTransmissionProfileBurley

Source/Runtime/Engine/Private/Rendering/BurleyNormalizedSSS.h, строка 18 · prototype

```
void ComputeTransmissionProfileBurley(FLinearColor * TargetBuffer,uint32 TargetBufferSize,FLinearColor FalloffColor,float ExtinctionScale,FLinearColor SurfaceAlbedo,FLinearColor DiffuseMeanFreePath,float WorldUnitScale,FLinearColor TransmissionTintColor)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347688)

Комментарий исходника

```
@param TargetBuffer, needs to be preallocated with TargetBufferSize (RGB is the sample weight, A is the offset), [0] is the center samples, following elements need to be mirrored with A, -A
@param TargetBufferSize >0
@parma FalloffColor see SubsurfaceProfile.h
@parma SurfaceAlbedo see SubsurfaceProfile.h
@parma DiffuseMeanFreePath mean free path color scaled by mean free path distance (in mm).
@param WorldUnitScale see SubsurfaceProfile.h
@param TransmissionTintColor see SubsurfaceProfile.h
```

<a id="sym-1347690"></a>

## ComputeMirroredBSSSKernel

Source/Runtime/Engine/Private/Rendering/BurleyNormalizedSSS.h, строка 24 · prototype

```
void ComputeMirroredBSSSKernel(FLinearColor * TargetBuffer,uint32 TargetBufferSize,FLinearColor SurfaceAlbedo,FLinearColor DiffuseMeanFreePath,float ScatterRadius)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347687)

Комментарий исходника

```
Compute the Separable Kernel using Burley profile
```

<a id="sym-1347691"></a>

## MapFallOffColor2SurfaceAlbedoAndDiffuseMeanFreePath

Source/Runtime/Engine/Private/Rendering/BurleyNormalizedSSS.h, строка 30 · prototype

```
void MapFallOffColor2SurfaceAlbedoAndDiffuseMeanFreePath(float FalloffColor,float & SurfaceAlbedo,float & DiffuseMeanFreePath)
```

[Разбор связанной реализации](symbols-1348.md#sym-1347686)

Комментарий исходника

```
@param FalloffColor from Separable SSS
@param SurfaceAlbedo mapped from FallofColor
@param DiffuseMeanFreePath mapped from FallofColor
```

<a id="sym-1347692"></a>

## FColorVertexData::FColorVertexData

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 24 · function

```
FColorVertexData::FColorVertexData(bool InNeedsCPUAccess=false)
```

AST · строки 24–27

```
25 Инициализирует — : TStaticMeshVertexData<FColor>(InNeedsCPUAccess)
26 Пустое тело функции.
```

<a id="sym-1347693"></a>

## FColorVertexBuffer::FColorVertexBuffer

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 31 · function

```
FColorVertexBuffer::FColorVertexBuffer()
```

AST · строки 31–37

```
31 Инициализирует — : VertexData(NULL), Data(NULL), Stride(0), NumVertices(0)
36 Пустое тело функции.
```

<a id="sym-1347694"></a>

## FColorVertexBuffer::FColorVertexBuffer

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 39 · function

```
FColorVertexBuffer::FColorVertexBuffer(const FColorVertexBuffer & rhs)
```

AST · строки 39–53

```
39 Инициализирует — : VertexData(NULL), Data(NULL), Stride(0), NumVertices(0)
45 Если (rhs.VertexData)
47   Вызывает InitFromColorArray(reinterpret_cast<FColor*>(rhs.VertexData->GetDataPointer()), rhs.VertexData->Num())
49 Иначе
51   Вызывает CleanUp()
```

<a id="sym-1347695"></a>

## FColorVertexBuffer::~FColorVertexBuffer

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 55 · function

```
FColorVertexBuffer::~FColorVertexBuffer()
```

Передаёт управление CleanUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает CleanUp()
```

<a id="sym-1347696"></a>

## FColorVertexBuffer::CleanUp

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 61 · function

```
void FColorVertexBuffer::CleanUp()
```

AST · строки 61–68

```
63 Если (VertexData)
65   Операция — delete VertexData
66   Записывает в VertexData значение NULL
```

<a id="sym-1347697"></a>

## FColorVertexBuffer::Init

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 70 · function

```
void FColorVertexBuffer::Init(uint32 InNumVertices,bool bNeedsCPUAccess)
```

AST · строки 70–81

```
72 Записывает в NumVertices значение InNumVertices
73 Записывает в NeedsCPUAccess значение bNeedsCPUAccess
76 Вызывает AllocateData(bNeedsCPUAccess)
79 Вызывает VertexData->ResizeBuffer(NumVertices)
80 Записывает в Data значение InNumVertices ? VertexData->GetDataPointer() : nullptr
```

<a id="sym-1347698"></a>

## FColorVertexBuffer::Init

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 87 · function

```
void FColorVertexBuffer::Init(const TArray<FStaticMeshBuildVertex> & InVertices,bool bNeedsCPUAccess)
```

AST · строки 87–91

```
89 Объявляет — const FConstMeshBuildVertexView VertexView = MakeConstMeshBuildVertexView(InVertices);
90 Вызывает Init(VertexView, bNeedsCPUAccess)
```

<a id="sym-1347699"></a>

## FColorVertexBuffer::Init

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 93 · function

```
void FColorVertexBuffer::Init(const FConstMeshBuildVertexView & InVertices,bool bNeedsCPUAccess)
```

AST · строки 93–118

```
95 Записывает в NeedsCPUAccess значение bNeedsCPUAccess
97 Объявляет — const int32 ColorCount = InVertices.Color.Num();
99 Если (ColorCount == 0)
102   Вызывает CleanUp()
105   Записывает в Stride значение 0
106   Записывает в NumVertices значение 0
108 Иначе
110   Вызывает Init(ColorCount, bNeedsCPUAccess)
113   Цикл — for (int32 VertexIndex = 0;VertexIndex < ColorCount; ++VertexIndex)
115     Записывает в VertexColor(VertexIndex) значение InVertices.Color[VertexIndex]
```

<a id="sym-1347700"></a>

## FColorVertexBuffer::Init

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 124 · function

```
void FColorVertexBuffer::Init(const FColorVertexBuffer & InVertexBuffer,bool bNeedsCPUAccess)
```

AST · строки 124–133

```
126 Записывает в NeedsCPUAccess значение bNeedsCPUAccess
127 Если ( NumVertices )
129   Вызывает Init(InVertexBuffer.GetNumVertices(), bNeedsCPUAccess)
130   Объявляет — const uint8* InData = InVertexBuffer.Data;
131   Вызывает FMemory::Memcpy( Data, InData, Stride * NumVertices )
```

<a id="sym-1347701"></a>

## FColorVertexBuffer::AppendVertices

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 135 · function

```
bool FColorVertexBuffer::AppendVertices(const FStaticMeshBuildVertex * Vertices,const uint32 NumVerticesToAppend)
```

AST · строки 135–177

```
137 Объявляет — const uint64 TotalNumVertices = (uint64)NumVertices + (uint64)NumVerticesToAppend;
138 Если (!ensureMsgf(TotalNumVertices < INT32_MAX, TEXT("FColorVertexBuffer::AppendVertices adding %u to %u vertices exceeds INT32_MAX limit"), NumVerticesToAppend, NumVertices))
140   Возвращает false
143 Если (VertexData == nullptr && NumVerticesToAppend > 0)
145   Вызывает check( NumVertices == 0 )
148   Вызывает AllocateData(NeedsCPUAccess)
151 Если ( NumVerticesToAppend > 0 )
155   Вызывает check( VertexData != nullptr )
156   Вызывает check( Vertices != nullptr )
158   Объявляет — const uint32 FirstDestVertexIndex = NumVertices;
159   Обновляет NumVertices операцией += с NumVerticesToAppend
160   Вызывает VertexData->ResizeBuffer( NumVertices )
161   Если ( NumVertices > 0 )
163     Записывает в Data значение VertexData->GetDataPointer()
166     Цикл — for( uint32 VertexIter = 0; VertexIter < NumVerticesToAppend; ++VertexIter )
168       Объявляет — const FStaticMeshBuildVertex& SourceVertex = Vertices[ VertexIter ];
170       Объявляет — const uint32 DestVertexIndex = FirstDestVertexIndex + VertexIter;
171       Записывает в VertexColor( DestVertexIndex ) значение SourceVertex.Color
176 Возвращает true
```

<a id="sym-1347702"></a>

## FColorVertexBuffer::Serialize

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 185 · function

```
void FColorVertexBuffer::Serialize(FArchive & Ar,bool bNeedsCPUAccess)
```

AST · строки 185–239

```
187 Записывает в NeedsCPUAccess значение bNeedsCPUAccess
188 Объявляет — FStripDataFlags StripFlags(Ar, 0, FPackageFileVersion::CreateUE4Version(VER_UE4_STATIC_SKELETAL_MESH_SERIALIZATION_FIX));
190 Если (Ar.IsSaving() && NumVertices > 0 && VertexData == NULL)
196   Вызывает UE_LOGF(LogStaticMesh, Warning, "Color vertex buffer being saved with NumVertices=%d Stride=%d VertexData=NULL. This should never happen.", NumVertices, Stride )
199   Объявляет — int32 SerializedStride = 0;
200   Объявляет — int32 SerializedNumVertices = 0;
201   Операция — Ar << SerializedStride << SerializedNumVertices
203 Иначе
205   Вызывает SerializeMetaData(Ar)
207   Если (Ar.IsLoading() && NumVertices > 0)
210     Вызывает AllocateData(bNeedsCPUAccess)
213   Если (!StripFlags.IsAudioVisualDataStripped() || Ar.IsCountingMemory())
215     Если (VertexData != nullptr)
218       Вызывает VertexData->Serialize(Ar)
222   Если (Ar.IsLoading())
224     Если (!StripFlags.IsAudioVisualDataStripped())
226       Если (VertexData != nullptr && VertexData->Num() > 0)
229         Записывает в Data значение VertexData->GetDataPointer()
232     Иначе
235       Записывает в NumVertices значение Stride = 0
```

<a id="sym-1347703"></a>

## FColorVertexBuffer::SerializeMetaData

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 241 · function

```
void FColorVertexBuffer::SerializeMetaData(FArchive & Ar)
```

AST · строки 241–244

```
243 Операция — Ar << Stride << NumVertices
```

<a id="sym-1347704"></a>

## FColorVertexBuffer::SetMetaData

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 246 · function

```
void FColorVertexBuffer::SetMetaData(uint32 InStride,uint32 InNumVertices)
```

AST · строки 246–250

```
248 Записывает в Stride значение InStride
249 Записывает в NumVertices значение InNumVertices
```

<a id="sym-1347705"></a>

## FColorVertexBuffer::ClearMetaData

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 252 · function

```
void FColorVertexBuffer::ClearMetaData()
```

AST · строки 252–255

```
254 Записывает в Stride значение NumVertices = 0
```

<a id="sym-1347706"></a>

## FColorVertexBuffer::ExportText

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 259 · function

```
void FColorVertexBuffer::ExportText(FString & ValueStr) const
```

AST · строки 259–283

```
262 Вызывает check(NumVertices)
264 Обновляет ValueStr операцией += с FString::Printf(TEXT("ColorVertexData(%i)=("), NumVertices)
267 Вызывает ValueStr.Reserve(ValueStr.Len() + NumVertices * 9)
269 Цикл — for(uint32 i = 0; i < NumVertices; ++i)
271   Объявляет — uint32 Raw = VertexColor(i).DWColor();
274   Объявляет — TCHAR ColorString[10];
277   Вызывает FCString::Sprintf(ColorString, TEXT("%.8x,"), Raw)
278   Обновляет ValueStr операцией += с ColorString
282 Записывает в ValueStr[ValueStr.Len() - 1] значение ')'
```

<a id="sym-1347707"></a>

## FColorVertexBuffer::ImportText

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 288 · function

```
void FColorVertexBuffer::ImportText(const TCHAR * SourceText)
```

AST · строки 288–332

```
290 Вызывает check(SourceText)
291 Вызывает check(!VertexData)
293 Объявляет — uint32 VertexCount;
295 Если (FParse::Value(SourceText, TEXT("ColorVertexData("), VertexCount))
297   Цикл с условием — while(*SourceText && *SourceText != TEXT(')'))
299     Операция — ++SourceText
302   Цикл с условием — while(*SourceText && *SourceText != TEXT('('))
304     Операция — ++SourceText
307   Вызывает check(*SourceText == TEXT('('))
308   Операция — ++SourceText
310   Записывает в NumVertices значение VertexCount
311   Вызывает AllocateData(NeedsCPUAccess)
312   Вызывает VertexData->ResizeBuffer(NumVertices)
313   Объявляет — uint8 *Dst = (uint8 *)VertexData->GetDataPointer();
316   Цикл — for( uint32 i = 0; i < NumVertices; ++i)
319     Записывает в *Dst++ значение FParse::HexDigit(SourceText[6]) * 16 + FParse::HexDigit(SourceText[7])
320     Записывает в *Dst++ значение FParse::HexDigit(SourceText[4]) * 16 + FParse::HexDigit(SourceText[5])
321     Записывает в *Dst++ значение FParse::HexDigit(SourceText[2]) * 16 + FParse::HexDigit(SourceText[3])
322     Записывает в *Dst++ значение FParse::HexDigit(SourceText[0]) * 16 + FParse::HexDigit(SourceText[1])
323     Обновляет SourceText операцией += с 9
325   Вызывает check(*(SourceText - 1) == TCHAR(')'))
328   Записывает в Data значение VertexData->GetDataPointer()
330   Вызывает BeginInitResource(this)
```

<a id="sym-1347708"></a>

## FColorVertexBuffer::operator =

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 337 · function

```
void FColorVertexBuffer::operator =(const FColorVertexBuffer & Other)
```

AST · строки 337–342

```
340 Операция — delete VertexData
341 Записывает в VertexData значение NULL
```

<a id="sym-1347709"></a>

## FColorVertexBuffer::GetVertexColors

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 344 · function

```
void FColorVertexBuffer::GetVertexColors(TArray<FColor> & OutColors) const
```

AST · строки 344–352

```
346 Если ( VertexData != NULL && NumVertices > 0 )
348   Вызывает OutColors.SetNumUninitialized( NumVertices )
350   Вызывает FMemory::Memcpy( OutColors.GetData(), VertexData->GetDataPointer(), NumVertices * VertexData->GetStride() )
```

<a id="sym-1347710"></a>

## FColorVertexBuffer::InitFromColorArray

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 355 · function

```
void FColorVertexBuffer::InitFromColorArray(const FColor * InColors,const uint32 Count,const uint32 InStride,bool bNeedsCPUAccess)
```

AST · строки 355–382

```
357 Вызывает check( Count > 0 )
359 Записывает в NumVertices значение Count
360 Записывает в NeedsCPUAccess значение bNeedsCPUAccess
363 Вызывает AllocateData(bNeedsCPUAccess)
367 Вызывает VertexData->ResizeBuffer(Count)
369 Объявляет — const uint8 *Src = (const uint8 *)InColors;
370 Объявляет — FColor *Dst = (FColor *)VertexData->GetDataPointer();
372 Цикл — for( uint32 i = 0; i < Count; ++i)
374   Записывает в *Dst++ значение *(const FColor*)Src
376   Обновляет Src операцией += с InStride
381 Записывает в Data значение VertexData->GetDataPointer()
```

<a id="sym-1347711"></a>

## FColorVertexBuffer::GetAllowCPUAccess

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 384 · function

```
bool FColorVertexBuffer::GetAllowCPUAccess() const
```

AST · строки 384–387

```
386 Возвращает VertexData ? VertexData->GetAllowCPUAccess() : false
```

<a id="sym-1347712"></a>

## FColorVertexBuffer::GetAllocatedSize

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 389 · function

```
uint32 FColorVertexBuffer::GetAllocatedSize() const
```

AST · строки 389–399

```
391 Если (VertexData)
393   Возвращает VertexData->GetResourceSize()
395 Иначе
397   Возвращает 0
```

<a id="sym-1347713"></a>

## FColorVertexBuffer::CreateRHIBuffer

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 401 · function

```
FBufferRHIRef FColorVertexBuffer::CreateRHIBuffer(FRHICommandListBase & RHICmdList)
```

AST · строки 401–404

```
403 Возвращает FRenderResource::CreateRHIBuffer(RHICmdList, VertexData, NumVertices, BUF_Static | BUF_ShaderResource, TEXT("FColorVertexBuffer"))
```

<a id="sym-1347714"></a>

## FColorVertexBuffer::InitRHIForStreaming

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 406 · function

```
void FColorVertexBuffer::InitRHIForStreaming(FRHIBuffer * IntermediateBuffer,FRHIResourceReplaceBatcher & Batcher)
```

AST · строки 406–412

```
408 Если (VertexBufferRHI && IntermediateBuffer)
410   Вызывает Batcher.EnqueueReplace(VertexBufferRHI, IntermediateBuffer)
```

<a id="sym-1347715"></a>

## FColorVertexBuffer::ReleaseRHIForStreaming

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 414 · function

```
void FColorVertexBuffer::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

AST · строки 414–420

```
416 Если (VertexBufferRHI)
418   Вызывает Batcher.EnqueueReplace(VertexBufferRHI, nullptr)
```

<a id="sym-1347716"></a>

## FColorVertexBuffer::InitRHI

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 422 · function

```
void FColorVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 422–436

```
424 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FColorVertexBuffer::InitRHI)
425 Вызывает SCOPED_LOADTIMER(FColorVertexBuffer_InitRHI)
427 Записывает в VertexBufferRHI значение CreateRHIBuffer(RHICmdList)
428 Если (VertexBufferRHI && RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
430   Записывает в ColorComponentsSRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R8G8B8A8))
```

<a id="sym-1347717"></a>

## FColorVertexBuffer::ReleaseRHI

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 438 · function

```
void FColorVertexBuffer::ReleaseRHI()
```

AST · строки 438–442

```
440 Вызывает ColorComponentsSRV.SafeRelease()
441 Вызывает FVertexBuffer::ReleaseRHI()
```

<a id="sym-1347718"></a>

## FColorVertexBuffer::AllocateData

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 444 · function

```
void FColorVertexBuffer::AllocateData(bool bNeedsCPUAccess)
```

AST · строки 444–452

```
447 Вызывает CleanUp()
449 Записывает в VertexData значение new FColorVertexData(bNeedsCPUAccess)
451 Записывает в Stride значение VertexData->GetStride()
```

<a id="sym-1347719"></a>

## FColorVertexBuffer::BindColorVertexBuffer

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 454 · function

```
void FColorVertexBuffer::BindColorVertexBuffer(const FVertexFactory * VertexFactory,FStaticMeshDataType & StaticMeshData) const
```

AST · строки 454–474

```
456 Если (GetNumVertices() == 0)
458   Вызывает BindDefaultColorVertexBuffer(VertexFactory, StaticMeshData, NullBindStride::ZeroForDefaultBufferBind)
459   Завершает вызов без значения
462 Записывает в StaticMeshData.ColorComponentsSRV значение ColorComponentsSRV
463 Записывает в StaticMeshData.ColorIndexMask значение ~0u
466 Записывает в StaticMeshData.ColorComponent значение FVertexStreamComponent( this, 0, // Struct offset to color GetStride(), VET_Color, EVertexStreamUsage::ManualFetch )
```

<a id="sym-1347720"></a>

## FColorVertexBuffer::BindDefaultColorVertexBuffer

Source/Runtime/Engine/Private/Rendering/ColorVertexBuffer.cpp, строка 476 · function

```
void FColorVertexBuffer::BindDefaultColorVertexBuffer(const FVertexFactory * VertexFactory,FStaticMeshDataType & StaticMeshData,NullBindStride BindStride)
```

AST · строки 476–492

```
478 Записывает в StaticMeshData.ColorComponentsSRV значение GNullColorVertexBuffer.VertexBufferSRV
479 Записывает в StaticMeshData.ColorIndexMask значение 0
482 Объявляет — const bool bBindForDrawOverride = BindStride == NullBindStride::FColorSizeForComponentOverride;
484 Записывает в StaticMeshData.ColorComponent значение FVertexStreamComponent( &GNullColorVertexBuffer, 0, // Struct offset to color bBindForDrawOverride ? sizeof(FColor) : 0, //asserted elsewhere VET_Color, bBindForDrawOverride ? (EVertexStreamUsage::ManualFetch | EVertexStreamUsage::Overridden) : (EVertexStreamUsage::ManualFetch) )
```

<a id="sym-1347721"></a>

## FCustomRenderPassBase::FCustomRenderPassBase

Source/Runtime/Engine/Private/Rendering/CustomRenderPass.cpp, строка 7 · function

```
FCustomRenderPassBase::FCustomRenderPassBase(const FString & InDebugName,ERenderMode InRenderMode,ERenderOutput InRenderOutput,const FIntPoint & InRenderTargetSize)
```

AST · строки 7–12

```
8 Инициализирует — : DebugName(InDebugName) , RenderMode(InRenderMode) , RenderOutput(InRenderOutput) , RenderTargetSize(InRenderTargetSize)
12 Пустое тело функции.
```

<a id="sym-1347722"></a>

## FCustomRenderPassBase::BeginPass

Source/Runtime/Engine/Private/Rendering/CustomRenderPass.cpp, строка 14 · function

```
void FCustomRenderPassBase::BeginPass(FRDGBuilder & GraphBuilder)
```

AST · строки 14–29

```
17 Если ((RenderCaptureType == ERenderCaptureType::Capture) || (RenderCaptureType == ERenderCaptureType::BeginCapture))
19   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("BeginCapture"), ERDGPassFlags::NeverCull, [FileName = RenderCaptureFileName](FRHICommandListImmediate& RHICommandListLocal) { IRenderCaptureProvider::Get().BeginCapture(&RHICommandListLocal, IRenderCaptureProvider::ECaptureFlags_Launch, FileName); })
28 Вызывает OnBeginPass(GraphBuilder)
```

<a id="sym-1347723"></a>

## FCustomRenderPassBase::BeginPass::__anon6ec03e370102

Source/Runtime/Engine/Private/Rendering/CustomRenderPass.cpp, строка 23 · function

```
FCustomRenderPassBase::BeginPass::__anon6ec03e370102(FRHICommandListImmediate& RHICommandListLocal)
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — [FileName = RenderCaptureFileName]
24 Вызывает IRenderCaptureProvider::Get().BeginCapture(&RHICommandListLocal, IRenderCaptureProvider::ECaptureFlags_Launch, FileName)
```

<a id="sym-1347724"></a>

## FCustomRenderPassBase::PreRender

Source/Runtime/Engine/Private/Rendering/CustomRenderPass.cpp, строка 31 · function

```
void FCustomRenderPassBase::PreRender(FRDGBuilder & GraphBuilder)
```

Передаёт управление OnPreRender с аргументами GraphBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает OnPreRender(GraphBuilder)
```

<a id="sym-1347725"></a>

## FCustomRenderPassBase::PostRender

Source/Runtime/Engine/Private/Rendering/CustomRenderPass.cpp, строка 36 · function

```
void FCustomRenderPassBase::PostRender(FRDGBuilder & GraphBuilder)
```

Передаёт управление OnPostRender с аргументами GraphBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает OnPostRender(GraphBuilder)
```

<a id="sym-1347726"></a>

## FCustomRenderPassBase::EndPass

Source/Runtime/Engine/Private/Rendering/CustomRenderPass.cpp, строка 41 · function

```
void FCustomRenderPassBase::EndPass(FRDGBuilder & GraphBuilder)
```

AST · строки 41–56

```
43 Вызывает OnEndPass(GraphBuilder)
46 Если ((RenderCaptureType == ERenderCaptureType::Capture) || (RenderCaptureType == ERenderCaptureType::EndCapture))
48   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("EndCapture"), ERDGPassFlags::NeverCull, [](FRHICommandListImmediate& RHICommandListLocal) { IRenderCaptureProvider::Get().EndCapture(&RHICommandListLocal); })
```

<a id="sym-1347727"></a>

## FCustomRenderPassBase::EndPass::__anon6ec03e370202

Source/Runtime/Engine/Private/Rendering/CustomRenderPass.cpp, строка 52 · function

```
FCustomRenderPassBase::EndPass::__anon6ec03e370202(FRHICommandListImmediate& RHICommandListLocal)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — []
53 Вызывает IRenderCaptureProvider::Get().EndCapture(&RHICommandListLocal)
```

<a id="sym-1347728"></a>

## FCustomRenderPassBase::GetSceneCaptureSource

Source/Runtime/Engine/Private/Rendering/CustomRenderPass.cpp, строка 58 · function

```
ESceneCaptureSource FCustomRenderPassBase::GetSceneCaptureSource() const
```

AST · строки 58–76

```
60 Если (RenderOutput == ERenderOutput::SceneDepth)
61   Возвращает SCS_SceneDepth
62 Иначе
62   Если (RenderOutput == ERenderOutput::DeviceDepth)
63     Возвращает SCS_DeviceDepth
64   Иначе
64     Если (RenderOutput == ERenderOutput::SceneColorAndDepth)
65       Возвращает SCS_SceneColorSceneDepth
66     Иначе
66       Если (RenderOutput == ERenderOutput::SceneColorAndAlpha)
67         Возвращает SCS_SceneColorHDR
68       Иначе
68         Если (RenderOutput == ERenderOutput::SceneColorNoAlpha)
69           Возвращает SCS_SceneColorHDRNoAlpha
70         Иначе
70           Если (RenderOutput == ERenderOutput::BaseColor)
71             Возвращает SCS_BaseColor
72           Иначе
72             Если (RenderOutput == ERenderOutput::Normal)
73               Возвращает SCS_Normal
74             Иначе
75               Возвращает SCS_MAX
```

<a id="sym-1347729"></a>

## FCustomRenderPassBase::PerformRenderCapture

Source/Runtime/Engine/Private/Rendering/CustomRenderPass.cpp, строка 78 · function

```
void FCustomRenderPassBase::PerformRenderCapture(ERenderCaptureType InRenderCaptureType,const FString & InFileName)
```

AST · строки 78–87

```
80 Если (!IRenderCaptureProvider::IsAvailable() || (InRenderCaptureType == ERenderCaptureType::NoCapture))
82   Завершает вызов без значения
85 Записывает в RenderCaptureType значение InRenderCaptureType
86 Записывает в RenderCaptureFileName значение InFileName
```

<a id="sym-1347730"></a>

## FCustomRenderPassBase::SetUserData

Source/Runtime/Engine/Private/Rendering/CustomRenderPass.cpp, строка 89 · function

```
void FCustomRenderPassBase::SetUserData(TUniquePtr<ICustomRenderPassUserData> && InUserData)
```

AST · строки 89–92

```
91 Вызывает UserDatas.Add(InUserData->GetTypeName(), MoveTemp(InUserData))
```

<a id="sym-1347731"></a>

## FCustomRenderPassBase::GetUserData

Source/Runtime/Engine/Private/Rendering/CustomRenderPass.cpp, строка 94 · function

```
ICustomRenderPassUserData * FCustomRenderPassBase::GetUserData(const FName & InTypeName) const
```

AST · строки 94–98

```
96 Объявляет — const TUniquePtr<ICustomRenderPassUserData>* Found = UserDatas.Find(InTypeName);
97 Возвращает (Found != nullptr) ? Found->Get() : nullptr
```

<a id="sym-1347732"></a>

## UE::MorphTargetVertexCodec::FDwordBitWriter::FDwordBitWriter

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 31 · function

```
UE::MorphTargetVertexCodec::FDwordBitWriter::FDwordBitWriter(TArray<uint32> & Buffer)
```

AST · строки 31–36

```
31 Инициализирует — : Buffer(Buffer), PendingBits(0ull), NumPendingBits(0)
35 Пустое тело функции.
```

<a id="sym-1347733"></a>

## UE::MorphTargetVertexCodec::FDwordBitWriter::PutBits

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 38 · function

```
void UE::MorphTargetVertexCodec::FDwordBitWriter::PutBits(uint32 Bits,uint32 NumBits)
```

AST · строки 38–50

```
40 Вызывает check(static_cast<uint64>(Bits) < (1ull << NumBits))
41 Обновляет PendingBits операцией |= с static_cast<uint64>(Bits) << NumPendingBits
42 Обновляет NumPendingBits операцией += с NumBits
44 Цикл с условием — while (NumPendingBits >= 32)
46   Вызывает Buffer.Add(static_cast<uint32>(PendingBits))
47   Обновляет PendingBits операцией >>= с 32
48   Обновляет NumPendingBits операцией -= с 32
```

<a id="sym-1347734"></a>

## UE::MorphTargetVertexCodec::FDwordBitWriter::Flush

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 52 · function

```
void UE::MorphTargetVertexCodec::FDwordBitWriter::Flush()
```

AST · строки 52–58

```
54 Если (NumPendingBits > 0)
55   Вызывает Buffer.Add(static_cast<uint32>(PendingBits))
56 Записывает в PendingBits значение 0
57 Записывает в NumPendingBits значение 0
```

<a id="sym-1347735"></a>

## UE::MorphTargetVertexCodec::FDwordViewBitWriter::FDwordViewBitWriter

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 69 · function

```
UE::MorphTargetVertexCodec::FDwordViewBitWriter::FDwordViewBitWriter(TArrayView<uint32> Buffer)
```

AST · строки 69–75

```
69 Инициализирует — : Buffer(Buffer), PendingBits(0ull), NumPendingBits(0), NumElements(0)
74 Пустое тело функции.
```

<a id="sym-1347736"></a>

## UE::MorphTargetVertexCodec::FDwordViewBitWriter::PutBits

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 77 · function

```
void UE::MorphTargetVertexCodec::FDwordViewBitWriter::PutBits(uint32 Bits,uint32 NumBits)
```

AST · строки 77–89

```
79 Вызывает check(static_cast<uint64>(Bits) < (1ull << NumBits))
80 Обновляет PendingBits операцией |= с static_cast<uint64>(Bits) << NumPendingBits
81 Обновляет NumPendingBits операцией += с NumBits
83 Цикл с условием — while (NumPendingBits >= 32)
85   Записывает в Buffer[NumElements++] значение static_cast<uint32>(PendingBits)
86   Обновляет PendingBits операцией >>= с 32
87   Обновляет NumPendingBits операцией -= с 32
```

<a id="sym-1347737"></a>

## UE::MorphTargetVertexCodec::FDwordViewBitWriter::Flush

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 91 · function

```
void UE::MorphTargetVertexCodec::FDwordViewBitWriter::Flush()
```

AST · строки 91–99

```
93 Если (NumPendingBits > 0)
95   Записывает в Buffer[NumElements++] значение (static_cast<uint32>(PendingBits))
97 Записывает в PendingBits значение 0
98 Записывает в NumPendingBits значение 0
```

<a id="sym-1347738"></a>

## UE::MorphTargetVertexCodec::FDwordBitReader::FDwordBitReader

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 112 · function

```
UE::MorphTargetVertexCodec::FDwordBitReader::FDwordBitReader(TConstArrayView<uint32> InBuffer,uint32 InOffset=0)
```

AST · строки 112–116

```
112 Инициализирует — : Buffer(InBuffer), Offset(InOffset)
115 Пустое тело функции.
```

<a id="sym-1347739"></a>

## UE::MorphTargetVertexCodec::FDwordBitReader::GetBits

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 118 · function

```
uint32 UE::MorphTargetVertexCodec::FDwordBitReader::GetBits(uint32 NumBits)
```

AST · строки 118–151

```
120 Вызывает check(NumBits <= 32)
121 Вызывает check(Offset + NumBits <= (Buffer.Num() * 32u))
123 Если (NumBits == 0)
125   Возвращает 0
128 Объявляет — const uint32 BaseIndex = Offset >> 5u;
129 Объявляет — const uint32 BitOffset = Offset & 31u;
132 Обновляет Offset операцией += с NumBits
134 Если ((BitOffset + NumBits) > 32)
136   Объявляет — const uint32 BitMaskLow = ((1 << (32 - BitOffset)) - 1);
137   Объявляет — const uint32 BitMaskHigh = (1 << (NumBits + BitOffset - 32)) - 1;
138   Объявляет — const uint32 BitOffsetLow = BitOffset;
139   Объявляет — const uint32 BitOffsetHigh = 32 - BitOffset;
141   Объявляет — const uint32 Low = ((Buffer[BaseIndex + 0] >> BitOffsetLow) & BitMaskLow);
142   Объявляет — const uint32 High = ((Buffer[BaseIndex + 1] & BitMaskHigh) << BitOffsetHigh);
144   Возвращает Low | High
146 Иначе
148   Объявляет — const uint32 BitMask = (1ull << NumBits) - 1;
149   Возвращает (Buffer[BaseIndex] >> BitOffset) & BitMask
```

<a id="sym-1347740"></a>

## UE::MorphTargetVertexCodec::FDwordBitReader::GetOffset

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 153 · function

```
uint32 UE::MorphTargetVertexCodec::FDwordBitReader::GetOffset() const
```

AST · строки 153–156

```
155 Возвращает Offset
```

<a id="sym-1347741"></a>

## UE::MorphTargetVertexCodec::Encode

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 163 · function

```
void UE::MorphTargetVertexCodec::Encode(TConstArrayView<FMorphTargetDelta> InMorphDeltas,const TBitArray<> * InVertexNeedsTangents,const float InPositionPrecision,const float InTangentZPrecision,TArray<FDeltaBatchHeader> & OutBatchHeaders,TArray<uint32> & OutCompressedVertices)
```

AST · строки 163–320

```
184 Объявляет — const float RcpPositionPrecision = 1.0f / InPositionPrecision;
185 Объявляет — const float RcpTangentZPrecision = 1.0f / InTangentZPrecision;
187 Объявляет — TArray<FQuantizedDelta> QuantizedDeltas;
188 Вызывает QuantizedDeltas.Reserve(InMorphDeltas.Num())
190 Объявляет — bool bVertexIndicesSorted = true;
192 Объявляет — int32 PrevVertexIndex = -1;
193 Цикл — for (int32 DeltaIndex = 0; DeltaIndex < InMorphDeltas.Num(); DeltaIndex++)
195   Объявляет — const FMorphTargetDelta& MorphDelta = InMorphDeltas[DeltaIndex];
196   Объявляет — const FVector3f TangentZDelta = !InVertexNeedsTangents || (InVertexNeedsTangents->IsValidIndex(MorphDelta.SourceIdx) && (*InVertexNeedsTangents)[MorphDelta.SourceIdx]) ? MorphDelta.TangentZDelta : FVector3f::ZeroVector;
199   Если (static_cast<int32>(MorphDelta.SourceIdx) < PrevVertexIndex)
200     Записывает в bVertexIndicesSorted значение false
201   Записывает в PrevVertexIndex значение static_cast<int32>(MorphDelta.SourceIdx)
204   Объявляет — FQuantizedDelta QuantizedDelta;
205   Объявляет — const FVector3f& PositionDelta = MorphDelta.PositionDelta;
206   Записывает в QuantizedDelta.Position.X значение FMath::RoundToInt(FMath::Clamp(PositionDelta.X * RcpPositionPrecision, PositionMinValue, PositionMaxValue))
207   Записывает в QuantizedDelta.Position.Y значение FMath::RoundToInt(FMath::Clamp(PositionDelta.Y * RcpPositionPrecision, PositionMinValue, PositionMaxValue))
208   Записывает в QuantizedDelta.Position.Z значение FMath::RoundToInt(FMath::Clamp(PositionDelta.Z * RcpPositionPrecision, PositionMinValue, PositionMaxValue))
209   Записывает в QuantizedDelta.TangentZ.X значение FMath::RoundToInt(FMath::Clamp(TangentZDelta.X * RcpTangentZPrecision, TangentZMinValue, TangentZMaxValue))
210   Записывает в QuantizedDelta.TangentZ.Y значение FMath::RoundToInt(FMath::Clamp(TangentZDelta.Y * RcpTangentZPrecision, TangentZMinValue, TangentZMaxValue))
211   Записывает в QuantizedDelta.TangentZ.Z значение FMath::RoundToInt(FMath::Clamp(TangentZDelta.Z * RcpTangentZPrecision, TangentZMinValue, TangentZMaxValue))
212   Записывает в QuantizedDelta.Index значение MorphDelta.SourceIdx
214   Если (QuantizedDelta.Position != FIntVector::ZeroValue || QuantizedDelta.TangentZ != FIntVector::ZeroValue)
217     Вызывает QuantizedDeltas.Add(QuantizedDelta)
222 Если (!bVertexIndicesSorted)
224   Вызывает Algo::Sort(QuantizedDeltas, [](const FQuantizedDelta& A, const FQuantizedDelta& B) { return A.Index < B.Index; })
228 Объявляет — const uint32 MorphNumBatches = (QuantizedDeltas.Num() + BatchSize - 1u) / BatchSize;
229 Цикл — for (uint32 BatchIndex = 0; BatchIndex < MorphNumBatches; BatchIndex++)
231   Объявляет — const uint32 BatchFirstElementIndex = BatchIndex * BatchSize;
232   Объявляет — const uint32 NumElements = FMath::Min(BatchSize, QuantizedDeltas.Num() - BatchFirstElementIndex);
235   Объявляет — uint32 IndexMin = MAX_uint32;
236   Объявляет — uint32 IndexMax = MIN_uint32;
237   Объявляет — FIntVector PositionMin = FIntVector(MAX_int32);
238   Объявляет — FIntVector PositionMax = FIntVector(MIN_int32);
239   Объявляет — FIntVector TangentZMin = FIntVector(MAX_int32);
240   Объявляет — FIntVector TangentZMax = FIntVector(MIN_int32);
242   Цикл — for (uint32 LocalElementIndex = 0; LocalElementIndex < NumElements; LocalElementIndex++)
244     Объявляет — const FQuantizedDelta& Delta = QuantizedDeltas[BatchFirstElementIndex + LocalElementIndex];
252     Вызывает check(Delta.Index >= LocalElementIndex)
253     Объявляет — const uint32 AdjustedIndex = Delta.Index - LocalElementIndex;
254     Записывает в IndexMin значение FMath::Min(IndexMin, AdjustedIndex)
255     Записывает в IndexMax значение FMath::Max(IndexMax, AdjustedIndex)
257     Записывает в PositionMin.X значение FMath::Min(PositionMin.X, Delta.Position.X)
258     Записывает в PositionMin.Y значение FMath::Min(PositionMin.Y, Delta.Position.Y)
259     Записывает в PositionMin.Z значение FMath::Min(PositionMin.Z, Delta.Position.Z)
261     Записывает в PositionMax.X значение FMath::Max(PositionMax.X, Delta.Position.X)
262     Записывает в PositionMax.Y значение FMath::Max(PositionMax.Y, Delta.Position.Y)
263     Записывает в PositionMax.Z значение FMath::Max(PositionMax.Z, Delta.Position.Z)
265     Записывает в TangentZMin.X значение FMath::Min(TangentZMin.X, Delta.TangentZ.X)
266     Записывает в TangentZMin.Y значение FMath::Min(TangentZMin.Y, Delta.TangentZ.Y)
267     Записывает в TangentZMin.Z значение FMath::Min(TangentZMin.Z, Delta.TangentZ.Z)
269     Записывает в TangentZMax.X значение FMath::Max(TangentZMax.X, Delta.TangentZ.X)
270     Записывает в TangentZMax.Y значение FMath::Max(TangentZMax.Y, Delta.TangentZ.Y)
271     Записывает в TangentZMax.Z значение FMath::Max(TangentZMax.Z, Delta.TangentZ.Z)
274   Объявляет — const uint32 IndexDelta = IndexMax - IndexMin;
275   Объявляет — const FIntVector PositionDelta = PositionMax - PositionMin;
276   Объявляет — const FIntVector TangentZDelta = TangentZMax - TangentZMin;
277   Объявляет — const bool bBatchHasTangents = TangentZMin != FIntVector::ZeroValue || TangentZMax != FIntVector::ZeroValue;
279   Объявляет — FDeltaBatchHeader& BatchHeader = OutBatchHeaders.AddDefaulted_GetRef();
280   Записывает в BatchHeader.DataOffset значение OutCompressedVertices.Num() * sizeof(uint32)
281   Записывает в BatchHeader.bTangents значение bBatchHasTangents
282   Записывает в BatchHeader.NumElements значение NumElements
283   Записывает в BatchHeader.IndexBits значение FMath::CeilLogTwo(IndexDelta + 1)
284   Записывает в BatchHeader.PositionBits.X значение FMath::CeilLogTwo(static_cast<uint32>(PositionDelta.X) + 1)
285   Записывает в BatchHeader.PositionBits.Y значение FMath::CeilLogTwo(static_cast<uint32>(PositionDelta.Y) + 1)
286   Записывает в BatchHeader.PositionBits.Z значение FMath::CeilLogTwo(static_cast<uint32>(PositionDelta.Z) + 1)
287   Записывает в BatchHeader.TangentZBits.X значение FMath::CeilLogTwo(static_cast<uint32>(TangentZDelta.X) + 1)
288   Записывает в BatchHeader.TangentZBits.Y значение FMath::CeilLogTwo(static_cast<uint32>(TangentZDelta.Y) + 1)
289   Записывает в BatchHeader.TangentZBits.Z значение FMath::CeilLogTwo(static_cast<uint32>(TangentZDelta.Z) + 1)
290   Вызывает check(BatchHeader.IndexBits <= IndexMaxBits)
291   Вызывает check(BatchHeader.PositionBits.X <= PositionMaxBits)
292   Вызывает check(BatchHeader.PositionBits.Y <= PositionMaxBits)
293   Вызывает check(BatchHeader.PositionBits.Z <= PositionMaxBits)
294   Вызывает check(BatchHeader.TangentZBits.X <= TangentZMaxBits)
295   Вызывает check(BatchHeader.TangentZBits.Y <= TangentZMaxBits)
296   Вызывает check(BatchHeader.TangentZBits.Z <= TangentZMaxBits)
297   Записывает в BatchHeader.IndexMin значение IndexMin
298   Записывает в BatchHeader.PositionMin значение PositionMin
299   Записывает в BatchHeader.TangentZMin значение TangentZMin
302   Объявляет — FDwordBitWriter BitWriter(OutCompressedVertices);
303   Цикл — for (uint32 LocalElementIndex = 0; LocalElementIndex < NumElements; LocalElementIndex++)
305     Объявляет — const FQuantizedDelta& Delta = QuantizedDeltas[BatchFirstElementIndex + LocalElementIndex];
306     Объявляет — const uint32 AdjustedIndex = Delta.Index - LocalElementIndex;
307     Вызывает BitWriter.PutBits(AdjustedIndex - IndexMin, BatchHeader.IndexBits)
308     Вызывает BitWriter.PutBits(static_cast<uint32>(Delta.Position.X - PositionMin.X), BatchHeader.PositionBits.X)
309     Вызывает BitWriter.PutBits(static_cast<uint32>(Delta.Position.Y - PositionMin.Y), BatchHeader.PositionBits.Y)
310     Вызывает BitWriter.PutBits(static_cast<uint32>(Delta.Position.Z - PositionMin.Z), BatchHeader.PositionBits.Z)
311     Если (bBatchHasTangents)
313       Вызывает BitWriter.PutBits(static_cast<uint32>(Delta.TangentZ.X - TangentZMin.X), BatchHeader.TangentZBits.X)
314       Вызывает BitWriter.PutBits(static_cast<uint32>(Delta.TangentZ.Y - TangentZMin.Y), BatchHeader.TangentZBits.Y)
315       Вызывает BitWriter.PutBits(static_cast<uint32>(Delta.TangentZ.Z - TangentZMin.Z), BatchHeader.TangentZBits.Z)
318   Вызывает BitWriter.Flush()
```

<a id="sym-1347742"></a>

## UE::MorphTargetVertexCodec::Encode::__anon5fe3dcee0102

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 224 · function

```
UE::MorphTargetVertexCodec::Encode::__anon5fe3dcee0102(const FQuantizedDelta& A, const FQuantizedDelta& B)
```

Лямбда AST · строки 224–224

```
224 Захват лямбды — []
224 Возвращает A.Index < B.Index
```

<a id="sym-1347743"></a>

## UE::MorphTargetVertexCodec::DecodeMorphTargetDelta

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 322 · function

```
FMorphTargetDelta UE::MorphTargetVertexCodec::DecodeMorphTargetDelta(const FDeltaBatchHeader & InHeader,FDwordBitReader & InReader,uint32 InLocalIndex,const float InPositionPrecision,const float InTangentZPrecision)
```

AST · строки 322–346

```
330 Объявляет — FMorphTargetDelta Result;
332 Записывает в Result.SourceIdx значение InReader.GetBits(InHeader.IndexBits) + InHeader.IndexMin + InLocalIndex
334 Записывает в Result.PositionDelta.X значение static_cast<float>(static_cast<int32>(InReader.GetBits(InHeader.PositionBits.X)) + InHeader.PositionMin.X) * InPositionPrecision
335 Записывает в Result.PositionDelta.Y значение static_cast<float>(static_cast<int32>(InReader.GetBits(InHeader.PositionBits.Y)) + InHeader.PositionMin.Y) * InPositionPrecision
336 Записывает в Result.PositionDelta.Z значение static_cast<float>(static_cast<int32>(InReader.GetBits(InHeader.PositionBits.Z)) + InHeader.PositionMin.Z) * InPositionPrecision
338 Если (InHeader.bTangents)
340   Записывает в Result.TangentZDelta.X значение static_cast<float>(static_cast<int32>(InReader.GetBits(InHeader.TangentZBits.X)) + InHeader.TangentZMin.X) * InTangentZPrecision
341   Записывает в Result.TangentZDelta.Y значение static_cast<float>(static_cast<int32>(InReader.GetBits(InHeader.TangentZBits.Y)) + InHeader.TangentZMin.Y) * InTangentZPrecision
342   Записывает в Result.TangentZDelta.Z значение static_cast<float>(static_cast<int32>(InReader.GetBits(InHeader.TangentZBits.Z)) + InHeader.TangentZMin.Z) * InTangentZPrecision
345 Возвращает Result
```

<a id="sym-1347744"></a>

## UE::MorphTargetVertexCodec::Decode

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 349 · function

```
void UE::MorphTargetVertexCodec::Decode(TConstArrayView<FDeltaBatchHeader> InBatchHeaders,TConstArrayView<uint32> InCompressedVertices,const float InPositionPrecision,const float InTangentZPrecision,TArray<FMorphTargetDelta> & OutMorphDeltas)
```

AST · строки 349–375

```
358 Объявляет — int32 NumDeltas = 0;
359 Перебор — for (const FDeltaBatchHeader& Header: InBatchHeaders)
361   Обновляет NumDeltas операцией += с static_cast<int32>(Header.NumElements)
364 Вызывает OutMorphDeltas.Reset(NumDeltas)
366 Объявляет — FDwordBitReader Reader(InCompressedVertices);
368 Перебор — for (const FDeltaBatchHeader& Header: InBatchHeaders)
370   Цикл — for (uint32 ElementIndex = 0; ElementIndex < Header.NumElements; ElementIndex++)
372     Вызывает OutMorphDeltas.Add(DecodeMorphTargetDelta(Header, Reader, ElementIndex, InPositionPrecision, InTangentZPrecision))
```

<a id="sym-1347745"></a>

## UE::MorphTargetVertexCodec::IterativeDecode

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 378 · function

```
bool UE::MorphTargetVertexCodec::IterativeDecode(uint64 & InOutNextItemToken,TConstArrayView<FDeltaBatchHeader> InBatchHeaders,TConstArrayView<uint32> InCompressedVertices,const float InPositionPrecision,const float InTangentZPrecision,FMorphTargetDelta & OutMorphTargetDelta)
```

AST · строки 378–431

```
389 Объявляет — static constexpr uint64 EndOfStreamToken = 0xEFFFFFFFFFFFFFFFull;
392 Если (InOutNextItemToken == EndOfStreamToken)
394   Возвращает false
398 Объявляет — uint32 HeaderIndex = static_cast<uint32>(InOutNextItemToken) >> BatchSizeBits;
399 Объявляет — uint32 ElementIndex = InOutNextItemToken & (BatchSize - 1);
400 Объявляет — uint32 DataOffset = InOutNextItemToken >> 32;
403 Вызывает checkSlow(DataOffset <= static_cast<uint32>(InCompressedVertices.Num() * 32))
404 Вызывает checkSlow(HeaderIndex < static_cast<uint32>(InBatchHeaders.Num()))
406 Объявляет — const FDeltaBatchHeader& BatchHeader = InBatchHeaders[HeaderIndex];
407 Вызывает checkSlow(ElementIndex < BatchHeader.NumElements)
409 Объявляет — FDwordBitReader Reader(InCompressedVertices, DataOffset);
410 Записывает в OutMorphTargetDelta значение DecodeMorphTargetDelta(BatchHeader, Reader, ElementIndex, InPositionPrecision, InTangentZPrecision)
412 Записывает в DataOffset значение Reader.GetOffset()
414 Операция — ElementIndex++
415 Если (ElementIndex == BatchHeader.NumElements)
417   Записывает в ElementIndex значение 0
418   Операция — HeaderIndex++
421 Если (HeaderIndex == InBatchHeaders.Num())
423   Записывает в InOutNextItemToken значение EndOfStreamToken
425 Иначе
427   Записывает в InOutNextItemToken значение (static_cast<uint64>(DataOffset) << 32) | (static_cast<uint64>(HeaderIndex) << BatchSizeBits) | ElementIndex
430 Возвращает true
```

<a id="sym-1347746"></a>

## UE::MorphTargetVertexCodec::WriteHeader

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 434 · function

```
void UE::MorphTargetVertexCodec::WriteHeader(const FDeltaBatchHeader & InBatchHeader,TArrayView<uint32> OutData)
```

AST · строки 434–458

```
436 Объявляет — FDwordViewBitWriter BitWriter(OutData);
438 Вызывает BitWriter.PutBits(InBatchHeader.DataOffset, 32)
439 Вызывает BitWriter.PutBits(InBatchHeader.IndexBits, 5)
440 Вызывает BitWriter.PutBits(InBatchHeader.PositionBits.X, 5)
441 Вызывает BitWriter.PutBits(InBatchHeader.PositionBits.Y, 5)
442 Вызывает BitWriter.PutBits(InBatchHeader.PositionBits.Z, 5)
443 Вызывает BitWriter.PutBits(InBatchHeader.bTangents, 1)
444 Вызывает BitWriter.PutBits(InBatchHeader.NumElements, 11)
445 Вызывает BitWriter.PutBits(InBatchHeader.IndexMin, 32)
446 Вызывает BitWriter.PutBits(InBatchHeader.PositionMin.X, 32)
447 Вызывает BitWriter.PutBits(InBatchHeader.PositionMin.Y, 32)
448 Вызывает BitWriter.PutBits(InBatchHeader.PositionMin.Z, 32)
449 Вызывает BitWriter.PutBits(InBatchHeader.TangentZBits.X, 5)
450 Вызывает BitWriter.PutBits(InBatchHeader.TangentZBits.Y, 5)
451 Вызывает BitWriter.PutBits(InBatchHeader.TangentZBits.Z, 5)
452 Вызывает BitWriter.PutBits(0, 17)
453 Вызывает BitWriter.PutBits(InBatchHeader.TangentZMin.X, 32)
454 Вызывает BitWriter.PutBits(InBatchHeader.TangentZMin.Y, 32)
455 Вызывает BitWriter.PutBits(InBatchHeader.TangentZMin.Z, 32)
457 Вызывает BitWriter.Flush()
```

<a id="sym-1347747"></a>

## UE::MorphTargetVertexCodec::ReadHeader

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 460 · function

```
void UE::MorphTargetVertexCodec::ReadHeader(FDeltaBatchHeader & OutBatchHeader,TConstArrayView<uint32> InData)
```

AST · строки 460–482

```
462 Объявляет — FDwordBitReader BitReader(InData);
464 Записывает в OutBatchHeader.DataOffset значение BitReader.GetBits(32)
465 Записывает в OutBatchHeader.IndexBits значение BitReader.GetBits(5)
466 Записывает в OutBatchHeader.PositionBits.X значение BitReader.GetBits(5)
467 Записывает в OutBatchHeader.PositionBits.Y значение BitReader.GetBits(5)
468 Записывает в OutBatchHeader.PositionBits.Z значение BitReader.GetBits(5)
469 Записывает в OutBatchHeader.bTangents значение static_cast<bool>(BitReader.GetBits(1))
470 Записывает в OutBatchHeader.NumElements значение BitReader.GetBits(11)
471 Записывает в OutBatchHeader.IndexMin значение BitReader.GetBits(32)
472 Записывает в OutBatchHeader.PositionMin.X значение BitReader.GetBits(32)
473 Записывает в OutBatchHeader.PositionMin.Y значение BitReader.GetBits(32)
474 Записывает в OutBatchHeader.PositionMin.Z значение BitReader.GetBits(32)
475 Записывает в OutBatchHeader.TangentZBits.X значение BitReader.GetBits(5)
476 Записывает в OutBatchHeader.TangentZBits.Y значение BitReader.GetBits(5)
477 Записывает в OutBatchHeader.TangentZBits.Z значение BitReader.GetBits(5)
478 Вызывает BitReader.GetBits(17)
479 Записывает в OutBatchHeader.TangentZMin.X значение BitReader.GetBits(32)
480 Записывает в OutBatchHeader.TangentZMin.Y значение BitReader.GetBits(32)
481 Записывает в OutBatchHeader.TangentZMin.Z значение BitReader.GetBits(32)
```

<a id="sym-1347748"></a>

## UE::MorphTargetVertexCodec::WriteQuantizedDeltas

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 484 · function

```
void UE::MorphTargetVertexCodec::WriteQuantizedDeltas(TConstArrayView<FQuantizedDelta> InQuantizedDeltas,const FDeltaBatchHeader & InBatchHeader,TArrayView<uint32> OutData)
```

AST · строки 484–512

```
489 Объявляет — FDwordViewBitWriter BitWriter(OutData);
491 Объявляет — const int32 NumElements = static_cast<int32>(InBatchHeader.NumElements);
493 Вызывает check(NumElements <= InQuantizedDeltas.Num())
494 Цикл — for (int32 LocalElementIndex = 0; LocalElementIndex < NumElements; ++LocalElementIndex)
496   Объявляет — const FQuantizedDelta& Delta = InQuantizedDeltas[LocalElementIndex];
498   Вызывает BitWriter.PutBits(Delta.Index - LocalElementIndex - InBatchHeader.IndexMin, InBatchHeader.IndexBits)
499   Вызывает BitWriter.PutBits(uint32(Delta.Position.X - InBatchHeader.PositionMin.X), InBatchHeader.PositionBits.X)
500   Вызывает BitWriter.PutBits(uint32(Delta.Position.Y - InBatchHeader.PositionMin.Y), InBatchHeader.PositionBits.Y)
501   Вызывает BitWriter.PutBits(uint32(Delta.Position.Z - InBatchHeader.PositionMin.Z), InBatchHeader.PositionBits.Z)
503   Если (InBatchHeader.bTangents)
505     Вызывает BitWriter.PutBits(uint32(Delta.TangentZ.X - InBatchHeader.TangentZMin.X), InBatchHeader.TangentZBits.X)
506     Вызывает BitWriter.PutBits(uint32(Delta.TangentZ.Y - InBatchHeader.TangentZMin.Y), InBatchHeader.TangentZBits.Y)
507     Вызывает BitWriter.PutBits(uint32(Delta.TangentZ.Z - InBatchHeader.TangentZMin.Z), InBatchHeader.TangentZBits.Z)
511 Вызывает BitWriter.Flush()
```

<a id="sym-1347749"></a>

## UE::MorphTargetVertexCodec::ReadQuantizedDeltas

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 514 · function

```
void UE::MorphTargetVertexCodec::ReadQuantizedDeltas(TArrayView<FQuantizedDelta> OutQuantizedDeltas,const FDeltaBatchHeader & InBatchHeader,TConstArrayView<uint32> InData)
```

AST с фрагментами · строки 514–542

```
519 Вызывает check(OutQuantizedDeltas.Num() >= (int32)InBatchHeader.NumElements)
521 Объявляет — FDwordBitReader BitReader(InData);
523 Объявляет — const int32 NumBatchElems = (int32)InBatchHeader.NumElements;
524 Цикл — for (int32 LocalElementIndex = 0; LocalElementIndex < NumBatchElems; ++LocalElementIndex)
526   Объявляет — FQuantizedDelta& QuantizedDelta = OutQuantizedDeltas[LocalElementIndex];
528   Записывает в QuantizedDelta.Index значение BitReader.GetBits(InBatchHeader.IndexBits) + LocalElementIndex + InBatchHeader.IndexMin
529   Записывает в QuantizedDelta.Position.X значение BitReader.GetBits(InBatchHeader.PositionBits.X) + InBatchHeader.PositionMin.X
530   Записывает в QuantizedDelta.Position.Y значение BitReader.GetBits(InBatchHeader.PositionBits.Y) + InBatchHeader.PositionMin.Y
531   Записывает в QuantizedDelta.Position.Z значение BitReader.GetBits(InBatchHeader.PositionBits.Z) + InBatchHeader.PositionMin.Z
533   Если (InBatchHeader.bTangents)
535     Записывает в QuantizedDelta.TangentZ.X значение BitReader.GetBits(InBatchHeader.TangentZBits.X) + InBatchHeader.TangentZMin.X
536     Записывает в QuantizedDelta.TangentZ.Y значение BitReader.GetBits(InBatchHeader.TangentZBits.Y) + InBatchHeader.TangentZMin.Y
537     Записывает в QuantizedDelta.TangentZ.Z значение BitReader.GetBits(InBatchHeader.TangentZBits.Z) + InBatchHeader.TangentZMin.Z
540   Записывает в OutQuantizedDeltas[LocalElementIndex] значение QuantizedDelta
```

<a id="sym-1347750"></a>

## UE::MorphTargetVertexCodec::CalculateBatchDwords

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 544 · function

```
uint32 UE::MorphTargetVertexCodec::CalculateBatchDwords(const FDeltaBatchHeader & InBatchHeader)
```

AST · строки 544–551

```
546 Объявляет — const uint32 ElementSize = InBatchHeader.IndexBits + InBatchHeader.PositionBits.X + InBatchHeader.PositionBits.Y + InBatchHeader.PositionBits.Z + (InBatchHeader.bTangents ? InBatchHeader.TangentZBits.X + InBatchHeader.TangentZBits.Y + InBatchHeader.TangentZBits.Z : 0);
550 Возвращает FMath::DivideAndRoundUp(ElementSize * InBatchHeader.NumElements, 32u)
```

<a id="sym-1347751"></a>

## UE::MorphTargetVertexCodec::QuantizeDelta

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 553 · function

```
void UE::MorphTargetVertexCodec::QuantizeDelta(const FMorphTargetDelta & InDelta,const bool bInNeedsTangent,FQuantizedDelta & OutQuantizedDelta,const float InPositionPrecision,const float InTangentZPrecision)
```

AST · строки 553–574

```
560 Объявляет — const float RcpPositionPrecision = 1.0f / InPositionPrecision;
561 Объявляет — const float RcpTangentZPrecision = 1.0f / InTangentZPrecision;
563 Объявляет — const FVector3f& PositionDelta = InDelta.PositionDelta;
564 Записывает в OutQuantizedDelta.Position.X значение FMath::RoundToInt(FMath::Clamp(PositionDelta.X * RcpPositionPrecision, PositionMinValue, PositionMaxValue))
565 Записывает в OutQuantizedDelta.Position.Y значение FMath::RoundToInt(FMath::Clamp(PositionDelta.Y * RcpPositionPrecision, PositionMinValue, PositionMaxValue))
566 Записывает в OutQuantizedDelta.Position.Z значение FMath::RoundToInt(FMath::Clamp(PositionDelta.Z * RcpPositionPrecision, PositionMinValue, PositionMaxValue))
568 Объявляет — const FVector3f TangentZDelta = bInNeedsTangent ? InDelta.TangentZDelta : FVector3f::ZeroVector;
569 Записывает в OutQuantizedDelta.TangentZ.X значение FMath::RoundToInt(FMath::Clamp(TangentZDelta.X * RcpTangentZPrecision, TangentZMinValue, TangentZMaxValue))
570 Записывает в OutQuantizedDelta.TangentZ.Y значение FMath::RoundToInt(FMath::Clamp(TangentZDelta.Y * RcpTangentZPrecision, TangentZMinValue, TangentZMaxValue))
571 Записывает в OutQuantizedDelta.TangentZ.Z значение FMath::RoundToInt(FMath::Clamp(TangentZDelta.Z * RcpTangentZPrecision, TangentZMinValue, TangentZMaxValue))
573 Записывает в OutQuantizedDelta.Index значение InDelta.SourceIdx
```

<a id="sym-1347752"></a>

## UE::MorphTargetVertexCodec::DequantizeDelta

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexCodec.cpp, строка 576 · function

```
void UE::MorphTargetVertexCodec::DequantizeDelta(FMorphTargetDelta & OutDelta,const bool bInNeedsTangent,const FQuantizedDelta & InQuantizedDelta,const float InPositionPrecision,const float InTangentZPrecision)
```

AST · строки 576–598

```
583 Записывает в OutDelta.SourceIdx значение InQuantizedDelta.Index
584 Записывает в OutDelta.PositionDelta.X значение InQuantizedDelta.Position.X * InPositionPrecision
585 Записывает в OutDelta.PositionDelta.Y значение InQuantizedDelta.Position.Y * InPositionPrecision
586 Записывает в OutDelta.PositionDelta.Z значение InQuantizedDelta.Position.Z * InPositionPrecision
588 Если (bInNeedsTangent)
590   Записывает в OutDelta.TangentZDelta.X значение InQuantizedDelta.TangentZ.X * InTangentZPrecision
591   Записывает в OutDelta.TangentZDelta.Y значение InQuantizedDelta.TangentZ.Y * InTangentZPrecision
592   Записывает в OutDelta.TangentZDelta.Z значение InQuantizedDelta.TangentZ.Z * InTangentZPrecision
594 Иначе
596   Записывает в OutDelta.TangentZDelta значение FVector3f::ZeroVector
```

<a id="sym-1347753"></a>

## FMorphTargetVertexInfoBuffers::FMorphTargetVertexInfoBuffers

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexInfoBuffers.cpp, строка 13 · prototype

```
FMorphTargetVertexInfoBuffers::FMorphTargetVertexInfoBuffers()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1347754"></a>

## FMorphTargetVertexInfoBuffers::~FMorphTargetVertexInfoBuffers

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexInfoBuffers.cpp, строка 14 · prototype

```
FMorphTargetVertexInfoBuffers::~FMorphTargetVertexInfoBuffers()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1347755"></a>

## FMorphTargetVertexInfoBuffers::InitRHI

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexInfoBuffers.cpp, строка 16 · function

```
void FMorphTargetVertexInfoBuffers::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 16–43

```
18 Вызывает SCOPED_LOADTIMER(FFMorphTargetVertexInfoBuffers_InitRHI)
20 Вызывает check(NumTotalBatches > 0)
21 Вызывает check(!bRHIInitialized)
23 Объявляет — const static FLazyName ClassName(TEXT("FMorphTargetVertexInfoBuffers"));
25 Объявляет — const FRHIBufferCreateDesc Desc = FRHIBufferCreateDesc::CreateStructured<uint32>(TEXT("MorphData"), MorphData.Num()) .AddUsage(BUF_Static | BUF_ByteAddressBuffer | BUF_ShaderResource) .SetInitialState(ERHIAccess::SRVMask) .SetClassName(ClassName) .SetOwnerName(GetOwnerName()) .SetInitActionResourceArray(&MorphData);
33 Записывает в MorphDataBuffer значение RHICmdList.CreateBuffer(Desc)
34 Записывает в MorphDataSRV значение RHICmdList.CreateShaderResourceView(MorphDataBuffer, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(MorphDataBuffer))
36 Если (bEmptyMorphCPUDataOnInitRHI)
38   Вызывает MorphData.Empty()
39   Записывает в bIsMorphCPUDataValid значение false
42 Записывает в bRHIInitialized значение true
```

<a id="sym-1347756"></a>

## FMorphTargetVertexInfoBuffers::ReleaseRHI

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexInfoBuffers.cpp, строка 45 · function

```
void FMorphTargetVertexInfoBuffers::ReleaseRHI()
```

AST · строки 45–50

```
47 Вызывает MorphDataBuffer.SafeRelease()
48 Вызывает MorphDataSRV.SafeRelease()
49 Записывает в bRHIInitialized значение false
```

<a id="sym-1347757"></a>

## FMorphTargetVertexInfoBuffers::GetMaximumThreadGroupSize

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexInfoBuffers.cpp, строка 52 · function

```
uint32 FMorphTargetVertexInfoBuffers::GetMaximumThreadGroupSize()
```

AST · строки 52–57

```
55 Объявляет — uint64 MaximumThreadGroupSize = uint64(GMaxComputeDispatchDimension) * 32ull;
56 Возвращает uint32(FMath::Min<uint64>(MaximumThreadGroupSize, UINT32_MAX))
```

<a id="sym-1347758"></a>

## FMorphTargetVertexInfoBuffers::ResetCPUData

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexInfoBuffers.cpp, строка 59 · function

```
void FMorphTargetVertexInfoBuffers::ResetCPUData()
```

AST · строки 59–71

```
61 Вызывает MorphData.Empty()
62 Вызывает MaximumValuePerMorph.Empty()
63 Вызывает MinimumValuePerMorph.Empty()
64 Вызывает BatchStartOffsetPerMorph.Empty()
65 Вызывает BatchesPerMorph.Empty()
66 Записывает в NumTotalBatches значение 0
67 Записывает в PositionPrecision значение 0.0f
68 Записывает в TangentZPrecision значение 0.0f
69 Записывает в bResourcesInitialized значение false
70 Записывает в bIsMorphCPUDataValid значение false
```

<a id="sym-1347759"></a>

## FMorphTargetVertexInfoBuffers::ValidateVertexBuffers

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexInfoBuffers.cpp, строка 73 · function

```
void FMorphTargetVertexInfoBuffers::ValidateVertexBuffers(bool bMorphTargetsShouldBeValid)
```

AST · строки 73–93

```
75 Ветка препроцессора — #if DO_CHECK
76   Вызывает check(BatchesPerMorph.Num() == BatchStartOffsetPerMorph.Num())
77   Вызывает check(BatchesPerMorph.Num() == MaximumValuePerMorph.Num())
78   Вызывает check(BatchesPerMorph.Num() == MinimumValuePerMorph.Num())
80   Если (bMorphTargetsShouldBeValid)
82     Если (NumTotalBatches > 0)
84       Вызывает check(MorphData.Num() > 0)
86     Иначе
88       Вызывает check(MorphData.Num() == 0)
```

<a id="sym-1347760"></a>

## FMorphTargetVertexInfoBuffers::Serialize

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexInfoBuffers.cpp, строка 95 · function

```
void FMorphTargetVertexInfoBuffers::Serialize(FArchive & Ar)
```

AST · строки 95–124

```
97 Если (Ar.IsSaving())
99   Вызывает check(bResourcesInitialized)
100   Вызывает check(bIsMorphCPUDataValid)
101   Вызывает ValidateVertexBuffers(true)
103 Иначе
103   Если (Ar.IsLoading())
105     Вызывает ResetCPUData()
108 Операция — Ar << MorphData << MinimumValuePerMorph << MaximumValuePerMorph << BatchStartOffsetPerMorph << BatchesPerMorph << NumTotalBatches << PositionPrecision << TangentZPrecision
117 Если (Ar.IsLoading())
119   Записывает в bRHIInitialized значение false
120   Записывает в bIsMorphCPUDataValid значение true
121   Записывает в bResourcesInitialized значение true
122   Вызывает ValidateVertexBuffers(true)
```

<a id="sym-1347761"></a>

## operator <<

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexInfoBuffers.cpp, строка 126 · function

```
FArchive & operator <<(FArchive & Ar,FMorphTargetVertexInfoBuffers & MorphTargetVertexInfoBuffers)
```

Границы Ctags · строки 126–130

```
128 Вызывает MorphTargetVertexInfoBuffers.Serialize(Ar)
129 Возвращает Ar
```

<a id="sym-1347762"></a>

## FMorphTargetVertexInfoBuffers::InitMorphResources

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexInfoBuffers.cpp, строка 132 · function

```
void FMorphTargetVertexInfoBuffers::InitMorphResources(EShaderPlatform ShaderPlatform,const TArray<FSkelMeshRenderSection> & RenderSections,const TArray<UMorphTarget * > & MorphTargets,int32 NumVertices,int32 LODIndex,float TargetPositionErrorTolerance)
```

AST · строки 132–166

```
134 Вызывает check(!IsRHIInitialized())
135 Вызывает check(!IsMorphResourcesInitialized())
136 Вызывает check(!IsMorphCPUDataValid())
138 Записывает в bResourcesInitialized значение true
141 Если (!IsPlatformShaderSupported(ShaderPlatform) || MorphTargets.Num() == 0)
143   Завершает вызов без значения
146 Записывает в bIsMorphCPUDataValid значение true
148 Объявляет — TArray<const FMorphTargetLODModel*> MorphTargetLODs;
149 Вызывает MorphTargetLODs.Reserve(MorphTargets.Num())
151 Объявляет — TBitArray UsesBuiltinMorphTargetCompression;
152 Вызывает UsesBuiltinMorphTargetCompression.Reserve(MorphTargets.Num())
154 Перебор — for (UMorphTarget* MorphTarget : MorphTargets)
156   Объявляет — TArray<FMorphTargetLODModel>& MorphLODModels = MorphTarget->GetMorphLODModels();
158   Объявляет — const FMorphTargetLODModel* MorphTargetLOD = MorphLODModels.IsValidIndex(LODIndex) ? &MorphLODModels[LODIndex] : nullptr;
159   Вызывает MorphTargetLODs.Add(MorphTargetLOD)
160   Вызывает UsesBuiltinMorphTargetCompression.Add(MorphTarget->UsesBuiltinMorphTargetCompression())
163 Вызывает Compress(RenderSections, MorphTargetLODs, UsesBuiltinMorphTargetCompression, NumVertices, TargetPositionErrorTolerance)
165 Вызывает ValidateVertexBuffers(true)
```

<a id="sym-1347763"></a>

## FMorphTargetVertexInfoBuffers::InitMorphResourcesStreaming

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexInfoBuffers.cpp, строка 168 · function

```
void FMorphTargetVertexInfoBuffers::InitMorphResourcesStreaming(EShaderPlatform ShaderPlatform,const TArray<FSkelMeshRenderSection> & RenderSections,TConstArrayView<const FMorphTargetLODModel * > MorphTargets,int32 NumVertices,float TargetPositionErrorTolerance)
```

AST · строки 168–185

```
170 Вызывает ResetCPUData()
173 Если (!IsPlatformShaderSupported(ShaderPlatform) || MorphTargets.Num() == 0)
175   Завершает вызов без значения
178 Объявляет — const TBitArray UsesBuiltinMorphTargetCompression(true, MorphTargets.Num());
179 Вызывает Compress(RenderSections, MorphTargets, UsesBuiltinMorphTargetCompression, NumVertices, TargetPositionErrorTolerance)
181 Записывает в bRHIInitialized значение false
182 Записывает в bIsMorphCPUDataValid значение true
183 Записывает в bResourcesInitialized значение true
184 Вызывает ValidateVertexBuffers(true)
```

<a id="sym-1347764"></a>

## FMorphTargetVertexInfoBuffers::InitMorphResourcesStreaming

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexInfoBuffers.cpp, строка 188 · function

```
void FMorphTargetVertexInfoBuffers::InitMorphResourcesStreaming(EShaderPlatform ShaderPlatform,TConstArrayView<const FMorphTargetCompressedLODModel * > InCompressedMorphTargets,TConstArrayView<FVector4f> InMinimumValuePerMorph,TConstArrayView<FVector4f> InMaximumValuePerMorph)
```

AST · строки 188–208

```
194 Вызывает ResetCPUData()
197 Если (!IsPlatformShaderSupported(ShaderPlatform) || InCompressedMorphTargets.Num() == 0)
199   Завершает вызов без значения
202 Вызывает InitDataFromCompressedMorphs(InCompressedMorphTargets, InMinimumValuePerMorph, InMaximumValuePerMorph)
204 Записывает в bRHIInitialized значение false
205 Записывает в bIsMorphCPUDataValid значение true
206 Записывает в bResourcesInitialized значение true
207 Вызывает ValidateVertexBuffers(true)
```

<a id="sym-1347765"></a>

## FMorphTargetVertexInfoBuffers::InitDataFromCompressedMorphs

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexInfoBuffers.cpp, строка 210 · function

```
void FMorphTargetVertexInfoBuffers::InitDataFromCompressedMorphs(TConstArrayView<const FMorphTargetCompressedLODModel * > InCompressedMorphTargets,TConstArrayView<FVector4f> InMinimumValuePerMorph,TConstArrayView<FVector4f> InMaximumValuePerMorph)
```

AST · строки 210–335

```
217 Записывает в PositionPrecision значение 0.0f
218 Записывает в TangentZPrecision значение 0.0f
220 Объявляет — int32 MorphIndex = 0;
221 Цикл — for (; MorphIndex < InCompressedMorphTargets.Num(); ++MorphIndex)
223   Объявляет — const FMorphTargetCompressedLODModel* CompressedMorph = InCompressedMorphTargets[MorphIndex];
224   Если (CompressedMorph)
226     Записывает в PositionPrecision значение CompressedMorph->PositionPrecision
227     Записывает в TangentZPrecision значение CompressedMorph->TangentPrecision
228     Выходит из ближайшего цикла или switch — break;
232 Ветка препроцессора — #if DO_CHECK
233   Цикл — for (; MorphIndex < InCompressedMorphTargets.Num(); ++MorphIndex)
235     Объявляет — const FMorphTargetCompressedLODModel* CompressedMorph = InCompressedMorphTargets[MorphIndex];
236     Если (CompressedMorph)
238       Вызывает check(PositionPrecision == CompressedMorph->PositionPrecision)
239       Вызывает check(TangentZPrecision == CompressedMorph->TangentPrecision)
245 Вызывает BatchStartOffsetPerMorph.Empty(InCompressedMorphTargets.Num())
246 Вызывает BatchesPerMorph.Empty(InCompressedMorphTargets.Num())
247 Вызывает MaximumValuePerMorph.Empty(InCompressedMorphTargets.Num())
248 Вызывает MinimumValuePerMorph.Empty(InCompressedMorphTargets.Num())
250 Вызывает check(InMaximumValuePerMorph.Num() == InCompressedMorphTargets.Num())
251 Вызывает check(InMinimumValuePerMorph.Num() == InCompressedMorphTargets.Num())
254 Объявляет — int32 TotalDataSizeInDwords = 0;
255 Записывает в NumTotalBatches значение 0
257 Объявляет — int32 CurrentMorphBatchStartOffsetInBatches = 0;
258 Цикл — for (int32 MorphIndex = 0; MorphIndex < InCompressedMorphTargets.Num(); ++MorphIndex)
260   Объявляет — using namespace UE::MorphTargetVertexCodec;
262   Объявляет — const FMorphTargetCompressedLODModel* CompressedMorph = InCompressedMorphTargets[MorphIndex];
264   Если (CompressedMorph)
266     Объявляет — const int32 MorphTargetNumBatches = CompressedMorph->PackedDeltaHeaders.Num();
268     Вызывает BatchesPerMorph.Add(MorphTargetNumBatches)
269     Вызывает BatchStartOffsetPerMorph.Add(CurrentMorphBatchStartOffsetInBatches)
270     Вызывает MinimumValuePerMorph.Add(InMinimumValuePerMorph[MorphIndex])
271     Вызывает MaximumValuePerMorph.Add(InMaximumValuePerMorph[MorphIndex])
273     Обновляет CurrentMorphBatchStartOffsetInBatches операцией += с MorphTargetNumBatches
275     Обновляет NumTotalBatches операцией += с MorphTargetNumBatches
276     Обновляет TotalDataSizeInDwords операцией += с MorphTargetNumBatches * UE::MorphTargetVertexCodec::NumBatchHeaderDwords + CompressedMorph->PackedDeltaData.Num()
280     Операция — static_assert(sizeof(decltype(CompressedMorph->PackedDeltaData)::ElementType) == sizeof(uint32));
282   Иначе
284     Вызывает BatchesPerMorph.Add(0)
285     Вызывает BatchStartOffsetPerMorph.Add(CurrentMorphBatchStartOffsetInBatches)
286     Вызывает MinimumValuePerMorph.Add(FVector4f(0.0f, 0.0f, 0.0f, 0.0f))
287     Вызывает MaximumValuePerMorph.Add(FVector4f(0.0f, 0.0f, 0.0f, 0.0f))
292 Вызывает MorphData.Empty(TotalDataSizeInDwords > 0 ? TotalDataSizeInDwords + 3 : 0)
295 Объявляет — int32 AccumulatedDataOffsetFixupInBytes = NumTotalBatches * UE::MorphTargetVertexCodec::NumBatchHeaderDwords * sizeof(uint32);
296 Перебор — for (const FMorphTargetCompressedLODModel* CompressedMorph : InCompressedMorphTargets)
298   Объявляет — using namespace UE::MorphTargetVertexCodec;
300   Если (CompressedMorph)
302     Перебор — for (const FDeltaBatchHeader& BatchHeader : CompressedMorph->PackedDeltaHeaders)
304       Объявляет — TStaticArray<uint32, NumBatchHeaderDwords> HeaderData;
305       Вызывает WriteHeader(BatchHeader, HeaderData)
309       Обновляет HeaderData[0] операцией += с AccumulatedDataOffsetFixupInBytes
310       Вызывает MorphData.Append(HeaderData)
313     Обновляет AccumulatedDataOffsetFixupInBytes операцией += с CompressedMorph->PackedDeltaData.NumBytes()
318 Перебор — for (const FMorphTargetCompressedLODModel* CompressedMorph : InCompressedMorphTargets)
320   Если (CompressedMorph)
322     Вызывает MorphData.Append(CompressedMorph->PackedDeltaData)
326 Вызывает check(TotalDataSizeInDwords == MorphData.Num())
328 Если (MorphData.Num() > 0)
331   Вызывает MorphData.Add(0u)
332   Вызывает MorphData.Add(0u)
333   Вызывает MorphData.Add(0u)
```

<a id="sym-1347766"></a>

## FMorphTargetVertexInfoBuffers::Compress

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexInfoBuffers.cpp, строка 338 · function

```
void FMorphTargetVertexInfoBuffers::Compress(const TArray<FSkelMeshRenderSection> & RenderSections,TConstArrayView<const FMorphTargetLODModel * > MorphTargets,const TBitArray<> & UsesBuiltinMorphTargetCompression,int32 NumVertices,float TargetPositionErrorTolerance)
```

AST · строки 338–447

```
340 Объявляет — using namespace UE::MorphTargetVertexCodec;
342 Записывает в PositionPrecision значение ComputePositionPrecision(TargetPositionErrorTolerance)
343 Записывает в TangentZPrecision значение ComputeTangentPrecision()
345 Вызывает MorphData.Empty()
347 Вызывает BatchStartOffsetPerMorph.Empty(MorphTargets.Num())
348 Вызывает BatchesPerMorph.Empty(MorphTargets.Num())
349 Вызывает MaximumValuePerMorph.Empty(MorphTargets.Num())
350 Вызывает MinimumValuePerMorph.Empty(MorphTargets.Num())
353 Объявляет — TBitArray<> VertexNeedsTangents;
354 Вызывает VertexNeedsTangents.Init(false, NumVertices)
355 Перебор — for (const FSkelMeshRenderSection& RenderSection : RenderSections)
357   Объявляет — const bool bNeedsTangents = FMorphTargetVertexInfoBuffers::NeedsTangents(RenderSection.bRecomputeTangent);
358   Если (bNeedsTangents)
360     Вызывает VertexNeedsTangents.SetRange(RenderSection.BaseVertexIndex, RenderSection.NumVertices, true)
365 Объявляет — TArray<FDeltaBatchHeader> BatchHeaders;
366 Объявляет — TArray<uint32> BitstreamData;
367 Цикл — for (int32 AnimIdx = 0; AnimIdx < MorphTargets.Num(); ++AnimIdx)
369   Объявляет — uint32 BatchStartOffset = BatchHeaders.Num();
371   Объявляет — float MaximumValues[4] = { -FLT_MAX, -FLT_MAX, -FLT_MAX, -FLT_MAX };
372   Объявляет — float MinimumValues[4] = { +FLT_MAX, +FLT_MAX, +FLT_MAX, +FLT_MAX };
374   Объявляет — const FMorphTargetLODModel* MorphModel = MorphTargets[AnimIdx];
375   Объявляет — int32 NumSrcDeltas = MorphModel ? MorphModel->Vertices.Num() : 0;
377   Если (NumSrcDeltas == 0 || !UsesBuiltinMorphTargetCompression[AnimIdx])
379     Записывает в MaximumValues[0] значение 0.0f
380     Записывает в MaximumValues[1] значение 0.0f
381     Записывает в MaximumValues[2] значение 0.0f
382     Записывает в MaximumValues[3] значение 0.0f
384     Записывает в MinimumValues[0] значение 0.0f
385     Записывает в MinimumValues[1] значение 0.0f
386     Записывает в MinimumValues[2] значение 0.0f
387     Записывает в MinimumValues[3] значение 0.0f
389   Иначе
391     Объявляет — const FMorphTargetDelta* MorphDeltas = MorphModel->Vertices.GetData();
393     Цикл — for (int32 DeltaIndex = 0; DeltaIndex < NumSrcDeltas; ++DeltaIndex)
395       Объявляет — const FMorphTargetDelta& MorphDelta = MorphDeltas[DeltaIndex];
397       Объявляет — const FVector3f TangentZDelta = (VertexNeedsTangents.IsValidIndex(MorphDelta.SourceIdx) && VertexNeedsTangents[MorphDelta.SourceIdx]) ? MorphDelta.TangentZDelta : FVector3f::ZeroVector;
401       Записывает в MaximumValues[0] значение FMath::Max(MaximumValues[0], MorphDelta.PositionDelta.X)
402       Записывает в MaximumValues[1] значение FMath::Max(MaximumValues[1], MorphDelta.PositionDelta.Y)
403       Записывает в MaximumValues[2] значение FMath::Max(MaximumValues[2], MorphDelta.PositionDelta.Z)
404       Записывает в MaximumValues[3] значение FMath::Max(MaximumValues[3], FMath::Max(TangentZDelta.X, FMath::Max(TangentZDelta.Y, TangentZDelta.Z)))
406       Записывает в MinimumValues[0] значение FMath::Min(MinimumValues[0], MorphDelta.PositionDelta.X)
407       Записывает в MinimumValues[1] значение FMath::Min(MinimumValues[1], MorphDelta.PositionDelta.Y)
408       Записывает в MinimumValues[2] значение FMath::Min(MinimumValues[2], MorphDelta.PositionDelta.Z)
409       Записывает в MinimumValues[3] значение FMath::Min(MinimumValues[3], FMath::Min(TangentZDelta.X, FMath::Min(TangentZDelta.Y, TangentZDelta.Z)))
413     Вызывает Encode(MorphModel->Vertices, &VertexNeedsTangents, PositionPrecision, TangentZPrecision, BatchHeaders, BitstreamData)
416   Объявляет — const uint32 MorphNumBatches = BatchHeaders.Num() - BatchStartOffset;
417   Вызывает BatchStartOffsetPerMorph.Add(BatchStartOffset)
418   Вызывает BatchesPerMorph.Add(MorphNumBatches)
419   Вызывает MaximumValuePerMorph.Add(FVector4f(MaximumValues[0], MaximumValues[1], MaximumValues[2], MaximumValues[3]))
420   Вызывает MinimumValuePerMorph.Add(FVector4f(MinimumValues[0], MinimumValues[1], MinimumValues[2], MinimumValues[3]))
423 Записывает в NumTotalBatches значение BatchHeaders.Num()
426 Перебор — for (FDeltaBatchHeader& BatchHeader : BatchHeaders)
428   Обновляет BatchHeader.DataOffset операцией += с BatchHeaders.Num() * NumBatchHeaderDwords * sizeof(uint32)
430   Объявляет — TStaticArray<uint32, NumBatchHeaderDwords> HeaderData;
431   Вызывает WriteHeader(BatchHeader, HeaderData)
432   Вызывает MorphData.Append(HeaderData)
436 Вызывает MorphData.Append(BitstreamData)
438 Если (MorphData.Num() > 0)
441   Вызывает MorphData.Add(0u)
442   Вызывает MorphData.Add(0u)
443   Вызывает MorphData.Add(0u)
```

<a id="sym-1347767"></a>

## FMorphTargetVertexInfoBuffers::IsPlatformShaderSupported

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexInfoBuffers.cpp, строка 449 · function

```
bool FMorphTargetVertexInfoBuffers::IsPlatformShaderSupported(EShaderPlatform ShaderPlatform)
```

Возвращает результат IsFeatureLevelSupported с аргументами ShaderPlatform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–452

```
451 Возвращает IsFeatureLevelSupported(ShaderPlatform, ERHIFeatureLevel::SM5)
```

<a id="sym-1347768"></a>

## FMorphTargetVertexInfoBuffers::NeedsTangents

Source/Runtime/Engine/Private/Rendering/MorphTargetVertexInfoBuffers.cpp, строка 454 · function

```
bool FMorphTargetVertexInfoBuffers::NeedsTangents(bool bRecomputeTangents)
```

AST · строки 454–457

```
456 Возвращает !(GSkinCacheRecomputeTangents > 0 && (bRecomputeTangents || GSkinCacheRecomputeTangents == 1))
```

<a id="sym-1347769"></a>

## FMotionVectorSimulation::FMotionVectorSimulation

Source/Runtime/Engine/Private/Rendering/MotionVectorSimulation.cpp, строка 16 · function

```
FMotionVectorSimulation::FMotionVectorSimulation()
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-1347770"></a>

## FMotionVectorSimulation::~FMotionVectorSimulation

Source/Runtime/Engine/Private/Rendering/MotionVectorSimulation.cpp, строка 19 · function

```
FMotionVectorSimulation::~FMotionVectorSimulation()
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-1347771"></a>

## FMotionVectorSimulation::Get

Source/Runtime/Engine/Private/Rendering/MotionVectorSimulation.cpp, строка 22 · function

```
FMotionVectorSimulation & FMotionVectorSimulation::Get()
```

Границы Ctags · строки 22–26

```
24 Объявляет — static FMotionVectorSimulation Singleton;
25 Возвращает Singleton
```

<a id="sym-1347772"></a>

## FMotionVectorSimulation::OnUObjectArrayShutdown

Source/Runtime/Engine/Private/Rendering/MotionVectorSimulation.cpp, строка 28 · function

```
void FMotionVectorSimulation::OnUObjectArrayShutdown()
```

AST · строки 28–32

```
30 Вызывает SimulatedTransforms.Empty()
31 Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
```

<a id="sym-1347773"></a>

## FMotionVectorSimulation::IsEnabled

Source/Runtime/Engine/Private/Rendering/MotionVectorSimulation.cpp, строка 34 · function

```
bool FMotionVectorSimulation::IsEnabled()
```

Результат определяет оператор != для левого операнда GMotionVectorSimulation и правого операнда 0.

AST · строки 34–37

```
36 Возвращает GMotionVectorSimulation != 0
```

<a id="sym-1347774"></a>

## FMotionVectorSimulation::NotifyUObjectDeleted

Source/Runtime/Engine/Private/Rendering/MotionVectorSimulation.cpp, строка 39 · function

```
void FMotionVectorSimulation::NotifyUObjectDeleted(const UObjectBase * Object,int32 Index)
```

Передаёт управление SimulatedTransforms.Remove с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает SimulatedTransforms.Remove(Object)
```

<a id="sym-1347775"></a>

## FMotionVectorSimulation::GetPreviousTransform

Source/Runtime/Engine/Private/Rendering/MotionVectorSimulation.cpp, строка 44 · function

```
TOptional<FTransform> FMotionVectorSimulation::GetPreviousTransform(UObject * Object) const
```

AST · строки 44–59

```
46 Если (IsEnabled())
48   Объявляет — FScopeLock Lock(&MapCriticalSection);
49   Объявляет — const FSimulatedTransform* PreviousTransform = SimulatedTransforms.Find(Object);
52   Если (PreviousTransform && PreviousTransform->FrameNumber == GFrameCounter)
54     Возвращает PreviousTransform->Transform
58 Возвращает TOptional<FTransform>()
```

<a id="sym-1347776"></a>

## FMotionVectorSimulation::GetPreviousTransform

Source/Runtime/Engine/Private/Rendering/MotionVectorSimulation.cpp, строка 61 · function

```
bool FMotionVectorSimulation::GetPreviousTransform(UObject * Object,FTransform * OutTransform) const
```

AST · строки 61–77

```
63 Если (IsEnabled())
65   Объявляет — FScopeLock Lock(&MapCriticalSection);
66   Объявляет — const FSimulatedTransform* PreviousTransform = SimulatedTransforms.Find(Object);
69   Если (PreviousTransform && PreviousTransform->FrameNumber == GFrameCounter)
71     Записывает в *OutTransform значение PreviousTransform->Transform
72     Возвращает true
76 Возвращает false
```

<a id="sym-1347777"></a>

## FMotionVectorSimulation::SetPreviousTransform

Source/Runtime/Engine/Private/Rendering/MotionVectorSimulation.cpp, строка 79 · function

```
void FMotionVectorSimulation::SetPreviousTransform(UObject * Object,const FTransform & InNewPreviousTransform)
```

AST · строки 79–88

```
81 Объявляет — FScopeLock Lock(&MapCriticalSection);
83 Объявляет — FSimulatedTransform SimulatedTransform;
84 Записывает в SimulatedTransform.Transform значение InNewPreviousTransform
85 Записывает в SimulatedTransform.FrameNumber значение GFrameCounter
87 Вызывает SimulatedTransforms.Add(Object, SimulatedTransform)
```

<a id="sym-1347778"></a>

## FMotionVectorSimulation::ClearPreviousTransform

Source/Runtime/Engine/Private/Rendering/MotionVectorSimulation.cpp, строка 90 · function

```
void FMotionVectorSimulation::ClearPreviousTransform(UObject * Object)
```

AST · строки 90–95

```
92 Объявляет — FScopeLock Lock(&MapCriticalSection);
94 Вызывает SimulatedTransforms.Remove(Object)
```

<a id="sym-1347779"></a>

## FMotionVectorSimulation::Tick

Source/Runtime/Engine/Private/Rendering/MotionVectorSimulation.cpp, строка 97 · function

```
void FMotionVectorSimulation::Tick(float DeltaTime)
```

AST · строки 97–108

```
99 Объявляет — FScopeLock Lock(&MapCriticalSection);
101 Цикл — for (auto It = SimulatedTransforms.CreateIterator(); It; ++It)
103   Если (It.Value().FrameNumber < GFrameCounter)
105     Вызывает It.RemoveCurrent()
```

<a id="sym-1347780"></a>

## FMotionVectorSimulation::GetStatId

Source/Runtime/Engine/Private/Rendering/MotionVectorSimulation.cpp, строка 110 · function

```
TStatId FMotionVectorSimulation::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами MotionVectorSimulation, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(MotionVectorSimulation, STATGROUP_Tickables)
```

<a id="sym-1347781"></a>

## FMultiSizeIndexContainer::~FMultiSizeIndexContainer

Source/Runtime/Engine/Private/Rendering/MultiSizeIndexContainer.cpp, строка 9 · function

```
FMultiSizeIndexContainer::~FMultiSizeIndexContainer()
```

AST · строки 9–15

```
11 Если (IndexBuffer)
13   Операция — delete IndexBuffer
```

<a id="sym-1347782"></a>

## FMultiSizeIndexContainer::SetOwnerName

Source/Runtime/Engine/Private/Rendering/MultiSizeIndexContainer.cpp, строка 17 · function

```
void FMultiSizeIndexContainer::SetOwnerName(const FName & OwnerName)
```

AST · строки 17–24

```
19 Вызывает check(IsInGameThread())
20 Если (IndexBuffer)
22   Вызывает IndexBuffer->SetOwnerName(OwnerName)
```

<a id="sym-1347783"></a>

## FMultiSizeIndexContainer::InitResources

Source/Runtime/Engine/Private/Rendering/MultiSizeIndexContainer.cpp, строка 29 · function

```
void FMultiSizeIndexContainer::InitResources()
```

AST · строки 29–36

```
31 Вызывает check(IsInGameThread())
32 Если (IndexBuffer)
34   Вызывает BeginInitResource(IndexBuffer, &UE::RenderCommandPipe::SkeletalMesh)
```

<a id="sym-1347784"></a>

## FMultiSizeIndexContainer::ReleaseResources

Source/Runtime/Engine/Private/Rendering/MultiSizeIndexContainer.cpp, строка 41 · function

```
void FMultiSizeIndexContainer::ReleaseResources()
```

AST · строки 41–48

```
43 Вызывает check(IsInGameThread())
44 Если (IndexBuffer)
46   Вызывает BeginReleaseResource(IndexBuffer, &UE::RenderCommandPipe::SkeletalMesh)
```

<a id="sym-1347785"></a>

## FMultiSizeIndexContainer::CreateIndexBuffer

Source/Runtime/Engine/Private/Rendering/MultiSizeIndexContainer.cpp, строка 53 · function

```
void FMultiSizeIndexContainer::CreateIndexBuffer(uint8 InDataTypeSize)
```

AST · строки 53–68

```
55 Вызывает check(IndexBuffer == NULL)
56 Объявляет — bool bNeedsCPUAccess = true;
58 Записывает в DataTypeSize значение InDataTypeSize
60 Если (InDataTypeSize == sizeof(uint16))
62   Записывает в IndexBuffer значение new FRawStaticIndexBuffer16or32<uint16>(bNeedsCPUAccess)
64 Иначе
66   Записывает в IndexBuffer значение new FRawStaticIndexBuffer16or32<uint32>(bNeedsCPUAccess)
```

<a id="sym-1347786"></a>

## FMultiSizeIndexContainer::RebuildIndexBuffer

Source/Runtime/Engine/Private/Rendering/MultiSizeIndexContainer.cpp, строка 73 · function

```
void FMultiSizeIndexContainer::RebuildIndexBuffer(uint8 InDataTypeSize,const TArray<uint32> & NewArray)
```

AST · строки 73–93

```
75 Объявляет — bool bNeedsCPUAccess = true;
77 Если (IndexBuffer)
79   Операция — delete IndexBuffer
81 Записывает в DataTypeSize значение InDataTypeSize
83 Если (DataTypeSize == sizeof(uint16))
85   Записывает в IndexBuffer значение new FRawStaticIndexBuffer16or32<uint16>(bNeedsCPUAccess)
87 Иначе
89   Записывает в IndexBuffer значение new FRawStaticIndexBuffer16or32<uint32>(bNeedsCPUAccess)
92 Вызывает CopyIndexBuffer(NewArray)
```

<a id="sym-1347787"></a>

## FMultiSizeIndexContainer::GetIndexBuffer

Source/Runtime/Engine/Private/Rendering/MultiSizeIndexContainer.cpp, строка 98 · function

```
void FMultiSizeIndexContainer::GetIndexBuffer(TArray<uint32> & OutArray) const
```

AST · строки 98–110

```
100 Вызывает check(IndexBuffer)
102 Вызывает OutArray.Reset()
103 Объявляет — int32 NumIndices = IndexBuffer->Num();
104 Вызывает OutArray.AddUninitialized(NumIndices)
106 Цикл — for (int32 I = 0; I < NumIndices; ++I)
108   Записывает в OutArray[I] значение IndexBuffer->Get(I)
```

<a id="sym-1347788"></a>

## FMultiSizeIndexContainer::CopyIndexBuffer

Source/Runtime/Engine/Private/Rendering/MultiSizeIndexContainer.cpp, строка 115 · function

```
void FMultiSizeIndexContainer::CopyIndexBuffer(const TArray<uint32> & NewArray)
```

AST · строки 115–151

```
117 Вызывает check(IndexBuffer)
120 Если (FPlatformProperties::HasEditorOnlyData() == false)
122   Если (DataTypeSize == sizeof(uint16))
124     Объявляет — TArray<uint16> WordArray;
125     Цикл — for (int32 i = 0; i < NewArray.Num(); ++i)
127       Вызывает WordArray.Add((uint16)NewArray[i])
130     Вызывает ((FRawStaticIndexBuffer16or32<uint16>*)IndexBuffer)->AssignNewBuffer(WordArray)
132   Иначе
134     Вызывает ((FRawStaticIndexBuffer16or32<uint32>*)IndexBuffer)->AssignNewBuffer(NewArray)
137 Иначе
139   Вызывает IndexBuffer->Empty()
140   Цикл — for (int32 i = 0; i < NewArray.Num(); ++i)
142     Ветка препроцессора — #if WITH_EDITOR
143       Если (DataTypeSize == sizeof(uint16) && NewArray[i] > MAX_uint16)
145         Вызывает UE_LOGF(LogSkeletalMesh, Warning, "Attempting to copy %u into a uint16 index buffer - this value will overflow to %u, use RebuildIndexBuffer to create a uint32 index buffer!", NewArray[i], (uint16)NewArray[i])
148     Вызывает IndexBuffer->AddItem(NewArray[i])
```

<a id="sym-1347789"></a>

## FMultiSizeIndexContainer::Serialize

Source/Runtime/Engine/Private/Rendering/MultiSizeIndexContainer.cpp, строка 153 · function

```
void FMultiSizeIndexContainer::Serialize(FArchive & Ar,bool bNeedsCPUAccess)
```

AST · строки 153–176

```
155 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FMultiSizeIndexContainer::Serialize"), STAT_MultiSizeIndexContainer_Serialize, STATGROUP_LoadTime)
156 Если (Ar.UEVer() < VER_UE4_KEEP_SKEL_MESH_INDEX_DATA)
158   Объявляет — bool bOldNeedsCPUAccess = true;
159   Операция — Ar << bOldNeedsCPUAccess
161 Операция — Ar << DataTypeSize
163 Если (!IndexBuffer)
165   Если (DataTypeSize == sizeof(uint16))
167     Записывает в IndexBuffer значение new FRawStaticIndexBuffer16or32<uint16>(bNeedsCPUAccess)
169   Иначе
171     Записывает в IndexBuffer значение new FRawStaticIndexBuffer16or32<uint32>(bNeedsCPUAccess)
175 Вызывает IndexBuffer->Serialize(Ar)
```

<a id="sym-1347790"></a>

## FMultiSizeIndexContainer::SerializeMetaData

Source/Runtime/Engine/Private/Rendering/MultiSizeIndexContainer.cpp, строка 178 · function

```
void FMultiSizeIndexContainer::SerializeMetaData(FArchive & Ar,bool bNeedsCPUAccess)
```

AST · строки 178–195

```
180 Операция — Ar << DataTypeSize
182 Если (!IndexBuffer)
184   Если (DataTypeSize == sizeof(uint16))
186     Записывает в IndexBuffer значение new FRawStaticIndexBuffer16or32<uint16>(bNeedsCPUAccess)
188   Иначе
190     Записывает в IndexBuffer значение new FRawStaticIndexBuffer16or32<uint32>(bNeedsCPUAccess)
194 Вызывает IndexBuffer->SerializeMetaData(Ar)
```

<a id="sym-1347791"></a>

## FMultiSizeIndexContainer::CreateRHIBuffer

Source/Runtime/Engine/Private/Rendering/MultiSizeIndexContainer.cpp, строка 197 · function

```
FBufferRHIRef FMultiSizeIndexContainer::CreateRHIBuffer(FRHICommandListBase & RHICmdList)
```

AST · строки 197–211

```
199 Если (IndexBuffer)
201   Если (DataTypeSize == sizeof(uint16))
203     Возвращает static_cast<FRawStaticIndexBuffer16or32<uint16>*>(IndexBuffer)->CreateRHIBuffer(RHICmdList)
205   Иначе
207     Возвращает static_cast<FRawStaticIndexBuffer16or32<uint32>*>(IndexBuffer)->CreateRHIBuffer(RHICmdList)
210 Возвращает nullptr
```

<a id="sym-1347792"></a>

## FMultiSizeIndexContainer::InitRHIForStreaming

Source/Runtime/Engine/Private/Rendering/MultiSizeIndexContainer.cpp, строка 213 · function

```
void FMultiSizeIndexContainer::InitRHIForStreaming(FRHIBuffer * IntermediateBuffer,FRHIResourceReplaceBatcher & Batcher)
```

AST · строки 213–227

```
215 Вызывает check(!((uint32)!!IntermediateBuffer ^ (uint32)!!IndexBuffer))
216 Если (IntermediateBuffer)
218   Если (DataTypeSize == sizeof(uint16))
220     Вызывает static_cast<FRawStaticIndexBuffer16or32<uint16>*>(IndexBuffer)->InitRHIForStreaming(IntermediateBuffer, Batcher)
222   Иначе
224     Вызывает static_cast<FRawStaticIndexBuffer16or32<uint32>*>(IndexBuffer)->InitRHIForStreaming(IntermediateBuffer, Batcher)
```

<a id="sym-1347793"></a>

## FMultiSizeIndexContainer::ReleaseRHIForStreaming

Source/Runtime/Engine/Private/Rendering/MultiSizeIndexContainer.cpp, строка 229 · function

```
void FMultiSizeIndexContainer::ReleaseRHIForStreaming(FRHIResourceReplaceBatcher & Batcher)
```

AST · строки 229–242

```
231 Если (IndexBuffer)
233   Если (DataTypeSize == sizeof(uint16))
235     Вызывает static_cast<FRawStaticIndexBuffer16or32<uint16>*>(IndexBuffer)->ReleaseRHIForStreaming(Batcher)
237   Иначе
239     Вызывает static_cast<FRawStaticIndexBuffer16or32<uint32>*>(IndexBuffer)->ReleaseRHIForStreaming(Batcher)
```

<a id="sym-1347794"></a>

## FMultiSizeIndexContainer::GetIndexBufferData

Source/Runtime/Engine/Private/Rendering/MultiSizeIndexContainer.cpp, строка 248 · function

```
void FMultiSizeIndexContainer::GetIndexBufferData(FMultiSizeIndexContainerData & OutData) const
```

AST · строки 248–252

```
250 Записывает в OutData.DataTypeSize значение DataTypeSize
251 Вызывает GetIndexBuffer(OutData.Indices)
```

<a id="sym-1347795"></a>

## FMultiSizeIndexContainer::FMultiSizeIndexContainer

Source/Runtime/Engine/Private/Rendering/MultiSizeIndexContainer.cpp, строка 254 · function

```
FMultiSizeIndexContainer::FMultiSizeIndexContainer(const FMultiSizeIndexContainer & Other)
```

AST · строки 254–260

```
255 Инициализирует — : DataTypeSize(sizeof(uint16)) , IndexBuffer(nullptr)
259 Записывает в IndexBuffer значение nullptr
```

<a id="sym-1347796"></a>

## FMultiSizeIndexContainer::operator =

Source/Runtime/Engine/Private/Rendering/MultiSizeIndexContainer.cpp, строка 262 · function

```
FMultiSizeIndexContainer & FMultiSizeIndexContainer::operator =(const FMultiSizeIndexContainer & Buffer)
```

Границы Ctags · строки 262–273

```
266 Если (IndexBuffer)
268   Операция — delete IndexBuffer
269   Записывает в IndexBuffer значение nullptr
272 Возвращает *this
```

<a id="sym-1347797"></a>

## Nanite::FCoarseMeshStreamingManager::FCoarseMeshStreamingManager

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 53 · function

```
Nanite::FCoarseMeshStreamingManager::FCoarseMeshStreamingManager()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-1347798"></a>

## Nanite::FCoarseMeshStreamingManager::CheckStreamingMode

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 58 · function

```
bool Nanite::FCoarseMeshStreamingManager::CheckStreamingMode()
```

AST · строки 58–66

```
60 Если (CachedNaniteCoarseMeshStreamingMode != GNaniteCoarseMeshStreamingMode)
62   Записывает в CachedNaniteCoarseMeshStreamingMode значение GNaniteCoarseMeshStreamingMode
63   Возвращает true
65 Возвращает false
```

<a id="sym-1347799"></a>

## Nanite::FCoarseMeshStreamingManager::BlockTillAllRequestsFinished

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 69 · function

```
int32 Nanite::FCoarseMeshStreamingManager::BlockTillAllRequestsFinished(float TimeLimit,bool bLogResults)
```

AST · строки 69–74

```
72 Объявляет — int32 Result = 0;
73 Возвращает Result
```

<a id="sym-1347800"></a>

## Nanite::FCoarseMeshStreamingManager::CancelForcedResources

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 76 · function

```
void Nanite::FCoarseMeshStreamingManager::CancelForcedResources()
```

AST · строки 76–79

```
77 Пустое тело функции.
```

<a id="sym-1347801"></a>

## Nanite::FCoarseMeshStreamingManager::NotifyActorDestroyed

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 81 · function

```
void Nanite::FCoarseMeshStreamingManager::NotifyActorDestroyed(AActor * Actor)
```

Передаёт управление ProcessNotifiedActor с аргументами Actor, ENotifyMode::Unregister. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает ProcessNotifiedActor(Actor, ENotifyMode::Unregister)
```

<a id="sym-1347802"></a>

## Nanite::FCoarseMeshStreamingManager::NotifyPrimitiveDetached

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 86 · function

```
void Nanite::FCoarseMeshStreamingManager::NotifyPrimitiveDetached(const IPrimitiveComponent * Primitive)
```

Передаёт управление UnregisterComponent с аргументами Primitive. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает UnregisterComponent(Primitive)
```

<a id="sym-1347803"></a>

## Nanite::FCoarseMeshStreamingManager::NotifyPrimitiveUpdated

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 91 · function

```
void Nanite::FCoarseMeshStreamingManager::NotifyPrimitiveUpdated(const IPrimitiveComponent * Primitive)
```

AST · строки 91–95

```
93 Объявляет — bool bCheckStaticMeshChanged = true;
94 Вызывает RegisterComponent(Primitive, bCheckStaticMeshChanged)
```

<a id="sym-1347804"></a>

## Nanite::FCoarseMeshStreamingManager::NotifyPrimitiveUpdated_Concurrent

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 97 · function

```
void Nanite::FCoarseMeshStreamingManager::NotifyPrimitiveUpdated_Concurrent(const IPrimitiveComponent * Primitive)
```

AST · строки 97–101

```
99 Объявляет — bool bCheckStaticMeshChanged = false;
100 Вызывает RegisterComponent(Primitive, bCheckStaticMeshChanged)
```

<a id="sym-1347805"></a>

## Nanite::FCoarseMeshStreamingManager::AddLevel

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 103 · function

```
void Nanite::FCoarseMeshStreamingManager::AddLevel(ULevel * Level)
```

AST · строки 103–120

```
106 Если (RegisteredLevels.Contains(Level))
108   Завершает вызов без значения
111 Перебор — for (const AActor* Actor : Level->Actors)
113   Если (Actor != nullptr)
115     Вызывает ProcessNotifiedActor(Actor, ENotifyMode::Register)
119 Вызывает RegisteredLevels.Add(Level)
```

<a id="sym-1347806"></a>

## Nanite::FCoarseMeshStreamingManager::RemoveLevel

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 122 · function

```
void Nanite::FCoarseMeshStreamingManager::RemoveLevel(ULevel * Level)
```

AST · строки 122–143

```
133 Если (RegisteredLevels.Remove(Level) > 0)
135   Перебор — for (const AActor* Actor : Level->Actors)
137     Если (Actor != nullptr)
139       Вызывает ProcessNotifiedActor(Actor, ENotifyMode::Unregister)
```

<a id="sym-1347807"></a>

## Nanite::FCoarseMeshStreamingManager::RegisterRenderAsset

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 145 · function

```
void Nanite::FCoarseMeshStreamingManager::RegisterRenderAsset(UStreamableRenderAsset * RenderAsset)
```

AST · строки 145–175

```
147 Вызывает INC_DWORD_STAT(STAT_NaniteCoarseMeshTotalCount)
149 Объявляет — const FStreamableRenderResourceState& ResourceState = RenderAsset->GetStreamableResourceState();
150 Объявляет — uint64 NonStreamingSize = RenderAsset->CalcCumulativeLODSize(ResourceState.NumNonStreamingLODs);
151 Объявляет — uint64 StreamingSize = RenderAsset->CalcCumulativeLODSize(ResourceState.NumNonOptionalLODs) - NonStreamingSize;
153 Вызывает INC_MEMORY_STAT_BY(STAT_NaniteCoarseMeshMemoryNonStreaming, NonStreamingSize)
154 Вызывает INC_MEMORY_STAT_BY(STAT_NaniteCoarseMeshTotalMemory, StreamingSize + NonStreamingSize)
156 Если (StreamingSize == 0)
158   Вызывает check(!ResourceState.bSupportsStreaming)
159   Вызывает INC_DWORD_STAT(STAT_NaniteCoarseMeshNonStreamingCount)
160   Завершает вызов без значения
163 Вызывает check(ResourceState.bSupportsStreaming)
165 Объявляет — FRegisteredRenderAsset RenderAssetInfo;
166 Записывает в RenderAssetInfo.RenderAsset значение RenderAsset
167 Записывает в RenderAssetInfo.StreamingSize значение StreamingSize
169 Объявляет — FScopeLock ScopeLock(&UpdateCS);
170 Объявляет — CoarseMeshStreamingHandle Handle = RegisteredRenderAssets.Add(RenderAssetInfo);
171 Записывает в RegisteredRenderAssets[Handle].Handle значение Handle
173 Вызывает check(RenderAsset->StreamingIndex == INDEX_NONE)
174 Записывает в RenderAsset->StreamingIndex значение Handle
```

<a id="sym-1347808"></a>

## Nanite::FCoarseMeshStreamingManager::UnregisterRenderAsset

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 177 · function

```
void Nanite::FCoarseMeshStreamingManager::UnregisterRenderAsset(UStreamableRenderAsset * RenderAsset)
```

AST · строки 177–238

```
179 Вызывает DEC_DWORD_STAT(STAT_NaniteCoarseMeshTotalCount)
181 Объявляет — const FStreamableRenderResourceState& ResourceState = RenderAsset->GetStreamableResourceState();
182 Объявляет — uint64 NonStreamingSize = RenderAsset->CalcCumulativeLODSize(ResourceState.NumNonStreamingLODs);
183 Объявляет — uint64 StreamingSize = RenderAsset->CalcCumulativeLODSize(ResourceState.NumNonOptionalLODs) - NonStreamingSize;
185 Вызывает DEC_MEMORY_STAT_BY(STAT_NaniteCoarseMeshMemoryNonStreaming, NonStreamingSize)
186 Вызывает DEC_MEMORY_STAT_BY(STAT_NaniteCoarseMeshTotalMemory, StreamingSize + NonStreamingSize)
188 Если (StreamingSize == 0)
190   Вызывает check(RenderAsset->StreamingIndex == INDEX_NONE)
191   Вызывает DEC_DWORD_STAT(STAT_NaniteCoarseMeshNonStreamingCount)
192   Завершает вызов без значения
195 Вызывает check(RenderAsset->StreamingIndex != INDEX_NONE)
197 Объявляет — FScopeLock ScopeLock(&UpdateCS);
199 Объявляет — FRegisteredRenderAsset& RenderAssetInfo = RegisteredRenderAssets[RenderAsset->StreamingIndex];
201 Объявляет — TSet<const IPrimitiveComponent*>* RegisteredComponents = RegisteredComponentsMap.Find(RenderAsset);
205 Если (RegisteredComponents)
208   Объявляет — TSet<const IPrimitiveComponent*>* ComponentsToRelease = RequestReleaseComponentsMap.Find(RenderAsset);
209   Перебор — for (const IPrimitiveComponent* Component : *RegisteredComponents)
211     Объявляет — bool bRequestReleased = ComponentsToRelease && ComponentsToRelease->Contains(Component);
212     Если (!bRequestReleased)
214       Вызывает Component->GetStreamingState().SetAttachedToCoarseMeshStreamingManager(false)
218 Вызывает RegisteredComponentsMap.Remove(RenderAsset)
219 Вызывает RequestReleaseComponentsMap.Remove(RenderAsset)
221 Если (RenderAssetInfo.ResourceState != EResourceState::Unloaded)
223   Обновляет TotalRequestedRenderAssetSize операцией -= с RenderAssetInfo.StreamingSize
226   Если (RenderAssetInfo.ResourceState == EResourceState::Loaded || RenderAssetInfo.ResourceState == EResourceState::StreamingOut || RenderAssetInfo.ResourceState == EResourceState::RequestStreamOut)
230     Обновляет TotalLoadedRenderAssetSize операцией -= с RenderAssetInfo.StreamingSize
233   Вызывает verify(ActiveHandles.Remove(RenderAsset->StreamingIndex) == 1)
236 Вызывает RegisteredRenderAssets.RemoveAt(RenderAsset->StreamingIndex)
237 Записывает в RenderAsset->StreamingIndex значение INDEX_NONE
```

<a id="sym-1347809"></a>

## Nanite::FCoarseMeshStreamingManager::ProcessNotifiedActor

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 240 · function

```
void Nanite::FCoarseMeshStreamingManager::ProcessNotifiedActor(const AActor * Actor,ENotifyMode NotifyMode)
```

AST · строки 240–257

```
242 Объявляет — TInlineComponentArray<UPrimitiveComponent*> Primitives;
243 Вызывает Actor->GetComponents(Primitives)
244 Перебор — for (const UPrimitiveComponent* Primitive : Primitives)
246   Вызывает check(Primitive)
247   Если (NotifyMode == ENotifyMode::Register)
249     Объявляет — bool bCheckStaticMeshChanged = true;
250     Вызывает RegisterComponent(Primitive->GetPrimitiveComponentInterface(), bCheckStaticMeshChanged)
252   Иначе
252     Если (NotifyMode == ENotifyMode::Unregister)
254       Вызывает UnregisterComponent(Primitive->GetPrimitiveComponentInterface())
```

<a id="sym-1347810"></a>

## Nanite::FCoarseMeshStreamingManager::RegisterComponent

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 259 · function

```
void Nanite::FCoarseMeshStreamingManager::RegisterComponent(const IPrimitiveComponent * Primitive,bool bCheckStaticMeshChanged)
```

AST · строки 259–321

```
261 Объявляет — UStreamableRenderAsset* Asset = Primitive->GetStreamableNaniteAsset();
263 Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMesh>(Asset);
265 Если (!StaticMesh)
267   Завершает вызов без значения
270 Объявляет — FScopeLock ScopeLock(&UpdateCS);
271 Объявляет — FRenderAssetOwnerStreamingState& StreamingState = Primitive->GetStreamingState();
273 Если (bCheckStaticMeshChanged && StreamingState.IsAttachedToCoarseMeshStreamingManager())
275   Объявляет — UStreamableRenderAsset** RegisteredAsset = ComponentToRenderAssetLookUpMap.Find(Primitive);
276   Вызывает check(RegisteredAsset)
279   Если (*RegisteredAsset != StaticMesh)
281     Вызывает UnregisterComponentInternal(Primitive, *RegisteredAsset)
286 Если (StreamingState.IsAttachedToCoarseMeshStreamingManager())
288   Завершает вызов без значения
292 Если (StaticMesh == nullptr || !StaticMesh->HasValidNaniteData() || !StaticMesh->GetStreamableResourceState().bSupportsStreaming)
294   Завершает вызов без значения
298 Объявляет — bool bNeedToAdd = true;
299 Объявляет — TSet<const IPrimitiveComponent*>* ComponentsToRelease = RequestReleaseComponentsMap.Find(StaticMesh);
300 Если (ComponentsToRelease && ComponentsToRelease->Contains(Primitive))
302   Вызывает ComponentsToRelease->Remove(Primitive)
303   Записывает в bNeedToAdd значение false
305 Объявляет — TSet<const IPrimitiveComponent*>& RegisteredComponents = RegisteredComponentsMap.FindOrAdd(StaticMesh);
306 Если (bNeedToAdd)
308   Вызывает check(!RegisteredComponents.Contains(Primitive))
309   Вызывает RegisteredComponents.Add(Primitive)
311 Иначе
313   Вызывает check(RegisteredComponents.Contains(Primitive))
317 Вызывает ComponentToRenderAssetLookUpMap.Add(Primitive, StaticMesh)
320 Вызывает StreamingState.SetAttachedToCoarseMeshStreamingManager(true)
```

<a id="sym-1347811"></a>

## Nanite::FCoarseMeshStreamingManager::UnregisterComponent

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 323 · function

```
void Nanite::FCoarseMeshStreamingManager::UnregisterComponent(const IPrimitiveComponent * Primitive)
```

AST · строки 323–350

```
325 Объявляет — UStreamableRenderAsset* Asset = Primitive->GetStreamableNaniteAsset();
327 Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMesh>(Asset);
330 Если (StaticMesh == nullptr || !StaticMesh->HasValidNaniteData())
332   Завершает вызов без значения
335 Объявляет — const FStreamableRenderResourceState& ResourceState = StaticMesh->GetStreamableResourceState();
336 Если (!ResourceState.bSupportsStreaming)
338   Завершает вызов без значения
341 Объявляет — FScopeLock ScopeLock(&UpdateCS);
344 Если (!Primitive->GetStreamingState().IsAttachedToCoarseMeshStreamingManager())
346   Завершает вызов без значения
349 Вызывает UnregisterComponentInternal(Primitive, StaticMesh)
```

<a id="sym-1347812"></a>

## Nanite::FCoarseMeshStreamingManager::UnregisterComponentInternal

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 352 · function

```
void Nanite::FCoarseMeshStreamingManager::UnregisterComponentInternal(const IPrimitiveComponent * Primitive,UStreamableRenderAsset * RenderAsset)
```

AST · строки 352–362

```
354 Объявляет — TSet<const IPrimitiveComponent*>& Components = RequestReleaseComponentsMap.FindOrAdd(RenderAsset);
355 Вызывает check(!Components.Contains(Primitive))
356 Вызывает Components.Add(Primitive)
358 Вызывает verify(ComponentToRenderAssetLookUpMap.Remove(Primitive) == 1)
361 Вызывает Primitive->GetStreamingState().SetAttachedToCoarseMeshStreamingManager(false)
```

<a id="sym-1347813"></a>

## Nanite::FCoarseMeshStreamingManager::RequestUpdateCachedRenderState

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 364 · function

```
void Nanite::FCoarseMeshStreamingManager::RequestUpdateCachedRenderState(const UStreamableRenderAsset * RenderAsset)
```

AST · строки 364–385

```
366 Вызывает check(IsInRenderingThread())
368 Ветка препроцессора — #if RHI_RAYTRACING
371   Объявляет — FScopeLock ScopeLock(&UpdateCS);
373   Объявляет — TSet<const IPrimitiveComponent*>* Components = RegisteredComponentsMap.Find(RenderAsset);
374   Если (Components)
376     Перебор — for (const IPrimitiveComponent* Component : *Components)
378       Если (FPrimitiveSceneProxy* SceneProxy = Component->GetSceneProxy())
380         Вызывает SceneProxy->GetScene().UpdateCachedRayTracingState(SceneProxy)
```

<a id="sym-1347814"></a>

## Nanite::FCoarseMeshStreamingManager::UpdateResourceStreaming

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 387 · function

```
void Nanite::FCoarseMeshStreamingManager::UpdateResourceStreaming(float DeltaTime,bool bProcessEverything)
```

AST · строки 387–491

```
389 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCoarseMeshStreamingManager::UpdateResourceStreaming)
391 Объявляет — FScopeLock ScopeLock(&UpdateCS);
394 Цикл — for (auto Iter = RequestReleaseComponentsMap.CreateIterator(); Iter ; ++Iter)
396   Объявляет — UStreamableRenderAsset* RenderAsset = Iter.Key();
397   Объявляет — TSet<const IPrimitiveComponent*>* RegisteredComponents = RegisteredComponentsMap.Find(RenderAsset);
398   Если (RegisteredComponents)
400     Объявляет — TSet<const IPrimitiveComponent*>& ComponentsToRelease = Iter.Value();
401     Перебор — for (const IPrimitiveComponent* Component : ComponentsToRelease)
403       Вызывает verify(RegisteredComponents->Remove(Component) == 1)
407     Если (RegisteredComponents->Num() == 0)
409       Вызывает RegisteredComponentsMap.Remove(RenderAsset)
413 Вызывает RequestReleaseComponentsMap.Empty()
417 Цикл — for (int32 ActiveHandleIndex = 0; ActiveHandleIndex < ActiveHandles.Num(); ++ActiveHandleIndex)
419   Объявляет — CoarseMeshStreamingHandle& Handle = ActiveHandles[ActiveHandleIndex];
420   Объявляет — FRegisteredRenderAsset& RenderAsset = RegisteredRenderAssets[Handle];
421   Объявляет — const FStreamableRenderResourceState& StreamingResourceState = RenderAsset.RenderAsset->GetStreamableResourceState();
422   Выбор ветви — switch (RenderAsset.ResourceState)
424     Ветка EResourceState::Unloaded
426       Вызывает checkf(false, TEXT("Active handles list should not contain unloaded resources (Resource: %s)"), *RenderAsset.RenderAsset->GetName())
427       Выходит из ближайшего цикла или switch — break;
429     Ветка EResourceState::RequestStreamIn
432       Если (RenderAsset.RenderAsset->StreamIn(StreamingResourceState.NumNonOptionalLODs, false))
434         Вызывает RenderAsset.RenderAsset->TickStreaming()
435         Записывает в RenderAsset.ResourceState значение EResourceState::StreamingIn
437       Выходит из ближайшего цикла или switch — break;
439     Ветка EResourceState::StreamingIn
442       Вызывает RenderAsset.RenderAsset->TickStreaming()
445       Если (StreamingResourceState.NumResidentLODs == StreamingResourceState.NumRequestedLODs)
447         Записывает в RenderAsset.ResourceState значение EResourceState::Loaded
448         Обновляет TotalLoadedRenderAssetSize операцией += с RenderAsset.StreamingSize
450       Выходит из ближайшего цикла или switch — break;
452     Ветка EResourceState::Loaded
455       Выходит из ближайшего цикла или switch — break;
457     Ветка EResourceState::RequestStreamOut
460       Вызывает verify(RenderAsset.RenderAsset->StreamOut(StreamingResourceState.NumNonStreamingLODs))
461       Вызывает RenderAsset.RenderAsset->TickStreaming()
463       Записывает в RenderAsset.ResourceState значение EResourceState::StreamingOut
465       Выходит из ближайшего цикла или switch — break;
467     Ветка EResourceState::StreamingOut
470       Вызывает RenderAsset.RenderAsset->TickStreaming()
473       Если (StreamingResourceState.NumResidentLODs == StreamingResourceState.NumRequestedLODs)
475         Записывает в RenderAsset.ResourceState значение EResourceState::Unloaded
476         Вызывает ActiveHandles.RemoveAt(ActiveHandleIndex)
477         Операция — ActiveHandleIndex--
479         Обновляет TotalLoadedRenderAssetSize операцией -= с RenderAsset.StreamingSize
481       Выходит из ближайшего цикла или switch — break;
486 Ветка препроцессора — #ifdef STATS
488   Вызывает SET_DWORD_STAT(STAT_NaniteCoarseMeshStreamingMeshesLoaded, ActiveHandles.Num())
489   Вызывает SET_MEMORY_STAT(STAT_NaniteCoarseMeshStreamingMeshMemoryUsed, TotalLoadedRenderAssetSize)
```

<a id="sym-1347815"></a>

## Nanite::FCoarseMeshStreamingManager::AddUsedStreamingHandles

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 493 · function

```
void Nanite::FCoarseMeshStreamingManager::AddUsedStreamingHandles(TArray<CoarseMeshStreamingHandle> & UsedAssets)
```

AST · строки 493–499

```
495 Вызывает check(IsInParallelRenderingThread())
497 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCoarseMeshStreamingManager::AddUsedStreamingHandles)
498 Вызывает UsedStreamableHandles.Append(UsedAssets)
```

<a id="sym-1347816"></a>

## Nanite::FCoarseMeshStreamingManager::UpdateResourceStates

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 501 · function

```
void Nanite::FCoarseMeshStreamingManager::UpdateResourceStates()
```

AST · строки 501–636

```
503 Вызывает check(IsInRenderingThread())
505 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCoarseMeshStreamingManager::UpdateRenderThread)
507 Объявляет — FScopeLock ScopeLock(&UpdateCS);
510 Операция — TickCount++
513 Объявляет — TArray<CoarseMeshStreamingHandle> RequestStreamInRenderAssets;
514 Вызывает RequestStreamInRenderAssets.Reserve(UsedStreamableHandles.Num())
515 Объявляет — uint64 RequestStreamInRenderAssetsSize = 0;
518 Объявляет — uint64 RequestedMemorySize = 0;
519 Объявляет — uint32 RequestedMeshCount = UsedStreamableHandles.Num();
520 Цикл — for (TSet<CoarseMeshStreamingHandle>::TConstIterator SetIt(UsedStreamableHandles); SetIt; ++SetIt)
522   Объявляет — CoarseMeshStreamingHandle Handle = *SetIt;
523   Если (!RegisteredRenderAssets.IsValidIndex(Handle))
525     Переходит к следующей итерации — continue;
528   Объявляет — FRegisteredRenderAsset& RenderAsset = RegisteredRenderAssets[Handle];
529   Вызывает check(RenderAsset.Handle == Handle)
532   Записывает в RenderAsset.LastUsedTickIndex значение TickCount
534   Обновляет RequestedMemorySize операцией += с RenderAsset.StreamingSize
537   Если (RenderAsset.ResourceState == EResourceState::Unloaded)
539     Обновляет RequestStreamInRenderAssetsSize операцией += с RenderAsset.StreamingSize
540     Вызывает RequestStreamInRenderAssets.Add(Handle)
545 Вызывает UsedStreamableHandles.Empty(UsedStreamableHandles.Num())
548 Если (GNaniteCoarseMeshStreamingMode == 1)
550   Вызывает ForceStreamIn()
552 Иначе
552   Если (GNaniteCoarseMeshStreamingMode == 2)
554     Вызывает ForceStreamOut()
556   Иначе
559     Объявляет — uint64 CoarseMeshPoolSize = GNaniteCoarseMeshStreamingMemoryPoolSizeInMB * 1024 * 1024;
560     Если (TotalRequestedRenderAssetSize + RequestStreamInRenderAssetsSize > CoarseMeshPoolSize)
562       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CheckStreamOut)
565       Вызывает Algo::Sort(ActiveHandles, [this](CoarseMeshStreamingHandle& LHS, CoarseMeshStreamingHandle& RHS) { // first by tick index if (RegisteredRenderAssets[LHS].LastUsedTickIndex != RegisteredRenderAssets[RHS].LastUsedTickIndex) { return RegisteredRenderAssets[LHS].LastUsedTickIndex < RegisteredRenderAssets[RHS].LastUsedTickIndex; } // then by size return RegisteredRenderAssets[LHS].StreamingSize > RegisteredRenderAssets[RHS].StreamingSize; })
578       Перебор — for (CoarseMeshStreamingHandle& Handle : ActiveHandles)
580         Объявляет — FRegisteredRenderAsset& RenderAsset = RegisteredRenderAssets[Handle];
583         Если (RenderAsset.LastUsedTickIndex == TickCount)
585           Выходит из ближайшего цикла или switch — break;
589         Если (RenderAsset.ResourceState == EResourceState::Loaded)
591           Записывает в RenderAsset.ResourceState значение EResourceState::RequestStreamOut
592           Обновляет TotalRequestedRenderAssetSize операцией -= с RenderAsset.StreamingSize
595           Если (TotalRequestedRenderAssetSize + RequestStreamInRenderAssetsSize <= CoarseMeshPoolSize)
597             Выходит из ближайшего цикла или switch — break;
604     Если (TotalRequestedRenderAssetSize + RequestStreamInRenderAssetsSize > CoarseMeshPoolSize)
606       Вызывает Algo::Sort(RequestStreamInRenderAssets, [this](CoarseMeshStreamingHandle& LHS, CoarseMeshStreamingHandle& RHS) { return RegisteredRenderAssets[LHS].StreamingSize < RegisteredRenderAssets[RHS].StreamingSize; })
613     Перебор — for (CoarseMeshStreamingHandle& Handle : RequestStreamInRenderAssets)
615       Объявляет — FRegisteredRenderAsset& StreamInRenderAsset = RegisteredRenderAssets[Handle];
618       Если (StreamInRenderAsset.StreamingSize + TotalRequestedRenderAssetSize > CoarseMeshPoolSize)
620         Выходит из ближайшего цикла или switch — break;
623       Вызывает check(StreamInRenderAsset.ResourceState == EResourceState::Unloaded)
624       Записывает в StreamInRenderAsset.ResourceState значение EResourceState::RequestStreamIn
626       Вызывает ActiveHandles.Add(Handle)
627       Обновляет TotalRequestedRenderAssetSize операцией += с StreamInRenderAsset.StreamingSize
631 Ветка препроцессора — #ifdef STATS
633   Вызывает SET_DWORD_STAT(STAT_NaniteCoarseMeshStreamingMeshesRequested, RequestedMeshCount)
634   Вызывает SET_MEMORY_STAT(STAT_NaniteCoarseMeshStreamingMeshMemoryRequested, RequestedMemorySize)
634   Операция — ;
```

<a id="sym-1347817"></a>

## Nanite::FCoarseMeshStreamingManager::UpdateResourceStates::__anon681e44130102

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 566 · function

```
Nanite::FCoarseMeshStreamingManager::UpdateResourceStates::__anon681e44130102(CoarseMeshStreamingHandle& LHS, CoarseMeshStreamingHandle& RHS)
```

Лямбда AST · строки 566–575

```
565 Захват лямбды — [this]
568 Если (RegisteredRenderAssets[LHS].LastUsedTickIndex != RegisteredRenderAssets[RHS].LastUsedTickIndex)
570   Возвращает RegisteredRenderAssets[LHS].LastUsedTickIndex < RegisteredRenderAssets[RHS].LastUsedTickIndex
574 Возвращает RegisteredRenderAssets[LHS].StreamingSize > RegisteredRenderAssets[RHS].StreamingSize
```

<a id="sym-1347818"></a>

## Nanite::FCoarseMeshStreamingManager::UpdateResourceStates::__anon681e44130202

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 607 · function

```
Nanite::FCoarseMeshStreamingManager::UpdateResourceStates::__anon681e44130202(CoarseMeshStreamingHandle& LHS, CoarseMeshStreamingHandle& RHS)
```

Лямбда AST · строки 607–609

```
606 Захват лямбды — [this]
608 Возвращает RegisteredRenderAssets[LHS].StreamingSize < RegisteredRenderAssets[RHS].StreamingSize
```

<a id="sym-1347819"></a>

## Nanite::FCoarseMeshStreamingManager::ForceStreamIn

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 638 · function

```
void Nanite::FCoarseMeshStreamingManager::ForceStreamIn()
```

AST · строки 638–649

```
640 Перебор — for (FRegisteredRenderAsset& RenderAsset : RegisteredRenderAssets)
642   Если (RenderAsset.ResourceState == EResourceState::Unloaded)
644     Записывает в RenderAsset.ResourceState значение EResourceState::RequestStreamIn
645     Вызывает ActiveHandles.Add(RenderAsset.Handle)
646     Обновляет TotalRequestedRenderAssetSize операцией += с RenderAsset.StreamingSize
```

<a id="sym-1347820"></a>

## Nanite::FCoarseMeshStreamingManager::ForceStreamOut

Source/Runtime/Engine/Private/Rendering/NaniteCoarseMeshStreamingManager.cpp, строка 651 · function

```
void Nanite::FCoarseMeshStreamingManager::ForceStreamOut()
```

AST · строки 651–661

```
653 Перебор — for (FRegisteredRenderAsset& RenderAsset : RegisteredRenderAssets)
655   Если (RenderAsset.ResourceState == EResourceState::Loaded)
657     Записывает в RenderAsset.ResourceState значение EResourceState::RequestStreamOut
658     Обновляет TotalRequestedRenderAssetSize операцией -= с RenderAsset.StreamingSize
```

<a id="sym-1347821"></a>

## DEFINE_GPU_STAT

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 79 · prototype

```
DEFINE_GPU_STAT(NaniteStreaming)
```

[Одноимённые определения макроса](macros.md#macro-406)

<a id="sym-1347822"></a>

## DEFINE_GPU_STAT

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 80 · prototype

```
DEFINE_GPU_STAT(NaniteReadback)
```

[Одноимённые определения макроса](macros.md#macro-406)

<a id="sym-1347823"></a>

## LLM_DEFINE_TAG

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 84 · prototype

```
LLM_DEFINE_TAG(Nanite,NAME_None,NAME_None,GET_STATFNAME (STAT_NaniteLLM),GET_STATFNAME (STAT_NaniteSummaryLLM))
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1347824"></a>

## DECLARE_LOG_CATEGORY_CLASS

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 86 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogNanite,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-1347825"></a>

## __anon478a30bf0102

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 148 · function

```
__anon478a30bf0102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — []
149 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1347826"></a>

## __anon478a30bf0202

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 167 · function

```
__anon478a30bf0202(IConsoleVariable* InVariable)
```

Лямбда AST · строки 167–170

```
166 Захват лямбды — []
169 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1347827"></a>

## __anon478a30bf0302

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 181 · function

```
__anon478a30bf0302(IConsoleVariable* InVariable)
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — []
182 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1347828"></a>

## __anon478a30bf0402

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 200 · function

```
__anon478a30bf0402(IConsoleVariable* InVariable)
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — []
201 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1347829"></a>

## __anon478a30bf0502

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 223 · function

```
__anon478a30bf0502(IConsoleVariable* InVariable)
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — []
224 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1347830"></a>

## AllowLumenCardGenerationForSkeletalMeshes

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 245 · prototype

```
bool AllowLumenCardGenerationForSkeletalMeshes(EShaderPlatform Platform)
```

Реализация для этой записи пока не установлена.

<a id="sym-1347831"></a>

## Nanite::GetRayTracingMode

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 249 · function

```
ERayTracingMode Nanite::GetRayTracingMode()
```

AST · строки 249–267

```
251 Объявляет — const ERayTracingMode RequestedMode = (ERayTracingMode)GNaniteRayTracingMode;
252 Объявляет — ERayTracingMode Mode = RequestedMode;
254 Объявляет — static ERayTracingMode PreviousRequestedMode = ERayTracingMode::Fallback;
255 Если (RequestedMode == ERayTracingMode::CLAS && !GRHIGlobals.RayTracing.SupportsClusterOps)
257   Если (PreviousRequestedMode != RequestedMode)
259     Вызывает UE_LOGF(LogNanite, Warning, "Unable to use ERayTracingMode::CLAS because device doesn't support ray tracing cluster operations.")
262   Записывает в Mode значение ERayTracingMode::Fallback
264 Записывает в PreviousRequestedMode значение RequestedMode
266 Возвращает Mode
```

<a id="sym-1347832"></a>

## Nanite::GetSupportsCustomDepthRendering

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 269 · function

```
bool Nanite::GetSupportsCustomDepthRendering()
```

Результат определяет оператор != для левого операнда GNaniteCustomDepthEnabled и правого операнда 0.

AST · строки 269–272

```
271 Возвращает GNaniteCustomDepthEnabled != 0
```

<a id="sym-1347833"></a>

## Nanite::ShouldCookStreamablePagesAsOptional

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 276 · function

```
bool Nanite::ShouldCookStreamablePagesAsOptional(const ITargetPlatform * TargetPlatform)
```

AST · строки 276–284

```
278 Если (TargetPlatform)
280   Возвращает GetDefault<URendererSettings>()->bNaniteStreamableBulkDataOptional.GetValueForPlatform(*TargetPlatform->IniPlatformName())
283 Возвращает false
```

<a id="sym-1347834"></a>

## Nanite::operator <<

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 290 · function

```
FArchive & Nanite::operator <<(FArchive & Ar,FPackedHierarchyNode & Node)
```

Границы Ctags · строки 290–305

```
292 Цикл — for (uint32 i = 0; i < NANITE_MAX_BVH_NODE_FANOUT; i++)
294   Операция — Ar << Node.LODBounds[ i ]
295   Операция — Ar << Node.Misc0[ i ].BoxBoundsCenter
296   Операция — Ar << Node.Misc0[ i ].MinLODError_MaxParentLODError
297   Операция — Ar << Node.Misc1[ i ].BoxBoundsExtent
298   Операция — Ar << Node.Misc1[ i ].ChildStartReference
299   Операция — Ar << Node.Misc2[ i ].ResourcePageRangeKey
300   Операция — Ar << Node.Misc2[ i ].GroupPartSize_AssemblyPartIndex
301   Операция — Ar << Node.Misc2[ i ].NumBones_BoneIndicesOffset
304 Возвращает Ar
```

<a id="sym-1347835"></a>

## Nanite::operator <<

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 307 · function

```
FArchive & Nanite::operator <<(FArchive & Ar,FPageStreamingState & PageStreamingState)
```

Границы Ctags · строки 307–317

```
309 Операция — Ar << PageStreamingState.BulkOffset
310 Операция — Ar << PageStreamingState.BulkSize
311 Операция — Ar << PageStreamingState.PageSize
312 Операция — Ar << PageStreamingState.DependenciesStart
313 Операция — Ar << PageStreamingState.DependenciesNum
314 Операция — Ar << PageStreamingState.MaxHierarchyDepth
315 Операция — Ar << PageStreamingState.Flags
316 Возвращает Ar
```

<a id="sym-1347836"></a>

## Nanite::operator <<

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 319 · function

```
FArchive & Nanite::operator <<(FArchive & Ar,FPageRangeKey & PageRangeKey)
```

Границы Ctags · строки 319–323

```
321 Операция — Ar << PageRangeKey.Value
322 Возвращает Ar
```

<a id="sym-1347837"></a>

## Nanite::FResourcePrimitiveInfo::FResourcePrimitiveInfo

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 325 · function

```
Nanite::FResourcePrimitiveInfo::FResourcePrimitiveInfo(const FResources & Resources)
```

AST · строки 325–331

```
325 Инициализирует — : ResourceID(Resources.RuntimeResourceID), HierarchyOffset(Resources.HierarchyOffset), AssemblyTransformOffset(Resources.AssemblyTransformOffset), AssemblyTransformCount(Resources.NumAssemblyTransforms)
330 Пустое тело функции.
```

<a id="sym-1347838"></a>

## Nanite::FResources::InitResources

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 333 · function

```
void Nanite::FResources::InitResources(const UObject * Owner)
```

AST · строки 333–360

```
336 Если (!DoesPlatformSupportNanite(GMaxRHIShaderPlatform))
338   Завершает вызов без значения
341 Если (PageStreamingStates.Num() == 0)
344   Завершает вызов без значения
348 Вызывает check(RootData.Num() > 0)
349 Записывает в PersistentHash значение FMath::Max(FCrc::StrCrc32<TCHAR>(*Owner->GetName()), 1u)
350 Ветка препроцессора — #if WITH_EDITOR
351   Записывает в ResourceName значение Owner->GetPathName()
354 Вызывает ENQUEUE_RENDER_COMMAND(InitNaniteResources)( [this](FRHICommandListImmediate& RHICmdList) { GStreamingManager.Add(this); } )
```

<a id="sym-1347839"></a>

## Nanite::FResources::InitResources::__anon478a30bf0602

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 356 · function

```
Nanite::FResources::InitResources::__anon478a30bf0602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 356–358

```
355 Захват лямбды — [this]
357 Вызывает GStreamingManager.Add(this)
```

<a id="sym-1347840"></a>

## Nanite::FResources::ReleaseResources

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 362 · function

```
bool Nanite::FResources::ReleaseResources()
```

AST · строки 362–382

```
365 Если (!DoesPlatformSupportNanite(GMaxRHIShaderPlatform))
367   Возвращает false
370 Если (PageStreamingStates.Num() == 0)
372   Возвращает false
375 Вызывает ENQUEUE_RENDER_COMMAND(ReleaseNaniteResources)( [this]( FRHICommandListImmediate& RHICmdList) { GStreamingManager.Remove(this); } )
381 Возвращает true
```

<a id="sym-1347841"></a>

## Nanite::FResources::ReleaseResources::__anon478a30bf0702

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 377 · function

```
Nanite::FResources::ReleaseResources::__anon478a30bf0702( FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 377–379

```
376 Захват лямбды — [this]
378 Вызывает GStreamingManager.Remove(this)
```

<a id="sym-1347842"></a>

## Nanite::FResources::Serialize

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 384 · function

```
void Nanite::FResources::Serialize(FArchive & Ar,UObject * Owner,bool bCooked)
```

AST · строки 384–404

```
386 Вызывает LLM_SCOPE_BYTAG(Nanite)
389 Объявляет — FStripDataFlags StripFlags( Ar, 0 );
390 Если ( !StripFlags.IsAudioVisualDataStripped() )
392   Объявляет — const ITargetPlatform* CookingTarget = (Ar.IsSaving() && bCooked) ? Ar.CookingTarget() : nullptr;
393   Если (PageStreamingStates.Num() > 0 && CookingTarget != nullptr && !DoesTargetPlatformSupportNanite(CookingTarget))
396     Объявляет — FResources Dummy;
397     Вызывает Dummy.SerializeInternal(Ar, Owner, bCooked)
399   Иначе
401     Вызывает SerializeInternal(Ar, Owner, bCooked)
```

<a id="sym-1347843"></a>

## Nanite::FResources::SerializeInternal

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 406 · function

```
void Nanite::FResources::SerializeInternal(FArchive & Ar,UObject * Owner,bool bCooked)
```

AST · строки 406–468

```
408 Объявляет — uint32 StoredResourceFlags;
409 Если (Ar.IsSaving() && bCooked)
412   Записывает в StoredResourceFlags значение ResourceFlags & ~NANITE_RESOURCE_FLAG_STREAMING_DATA_IN_DDC
413   Операция — Ar << StoredResourceFlags
415 Иначе
417   Операция — Ar << ResourceFlags
418   Записывает в StoredResourceFlags значение ResourceFlags
421 Если (StoredResourceFlags & NANITE_RESOURCE_FLAG_STREAMING_DATA_IN_DDC)
423   Ветка препроцессора — #if !WITH_EDITOR
424     Вызывает checkf(false, TEXT("DDC streaming should only happen in editor"))
427 Иначе
429   Вызывает check(Ar.IsObjectReferenceCollector() || !HasStreamingData() || StreamablePages.GetBulkDataSize() > 0)
431   Ветка препроцессора — #if WITH_EDITOR
432     Объявляет — const bool bOptional = bCooked && Ar.IsSaving() && ShouldCookStreamablePagesAsOptional(Ar.CookingTarget());
433     Объявляет — const uint32 OriginalBulkDataFlags = StreamablePages.GetBulkDataFlags();
434     Если (bOptional)
436       Вызывает StreamablePages.SetBulkDataFlags(BULKDATA_OptionalPayload)
440   Вызывает StreamablePages.Serialize(Ar, Owner, 0)
442   Ветка препроцессора — #if WITH_EDITOR
443     Если (bOptional)
445       Вызывает StreamablePages.ResetBulkDataFlags(OriginalBulkDataFlags)
450 Операция — Ar << RootData
451 Операция — Ar << PageStreamingStates
452 Операция — Ar << HierarchyNodes
453 Операция — Ar << HierarchyRootOffsets
454 Операция — Ar << PageDependencies
455 Операция — Ar << AssemblyTransforms
456 Операция — Ar << AssemblyBoneAttachmentData
457 Операция — Ar << BoneIndices
458 Операция — Ar << PageRangeLookup
459 Операция — Ar << MeshBounds
460 Операция — Ar << NumRootPages
461 Операция — Ar << PositionPrecision
462 Операция — Ar << NormalPrecision
463 Операция — Ar << NumInputTriangles
464 Операция — Ar << NumInputVertices
465 Операция — Ar << NumClusters
466 Операция — Ar << VoxelMaterialsMask
467 Операция — Ar << NumInputCurves
```

<a id="sym-1347844"></a>

## Nanite::FResources::HasStreamingData

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 470 · function

```
bool Nanite::FResources::HasStreamingData() const
```

AST · строки 470–473

```
472 Возвращает (uint32)PageStreamingStates.Num() > NumRootPages
```

<a id="sym-1347845"></a>

## Nanite::FResources::DropBulkData

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 476 · function

```
void Nanite::FResources::DropBulkData()
```

AST · строки 476–487

```
478 Если (!HasStreamingData())
480   Завершает вызов без значения
483 Если (ResourceFlags & NANITE_RESOURCE_FLAG_STREAMING_DATA_IN_DDC)
485   Вызывает StreamablePages.RemoveBulkData()
```

<a id="sym-1347846"></a>

## Nanite::FResources::HasBuildFromDDCError

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 489 · function

```
bool Nanite::FResources::HasBuildFromDDCError() const
```

AST · строки 489–492

```
491 Возвращает DDCRebuildState.State.load() == EDDCRebuildState::InitialAfterFailed
```

<a id="sym-1347847"></a>

## Nanite::FResources::SetHasBuildFromDDCError

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 494 · function

```
void Nanite::FResources::SetHasBuildFromDDCError(bool bHasError)
```

AST · строки 494–506

```
496 Если (bHasError)
498   Объявляет — EDDCRebuildState ExpectedState = EDDCRebuildState::Initial;
499   Вызывает DDCRebuildState.State.compare_exchange_strong(ExpectedState, EDDCRebuildState::InitialAfterFailed)
501 Иначе
503   Объявляет — EDDCRebuildState ExpectedState = EDDCRebuildState::InitialAfterFailed;
504   Вызывает DDCRebuildState.State.compare_exchange_strong(ExpectedState, EDDCRebuildState::Initial)
```

<a id="sym-1347848"></a>

## Nanite::FResources::RebuildBulkDataFromDDC

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 508 · function

```
void Nanite::FResources::RebuildBulkDataFromDDC(const UObject * Owner)
```

AST · строки 508–512

```
510 Вызывает BeginRebuildBulkDataFromCache(Owner)
511 Вызывает EndRebuildBulkDataFromCache()
```

<a id="sym-1347849"></a>

## Nanite::FResources::BeginRebuildBulkDataFromCache

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 514 · function

```
void Nanite::FResources::BeginRebuildBulkDataFromCache(const UObject * Owner)
```

AST · строки 514–557

```
516 Вызывает check(IsInitialState(DDCRebuildState.State.load()))
517 Если (!HasStreamingData() || (ResourceFlags & NANITE_RESOURCE_FLAG_STREAMING_DATA_IN_DDC) == 0u)
519   Завершает вызов без значения
522 Объявляет — using namespace UE::DerivedData;
524 Объявляет — FCacheKey Key;
525 Записывает в Key.Bucket значение FCacheBucket(TEXT("StaticMesh"))
526 Записывает в Key.Hash значение DDCKeyHash
527 Вызывает check(!DDCKeyHash.IsZero())
529 Объявляет — FCacheGetChunkRequest Request;
530 Записывает в Request.Name значение Owner->GetPathName()
531 Записывает в Request.Id значение FValueId::FromName("NaniteStreamingData")
532 Записывает в Request.Key значение Key
533 Записывает в Request.RawHash значение DDCRawHash
534 Вызывает check(!DDCRawHash.IsZero())
536 Объявляет — FSharedBuffer SharedBuffer;
537 Записывает в *DDCRequestOwner значение MakePimpl<FRequestOwner>(EPriority::Normal)
538 Вызывает DDCRebuildState.State.store(EDDCRebuildState::Pending)
540 Вызывает GetCache().GetChunks(MakeArrayView(&Request, 1), **DDCRequestOwner, [this](FCacheGetChunkResponse&& Response) { if (Response.Status == EStatus::Ok) { StreamablePages.Lock(LOCK_READ_WRITE); uint8* Ptr = (uint8*)StreamablePages.Realloc(Response.RawData.GetSize()); FMemory::Memcpy(Ptr, Response.RawData.GetData(), Response.RawData.GetSize()); StreamablePages.Unlock(); StreamablePages.SetBulkDataFlags(BULKDATA_Force_NOT_InlinePayload); DDCRebuildState.State.store(EDDCRebuildState::Succeeded); } else { DDCRebuildState.State.store(EDDCRebuildState::Failed); } })
```

<a id="sym-1347850"></a>

## Nanite::FResources::BeginRebuildBulkDataFromCache::__anon478a30bf0802

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 542 · function

```
Nanite::FResources::BeginRebuildBulkDataFromCache::__anon478a30bf0802(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 542–556

```
541 Захват лямбды — [this]
543 Если (Response.Status == EStatus::Ok)
545   Вызывает StreamablePages.Lock(LOCK_READ_WRITE)
546   Объявляет — uint8* Ptr = (uint8*)StreamablePages.Realloc(Response.RawData.GetSize());
547   Вызывает FMemory::Memcpy(Ptr, Response.RawData.GetData(), Response.RawData.GetSize())
548   Вызывает StreamablePages.Unlock()
549   Вызывает StreamablePages.SetBulkDataFlags(BULKDATA_Force_NOT_InlinePayload)
550   Вызывает DDCRebuildState.State.store(EDDCRebuildState::Succeeded)
552 Иначе
554   Вызывает DDCRebuildState.State.store(EDDCRebuildState::Failed)
```

<a id="sym-1347851"></a>

## Nanite::FResources::EndRebuildBulkDataFromCache

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 559 · function

```
void Nanite::FResources::EndRebuildBulkDataFromCache()
```

AST · строки 559–569

```
561 Если (*DDCRequestOwner)
563   Вызывает (*DDCRequestOwner)->Wait()
564   Вызывает (*DDCRequestOwner).Reset()
566 Объявляет — EDDCRebuildState NewState = DDCRebuildState.State.load() != EDDCRebuildState::Failed ? EDDCRebuildState::Initial : EDDCRebuildState::InitialAfterFailed;
568 Вызывает DDCRebuildState.State.store(NewState)
```

<a id="sym-1347852"></a>

## Nanite::FResources::RebuildBulkDataFromCacheAsync

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 571 · function

```
bool Nanite::FResources::RebuildBulkDataFromCacheAsync(const UObject * Owner,bool & bFailed)
```

AST · строки 571–608

```
573 Записывает в bFailed значение false
575 Если (!HasStreamingData() || (ResourceFlags & NANITE_RESOURCE_FLAG_STREAMING_DATA_IN_DDC) == 0u)
577   Возвращает true
580 Если (IsInitialState(DDCRebuildState.State.load()))
582   Если (StreamablePages.IsBulkDataLoaded())
584     Возвращает true
588   Вызывает check(!(*DDCRequestOwner).IsValid())
589   Вызывает BeginRebuildBulkDataFromCache(Owner)
592 Выбор ветви — switch (DDCRebuildState.State.load())
594   Ветка EDDCRebuildState::Pending
595     Возвращает false
596   Ветка EDDCRebuildState::Succeeded
597     Вызывает check(StreamablePages.GetBulkDataSize() > 0)
598     Вызывает EndRebuildBulkDataFromCache()
599     Возвращает true
600   Ветка EDDCRebuildState::Failed
601     Записывает в bFailed значение true
602     Вызывает EndRebuildBulkDataFromCache()
603     Возвращает true
604   Ветка default
605     Вызывает check(false)
606     Возвращает true
```

<a id="sym-1347853"></a>

## Nanite::FResources::GetResourceSizeEx

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 611 · function

```
void Nanite::FResources::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

AST · строки 611–627

```
613 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(*this))
614 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(RootData.GetAllocatedSize())
615 Если (StreamablePages.IsBulkDataLoaded())
617   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(StreamablePages.GetBulkDataSize())
619 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(HierarchyNodes.GetAllocatedSize())
620 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(HierarchyRootOffsets.GetAllocatedSize())
621 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(PageStreamingStates.GetAllocatedSize())
622 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(PageDependencies.GetAllocatedSize())
623 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(AssemblyTransforms.GetAllocatedSize())
624 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(AssemblyBoneAttachmentData.GetAllocatedSize())
625 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(PageRangeLookup.GetAllocatedSize())
626 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(BoneIndices.GetAllocatedSize())
```

<a id="sym-1347854"></a>

## Nanite::FResources::IsValidPageRangeKey

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 629 · function

```
bool Nanite::FResources::IsValidPageRangeKey(FPageRangeKey PageRangeKey) const
```

AST · строки 629–648

```
631 Если (PageRangeKey.IsEmpty())
634   Возвращает true
636 Если (PageRangeKey.IsMultiRange())
639   Возвращает PageRangeLookup.IsValidIndex(PageRangeKey.GetStartIndex()) && int32(PageRangeKey.GetStartIndex() + PageRangeKey.GetNumPagesOrRanges()) <= PageRangeLookup.Num()
642 Иначе
645   Возвращает PageStreamingStates.IsValidIndex(PageRangeKey.GetStartIndex()) && int32(PageRangeKey.GetStartIndex() + PageRangeKey.GetNumPagesOrRanges()) <= PageStreamingStates.Num()
```

<a id="sym-1347855"></a>

## Nanite::FSceneProxyBase::FMaterialSection::ResetToDefaultMaterial

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 650 · function

```
void Nanite::FSceneProxyBase::FMaterialSection::ResetToDefaultMaterial(bool bShading,bool bRaster)
```

Границы Ctags · строки 650–662

```
652 Объявляет — UMaterialInterface* ShadingMaterial = bHidden ? GEngine->NaniteHiddenSectionMaterial.Get() : UMaterial::GetDefaultMaterial(MD_Surface);
653 Объявляет — FMaterialRenderProxy* DefaultRP = ShadingMaterial->GetRenderProxy();
654 Если (bShading)
656   Записывает в ShadingMaterialProxy значение DefaultRP
658 Если (bRaster)
660   Записывает в RasterMaterialProxy значение DefaultRP
```

<a id="sym-1347856"></a>

## Nanite::FSceneProxyBase::CreateHitProxies

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 665 · function

```
HHitProxy * Nanite::FSceneProxyBase::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 665–668

```
667 Возвращает FSceneProxyBase::CreateHitProxies(Component->GetPrimitiveComponentInterface(), OutHitProxies)
```

<a id="sym-1347857"></a>

## Nanite::FSceneProxyBase::CreateHitProxies

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 670 · function

```
HHitProxy * Nanite::FSceneProxyBase::CreateHitProxies(IPrimitiveComponent * ComponentInterface,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 670–681

```
673 Вызывает HitProxyIds.SetNumUninitialized(OutHitProxies.Num())
674 Цикл — for (int32 HitProxyId = 0; HitProxyId < HitProxyIds.Num(); ++HitProxyId)
676   Записывает в HitProxyIds[HitProxyId] значение OutHitProxies[HitProxyId]->Id
680 Возвращает FPrimitiveSceneProxy::CreateHitProxies(ComponentInterface, OutHitProxies)
```

<a id="sym-1347858"></a>

## Nanite::FSceneProxyBase::GetMaterialDisplacementFadeOutSize

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 684 · function

```
float Nanite::FSceneProxyBase::GetMaterialDisplacementFadeOutSize() const
```

AST · строки 684–689

```
686 Объявляет — static const auto CVarNaniteMaxPixelsPerEdge = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.Nanite.MaxPixelsPerEdge"));
687 Объявляет — const float PixelsPerEdge = CVarNaniteMaxPixelsPerEdge ? CVarNaniteMaxPixelsPerEdge->GetValueOnAnyThread() : 1.0f;
688 Возвращает MaterialDisplacementFadeOutSize / PixelsPerEdge
```

<a id="sym-1347859"></a>

## Nanite::FSceneProxyBase::DrawStaticElementsInternal

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 691 · function

```
void Nanite::FSceneProxyBase::DrawStaticElementsInternal(FStaticPrimitiveDrawInterface * PDI,const FLightCacheInterface * LCI)
```

AST · строки 691–693

```
692 Пустое тело функции.
```

<a id="sym-1347860"></a>

## Nanite::FSceneProxyBase::OnMaterialsUpdated

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 695 · function

```
void Nanite::FSceneProxyBase::OnMaterialsUpdated(bool bOverrideMaterialRelevance)
```

AST · строки 695–819

```
697 Записывает в CombinedMaterialRelevance значение FMaterialRelevance()
698 Записывает в MaxWPOExtent значение 0.0f
699 Записывает в MinMaxMaterialDisplacement значение FVector2f::Zero()
700 Записывает в MaterialDisplacementFadeOutSize значение UE_MAX_FLT
701 Записывает в bHasVertexProgrammableRaster значение false
702 Записывает в bHasPixelProgrammableRaster значение false
703 Записывает в bHasDynamicDisplacement значение false
704 Записывает в bHasVoxels значение false
705 Записывает в bHasCurves значение false
706 Записывает в bAnyMaterialAlwaysEvaluatesWorldPositionOffset значение false
707 Записывает в bAnyMaterialHasPixelAnimation значение false
709 Объявляет — const bool bUseTessellation = UseNaniteTessellation();
711 Объявляет — EShaderPlatform ShaderPlatform = GetScene().GetShaderPlatform();
712 Объявляет — bool bVelocityEncodeHasPixelAnimation = VelocityEncodeHasPixelAnimation(ShaderPlatform);
714 Перебор — for (auto& MaterialSection : MaterialSections)
716   Объявляет — const UMaterialInterface* ShadingMaterial = MaterialSection.ShadingMaterialProxy->GetMaterialInterface();
719   Если (!bOverrideMaterialRelevance)
721     Записывает в MaterialSection.MaterialRelevance значение ShadingMaterial->GetRelevance_Concurrent(GetScene().GetShaderPlatform())
724     Записывает в MaterialSection.bTranslucent значение Nanite::IsSupportedBlendMode(ShadingMaterial->GetBlendMode()) && IsTranslucentBlendMode(ShadingMaterial->GetBlendMode())
726   Обновляет CombinedMaterialRelevance операцией |= с MaterialSection.MaterialRelevance
729   Объявляет — const bool bVertexProgrammableRaster = MaterialSection.IsVertexProgrammableRaster(bEvaluateWorldPositionOffset);
730   Объявляет — const bool bPixelProgrammableRaster = MaterialSection.IsPixelProgrammableRaster();
731   Обновляет bHasVertexProgrammableRaster операцией |= с bVertexProgrammableRaster
732   Обновляет bHasPixelProgrammableRaster операцией |= с bPixelProgrammableRaster
735   Если (MaterialSection.bHidden)
737     Записывает в MaterialSection.RasterMaterialProxy значение GEngine->NaniteHiddenSectionMaterial.Get()->GetRenderProxy()
739   Иначе
739     Если (bVertexProgrammableRaster || bPixelProgrammableRaster || MaterialSection.bTranslucent)
741       Записывает в MaterialSection.RasterMaterialProxy значение MaterialSection.ShadingMaterialProxy
743     Иначе
745       Записывает в MaterialSection.RasterMaterialProxy значение UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy()
749   Объявляет — const bool bHasWPO = MaterialSection.MaterialRelevance.bUsesWorldPositionOffset;
750   Записывает в MaterialSection.bAlwaysEvaluateWPO значение bHasWPO && ShadingMaterial->ShouldAlwaysEvaluateWorldPositionOffset()
751   Обновляет bAnyMaterialAlwaysEvaluatesWorldPositionOffset операцией |= с MaterialSection.bAlwaysEvaluateWPO
754   Обновляет bAnyMaterialHasPixelAnimation операцией |= с ShadingMaterial->HasPixelAnimation() && bVelocityEncodeHasPixelAnimation && IsOpaqueOrMaskedBlendMode(ShadingMaterial->GetBlendMode())
756   Обновляет bHasVoxels операцией |= с MaterialSection.bHasVoxels
757   Обновляет bHasCurves операцией |= с MaterialSection.bHasCurves
760   Если (MaterialSection.bAlwaysEvaluateWPO || (bEvaluateWorldPositionOffset && bHasWPO))
762     Записывает в MaterialSection.MaxWPOExtent значение ShadingMaterial->GetMaxWorldPositionOffsetDisplacement()
763     Записывает в MaxWPOExtent значение FMath::Max(MaxWPOExtent, MaterialSection.MaxWPOExtent)
765   Иначе
767     Записывает в MaterialSection.MaxWPOExtent значение 0.0f
771   Если (bUseTessellation && MaterialSection.MaterialRelevance.bUsesDisplacement)
773     Записывает в MaterialSection.DisplacementScaling значение ShadingMaterial->GetDisplacementScaling()
774     Если (ShadingMaterial->IsDisplacementFadeEnabled())
776       Записывает в MaterialSection.DisplacementFadeRange значение ShadingMaterial->GetDisplacementFadeRange()
781       Записывает в MaterialDisplacementFadeOutSize значение FMath::Min3( MaterialSection.MaterialRelevance.bMasked ? 0.0f : MaterialDisplacementFadeOutSize, MaterialSection.DisplacementFadeRange.StartSizePixels, MaterialSection.DisplacementFadeRange.EndSizePixels )
787     Иначе
789       Записывает в MaterialSection.DisplacementFadeRange значение FDisplacementFadeRange::Invalid()
790       Записывает в MaterialDisplacementFadeOutSize значение 0.0f
793     Объявляет — const float MinDisplacement = (0.0f - MaterialSection.DisplacementScaling.Center) * MaterialSection.DisplacementScaling.Magnitude;
794     Объявляет — const float MaxDisplacement = (1.0f - MaterialSection.DisplacementScaling.Center) * MaterialSection.DisplacementScaling.Magnitude;
796     Записывает в MinMaxMaterialDisplacement.X значение FMath::Min(MinMaxMaterialDisplacement.X, MinDisplacement)
797     Записывает в MinMaxMaterialDisplacement.Y значение FMath::Max(MinMaxMaterialDisplacement.Y, MaxDisplacement)
799     Записывает в bHasDynamicDisplacement значение true
801   Иначе
803     Записывает в MaterialSection.DisplacementScaling значение FDisplacementScaling()
804     Записывает в MaterialSection.DisplacementFadeRange значение FDisplacementFadeRange::Invalid()
808     Если (bPixelProgrammableRaster)
810       Записывает в MaterialDisplacementFadeOutSize значение 0.0f
815 Если (!bHasDynamicDisplacement)
817   Записывает в MaterialDisplacementFadeOutSize значение 0.0f
```

<a id="sym-1347861"></a>

## Nanite::FSceneProxyBase::SupportsAlwaysVisible

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 821 · function

```
bool Nanite::FSceneProxyBase::SupportsAlwaysVisible() const
```

AST · строки 821–850

```
823 Ветка препроцессора — #if WITH_EDITOR
826   Возвращает false
827   Ветка препроцессора — #else
828     Если (Nanite::GetSupportsCustomDepthRendering() && ShouldRenderCustomDepth())
831       Возвращает false
834     Если (GetLightingChannelMask() != GetDefaultLightingChannelMask())
837       Возвращает false
840     Объявляет — static bool bAllowStaticLighting = FReadOnlyCVARCache::AllowStaticLighting();
841     Если (bAllowStaticLighting)
844       Возвращает false
848     Возвращает true
```

<a id="sym-1347862"></a>

## Nanite::FSceneProxyBase::SetupRayTracingMaterials

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 853 · function

```
void Nanite::FSceneProxyBase::SetupRayTracingMaterials(TArray<FMeshBatch> & OutMaterials) const
```

AST · строки 853–876

```
855 Вызывает OutMaterials.SetNum(MaterialSections.Num())
857 Цикл — for (int32 SectionIndex = 0; SectionIndex < OutMaterials.Num(); ++SectionIndex)
859   Объявляет — const FMaterialSection& MaterialSection = MaterialSections[SectionIndex];
861   Объявляет — const bool bWireframe = false;
862   Объявляет — const bool bUseReversedIndices = false;
864   Объявляет — FMeshBatch& MeshBatch = OutMaterials[SectionIndex];
865   Объявляет — FMeshBatchElement& MeshBatchElement = MeshBatch.Elements[0];
867   Записывает в MeshBatch.VertexFactory значение GVertexFactoryResource.GetVertexFactory()
868   Записывает в MeshBatch.MaterialRenderProxy значение MaterialSection.ShadingMaterialProxy
869   Записывает в MeshBatch.bWireframe значение bWireframe
870   Записывает в MeshBatch.SegmentIndex значение SectionIndex
871   Записывает в MeshBatch.LODIndex значение 0
872   Записывает в MeshBatch.CastRayTracedShadow значение MaterialSection.bCastShadow && CastsDynamicShadow()
874   Записывает в MeshBatchElement.PrimitiveUniformBufferResource значение &GIdentityPrimitiveUniformBuffer
```

<a id="sym-1347863"></a>

## Nanite::FSceneProxy::FSceneProxy

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 879 · function

```
Nanite::FSceneProxy::FSceneProxy(const FMaterialAudit & MaterialAudit,const FStaticMeshSceneProxyDesc & ProxyDesc,const TSharedPtr<FInstanceDataSceneProxy,ESPMode::ThreadSafe> & InInstanceDataSceneProxy)
```

AST · строки 879–1142

```
880 Инициализирует — : FSceneProxyBase(ProxyDesc) , MeshInfo(ProxyDesc) , RenderData(ProxyDesc.GetStaticMesh()->GetRenderData()) , StaticMesh(ProxyDesc.GetStaticMesh()) , StaticMeshBounds(ProxyDesc.GetStaticMesh()->GetBounds()) #if NANITE_ENABLE_DEBUG_RENDERING , Owner(ProxyDesc.GetOwner()) , LightMapResolution(ProxyDesc.GetStaticLightMapResolution()) , BodySetup(ProxyDesc.GetBodySetup()) , CollisionTraceFlag(ECollisionTraceFlag::CTF_UseSimpleAndComplex) , CollisionResponse(ProxyDesc.GetCollisionResponseToChannels()) , ForcedLodModel(ProxyDesc.ForcedLodModel) , LODForCollision(ProxyDesc.GetStaticMesh()->LODForCollision) , bDrawMeshCollisionIfComplex(ProxyDesc.bDrawMeshCollisionIfComplex) , bDrawMeshCollisionIfSimple(ProxyDesc.bDrawMeshCollisionIfSimple)
897 Вызывает LLM_SCOPE_BYTAG(Nanite)
899 Объявляет — const bool bIsInstancedMesh = InInstanceDataSceneProxy.IsValid();
900 Если (bIsInstancedMesh)
903   Записывает в InstanceDataSceneProxy значение InInstanceDataSceneProxy
904   Вызывает SetupInstanceSceneDataBuffers(InstanceDataSceneProxy->GeInstanceSceneDataBuffers())
907 Записывает в Resources значение ProxyDesc.GetNaniteResources()
910 Вызывает checkSlow(Resources && Resources->PageStreamingStates.Num() > 0)
912 Записывает в DistanceFieldSelfShadowBias значение FMath::Max(ProxyDesc.bOverrideDistanceFieldSelfShadowBias ? ProxyDesc.DistanceFieldSelfShadowBias : ProxyDesc.GetStaticMesh()->DistanceFieldSelfShadowBias, 0.0f)
915 Записывает в bStaticElementsAlwaysUseProxyPrimitiveUniformBuffer значение true
918 Записывает в bVFRequiresPrimitiveUniformBuffer значение false
921 Записывает в bHasMaterialErrors значение false
923 Записывает в InstanceWPODisableDistance значение ProxyDesc.WorldPositionOffsetDisableDistance
924 Записывает в PixelProgrammableDistance значение ProxyDesc.NanitePixelProgrammableDistance
926 Вызывает SetWireframeColor(ProxyDesc.GetWireframeColor())
928 Объявляет — const bool bHasSurfaceStaticLighting = MeshInfo.GetLightMap() != nullptr || MeshInfo.GetShadowMap() != nullptr;
930 Объявляет — const uint32 FirstLODIndex = 0;
931 Объявляет — const FStaticMeshLODResources& MeshResources = RenderData->LODResources[FirstLODIndex];
932 Объявляет — const FStaticMeshSectionArray& MeshSections = MeshResources.Sections;
935 Записывает в DistanceFieldData значение MeshResources.DistanceFieldData
936 Записывает в CardRepresentationData значение MeshResources.CardRepresentationData
937 Записывает в bHasRuntimeCardRepresentationData значение false
939 Записывает в bEvaluateWorldPositionOffset значение ProxyDesc.bEvaluateWorldPositionOffset
941 Записывает в bCompatibleWithLumenCardSharing значение MaterialAudit.bCompatibleWithLumenCardSharing
943 Вызывает MaterialSections.SetNum(MeshSections.Num())
945 Цикл — for (int32 SectionIndex = 0; SectionIndex < MeshSections.Num(); ++SectionIndex)
947   Объявляет — const FStaticMeshSection& MeshSection = MeshSections[SectionIndex];
948   Объявляет — FMaterialSection& MaterialSection = MaterialSections[SectionIndex];
949   Записывает в MaterialSection.MaterialIndex значение MeshSection.MaterialIndex
950   Записывает в MaterialSection.bHidden значение false
951   Записывает в MaterialSection.bCastShadow значение MeshSection.bCastShadow
952   Ветка препроцессора — #if WITH_EDITORONLY_DATA
953     Записывает в MaterialSection.bSelected значение false
954     Если (GIsEditor)
956       Если (ProxyDesc.SelectedEditorMaterial != INDEX_NONE)
958         Записывает в MaterialSection.bSelected значение (ProxyDesc.SelectedEditorMaterial == MaterialSection.MaterialIndex)
960       Иначе
960         Если (ProxyDesc.SelectedEditorSection != INDEX_NONE)
962           Записывает в MaterialSection.bSelected значение (ProxyDesc.SelectedEditorSection == SectionIndex)
966       Если ((ProxyDesc.MaterialIndexPreview != INDEX_NONE) && (ProxyDesc.MaterialIndexPreview != MaterialSection.MaterialIndex))
968         Записывает в MaterialSection.bHidden значение true
972       Если ((ProxyDesc.SectionIndexPreview != INDEX_NONE) && (ProxyDesc.SectionIndexPreview != SectionIndex))
974         Записывает в MaterialSection.bHidden значение true
980   Записывает в MaterialMaxIndex значение FMath::Max(MaterialSection.MaterialIndex, MaterialMaxIndex)
982   Записывает в MaterialSection.bHasVoxels значение NaniteVoxelsSupported() && (Resources->VoxelMaterialsMask & (1ull << MaterialSection.MaterialIndex)) != 0
983   Записывает в MaterialSection.bHasCurves значение NaniteCurvesSupported() && Resources->NumInputCurves > 0
985   Объявляет — UMaterialInterface* ShadingMaterial = nullptr;
986   Если (!MaterialSection.bHidden)
989     Записывает в ShadingMaterial значение MaterialAudit.GetMaterial(MaterialSection.MaterialIndex)
991     Записывает в MaterialSection.LocalUVDensities значение MaterialAudit.GetLocalUVDensities(MaterialSection.MaterialIndex)
994     Записывает в MaterialSection.bHasPerInstanceRandomID значение MaterialAudit.HasPerInstanceRandomID(MaterialSection.MaterialIndex)
995     Записывает в MaterialSection.bHasPerInstanceCustomData значение MaterialAudit.HasPerInstanceCustomData(MaterialSection.MaterialIndex)
1000     Если (bIsInstancedMesh && ShadingMaterial && !ShadingMaterial->CheckMaterialUsage_Concurrent(MATUSAGE_InstancedStaticMeshes))
1002       Записывает в ShadingMaterial значение nullptr
1005     Если (bHasSurfaceStaticLighting && ShadingMaterial && !ShadingMaterial->CheckMaterialUsage_Concurrent(MATUSAGE_StaticLighting))
1007       Записывает в ShadingMaterial значение nullptr
1010     Если (MaterialSection.bHasVoxels && ShadingMaterial && !ShadingMaterial->CheckMaterialUsage_Concurrent(MATUSAGE_Voxels))
1012       Записывает в ShadingMaterial значение nullptr
1015     Если (MaterialSection.bHasCurves && ShadingMaterial && !ShadingMaterial->CheckMaterialUsage_Concurrent(MATUSAGE_Curves))
1017       Записывает в ShadingMaterial значение nullptr
1021   Если (ShadingMaterial == nullptr || ProxyDesc.UsePSOPrecacheFallbackMaterial())
1023     Объявляет — UMaterialInterface* FallbackMaterial = (ProxyDesc.UsePSOPrecacheFallbackMaterial() && UPSOPrecacheSettingsManager::GetFallbackMaterial()) ? UPSOPrecacheSettingsManager::GetFallbackMaterial() : UMaterial::GetDefaultMaterial(MD_Surface);
1024     Записывает в ShadingMaterial значение MaterialSection.bHidden ? GEngine->NaniteHiddenSectionMaterial.Get() : FallbackMaterial
1027   Записывает в MaterialSection.ShadingMaterialProxy значение ShadingMaterial->GetRenderProxy()
1028   Записывает в MaterialSection.bTranslucent значение MaterialAudit.HasTranslucency(MaterialSection.MaterialIndex)
1032 Вызывает OnMaterialsUpdated()
1035 Записывает в bSupportsDistanceFieldRepresentation значение CombinedMaterialRelevance.bOpaque && DistanceFieldData && DistanceFieldData->IsValid()
1035 Операция — ;
1038 Объявляет — int32 FirstAvailableLOD = 0;
1039 Цикл — for (; FirstAvailableLOD < RenderData->LODResources.Num(); FirstAvailableLOD++)
1041   Если (RenderData->LODResources[FirstAvailableLOD].GetNumVertices() > 0)
1043     Выходит из ближайшего цикла или switch — break;
1047 Объявляет — const int32 SMCurrentMinLOD = ProxyDesc.GetStaticMesh()->GetMinLODIdx();
1048 Объявляет — int32 EffectiveMinLOD = ProxyDesc.bOverrideMinLOD ? ProxyDesc.MinLOD : SMCurrentMinLOD;
1049 Записывает в ClampedMinLOD значение FMath::Clamp(EffectiveMinLOD, FirstAvailableLOD, RenderData->LODResources.Num() - 1)
1051 Ветка препроцессора — #if RHI_RAYTRACING
1052   Записывает в bSupportRayTracing значение IsRayTracingEnabled() && ProxyDesc.GetStaticMesh()->bSupportRayTracing
1054   Объявляет — const int32 RayTracingClampedMinLOD = RenderData->RayTracingProxy != nullptr && RenderData->RayTracingProxy->bUsingRenderingLODs ? ClampedMinLOD : 0;
1056   Если (bSupportRayTracing)
1058     Вызывает check(RenderData->RayTracingProxy != nullptr)
1060     Записывает в bHasRayTracingRepresentation значение RenderData->RayTracingProxy->LODs[RayTracingClampedMinLOD].VertexBuffers->StaticMeshVertexBuffer.GetNumVertices() > 0
1061     Записывает в bDynamicRayTracingGeometry значение false
1063     Объявляет — const bool bWantsRayTracingWPO = bEvaluateWorldPositionOffset && CombinedMaterialRelevance.bUsesWorldPositionOffset && ProxyDesc.bEvaluateWorldPositionOffsetInRayTracing;
1065     Если (bHasRayTracingRepresentation && bWantsRayTracingWPO && CVarRayTracingNaniteProxyMeshesWPO.GetValueOnAnyThread() != 0)
1068       Объявляет — bool bHasRayTracingRepresentationTmp;
1069       Объявляет — bool bDynamicRayTracingGeometryTmp;
1070       Вызывает GetStaticMeshRayTracingWPOConfig(bHasRayTracingRepresentationTmp, bDynamicRayTracingGeometryTmp)
1072       Записывает в bHasRayTracingRepresentation значение bHasRayTracingRepresentationTmp
1073       Записывает в bDynamicRayTracingGeometry значение bDynamicRayTracingGeometryTmp
1077   Если (bHasRayTracingRepresentation)
1080     Вызывает RayTracingFallbackLODs.Reserve(RenderData->RayTracingProxy->LODs.Num())
1082     Цикл — for (int32 LODIndex = 0; LODIndex < RenderData->RayTracingProxy->LODs.Num(); LODIndex++)
1084       Объявляет — const FStaticMeshRayTracingProxyLOD& RayTracingLOD = RenderData->RayTracingProxy->LODs[LODIndex];
1086       Операция — new (RayTracingFallbackLODs) FFallbackLODInfo(ProxyDesc, *RayTracingLOD.VertexBuffers, *RayTracingLOD.Sections, (*RenderData->RayTracingProxy->LODVertexFactories)[LODIndex], LODIndex, RayTracingClampedMinLOD)
1091 Ветка препроцессора — #if NANITE_ENABLE_DEBUG_RENDERING
1094   Вызывает FallbackLODs.Reserve(RenderData->LODResources.Num())
1096   Цикл — for (int32 LODIndex = 0; LODIndex < RenderData->LODResources.Num(); LODIndex++)
1098     Объявляет — const FStaticMeshLODResources& LOD = RenderData->LODResources[LODIndex];
1100     Операция — new (FallbackLODs) FFallbackLODInfo(ProxyDesc, LOD.VertexBuffers, LOD.Sections, RenderData->LODVertexFactories[LODIndex], LODIndex, ClampedMinLOD)
1105 Ветка препроцессора — #if NANITE_ENABLE_DEBUG_RENDERING
1106   Если (BodySetup)
1108     Записывает в CollisionTraceFlag значение BodySetup->GetCollisionTraceFlag()
1112 Записывает в FilterFlags значение bIsInstancedMesh ? EFilterFlags::InstancedStaticMesh : EFilterFlags::StaticMesh
1113 Обновляет FilterFlags операцией |= с ProxyDesc.Mobility == EComponentMobility::Static ? EFilterFlags::StaticMobility : EFilterFlags::NonStaticMobility
1115 Записывает в bReverseCulling значение ProxyDesc.bReverseCulling
1116 Записывает в bSupportsMaterialCache значение CombinedMaterialRelevance.bSamplesMaterialCache
1118 Записывает в bOpaqueOrMasked значение true
1119 Вызывает UpdateVisibleInLumenScene()
1121 Записывает в MeshPaintTextureResource значение ProxyDesc.GetMeshPaintTextureResource()
1122 Записывает в MeshPaintTextureCoordinateIndex значение ProxyDesc.MeshPaintTextureCoordinateIndex
1124 Если (ProxyDesc.ShouldCreateMaterialCacheProxy())
1126   Перебор — for (UMaterialCacheVirtualTexture* MaterialCacheTexture : ProxyDesc.MaterialCacheTextures)
1128     Если (FMaterialCacheVirtualTextureRenderProxy* RenderProxy = MaterialCacheTexture->CreateRenderProxy( ProxyDesc.MaterialCacheUVRegion, ProxyDesc.MaterialCacheTextureCoordinateIndex ))
1133       Вызывает MaterialCacheRenderProxies.Emplace(RenderProxy)
1137   Записывает в MaterialCacheDescriptor значение PackMaterialCacheDescriptor( UINT16_MAX, ProxyDesc.MaterialCacheTextureCoordinateIndex )
```

<a id="sym-1347864"></a>

## Nanite::FSceneProxy::FSceneProxy

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1144 · function

```
Nanite::FSceneProxy::FSceneProxy(const FMaterialAudit & MaterialAudit,const FInstancedStaticMeshSceneProxyDesc & InProxyDesc)
```

AST · строки 1144–1170

```
1145 Инициализирует — : FSceneProxy(MaterialAudit, InProxyDesc, InProxyDesc.InstanceDataSceneProxy)
1147 Вызывает LLM_SCOPE_BYTAG(Nanite)
1150 Записывает в bHasDeformableMesh значение false
1152 Ветка препроцессора — #if WITH_EDITOR
1153   Объявляет — const bool bSupportInstancePicking = HasPerInstanceHitProxies() && SMInstanceElementDataUtil::SMInstanceElementsEnabled();
1154   Записывает в HitProxyMode значение bSupportInstancePicking ? EHitProxyMode::PerInstance : EHitProxyMode::MaterialSection
1156   Если (HitProxyMode == EHitProxyMode::PerInstance)
1158     Записывает в bHasSelectedInstances значение InProxyDesc.bHasSelectedInstances
1160     Если (bHasSelectedInstances)
1163       Вызывает SetSelection_GameThread(true)
1168 Записывает в MinDrawDistance значение InProxyDesc.InstanceMinDrawDistance
1169 Записывает в EndCullDistance значение InProxyDesc.InstanceEndCullDistance
```

<a id="sym-1347865"></a>

## Nanite::FSceneProxy::FSceneProxy

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1172 · function

```
Nanite::FSceneProxy::FSceneProxy(const FMaterialAudit & MaterialAudit,UStaticMeshComponent * Component,const TSharedPtr<FInstanceDataSceneProxy,ESPMode::ThreadSafe> & InInstanceDataSceneProxy)
```

AST · строки 1172–1175

```
1173 Инициализирует — : FSceneProxy(MaterialAudit, FStaticMeshSceneProxyDesc(Component), InInstanceDataSceneProxy)
1174 Пустое тело функции.
```

<a id="sym-1347866"></a>

## Nanite::FSceneProxy::FSceneProxy

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1177 · function

```
Nanite::FSceneProxy::FSceneProxy(const FMaterialAudit & MaterialAudit,UInstancedStaticMeshComponent * Component)
```

AST · строки 1177–1180

```
1178 Инициализирует — : FSceneProxy(MaterialAudit, FInstancedStaticMeshSceneProxyDesc(Component))
1179 Пустое тело функции.
```

<a id="sym-1347867"></a>

## Nanite::FSceneProxy::FSceneProxy

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1182 · function

```
Nanite::FSceneProxy::FSceneProxy(const FMaterialAudit & MaterialAudit,UHierarchicalInstancedStaticMeshComponent * Component)
```

AST · строки 1182–1201

```
1183 Инициализирует — : FSceneProxy(MaterialAudit, static_cast<UInstancedStaticMeshComponent*>(Component))
1185 Записывает в bIsHierarchicalInstancedStaticMesh значение true
1187 Выбор ветви — switch (Component->GetViewRelevanceType())
1189   Ветка EHISMViewRelevanceType::Grass
1190     Записывает в FilterFlags значение EFilterFlags::Grass
1191     Записывает в bIsLandscapeGrass значение true
1192     Выходит из ближайшего цикла или switch — break;
1193   Ветка EHISMViewRelevanceType::Foliage
1194     Записывает в FilterFlags значение EFilterFlags::Foliage
1195     Выходит из ближайшего цикла или switch — break;
1196   Ветка default
1197     Записывает в FilterFlags значение EFilterFlags::InstancedStaticMesh
1198     Выходит из ближайшего цикла или switch — break;
1200 Обновляет FilterFlags операцией |= с Component->Mobility == EComponentMobility::Static ? EFilterFlags::StaticMobility : EFilterFlags::NonStaticMobility
```

<a id="sym-1347868"></a>

## Nanite::FSceneProxy::~FSceneProxy

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1203 · function

```
Nanite::FSceneProxy::~FSceneProxy()
```

AST · строки 1203–1215

```
1205 Ветка препроцессора — #if RHI_RAYTRACING
1206   Вызывает ReleaseDynamicRayTracingGeometries()
1209 Если (bHasRuntimeCardRepresentationData)
1211   Операция — delete CardRepresentationData
1212   Записывает в CardRepresentationData значение nullptr
1213   Записывает в bHasRuntimeCardRepresentationData значение false
```

<a id="sym-1347869"></a>

## Nanite::FSceneProxy::CreateRenderThreadResources

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1217 · function

```
void Nanite::FSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

AST · строки 1217–1235

```
1219 Вызывает check(Resources->RuntimeResourceID != INDEX_NONE && Resources->HierarchyOffset != INDEX_NONE)
1221 Ветка препроцессора — #if RHI_RAYTRACING
1222   Если (IsRayTracingAllowed())
1225     Записывает в RayTracingGeometryGroupHandle значение RenderData->RayTracingGeometryGroupHandle
1228   Если (IsRayTracingEnabled() && bDynamicRayTracingGeometry)
1230     Вызывает CreateDynamicRayTracingGeometries(RHICmdList)
1234 Записывает в MeshPaintTextureDescriptor значение MeshPaintVirtualTexture::GetTextureDescriptor(MeshPaintTextureResource, MeshPaintTextureCoordinateIndex)
```

<a id="sym-1347870"></a>

## Nanite::FSceneProxy::OnEvaluateWorldPositionOffsetChanged_RenderThread

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1237 · function

```
void Nanite::FSceneProxy::OnEvaluateWorldPositionOffsetChanged_RenderThread()
```

AST · строки 1237–1256

```
1239 Записывает в bHasVertexProgrammableRaster значение false
1240 Перебор — for (FMaterialSection& MaterialSection : MaterialSections)
1242   Объявляет — const bool bVertexProgrammable = MaterialSection.IsVertexProgrammableRaster(bEvaluateWorldPositionOffset);
1243   Объявляет — const bool bPixelProgrammable = MaterialSection.IsPixelProgrammableRaster();
1244   Если (bVertexProgrammable || bPixelProgrammable)
1246     Записывает в MaterialSection.RasterMaterialProxy значение MaterialSection.ShadingMaterialProxy
1247     Обновляет bHasVertexProgrammableRaster операцией |= с bVertexProgrammable
1249   Иначе
1251     Вызывает MaterialSection.ResetToDefaultMaterial(false, true)
1255 Вызывает GetRendererModule().RequestStaticMeshUpdate(GetPrimitiveSceneInfo())
```

<a id="sym-1347871"></a>

## Nanite::FSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1258 · function

```
SIZE_T Nanite::FSceneProxy::GetTypeHash() const
```

AST · строки 1258–1262

```
1260 Объявляет — static size_t UniquePointer;
1261 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1347872"></a>

## Nanite::FSceneProxy::GetViewRelevance

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1264 · function

```
FPrimitiveViewRelevance Nanite::FSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST с фрагментами · строки 1264–1349

```
1266 Вызывает LLM_SCOPE_BYTAG(Nanite)
1268 Ветка препроцессора — #if WITH_EDITOR
1269   Объявляет — const bool bOptimizedRelevance = false;
1270   Ветка препроцессора — #else
1271     Объявляет — const bool bOptimizedRelevance = true;
1274 Объявляет — FPrimitiveViewRelevance Result;
1275 Записывает в Result.bDrawRelevance значение IsShown(View) && !!View->Family->EngineShowFlags.NaniteMeshes
1276 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
1277 Записывает в Result.bRenderCustomDepth значение Nanite::GetSupportsCustomDepthRendering() && ShouldRenderCustomDepth()
1278 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
1281 Записывает в Result.bStaticRelevance значение true
1284 Записывает в Result.bRenderInMainPass значение true
1286 Если (bOptimizedRelevance)
1288   Вызывает CombinedMaterialRelevance.SetPrimitiveViewRelevance(Result)
1289   Записывает в Result.bVelocityRelevance значение DrawsVelocity()
1291 Иначе
1293   Ветка препроцессора — #if WITH_EDITOR
1295     Записывает в Result.bEditorVisualizeLevelInstanceRelevance значение IsEditingLevelInstanceChild()
1296     Записывает в Result.bEditorStaticSelectionRelevance значение (WantsEditorEffects() || IsSelected() || IsHovered())
1299   Ветка препроцессора — #if NANITE_ENABLE_DEBUG_RENDERING
1300     Объявляет — bool bDrawSimpleCollision = false, bDrawComplexCollision = false;
1301     Объявляет — const bool bInCollisionView = IsCollisionView(View->Family->EngineShowFlags, bDrawSimpleCollision, bDrawComplexCollision);
1302     Ветка препроцессора — #else
1303       Объявляет — bool bInCollisionView = false;
1307   Объявляет — bool bSetDynamicRelevance = false;
1308   Ветка препроцессора — #if !(UE_BUILD_SHIPPING) || WITH_EDITOR
1309     Обновляет bSetDynamicRelevance операцией |= с ( // Nanite doesn't respect rich view enabling dynamic relevancy. //IsRichView(*View->Family) || View->Family->EngineShowFlags.Collision || bInCollisionView || View->Family->EngineShowFlags.Bounds || View->Family->EngineShowFlags.VisualizeInstanceUpdates )
1318   Ветка препроцессора — #if NANITE_ENABLE_DEBUG_RENDERING
1319     Обновляет bSetDynamicRelevance операцией |= с bDrawMeshCollisionIfComplex || bDrawMeshCollisionIfSimple
1322   Если (bSetDynamicRelevance)
1324     Записывает в Result.bDynamicRelevance значение true
1326     Ветка препроцессора — #if NANITE_ENABLE_DEBUG_RENDERING
1328       Если (View->Family->EngineShowFlags.Collision || bInCollisionView)
1330         Записывает в Result.bDrawRelevance значение true
1335   Если (!View->Family->EngineShowFlags.Materials #if NANITE_ENABLE_DEBUG_RENDERING || bInCollisionView #endif )
1341     Записывает в Result.bOpaque значение true
1344   Вызывает CombinedMaterialRelevance.SetPrimitiveViewRelevance(Result)
1345   Записывает в Result.bVelocityRelevance значение Result.bOpaque && Result.bRenderInMainPass && DrawsVelocity()
1348 Возвращает Result
```

<a id="sym-1347873"></a>

## Nanite::FSceneProxy::GetLightRelevance

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1351 · function

```
void Nanite::FSceneProxy::GetLightRelevance(const FLightSceneProxy * LightSceneProxy,bool & bDynamic,bool & bRelevant,bool & bLightMapped,bool & bShadowMapped) const
```

AST · строки 1351–1359

```
1354 Объявляет — const ELightInteractionType InteractionType = MeshInfo.GetInteraction(LightSceneProxy).GetType();
1355 Записывает в bRelevant значение (InteractionType != LIT_CachedIrrelevant)
1356 Записывает в bDynamic значение (InteractionType == LIT_Dynamic)
1357 Записывает в bLightMapped значение (InteractionType == LIT_CachedLightMap || InteractionType == LIT_CachedIrrelevant)
1358 Записывает в bShadowMapped значение (InteractionType == LIT_CachedSignedDistanceFieldShadowMap2D)
```

<a id="sym-1347874"></a>

## Nanite::FSceneProxy::CreateHitProxies

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1363 · function

```
FORCENOINLINE HHitProxy * Nanite::FSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 1363–1366

```
1365 Возвращает FSceneProxy::CreateHitProxies(Component->GetPrimitiveComponentInterface(), OutHitProxies)
```

<a id="sym-1347875"></a>

## Nanite::FSceneProxy::CreateHitProxies

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1368 · function

```
FORCENOINLINE HHitProxy * Nanite::FSceneProxy::CreateHitProxies(IPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 1368–1403

```
1370 Вызывает LLM_SCOPE_BYTAG(Nanite)
1372 Выбор ветви — switch (HitProxyMode)
1374   Ветка FSceneProxyBase::EHitProxyMode::MaterialSection
1377     Цикл — for (int32 SectionIndex = 0; SectionIndex < MaterialSections.Num(); ++SectionIndex)
1379       Объявляет — FMaterialSection& Section = MaterialSections[SectionIndex];
1380       Объявляет — HHitProxy* ActorHitProxy = Component->CreateMeshHitProxy(SectionIndex, SectionIndex);
1382       Если (ActorHitProxy)
1384         Вызывает check(!Section.HitProxy)
1385         Записывает в Section.HitProxy значение ActorHitProxy
1386         Вызывает OutHitProxies.Add(ActorHitProxy)
1389     Выходит из ближайшего цикла или switch — break;
1392   Ветка FSceneProxyBase::EHitProxyMode::PerInstance
1395     Выходит из ближайшего цикла или switch — break;
1398   Ветка default
1399     Выходит из ближайшего цикла или switch — break;
1402 Возвращает Super::CreateHitProxies(Component, OutHitProxies)
```

<a id="sym-1347876"></a>

## Nanite::FSceneProxy::FMeshInfo::FMeshInfo

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1407 · function

```
Nanite::FSceneProxy::FMeshInfo::FMeshInfo(const FStaticMeshSceneProxyDesc & InProxyDesc)
```

Границы Ctags с фрагментами · строки 1407–1450

```
1409 Вызывает LLM_SCOPE_BYTAG(Nanite)
1412 Объявляет — const UStaticMeshComponent* Component = InProxyDesc.GetUStaticMeshComponent();
1413 Если (!Component)
1415   Завершает вызов без значения
1418 Если (Component->GetLightmapType() == ELightmapType::ForceVolumetric)
1420   Вызывает SetGlobalVolumeLightmap(true)
1422 Ветка препроцессора — #if WITH_EDITOR
1423   Объявляет — else if (Component && FStaticLightingSystemInterface::GetPrimitiveMeshMapBuildData(Component, 0))
1425   Объявляет — const FMeshMapBuildData* MeshMapBuildData = FStaticLightingSystemInterface::GetPrimitiveMeshMapBuildData(Component, 0);
1426   Если (MeshMapBuildData)
1428     Вызывает SetLightMap(MeshMapBuildData->LightMap)
1429     Вызывает SetShadowMap(MeshMapBuildData->ShadowMap)
1430     Вызывает SetResourceCluster(MeshMapBuildData->ResourceCluster)
1431     Записывает в bCanUsePrecomputedLightingParametersFromGPUScene значение true
1432     Записывает в IrrelevantLights значение MeshMapBuildData->IrrelevantLights
1436 Объявляет — else if (InProxyDesc.LODData.Num() > 0)
1438 Объявляет — const FStaticMeshComponentLODInfo& ComponentLODInfo = InProxyDesc.LODData[0];
1440 Объявляет — const FMeshMapBuildData* MeshMapBuildData = Component->GetMeshMapBuildData(ComponentLODInfo);
1441 Если (MeshMapBuildData)
1443   Вызывает SetLightMap(MeshMapBuildData->LightMap)
1444   Вызывает SetShadowMap(MeshMapBuildData->ShadowMap)
1445   Вызывает SetResourceCluster(MeshMapBuildData->ResourceCluster)
1446   Записывает в bCanUsePrecomputedLightingParametersFromGPUScene значение true
1447   Записывает в IrrelevantLights значение MeshMapBuildData->IrrelevantLights
```

<a id="sym-1347877"></a>

## Nanite::FSceneProxy::FMeshInfo::GetInteraction

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1452 · function

```
FLightInteraction Nanite::FSceneProxy::FMeshInfo::GetInteraction(const FLightSceneProxy * LightSceneProxy) const
```

Границы Ctags · строки 1452–1464

```
1455 Объявляет — ELightInteractionType LightInteraction = GetStaticInteraction(LightSceneProxy, IrrelevantLights);
1457 Если (LightInteraction != LIT_MAX)
1459   Возвращает FLightInteraction(LightInteraction)
1463 Возвращает FLightInteraction::Dynamic()
```

<a id="sym-1347878"></a>

## Nanite::FSceneProxy::FFallbackLODInfo::FFallbackLODInfo

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1470 · function

```
Nanite::FSceneProxy::FFallbackLODInfo::FFallbackLODInfo(const FStaticMeshSceneProxyDesc & InProxyDesc,const FStaticMeshVertexBuffers & InVertexBuffers,const FStaticMeshSectionArray & InSections,const FStaticMeshVertexFactories & InVertexFactories,int32 LODIndex,int32 InClampedMinLOD)
```

Границы Ctags · строки 1470–1563

```
1479 Если (LODIndex < InProxyDesc.LODData.Num() && LODIndex >= InClampedMinLOD)
1481   Объявляет — const FStaticMeshComponentLODInfo& ComponentLODInfo = InProxyDesc.LODData[LODIndex];
1484   Если (ComponentLODInfo.OverrideVertexColors)
1486     Объявляет — bool bBroken = false;
1487     Цикл — for (int32 SectionIndex = 0; SectionIndex < InSections.Num(); SectionIndex++)
1489       Объявляет — const FStaticMeshSection& Section = InSections[SectionIndex];
1490       Если (Section.MaxVertexIndex >= ComponentLODInfo.OverrideVertexColors->GetNumVertices())
1492         Записывает в bBroken значение true
1493         Выходит из ближайшего цикла или switch — break;
1496     Если (!bBroken)
1499       Записывает в OverrideColorVertexBuffer значение ComponentLODInfo.OverrideVertexColors
1500       Вызывает check(OverrideColorVertexBuffer->GetStride() == sizeof(FColor))
1502       Объявляет — TUniformBufferRef<FLocalVertexFactoryUniformShaderParameters>* UniformBufferPtr = &OverrideColorVFUniformBuffer;
1503       Объявляет — const FLocalVertexFactory* LocalVF = &InVertexFactories.VertexFactoryOverrideColorVertexBuffer;
1504       Объявляет — FColorVertexBuffer* VertexBuffer = OverrideColorVertexBuffer;
1507       Объявляет — FString ComponentPathName = InProxyDesc.GetPathName();
1508       Вызывает checkf(InVertexBuffers.PositionVertexBuffer.GetNumVertices() > 0, TEXT("LOD: %i of PathName: %s has an empty position stream."), LODIndex, *ComponentPathName)
1510       Вызывает ENQUEUE_RENDER_COMMAND(FLocalVertexFactoryCopyData)( [UniformBufferPtr, LocalVF, LODIndex, VertexBuffer, ComponentPathName] (FRHICommandListBase&) { if (RHISupportsManualVertexFetch(GMaxRHIShaderPlatform)) { checkf(LocalVF->GetTangentsSRV(), TEXT("LOD: %i of PathName: %s has a null tangents srv."), LODIndex, *ComponentPathName); checkf(LocalVF->GetTextureCoordinatesSRV(), TEXT("LOD: %i of PathName: %s has a null texcoord srv."), LODIndex, *ComponentPathName); } *UniformBufferPtr = CreateLocalVFUniformBuffer(LocalVF, LODIndex, VertexBuffer, 0, 0); })
1526 Вызывает Sections.Empty(InSections.Num())
1527 Цикл — for (int32 SectionIndex = 0; SectionIndex < InSections.Num(); SectionIndex++)
1529   Объявляет — const FStaticMeshSection& Section = InSections[SectionIndex];
1530   Объявляет — FSectionInfo SectionInfo;
1533   Объявляет — UMaterialInterface* Material = InProxyDesc.GetMaterial(Section.MaterialIndex, /*bDoingNaniteMaterialAudit*/ false, /*bIgnoreNaniteOverrideMaterials*/ true);
1534   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1535     Записывает в SectionInfo.MaterialIndex значение Section.MaterialIndex
1538   Если (Material == nullptr)
1540     Записывает в Material значение UMaterial::GetDefaultMaterial(MD_Surface)
1543   Записывает в SectionInfo.MaterialProxy значение Material->GetRenderProxy()
1546   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1547     Если (GIsEditor)
1549       Если (InProxyDesc.SelectedEditorMaterial >= 0)
1551         Записывает в SectionInfo.bSelected значение (InProxyDesc.SelectedEditorMaterial == Section.MaterialIndex)
1553       Иначе
1555         Записывает в SectionInfo.bSelected значение (InProxyDesc.SelectedEditorSection == SectionIndex)
1561   Вызывает Sections.Add(SectionInfo)
```

<a id="sym-1347879"></a>

## Nanite::FSceneProxy::FFallbackLODInfo::FFallbackLODInfo::__anon478a30bf0902

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1512 · function

```
Nanite::FSceneProxy::FFallbackLODInfo::FFallbackLODInfo::__anon478a30bf0902(FRHICommandListBase&)
```

Лямбда AST · строки 1512–1519

```
1511 Захват лямбды — [UniformBufferPtr, LocalVF, LODIndex, VertexBuffer, ComponentPathName]
1513 Если (RHISupportsManualVertexFetch(GMaxRHIShaderPlatform))
1515   Вызывает checkf(LocalVF->GetTangentsSRV(), TEXT("LOD: %i of PathName: %s has a null tangents srv."), LODIndex, *ComponentPathName)
1516   Вызывает checkf(LocalVF->GetTextureCoordinatesSRV(), TEXT("LOD: %i of PathName: %s has a null texcoord srv."), LODIndex, *ComponentPathName)
1518 Записывает в *UniformBufferPtr значение CreateLocalVFUniformBuffer(LocalVF, LODIndex, VertexBuffer, 0, 0)
```

<a id="sym-1347880"></a>

## Nanite::FSceneProxy::DrawStaticElements

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1567 · function

```
void Nanite::FSceneProxy::DrawStaticElements(FStaticPrimitiveDrawInterface * PDI)
```

AST · строки 1567–1571

```
1569 Объявляет — const FLightCacheInterface* LCI = &MeshInfo;
1570 Вызывает DrawStaticElementsInternal(PDI, LCI)
```

<a id="sym-1347881"></a>

## Nanite::FSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1575 · function

```
void Nanite::FSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 1575–1749

```
1578 Ветка препроцессора — #if WITH_EDITOR
1579   Вызывает LLM_SCOPE_BYTAG(Nanite)
1580   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_NaniteSceneProxy_GetMeshElements)
1582   Объявляет — const bool bIsLightmapSettingError = HasStaticLighting() && !HasValidSettingsForStaticLighting();
1583   Объявляет — const bool bProxyIsSelected = WantsEditorEffects() || IsSelected();
1584   Объявляет — const FEngineShowFlags& EngineShowFlags = ViewFamily.EngineShowFlags;
1586   Объявляет — bool bDrawSimpleCollision = false, bDrawComplexCollision = false;
1587   Объявляет — const bool bInCollisionView = IsCollisionView(EngineShowFlags, bDrawSimpleCollision, bDrawComplexCollision);
1589   Ветка препроцессора — #if NANITE_ENABLE_DEBUG_RENDERING
1591     Объявляет — FColor SimpleCollisionColor = FColor(157, 149, 223, 255);
1592     Объявляет — FColor ComplexCollisionColor = FColor(0, 255, 255, 255);
1596     Объявляет — UMaterial* ComplexCollisionMaterial = UMaterial::GetDefaultMaterial(MD_Surface);
1597     Объявляет — FLinearColor DrawCollisionColor = GetWireframeColor();
1600     Если (bInCollisionView)
1602       Записывает в ComplexCollisionMaterial значение GEngine->ShadedLevelColorationUnlitMaterial
1605     Иначе
1607       Записывает в ComplexCollisionMaterial значение GEngine->WireframeMaterial
1608       Записывает в DrawCollisionColor значение (CollisionTraceFlag == ECollisionTraceFlag::CTF_UseComplexAsSimple) ? SimpleCollisionColor : ComplexCollisionColor
1612     Объявляет — FColoredMaterialRenderProxy* ComplexCollisionMaterialInstance = new FColoredMaterialRenderProxy(ComplexCollisionMaterial->GetRenderProxy(), DrawCollisionColor);
1613     Вызывает Collector.RegisterOneFrameMaterialProxy(ComplexCollisionMaterialInstance)
1617     Объявляет — auto SimpleCollisionMaterialInstance = new FColoredMaterialRenderProxy( GEngine->ShadedLevelColorationUnlitMaterial->GetRenderProxy(), GetWireframeColor() );
1622     Вызывает Collector.RegisterOneFrameMaterialProxy(SimpleCollisionMaterialInstance)
1624     Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
1626       Если (VisibilityMap & (1 << ViewIndex))
1628         Если (AllowDebugViewmodes())
1631           Объявляет — bool bDrawComplexWireframeCollision = (EngineShowFlags.Collision && IsCollisionEnabled() && CollisionTraceFlag == ECollisionTraceFlag::CTF_UseComplexAsSimple);
1634           Обновляет bDrawComplexWireframeCollision операцией |= с (bDrawMeshCollisionIfComplex && CollisionTraceFlag != ECollisionTraceFlag::CTF_UseSimpleAsComplex)
1637           Обновляет bDrawComplexWireframeCollision операцией |= с (bDrawMeshCollisionIfSimple && CollisionTraceFlag == ECollisionTraceFlag::CTF_UseComplexAsSimple)
1640           Если (bDrawComplexWireframeCollision || (bInCollisionView && bDrawComplexCollision))
1643             Если (RenderData->LODResources.Num() > 0)
1646               Объявляет — int32 DrawLOD = FMath::Clamp(LODForCollision, 0, RenderData->LODResources.Num() - 1);
1647               Объявляет — const FStaticMeshLODResources& LODModel = RenderData->LODResources[DrawLOD];
1650               Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
1653                 Если (LODModel.Sections[SectionIndex].bEnableCollision)
1655                   Ветка препроцессора — #if WITH_EDITOR
1657                     Объявляет — const bool bSectionIsSelected = FallbackLODs[DrawLOD].Sections[SectionIndex].bSelected;
1658                     Ветка препроцессора — #else
1659                       Объявляет — const bool bSectionIsSelected = false;
1663                   Объявляет — const int32 NumMeshBatches = 1;
1664                   Цикл — for (int32 BatchIndex = 0; BatchIndex < NumMeshBatches; BatchIndex++)
1666                     Объявляет — FMeshBatch& CollisionElement = Collector.AllocateMesh();
1667                     Если (GetCollisionMeshElement(DrawLOD, BatchIndex, SectionIndex, SDPG_World, ComplexCollisionMaterialInstance, CollisionElement))
1669                       Вызывает Collector.AddMesh(ViewIndex, CollisionElement)
1670                       Вызывает INC_DWORD_STAT_BY(STAT_StaticMeshTriangles, CollisionElement.GetNumPrimitives())
1680         Объявляет — const bool bDrawSimpleWireframeCollision = (EngineShowFlags.Collision && IsCollisionEnabled() && CollisionTraceFlag != ECollisionTraceFlag::CTF_UseComplexAsSimple);
1682         Объявляет — const FInstanceSceneDataBuffers *InstanceSceneDataBuffers = GetInstanceSceneDataBuffers();
1684         Объявляет — int32 InstanceCount = 1;
1685         Если (InstanceSceneDataBuffers)
1687           Записывает в InstanceCount значение InstanceSceneDataBuffers->IsInstanceDataGPUOnly() ? 0 : InstanceSceneDataBuffers->GetNumInstances()
1690         Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceCount; InstanceIndex++)
1692           Объявляет — FMatrix InstanceToWorld = InstanceSceneDataBuffers ? InstanceSceneDataBuffers->GetInstanceToWorld(InstanceIndex) : GetLocalToWorld();
1694           Если ((bDrawSimpleCollision || bDrawSimpleWireframeCollision) && BodySetup)
1696             Если (FMath::Abs(InstanceToWorld.Determinant()) < UE_SMALL_NUMBER)
1702             Иначе
1704               Объявляет — const bool bDrawSolid = !bDrawSimpleWireframeCollision;
1706               Если (AllowDebugViewmodes() && bDrawSolid)
1708                 Объявляет — FTransform GeomTransform(InstanceToWorld);
1709                 Вызывает BodySetup->AggGeom.GetAggGeom(GeomTransform, GetWireframeColor().ToFColor(true), SimpleCollisionMaterialInstance, false, true, AlwaysHasVelocity(), ViewIndex, Collector)
1712               Иначе
1714                 Объявляет — FTransform GeomTransform(InstanceToWorld);
1715                 Вызывает BodySetup->AggGeom.GetAggGeom(GeomTransform, GetSelectionColor(SimpleCollisionColor, bProxyIsSelected, IsHovered()).ToFColor(true), nullptr, (Owner == nullptr), false, AlwaysHasVelocity(), ViewIndex, Collector)
1719               Если (StaticMesh->GetNavCollision() && StaticMesh->GetNavCollision()->IsDynamicObstacle())
1722                 Объявляет — FTransform GeomTransform(InstanceToWorld);
1723                 Объявляет — FColor NavCollisionColor = FColor(118, 84, 255, 255);
1724                 Вызывает StaticMesh->GetNavCollision()->DrawSimpleGeom(Collector.GetPDI(ViewIndex), GeomTransform, GetSelectionColor(NavCollisionColor, bProxyIsSelected, IsHovered()).ToFColor(true))
1729           Если (EngineShowFlags.MassProperties && DebugMassData.Num() > 0)
1731             Вызывает DebugMassData[0].DrawDebugMass(Collector.GetPDI(ViewIndex), FTransform(InstanceToWorld))
1734           Если (EngineShowFlags.StaticMeshes)
1736             Вызывает RenderBounds(Collector.GetPDI(ViewIndex), EngineShowFlags, GetBounds(), !Owner || IsSelected())
1739         Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1740           Если (EngineShowFlags.VisualizeInstanceUpdates && InstanceDataSceneProxy)
1742             Вызывает InstanceDataSceneProxy->DebugDrawInstanceChanges(Collector.GetPDI(ViewIndex), EngineShowFlags.Game ? SDPG_World : SDPG_Foreground)
```

<a id="sym-1347882"></a>

## Nanite::FSceneProxy::GetPreSkinnedLocalBounds

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1751 · function

```
void Nanite::FSceneProxy::GetPreSkinnedLocalBounds(FBoxSphereBounds & OutBounds) const
```

Выполняет присваивание OutBounds из StaticMeshBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1751–1754

```
1753 Записывает в OutBounds значение StaticMeshBounds
```

<a id="sym-1347883"></a>

## Nanite::FSceneProxy::GetCollisionMeshElement

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1760 · function

```
bool Nanite::FSceneProxy::GetCollisionMeshElement(int32 LODIndex,int32 BatchIndex,int32 SectionIndex,uint8 InDepthPriorityGroup,const FMaterialRenderProxy * RenderProxy,FMeshBatch & OutMeshBatch) const
```

AST · строки 1760–1842

```
1768 Объявляет — const FStaticMeshLODResources& LOD = RenderData->LODResources[LODIndex];
1769 Объявляет — const FStaticMeshVertexFactories& VFs = RenderData->LODVertexFactories[LODIndex];
1770 Объявляет — const FStaticMeshSection& Section = LOD.Sections[SectionIndex];
1772 Если (Section.NumTriangles == 0)
1774   Возвращает false
1777 Объявляет — const ::FVertexFactory* VertexFactory = nullptr;
1779 Объявляет — const FFallbackLODInfo& ProxyLODInfo = FallbackLODs[LODIndex];
1781 Объявляет — const bool bWireframe = false;
1782 Объявляет — const bool bUseReversedIndices = false;
1783 Объявляет — const bool bDitheredLODTransition = false;
1785 Вызывает SetMeshElementGeometrySource(Section, ProxyLODInfo.Sections[SectionIndex], LOD.IndexBuffer, LOD.AdditionalIndexBuffers, VertexFactory, bWireframe, bUseReversedIndices, OutMeshBatch)
1787 Объявляет — FMeshBatchElement& OutMeshBatchElement = OutMeshBatch.Elements[0];
1789 Если (ProxyLODInfo.OverrideColorVertexBuffer)
1791   Записывает в VertexFactory значение &VFs.VertexFactoryOverrideColorVertexBuffer
1793   Записывает в OutMeshBatchElement.VertexFactoryUserData значение ProxyLODInfo.OverrideColorVFUniformBuffer.GetReference()
1795 Иначе
1797   Записывает в VertexFactory значение &VFs.VertexFactory
1799   Записывает в OutMeshBatchElement.VertexFactoryUserData значение VFs.VertexFactory.GetUniformBuffer()
1802 Если (OutMeshBatchElement.NumPrimitives > 0)
1804   Записывает в OutMeshBatch.LODIndex значение LODIndex
1805   Записывает в OutMeshBatch.VisualizeLODIndex значение LODIndex
1806   Записывает в OutMeshBatch.VisualizeHLODIndex значение 0
1807   Записывает в OutMeshBatch.ReverseCulling значение IsReversedCullingNeeded(bUseReversedIndices)
1808   Записывает в OutMeshBatch.CastShadow значение false
1809   Записывает в OutMeshBatch.DepthPriorityGroup значение (ESceneDepthPriorityGroup)InDepthPriorityGroup
1810   Записывает в OutMeshBatch.LCI значение &MeshInfo
1811   Записывает в OutMeshBatch.VertexFactory значение VertexFactory
1812   Записывает в OutMeshBatch.MaterialRenderProxy значение RenderProxy
1813   Записывает в OutMeshBatchElement.MinVertexIndex значение Section.MinVertexIndex
1814   Записывает в OutMeshBatchElement.MaxVertexIndex значение Section.MaxVertexIndex
1815   Записывает в OutMeshBatchElement.VisualizeElementIndex значение SectionIndex
1817   Если (ForcedLodModel > 0)
1819     Записывает в OutMeshBatch.bDitheredLODTransition значение false
1821     Записывает в OutMeshBatchElement.MaxScreenSize значение 0.0f
1822     Записывает в OutMeshBatchElement.MinScreenSize значение -1.0f
1824   Иначе
1826     Записывает в OutMeshBatch.bDitheredLODTransition значение bDitheredLODTransition
1828     Записывает в OutMeshBatchElement.MaxScreenSize значение RenderData->ScreenSize[LODIndex].GetValue()
1829     Записывает в OutMeshBatchElement.MinScreenSize значение 0.0f
1830     Если (LODIndex < MAX_STATIC_MESH_LODS - 1)
1832       Записывает в OutMeshBatchElement.MinScreenSize значение RenderData->ScreenSize[LODIndex + 1].GetValue()
1836   Возвращает true
1838 Иначе
1840   Возвращает false
```

<a id="sym-1347884"></a>

## Nanite::FSceneProxy::GetInstanceDrawDistanceMinMax

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1846 · function

```
bool Nanite::FSceneProxy::GetInstanceDrawDistanceMinMax(FVector2f & OutDistanceMinMax) const
```

AST · строки 1846–1858

```
1848 Если (EndCullDistance > 0)
1850   Записывает в OutDistanceMinMax значение FVector2f(float(MinDrawDistance), float(EndCullDistance))
1851   Возвращает true
1853 Иначе
1855   Записывает в OutDistanceMinMax значение FVector2f(0.0f)
1856   Возвращает false
```

<a id="sym-1347885"></a>

## Nanite::FSceneProxy::GetInstanceWorldPositionOffsetDisableDistance

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1860 · function

```
bool Nanite::FSceneProxy::GetInstanceWorldPositionOffsetDisableDistance(float & OutWPODisableDistance) const
```

AST · строки 1860–1864

```
1862 Записывает в OutWPODisableDistance значение float(InstanceWPODisableDistance)
1863 Возвращает InstanceWPODisableDistance != 0
```

<a id="sym-1347886"></a>

## Nanite::FSceneProxy::SetWorldPositionOffsetDisableDistance_GameThread

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1866 · function

```
void Nanite::FSceneProxy::SetWorldPositionOffsetDisableDistance_GameThread(int32 NewValue)
```

AST · строки 1866–1885

```
1868 Вызывает ENQUEUE_RENDER_COMMAND(CmdSetWPODisableDistance)( [this, NewValue](FRHICommandList&) { const bool bUpdatePrimitiveData = InstanceWPODisableDistance != NewValue; const bool bUpdateDrawCmds = bUpdatePrimitiveData && (InstanceWPODisableDistance == 0 || NewValue == 0); if (bUpdatePrimitiveData) { InstanceWPODisableDistance = NewValue; GetScene().RequestUniformBufferUpdate(*GetPrimitiveSceneInfo()); GetScene().RequestGPUSceneUpdate(*GetPrimitiveSceneInfo(), EPrimitiveDirtyState::ChangedOther); if (bUpdateDrawCmds) { GetRendererModule().RequestStaticMeshUpdate(GetPrimitiveSceneInfo()); } } })
```

<a id="sym-1347887"></a>

## Nanite::FSceneProxy::SetWorldPositionOffsetDisableDistance_GameThread::__anon478a30bf0a02

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1870 · function

```
Nanite::FSceneProxy::SetWorldPositionOffsetDisableDistance_GameThread::__anon478a30bf0a02(FRHICommandList&)
```

Лямбда AST · строки 1870–1884

```
1869 Захват лямбды — [this, NewValue]
1871 Объявляет — const bool bUpdatePrimitiveData = InstanceWPODisableDistance != NewValue;
1872 Объявляет — const bool bUpdateDrawCmds = bUpdatePrimitiveData && (InstanceWPODisableDistance == 0 || NewValue == 0);
1874 Если (bUpdatePrimitiveData)
1876   Записывает в InstanceWPODisableDistance значение NewValue
1877   Вызывает GetScene().RequestUniformBufferUpdate(*GetPrimitiveSceneInfo())
1878   Вызывает GetScene().RequestGPUSceneUpdate(*GetPrimitiveSceneInfo(), EPrimitiveDirtyState::ChangedOther)
1879   Если (bUpdateDrawCmds)
1881     Вызывает GetRendererModule().RequestStaticMeshUpdate(GetPrimitiveSceneInfo())
```

<a id="sym-1347888"></a>

## Nanite::FSceneProxy::SetInstanceCullDistance_RenderThread

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1887 · function

```
void Nanite::FSceneProxy::SetInstanceCullDistance_RenderThread(float InStartCullDistance,float InEndCullDistance)
```

Выполняет присваивание EndCullDistance из InEndCullDistance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1887–1890

```
1889 Записывает в EndCullDistance значение InEndCullDistance
```

<a id="sym-1347889"></a>

## Nanite::FSceneProxy::GetInstanceDataUpdateTaskInfo

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1892 · function

```
FInstanceDataUpdateTaskInfo * Nanite::FSceneProxy::GetInstanceDataUpdateTaskInfo() const
```

AST · строки 1892–1895

```
1894 Возвращает InstanceDataSceneProxy ? InstanceDataSceneProxy->GetUpdateTaskInfo() : nullptr
```

<a id="sym-1347890"></a>

## Nanite::FSceneProxy::SetEvaluateWorldPositionOffsetInRayTracing

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1897 · function

```
void Nanite::FSceneProxy::SetEvaluateWorldPositionOffsetInRayTracing(FRHICommandListBase & RHICmdList,bool bEvaluate)
```

AST · строки 1897–1936

```
1899 Ветка препроцессора — #if RHI_RAYTRACING
1900   Если (!bSupportRayTracing)
1902     Завершает вызов без значения
1905   Объявляет — const int32 RayTracingClampedMinLOD = RenderData->RayTracingProxy->bUsingRenderingLODs ? ClampedMinLOD : 0;
1907   Записывает в bHasRayTracingRepresentation значение RenderData->RayTracingProxy->LODs[RayTracingClampedMinLOD].VertexBuffers->StaticMeshVertexBuffer.GetNumVertices() > 0
1909   Объявляет — const bool bWantsRayTracingWPO = bEvaluate && CombinedMaterialRelevance.bUsesWorldPositionOffset;
1911   Объявляет — bool bNewDynamicRayTracingGeometry = false;
1912   Если (bHasRayTracingRepresentation && bWantsRayTracingWPO && CVarRayTracingNaniteProxyMeshesWPO.GetValueOnAnyThread() != 0)
1915     Объявляет — bool bHasRayTracingRepresentationTmp;
1916     Объявляет — bool bDynamicRayTracingGeometryTmp;
1917     Вызывает GetStaticMeshRayTracingWPOConfig(bHasRayTracingRepresentationTmp, bDynamicRayTracingGeometryTmp)
1919     Записывает в bHasRayTracingRepresentation значение bHasRayTracingRepresentationTmp
1920     Записывает в bNewDynamicRayTracingGeometry значение bDynamicRayTracingGeometryTmp
1923   Если (!bDynamicRayTracingGeometry && bNewDynamicRayTracingGeometry)
1925     Записывает в bDynamicRayTracingGeometry значение bNewDynamicRayTracingGeometry
1926     Вызывает CreateDynamicRayTracingGeometries(RHICmdList)
1928   Иначе
1928     Если (bDynamicRayTracingGeometry && !bNewDynamicRayTracingGeometry)
1930       Вызывает ReleaseDynamicRayTracingGeometries()
1931       Записывает в bDynamicRayTracingGeometry значение bNewDynamicRayTracingGeometry
1934   Вызывает GetScene().UpdateCachedRayTracingState(this)
```

<a id="sym-1347891"></a>

## Nanite::FSceneProxy::HasRayTracingRepresentation

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1939 · function

```
bool Nanite::FSceneProxy::HasRayTracingRepresentation() const
```

AST · строки 1939–1944

```
1943 Возвращает bHasRayTracingRepresentation
```

<a id="sym-1347892"></a>

## Nanite::FSceneProxy::GetFirstValidRaytracingGeometryLODIndex

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1946 · function

```
int32 Nanite::FSceneProxy::GetFirstValidRaytracingGeometryLODIndex(ERayTracingMode RayTracingMode,bool bForDynamicUpdate) const
```

AST · строки 1946–1993

```
1948 Если (RayTracingMode != ERayTracingMode::Fallback)
1950   Вызывает checkf(!bForDynamicUpdate, TEXT("Nanite Ray Tracing is not compatible with dynamic BLAS update."))
1953   Возвращает 0
1956 Объявляет — FStaticMeshRayTracingProxyLODArray& RayTracingLODs = RenderData->RayTracingProxy->LODs;
1958 Объявляет — const int32 NumLODs = RayTracingLODs.Num();
1960 Объявляет — int32 RayTracingMinLOD = RenderData->RayTracingProxy->bUsingRenderingLODs ? RenderData->GetCurrentFirstLODIdx(ClampedMinLOD) : 0;
1961 Объявляет — int32 RayTracingLODBias = CVarRayTracingNaniteProxyMeshesLODBias.GetValueOnRenderThread();
1963 Ветка препроцессора — #if WITH_EDITOR
1964   Если (RenderData->RayTracingProxy->PreviewLODLevel >= 0)
1966     Записывает в RayTracingMinLOD значение FMath::Max(RayTracingMinLOD, RenderData->RayTracingProxy->PreviewLODLevel)
1967     Записывает в RayTracingLODBias значение 0
1972 Записывает в RayTracingMinLOD значение FMath::Clamp(RayTracingMinLOD + RayTracingLODBias, RayTracingMinLOD, NumLODs - 1)
1975 Цикл — for (int32 LODIndex = RayTracingMinLOD; LODIndex < NumLODs; ++LODIndex)
1977   Объявляет — const FRayTracingGeometry& RayTracingGeometry = *RayTracingLODs[LODIndex].RayTracingGeometry;
1978   Если (bForDynamicUpdate)
1980     Если (RenderData->RayTracingProxy->bUsingRenderingLODs || RayTracingLODs[LODIndex].bBuffersInlined || RayTracingLODs[LODIndex].AreBuffersStreamedIn())
1982       Возвращает LODIndex
1986   Иначе
1986     Если (RayTracingGeometry.IsValid() && !RayTracingGeometry.IsEvicted() && !RayTracingGeometry.HasPendingBuildRequest())
1988       Возвращает LODIndex
1992 Возвращает INDEX_NONE
```

<a id="sym-1347893"></a>

## Nanite::FSceneProxy::SetupFallbackRayTracingMaterials

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 1995 · function

```
void Nanite::FSceneProxy::SetupFallbackRayTracingMaterials(int32 LODIndex,TArray<FMeshBatch> & OutMaterials) const
```

AST · строки 1995–2032

```
1997 Объявляет — const FStaticMeshRayTracingProxyLOD& LOD = RenderData->RayTracingProxy->LODs[LODIndex];
1998 Объявляет — const FStaticMeshVertexFactories& VFs = (*RenderData->RayTracingProxy->LODVertexFactories)[LODIndex];
2000 Объявляет — const FFallbackLODInfo& FallbackLODInfo = RayTracingFallbackLODs[LODIndex];
2002 Вызывает OutMaterials.SetNum(FallbackLODInfo.Sections.Num())
2004 Цикл — for (int32 SectionIndex = 0; SectionIndex < OutMaterials.Num(); ++SectionIndex)
2006   Объявляет — const FStaticMeshSection& Section = (*LOD.Sections)[SectionIndex];
2007   Объявляет — const FFallbackLODInfo::FSectionInfo& SectionInfo = FallbackLODInfo.Sections[SectionIndex];
2009   Объявляет — FMeshBatch& MeshBatch = OutMaterials[SectionIndex];
2010   Объявляет — FMeshBatchElement& MeshBatchElement = MeshBatch.Elements[0];
2012   Объявляет — const bool bWireframe = false;
2013   Объявляет — const bool bUseReversedIndices = false;
2015   Вызывает SetMeshElementGeometrySource(Section, SectionInfo, *LOD.IndexBuffer, nullptr, &VFs.VertexFactory, bWireframe, bUseReversedIndices, MeshBatch)
2017   Записывает в MeshBatch.VertexFactory значение &VFs.VertexFactory
2018   Записывает в MeshBatchElement.VertexFactoryUserData значение VFs.VertexFactory.GetUniformBuffer()
2020   Записывает в MeshBatchElement.MinVertexIndex значение Section.MinVertexIndex
2021   Записывает в MeshBatchElement.MaxVertexIndex значение Section.MaxVertexIndex
2023   Записывает в MeshBatch.MaterialRenderProxy значение SectionInfo.MaterialProxy
2024   Записывает в MeshBatch.bWireframe значение bWireframe
2025   Записывает в MeshBatch.SegmentIndex значение SectionIndex
2026   Записывает в MeshBatch.LODIndex значение 0
2027   Записывает в MeshBatch.CastRayTracedShadow значение Section.bCastShadow && CastsDynamicShadow()
2028   Записывает в MeshBatch.bForceTwoSidedInRayTracing значение (Resources->VoxelMaterialsMask & (1ull << Section.MaterialIndex)) != 0
2030   Записывает в MeshBatchElement.PrimitiveUniformBufferResource значение &GIdentityPrimitiveUniformBuffer
```

<a id="sym-1347894"></a>

## Nanite::FSceneProxy::CreateDynamicRayTracingGeometries

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2034 · function

```
void Nanite::FSceneProxy::CreateDynamicRayTracingGeometries(FRHICommandListBase & RHICmdList)
```

AST · строки 2034–2059

```
2036 Вызывает check(bDynamicRayTracingGeometry)
2037 Вызывает check(DynamicRayTracingGeometries.IsEmpty())
2039 Объявляет — FStaticMeshRayTracingProxyLODArray& RayTracingLODs = RenderData->RayTracingProxy->LODs;
2041 Вызывает DynamicRayTracingGeometries.AddDefaulted(RayTracingLODs.Num())
2043 Объявляет — const int32 RayTracingMinLOD = RenderData->RayTracingProxy->bUsingRenderingLODs ? ClampedMinLOD : 0;
2045 Цикл — for (int32 LODIndex = RayTracingMinLOD; LODIndex < RayTracingLODs.Num(); LODIndex++)
2047   Объявляет — FRayTracingGeometryInitializer Initializer = RayTracingLODs[LODIndex].RayTracingGeometry->GetInitializer();
2048   Перебор — for (FRayTracingGeometrySegment& Segment : Initializer.Segments)
2050     Записывает в Segment.VertexBuffer значение nullptr
2052   Записывает в Initializer.bAllowUpdate значение true
2053   Записывает в Initializer.bFastBuild значение true
2054   Записывает в Initializer.Type значение ERayTracingGeometryInitializerType::Rendering
2056   Вызывает DynamicRayTracingGeometries[LODIndex].SetInitializer(MoveTemp(Initializer))
2057   Вызывает DynamicRayTracingGeometries[LODIndex].InitResource(RHICmdList)
```

<a id="sym-1347895"></a>

## Nanite::FSceneProxy::ReleaseDynamicRayTracingGeometries

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2061 · function

```
void Nanite::FSceneProxy::ReleaseDynamicRayTracingGeometries()
```

AST · строки 2061–2071

```
2063 Вызывает checkf(DynamicRayTracingGeometries.IsEmpty() || bDynamicRayTracingGeometry, TEXT("Proxy shouldn't have DynamicRayTracingGeometries since bDynamicRayTracingGeometry is false."))
2065 Перебор — for (auto& Geometry : DynamicRayTracingGeometries)
2067   Вызывает Geometry.ReleaseResource()
2070 Вызывает DynamicRayTracingGeometries.Empty()
```

<a id="sym-1347896"></a>

## Nanite::FSceneProxy::GetDynamicRayTracingInstances

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2073 · function

```
void Nanite::FSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

AST · строки 2073–2081

```
2075 Если (CVarRayTracingNaniteProxyMeshes.GetValueOnRenderThread() == 0)
2077   Завершает вызов без значения
2080 Возвращает GetDynamicRayTracingInstances_Internal(Collector, nullptr, true)
```

<a id="sym-1347897"></a>

## Nanite::FSceneProxy::GetDynamicRayTracingInstances_Internal

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2083 · function

```
void Nanite::FSceneProxy::GetDynamicRayTracingInstances_Internal(FRayTracingInstanceCollector & Collector,FRWBuffer * DynamicVertexBuffer,bool bUpdateRayTracingGeometry)
```

AST с фрагментами · строки 2083–2253

```
2085 Ветка препроцессора — #if DO_CHECK
2087   Если (!ensureMsgf(IsRayTracingRelevant() && bSupportRayTracing && bHasRayTracingRepresentation, TEXT("Nanite::FSceneProxy::GetDynamicRayTracingInstances(...) should only be called for proxies using dynamic raytracing geometry. ") TEXT("Ray tracing primitive gathering code may be wrong.")))
2091     Завершает вызов без значения
2098 Если (!bDynamicRayTracingGeometry)
2100   Завершает вызов без значения
2103 Вызывает checkf(!DynamicRayTracingGeometries.IsEmpty(), TEXT("Proxy should have entries in DynamicRayTracingGeometries when using the GetDynamicRayTracingInstances() code path."))
2105 Объявляет — TConstArrayView<const FSceneView*> Views = Collector.GetViews();
2106 Объявляет — const uint32 VisibilityMap = Collector.GetVisibilityMap();
2110 Объявляет — const int32 FirstActiveViewIndex = FMath::CountTrailingZeros(VisibilityMap);
2111 Вызывает checkf(Views.IsValidIndex(FirstActiveViewIndex), TEXT("There should be at least one active view when calling GetDynamicRayTracingInstances(...)."))
2115 Объявляет — bool bUseDynamicGeometry = bSplineMesh;
2117 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
2119   Если ((VisibilityMap & (1 << ViewIndex)) == 0)
2121     Переходит к следующей итерации — continue;
2124   Объявляет — const FSceneView& SceneView = *Views[ViewIndex];
2125   Объявляет — const FVector ViewCenter = SceneView.ViewMatrices.GetViewOrigin();
2127   Обновляет bUseDynamicGeometry операцией |= с ShouldStaticMeshEvaluateWPOInRayTracing(ViewCenter, GetBounds())
2130 Если (bUseDynamicGeometry && !RenderData->RayTracingProxy->bUsingRenderingLODs)
2134   Вызывает Collector.AddReferencedGeometryGroupForDynamicUpdate(RenderData->RayTracingGeometryGroupHandle)
2137 Объявляет — int32 ValidLODIndex = INDEX_NONE;
2141 Если (bUseDynamicGeometry)
2143   Записывает в ValidLODIndex значение GetFirstValidRaytracingGeometryLODIndex(ERayTracingMode::Fallback, /*bForDynamicUpdate*/ true)
2145   Если (ValidLODIndex == INDEX_NONE)
2148     Записывает в bUseDynamicGeometry значение false
2152 Если (!bUseDynamicGeometry)
2154   Записывает в ValidLODIndex значение GetFirstValidRaytracingGeometryLODIndex(ERayTracingMode::Fallback, /*bForDynamicUpdate*/ false)
2157 Если (ValidLODIndex == INDEX_NONE)
2161   Завершает вызов без значения
2164 Объявляет — FStaticMeshRayTracingProxyLOD& RayTracingLOD = RenderData->RayTracingProxy->LODs[ValidLODIndex];
2166 Объявляет — FRayTracingGeometry* DynamicRayTracingGeometry = nullptr;
2168 Если (bUseDynamicGeometry)
2170   Если (!ensure(DynamicRayTracingGeometries.IsValidIndex(ValidLODIndex)))
2172     Завершает вызов без значения
2175   Записывает в DynamicRayTracingGeometry значение &DynamicRayTracingGeometries[ValidLODIndex]
2177   Объявляет — const bool bNeedsUpdate = bUpdateRayTracingGeometry || (DynamicRayTracingGeometry->DynamicGeometrySharedBufferGenerationID != FRayTracingGeometry::NonSharedVertexBuffers) // was using shared VB but won't use it anymore so update once || !DynamicRayTracingGeometry->IsValid() || DynamicRayTracingGeometry->IsEvicted() || DynamicRayTracingGeometry->GetRequiresBuild();
2183   Записывает в bUpdateRayTracingGeometry значение bNeedsUpdate
2187 Объявляет — FRayTracingInstance RayTracingInstance;
2188 Записывает в RayTracingInstance.Geometry значение bUseDynamicGeometry ? DynamicRayTracingGeometry : RayTracingLOD.RayTracingGeometry
2190 Вызывает check(RayTracingInstance.Geometry->IsInitialized())
2192 Объявляет — const FInstanceSceneDataBuffers* InstanceSceneDataBuffers = GetInstanceSceneDataBuffers();
2193 Объявляет — const int32 InstanceCount = InstanceSceneDataBuffers ? InstanceSceneDataBuffers->GetNumInstances() : 1;
2196 Если (InstanceCount > 1)
2198   Объявляет — static bool bWarnOnce = true;
2199   Если (bWarnOnce)
2201     Записывает в bWarnOnce значение false
2202     Вызывает UE_LOGF(LogStaticMesh, Warning, "Nanite instanced static mesh using World Position Offset not supported in ray tracing yet (%ls).", *StaticMesh->GetPathName())
2205   Завершает вызов без значения
2209 Записывает в RayTracingInstance.NumTransforms значение 1
2211 Объявляет — const int32 NumRayTracingMaterialEntries = RayTracingFallbackLODs[ValidLODIndex].Sections.Num();
2214 Если (NumRayTracingMaterialEntries != CachedRayTracingMaterials.Num() || ValidLODIndex != CachedRayTracingMaterialsLODIndex)
2216   Вызывает CachedRayTracingMaterials.Reset()
2218   Вызывает SetupFallbackRayTracingMaterials(ValidLODIndex, CachedRayTracingMaterials)
2219   Записывает в CachedRayTracingMaterialsLODIndex значение ValidLODIndex
2221 Иначе
2224   Записывает в RayTracingInstance.bInstanceMaskAndFlagsDirty значение false
2227 Записывает в RayTracingInstance.MaterialsView значение CachedRayTracingMaterials
2229 Если (bUseDynamicGeometry && bUpdateRayTracingGeometry)
2231   Объявляет — const uint32 NumVertices = RayTracingLOD.VertexBuffers->PositionVertexBuffer.GetNumVertices();
2233   Объявляет — FRayTracingDynamicGeometryUpdateParams UpdateParams;
2234   Записывает в UpdateParams.MeshBatchesView значение CachedRayTracingMaterials
2235   Записывает в UpdateParams.NumVertices значение NumVertices
2236   Записывает в UpdateParams.VertexBufferSize значение NumVertices * (uint32)sizeof(FVector3f)
2237   Записывает в UpdateParams.NumTriangles значение DynamicRayTracingGeometry->GetInitializer().TotalPrimitiveCount
2238   Записывает в UpdateParams.Geometry значение DynamicRayTracingGeometry
2239   Записывает в UpdateParams.Buffer значение DynamicVertexBuffer
2241   Вызывает Collector.AddRayTracingGeometryUpdate(FirstActiveViewIndex, MoveTemp(UpdateParams))
2244 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
2246   Если ((VisibilityMap & (1 << ViewIndex)) == 0)
2248     Переходит к следующей итерации — continue;
2251   Вызывает Collector.AddRayTracingInstance(ViewIndex, RayTracingInstance)
```

<a id="sym-1347898"></a>

## Nanite::FSceneProxy::GetRayTracingPrimitiveFlags

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2255 · function

```
ERayTracingPrimitiveFlags Nanite::FSceneProxy::GetRayTracingPrimitiveFlags()
```

AST · строки 2255–2328

```
2257 Если (bDynamicRayTracingGeometry)
2260   Возвращает Super::GetRayTracingPrimitiveFlags()
2263 Если (!(IsVisibleInRayTracing() && ShouldRenderInMainPass() && (IsDrawnInGame() || AffectsIndirectLightingWhileHidden()|| CastsHiddenShadow())) && !IsRayTracingFarField())
2265   Возвращает ERayTracingPrimitiveFlags::Exclude
2268 Если (CVarRayTracingNaniteProxyMeshes.GetValueOnRenderThread() == 0 || !HasRayTracingRepresentation())
2270   Возвращает ERayTracingPrimitiveFlags::Exclude
2273 Объявляет — static const auto RayTracingStaticMeshesCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.RayTracing.Geometry.StaticMeshes"));
2275 Если (RayTracingStaticMeshesCVar && RayTracingStaticMeshesCVar->GetValueOnRenderThread() <= 0)
2277   Возвращает ERayTracingPrimitiveFlags::Exclude
2280 Объявляет — static const auto RayTracingHISMCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.RayTracing.Geometry.HierarchicalInstancedStaticMesh"));
2282 Если (bIsHierarchicalInstancedStaticMesh && RayTracingHISMCVar && RayTracingHISMCVar->GetValueOnRenderThread() <= 0)
2284   Возвращает ERayTracingPrimitiveFlags::Exclude
2287 Объявляет — static const auto RayTracingLandscapeGrassCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.RayTracing.Geometry.LandscapeGrass"));
2289 Если (bIsLandscapeGrass && RayTracingLandscapeGrassCVar && RayTracingLandscapeGrassCVar->GetValueOnRenderThread() <= 0)
2291   Возвращает ERayTracingPrimitiveFlags::Exclude
2294 Если (IsFirstPerson())
2297   Возвращает ERayTracingPrimitiveFlags::Exclude
2300 Объявляет — const ERayTracingMode NaniteRayTracingMode = GetRayTracingMode();
2301 Объявляет — const bool bIsRayTracingFarField = IsRayTracingFarField();
2304 Объявляет — const int32 ValidLODIndex = GetFirstValidRaytracingGeometryLODIndex(NaniteRayTracingMode);
2305 Если (ValidLODIndex == INDEX_NONE)
2309   Объявляет — ERayTracingPrimitiveFlags ResultFlags = ERayTracingPrimitiveFlags::Skip;
2311   Если (bIsRayTracingFarField)
2313     Обновляет ResultFlags операцией |= с ERayTracingPrimitiveFlags::FarField
2316   Возвращает ResultFlags
2320 Объявляет — ERayTracingPrimitiveFlags ResultFlags = ERayTracingPrimitiveFlags::CacheInstances;
2322 Если (bIsRayTracingFarField)
2324   Обновляет ResultFlags операцией |= с ERayTracingPrimitiveFlags::FarField
2327 Возвращает ResultFlags
```

<a id="sym-1347899"></a>

## Nanite::FSceneProxy::GetStaticRayTracingInstances

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2330 · function

```
void Nanite::FSceneProxy::GetStaticRayTracingInstances(FStaticRayTracingInstances & OutRayTracingInstances)
```

AST · строки 2330–2370

```
2332 Объявляет — const ERayTracingMode NaniteRayTracingMode = GetRayTracingMode();
2333 Объявляет — const bool bUsingNaniteRayTracing = NaniteRayTracingMode != ERayTracingMode::Fallback;
2336 Объявляет — const int32 ValidLODIndex = GetFirstValidRaytracingGeometryLODIndex(NaniteRayTracingMode);
2337 Если (ValidLODIndex == INDEX_NONE)
2339   Завершает вызов без значения
2342 Объявляет — FStaticRayTracingInstancesLOD& StaticRayTracingInstancesLOD = OutRayTracingInstances.LODs.AddDefaulted_GetRef();
2344 Объявляет — const FRayTracingGeometry* StaticRayTracingGeometry = nullptr;
2345 Объявляет — TArray<FMeshBatch> RayTracingMaterials;
2346 Если (bUsingNaniteRayTracing)
2348   Записывает в StaticRayTracingGeometry значение nullptr
2350   Вызывает SetupRayTracingMaterials(RayTracingMaterials)
2352 Иначе
2354   Объявляет — FStaticMeshRayTracingProxyLODArray& RayTracingLODs = RenderData->RayTracingProxy->LODs;
2355   Записывает в StaticRayTracingGeometry значение RayTracingLODs[ValidLODIndex].RayTracingGeometry
2357   Вызывает SetupFallbackRayTracingMaterials(ValidLODIndex, RayTracingMaterials)
2360 Если (RayTracingMaterials.IsEmpty())
2362   Завершает вызов без значения
2365 Объявляет — FRayTracingInstance& RayTracingInstance = StaticRayTracingInstancesLOD.Instances.AddDefaulted_GetRef();
2366 Записывает в RayTracingInstance.Geometry значение StaticRayTracingGeometry
2367 Записывает в RayTracingInstance.Materials значение MoveTemp(RayTracingMaterials)
2369 Записывает в RayTracingInstance.NumTransforms значение GetPrimitiveSceneInfo()->GetNumInstanceSceneDataEntries()
```

<a id="sym-1347900"></a>

## Nanite::FSceneProxy::GetRayTracingGeometryGroupHandle

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2372 · function

```
RayTracing::FGeometryGroupHandle Nanite::FSceneProxy::GetRayTracingGeometryGroupHandle() const
```

AST · строки 2372–2376

```
2374 Вызывает check(IsInRenderingThread() || IsInParallelRenderingThread())
2375 Возвращает RayTracingGeometryGroupHandle
```

<a id="sym-1347901"></a>

## Nanite::FSceneProxy::SetMeshElementGeometrySource

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2384 · function

```
uint32 Nanite::FSceneProxy::SetMeshElementGeometrySource(const FStaticMeshSection & Section,const FFallbackLODInfo::FSectionInfo & SectionInfo,const FRawStaticIndexBuffer & IndexBuffer,const FAdditionalStaticMeshIndexBuffers * AdditionalIndexBuffers,const::FVertexFactory * VertexFactory,bool bWireframe,bool bUseReversedIndices,FMeshBatch & OutMeshElement) const
```

AST · строки 2384–2435

```
2394 Если (Section.NumTriangles == 0)
2396   Возвращает 0
2399 Объявляет — FMeshBatchElement& OutMeshBatchElement = OutMeshElement.Elements[0];
2400 Объявляет — uint32 NumPrimitives = 0;
2402 Если (bWireframe)
2404   Если (AdditionalIndexBuffers && AdditionalIndexBuffers->WireframeIndexBuffer.IsInitialized())
2406     Записывает в OutMeshElement.Type значение PT_LineList
2407     Записывает в OutMeshBatchElement.FirstIndex значение 0
2408     Записывает в OutMeshBatchElement.IndexBuffer значение &AdditionalIndexBuffers->WireframeIndexBuffer
2409     Записывает в NumPrimitives значение AdditionalIndexBuffers->WireframeIndexBuffer.GetNumIndices() / 2
2411   Иначе
2413     Записывает в OutMeshBatchElement.FirstIndex значение 0
2414     Записывает в OutMeshBatchElement.IndexBuffer значение &IndexBuffer
2415     Записывает в NumPrimitives значение IndexBuffer.GetNumIndices() / 3
2417     Записывает в OutMeshElement.Type значение PT_TriangleList
2418     Записывает в OutMeshElement.bWireframe значение true
2419     Записывает в OutMeshElement.bDisableBackfaceCulling значение true
2422 Иначе
2424   Записывает в OutMeshElement.Type значение PT_TriangleList
2426   Записывает в OutMeshBatchElement.IndexBuffer значение bUseReversedIndices ? &AdditionalIndexBuffers->ReversedIndexBuffer : &IndexBuffer
2427   Записывает в OutMeshBatchElement.FirstIndex значение Section.FirstIndex
2428   Записывает в NumPrimitives значение Section.NumTriangles
2431 Записывает в OutMeshBatchElement.NumPrimitives значение NumPrimitives
2432 Записывает в OutMeshElement.VertexFactory значение VertexFactory
2434 Возвращает NumPrimitives
```

<a id="sym-1347902"></a>

## Nanite::FSceneProxy::IsReversedCullingNeeded

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2437 · function

```
bool Nanite::FSceneProxy::IsReversedCullingNeeded(bool bUseReversedIndices) const
```

AST · строки 2437–2444

```
2442 Объявляет — const bool bReverseNeeded = IsCullingReversedByComponent() != IsLocalToWorldDeterminantNegative();
2443 Возвращает bReverseNeeded && !bUseReversedIndices
```

<a id="sym-1347903"></a>

## Nanite::FSceneProxy::GetResourceMeshInfo

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2448 · function

```
FResourceMeshInfo Nanite::FSceneProxy::GetResourceMeshInfo() const
```

AST · строки 2448–2481

```
2450 Объявляет — FResourceMeshInfo OutInfo;
2452 Записывает в OutInfo.NumClusters значение Resources->NumClusters
2453 Записывает в OutInfo.NumNodes значение Resources->NumHierarchyNodes
2454 Записывает в OutInfo.NumVertices значение Resources->NumInputVertices
2455 Записывает в OutInfo.NumTriangles значение Resources->NumInputTriangles
2456 Записывает в OutInfo.NumCurves значение Resources->NumInputCurves
2457 Записывает в OutInfo.NumMaterials значение MaterialMaxIndex + 1
2458 Записывает в OutInfo.DebugName значение StaticMesh->GetFName()
2460 Записывает в OutInfo.NumResidentClusters значение Resources->NumResidentClusters
2462 Записывает в OutInfo.bAssembly значение Resources->AssemblyTransforms.Num() > 0
2465 Объявляет — const uint32 FirstLODIndex = 0;
2466 Объявляет — const FStaticMeshLODResources& MeshResources = RenderData->LODResources[FirstLODIndex];
2467 Объявляет — const FStaticMeshSectionArray& MeshSections = MeshResources.Sections;
2469 Записывает в OutInfo.NumSegments значение MeshSections.Num()
2471 Вызывает OutInfo.SegmentMapping.Init(INDEX_NONE, MaterialMaxIndex + 1)
2473 Цикл — for (int32 SectionIndex = 0; SectionIndex < MeshSections.Num(); ++SectionIndex)
2475   Объявляет — const FStaticMeshSection& MeshSection = MeshSections[SectionIndex];
2476   Записывает в OutInfo.SegmentMapping[MeshSection.MaterialIndex] значение SectionIndex
2480 Возвращает MoveTemp(OutInfo)
```

<a id="sym-1347904"></a>

## Nanite::FSceneProxy::GetResourcePrimitiveInfo

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2483 · function

```
FResourcePrimitiveInfo Nanite::FSceneProxy::GetResourcePrimitiveInfo() const
```

Возвращает результат FResourcePrimitiveInfo с аргументами *Resources. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2483–2486

```
2485 Возвращает FResourcePrimitiveInfo(*Resources)
```

<a id="sym-1347905"></a>

## Nanite::FSceneProxy::GetMeshCardRepresentation

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2488 · function

```
const FCardRepresentationData * Nanite::FSceneProxy::GetMeshCardRepresentation() const
```

AST · строки 2488–2491

```
2490 Возвращает CardRepresentationData
```

<a id="sym-1347906"></a>

## Nanite::FSceneProxy::GetDistanceFieldAtlasData

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2493 · function

```
void Nanite::FSceneProxy::GetDistanceFieldAtlasData(const FDistanceFieldVolumeData * & OutDistanceFieldData,float & SelfShadowBias) const
```

AST · строки 2493–2497

```
2495 Записывает в OutDistanceFieldData значение DistanceFieldData
2496 Записывает в SelfShadowBias значение DistanceFieldSelfShadowBias
```

<a id="sym-1347907"></a>

## Nanite::FSceneProxy::HasDistanceFieldRepresentation

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2499 · function

```
bool Nanite::FSceneProxy::HasDistanceFieldRepresentation() const
```

AST · строки 2499–2502

```
2501 Возвращает CastsDynamicShadow() && AffectsDistanceFieldLighting() && DistanceFieldData
```

<a id="sym-1347908"></a>

## Nanite::FSceneProxy::GetLightMapCoordinateIndex

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2504 · function

```
int32 Nanite::FSceneProxy::GetLightMapCoordinateIndex() const
```

AST · строки 2504–2508

```
2506 Объявляет — const int32 LightMapCoordinateIndex = StaticMesh != nullptr ? StaticMesh->GetLightMapCoordinateIndex() : INDEX_NONE;
2507 Возвращает LightMapCoordinateIndex
```

<a id="sym-1347909"></a>

## Nanite::FSceneProxy::IsCollisionView

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2510 · function

```
bool Nanite::FSceneProxy::IsCollisionView(const FEngineShowFlags & EngineShowFlags,bool & bDrawSimpleCollision,bool & bDrawComplexCollision) const
```

AST · строки 2510–2533

```
2512 Записывает в bDrawSimpleCollision значение bDrawComplexCollision = false
2514 Объявляет — const bool bInCollisionView = EngineShowFlags.CollisionVisibility || EngineShowFlags.CollisionPawn;
2516 Ветка препроцессора — #if NANITE_ENABLE_DEBUG_RENDERING
2518   Если (bInCollisionView && IsCollisionEnabled())
2521     Объявляет — bool bHasResponse = EngineShowFlags.CollisionPawn && CollisionResponse.GetResponse(ECC_Pawn) != ECR_Ignore;
2522     Обновляет bHasResponse операцией |= с EngineShowFlags.CollisionVisibility && CollisionResponse.GetResponse(ECC_Visibility) != ECR_Ignore
2524     Если (bHasResponse)
2527       Записывает в bDrawComplexCollision значение (EngineShowFlags.CollisionVisibility && CollisionTraceFlag != ECollisionTraceFlag::CTF_UseSimpleAsComplex) || (EngineShowFlags.CollisionPawn && CollisionTraceFlag == ECollisionTraceFlag::CTF_UseComplexAsSimple)
2528       Записывает в bDrawSimpleCollision значение (EngineShowFlags.CollisionPawn && CollisionTraceFlag != ECollisionTraceFlag::CTF_UseComplexAsSimple) || (EngineShowFlags.CollisionVisibility && CollisionTraceFlag == ECollisionTraceFlag::CTF_UseSimpleAsComplex)
2532 Возвращает bInCollisionView
```

<a id="sym-1347910"></a>

## Nanite::FSceneProxy::GetMemoryFootprint

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2535 · function

```
uint32 Nanite::FSceneProxy::GetMemoryFootprint() const
```

AST · строки 2535–2538

```
2537 Возвращает sizeof( *this ) + GetAllocatedSize()
```

<a id="sym-1347911"></a>

## Nanite::FSkinnedSceneProxy::FSkinnedSceneProxy

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2540 · function

```
Nanite::FSkinnedSceneProxy::FSkinnedSceneProxy(const FMaterialAudit & MaterialAudit,const USkinnedMeshComponent * InComponent,FSkeletalMeshRenderData * InRenderData,bool bAllowScaling)
```

AST · строки 2540–2543

```
2541 Инициализирует — : FSkinnedSceneProxy(MaterialAudit, FSkinnedMeshSceneProxyDesc(InComponent), InRenderData, bAllowScaling)
2542 Пустое тело функции.
```

<a id="sym-1347912"></a>

## Nanite::FSkinnedSceneProxy::FSkinnedSceneProxy

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2545 · function

```
Nanite::FSkinnedSceneProxy::FSkinnedSceneProxy(const FMaterialAudit & MaterialAudit,const FSkinnedMeshSceneProxyDesc & InMeshDesc,FSkeletalMeshRenderData * InRenderData,bool bAllowScaling)
```

AST · строки 2545–2702

```
2551 Инициализирует — : FSceneProxyBase(InMeshDesc) , Resources(InRenderData->NaniteResourcesPtr.Get()) , MeshObject(InMeshDesc.MeshObject) , SkinnedAsset(InMeshDesc.GetSkinnedAsset()) , SceneExtensionProxy(MeshObject->CreateSceneExtensionProxy(SkinnedAsset, bAllowScaling)) , RenderData(InRenderData) #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) , DebugDrawColor(InMeshDesc.GetDebugDrawColor()) , bDrawDebugSkeleton(InMeshDesc.ShouldDrawDebugSkeleton())
2562 Вызывает LLM_SCOPE_BYTAG(Nanite)
2564 Вызывает check(MeshObject->IsNaniteMesh())
2567 Вызывает checkSlow(Resources && Resources->PageStreamingStates.Num() > 0)
2569 Записывает в bEvaluateWorldPositionOffset значение InMeshDesc.EvaluateWorldPositionOffset()
2570 Записывает в InstanceWPODisableDistance значение static_cast<uint32>(FMath::Max(0, InMeshDesc.WorldPositionOffsetDisableDistance))
2573 Записывает в bSkinnedMesh значение true
2575 Если (bIsAlwaysVisible && (!InMeshDesc.bAllowAlwaysVisible || NumLODs > 1))
2577   Записывает в bIsAlwaysVisible значение false
2581 Записывает в bStaticElementsAlwaysUseProxyPrimitiveUniformBuffer значение true
2584 Записывает в bVFRequiresPrimitiveUniformBuffer значение false
2586 Записывает в PixelProgrammableDistance значение InMeshDesc.NanitePixelProgrammableDistance
2588 Записывает в bCompatibleWithLumenCardSharing значение MaterialAudit.bCompatibleWithLumenCardSharing
2591 Вызывает InMeshDesc.GetPreSkinnedLocalBounds(PreSkinnedLocalBounds)
2593 Если (InMeshDesc.bPerBoneMotionBlur)
2595   Записывает в bAlwaysHasVelocity значение true
2598 Объявляет — const uint32 FirstLODIndex = 0;
2599 Объявляет — const FSkeletalMeshLODRenderData& MeshResources = RenderData->LODRenderData[FirstLODIndex];
2600 Объявляет — const FSkeletalMeshLODInfo& MeshInfo = *(SkinnedAsset->GetLODInfo(FirstLODIndex));
2602 Объявляет — const TArray<FSkelMeshRenderSection>& MeshSections = MeshResources.RenderSections;
2603 Объявляет — uint32 SectionNumTwoSidedTriangles = 0;
2604 Объявляет — uint32 SectionNumTriangles = 0;
2606 Вызывает MaterialSections.SetNum(MeshSections.Num())
2608 Цикл — for (int32 SectionIndex = 0; SectionIndex < MeshSections.Num(); ++SectionIndex)
2610   Объявляет — const FSkelMeshRenderSection& MeshSection = MeshSections[SectionIndex];
2611   Объявляет — FMaterialSection& MaterialSection = MaterialSections[SectionIndex];
2612   Записывает в MaterialSection.MaterialIndex значение MeshSection.MaterialIndex
2613   Записывает в MaterialSection.bCastShadow значение MeshSection.bCastShadow
2614   Ветка препроцессора — #if WITH_EDITORONLY_DATA
2615     Записывает в MaterialSection.bSelected значение false
2623   Объявляет — int32 UseMaterialIndex = MaterialSection.MaterialIndex;
2625   Если (SectionIndex < MeshInfo.LODMaterialMap.Num() && SkinnedAsset->IsValidMaterialIndex(MeshInfo.LODMaterialMap[SectionIndex]))
2627     Записывает в UseMaterialIndex значение MeshInfo.LODMaterialMap[SectionIndex]
2628     Записывает в UseMaterialIndex значение FMath::Clamp(UseMaterialIndex, 0, SkinnedAsset->GetNumMaterials())
2633   Записывает в MaterialMaxIndex значение FMath::Max(MaterialSection.MaterialIndex, MaterialMaxIndex)
2635   Записывает в MaterialSection.bHasVoxels значение NaniteVoxelsSupported() && (Resources->VoxelMaterialsMask & (1ull << MaterialSection.MaterialIndex)) != 0
2636   Записывает в MaterialSection.bHasCurves значение NaniteCurvesSupported() && Resources->NumInputCurves > 0
2639   Записывает в MaterialSection.bHidden значение MeshObject->IsMaterialHidden(FirstLODIndex, UseMaterialIndex) || MeshSection.bDisabled
2642   Объявляет — UMaterialInterface* ShadingMaterial = InMeshDesc.GetMaterial(UseMaterialIndex);
2650   Объявляет — bool bValidUsage = ShadingMaterial && ShadingMaterial->CheckMaterialUsage_Concurrent(MATUSAGE_SkeletalMesh) && ShadingMaterial->CheckMaterialUsage_Concurrent(MATUSAGE_Nanite);
2652   Если (MaterialSection.bHasVoxels && ShadingMaterial && !ShadingMaterial->CheckMaterialUsage_Concurrent(MATUSAGE_Voxels))
2654     Записывает в bValidUsage значение false
2657   Если (MaterialSection.bHasCurves && ShadingMaterial && !ShadingMaterial->CheckMaterialUsage_Concurrent(MATUSAGE_Curves))
2659     Записывает в bValidUsage значение false
2662   Если (ShadingMaterial == nullptr || !bValidUsage || InMeshDesc.UsePSOPrecacheFallbackMaterial())
2664     Объявляет — UMaterialInterface* FallbackMaterial = (InMeshDesc.UsePSOPrecacheFallbackMaterial() && UPSOPrecacheSettingsManager::GetFallbackMaterial()) ? UPSOPrecacheSettingsManager::GetFallbackMaterial() : UMaterial::GetDefaultMaterial(MD_Surface);
2665     Записывает в ShadingMaterial значение MaterialSection.bHidden ? GEngine->NaniteHiddenSectionMaterial.Get() : FallbackMaterial
2668   Записывает в MaterialSection.ShadingMaterialProxy значение ShadingMaterial->GetRenderProxy()
2670   Записывает в MaterialSection.LocalUVDensities значение MaterialAudit.GetLocalUVDensities(UseMaterialIndex)
2672   Обновляет SectionNumTwoSidedTriangles операцией += с ShadingMaterial->IsTwoSided() ? MeshSection.NumTriangles : 0
2673   Обновляет SectionNumTriangles операцией += с MeshSection.NumTriangles
2678 Объявляет — const bool bMostlyTwoSided = SectionNumTwoSidedTriangles * 4 >= SectionNumTriangles;
2681 Вызывает OnMaterialsUpdated()
2684 Записывает в bSupportsDistanceFieldRepresentation значение false
2686 Ветка препроцессора — #if RHI_RAYTRACING
2690 Записывает в FilterFlags значение EFilterFlags::SkeletalMesh
2691 Обновляет FilterFlags операцией |= с InMeshDesc.Mobility == EComponentMobility::Static ? EFilterFlags::StaticMobility : EFilterFlags::NonStaticMobility
2693 Записывает в bReverseCulling значение false
2695 Ветка препроцессора — #if RHI_RAYTRACING
2696   Записывает в bHasRayTracingRepresentation значение IsRayTracingAllowed() && SkinnedAsset->GetSupportRayTracing()
2699 Записывает в bOpaqueOrMasked значение true
2700 Вызывает UpdateVisibleInLumenScene()
2701 Вызывает UpdateLumenCardsFromBounds(bMostlyTwoSided)
```

<a id="sym-1347913"></a>

## Nanite::FSkinnedSceneProxy::~FSkinnedSceneProxy

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2704 · function

```
Nanite::FSkinnedSceneProxy::~FSkinnedSceneProxy()
```

AST · строки 2704–2706

```
2705 Пустое тело функции.
```

<a id="sym-1347914"></a>

## Nanite::FSkinnedSceneProxy::CreateRenderThreadResources

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2708 · function

```
void Nanite::FSkinnedSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

AST · строки 2708–2722

```
2710 Вызывает check(Resources->RuntimeResourceID != INDEX_NONE && Resources->HierarchyOffset != INDEX_NONE)
2711 Вызывает SceneExtensionProxy->CreateRenderThreadResources(GetScene(), RHICmdList)
2713 Ветка препроцессора — #if RHI_RAYTRACING
2714   Если (IsRayTracingAllowed())
2717     Записывает в RayTracingGeometryGroupHandle значение RenderData->RayTracingGeometryGroupHandle
2721 Вызывает FSkinnedSceneProxyDelegates::OnCreateRenderThreadResources.Broadcast(this)
```

<a id="sym-1347915"></a>

## Nanite::FSkinnedSceneProxy::DestroyRenderThreadResources

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2724 · function

```
void Nanite::FSkinnedSceneProxy::DestroyRenderThreadResources()
```

AST · строки 2724–2728

```
2726 Вызывает SceneExtensionProxy->DestroyRenderThreadResources()
2727 Вызывает FSkinnedSceneProxyDelegates::OnDestroyRenderThreadResources.Broadcast(this)
```

<a id="sym-1347916"></a>

## Nanite::FSkinnedSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2730 · function

```
SIZE_T Nanite::FSkinnedSceneProxy::GetTypeHash() const
```

AST · строки 2730–2734

```
2732 Объявляет — static size_t UniquePointer;
2733 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1347917"></a>

## Nanite::FSkinnedSceneProxy::GetViewRelevance

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2736 · function

```
FPrimitiveViewRelevance Nanite::FSkinnedSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST с фрагментами · строки 2736–2790

```
2738 Вызывает LLM_SCOPE_BYTAG(Nanite)
2740 Объявляет — FPrimitiveViewRelevance Result;
2741 Записывает в Result.bDrawRelevance значение IsShown(View) && !!View->Family->EngineShowFlags.NaniteMeshes
2742 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
2743 Записывает в Result.bRenderCustomDepth значение Nanite::GetSupportsCustomDepthRendering() && ShouldRenderCustomDepth()
2744 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
2747 Записывает в Result.bStaticRelevance значение true
2750 Записывает в Result.bRenderInMainPass значение true
2752 Ветка препроцессора — #if WITH_EDITOR
2754   Записывает в Result.bEditorVisualizeLevelInstanceRelevance значение IsEditingLevelInstanceChild()
2755   Записывает в Result.bEditorStaticSelectionRelevance значение (WantsEditorEffects() || IsSelected() || IsHovered())
2758 Объявляет — const auto& EngineShowFlags = View->Family->EngineShowFlags;
2760 Объявляет — const auto IsDynamic = [&] { #if !(UE_BUILD_SHIPPING) || WITH_EDITOR return IsRichView(*View->Family) || EngineShowFlags.Bones || EngineShowFlags.Collision || EngineShowFlags.Bounds || IsSelected() #if WITH_EDITORONLY_DATA || MeshObject->SelectedEditorMaterial != -1 || MeshObject->SelectedEditorSection != -1 #endif || GetGPUSkinCacheVisualizationData().IsActive(); #else return false; #endif };
2778 Записывает в Result.bDynamicRelevance значение IsDynamic()
2780 Вызывает CombinedMaterialRelevance.SetPrimitiveViewRelevance(Result)
2781 Записывает в Result.bVelocityRelevance значение DrawsVelocity()
2783 Если (NumLODs > 1)
2786   Вызывает MeshObject->UpdateMinDesiredLODLevel(View, GetBounds())
2789 Возвращает Result
```

<a id="sym-1347918"></a>

## Nanite::FSkinnedSceneProxy::GetViewRelevance::__anon478a30bf0b02

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2761 · function

```
Nanite::FSkinnedSceneProxy::GetViewRelevance::__anon478a30bf0b02
```

Лямбда AST с фрагментами · строки 2761–2776

```
2760 Захват лямбды — [&]
2762 Ветка препроцессора — #if !(UE_BUILD_SHIPPING) || WITH_EDITOR
2763   Возвращает IsRichView(*View->Family) || EngineShowFlags.Bones || EngineShowFlags.Collision || EngineShowFlags.Bounds || IsSelected() #if WITH_EDITORONLY_DATA || MeshObject->SelectedEditorMaterial != -1 || MeshObject->SelectedEditorSection != -1 #endif || GetGPUSkinCacheVisualizationData().IsActive()
2773   Ветка препроцессора — #else
2774     Возвращает false
```

<a id="sym-1347919"></a>

## Nanite::FSkinnedSceneProxy::CreateHitProxies

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2794 · function

```
HHitProxy * Nanite::FSkinnedSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 2794–2831

```
2796 Вызывает LLM_SCOPE_BYTAG(Nanite)
2798 Выбор ветви — switch (HitProxyMode)
2800   Ветка FSceneProxyBase::EHitProxyMode::MaterialSection
2802     Если (Component->GetOwner())
2805       Цикл — for (int32 SectionIndex = 0; SectionIndex < MaterialSections.Num(); ++SectionIndex)
2807         Объявляет — FMaterialSection& Section = MaterialSections[SectionIndex];
2809         Объявляет — HHitProxy* ActorHitProxy = nullptr;
2810         Если (Component->GetOwner())
2812           Записывает в ActorHitProxy значение new HActor(Component->GetOwner(), Component, Component->HitProxyPriority, SectionIndex, SectionIndex)
2815         Если (ActorHitProxy)
2817           Вызывает check(!Section.HitProxy)
2818           Записывает в Section.HitProxy значение ActorHitProxy
2819           Вызывает OutHitProxies.Add(ActorHitProxy)
2823     Выходит из ближайшего цикла или switch — break;
2826   Ветка default
2827     Выходит из ближайшего цикла или switch — break;
2830 Возвращает Super::CreateHitProxies(Component, OutHitProxies)
```

<a id="sym-1347920"></a>

## Nanite::FSkinnedSceneProxy::DrawStaticElements

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2835 · function

```
void Nanite::FSkinnedSceneProxy::DrawStaticElements(FStaticPrimitiveDrawInterface * PDI)
```

AST · строки 2835–2839

```
2837 Объявляет — const FLightCacheInterface* LCI = nullptr;
2838 Вызывает DrawStaticElementsInternal(PDI, LCI)
```

<a id="sym-1347921"></a>

## Nanite::FSkinnedSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2841 · function

```
void Nanite::FSkinnedSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 2841–2887

```
2843 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2844   Если (!MeshObject)
2846     Завершает вызов без значения
2849   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SkeletalMesh)
2851   Объявляет — const FEngineShowFlags& EngineShowFlags = ViewFamily.EngineShowFlags;
2853   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
2855     Если (VisibilityMap & (1 << ViewIndex))
2857       Если (EngineShowFlags.MassProperties && DebugMassData.Num() > 0)
2859         Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
2860         Если (MeshObject->GetComponentSpaceTransforms())
2862           Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = *MeshObject->GetComponentSpaceTransforms();
2864           Перебор — for (const FDebugMassData& DebugMass : DebugMassData)
2866             Если (ComponentSpaceTransforms.IsValidIndex(DebugMass.BoneIndex))
2868               Объявляет — const FTransform BoneToWorld = ComponentSpaceTransforms[DebugMass.BoneIndex] * FTransform(GetLocalToWorld());
2869               Вызывает DebugMass.DrawDebugMass(PDI, BoneToWorld)
2875       Если (ViewFamily.EngineShowFlags.SkeletalMeshes)
2877         Вызывает RenderBounds(Collector.GetPDI(ViewIndex), ViewFamily.EngineShowFlags, GetBounds(), IsSelected())
2880       Если (ViewFamily.EngineShowFlags.Bones || bDrawDebugSkeleton)
2882         Вызывает DebugDrawSkeleton(ViewIndex, Collector, ViewFamily.EngineShowFlags)
```

<a id="sym-1347922"></a>

## Nanite::FSkinnedSceneProxy::GetPreSkinnedLocalBounds

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2889 · function

```
void Nanite::FSkinnedSceneProxy::GetPreSkinnedLocalBounds(FBoxSphereBounds & OutBounds) const
```

Выполняет присваивание OutBounds из PreSkinnedLocalBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2889–2892

```
2891 Записывает в OutBounds значение PreSkinnedLocalBounds
```

<a id="sym-1347923"></a>

## Nanite::FSkinnedSceneProxy::DebugDrawSkeleton

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2894 · function

```
void Nanite::FSkinnedSceneProxy::DebugDrawSkeleton(int32 ViewIndex,FMeshElementCollector & Collector,const FEngineShowFlags & EngineShowFlags) const
```

AST · строки 2894–2962

```
2896 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2897   Если (!MeshObject->GetComponentSpaceTransforms())
2899     Завершает вызов без значения
2902   Объявляет — FMatrix ProxyLocalToWorld = GetLocalToWorld();
2904   Если (ProxyLocalToWorld.GetScaledAxis(EAxis::X).IsNearlyZero(UE_SMALL_NUMBER) && ProxyLocalToWorld.GetScaledAxis(EAxis::Y).IsNearlyZero(UE_SMALL_NUMBER) && ProxyLocalToWorld.GetScaledAxis(EAxis::Z).IsNearlyZero(UE_SMALL_NUMBER))
2909     Завершает вызов без значения
2912   Объявляет — FMatrix WorldToLocal = GetLocalToWorld().InverseFast();
2913   Объявляет — FTransform LocalToWorldTransform(ProxyLocalToWorld);
2915   Объявляет — auto MakeRandomColorForSkeleton = [](uint32 InUID) { FRandomStream Stream((int32)InUID); const uint8 Hue = (uint8)(Stream.FRand() * 255.f); return FLinearColor::MakeFromHSV8(Hue, 255, 255); };
2922   Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
2923   Объявляет — TArray<FTransform>& ComponentSpaceTransforms = *MeshObject->GetComponentSpaceTransforms();
2925   Цикл — for (int32 Index = 0; Index < ComponentSpaceTransforms.Num(); ++Index)
2927     Объявляет — const int32 ParentIndex = SkinnedAsset->GetRefSkeleton().GetParentIndex(Index);
2928     Объявляет — FVector Start, End;
2930     Объявляет — FLinearColor LineColor = DebugDrawColor.Get(MakeRandomColorForSkeleton(GetPrimitiveComponentId().PrimIDValue));
2931     Объявляет — const FTransform Transform = ComponentSpaceTransforms[Index] * LocalToWorldTransform;
2933     Если (ParentIndex >= 0)
2935       Записывает в Start значение (ComponentSpaceTransforms[ParentIndex] * LocalToWorldTransform).GetLocation()
2936       Записывает в End значение Transform.GetLocation()
2938     Иначе
2940       Записывает в Start значение LocalToWorldTransform.GetLocation()
2941       Записывает в End значение Transform.GetLocation()
2944     Если (EngineShowFlags.Bones || bDrawDebugSkeleton)
2946       Если (CVarDebugDrawSimpleBones.GetValueOnRenderThread() != 0)
2948         Вызывает PDI->DrawLine(Start, End, LineColor, SDPG_Foreground, 0.0f, 1.0f)
2950       Иначе
2952         Вызывает SkeletalDebugRendering::DrawWireBone(PDI, Start, End, LineColor, SDPG_Foreground)
2955       Если (CVarDebugDrawBoneAxes.GetValueOnRenderThread() != 0)
2957         Вызывает SkeletalDebugRendering::DrawAxes(PDI, Transform, SDPG_Foreground)
```

<a id="sym-1347924"></a>

## Nanite::FSkinnedSceneProxy::DebugDrawSkeleton::__anon478a30bf0c02

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2916 · function

```
Nanite::FSkinnedSceneProxy::DebugDrawSkeleton::__anon478a30bf0c02(uint32 InUID)
```

Лямбда AST · строки 2916–2920

```
2915 Захват лямбды — []
2917 Объявляет — FRandomStream Stream((int32)InUID);
2918 Объявляет — const uint8 Hue = (uint8)(Stream.FRand() * 255.f);
2919 Возвращает FLinearColor::MakeFromHSV8(Hue, 255, 255)
```

<a id="sym-1347925"></a>

## Nanite::FSkinnedSceneProxy::GetFirstValidStaticRayTracingGeometryLODIndex

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2966 · function

```
int32 Nanite::FSkinnedSceneProxy::GetFirstValidStaticRayTracingGeometryLODIndex() const
```

AST · строки 2966–2987

```
2969 Объявляет — const int32 RayTracingLODBias = CVarRayTracingNaniteProxyMeshesLODBias.GetValueOnRenderThread();
2971 Объявляет — int32 RayTracingMinLOD = RenderData->CurrentFirstLODIdx;
2972 Записывает в RayTracingMinLOD значение FMath::Clamp(RayTracingMinLOD + RayTracingLODBias, RayTracingMinLOD, NumLODs - 1)
2975 Цикл — for (int32 LODIndex = RayTracingMinLOD; LODIndex < NumLODs; ++LODIndex)
2977   Объявляет — const FSkeletalMeshLODRenderData& LODData = RenderData->LODRenderData[LODIndex];
2978   Объявляет — const FRayTracingGeometry& RayTracingGeometry = LODData.StaticRayTracingGeometry;
2980   Если (RayTracingGeometry.IsValid() && !RayTracingGeometry.IsEvicted() && !RayTracingGeometry.HasPendingBuildRequest())
2982     Возвращает LODIndex
2986 Возвращает INDEX_NONE
```

<a id="sym-1347926"></a>

## Nanite::FSkinnedSceneProxy::SetupFallbackRayTracingMaterials

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 2989 · function

```
void Nanite::FSkinnedSceneProxy::SetupFallbackRayTracingMaterials(int32 LODIndex,bool bUseStaticRayTracingGeometry,bool bWillCacheInstance,TArray<FMeshBatch> & OutMaterials) const
```

AST · строки 2989–3024

```
2991 Объявляет — const FSkeletalMeshLODRenderData& LODData = RenderData->LODRenderData[LODIndex];
2993 Вызывает OutMaterials.SetNum(LODData.RenderSections.Num())
2995 Цикл — for (int32 SectionIndex = 0; SectionIndex < OutMaterials.Num(); ++SectionIndex)
2997   Объявляет — const bool bWireframe = false;
2999   Объявляет — const FSkelMeshRenderSection& RenderSection = LODData.RenderSections[SectionIndex];
3000   Объявляет — const FMaterialSection& MaterialSection = MaterialSections[SectionIndex];
3002   Объявляет — FMeshBatch& MeshBatch = OutMaterials[SectionIndex];
3003   Записывает в MeshBatch.Type значение PT_TriangleList
3004   Записывает в MeshBatch.VertexFactory значение bUseStaticRayTracingGeometry ? MeshObject->GetStaticSkinVertexFactory(LODIndex, SectionIndex, ESkinVertexFactoryMode::RayTracing) : MeshObject->GetSkinVertexFactory(nullptr, LODIndex, SectionIndex, ESkinVertexFactoryMode::RayTracing)
3007   Вызывает check(MeshBatch.VertexFactory != nullptr)
3009   Записывает в MeshBatch.MaterialRenderProxy значение MaterialSection.ShadingMaterialProxy
3010   Записывает в MeshBatch.bWireframe значение bWireframe
3011   Записывает в MeshBatch.SegmentIndex значение SectionIndex
3012   Записывает в MeshBatch.LODIndex значение bWillCacheInstance ? 0 : LODIndex
3013   Записывает в MeshBatch.CastRayTracedShadow значение RenderSection.bCastShadow && CastsDynamicShadow()
3014   Записывает в MeshBatch.bForceTwoSidedInRayTracing значение (Resources->VoxelMaterialsMask & (1ull << RenderSection.MaterialIndex)) != 0
3016   Объявляет — FMeshBatchElement& MeshBatchElement = MeshBatch.Elements[0];
3017   Записывает в MeshBatchElement.IndexBuffer значение LODData.MultiSizeIndexContainer.GetIndexBuffer()
3018   Записывает в MeshBatchElement.FirstIndex значение RenderSection.BaseIndex
3019   Записывает в MeshBatchElement.MinVertexIndex значение RenderSection.GetVertexBufferIndex()
3020   Записывает в MeshBatchElement.MaxVertexIndex значение RenderSection.GetVertexBufferIndex() + RenderSection.GetNumVertices() - 1
3021   Записывает в MeshBatchElement.NumPrimitives значение RenderSection.NumTriangles
3022   Записывает в MeshBatchElement.PrimitiveUniformBuffer значение GetUniformBuffer()
```

<a id="sym-1347927"></a>

## Nanite::FSkinnedSceneProxy::GetDynamicRayTracingInstances

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3026 · function

```
void Nanite::FSkinnedSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

AST · строки 3026–3117

```
3028 Если (!CVarRayTracingNaniteSkinnedProxyMeshes.GetValueOnRenderThread())
3030   Завершает вызов без значения
3033 Если (MeshObject->GetRayTracingLOD() < RenderData->CurrentFirstLODIdx)
3035   Завершает вызов без значения
3038 Объявляет — TConstArrayView<const FSceneView*> Views = Collector.GetViews();
3039 Объявляет — const uint32 VisibilityMap = Collector.GetVisibilityMap();
3043 Объявляет — const int32 FirstActiveViewIndex = FMath::CountTrailingZeros(VisibilityMap);
3044 Вызывает checkf(Views.IsValidIndex(FirstActiveViewIndex), TEXT("There should be at least one active view when calling GetDynamicRayTracingInstances(...)."))
3048 Объявляет — FRayTracingGeometry* RayTracingGeometryToUpdate = MeshObject->GetRayTracingGeometry();
3050 Если (RayTracingGeometryToUpdate)
3053   Объявляет — bool bRequiresUpdate = RayTracingGeometryToUpdate->GetRequiresUpdate() || !RayTracingGeometryToUpdate->IsValid() || RayTracingGeometryToUpdate->IsEvicted();
3057   Если (bRequiresUpdate)
3060     Объявляет — FRayTracingDynamicGeometryUpdateParams UpdateParams;
3061     Записывает в UpdateParams.Geometry значение RayTracingGeometryToUpdate
3063     Вызывает Collector.AddRayTracingGeometryUpdate(FirstActiveViewIndex, MoveTemp(UpdateParams))
3069 Объявляет — const bool bUseStaticRayTracingGeometry = RayTracingGeometryToUpdate == nullptr;
3071 Объявляет — const FRayTracingGeometry* RayTracingGeometry = bUseStaticRayTracingGeometry ? MeshObject->GetStaticRayTracingGeometry() : RayTracingGeometryToUpdate;
3073 Если (RayTracingGeometry == nullptr)
3075   Завершает вызов без значения
3079 Объявляет — const int32 LODIndex = MeshObject->GetRayTracingLOD();
3080 Вызывает check(LODIndex < RenderData->LODRenderData.Num())
3081 Объявляет — const FSkeletalMeshLODRenderData& LODData = RenderData->LODRenderData[LODIndex];
3083 Вызывает check(LODData.RenderSections.Num() > 0)
3084 Вызывает check(LODData.RenderSections.Num() == RayTracingGeometry->GetInitializer().Segments.Num())
3086 Объявляет — FRayTracingInstance RayTracingInstance;
3087 Записывает в RayTracingInstance.Geometry значение RayTracingGeometry
3089 Записывает в RayTracingInstance.NumTransforms значение GetPrimitiveSceneInfo()->GetNumInstanceSceneDataEntries()
3092 Если (LODIndex != CachedRayTracingMaterialsLODIndex)
3094   Вызывает CachedRayTracingMaterials.Reset()
3095   Вызывает SetupFallbackRayTracingMaterials(LODIndex, bUseStaticRayTracingGeometry, /*bWillCacheInstance*/ false, CachedRayTracingMaterials)
3096   Записывает в CachedRayTracingMaterialsLODIndex значение LODIndex
3098 Иначе
3100   Вызывает check(RenderData->LODRenderData[LODIndex].RenderSections.Num() == CachedRayTracingMaterials.Num())
3103   Записывает в RayTracingInstance.bInstanceMaskAndFlagsDirty значение false
3106 Записывает в RayTracingInstance.MaterialsView значение CachedRayTracingMaterials
3108 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
3110   Если ((VisibilityMap & (1 << ViewIndex)) == 0)
3112     Переходит к следующей итерации — continue;
3115   Вызывает Collector.AddRayTracingInstance(ViewIndex, RayTracingInstance)
```

<a id="sym-1347928"></a>

## Nanite::FSkinnedSceneProxy::GetRayTracingPrimitiveFlags

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3119 · function

```
ERayTracingPrimitiveFlags Nanite::FSkinnedSceneProxy::GetRayTracingPrimitiveFlags()
```

AST · строки 3119–3194

```
3121 Если (CVarRayTracingNaniteSkinnedProxyMeshes.GetValueOnRenderThread() == 0 || CVarRayTracingNaniteProxyMeshes.GetValueOnRenderThread() == 0)
3123   Возвращает ERayTracingPrimitiveFlags::Exclude
3126 Если (bDynamicRayTracingGeometry)
3129   Возвращает Super::GetRayTracingPrimitiveFlags()
3132 Если (!HasRayTracingRepresentation())
3134   Возвращает ERayTracingPrimitiveFlags::Exclude
3137 Если (!(IsVisibleInRayTracing() && ShouldRenderInMainPass() && (IsDrawnInGame() || AffectsIndirectLightingWhileHidden() || CastsHiddenShadow())) && !IsRayTracingFarField())
3139   Возвращает ERayTracingPrimitiveFlags::Exclude
3142 Объявляет — static const auto RayTracingSkeletalMeshesCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.RayTracing.Geometry.SkeletalMeshes"));
3144 Если (RayTracingSkeletalMeshesCVar && RayTracingSkeletalMeshesCVar->GetValueOnRenderThread() <= 0)
3146   Возвращает ERayTracingPrimitiveFlags::Exclude
3149 Если (IsFirstPerson())
3152   Возвращает ERayTracingPrimitiveFlags::Exclude
3155 Объявляет — const bool bUsingNaniteRayTracing = GetRayTracingMode() != ERayTracingMode::Fallback;
3156 Объявляет — const bool bIsRayTracingFarField = IsRayTracingFarField();
3158 Объявляет — int32 LODIndex = INDEX_NONE;
3160 Если (bUsingNaniteRayTracing)
3162   Записывает в LODIndex значение 0
3164 Иначе
3167   Записывает в LODIndex значение GetFirstValidStaticRayTracingGeometryLODIndex()
3169   Если (LODIndex == INDEX_NONE)
3174     Объявляет — ERayTracingPrimitiveFlags ResultFlags = ERayTracingPrimitiveFlags::Skip;
3176     Если (bIsRayTracingFarField)
3178       Обновляет ResultFlags операцией |= с ERayTracingPrimitiveFlags::FarField
3181     Возвращает ResultFlags
3186 Объявляет — ERayTracingPrimitiveFlags ResultFlags = ERayTracingPrimitiveFlags::CacheInstances;
3188 Если (bIsRayTracingFarField)
3190   Обновляет ResultFlags операцией |= с ERayTracingPrimitiveFlags::FarField
3193 Возвращает ResultFlags
```

<a id="sym-1347929"></a>

## Nanite::FSkinnedSceneProxy::GetStaticRayTracingInstances

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3196 · function

```
void Nanite::FSkinnedSceneProxy::GetStaticRayTracingInstances(FStaticRayTracingInstances & OutRayTracingInstances)
```

AST · строки 3196–3244

```
3198 Если (bDynamicRayTracingGeometry)
3201   Вызывает Super::GetStaticRayTracingInstances(OutRayTracingInstances)
3202   Завершает вызов без значения
3205 Объявляет — const bool bUsingNaniteRayTracing = GetRayTracingMode() != ERayTracingMode::Fallback;
3207 Объявляет — int32 LODIndex = INDEX_NONE;
3208 Объявляет — const FRayTracingGeometry* StaticRayTracingGeometry = nullptr;
3209 Объявляет — TArray<FMeshBatch> RayTracingMaterials;
3212 Если (bUsingNaniteRayTracing)
3214   Записывает в LODIndex значение 0
3215   Записывает в StaticRayTracingGeometry значение nullptr
3216   Вызывает SetupRayTracingMaterials(RayTracingMaterials)
3218 Иначе
3221   Записывает в LODIndex значение GetFirstValidStaticRayTracingGeometryLODIndex()
3223   Если (LODIndex == INDEX_NONE)
3225     Завершает вызов без значения
3228   Записывает в StaticRayTracingGeometry значение &RenderData->LODRenderData[LODIndex].StaticRayTracingGeometry
3230   Вызывает SetupFallbackRayTracingMaterials(LODIndex, /*bUseStaticRayTracingGeometry*/ true, /*bWillCacheInstance*/ true, RayTracingMaterials)
3233 Объявляет — FStaticRayTracingInstancesLOD& StaticRayTracingInstancesLOD = OutRayTracingInstances.LODs.AddDefaulted_GetRef();
3235 Если (RayTracingMaterials.IsEmpty())
3237   Завершает вызов без значения
3240 Объявляет — FRayTracingInstance& RayTracingInstance = StaticRayTracingInstancesLOD.Instances.AddDefaulted_GetRef();
3241 Записывает в RayTracingInstance.Geometry значение StaticRayTracingGeometry
3242 Записывает в RayTracingInstance.Materials значение MoveTemp(RayTracingMaterials)
3243 Записывает в RayTracingInstance.NumTransforms значение GetPrimitiveSceneInfo()->GetNumInstanceSceneDataEntries()
```

<a id="sym-1347930"></a>

## Nanite::FSkinnedSceneProxy::GetRayTracingGeometryGroupHandle

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3246 · function

```
RayTracing::FGeometryGroupHandle Nanite::FSkinnedSceneProxy::GetRayTracingGeometryGroupHandle() const
```

AST · строки 3246–3250

```
3248 Вызывает check(IsInRenderingThread() || IsInParallelRenderingThread())
3249 Возвращает RayTracingGeometryGroupHandle
```

<a id="sym-1347931"></a>

## Nanite::FSkinnedSceneProxy::GetStaticRayTracingGeometries

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3252 · function

```
TArray<FRayTracingGeometry * > Nanite::FSkinnedSceneProxy::GetStaticRayTracingGeometries() const
```

AST · строки 3252–3256

```
3255 Возвращает {}
```

<a id="sym-1347932"></a>

## Nanite::FSkinnedSceneProxy::GetMemoryFootprint

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3260 · function

```
uint32 Nanite::FSkinnedSceneProxy::GetMemoryFootprint() const
```

AST · строки 3260–3263

```
3262 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-1347933"></a>

## Nanite::FSkinnedSceneProxy::GetResourceMeshInfo

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3265 · function

```
FResourceMeshInfo Nanite::FSkinnedSceneProxy::GetResourceMeshInfo() const
```

AST · строки 3265–3298

```
3267 Объявляет — FResourceMeshInfo OutInfo;
3269 Записывает в OutInfo.NumClusters значение Resources->NumClusters
3270 Записывает в OutInfo.NumNodes значение Resources->NumHierarchyNodes
3271 Записывает в OutInfo.NumVertices значение Resources->NumInputVertices
3272 Записывает в OutInfo.NumTriangles значение Resources->NumInputTriangles
3273 Записывает в OutInfo.NumCurves значение Resources->NumInputCurves
3274 Записывает в OutInfo.NumMaterials значение MaterialMaxIndex + 1
3275 Записывает в OutInfo.DebugName значение SkinnedAsset->GetFName()
3277 Записывает в OutInfo.NumResidentClusters значение Resources->NumResidentClusters
3279 Записывает в OutInfo.bAssembly значение Resources->AssemblyTransforms.Num() > 0
3282 Объявляет — const uint32 FirstLODIndex = 0;
3283 Объявляет — const FSkeletalMeshLODRenderData& MeshResources = RenderData->LODRenderData[FirstLODIndex];
3284 Объявляет — TConstArrayView<FSkelMeshRenderSection> MeshSections = MeshResources.RenderSections;
3286 Записывает в OutInfo.NumSegments значение MeshSections.Num()
3288 Вызывает OutInfo.SegmentMapping.Init(INDEX_NONE, MaterialMaxIndex + 1)
3290 Цикл — for (int32 SectionIndex = 0; SectionIndex < MeshSections.Num(); ++SectionIndex)
3292   Объявляет — const FSkelMeshRenderSection& MeshSection = MeshSections[SectionIndex];
3293   Записывает в OutInfo.SegmentMapping[MeshSection.MaterialIndex] значение SectionIndex
3297 Возвращает MoveTemp(OutInfo)
```

<a id="sym-1347934"></a>

## Nanite::FSkinnedSceneProxy::GetResourcePrimitiveInfo

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3300 · function

```
FResourcePrimitiveInfo Nanite::FSkinnedSceneProxy::GetResourcePrimitiveInfo() const
```

Возвращает результат FResourcePrimitiveInfo с аргументами *Resources. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3300–3303

```
3302 Возвращает FResourcePrimitiveInfo(*Resources)
```

<a id="sym-1347935"></a>

## Nanite::FSkinnedSceneProxy::GetInstanceWorldPositionOffsetDisableDistance

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3305 · function

```
bool Nanite::FSkinnedSceneProxy::GetInstanceWorldPositionOffsetDisableDistance(float & OutWPODisableDistance) const
```

AST · строки 3305–3309

```
3307 Записывает в OutWPODisableDistance значение static_cast<float>(InstanceWPODisableDistance)
3308 Возвращает InstanceWPODisableDistance != 0
```

<a id="sym-1347936"></a>

## Nanite::FSkinnedSceneProxy::SetWorldPositionOffsetDisableDistance_GameThread

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3311 · function

```
void Nanite::FSkinnedSceneProxy::SetWorldPositionOffsetDisableDistance_GameThread(int32 NewValue)
```

AST · строки 3311–3331

```
3313 Объявляет — const uint32 ClampedNewValue = static_cast<uint32>(FMath::Max(0, NewValue));
3314 Вызывает ENQUEUE_RENDER_COMMAND(CmdSetSkinnedNaniteWPODisableDistance)( [this, ClampedNewValue](FRHICommandList&) { const bool bUpdatePrimitiveData = InstanceWPODisableDistance != ClampedNewValue; const bool bUpdateDrawCmds = bUpdatePrimitiveData && (InstanceWPODisableDistance == 0 || ClampedNewValue == 0); if (bUpdatePrimitiveData) { InstanceWPODisableDistance = ClampedNewValue; GetScene().RequestUniformBufferUpdate(*GetPrimitiveSceneInfo()); GetScene().RequestGPUSceneUpdate(*GetPrimitiveSceneInfo(), EPrimitiveDirtyState::ChangedOther); if (bUpdateDrawCmds) { GetRendererModule().RequestStaticMeshUpdate(GetPrimitiveSceneInfo()); } } })
```

<a id="sym-1347937"></a>

## Nanite::FSkinnedSceneProxy::SetWorldPositionOffsetDisableDistance_GameThread::__anon478a30bf0d02

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3316 · function

```
Nanite::FSkinnedSceneProxy::SetWorldPositionOffsetDisableDistance_GameThread::__anon478a30bf0d02(FRHICommandList&)
```

Лямбда AST · строки 3316–3330

```
3315 Захват лямбды — [this, ClampedNewValue]
3317 Объявляет — const bool bUpdatePrimitiveData = InstanceWPODisableDistance != ClampedNewValue;
3318 Объявляет — const bool bUpdateDrawCmds = bUpdatePrimitiveData && (InstanceWPODisableDistance == 0 || ClampedNewValue == 0);
3320 Если (bUpdatePrimitiveData)
3322   Записывает в InstanceWPODisableDistance значение ClampedNewValue
3323   Вызывает GetScene().RequestUniformBufferUpdate(*GetPrimitiveSceneInfo())
3324   Вызывает GetScene().RequestGPUSceneUpdate(*GetPrimitiveSceneInfo(), EPrimitiveDirtyState::ChangedOther)
3325   Если (bUpdateDrawCmds)
3327     Вызывает GetRendererModule().RequestStaticMeshUpdate(GetPrimitiveSceneInfo())
```

<a id="sym-1347938"></a>

## Nanite::FSkinnedSceneProxy::GetDesiredLODLevel_RenderThread

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3333 · function

```
FDesiredLODLevel Nanite::FSkinnedSceneProxy::GetDesiredLODLevel_RenderThread(const FSceneView * View) const
```

AST · строки 3333–3336

```
3335 Возвращает FDesiredLODLevel::CreateFixed(NumLODs > 1 ? MeshObject->GetLOD() : 0)
```

<a id="sym-1347939"></a>

## Nanite::FSkinnedSceneProxy::GetCurrentFirstLODIdx_RenderThread

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3338 · function

```
uint8 Nanite::FSkinnedSceneProxy::GetCurrentFirstLODIdx_RenderThread() const
```

AST · строки 3338–3341

```
3340 Возвращает NumLODs > 1 ? RenderData->CurrentFirstLODIdx : 0
```

<a id="sym-1347940"></a>

## Nanite::FSkinnedSceneProxy::UpdateLumenCardsFromBounds

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3343 · function

```
void Nanite::FSkinnedSceneProxy::UpdateLumenCardsFromBounds(bool bMostlyTwoSided)
```

AST · строки 3343–3365

```
3345 Если (CardRepresentationData)
3347   Операция — delete CardRepresentationData
3348   Записывает в CardRepresentationData значение nullptr
3351 Если (!bVisibleInLumenScene || !AllowLumenCardGenerationForSkeletalMeshes(GetFeatureLevelShaderPlatform(GetScene().GetFeatureLevel())))
3353   Завершает вызов без значения
3356 Записывает в CardRepresentationData значение new FCardRepresentationData
3357 Объявляет — FMeshCardsBuildData& CardData = CardRepresentationData->MeshCardsBuildData;
3359 Записывает в CardData.Bounds значение PreSkinnedLocalBounds.GetBox()
3362 Записывает в CardData.bMostlyTwoSided значение true
3364 Вызывает MeshCardRepresentation::SetCardsFromBounds(CardData, bMostlyTwoSided ? ELumenCardDilationMode::DilateOneTexel : ELumenCardDilationMode::Disabled)
```

<a id="sym-1347941"></a>

## Nanite::FSkinnedSceneProxy::GetMeshCardRepresentation

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3367 · function

```
const FCardRepresentationData * Nanite::FSkinnedSceneProxy::GetMeshCardRepresentation() const
```

AST · строки 3367–3370

```
3369 Возвращает CardRepresentationData
```

<a id="sym-1347942"></a>

## Nanite::AuditMaterials

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3372 · function

```
void Nanite::AuditMaterials(const USkinnedMeshComponent * Component,FMaterialAudit & Audit,bool bSetMaterialUsage)
```

Передаёт управление FNaniteResourcesHelper::AuditMaterials с аргументами Component, Audit, bSetMaterialUsage. Сам вызов записан как отдельная инструкция.

AST · строки 3372–3375

```
3374 Вызывает FNaniteResourcesHelper::AuditMaterials(Component, Audit, bSetMaterialUsage)
```

<a id="sym-1347943"></a>

## Nanite::AuditMaterials

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3377 · function

```
void Nanite::AuditMaterials(const UStaticMeshComponent * Component,FMaterialAudit & Audit,bool bSetMaterialUsage)
```

Передаёт управление FNaniteResourcesHelper::AuditMaterials с аргументами Component, Audit, bSetMaterialUsage. Сам вызов записан как отдельная инструкция.

AST · строки 3377–3380

```
3379 Вызывает FNaniteResourcesHelper::AuditMaterials(Component, Audit, bSetMaterialUsage)
```

<a id="sym-1347944"></a>

## Nanite::AuditMaterials

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3382 · function

```
void Nanite::AuditMaterials(const FStaticMeshSceneProxyDesc * ProxyDesc,FMaterialAudit & Audit,bool bSetMaterialUsage)
```

Передаёт управление FNaniteResourcesHelper::AuditMaterials с аргументами ProxyDesc, Audit, bSetMaterialUsage. Сам вызов записан как отдельная инструкция.

AST · строки 3382–3385

```
3384 Вызывает FNaniteResourcesHelper::AuditMaterials(ProxyDesc, Audit, bSetMaterialUsage)
```

<a id="sym-1347945"></a>

## Nanite::AuditMaterials

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3387 · function

```
void Nanite::AuditMaterials(const FSkinnedMeshSceneProxyDesc * ProxyDesc,FMaterialAudit & Audit,bool bSetMaterialUsage)
```

Передаёт управление FNaniteResourcesHelper::AuditMaterials с аргументами ProxyDesc, Audit, bSetMaterialUsage. Сам вызов записан как отдельная инструкция.

AST · строки 3387–3390

```
3389 Вызывает FNaniteResourcesHelper::AuditMaterials(ProxyDesc, Audit, bSetMaterialUsage)
```

<a id="sym-1347946"></a>

## Nanite::IsSupportedBlendMode

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3392 · function

```
bool Nanite::IsSupportedBlendMode(EBlendMode BlendMode)
```

AST · строки 3392–3397

```
3394 Объявляет — static const bool bAllowTranslucent = CVarNaniteAllowTranslucency.GetValueOnAnyThread() != 0;
3395 Возвращает IsOpaqueOrMaskedBlendMode(BlendMode) || (bAllowTranslucent && IsTranslucentOnlyBlendMode(BlendMode))
```

<a id="sym-1347947"></a>

## Nanite::IsSupportedBlendMode

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3398 · function

```
bool Nanite::IsSupportedBlendMode(const FMaterialShaderParameters & In)
```

Возвращает результат IsSupportedBlendMode с аргументами In.BlendMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3398–3398

```
3398 Возвращает IsSupportedBlendMode(In.BlendMode)
```

<a id="sym-1347948"></a>

## Nanite::IsSupportedBlendMode

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3399 · function

```
bool Nanite::IsSupportedBlendMode(const FMaterial & In)
```

AST · строки 3399–3399

```
3399 Возвращает IsSupportedBlendMode(In.GetBlendMode())
```

<a id="sym-1347949"></a>

## Nanite::IsSupportedBlendMode

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3400 · function

```
bool Nanite::IsSupportedBlendMode(const UMaterialInterface & In)
```

AST · строки 3400–3400

```
3400 Возвращает IsSupportedBlendMode(In.GetBlendMode())
```

<a id="sym-1347950"></a>

## Nanite::IsSupportedMaterialDomain

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3402 · function

```
bool Nanite::IsSupportedMaterialDomain(EMaterialDomain Domain)
```

Результат определяет оператор == для левого операнда Domain и правого операнда EMaterialDomain::MD_Surface.

AST · строки 3402–3405

```
3404 Возвращает Domain == EMaterialDomain::MD_Surface
```

<a id="sym-1347951"></a>

## Nanite::IsSupportedShadingModel

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3407 · function

```
bool Nanite::IsSupportedShadingModel(FMaterialShadingModelField ShadingModelField)
```

AST · строки 3407–3410

```
3409 Возвращает !ShadingModelField.HasShadingModel(MSM_SingleLayerWater)
```

<a id="sym-1347952"></a>

## Nanite::IsMaskingAllowed

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3412 · function

```
bool Nanite::IsMaskingAllowed(UWorld * World,bool bForceNaniteForMasked)
```

AST · строки 3412–3425

```
3414 Объявляет — bool bAllowedByWorld = true;
3416 Если (World)
3418   Если (AWorldSettings* WorldSettings = World->GetWorldSettings())
3420     Записывает в bAllowedByWorld значение WorldSettings->NaniteSettings.bAllowMaskedMaterials
3424 Возвращает (GNaniteAllowMaskedMaterials != 0) && (bAllowedByWorld || bForceNaniteForMasked)
```

<a id="sym-1347953"></a>

## Nanite::GetProxyRenderMode

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3427 · function

```
EProxyRenderMode Nanite::GetProxyRenderMode()
```

AST · строки 3427–3430

```
3429 Возвращает (EProxyRenderMode)GNaniteProxyRenderMode
```

<a id="sym-1347954"></a>

## Nanite::FVertexFactoryResource::InitRHI

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3432 · function

```
void Nanite::FVertexFactoryResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 3432–3440

```
3434 Если (DoesPlatformSupportNanite(GMaxRHIShaderPlatform))
3436   Вызывает LLM_SCOPE_BYTAG(Nanite)
3437   Записывает в VertexFactory значение new FNaniteVertexFactory(ERHIFeatureLevel::SM5)
3438   Вызывает VertexFactory->InitResource(RHICmdList)
```

<a id="sym-1347955"></a>

## Nanite::FVertexFactoryResource::ReleaseRHI

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3442 · function

```
void Nanite::FVertexFactoryResource::ReleaseRHI()
```

AST · строки 3442–3450

```
3444 Если (DoesPlatformSupportNanite(GMaxRHIShaderPlatform))
3446   Вызывает LLM_SCOPE_BYTAG(Nanite)
3447   Операция — delete VertexFactory
3448   Записывает в VertexFactory значение nullptr
```

<a id="sym-1347956"></a>

## Nanite::BuildMeshSections

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3454 · function

```
FMeshDataSectionArray Nanite::BuildMeshSections(const FStaticMeshSectionArray & InSections)
```

AST · строки 3454–3507

```
3456 Объявляет — FMeshDataSectionArray Sections;
3457 Вызывает Sections.Reserve(InSections.Num())
3459 Перебор — for (const FStaticMeshSection& InSection : InSections)
3461   Объявляет — FMeshDataSection& Section = Sections.Emplace_GetRef();
3462   Вызывает FMemory::Memzero(Section)
3464   Записывает в Section.Flags значение EMeshDataSectionFlags::None
3466   Если (InSection.bEnableCollision)
3468     Обновляет Section.Flags операцией |= с EMeshDataSectionFlags::EnableCollision
3471   Если (InSection.bCastShadow)
3473     Обновляет Section.Flags операцией |= с EMeshDataSectionFlags::CastShadow
3476   Если (InSection.bForceOpaque)
3478     Обновляет Section.Flags операцией |= с EMeshDataSectionFlags::ForceOpaque
3481   Если (InSection.bAffectDistanceFieldLighting)
3483     Обновляет Section.Flags операцией |= с EMeshDataSectionFlags::AffectDistanceFieldLighting
3486   Если (InSection.bVisibleInRayTracing)
3488     Обновляет Section.Flags операцией |= с EMeshDataSectionFlags::VisibleInRayTracing
3491   Записывает в Section.MaterialIndex значение InSection.MaterialIndex
3492   Записывает в Section.FirstIndex значение InSection.FirstIndex
3493   Записывает в Section.NumTriangles значение InSection.NumTriangles
3494   Записывает в Section.MinVertexIndex значение InSection.MinVertexIndex
3495   Записывает в Section.MaxVertexIndex значение InSection.MaxVertexIndex
3497   Ветка препроцессора — #if WITH_EDITORONLY_DATA
3498     Цикл — for (uint32 Index = 0; Index < MAX_STATIC_TEXCOORDS; ++Index)
3500       Записывает в Section.Weights[Index] значение InSection.Weights[Index]
3501       Записывает в Section.UVDensities[Index] значение InSection.UVDensities[Index]
3506 Возвращает Sections
```

<a id="sym-1347957"></a>

## Nanite::BuildStaticMeshSections

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3509 · function

```
FStaticMeshSectionArray Nanite::BuildStaticMeshSections(const FMeshDataSectionArray & InSections)
```

AST · строки 3509–3541

```
3511 Объявляет — FStaticMeshSectionArray Sections;
3512 Вызывает Sections.Reserve(InSections.Num())
3514 Перебор — for (const FMeshDataSection& InSection : InSections)
3516   Объявляет — FStaticMeshSection& Section = Sections.Emplace_GetRef();
3517   Вызывает FMemory::Memzero(Section)
3519   Записывает в Section.bEnableCollision значение EnumHasAnyFlags(InSection.Flags, EMeshDataSectionFlags::EnableCollision)
3520   Записывает в Section.bCastShadow значение EnumHasAnyFlags(InSection.Flags, EMeshDataSectionFlags::CastShadow)
3521   Записывает в Section.bForceOpaque значение EnumHasAnyFlags(InSection.Flags, EMeshDataSectionFlags::ForceOpaque)
3522   Записывает в Section.bAffectDistanceFieldLighting значение EnumHasAnyFlags(InSection.Flags, EMeshDataSectionFlags::AffectDistanceFieldLighting)
3523   Записывает в Section.bVisibleInRayTracing значение EnumHasAnyFlags(InSection.Flags, EMeshDataSectionFlags::VisibleInRayTracing)
3525   Записывает в Section.MaterialIndex значение InSection.MaterialIndex
3526   Записывает в Section.FirstIndex значение InSection.FirstIndex
3527   Записывает в Section.NumTriangles значение InSection.NumTriangles
3528   Записывает в Section.MinVertexIndex значение InSection.MinVertexIndex
3529   Записывает в Section.MaxVertexIndex значение InSection.MaxVertexIndex
3531   Ветка препроцессора — #if WITH_EDITORONLY_DATA
3532     Цикл — for (uint32 Index = 0; Index < MAX_STATIC_TEXCOORDS; ++Index)
3534       Записывает в Section.Weights[Index] значение InSection.Weights[Index]
3535       Записывает в Section.UVDensities[Index] значение InSection.UVDensities[Index]
3540 Возвращает Sections
```

<a id="sym-1347958"></a>

## Nanite::BuildMeshSections

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3545 · function

```
FMeshDataSectionArray Nanite::BuildMeshSections(const TConstArrayView<const FSkelMeshSection> InSections)
```

AST · строки 3545–3608

```
3547 Объявляет — FMeshDataSectionArray Sections;
3548 Вызывает Sections.Reserve(InSections.Num())
3550 Перебор — for (const FSkelMeshSection& InSection : InSections)
3552   Объявляет — FMeshDataSection& Section = Sections.Emplace_GetRef();
3553   Вызывает FMemory::Memzero(Section)
3555   Записывает в Section.Flags значение EMeshDataSectionFlags::None
3557   Если (InSection.bSelected)
3559     Обновляет Section.Flags операцией |= с EMeshDataSectionFlags::Selected
3562   Если (InSection.bDisabled)
3564     Обновляет Section.Flags операцией |= с EMeshDataSectionFlags::Disabled
3567   Если (InSection.bRecomputeTangent)
3569     Обновляет Section.Flags операцией |= с EMeshDataSectionFlags::RecomputeTangents
3572   Если (InSection.bCastShadow)
3574     Обновляет Section.Flags операцией |= с EMeshDataSectionFlags::CastShadow
3577   Если (InSection.bVisibleInRayTracing)
3579     Обновляет Section.Flags операцией |= с EMeshDataSectionFlags::VisibleInRayTracing
3582   Если (InSection.bUse16BitBoneIndex)
3584     Обновляет Section.Flags операцией |= с EMeshDataSectionFlags::Use16BitBoneIndices
3587   Записывает в Section.MaterialIndex значение InSection.MaterialIndex
3588   Записывает в Section.FirstIndex значение InSection.BaseIndex
3589   Записывает в Section.NumTriangles значение InSection.NumTriangles
3590   Записывает в Section.MinVertexIndex значение InSection.BaseVertexIndex
3592   Вызывает check(InSection.NumVertices == InSection.SoftVertices.Num())
3594   Записывает в Section.Skinning.MaxBoneInfluences значение InSection.MaxBoneInfluences
3595   Записывает в Section.Skinning.RecomputeTangentsVertexMaskChannel значение InSection.RecomputeTangentsVertexMaskChannel
3596   Записывает в Section.Skinning.SoftVertices значение InSection.SoftVertices
3597   Записывает в Section.Skinning.OverlappingVertices значение InSection.OverlappingVertices
3598   Записывает в Section.Skinning.BoneMap значение InSection.BoneMap
3599   Записывает в Section.Skinning.ClothMappingDataLODs значение InSection.ClothMappingDataLODs
3600   Записывает в Section.Skinning.ClothingData значение InSection.ClothingData
3601   Записывает в Section.Skinning.CorrespondClothAssetIndex значение InSection.CorrespondClothAssetIndex
3602   Записывает в Section.Skinning.GenerateUpToLodIndex значение InSection.GenerateUpToLodIndex
3603   Записывает в Section.Skinning.OriginalDataSectionIndex значение InSection.OriginalDataSectionIndex
3604   Записывает в Section.Skinning.ChunkedParentSectionIndex значение InSection.ChunkedParentSectionIndex
3607 Возвращает Sections
```

<a id="sym-1347959"></a>

## Nanite::BuildSkeletalMeshSections

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3610 · function

```
FSkelMeshSectionArray Nanite::BuildSkeletalMeshSections(const FMeshDataSectionArray & InSections)
```

AST · строки 3610–3643

```
3612 Объявляет — FSkelMeshSectionArray Sections;
3613 Вызывает Sections.Reserve(InSections.Num())
3615 Перебор — for (const FMeshDataSection& InSection : InSections)
3617   Объявляет — FSkelMeshSection& Section = Sections.Emplace_GetRef();
3618   Вызывает FMemory::Memzero(Section)
3620   Записывает в Section.bSelected значение EnumHasAnyFlags(InSection.Flags, EMeshDataSectionFlags::Selected)
3621   Записывает в Section.bDisabled значение EnumHasAnyFlags(InSection.Flags, EMeshDataSectionFlags::Disabled)
3622   Записывает в Section.bRecomputeTangent значение EnumHasAnyFlags(InSection.Flags, EMeshDataSectionFlags::RecomputeTangents)
3623   Записывает в Section.bCastShadow значение EnumHasAnyFlags(InSection.Flags, EMeshDataSectionFlags::CastShadow)
3624   Записывает в Section.bVisibleInRayTracing значение EnumHasAnyFlags(InSection.Flags, EMeshDataSectionFlags::VisibleInRayTracing)
3625   Записывает в Section.bUse16BitBoneIndex значение EnumHasAnyFlags(InSection.Flags, EMeshDataSectionFlags::Use16BitBoneIndices)
3627   Записывает в Section.NumVertices значение InSection.Skinning.SoftVertices.Num()
3629   Записывает в Section.MaxBoneInfluences значение InSection.Skinning.MaxBoneInfluences
3630   Записывает в Section.RecomputeTangentsVertexMaskChannel значение InSection.Skinning.RecomputeTangentsVertexMaskChannel
3631   Записывает в Section.SoftVertices значение InSection.Skinning.SoftVertices
3632   Записывает в Section.OverlappingVertices значение InSection.Skinning.OverlappingVertices
3633   Записывает в Section.BoneMap значение InSection.Skinning.BoneMap
3634   Записывает в Section.ClothMappingDataLODs значение InSection.Skinning.ClothMappingDataLODs
3635   Записывает в Section.ClothingData значение InSection.Skinning.ClothingData
3636   Записывает в Section.CorrespondClothAssetIndex значение InSection.Skinning.CorrespondClothAssetIndex
3637   Записывает в Section.GenerateUpToLodIndex значение InSection.Skinning.GenerateUpToLodIndex
3638   Записывает в Section.OriginalDataSectionIndex значение InSection.Skinning.OriginalDataSectionIndex
3639   Записывает в Section.ChunkedParentSectionIndex значение InSection.Skinning.ChunkedParentSectionIndex
3642 Возвращает Sections
```

<a id="sym-1347960"></a>

## FNaniteVertexFactory::FNaniteVertexFactory

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3649 · function

```
FNaniteVertexFactory::FNaniteVertexFactory(ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 3649–3653

```
3649 Инициализирует — : ::FVertexFactory(FeatureLevel)
3652 Записывает в bNeedsDeclaration значение false
```

<a id="sym-1347961"></a>

## FNaniteVertexFactory::~FNaniteVertexFactory

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3655 · function

```
FNaniteVertexFactory::~FNaniteVertexFactory()
```

Передаёт управление ReleaseResource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3655–3658

```
3657 Вызывает ReleaseResource()
```

<a id="sym-1347962"></a>

## FNaniteVertexFactory::InitRHI

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3660 · function

```
void FNaniteVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

Передаёт управление LLM_SCOPE_BYTAG с аргументами Nanite. Сам вызов записан как отдельная инструкция.

AST · строки 3660–3663

```
3662 Вызывает LLM_SCOPE_BYTAG(Nanite)
```

<a id="sym-1347963"></a>

## FNaniteVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3665 · function

```
bool FNaniteVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

AST · строки 3665–3675

```
3667 Объявляет — bool bShouldCompile = (Parameters.ShaderType->GetFrequency() == SF_Compute || Parameters.ShaderType->GetFrequency() == SF_RayHitGroup || (Parameters.ShaderType->GetFrequency() == SF_WorkGraphComputeNode && NaniteWorkGraphMaterialsSupported() && RHISupportsWorkGraphs(Parameters.Platform))) && (Parameters.MaterialParameters.bIsUsedWithNanite || Parameters.MaterialParameters.bIsSpecialEngineMaterial) && Nanite::IsSupportedMaterialDomain(Parameters.MaterialParameters.MaterialDomain) && Nanite::IsSupportedBlendMode(Parameters.MaterialParameters) && DoesPlatformSupportNanite(Parameters.Platform);
3674 Возвращает bShouldCompile
```

<a id="sym-1347964"></a>

## FNaniteVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3677 · function

```
void FNaniteVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 3677–3730

```
3679 Вызывает FVertexFactory::ModifyCompilationEnvironment(Parameters, OutEnvironment)
3681 Объявляет — const bool bIsRayTracingHitGroup = Parameters.ShaderType->GetFrequency() == SF_RayHitGroup;
3682 Объявляет — const bool bUseNaniteUniformBuffers = !bIsRayTracingHitGroup;
3684 Вызывает OutEnvironment.SetDefine(TEXT("IS_NANITE_SHADING_PASS"), 1)
3685 Вызывает OutEnvironment.SetDefine(TEXT("IS_NANITE_PASS"), 1)
3686 Вызывает OutEnvironment.SetDefine(TEXT("USE_ANALYTIC_DERIVATIVES"), 1)
3687 Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), 1)
3688 Вызывает OutEnvironment.SetDefine(TEXT("NANITE_USE_RASTER_UNIFORM_BUFFER"), bUseNaniteUniformBuffers)
3689 Вызывает OutEnvironment.SetDefine(TEXT("NANITE_USE_SHADING_UNIFORM_BUFFER"), bUseNaniteUniformBuffers)
3690 Вызывает OutEnvironment.SetDefine(TEXT("NANITE_USE_RAYTRACING_UNIFORM_BUFFER"), !bUseNaniteUniformBuffers)
3691 Вызывает OutEnvironment.SetDefine(TEXT("NANITE_USE_VIEW_UNIFORM_BUFFER"), 1)
3692 Вызывает OutEnvironment.SetDefine(TEXT("NANITE_COMPUTE_SHADE"), 1)
3693 Вызывает OutEnvironment.SetDefine(TEXT("ALWAYS_EVALUATE_WORLD_POSITION_OFFSET"), Parameters.MaterialParameters.bAlwaysEvaluateWorldPositionOffset ? 1 : 0)
3696 Объявляет — const bool bBasepass = FCString::Stristr(Parameters.ShaderType->GetShaderFilename(), TEXT("BasePass")) != nullptr;
3697 Объявляет — const bool bBindless = UseNaniteBindlessShading(Parameters.Platform) && bBasepass;
3698 Вызывает OutEnvironment.SetDefine(TEXT("SUPPORTS_BINDLESS_UNIFORM_BUFFER"), bBindless)
3700 Если (NaniteSplineMeshesSupported())
3702   Если (Parameters.MaterialParameters.bIsUsedWithSplineMeshes || Parameters.MaterialParameters.bIsDefaultMaterial)
3708     Вызывает OutEnvironment.SetDefine(TEXT("USE_SPLINEDEFORM"), 1)
3709     Вызывает OutEnvironment.SetDefine(TEXT("USE_SPLINE_MESH_SCENE_RESOURCES"), UseSplineMeshSceneResources(Parameters.Platform))
3713 Если (NaniteSkinnedMeshesSupported())
3715   Если (Parameters.MaterialParameters.bIsUsedWithSkeletalMesh || Parameters.MaterialParameters.bIsDefaultMaterial)
3717     Вызывает OutEnvironment.SetDefine(TEXT("USE_SKINNING"), 1)
3721 Вызывает OutEnvironment.SetDefine(TEXT("NANITE_RAY_TRACING"), bIsRayTracingHitGroup)
3723 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
3724 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_HLSL2021)
3725 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_Wave32)
3726 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_RootConstants)
3727 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ShaderBundle)
3728 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_CheckForDerivativeOps)
3729 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_SupportsMinimalBindless)
```

<a id="sym-1347965"></a>

## ClearNaniteResources

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3745 · function

```
void ClearNaniteResources(Nanite::FResources & InResources)
```

AST · строки 3745–3748

```
3747 Записывает в InResources значение {}
```

<a id="sym-1347966"></a>

## ClearNaniteResources

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3750 · function

```
void ClearNaniteResources(TPimplPtr<Nanite::FResources> & InResources)
```

AST · строки 3750–3754

```
3752 Вызывает InitNaniteResources(InResources, false /* recreate */)
3753 Вызывает ClearNaniteResources(*InResources)
```

<a id="sym-1347967"></a>

## InitNaniteResources

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3756 · function

```
void InitNaniteResources(TPimplPtr<Nanite::FResources> & InResources,bool bRecreate)
```

AST · строки 3756–3762

```
3758 Если (!InResources.IsValid() || bRecreate)
3760   Записывает в InResources значение MakePimpl<Nanite::FResources>()
```

<a id="sym-1347968"></a>

## GetNaniteResourcesSize

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3764 · function

```
uint64 GetNaniteResourcesSize(const TPimplPtr<Nanite::FResources> & InResources)
```

AST · строки 3764–3772

```
3766 Если (InResources.IsValid())
3768   Вызывает GetNaniteResourcesSize(*InResources)
3771 Возвращает 0
```

<a id="sym-1347969"></a>

## GetNaniteResourcesSize

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3774 · function

```
uint64 GetNaniteResourcesSize(const Nanite::FResources & InResources)
```

AST · строки 3774–3783

```
3776 Объявляет — uint64 ResourcesSize = 0;
3777 Обновляет ResourcesSize операцией += с InResources.RootData.GetAllocatedSize()
3778 Обновляет ResourcesSize операцией += с InResources.HierarchyNodes.GetAllocatedSize()
3779 Обновляет ResourcesSize операцией += с InResources.HierarchyRootOffsets.GetAllocatedSize()
3780 Обновляет ResourcesSize операцией += с InResources.PageStreamingStates.GetAllocatedSize()
3781 Обновляет ResourcesSize операцией += с InResources.PageDependencies.GetAllocatedSize()
3782 Возвращает ResourcesSize
```

<a id="sym-1347970"></a>

## GetNaniteResourcesSizeEx

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3785 · function

```
void GetNaniteResourcesSizeEx(const TPimplPtr<Nanite::FResources> & InResources,FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 3785–3791

```
3787 Если (InResources.IsValid())
3789   Вызывает GetNaniteResourcesSizeEx(*InResources.Get(), CumulativeResourceSize)
```

<a id="sym-1347971"></a>

## GetNaniteResourcesSizeEx

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3793 · function

```
void GetNaniteResourcesSizeEx(const Nanite::FResources & InResources,FResourceSizeEx & CumulativeResourceSize)
```

Передаёт управление InResources.GetResourceSizeEx с аргументами CumulativeResourceSize. Сам вызов записан как отдельная инструкция.

AST · строки 3793–3796

```
3795 Вызывает InResources.GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-1347972"></a>

## Nanite::FSceneProxyBase::GetStreamableRenderAssetInfo

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3798 · function

```
void Nanite::FSceneProxyBase::GetStreamableRenderAssetInfo(const FBoxSphereBounds & InPrimitiveBounds,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamableRenderAssets) const
```

Границы Ctags · строки 3798–3836

```
3801 Объявляет — constexpr float ComponentScaling = 1.0f;
3802 Объявляет — const EMaterialQualityLevel::Type QualityLevel = GetCurrentMaterialQualityLevelChecked();
3804 Перебор — for (const FMaterialSection& Section : MaterialSections)
3810   Если (!Section.ShadingMaterialProxy)
3812     Переходит к следующей итерации — continue;
3815   Если (const UMaterialInterface* ShadingMaterial = Section.ShadingMaterialProxy->GetMaterialInterface())
3817     Объявляет — FMeshUVChannelInfo UVChannelData;
3818     Записывает в UVChannelData.bInitialized значение true
3819     Записывает в UVChannelData.LocalUVDensities[0] значение Section.LocalUVDensities[0]
3820     Записывает в UVChannelData.LocalUVDensities[1] значение Section.LocalUVDensities[1]
3821     Записывает в UVChannelData.LocalUVDensities[2] значение Section.LocalUVDensities[2]
3822     Записывает в UVChannelData.LocalUVDensities[3] значение Section.LocalUVDensities[3]
3824     Если (TSharedPtr<const FMaterialCachedTexturesSamplingInfo> CachedSamplingInfo = ShadingMaterial->GetCachedTexturesSamplingInfo())
3826       Вызывает CachedSamplingInfo->GetStreamingRenderAssetPrimitiveInfo(InPrimitiveBounds, ComponentScaling, UVChannelData, QualityLevel, OutStreamableRenderAssets)
3828     Иначе
3832       Вызывает ensureMsgf(IsRunningCookCommandlet(), TEXT("No cached texture sampling info for material %s; skipping its textures in the streaming report."), *ShadingMaterial->GetName())
```

<a id="sym-1347973"></a>

## Nanite::FSceneProxy::GetStreamableRenderAssetInfo

Source/Runtime/Engine/Private/Rendering/NaniteResources.cpp, строка 3838 · function

```
void Nanite::FSceneProxy::GetStreamableRenderAssetInfo(const FBoxSphereBounds & InPrimitiveBounds,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamableRenderAssets) const
```

Границы Ctags · строки 3838–3870

```
3840 Вызывает Super::GetStreamableRenderAssetInfo(InPrimitiveBounds, OutStreamableRenderAssets)
3842 Если (const FLightMap* LightMap = MeshInfo.GetLightMap())
3844   Если (const FLightMap2D* LightMap2D = LightMap->GetLightMap2D())
3846     Объявляет — uint32 LightMapIndex = AllowHighQualityLightmaps(GetScene().GetFeatureLevel()) ? 0 : 1;
3847     Объявляет — const FVector2D& Scale = LightMap2D->GetCoordinateScale();
3848     Если (LightMap2D->IsValid(LightMapIndex) && Scale.X > UE_SMALL_NUMBER && Scale.Y > UE_SMALL_NUMBER)
3850       Объявляет — const float TexelFactor = StaticMesh->GetLightmapUVDensity() / FMath::Min(Scale.X, Scale.Y);
3851       Вызывает OutStreamableRenderAssets.Add(FStreamingRenderAssetPrimitiveInfo{const_cast<UTexture2D*>(LightMap2D->GetTexture(LightMapIndex)), InPrimitiveBounds, TexelFactor, PackedRelativeBox_Identity})
3852       Вызывает OutStreamableRenderAssets.Add(FStreamingRenderAssetPrimitiveInfo{LightMap2D->GetAOMaterialMaskTexture(), InPrimitiveBounds, TexelFactor, PackedRelativeBox_Identity})
3853       Вызывает OutStreamableRenderAssets.Add(FStreamingRenderAssetPrimitiveInfo{LightMap2D->GetSkyOcclusionTexture(), InPrimitiveBounds, TexelFactor, PackedRelativeBox_Identity})
3858 Если (const FShadowMap* ShadowMap = MeshInfo.GetShadowMap())
3860   Если (const FShadowMap2D* ShadowMap2D = ShadowMap->GetShadowMap2D())
3862     Объявляет — const FVector2D& Scale = ShadowMap2D->GetCoordinateScale();
3863     Объявляет — const float TexelFactor = StaticMesh->GetLightmapUVDensity() / FMath::Min(Scale.X, Scale.Y);
3864     Если (Scale.X > UE_SMALL_NUMBER && Scale.Y > UE_SMALL_NUMBER)
3866       Вызывает OutStreamableRenderAssets.Add(FStreamingRenderAssetPrimitiveInfo{const_cast<UTexture2D*>(ShadowMap2D->GetTexture()), InPrimitiveBounds, TexelFactor, PackedRelativeBox_Identity})
```

<a id="sym-1347974"></a>

## Nanite::Private::GetMaterialMeshName

Source/Runtime/Engine/Private/Rendering/NaniteResourcesHelper.cpp, строка 14 · function

```
FString Nanite::Private::GetMaterialMeshName(const USkinnedMeshComponent & Object)
```

AST · строки 14–17

```
16 Возвращает Object.GetSkinnedAsset()->GetName()
```

<a id="sym-1347975"></a>

## Nanite::Private::GetMaterialMeshName

Source/Runtime/Engine/Private/Rendering/NaniteResourcesHelper.cpp, строка 20 · function

```
FString Nanite::Private::GetMaterialMeshName(const FSkinnedMeshSceneProxyDesc & Object)
```

AST · строки 20–23

```
22 Возвращает Object.GetSkinnedAsset()->GetName()
```

<a id="sym-1347976"></a>

## Nanite::Private::GetMaterialMeshName

Source/Runtime/Engine/Private/Rendering/NaniteResourcesHelper.cpp, строка 26 · function

```
FString Nanite::Private::GetMaterialMeshName(const FInstancedSkinnedMeshSceneProxyDesc & Object)
```

AST · строки 26–29

```
28 Возвращает Object.GetSkinnedAsset()->GetName()
```

<a id="sym-1347977"></a>

## Nanite::Private::IsMaterialSkeletalMesh

Source/Runtime/Engine/Private/Rendering/NaniteResourcesHelper.cpp, строка 32 · function

```
bool Nanite::Private::IsMaterialSkeletalMesh(const USkinnedMeshComponent & Object)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–35

```
34 Возвращает true
```

<a id="sym-1347978"></a>

## Nanite::Private::IsMaterialSkeletalMesh

Source/Runtime/Engine/Private/Rendering/NaniteResourcesHelper.cpp, строка 38 · function

```
bool Nanite::Private::IsMaterialSkeletalMesh(const FSkinnedMeshSceneProxyDesc & Object)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–41

```
40 Возвращает true
```

<a id="sym-1347979"></a>

## Nanite::Private::IsMaterialSkeletalMesh

Source/Runtime/Engine/Private/Rendering/NaniteResourcesHelper.cpp, строка 44 · function

```
bool Nanite::Private::IsMaterialSkeletalMesh(const FInstancedSkinnedMeshSceneProxyDesc & Object)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–47

```
46 Возвращает true
```

<a id="sym-1347980"></a>

## Nanite::Private::GetMaterialSlotInfos

Source/Runtime/Engine/Private/Rendering/NaniteResourcesHelper.cpp, строка 50 · function

```
TArray<FAuditMaterialSlotInfo,TInlineAllocator<32>> Nanite::Private::GetMaterialSlotInfos(const USkinnedMeshComponent & Object)
```

AST · строки 50–65

```
52 Объявляет — TArray<FAuditMaterialSlotInfo, TInlineAllocator<32>> Infos;
54 Если (const USkinnedAsset* SkinnedAsset = Object.GetSkinnedAsset())
56   Объявляет — const TArray<FSkeletalMaterial>& Materials = SkinnedAsset->GetMaterials();
57   Цикл — for (int32 Index = 0; Index < Materials.Num(); ++Index)
59     Объявляет — const FSkeletalMaterial& Material = Materials[Index];
60     Вызывает Infos.Add({ Material.MaterialInterface, Material.MaterialSlotName, Material.UVChannelData })
64 Возвращает Infos
```

<a id="sym-1347981"></a>

## Nanite::Private::GetMaterialSlotInfos

Source/Runtime/Engine/Private/Rendering/NaniteResourcesHelper.cpp, строка 68 · function

```
TArray<FAuditMaterialSlotInfo,TInlineAllocator<32>> Nanite::Private::GetMaterialSlotInfos(const FSkinnedMeshSceneProxyDesc & Object)
```

AST · строки 68–82

```
70 Объявляет — TArray<FAuditMaterialSlotInfo, TInlineAllocator<32>> Infos;
71 Если (const USkinnedAsset* SkinnedAsset = Object.GetSkinnedAsset())
73   Объявляет — const TArray<FSkeletalMaterial>& Materials = SkinnedAsset->GetMaterials();
74   Цикл — for (int32 Index = 0; Index < Materials.Num(); ++Index)
76     Объявляет — const FSkeletalMaterial& Material = Materials[Index];
77     Вызывает Infos.Add({ Material.MaterialInterface, Material.MaterialSlotName, Material.UVChannelData })
81 Возвращает Infos
```

<a id="sym-1347982"></a>

## Nanite::Private::GetMaterialSlotInfos

Source/Runtime/Engine/Private/Rendering/NaniteResourcesHelper.cpp, строка 85 · function

```
TArray<FAuditMaterialSlotInfo,TInlineAllocator<32>> Nanite::Private::GetMaterialSlotInfos(const FInstancedSkinnedMeshSceneProxyDesc & Object)
```

AST · строки 85–88

```
87 Возвращает GetMaterialSlotInfos<FSkinnedMeshSceneProxyDesc>(Object)
```

<a id="sym-1347983"></a>

## __anon4b5233c90102

Source/Runtime/Engine/Private/Rendering/NaniteStreamingManager.cpp, строка 200 · function

```
__anon4b5233c90102(const TArray<FString>& Args)
```

Лямбда AST · строки 200–202

```
200 Захват лямбды — []
201 Записывает в bPendingPoolReset значение true
```

<a id="sym-1347984"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Private/Rendering/NaniteStreamingManager.cpp, строка 277 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNaniteStreaming,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1347985"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Rendering/NaniteStreamingManager.cpp, строка 278 · prototype

```
DEFINE_LOG_CATEGORY(LogNaniteStreaming)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1347986"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Engine/Private/Rendering/NaniteStreamingManager.cpp, строка 280 · prototype

```
CSV_DEFINE_CATEGORY(NaniteStreaming,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1347987"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Engine/Private/Rendering/NaniteStreamingManager.cpp, строка 281 · prototype

```
CSV_DEFINE_CATEGORY(NaniteStreamingDetail,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1347988"></a>

## Nanite::VerificationLevel

Source/Runtime/Engine/Private/Rendering/NaniteStreamingManager.cpp, строка 286 · function

```
int32 Nanite::VerificationLevel()
```

AST · строки 286–293

```
288 Ветка препроцессора — #if DO_CHECK
289   Возвращает GNaniteStreamingVerificationLevel
290   Ветка препроцессора — #else
291     Возвращает 0
```

<a id="sym-1347989"></a>

## Nanite::GetMaxPagePoolSizeInMB

Source/Runtime/Engine/Private/Rendering/NaniteStreamingManager.cpp, строка 299 · function

```
uint32 Nanite::GetMaxPagePoolSizeInMB()
```

AST · строки 299–304

```
301 Объявляет — const uint32 DesiredSizeInMB = IsRHIDeviceAMD() ? 4095 : 2048;
302 Объявляет — const uint32 MaxSizeInMB = (uint32)(GRHIGlobals.MaxViewSizeBytesForNonTypedBuffer >> 20);
303 Возвращает FMath::Min(DesiredSizeInMB, MaxSizeInMB)
```

<a id="sym-1347990"></a>

## Nanite::FMemcpy_CS::DECLARE_GLOBAL_SHADER

Source/Runtime/Engine/Private/Rendering/NaniteStreamingManager.cpp, строка 308 · prototype

```
Nanite::FMemcpy_CS::DECLARE_GLOBAL_SHADER(FMemcpy_CS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1347991"></a>

## Nanite::FMemcpy_CS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Engine/Private/Rendering/NaniteStreamingManager.cpp, строка 309 · prototype

```
Nanite::FMemcpy_CS::SHADER_USE_PARAMETER_STRUCT(FMemcpy_CS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1347992"></a>

## Nanite::FMemcpy_CS::SHADER_PARAMETER

Source/Runtime/Engine/Private/Rendering/NaniteStreamingManager.cpp, строка 312 · function

```
FParameters, Nanite::FMemcpy_CS::SHADER_PARAMETER(uint32,SrcOffset)
```

Возвращает результат DoesPlatformSupportNanite с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 312–321

```
320 Возвращает DoesPlatformSupportNanite(Parameters.Platform)
```

<a id="sym-1347993"></a>

## Nanite::AddPass_Memcpy

Source/Runtime/Engine/Private/Rendering/NaniteStreamingManager.cpp, строка 326 · function

```
void Nanite::AddPass_Memcpy(FRDGBuilder & GraphBuilder,FRDGBufferUAVRef UAV,uint32 DstOffset,uint32 SrcOffset,uint32 Length)
```

AST · строки 326–351

```
328 Вызывает check(Length >= NANITE_ROOT_PAGE_GPU_SIZE)
329 Вызывает check(SrcOffset >= DstOffset + Length || DstOffset >= SrcOffset + Length)
331 Вызывает check((DstOffset & 15u) == 0u)
332 Вызывает check((SrcOffset & 15u) == 0u)
333 Вызывает check((Length & 15u) == 0u)
335 Объявляет — const uint32 NumThreads = Length >> 4;
337 Объявляет — FMemcpy_CS::FParameters* PassParameters = GraphBuilder.AllocParameters<FMemcpy_CS::FParameters>();
338 Записывает в PassParameters->SrcOffset значение SrcOffset
339 Записывает в PassParameters->DstOffset значение DstOffset
340 Записывает в PassParameters->NumThreads значение NumThreads
341 Записывает в PassParameters->DstBuffer значение UAV
343 Объявляет — auto ComputeShader = GetGlobalShaderMap(GMaxRHIFeatureLevel)->GetShader<FMemcpy_CS>();
344 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("Memcpy"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCountWrapped(NumThreads, 64) )
```

<a id="sym-1347994"></a>

## Nanite::AddPass_Memmove

Source/Runtime/Engine/Private/Rendering/NaniteStreamingManager.cpp, строка 353 · function

```
void Nanite::AddPass_Memmove(FRDGBuilder & GraphBuilder,FRDGBufferUAVRef UAV,uint32 DstOffset,uint32 SrcOffset,uint32 Length)
```

AST · строки 353–372

```
355 Если (DstOffset == SrcOffset)
357   Завершает вызов без значения
360 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "Memmove")
361 Объявляет — const uint32 DeltaOffset = (DstOffset > SrcOffset) ? (DstOffset - SrcOffset) : (SrcOffset - DstOffset);
362 Объявляет — const uint32 MaxBlockSize = FMath::Min(FMath::Min(Length, DeltaOffset), 16u << 20);
363 Объявляет — const bool bReverseCopy = (DstOffset > SrcOffset);
365 Цикл — for (uint32 i = 0; i < Length; i += MaxBlockSize)
367   Объявляет — const uint32 BlockSize = FMath::Min(Length - i, MaxBlockSize);
368   Объявляет — const uint32 Offset = bReverseCopy ? (Length - i - BlockSize) : i;
370   Вызывает AddPass_Memcpy(GraphBuilder, UAV, DstOffset + Offset, SrcOffset + Offset, BlockSize)
```

<a id="sym-1347995"></a>

## Nanite::FHierarchyDepthManager::FHierarchyDepthManager

Source/Runtime/Engine/Private/Rendering/NaniteStreamingManager.cpp, строка 377 · function

```
Nanite::FHierarchyDepthManager::FHierarchyDepthManager(uint32 MaxDepth)
```

Передаёт управление DepthHistogram.SetNumZeroed с аргументами MaxDepth + 1. Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает DepthHistogram.SetNumZeroed(MaxDepth + 1)
```

<a id="sym-1347996"></a>

## Nanite::FHierarchyDepthManager::Add

Source/Runtime/Engine/Private/Rendering/NaniteStreamingManager.cpp, строка 382 · function

```
void Nanite::FHierarchyDepthManager::Add(uint32 Depth)
```

AST · строки 382–385

```
384 Операция — DepthHistogram[Depth]++
```

<a id="sym-1347997"></a>

## Nanite::FHierarchyDepthManager::Remove

Source/Runtime/Engine/Private/Rendering/NaniteStreamingManager.cpp, строка 386 · function

```
void Nanite::FHierarchyDepthManager::Remove(uint32 Depth)
```

AST · строки 386–391

```
388 Объявляет — uint32& Count = DepthHistogram[Depth];
389 Вызывает check(Count > 0u)
390 Операция — Count--
```

<a id="sym-1347998"></a>

## Nanite::FHierarchyDepthManager::CalculateNumLevels

Source/Runtime/Engine/Private/Rendering/NaniteStreamingManager.cpp, строка 393 · function

```
uint32 Nanite::FHierarchyDepthManager::CalculateNumLevels() const
```

AST · строки 393–403

```
395 Цикл — for (int32 Depth = uint32(DepthHistogram.Num() - 1); Depth >= 0; Depth--)
397   Если (DepthHistogram[Depth] != 0u)
399     Возвращает uint32(Depth) + 1u
402 Возвращает 0u
```

<a id="sym-1347999"></a>

## Nanite::FRingBufferAllocator::FRingBufferAllocator

Source/Runtime/Engine/Private/Rendering/NaniteStreamingManager.cpp, строка 411 · function

```
Nanite::FRingBufferAllocator::FRingBufferAllocator(uint32 Size)
```

AST · строки 411–415

```
411 Инициализирует — : BufferSize(Size)
414 Вызывает Reset()
```

<a id="sym-1348000"></a>

## Nanite::FRingBufferAllocator::Reset

Source/Runtime/Engine/Private/Rendering/NaniteStreamingManager.cpp, строка 417 · function

```
void Nanite::FRingBufferAllocator::Reset()
```

AST · строки 417–424

```
419 Записывает в ReadOffset значение 0u
420 Записывает в WriteOffset значение 0u
421 Ветка препроцессора — #if DO_CHECK
422   Вызывает SizeQueue.Empty()
```


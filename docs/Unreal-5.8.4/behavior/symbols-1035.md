# Записи 1034001–1035000

[По модулям](README.md) · [Предыдущий том](symbols-1034.md) · [Следующий том](symbols-1036.md)

<a id="sym-1034001"></a>

## FInteractiveToolStack::GetLastActiveToolIcon

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 302 · function

```
const FSlateIcon & FInteractiveToolStack::GetLastActiveToolIcon() const
```

Границы Ctags · строки 302–305

```
304 Возвращает SortedToolStack.Last().Value->GetIcon()
```

<a id="sym-1034002"></a>

## FInteractiveToolStack::GetLastActiveToolLabel

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 307 · function

```
const FText & FInteractiveToolStack::GetLastActiveToolLabel() const
```

Границы Ctags · строки 307–310

```
309 Возвращает SortedToolStack.Last().Value->GetLabel()
```

<a id="sym-1034003"></a>

## FInteractiveToolStack::GetLastActiveToolDescription

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 312 · function

```
const FText & FInteractiveToolStack::GetLastActiveToolDescription() const
```

Границы Ctags · строки 312–315

```
314 Возвращает SortedToolStack.Last().Value->GetDescription()
```

<a id="sym-1034004"></a>

## FInteractiveToolStack::GetStack

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/InteractiveToolStack.cpp, строка 317 · function

```
const TArray<TPair<FString,TSharedPtr<FUICommandInfo>>> & FInteractiveToolStack::GetStack() const
```

Границы Ctags · строки 317–320

```
319 Возвращает OriginalStack
```

<a id="sym-1034005"></a>

## UE::Editor::Gizmos::RegisterSceneSnappingManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 27 · function

```
bool UE::Editor::Gizmos::RegisterSceneSnappingManager(UInteractiveToolsContext * InToolsContext)
```

AST · строки 27–51

```
29 Если (!ensure(InToolsContext))
31   Возвращает false
35 Объявляет — const UEditorSceneSnappingManager* FoundRegisteredSnappingManager = InToolsContext->ContextObjectStore->FindContext<UEditorSceneSnappingManager>();
36 Если (FoundRegisteredSnappingManager)
38   Возвращает true
41 Объявляет — UEditorSceneSnappingManager* SnappingManager = NewObject<UEditorSceneSnappingManager>(InToolsContext->ToolManager);
42 Если (!ensure(SnappingManager))
44   Возвращает false
47 Вызывает SnappingManager->Initialize(InToolsContext)
48 Вызывает InToolsContext->ContextObjectStore->AddContextObject(SnappingManager)
50 Возвращает true
```

<a id="sym-1034006"></a>

## UE::Editor::Gizmos::DeregisterSceneSnappingManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 53 · function

```
bool UE::Editor::Gizmos::DeregisterSceneSnappingManager(const UInteractiveToolsContext * InToolsContext)
```

AST · строки 53–67

```
55 Если (!ensure(InToolsContext))
57   Возвращает false
60 Если (UEditorSceneSnappingManager* FoundRegisteredSnappingManager = InToolsContext->ContextObjectStore->FindContext<UEditorSceneSnappingManager>())
62   Вызывает FoundRegisteredSnappingManager->Shutdown()
63   Вызывает InToolsContext->ContextObjectStore->RemoveContextObject(FoundRegisteredSnappingManager)
66 Возвращает true
```

<a id="sym-1034007"></a>

## UE::Editor::Gizmos::FindSceneSnappingManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 69 · function

```
UEditorSceneSnappingManager * UE::Editor::Gizmos::FindSceneSnappingManager(const UInteractiveToolManager * InToolManager)
```

AST · строки 69–82

```
71 Если (!ensure(InToolManager))
73   Возвращает nullptr
76 Если (UEditorSceneSnappingManager* FoundRegisteredSnappingManager = InToolManager->GetContextObjectStore()->FindContext<UEditorSceneSnappingManager>())
78   Возвращает FoundRegisteredSnappingManager
81 Возвращает nullptr
```

<a id="sym-1034008"></a>

## UE::Editor::Gizmos::Private::FEditorSceneSnappingManagerDebug::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 93 · function

```
void UE::Editor::Gizmos::Private::FEditorSceneSnappingManagerDebug::Tick(float DeltaTime)
```

AST · строки 93–115

```
95 Если (!QueriesAPI || !DebugData.bShouldTick)
97   Завершает вызов без значения
100 Если (UWorld* World = QueriesAPI->GetCurrentEditingWorld(); DebugData.bHasValidHit && World)
103   Объявляет — const FColor DebugColor = FColor::Cyan;
104   Вызывает DrawDebugDirectionalArrow(World, DebugData.LineStart, DebugData.LineEnd, 80.0f, DebugColor)
105   Вызывает DrawDebugPoint(World, DebugData.Point, 10.0f, FColor::Cyan)
106   Вызывает DrawDebugCrosshairs(World, DebugData.Point, FRotator::ZeroRotator, 1000.0f, FColor::Red)
108   Объявляет — FVector Axis0 = DebugData.AxisY;
109   Объявляет — FVector Axis1 = DebugData.AxisX;
110   Вызывает DrawDebugCircle(World, DebugData.Point, 100.0f, 16, DebugColor, false, -1, 0, 0, Axis0, Axis1)
```

<a id="sym-1034009"></a>

## UE::Editor::Gizmos::Private::FEditorSceneSnappingManagerDebug::GetStatId

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 117 · function

```
TStatId UE::Editor::Gizmos::Private::FEditorSceneSnappingManagerDebug::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UEditorSceneSnappingManager, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UEditorSceneSnappingManager, STATGROUP_Tickables)
```

<a id="sym-1034010"></a>

## UE::Editor::Gizmos::Private::FEditorSceneSnappingManagerDebug::GetTickableTickType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 122 · function

```
ETickableTickType UE::Editor::Gizmos::Private::FEditorSceneSnappingManagerDebug::GetTickableTickType() const
```

AST · строки 122–125

```
124 Возвращает ETickableTickType::Conditional
```

<a id="sym-1034011"></a>

## UE::Editor::Gizmos::Private::FEditorSceneSnappingManagerDebug::IsTickable

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 127 · function

```
bool UE::Editor::Gizmos::Private::FEditorSceneSnappingManagerDebug::IsTickable() const
```

AST · строки 127–130

```
129 Возвращает DebugData.bShouldTick && FTickableEditorObject::IsTickable()
```

<a id="sym-1034012"></a>

## UE::Editor::Gizmos::Private::FEditorSceneSnappingManagerDebug::FDebugData::Reset

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 149 · function

```
void UE::Editor::Gizmos::Private::FEditorSceneSnappingManagerDebug::FDebugData::Reset()
```

AST · строки 149–159

```
151 Записывает в bHasValidHit значение false
152 Записывает в LineStart значение FVector::ZeroVector
153 Записывает в LineEnd значение FVector::ZeroVector
154 Записывает в Point значение FVector::ZeroVector
155 Записывает в Normal значение FVector::ForwardVector
156 Записывает в AxisX значение FVector::RightVector
157 Записывает в AxisY значение FVector::UpVector
158 Записывает в HitLabel значение TEXT("")
```

<a id="sym-1034013"></a>

## UEditorSceneSnappingManager::UEditorSceneSnappingManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 165 · function

```
UEditorSceneSnappingManager::UEditorSceneSnappingManager()
```

AST · строки 165–168

```
167 Записывает в Debug значение MakeUnique<UE::Editor::Gizmos::Private::FEditorSceneSnappingManagerDebug>()
```

<a id="sym-1034014"></a>

## UEditorSceneSnappingManager::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 170 · function

```
void UEditorSceneSnappingManager::Initialize(const TObjectPtr<UInteractiveToolsContext> & InToolsContext)
```

AST · строки 170–180

```
172 Объявляет — UInteractiveToolManager* ToolManager = InToolsContext ? InToolsContext->ToolManager : nullptr;
173 Записывает в QueriesAPI значение ToolManager ? ToolManager->GetContextQueriesAPI() : nullptr
175 Вызывает RegisterSnapQueryTargetHandler(MakeUnique<UE::Editor::Gizmos::FGizmoGridSnapper>(InToolsContext))
176 Вызывает RegisterSnapQueryTargetHandler(MakeUnique<UE::Editor::Gizmos::FGizmoTransformSnapper>(InToolsContext))
178 Записывает в Debug->QueriesAPI значение QueriesAPI
179 Записывает в Debug->DebugData.bShouldTick значение true
```

<a id="sym-1034015"></a>

## UEditorSceneSnappingManager::Shutdown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 182 · function

```
void UEditorSceneSnappingManager::Shutdown()
```

AST · строки 182–190

```
184 Записывает в Debug->DebugData.bShouldTick значение false
185 Записывает в Debug->QueriesAPI значение nullptr
187 Вызывает QueryTargetHandlers.Reset()
189 Записывает в QueriesAPI значение nullptr
```

<a id="sym-1034016"></a>

## UEditorSceneSnappingManager::ExecuteSceneHitQueryPrimitiveTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 192 · function

```
bool UEditorSceneSnappingManager::ExecuteSceneHitQueryPrimitiveTransform(const FSceneHitQueryRequest & InRequest,TArray<FSceneHitQueryResult> & OutResults) const
```

AST · строки 192–276

```
194 Объявляет — const FCollisionObjectQueryParams ObjectQueryParams(FCollisionObjectQueryParams::AllObjects);
195 Объявляет — FCollisionQueryParams QueryParams = FCollisionQueryParams::DefaultQueryParam;
196 Записывает в QueryParams.bTraceComplex значение true
197 Записывает в QueryParams.bReturnFaceIndex значение false
199 Объявляет — const UWorld* World = QueriesAPI->GetCurrentEditingWorld();
200 Если (!World)
202   Возвращает false
205 Объявляет — TArray<FHitResult> HitResults;
206 Объявляет — const FVector RayEnd = InRequest.WorldRay.PointAt(HALF_WORLD_MAX);
207 Если (World->LineTraceMultiByObjectType(HitResults, (FVector)InRequest.WorldRay.Origin, RayEnd, ObjectQueryParams, QueryParams))
209   Вызывает HitResults.SetNum(Algo::RemoveIf(HitResults, [&](const FHitResult& InHitResult) { return !InRequest.VisibilityFilter.IsVisible(InHitResult.Component.Get()); }))
214   Если (HitResults.IsEmpty())
216     Возвращает false
219   Вызывает OutResults.SetNum(HitResults.Num())
220   Вызывает Algo::Transform(HitResults, OutResults, [&](const FHitResult& InHitResult) { FSceneHitQueryResult HitQueryResult; HitQueryResult.HitResult = InHitResult; HitQueryResult.TargetActor = InHitResult.GetActor(); HitQueryResult.TargetComponent = InHitResult.GetComponent(); HitQueryResult.Position = InHitResult.GetActor() ? InHitResult.GetActor()->GetActorLocation() : FVector(InHitResult.ImpactPoint); return HitQueryResult; })
232   Объявляет — using namespace UE::Editor::Gizmos::Private;
233   Если (FEditorSceneSnappingManagerDebug::bDebugEnabled && !OutResults.IsEmpty())
235     Вызывает Algo::StableSort(HitResults, [WorldRay = InRequest.WorldRay](const FHitResult& A, const FHitResult& B) { return FVector::Distance(WorldRay.Origin, A.GetActor()->GetActorLocation()) < FVector::Distance(WorldRay.Origin, B.GetActor()->GetActorLocation()); })
240     Объявляет — const FHitResult* FirstValidHitResult = Algo::FindBy( HitResults, true, [&](const FHitResult& InHitResult) { return InHitResult.GetActor() != nullptr; });
248     Вызывает Debug->DebugData.Reset()
250     Если (FirstValidHitResult)
252       Объявляет — FViewCameraState CameraState;
253       Вызывает QueriesAPI->GetCurrentViewState(CameraState)
255       Объявляет — FPlane HitPlane(FirstValidHitResult->GetActor()->GetActorLocation(), CameraState.Forward());
257       Объявляет — FEditorSceneSnappingManagerDebug::FDebugData& DebugData = Debug->DebugData;
259       Записывает в DebugData.bHasValidHit значение true
260       Записывает в DebugData.Point значение FirstValidHitResult->GetActor()->GetActorLocation()
261       Записывает в DebugData.Normal значение HitPlane.GetNormal()
262       Записывает в DebugData.AxisX значение CameraState.Up()
263       Записывает в DebugData.AxisY значение CameraState.Right()
264       Записывает в DebugData.LineStart значение InRequest.WorldRay.Origin
265       Записывает в DebugData.LineEnd значение FirstValidHitResult->Location
266       Записывает в DebugData.HitLabel значение FString::Printf(TEXT("Actor: %s"), *FirstValidHitResult->GetActor()->GetActorLabel())
272   Возвращает true
275 Возвращает false
```

<a id="sym-1034017"></a>

## UEditorSceneSnappingManager::ExecuteSceneHitQueryPrimitiveTransform::__anon20b46c970102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 210 · function

```
UEditorSceneSnappingManager::ExecuteSceneHitQueryPrimitiveTransform::__anon20b46c970102(const FHitResult& InHitResult)
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — [&]
211 Возвращает !InRequest.VisibilityFilter.IsVisible(InHitResult.Component.Get())
```

<a id="sym-1034018"></a>

## UEditorSceneSnappingManager::ExecuteSceneHitQueryPrimitiveTransform::__anon20b46c970202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 221 · function

```
UEditorSceneSnappingManager::ExecuteSceneHitQueryPrimitiveTransform::__anon20b46c970202(const FHitResult& InHitResult)
```

Лямбда AST · строки 221–229

```
220 Захват лямбды — [&]
222 Объявляет — FSceneHitQueryResult HitQueryResult;
223 Записывает в HitQueryResult.HitResult значение InHitResult
224 Записывает в HitQueryResult.TargetActor значение InHitResult.GetActor()
225 Записывает в HitQueryResult.TargetComponent значение InHitResult.GetComponent()
226 Записывает в HitQueryResult.Position значение InHitResult.GetActor() ? InHitResult.GetActor()->GetActorLocation() : FVector(InHitResult.ImpactPoint)
228 Возвращает HitQueryResult
```

<a id="sym-1034019"></a>

## UEditorSceneSnappingManager::ExecuteSceneHitQueryPrimitiveTransform::__anon20b46c970302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 236 · function

```
UEditorSceneSnappingManager::ExecuteSceneHitQueryPrimitiveTransform::__anon20b46c970302(const FHitResult& A, const FHitResult& B)
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [WorldRay = InRequest.WorldRay]
237 Возвращает FVector::Distance(WorldRay.Origin, A.GetActor()->GetActorLocation()) < FVector::Distance(WorldRay.Origin, B.GetActor()->GetActorLocation())
```

<a id="sym-1034020"></a>

## UEditorSceneSnappingManager::ExecuteSceneHitQueryPrimitiveTransform::__anon20b46c970402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 244 · function

```
UEditorSceneSnappingManager::ExecuteSceneHitQueryPrimitiveTransform::__anon20b46c970402(const FHitResult& InHitResult)
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [&]
245 Возвращает InHitResult.GetActor() != nullptr
```

<a id="sym-1034021"></a>

## UEditorSceneSnappingManager::ExecuteSceneHitQuery

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 278 · function

```
bool UEditorSceneSnappingManager::ExecuteSceneHitQuery(const FSceneHitQueryRequest & InRequest,FSceneHitQueryResult & OutResult) const
```

AST · строки 278–288

```
280 Объявляет — TArray<FSceneHitQueryResult> HitResults;
281 Объявляет — const bool bResult = ExecuteSceneHitQuery(InRequest, HitResults);
282 Если (bResult && !HitResults.IsEmpty())
284   Записывает в OutResult значение HitResults[0]
287 Возвращает bResult
```

<a id="sym-1034022"></a>

## UEditorSceneSnappingManager::ExecuteSceneHitQuery

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 290 · function

```
bool UEditorSceneSnappingManager::ExecuteSceneHitQuery(const FSceneHitQueryRequest & InRequest,TArray<FSceneHitQueryResult> & OutResults) const
```

AST · строки 290–307

```
292 Если (!QueriesAPI)
294   Возвращает false
298 Если (EnumHasAnyFlags(InRequest.TargetTypes, ESceneHitQueryTargetType::PrimitiveTransform))
300   Если (ExecuteSceneHitQueryPrimitiveTransform(InRequest, OutResults))
302     Возвращает true
306 Возвращает false
```

<a id="sym-1034023"></a>

## UEditorSceneSnappingManager::ExecuteSceneSnapQuery

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 309 · function

```
bool UEditorSceneSnappingManager::ExecuteSceneSnapQuery(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

AST · строки 309–337

```
311 Если (!QueriesAPI)
313   Возвращает false
317 Если (!QueriesAPI->GetCurrentSnappingSettings().bIsSnappingActive)
319   Возвращает false
322 Выбор ветви — switch (InRequest.RequestType)
324   Ветка ESceneSnapQueryType::Position
325     Возвращает ExecuteSceneSnapQueryPosition(InRequest, OutResults)
326   Ветка ESceneSnapQueryType::Rotation
327     Возвращает ExecuteSceneSnapQueryRotation(InRequest, OutResults)
328   Ветка ESceneSnapQueryType::RotationAngle
329     Возвращает ExecuteSceneSnapQueryRotationAngle(InRequest, OutResults)
330   Ветка ESceneSnapQueryType::Scale
331     Возвращает ExecuteSceneSnapQueryScale(InRequest, OutResults)
332   Ветка default
333     Вызывает ensureMsgf(false, TEXT("Only Position, Rotation and Scale Snap Queries are supported"))
336 Возвращает false
```

<a id="sym-1034024"></a>

## UEditorSceneSnappingManager::RegisterSnapQueryTargetHandler

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 339 · function

```
void UEditorSceneSnappingManager::RegisterSnapQueryTargetHandler(TUniquePtr<FSceneSnapQueryTargetHandler> && InHandler)
```

AST · строки 339–342

```
341 Вызывает QueryTargetHandlers.Emplace(MoveTemp(InHandler))
```

<a id="sym-1034025"></a>

## UEditorSceneSnappingManager::DeregisterSnapQueryTargetHandler

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 344 · function

```
void UEditorSceneSnappingManager::DeregisterSnapQueryTargetHandler(const FName InHandlerName)
```

AST · строки 344–356

```
346 Объявляет — const int32 HandlerIdx = QueryTargetHandlers.IndexOfByPredicate( [InHandlerName](const TUniquePtr<FSceneSnapQueryTargetHandler>& InHandler) { return InHandler->TargetName == InHandlerName; });
352 Если (HandlerIdx != INDEX_NONE)
354   Вызывает QueryTargetHandlers.RemoveAt(HandlerIdx)
```

<a id="sym-1034026"></a>

## UEditorSceneSnappingManager::DeregisterSnapQueryTargetHandler::__anon20b46c970502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 348 · function

```
UEditorSceneSnappingManager::DeregisterSnapQueryTargetHandler::__anon20b46c970502(const TUniquePtr<FSceneSnapQueryTargetHandler>& InHandler)
```

Лямбда AST · строки 348–350

```
347 Захват лямбды — [InHandlerName]
349 Возвращает InHandler->TargetName == InHandlerName
```

<a id="sym-1034027"></a>

## UEditorSceneSnappingManager::ExecuteSceneSnapQueryPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 358 · function

```
bool UEditorSceneSnappingManager::ExecuteSceneSnapQueryPosition(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

AST · строки 358–379

```
360 Объявляет — using namespace UE::Editor::Gizmos;
362 Если (!QueriesAPI)
364   Возвращает false
367 Перебор — for (const TUniquePtr<FSceneSnapQueryTargetHandler>& Handler : QueryTargetHandlers)
369   Если (Handler->IsQueryTypeSupported(ESceneSnapQueryType::Position))
371     Если (Handler->SnapPosition(InRequest, OutResults) == ESceneSnapQueryTargetResult::Snapped)
373       Возвращает true
378 Возвращает false
```

<a id="sym-1034028"></a>

## UEditorSceneSnappingManager::ExecuteSceneSnapQueryRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 381 · function

```
bool UEditorSceneSnappingManager::ExecuteSceneSnapQueryRotation(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

AST · строки 381–402

```
383 Объявляет — using namespace UE::Editor::Gizmos;
385 Если (!QueriesAPI)
387   Возвращает false
390 Перебор — for (const TUniquePtr<FSceneSnapQueryTargetHandler>& Handler : QueryTargetHandlers)
392   Если (Handler->IsQueryTypeSupported(ESceneSnapQueryType::Rotation))
394     Если (Handler->SnapRotation(InRequest, OutResults) == ESceneSnapQueryTargetResult::Snapped)
396       Возвращает true
401 Возвращает false
```

<a id="sym-1034029"></a>

## UEditorSceneSnappingManager::ExecuteSceneSnapQueryRotationAngle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 404 · function

```
bool UEditorSceneSnappingManager::ExecuteSceneSnapQueryRotationAngle(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

AST · строки 404–439

```
406 Объявляет — using namespace UE::Editor::Gizmos;
408 Если (!QueriesAPI)
410   Возвращает false
414 Объявляет — const EAxis::Type Axis = EAxis::FromAxisList(InRequest.AxisList);
415 Если (Axis == EAxis::None && InRequest.AxisList != EAxisList::Screen)
417   Возвращает false
420 Перебор — for (const TUniquePtr<FSceneSnapQueryTargetHandler>& Handler : QueryTargetHandlers)
422   Если (Handler->IsQueryTypeSupported(ESceneSnapQueryType::RotationAngle))
424     Объявляет — double SnappedAngle;
425     Если (Handler->SnapRotationAxisAngle(InRequest.RotationAngle, SnappedAngle, InRequest.AxisList) == ESceneSnapQueryTargetResult::Snapped)
427       Объявляет — FSceneSnapQueryResult SnapResult;
428       Записывает в SnapResult.TargetType значение Handler->GetTargetTypes()
429       Записывает в SnapResult.RotationAngle значение SnappedAngle
431       Вызывает OutResults.Emplace(SnapResult)
433       Возвращает true
438 Возвращает false
```

<a id="sym-1034030"></a>

## UEditorSceneSnappingManager::ExecuteSceneSnapQueryScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingManager.cpp, строка 441 · function

```
bool UEditorSceneSnappingManager::ExecuteSceneSnapQueryScale(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

AST · строки 441–462

```
443 Объявляет — using namespace UE::Editor::Gizmos;
445 Если (!QueriesAPI)
447   Возвращает false
450 Перебор — for (const TUniquePtr<FSceneSnapQueryTargetHandler>& Handler : QueryTargetHandlers)
452   Если (Handler->IsQueryTypeSupported(ESceneSnapQueryType::Scale))
454     Если (Handler->SnapScale(InRequest, OutResults) == ESceneSnapQueryTargetResult::Snapped)
456       Возвращает true
461 Возвращает false
```

<a id="sym-1034031"></a>

## UE::EditorSnappingUtil::GetActorComponents

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/EditorSnappingUtil.h, строка 17 · function

```
bool UE::EditorSnappingUtil::GetActorComponents(const TConstArrayView<AActor * > & InActors,TArray<const ComponentType * > & OutComponents)
```

AST · строки 17–36

```
19 Вызывает OutComponents.Reset()
20 Вызывает OutComponents.Reserve(InActors.Num())
22 Перебор — for (const AActor* Actor : InActors)
24   Если (!Actor)
26     Переходит к следующей итерации — continue;
29   Объявляет — TArray<const ComponentType*> ComponentsInActor;
30   Вызывает Actor->GetComponents<const ComponentType>(ComponentsInActor, true)
32   Вызывает OutComponents.Append(ComponentsInActor)
35 Возвращает !OutComponents.IsEmpty()
```

<a id="sym-1034032"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::FGizmoGridSnapper

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.cpp, строка 12 · function

```
UE::Editor::Gizmos::FGizmoGridSnapper::FGizmoGridSnapper(const UInteractiveToolsContext * InToolsContext)
```

AST · строки 12–18

```
14 Записывает в TargetName значение "Grid"
16 Объявляет — UInteractiveToolManager* ToolManager = InToolsContext ? InToolsContext->ToolManager.Get() : nullptr;
17 Записывает в QueriesAPI значение ToolManager ? ToolManager->GetContextQueriesAPI() : nullptr
```

<a id="sym-1034033"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.cpp, строка 20 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapPosition(const FGizmoGridSnapperRequest & InTargetRequest,const FVector & InPosition,FVector & OutSnappedPosition,const EAxisList::Type InAxisList) const
```

AST · строки 20–40

```
22 Записывает в OutSnappedPosition значение InPosition
24 Объявляет — const bool bSnapX = InAxisList & EAxisList::X || InAxisList & EAxisList::Screen;
25 Объявляет — const bool bSnapY = InAxisList & EAxisList::Y || InAxisList & EAxisList::Screen;
26 Объявляет — const bool bSnapZ = InAxisList & EAxisList::Z || InAxisList & EAxisList::Screen;
28 Если (!bSnapX && !bSnapY && !bSnapZ)
30   Возвращает ESceneSnapQueryTargetResult::NotSnapped
33 Объявляет — const FVector GridSize = InTargetRequest.PositionGridSize;
35 Записывает в OutSnappedPosition.X значение bSnapX ? ::GizmoMath::SnapToIncrement(InPosition.X, GridSize.X) : InPosition.X
36 Записывает в OutSnappedPosition.Y значение bSnapY ? ::GizmoMath::SnapToIncrement(InPosition.Y, GridSize.Y) : InPosition.Y
37 Записывает в OutSnappedPosition.Z значение bSnapZ ? ::GizmoMath::SnapToIncrement(InPosition.Z, GridSize.Z) : InPosition.Z
39 Возвращает ESceneSnapQueryTargetResult::Snapped
```

<a id="sym-1034034"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.cpp, строка 42 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapPosition(const FVector & InPosition,FVector & OutSnappedPosition,const EAxisList::Type InAxisList) const
```

AST · строки 42–61

```
44 Записывает в OutSnappedPosition значение InPosition
46 Если (!QueriesAPI)
48   Возвращает ESceneSnapQueryTargetResult::Unsupported
51 Если (const FToolContextSnappingConfiguration SnappingConfig = QueriesAPI->GetCurrentSnappingSettings(); SnappingConfig.IsPositionGridSnappingActive())
54   Объявляет — FGizmoGridSnapperRequest GridRequest;
55   Записывает в GridRequest.PositionGridSize значение SnappingConfig.PositionGridDimensions
57   Возвращает SnapPosition(GridRequest, InPosition, OutSnappedPosition, InAxisList)
60 Возвращает ESceneSnapQueryTargetResult::Disabled
```

<a id="sym-1034035"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapPositionAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.cpp, строка 63 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapPositionAxis(const FGizmoGridSnapperRequest & InTargetRequest,const double InAxisValue,double & OutSnappedAxisValue,const EAxisList::Type InAxis) const
```

AST · строки 63–77

```
65 Записывает в OutSnappedAxisValue значение InAxisValue
67 Если (!ensure(InAxis != EAxisList::Screen))
69   Возвращает ESceneSnapQueryTargetResult::Unsupported
72 Объявляет — const FVector GridSize = InTargetRequest.PositionGridSize;
74 Записывает в OutSnappedAxisValue значение ::GizmoMath::SnapToIncrement(InAxisValue, GridSize.GetComponentForAxis(EAxis::FromAxisList(InAxis)))
76 Возвращает ESceneSnapQueryTargetResult::Snapped
```

<a id="sym-1034036"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapPositionAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.cpp, строка 79 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapPositionAxis(const double InAxisValue,double & OutSnappedAxisValue,const EAxisList::Type InAxis) const
```

AST · строки 79–98

```
81 Записывает в OutSnappedAxisValue значение InAxisValue
83 Если (!QueriesAPI)
85   Возвращает ESceneSnapQueryTargetResult::Unsupported
88 Если (const FToolContextSnappingConfiguration SnappingConfig = QueriesAPI->GetCurrentSnappingSettings(); SnappingConfig.IsPositionGridSnappingActive())
91   Объявляет — FGizmoGridSnapperRequest GridRequest;
92   Записывает в GridRequest.PositionGridSize значение SnappingConfig.PositionGridDimensions
94   Возвращает SnapPositionAxis(GridRequest, InAxisValue, OutSnappedAxisValue, InAxis)
97 Возвращает ESceneSnapQueryTargetResult::Disabled
```

<a id="sym-1034037"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.cpp, строка 100 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapRotation(const FGizmoGridSnapperRequest & InTargetRequest,const FQuat & InRotation,FQuat & OutSnappedRotation,const EAxisList::Type InAxisList) const
```

AST · строки 100–127

```
102 Записывает в OutSnappedRotation значение InRotation
104 Объявляет — const bool bSnapRoll = InAxisList & EAxisList::X || InAxisList & EAxisList::Screen;
105 Объявляет — const bool bSnapPitch = InAxisList & EAxisList::Y || InAxisList & EAxisList::Screen;
106 Объявляет — const bool bSnapYaw = InAxisList & EAxisList::Z || InAxisList & EAxisList::Screen;
108 Если (!bSnapRoll && !bSnapPitch && !bSnapYaw)
110   Возвращает ESceneSnapQueryTargetResult::NotSnapped
113 Объявляет — const FRotator GridSize = InTargetRequest.RotationGridSize;
115 Объявляет — UE::Math::TVector<double> Axis;
116 Объявляет — double AngleRad;
117 Вызывает InRotation.ToAxisAndAngle(Axis, AngleRad)
119 Объявляет — double AngleDeg = FMath::RadiansToDegrees(AngleRad);
121 Записывает в AngleDeg значение ::GizmoMath::SnapToIncrement(AngleDeg, GridSize.Pitch)
122 Записывает в AngleRad значение FMath::DegreesToRadians(AngleDeg)
124 Записывает в OutSnappedRotation значение FQuat(Axis, AngleRad)
126 Возвращает ESceneSnapQueryTargetResult::Snapped
```

<a id="sym-1034038"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.cpp, строка 129 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapRotation(const FQuat & InRotation,FQuat & OutSnappedRotation,const EAxisList::Type InAxisList) const
```

AST · строки 129–148

```
131 Записывает в OutSnappedRotation значение InRotation
133 Если (!QueriesAPI)
135   Возвращает ESceneSnapQueryTargetResult::Unsupported
138 Если (const FToolContextSnappingConfiguration SnappingConfig = QueriesAPI->GetCurrentSnappingSettings(); SnappingConfig.IsRotationGridSnappingActive())
141   Объявляет — FGizmoGridSnapperRequest GridRequest;
142   Записывает в GridRequest.RotationGridSize значение SnappingConfig.RotationGridAngles
144   Возвращает SnapRotation(GridRequest, InRotation, OutSnappedRotation, InAxisList)
147 Возвращает ESceneSnapQueryTargetResult::Disabled
```

<a id="sym-1034039"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapRotationAxisAngle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.cpp, строка 150 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapRotationAxisAngle(const FGizmoGridSnapperRequest & InTargetRequest,const double & InAngle,double & OutSnappedAngle,const EAxisList::Type InAxis) const
```

AST · строки 150–164

```
152 Записывает в OutSnappedAngle значение InAngle
154 Объявляет — const FRotator GridSize = InTargetRequest.RotationGridSize;
157 Объявляет — const double SnapDelta = InAxis == EAxisList::Screen ? GridSize.Pitch : GridSize.GetComponentForAxis(EAxis::FromAxisList(InAxis));
159 Записывает в OutSnappedAngle значение FMath::RadiansToDegrees(InAngle)
160 Записывает в OutSnappedAngle значение ::GizmoMath::SnapToIncrement(OutSnappedAngle, SnapDelta)
161 Записывает в OutSnappedAngle значение FMath::DegreesToRadians(OutSnappedAngle)
163 Возвращает ESceneSnapQueryTargetResult::Snapped
```

<a id="sym-1034040"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapRotationAxisAngle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.cpp, строка 166 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapRotationAxisAngle(const double & InAngle,double & OutSnappedAngle,const EAxisList::Type InAxis) const
```

AST · строки 166–188

```
168 Записывает в OutSnappedAngle значение InAngle
170 Если (!QueriesAPI)
172   Возвращает ESceneSnapQueryTargetResult::Unsupported
175 Если (const FToolContextSnappingConfiguration SnappingConfig = QueriesAPI->GetCurrentSnappingSettings(); SnappingConfig.IsRotationGridSnappingActive())
178   Объявляет — FSceneSnapQueryResult SnapResult;
179   Записывает в SnapResult.TargetType значение ESceneSnapQueryTargetType::Grid
181   Объявляет — FGizmoGridSnapperRequest GridRequest;
182   Записывает в GridRequest.RotationGridSize значение SnappingConfig.RotationGridAngles
184   Возвращает SnapRotationAxisAngle(GridRequest, InAngle, OutSnappedAngle, InAxis)
187 Возвращает ESceneSnapQueryTargetResult::Disabled
```

<a id="sym-1034041"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.cpp, строка 190 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapScale(const FGizmoGridSnapperRequest & InTargetRequest,const FVector & InScale,FVector & OutSnappedScale,const EAxisList::Type InAxisList) const
```

AST · строки 190–210

```
192 Записывает в OutSnappedScale значение InScale
194 Объявляет — const bool bSnapX = InAxisList & EAxisList::X || InAxisList & EAxisList::Screen;
195 Объявляет — const bool bSnapY = InAxisList & EAxisList::Y || InAxisList & EAxisList::Screen;
196 Объявляет — const bool bSnapZ = InAxisList & EAxisList::Z || InAxisList & EAxisList::Screen;
198 Если (!bSnapX && !bSnapY && !bSnapZ)
200   Возвращает ESceneSnapQueryTargetResult::NotSnapped
203 Объявляет — const FVector GridSize = InTargetRequest.ScaleGridSize;
205 Записывает в OutSnappedScale.X значение bSnapX ? ::GizmoMath::SnapToIncrement(InScale.X, GridSize.X) : InScale.X
206 Записывает в OutSnappedScale.Y значение bSnapY ? ::GizmoMath::SnapToIncrement(InScale.Y, GridSize.Y) : InScale.Y
207 Записывает в OutSnappedScale.Z значение bSnapZ ? ::GizmoMath::SnapToIncrement(InScale.Z, GridSize.Z) : InScale.Z
209 Возвращает ESceneSnapQueryTargetResult::Snapped
```

<a id="sym-1034042"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.cpp, строка 212 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapScale(const FVector & InScale,FVector & OutSnappedScale,const EAxisList::Type InAxisList) const
```

AST · строки 212–234

```
214 Записывает в OutSnappedScale значение InScale
216 Если (!QueriesAPI)
218   Возвращает ESceneSnapQueryTargetResult::Unsupported
221 Если (const FToolContextSnappingConfiguration SnappingConfig = QueriesAPI->GetCurrentSnappingSettings(); SnappingConfig.IsScaleGridSnappingActive())
224   Объявляет — FSceneSnapQueryResult SnapResult;
225   Записывает в SnapResult.TargetType значение ESceneSnapQueryTargetType::Grid
227   Объявляет — FGizmoGridSnapperRequest GridRequest;
228   Записывает в GridRequest.ScaleGridSize значение FVector(SnappingConfig.ScaleGridSize)
230   Возвращает SnapScale(GridRequest, InScale, OutSnappedScale, InAxisList)
233 Возвращает ESceneSnapQueryTargetResult::Disabled
```

<a id="sym-1034043"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.cpp, строка 236 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapScaleAxis(const FGizmoGridSnapperRequest & InTargetRequest,const double InAxisValue,double & OutSnappedAxisValue,const EAxisList::Type InAxis) const
```

AST · строки 236–250

```
238 Записывает в OutSnappedAxisValue значение InAxisValue
240 Если (!ensure(InAxis != EAxisList::Screen))
242   Возвращает ESceneSnapQueryTargetResult::Unsupported
245 Объявляет — const FVector GridSize = InTargetRequest.ScaleGridSize;
247 Записывает в OutSnappedAxisValue значение ::GizmoMath::SnapToIncrement(InAxisValue, GridSize.GetComponentForAxis(EAxis::FromAxisList(InAxis)))
249 Возвращает ESceneSnapQueryTargetResult::Snapped
```

<a id="sym-1034044"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.cpp, строка 252 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapScaleAxis(const double InAxisValue,double & OutSnappedAxisValue,const EAxisList::Type InAxis) const
```

AST · строки 252–274

```
254 Записывает в OutSnappedAxisValue значение InAxisValue
256 Если (!QueriesAPI)
258   Возвращает ESceneSnapQueryTargetResult::Unsupported
261 Если (const FToolContextSnappingConfiguration SnappingConfig = QueriesAPI->GetCurrentSnappingSettings(); SnappingConfig.IsScaleGridSnappingActive())
264   Объявляет — FSceneSnapQueryResult SnapResult;
265   Записывает в SnapResult.TargetType значение ESceneSnapQueryTargetType::Grid
267   Объявляет — FGizmoGridSnapperRequest GridRequest;
268   Записывает в GridRequest.ScaleGridSize значение FVector(SnappingConfig.ScaleGridSize)
270   Возвращает SnapScaleAxis(GridRequest, InAxisValue, OutSnappedAxisValue, InAxis)
273 Возвращает ESceneSnapQueryTargetResult::Disabled
```

<a id="sym-1034045"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::IsQueryTypeSupported

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.cpp, строка 276 · function

```
bool UE::Editor::Gizmos::FGizmoGridSnapper::IsQueryTypeSupported(const ESceneSnapQueryType InQueryType) const
```

Результат определяет оператор != для левого операнда InQueryType и правого операнда ESceneSnapQueryType::Transform.

AST · строки 276–279

```
278 Возвращает InQueryType != ESceneSnapQueryType::Transform
```

<a id="sym-1034046"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::FGizmoGridSnapper

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.h, строка 31 · prototype

```
UE::Editor::Gizmos::FGizmoGridSnapper::FGizmoGridSnapper(const UInteractiveToolsContext * InToolsContext)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034032)

<a id="sym-1034047"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::~FGizmoGridSnapper

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.h, строка 32 · prototype

```
UE::Editor::Gizmos::FGizmoGridSnapper::~FGizmoGridSnapper()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1034048"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.h, строка 35 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapPosition(const FVector & InPosition,FVector & OutSnappedPosition,const EAxisList::Type InAxisList=EAxisList::All) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034034)

Комментарий исходника

```
~ Begin FSceneSnapPolicyTargetHandler
```

<a id="sym-1034049"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapPositionAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.h, строка 36 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapPositionAxis(const double InAxisValue,double & OutSnappedAxisValue,const EAxisList::Type InAxis) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034036)

<a id="sym-1034050"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.h, строка 37 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapRotation(const FQuat & InRotation,FQuat & OutSnappedRotation,const EAxisList::Type InAxisList=EAxisList::All) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034038)

<a id="sym-1034051"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapRotationAxisAngle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.h, строка 38 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapRotationAxisAngle(const double & InAngle,double & OutSnappedAngle,const EAxisList::Type InAxis) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034040)

<a id="sym-1034052"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.h, строка 39 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapScale(const FVector & InScale,FVector & OutSnappedScale,const EAxisList::Type InAxisList=EAxisList::All) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034042)

<a id="sym-1034053"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.h, строка 40 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapScaleAxis(const double InAxisValue,double & OutSnappedAxisValue,const EAxisList::Type InAxis) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034044)

<a id="sym-1034054"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::IsQueryTypeSupported

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.h, строка 41 · prototype

```
bool UE::Editor::Gizmos::FGizmoGridSnapper::IsQueryTypeSupported(const ESceneSnapQueryType InQueryType) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034045)

<a id="sym-1034055"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.h, строка 45 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapPosition(const FGizmoGridSnapperRequest & InTargetRequest,const FVector & InPosition,FVector & OutSnappedPosition,const EAxisList::Type InAxisList=EAxisList::All) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034033)

Комментарий исходника

```
~ Begin TSceneSnapQueryTargetHandler
```

<a id="sym-1034056"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapPositionAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.h, строка 46 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapPositionAxis(const FGizmoGridSnapperRequest & InTargetRequest,const double InAxisValue,double & OutSnappedPositionAxis,const EAxisList::Type InAxis) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034035)

<a id="sym-1034057"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.h, строка 47 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapRotation(const FGizmoGridSnapperRequest & InTargetRequest,const FQuat & InRotation,FQuat & OutSnappedRotation,const EAxisList::Type InAxisList=EAxisList::All) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034037)

<a id="sym-1034058"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapRotationAxisAngle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.h, строка 48 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapRotationAxisAngle(const FGizmoGridSnapperRequest & InTargetRequest,const double & InAngle,double & OutSnappedAngle,const EAxisList::Type InAxis) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034039)

<a id="sym-1034059"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.h, строка 49 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapScale(const FGizmoGridSnapperRequest & InTargetRequest,const FVector & InScale,FVector & OutSnappedScale,const EAxisList::Type InAxisList=EAxisList::All) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034041)

<a id="sym-1034060"></a>

## UE::Editor::Gizmos::FGizmoGridSnapper::SnapScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/GridSnapping.h, строка 50 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoGridSnapper::SnapScaleAxis(const FGizmoGridSnapperRequest & InTargetRequest,const double InAxisValue,double & OutSnappedAxisValue,const EAxisList::Type InAxis) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034043)

<a id="sym-1034061"></a>

## UE::Editor::Gizmos::FGizmoPolicySnapper::FGizmoPolicySnapper

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/PolicySnapping.cpp, строка 11 · function

```
UE::Editor::Gizmos::FGizmoPolicySnapper::FGizmoPolicySnapper(const TSharedPtr<ISnappingPolicy> & InSnappingPolicy)
```

AST · строки 11–15

```
12 Инициализирует — : SnappingPolicy(InSnappingPolicy)
14 Записывает в TargetName значение "Policy"
```

<a id="sym-1034062"></a>

## UE::Editor::Gizmos::FGizmoPolicySnapper::SnapPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/PolicySnapping.cpp, строка 17 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoPolicySnapper::SnapPosition(const FVector & InPosition,FVector & OutSnappedPosition,const EAxisList::Type InAxisList) const
```

AST · строки 17–25

```
19 Записывает в OutSnappedPosition значение InPosition
21 Объявляет — const FVector GridSize = FVector(GEditor->GetGridSize());
22 Вызывает SnappingPolicy->SnapPointToGrid(OutSnappedPosition, GridSize)
24 Возвращает ESceneSnapQueryTargetResult::Snapped
```

<a id="sym-1034063"></a>

## UE::Editor::Gizmos::FGizmoPolicySnapper::SnapPositionAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/PolicySnapping.cpp, строка 27 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoPolicySnapper::SnapPositionAxis(const double InAxisDelta,double & OutSnappedAxisDelta,const EAxisList::Type InAxis) const
```

AST · строки 27–45

```
29 Если (InAxis == EAxisList::Screen)
31   Возвращает ESceneSnapQueryTargetResult::Unsupported
34 Объявляет — const EAxis::Type Axis = EAxis::FromAxisList(InAxis);
36 Объявляет — FVector SnappedPosition;
37 Вызывает SnappedPosition.SetComponentForAxis(Axis, InAxisDelta)
39 Объявляет — const FVector GridSize = FVector(GEditor->GetGridSize());
40 Вызывает SnappingPolicy->SnapPointToGrid(SnappedPosition, GridSize)
42 Записывает в OutSnappedAxisDelta значение SnappedPosition.GetComponentForAxis(Axis)
44 Возвращает ESceneSnapQueryTargetResult::Snapped
```

<a id="sym-1034064"></a>

## UE::Editor::Gizmos::FGizmoPolicySnapper::SnapRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/PolicySnapping.cpp, строка 47 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoPolicySnapper::SnapRotation(const FQuat & InRotation,FQuat & OutRotation,const EAxisList::Type InAxisList) const
```

AST · строки 47–55

```
49 Объявляет — FRotator Rotation = InRotation.Rotator();
50 Вызывает SnappingPolicy->SnapRotatorToGrid(Rotation)
52 Записывает в OutRotation значение Rotation.Quaternion()
54 Возвращает ESceneSnapQueryTargetResult::Snapped
```

<a id="sym-1034065"></a>

## UE::Editor::Gizmos::FGizmoPolicySnapper::SnapRotationAxisAngle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/PolicySnapping.cpp, строка 57 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoPolicySnapper::SnapRotationAxisAngle(const double & InAngleDelta,double & OutSnappedAngleDelta,const EAxisList::Type InAxis) const
```

AST · строки 57–69

```
59 Объявляет — const EAxis::Type Axis = EAxis::FromAxisList(InAxis);
61 Объявляет — FRotator Rotation;
62 Вызывает Rotation.SetComponentForAxis(Axis, InAngleDelta)
64 Вызывает SnappingPolicy->SnapRotatorToGrid(Rotation)
66 Записывает в OutSnappedAngleDelta значение Rotation.GetComponentForAxis(Axis)
68 Возвращает ESceneSnapQueryTargetResult::Snapped
```

<a id="sym-1034066"></a>

## UE::Editor::Gizmos::FGizmoPolicySnapper::SnapScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/PolicySnapping.cpp, строка 71 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoPolicySnapper::SnapScale(const FVector & InScale,FVector & OutSnappedScale,const EAxisList::Type InAxisList) const
```

AST · строки 71–79

```
73 Записывает в OutSnappedScale значение InScale
75 Объявляет — const FVector GridSize = FVector(GEditor->GetScaleGridSize());
76 Вызывает SnappingPolicy->SnapScale(OutSnappedScale, GridSize)
78 Возвращает ESceneSnapQueryTargetResult::Snapped
```

<a id="sym-1034067"></a>

## UE::Editor::Gizmos::FGizmoPolicySnapper::SnapScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/PolicySnapping.cpp, строка 81 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoPolicySnapper::SnapScaleAxis(const double InAxisDelta,double & OutSnappedAxisDelta,const EAxisList::Type InAxis) const
```

AST · строки 81–99

```
83 Если (InAxis == EAxisList::Screen)
85   Возвращает ESceneSnapQueryTargetResult::Unsupported
88 Объявляет — const EAxis::Type Axis = EAxis::FromAxisList(InAxis);
90 Объявляет — FVector SnappedScale;
91 Вызывает SnappedScale.SetComponentForAxis(Axis, InAxisDelta)
93 Объявляет — const FVector GridSize = FVector(GEditor->GetScaleGridSize());
94 Вызывает SnappingPolicy->SnapScale(SnappedScale, GridSize)
96 Записывает в OutSnappedAxisDelta значение SnappedScale.GetComponentForAxis(Axis)
98 Возвращает ESceneSnapQueryTargetResult::Snapped
```

<a id="sym-1034068"></a>

## UE::Editor::Gizmos::FGizmoPolicySnapper::IsQueryTypeSupported

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/PolicySnapping.cpp, строка 101 · function

```
bool UE::Editor::Gizmos::FGizmoPolicySnapper::IsQueryTypeSupported(const ESceneSnapQueryType InQueryType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–104

```
103 Возвращает true
```

<a id="sym-1034069"></a>

## UE::Editor::Gizmos::FGizmoPolicySnapper::FGizmoPolicySnapper

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/PolicySnapping.h, строка 25 · prototype

```
UE::Editor::Gizmos::FGizmoPolicySnapper::FGizmoPolicySnapper(const TSharedPtr<ISnappingPolicy> & InSnappingPolicy)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034061)

<a id="sym-1034070"></a>

## UE::Editor::Gizmos::FGizmoPolicySnapper::~FGizmoPolicySnapper

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/PolicySnapping.h, строка 26 · prototype

```
UE::Editor::Gizmos::FGizmoPolicySnapper::~FGizmoPolicySnapper()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1034071"></a>

## UE::Editor::Gizmos::FGizmoPolicySnapper::SnapPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/PolicySnapping.h, строка 29 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoPolicySnapper::SnapPosition(const FVector & InPosition,FVector & OutSnappedPosition,const EAxisList::Type InAxisList) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034062)

Комментарий исходника

```
~ Begin FSceneSnapPolicyTarget
```

<a id="sym-1034072"></a>

## UE::Editor::Gizmos::FGizmoPolicySnapper::SnapPositionAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/PolicySnapping.h, строка 30 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoPolicySnapper::SnapPositionAxis(const double InAxisDelta,double & OutSnappedAxisDelta,const EAxisList::Type InAxis) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034063)

<a id="sym-1034073"></a>

## UE::Editor::Gizmos::FGizmoPolicySnapper::SnapRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/PolicySnapping.h, строка 31 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoPolicySnapper::SnapRotation(const FQuat & InRotation,FQuat & OutRotation,const EAxisList::Type InAxisList) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034064)

<a id="sym-1034074"></a>

## UE::Editor::Gizmos::FGizmoPolicySnapper::SnapRotationAxisAngle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/PolicySnapping.h, строка 32 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoPolicySnapper::SnapRotationAxisAngle(const double & InAngleDelta,double & OutSnappedAngleDelta,const EAxisList::Type InAxis) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034065)

<a id="sym-1034075"></a>

## UE::Editor::Gizmos::FGizmoPolicySnapper::SnapScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/PolicySnapping.h, строка 33 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoPolicySnapper::SnapScale(const FVector & InScale,FVector & OutSnappedScale,const EAxisList::Type InAxisList) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034066)

<a id="sym-1034076"></a>

## UE::Editor::Gizmos::FGizmoPolicySnapper::SnapScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/PolicySnapping.h, строка 34 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoPolicySnapper::SnapScaleAxis(const double InAxisDelta,double & OutSnappedAxisDelta,const EAxisList::Type InAxis) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034067)

<a id="sym-1034077"></a>

## UE::Editor::Gizmos::FGizmoPolicySnapper::IsQueryTypeSupported

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/PolicySnapping.h, строка 35 · prototype

```
bool UE::Editor::Gizmos::FGizmoPolicySnapper::IsQueryTypeSupported(const ESceneSnapQueryType InQueryType) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034068)

<a id="sym-1034078"></a>

## UE::Editor::Gizmos::FGizmoTransformSnapper::FGizmoTransformSnapper

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/TransformSnapping.cpp, строка 18 · function

```
UE::Editor::Gizmos::FGizmoTransformSnapper::FGizmoTransformSnapper(const UInteractiveToolsContext * InToolsContext)
```

AST · строки 18–27

```
20 Записывает в TargetName значение "ObjectTransform"
22 Если (ToolManager = InToolsContext->ToolManager; ToolManager.IsValid())
25   Записывает в QueriesAPI значение ToolManager->GetContextQueriesAPI()
```

<a id="sym-1034079"></a>

## UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/TransformSnapping.cpp, строка 29 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPosition(const FGizmoTransformSnapperRequest & InTargetRequest,const FVector & InPosition,FVector & OutSnappedPosition,const EAxisList::Type InAxisList) const
```

AST · строки 29–168

```
31 Объявляет — FVector WorldDelta = InPosition;
32 Если (InTargetRequest.CoordinateSpace != EToolContextCoordinateSystem::World)
34   Записывает в WorldDelta значение InTargetRequest.CoordinateTransform.GetRotation() * WorldDelta
36 Записывает в OutSnappedPosition значение WorldDelta
38 Если (!QueriesAPI || !ToolManager.IsValid())
40   Возвращает ESceneSnapQueryTargetResult::Unsupported
43 Объявляет — UGizmoViewContext* ViewContext = ToolManager->GetContextObjectStore()->FindContext<UGizmoViewContext>();
44 Если (!ViewContext)
46   Возвращает ESceneSnapQueryTargetResult::Unsupported
49 Объявляет — const bool bSnapX = InAxisList & EAxisList::X || InAxisList & EAxisList::Screen;
50 Объявляет — const bool bSnapY = InAxisList & EAxisList::Y || InAxisList & EAxisList::Screen;
51 Объявляет — const bool bSnapZ = InAxisList & EAxisList::Z || InAxisList & EAxisList::Screen;
53 Если (!bSnapX && !bSnapY && !bSnapZ)
55   Возвращает ESceneSnapQueryTargetResult::NotSnapped
58 Объявляет — FToolBuilderState ToolBuilderState;
59 Вызывает QueriesAPI->GetCurrentSelectionState(ToolBuilderState)
61 Объявляет — TArray<AActor*> SelectedActors = ToolBuilderState.SelectedActors;
63 Объявляет — TArray<const UPrimitiveComponent*> ComponentsToIgnore;
64 Вызывает UE::EditorSnappingUtil::GetActorComponents(SelectedActors, ComponentsToIgnore)
66 Объявляет — FSceneQueryVisibilityFilter HitFilter(&ComponentsToIgnore);
69 Объявляет — constexpr bool bUseDirectionToGizmoForUniformOnly = true;
70 Объявляет — const bool bUseDirectionToGizmo = bUseDirectionToGizmoForUniformOnly ? (InAxisList == EAxisList::All || InAxisList == EAxisList::Screen) : true;
75 Объявляет — const FVector QueryPosition = InTargetRequest.Transform.GetLocation() + WorldDelta;
78 Объявляет — FVector RayDirection = bUseDirectionToGizmo ? QueryPosition - InTargetRequest.WorldRay.Origin : InTargetRequest.WorldRay.Direction;
81 Если (RayDirection.IsNearlyZero())
83   Записывает в RayDirection значение InTargetRequest.WorldRay.Direction
85 Иначе
87   Записывает в RayDirection значение RayDirection.GetSafeNormal()
90 Объявляет — FRay Ray = FRay(InTargetRequest.WorldRay.Origin, RayDirection, true);
92 Объявляет — FSceneHitQueryRequest HitRequest(Ray, ESceneHitQueryTargetType::PrimitiveTransform, {}, false, HitFilter);
94 Объявляет — TArray<FSceneHitQueryResult> HitResults;
95 Если (USceneSnappingManager* SnappingManager = ToolManager->GetContextObjectStore()->FindContext<USceneSnappingManager>())
97   Если (SnappingManager->ExecuteSceneHitQuery(HitRequest, HitResults); !HitResults.IsEmpty())
101     Объявляет — const FVector2D ScreenPosition = ViewContext->WorldToPixel(bUseDirectionToGizmo ? QueryPosition : Ray.PointAt(UE_LARGE_HALF_WORLD_MAX1));
102     Вызывает Algo::StableSort(HitResults, [ScreenPosition, ViewContext](const FSceneHitQueryResult& InHitResultA, const FSceneHitQueryResult& InHitResultB) { const AActor* ActorA = InHitResultA.TargetActor; const AActor* ActorB = InHitResultB.TargetActor; if (ActorA == ActorB) { return false; } if (ActorA == nullptr) { return false; } if (ActorB == nullptr) { return true; } const FVector ActorLocationA = ActorA->GetActorLocation(); const FVector ActorLocationB = ActorB->GetActorLocation(); const FVector2D ActorScreenLocationA = ViewContext->WorldToPixel(ActorLocationA); const FVector2D ActorScreenLocationB = ViewContext->WorldToPixel(ActorLocationB); return FVector2D::Distance(ScreenPosition, ActorScreenLocationA) < FVector2D::Distance(ScreenPosition, ActorScreenLocationB); })
131     Объявляет — const FSceneHitQueryResult* FirstHitResult = &HitResults[0];
132     Если (FirstHitResult->TargetActor)
134       Объявляет — const FVector2D::FReal DistanceToSnappedTransform = FVector2D::Distance(ScreenPosition, ViewContext->WorldToPixel(FirstHitResult->TargetActor->GetActorLocation()));
135       Если (DistanceToSnappedTransform <= InTargetRequest.SnapDistance)
137         Объявляет — FTransform TargetTransform = FirstHitResult->TargetActor->GetActorTransform();
138         Объявляет — FVector TargetLocation = TargetTransform.GetLocation();
140         Объявляет — FVector Delta = TargetLocation - InTargetRequest.Transform.GetLocation();
142         Если (InTargetRequest.CoordinateSpace != EToolContextCoordinateSystem::World)
144           Записывает в Delta значение InTargetRequest.CoordinateTransform.InverseTransformVectorNoScale(Delta)
147         Если (InAxisList != EAxisList::All && InAxisList != EAxisList::Screen)
149           Объявляет — const FVector AxisDeltaMultiplier = GizmoMath::GetAxisMultiplier(InAxisList);
150           Обновляет Delta операцией *= с AxisDeltaMultiplier
153         Если (InTargetRequest.CoordinateSpace != EToolContextCoordinateSystem::World)
155           Записывает в Delta значение InTargetRequest.CoordinateTransform.TransformVectorNoScale(Delta)
159         Записывает в OutSnappedPosition значение Delta
161         Возвращает ESceneSnapQueryTargetResult::Snapped
167 Возвращает ESceneSnapQueryTargetResult::NotSnapped
```

<a id="sym-1034080"></a>

## UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPosition::__anon6ddb08910102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/TransformSnapping.cpp, строка 103 · function

```
UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPosition::__anon6ddb08910102(const FSceneHitQueryResult& InHitResultA, const FSceneHitQueryResult& InHitResultB)
```

Лямбда AST · строки 103–129

```
102 Захват лямбды — [ScreenPosition, ViewContext]
104 Объявляет — const AActor* ActorA = InHitResultA.TargetActor;
105 Объявляет — const AActor* ActorB = InHitResultB.TargetActor;
107 Если (ActorA == ActorB)
109   Возвращает false
112 Если (ActorA == nullptr)
114   Возвращает false
117 Если (ActorB == nullptr)
119   Возвращает true
122 Объявляет — const FVector ActorLocationA = ActorA->GetActorLocation();
123 Объявляет — const FVector ActorLocationB = ActorB->GetActorLocation();
125 Объявляет — const FVector2D ActorScreenLocationA = ViewContext->WorldToPixel(ActorLocationA);
126 Объявляет — const FVector2D ActorScreenLocationB = ViewContext->WorldToPixel(ActorLocationB);
128 Возвращает FVector2D::Distance(ScreenPosition, ActorScreenLocationA) < FVector2D::Distance(ScreenPosition, ActorScreenLocationB)
```

<a id="sym-1034081"></a>

## UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/TransformSnapping.cpp, строка 170 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPosition(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

AST · строки 170–205

```
174 Если (!QueriesAPI)
176   Возвращает ESceneSnapQueryTargetResult::Unsupported
179 Если (const FToolContextSnappingConfiguration SnappingConfig = QueriesAPI->GetCurrentSnappingSettings(); SnappingConfig.IsObjectTransformSnappingActive())
182   Объявляет — FGizmoTransformSnapperRequest SnapRequest;
183   Записывает в SnapRequest.WorldRay значение InRequest.WorldRay
184   Записывает в SnapRequest.SnapDistance значение SnappingConfig.ObjectTransform.SnapDistance
185   Записывает в SnapRequest.Transform значение InRequest.Transform
186   Записывает в SnapRequest.CoordinateSpace значение InRequest.RequestCoordinateSpace
187   Записывает в SnapRequest.CoordinateTransform значение InRequest.CoordinateTransform
189   Объявляет — FSceneSnapQueryResult SnapResult;
190   Записывает в SnapResult.TargetType значение GetTargetTypes()
192   Объявляет — FVector SnappedPosition;
193   Объявляет — ESceneSnapQueryTargetResult TargetResult = SnapPosition(SnapRequest, InRequest.Position, SnappedPosition, InRequest.AxisList);
194   Если (TargetResult == ESceneSnapQueryTargetResult::Snapped)
196     Записывает в SnapResult.CoordinateSpace значение EToolContextCoordinateSystem::World
197     Записывает в SnapResult.Position значение SnappedPosition
198     Вызывает OutResults.Emplace(SnapResult)
201   Возвращает TargetResult
204 Возвращает ESceneSnapQueryTargetResult::Disabled
```

<a id="sym-1034082"></a>

## UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/TransformSnapping.cpp, строка 207 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPosition(const FVector & InPosition,FVector & OutSnappedPosition,const EAxisList::Type InAxisList) const
```

AST · строки 207–229

```
209 Записывает в OutSnappedPosition значение InPosition
211 Если (!QueriesAPI)
213   Возвращает ESceneSnapQueryTargetResult::Unsupported
216 Если (const FToolContextSnappingConfiguration SnappingConfig = QueriesAPI->GetCurrentSnappingSettings(); SnappingConfig.IsObjectTransformSnappingActive())
219   Объявляет — FSceneSnapQueryResult SnapResult;
220   Записывает в SnapResult.TargetType значение ESceneSnapQueryTargetType::ObjectTransform
222   Объявляет — FGizmoTransformSnapperRequest SnapRequest;
223   Записывает в SnapRequest.SnapDistance значение SnappingConfig.ObjectTransform.SnapDistance
225   Возвращает SnapPosition(SnapRequest, InPosition, OutSnappedPosition, InAxisList)
228 Возвращает ESceneSnapQueryTargetResult::Disabled
```

<a id="sym-1034083"></a>

## UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPositionAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/TransformSnapping.cpp, строка 231 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPositionAxis(const FGizmoTransformSnapperRequest & InTargetRequest,const double InAxisValue,double & OutSnappedAxisValue,const EAxisList::Type InAxis) const
```

AST · строки 231–254

```
233 Записывает в OutSnappedAxisValue значение InAxisValue
235 Если (InAxis == EAxisList::Screen)
237   Возвращает ESceneSnapQueryTargetResult::Unsupported
240 Объявляет — const EAxis::Type Axis = EAxis::FromAxisList(InAxis);
242 Объявляет — FVector Position = FVector::ZeroVector;
243 Вызывает Position.SetComponentForAxis(Axis, InAxisValue)
245 Объявляет — FVector SnappedPosition;
246 Объявляет — const ESceneSnapQueryTargetResult TargetResult = SnapPosition(InTargetRequest, Position, SnappedPosition, InAxis);
248 Если (TargetResult == ESceneSnapQueryTargetResult::Snapped)
250   Записывает в OutSnappedAxisValue значение SnappedPosition.GetComponentForAxis(Axis)
253 Возвращает TargetResult
```

<a id="sym-1034084"></a>

## UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPositionAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/TransformSnapping.cpp, строка 256 · function

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPositionAxis(const double InAxisValue,double & OutSnappedAxisValue,const EAxisList::Type InAxis) const
```

AST · строки 256–282

```
258 Записывает в OutSnappedAxisValue значение InAxisValue
260 Если (!QueriesAPI)
262   Возвращает ESceneSnapQueryTargetResult::Unsupported
265 Если (const FToolContextSnappingConfiguration SnappingConfig = QueriesAPI->GetCurrentSnappingSettings(); SnappingConfig.IsObjectTransformSnappingActive())
268   Объявляет — FSceneSnapQueryResult SnapResult;
269   Записывает в SnapResult.TargetType значение ESceneSnapQueryTargetType::ObjectTransform
271   Объявляет — FViewCameraState ViewState;
272   Вызывает QueriesAPI->GetCurrentViewState(ViewState)
274   Объявляет — FGizmoTransformSnapperRequest SnapRequest;
275   Записывает в SnapRequest.WorldRay значение FRay(ViewState.Position, ViewState.Forward(), true)
276   Записывает в SnapRequest.SnapDistance значение SnappingConfig.ObjectTransform.SnapDistance
278   Возвращает SnapPositionAxis(SnapRequest, InAxisValue, OutSnappedAxisValue, InAxis)
281 Возвращает ESceneSnapQueryTargetResult::Disabled
```

<a id="sym-1034085"></a>

## UE::Editor::Gizmos::FGizmoTransformSnapper::IsQueryTypeSupported

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/TransformSnapping.cpp, строка 284 · function

```
bool UE::Editor::Gizmos::FGizmoTransformSnapper::IsQueryTypeSupported(const ESceneSnapQueryType InQueryType) const
```

Результат определяет оператор == для левого операнда InQueryType и правого операнда ESceneSnapQueryType::Position.

AST · строки 284–287

```
286 Возвращает InQueryType == ESceneSnapQueryType::Position
```

<a id="sym-1034086"></a>

## UE::Editor::Gizmos::FGizmoTransformSnapper::FGizmoTransformSnapper

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/TransformSnapping.h, строка 34 · prototype

```
UE::Editor::Gizmos::FGizmoTransformSnapper::FGizmoTransformSnapper(const UInteractiveToolsContext * InToolsContext)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034078)

<a id="sym-1034087"></a>

## UE::Editor::Gizmos::FGizmoTransformSnapper::~FGizmoTransformSnapper

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/TransformSnapping.h, строка 35 · prototype

```
UE::Editor::Gizmos::FGizmoTransformSnapper::~FGizmoTransformSnapper()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1034088"></a>

## UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/TransformSnapping.h, строка 38 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPosition(const FSceneSnapQueryRequest & InRequest,TArray<FSceneSnapQueryResult> & OutResults) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034081)

Комментарий исходника

```
~ Begin FSceneSnapPolicyTargetHandler
```

<a id="sym-1034089"></a>

## UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/TransformSnapping.h, строка 39 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPosition(const FVector & InPosition,FVector & OutSnappedPosition,const EAxisList::Type InAxisList=EAxisList::All) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034082)

<a id="sym-1034090"></a>

## UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPositionAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/TransformSnapping.h, строка 40 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPositionAxis(const double InAxisValue,double & OutSnappedAxisValue,const EAxisList::Type InAxis) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034084)

<a id="sym-1034091"></a>

## UE::Editor::Gizmos::FGizmoTransformSnapper::IsQueryTypeSupported

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/TransformSnapping.h, строка 41 · prototype

```
bool UE::Editor::Gizmos::FGizmoTransformSnapper::IsQueryTypeSupported(const ESceneSnapQueryType InQueryType) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034085)

<a id="sym-1034092"></a>

## UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/TransformSnapping.h, строка 45 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPosition(const FGizmoTransformSnapperRequest & InTargetRequest,const FVector & InPosition,FVector & OutSnappedPosition,const EAxisList::Type InAxisList=EAxisList::All) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034079)

Комментарий исходника

```
~ Begin TSceneSnapQueryTargetHandler
```

<a id="sym-1034093"></a>

## UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPositionAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/TransformSnapping.h, строка 46 · prototype

```
ESceneSnapQueryTargetResult UE::Editor::Gizmos::FGizmoTransformSnapper::SnapPositionAxis(const FGizmoTransformSnapperRequest & InTargetRequest,const double InAxisValue,double & OutSnappedPositionAxis,const EAxisList::Type InAxis) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034083)

<a id="sym-1034094"></a>

## UE::Editor::Gizmos::FGizmoTransformSnapper::GetTargetTypes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Snapping/TransformSnapping.h, строка 49 · function

```
ESceneSnapQueryTargetType UE::Editor::Gizmos::FGizmoTransformSnapper::GetTargetTypes() const
```

AST · строки 49–49

```
49 Возвращает ESceneSnapQueryTargetType::ObjectTransform
```

<a id="sym-1034095"></a>

## UToolStackContext::~UToolStackContext

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ToolContexts/ToolStackContext.cpp, строка 22 · function

```
UToolStackContext::~UToolStackContext()
```

AST · строки 22–36

```
24 Если (UEdMode* EdmodePtr = EdMode.Get())
26   Если (TSharedPtr<FModeToolkit> Toolkit = EdmodePtr->GetToolkit().Pin())
28     Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
29     Перебор — for (auto& RegisteredTool : RegisteredEditorTools)
31       Вызывает CommandList->UnmapAction(RegisteredTool.Key)
32       Вызывает EdmodePtr->GetInteractiveToolsContext(ToolContextScope)->ToolManager->UnregisterToolType(RegisteredTool.Value)
```

<a id="sym-1034096"></a>

## UToolStackContext::RegisterToolStack

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ToolContexts/ToolStackContext.cpp, строка 38 · function

```
void UToolStackContext::RegisterToolStack(TSharedPtr<FUICommandInfo> UICommand,const FString & ToolStackIdentifier,EToolsContextScope ToolScope)
```

AST · строки 38–73

```
40 Вызывает ensureMsgf(UICommand && !UICommand->GetDefaultChord(EMultipleKeyBindingIndex::Primary).IsValidChord(), TEXT("Tool stack command for %s should be invalid, a stack cannot have a meaningful input chord binding"), *ToolStackIdentifier)
44 Если (UEdMode* EdmodePtr = EdMode.Get())
46   Если (!EdmodePtr->GetToolkit().IsValid())
48     Завершает вызов без значения
51   Если (ToolScope == EToolsContextScope::Default)
53     Записывает в ToolScope значение EdmodePtr->GetDefaultToolScope()
56   Объявляет — UEditorInteractiveToolsContext* UseToolsContext = EdmodePtr->GetInteractiveToolsContext(ToolScope);
57   Если (ensure(UseToolsContext != nullptr) == false)
59     Завершает вызов без значения
62   Если (ensure(!ToolStacks.Contains(ToolStackIdentifier)))
64     Вызывает ToolStacks.Add(ToolStackIdentifier, {})
67   Вызывает FInteractiveToolStack::RegisterToolStack(EdmodePtr, UseToolsContext, UICommand, ToolStackIdentifier)
68   Если (ToolScope == EToolsContextScope::Editor)
70     Вызывает RegisteredEditorToolStacks.Emplace(UICommand, ToolStackIdentifier)
```

<a id="sym-1034097"></a>

## UToolStackContext::AddToolToStack

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ToolContexts/ToolStackContext.cpp, строка 75 · function

```
void UToolStackContext::AddToolToStack(TSharedPtr<FUICommandInfo> UICommand,const FString & ToolStackIdentifier,const FString & ToolIdentifier,UInteractiveToolBuilder * Builder,EToolsContextScope ToolScope)
```

AST · строки 75–104

```
80 Если (UEdMode* EdmodePtr = EdMode.Get())
82   Если (!EdmodePtr->GetToolkit().IsValid())
84     Завершает вызов без значения
87   Если (ToolScope == EToolsContextScope::Default)
89     Записывает в ToolScope значение EdmodePtr->GetDefaultToolScope()
92   Объявляет — UEditorInteractiveToolsContext* UseToolsContext = EdmodePtr->GetInteractiveToolsContext(ToolScope);
93   Если (ensure(UseToolsContext != nullptr) == false)
95     Завершает вызов без значения
98   Вызывает FInteractiveToolStack::AddToolToStack(EdmodePtr, UseToolsContext, UICommand, ToolStackIdentifier, ToolIdentifier, Builder)
99   Если (ToolScope == EToolsContextScope::Editor)
101     Вызывает RegisteredEditorTools.Emplace(UICommand, ToolStackIdentifier)
```

<a id="sym-1034098"></a>

## UToolStackContext::UnregisterToolStack

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ToolContexts/ToolStackContext.cpp, строка 106 · function

```
void UToolStackContext::UnregisterToolStack(const FString & Identifier)
```

Передаёт управление ToolStacks.Remove с аргументами Identifier. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает ToolStacks.Remove(Identifier)
```

<a id="sym-1034099"></a>

## UToolStackContext::AccessToolStack

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ToolContexts/ToolStackContext.cpp, строка 111 · function

```
FInteractiveToolStack * UToolStackContext::AccessToolStack(const FString & Identifier)
```

Возвращает результат ToolStacks.Find с аргументами Identifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает ToolStacks.Find(Identifier)
```

<a id="sym-1034100"></a>

## UWidgetToolsContext::OnKeyChar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ToolContexts/WidgetToolsContext.cpp, строка 26 · function

```
bool UWidgetToolsContext::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

AST · строки 26–40

```
28 Перебор — for (const TObjectPtr<UEdModeInteractiveToolsContext>& EdModeContext : EdModeToolsContexts)
30   Если (EdModeContext && EdModeContext->ToolManager)
32     Если (IWidgetBaseBehavior* WidgetTool = Cast<IWidgetBaseBehavior>(EdModeContext->ToolManager->GetActiveTool(EToolSide::Mouse)))
34       Возвращает WidgetTool->OnKeyChar(MyGeometry, InCharacterEvent)
39 Возвращает false
```

<a id="sym-1034101"></a>

## UWidgetToolsContext::OnKeyDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ToolContexts/WidgetToolsContext.cpp, строка 42 · function

```
bool UWidgetToolsContext::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 42–56

```
44 Перебор — for (const TObjectPtr<UEdModeInteractiveToolsContext>& EdModeContext : EdModeToolsContexts)
46   Если (EdModeContext && EdModeContext->ToolManager)
48     Если (IWidgetBaseBehavior* WidgetTool = Cast<IWidgetBaseBehavior>(EdModeContext->ToolManager->GetActiveTool(EToolSide::Mouse)))
50       Возвращает WidgetTool->OnKeyDown(MyGeometry, InKeyEvent)
55 Возвращает false
```

<a id="sym-1034102"></a>

## UWidgetToolsContext::OnKeyUp

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ToolContexts/WidgetToolsContext.cpp, строка 58 · function

```
bool UWidgetToolsContext::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 58–72

```
60 Перебор — for (const TObjectPtr<UEdModeInteractiveToolsContext>& EdModeContext : EdModeToolsContexts)
62   Если (EdModeContext && EdModeContext->ToolManager)
64     Если (IWidgetBaseBehavior* WidgetTool = Cast<IWidgetBaseBehavior>(EdModeContext->ToolManager->GetActiveTool(EToolSide::Mouse)))
66       Возвращает WidgetTool->OnKeyUp(MyGeometry, InKeyEvent)
71 Возвращает false
```

<a id="sym-1034103"></a>

## UWidgetToolsContext::OnMouseButtonDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ToolContexts/WidgetToolsContext.cpp, строка 74 · function

```
bool UWidgetToolsContext::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 74–88

```
76 Перебор — for (const TObjectPtr<UEdModeInteractiveToolsContext>& EdModeContext : EdModeToolsContexts)
78   Если (EdModeContext && EdModeContext->ToolManager)
80     Если (IWidgetBaseBehavior* WidgetTool = Cast<IWidgetBaseBehavior>(EdModeContext->ToolManager->GetActiveTool(EToolSide::Mouse)))
82       Возвращает WidgetTool->OnMouseButtonDown(MyGeometry, MouseEvent)
87 Возвращает false
```

<a id="sym-1034104"></a>

## UWidgetToolsContext::OnMouseButtonUp

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ToolContexts/WidgetToolsContext.cpp, строка 90 · function

```
bool UWidgetToolsContext::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 90–104

```
92 Перебор — for (const TObjectPtr<UEdModeInteractiveToolsContext>& EdModeContext : EdModeToolsContexts)
94   Если (EdModeContext && EdModeContext->ToolManager)
96     Если (IWidgetBaseBehavior* WidgetTool = Cast<IWidgetBaseBehavior>(EdModeContext->ToolManager->GetActiveTool(EToolSide::Mouse)))
98       Возвращает WidgetTool->OnMouseButtonUp(MyGeometry, MouseEvent)
103 Возвращает false
```

<a id="sym-1034105"></a>

## UWidgetToolsContext::OnMouseMove

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ToolContexts/WidgetToolsContext.cpp, строка 106 · function

```
bool UWidgetToolsContext::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 106–120

```
108 Перебор — for (const TObjectPtr<UEdModeInteractiveToolsContext>& EdModeContext : EdModeToolsContexts)
110   Если (EdModeContext && EdModeContext->ToolManager)
112     Если (IWidgetBaseBehavior* WidgetTool = Cast<IWidgetBaseBehavior>(EdModeContext->ToolManager->GetActiveTool(EToolSide::Mouse)))
114       Возвращает WidgetTool->OnMouseMove(MyGeometry, MouseEvent)
119 Возвращает false
```

<a id="sym-1034106"></a>

## UWidgetToolsContext::OnMouseWheel

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ToolContexts/WidgetToolsContext.cpp, строка 122 · function

```
bool UWidgetToolsContext::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 122–136

```
124 Перебор — for (const TObjectPtr<UEdModeInteractiveToolsContext>& EdModeContext : EdModeToolsContexts)
126   Если (EdModeContext && EdModeContext->ToolManager)
128     Если (IWidgetBaseBehavior* WidgetTool = Cast<IWidgetBaseBehavior>(EdModeContext->ToolManager->GetActiveTool(EToolSide::Mouse)))
130       Возвращает WidgetTool->OnMouseWheel(MyGeometry, MouseEvent)
135 Возвращает false
```

<a id="sym-1034107"></a>

## UWidgetToolsContext::OnMouseButtonDoubleClick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ToolContexts/WidgetToolsContext.cpp, строка 138 · function

```
bool UWidgetToolsContext::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 138–152

```
140 Перебор — for (const TObjectPtr<UEdModeInteractiveToolsContext>& EdModeContext : EdModeToolsContexts)
142   Если (EdModeContext && EdModeContext->ToolManager)
144     Если (IWidgetBaseBehavior* WidgetTool = Cast<IWidgetBaseBehavior>(EdModeContext->ToolManager->GetActiveTool(EToolSide::Mouse)))
146       Возвращает WidgetTool->OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
151 Возвращает false
```

<a id="sym-1034108"></a>

## UWidgetToolsContext::OnDragDetected

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ToolContexts/WidgetToolsContext.cpp, строка 154 · function

```
bool UWidgetToolsContext::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 154–168

```
156 Перебор — for (const TObjectPtr<UEdModeInteractiveToolsContext>& EdModeContext : EdModeToolsContexts)
158   Если (EdModeContext && EdModeContext->ToolManager)
160     Если (IWidgetBaseBehavior* WidgetTool = Cast<IWidgetBaseBehavior>(EdModeContext->ToolManager->GetActiveTool(EToolSide::Mouse)))
162       Возвращает WidgetTool->OnDragDetected(MyGeometry, MouseEvent)
167 Возвращает false
```

<a id="sym-1034109"></a>

## UWidgetToolsContext::OnMouseCaptureLost

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ToolContexts/WidgetToolsContext.cpp, строка 170 · function

```
void UWidgetToolsContext::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 170–182

```
172 Перебор — for (const TObjectPtr<UEdModeInteractiveToolsContext>& EdModeContext : EdModeToolsContexts)
174   Если (EdModeContext && EdModeContext->ToolManager)
176     Если (IWidgetBaseBehavior* WidgetTool = Cast<IWidgetBaseBehavior>(EdModeContext->ToolManager->GetActiveTool(EToolSide::Mouse)))
178       Вызывает WidgetTool->OnMouseCaptureLost(CaptureLostEvent)
```

<a id="sym-1034110"></a>

## UWidgetToolsContext::OnPaint

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ToolContexts/WidgetToolsContext.cpp, строка 184 · function

```
int32 UWidgetToolsContext::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 184–198

```
186 Перебор — for (const TObjectPtr<UEdModeInteractiveToolsContext>& EdModeContext : EdModeToolsContexts)
188   Если (EdModeContext && EdModeContext->ToolManager)
190     Если (IWidgetBaseBehavior* WidgetTool = Cast<IWidgetBaseBehavior>(EdModeContext->ToolManager->GetActiveTool(EToolSide::Mouse)))
192       Возвращает WidgetTool->OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
197 Возвращает LayerId
```

<a id="sym-1034111"></a>

## UTransformGizmoEditorSettings::UTransformGizmoEditorSettings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/TransformGizmoEditorSettings.cpp, строка 11 · function

```
UTransformGizmoEditorSettings::UTransformGizmoEditorSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–20

```
12 Инициализирует — : Super(ObjectInitializer)
14 Если (ULevelEditorViewportSettings* const ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>())
16   Вызывает SyncFromLevelEditorSettings()
18   Вызывает ViewportSettings->OnSettingChanged().AddUObject(this, &UTransformGizmoEditorSettings::OnLegacySettingChanged)
```

<a id="sym-1034112"></a>

## UTransformGizmoEditorSettings::PostInitProperties

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/TransformGizmoEditorSettings.cpp, строка 22 · function

```
void UTransformGizmoEditorSettings::PostInitProperties()
```

AST · строки 22–51

```
24 Вызывает Super::PostInitProperties()
28 Объявляет — constexpr const TCHAR* CVarName = TEXT("Gizmos.FreezeView");
29 Если (IConsoleVariable* FoundCVar = IConsoleManager::Get().FindConsoleVariable(CVarName, false))
31   Вызывает FoundCVar->Set(GizmosParameters.Debug.bFreezeCamera)
37 Объявляет — constexpr const TCHAR* CVarName = TEXT("Gizmos.DebugDraw");
38 Если (IConsoleVariable* FoundCVar = IConsoleManager::Get().FindConsoleVariable(CVarName, false))
40   Вызывает FoundCVar->Set(GizmosParameters.Debug.bDrawDebug)
41   Вызывает FoundCVar->OnChangedDelegate().AddWeakLambda(this, [WeakThis = MakeWeakObjectPtr(this)](IConsoleVariable* InCVar) { if (WeakThis.IsValid()) { WeakThis->GizmosParameters.Debug.bDrawDebug = InCVar->GetBool(); WeakThis->SaveConfig(); } })
```

<a id="sym-1034113"></a>

## UTransformGizmoEditorSettings::PostInitProperties::__anond12260000102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/TransformGizmoEditorSettings.cpp, строка 42 · function

```
UTransformGizmoEditorSettings::PostInitProperties::__anond12260000102(IConsoleVariable* InCVar)
```

Лямбда AST · строки 42–48

```
41 Захват лямбды — [WeakThis = MakeWeakObjectPtr(this)]
43 Если (WeakThis.IsValid())
45   Записывает в WeakThis->GizmosParameters.Debug.bDrawDebug значение InCVar->GetBool()
46   Вызывает WeakThis->SaveConfig()
```

<a id="sym-1034114"></a>

## UTransformGizmoEditorSettings::PostEditChangeChainProperty

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/TransformGizmoEditorSettings.cpp, строка 54 · function

```
void UTransformGizmoEditorSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

AST · строки 54–87

```
56 Вызывает Super::PostEditChangeChainProperty(InPropertyChangedEvent)
58 Если (InPropertyChangedEvent.PropertyChain.GetHead())
60   Если (const FProperty* const Property = InPropertyChangedEvent.PropertyChain.GetHead()->GetValue())
62     Объявляет — const FName ChangedPropertyName = Property->GetFName();
63     Объявляет — static const FName GizmosParametersName = GET_MEMBER_NAME_CHECKED(UTransformGizmoEditorSettings, GizmosParameters);
65     Если (GizmosParametersName == ChangedPropertyName)
68       Если (const FEditPropertyChain& Chain = InPropertyChangedEvent.PropertyChain; Chain.Num() >= 2)
71         Объявляет — static const FName FreezeCameraName = GET_MEMBER_NAME_CHECKED(FGizmoDebugSettings, bFreezeCamera);
72         Если (const FProperty* LeafProperty = Chain.GetTail()->GetValue(); LeafProperty && LeafProperty->GetFName() == FreezeCameraName)
75           Объявляет — constexpr const TCHAR* CVarName = TEXT("Gizmos.FreezeView");
76           Если (IConsoleVariable* FoundCVar = IConsoleManager::Get().FindConsoleVariable(CVarName, false))
78             Вызывает FoundCVar->Set(GizmosParameters.Debug.bFreezeCamera)
83       Вызывает BroadcastGizmosParametersChange()
```

<a id="sym-1034115"></a>

## UTransformGizmoEditorSettings::PostEditChangeProperty

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/TransformGizmoEditorSettings.cpp, строка 89 · function

```
void UTransformGizmoEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 89–161

```
91 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
93 Объявляет — static const FName UseExperimentalGizmoName = GET_MEMBER_NAME_CHECKED(UTransformGizmoEditorSettings, bUseExperimentalGizmo);
94 Объявляет — static const FName UseEditorTRSGizmoName = GET_MEMBER_NAME_CHECKED(UTransformGizmoEditorSettings, bUseEditorTRSGizmo);
95 Объявляет — static const FName EnableArcballRotateName = GET_MEMBER_NAME_CHECKED(UTransformGizmoEditorSettings, bEnableArcballRotate);
96 Объявляет — static const FName EnableScreenRotateName = GET_MEMBER_NAME_CHECKED(UTransformGizmoEditorSettings, bEnableScreenRotate);
97 Объявляет — static const FName EnableAxisDrawingName = GET_MEMBER_NAME_CHECKED(UTransformGizmoEditorSettings, bEnableAxisDrawing);
98 Объявляет — static const FName EnableCombinedTranslateRotateName = GET_MEMBER_NAME_CHECKED(UTransformGizmoEditorSettings, bEnableCombinedTranslateRotate);
100 Если (!InPropertyChangedEvent.Property)
102   Вызывает BroadcastGizmosParametersChange()
103   Завершает вызов без значения
106 Объявляет — const FName ChangedPropertyName = InPropertyChangedEvent.Property->GetFName();
108 Если (ChangedPropertyName == UseExperimentalGizmoName)
110   Вызывает BroadcastNewTRSGizmoChange()
112 Иначе
112   Если (ChangedPropertyName == UseEditorTRSGizmoName)
116     Объявляет — const bool bWasUsingExperimental = bUseExperimentalGizmo;
117     Вызывает SetUseExperimentalGizmo(false)
118     Вызывает SetUseExperimentalGizmo(bWasUsingExperimental)
120   Иначе
120     Если (ChangedPropertyName == EnableArcballRotateName)
122       Если (ULevelEditorViewportSettings* const ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>())
124         Записывает в ViewportSettings->bAllowArcballRotate значение bEnableArcballRotate
127     Иначе
127       Если (ChangedPropertyName == EnableScreenRotateName)
129         Если (ULevelEditorViewportSettings* const ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>())
131           Записывает в ViewportSettings->bAllowScreenRotate значение bEnableScreenRotate
134       Иначе
134         Если (ChangedPropertyName == EnableAxisDrawingName)
136           Если (ULevelEditorViewportSettings* const ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>())
138             Записывает в ViewportSettings->bAllowEditWidgetAxisDisplay значение bEnableAxisDrawing
141         Иначе
141           Если (ChangedPropertyName == EnableCombinedTranslateRotateName)
143             Если (ULevelEditorViewportSettings* const ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>())
145               Записывает в ViewportSettings->bAllowTranslateRotateZWidget значение bEnableCombinedTranslateRotate
148               Если (bEnableCombinedTranslateRotate)
151                 Вызывает UEditorInteractiveGizmoManager::SetTransformGizmoVersion(0)
152                 Вызывает GLevelEditorModeTools().SetWidgetMode(UE::Widget::WM_TranslateRotateZ)
154               Иначе
154                 Если (GLevelEditorModeTools().GetWidgetMode() == UE::Widget::WM_TranslateRotateZ)
156                   Вызывает GLevelEditorModeTools().SetWidgetMode(UE::Widget::WM_Translate)
158               Вызывает ViewportSettings->SaveConfig()
```

<a id="sym-1034116"></a>

## UTransformGizmoEditorSettings::PostReloadConfig

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/TransformGizmoEditorSettings.cpp, строка 164 · function

```
void UTransformGizmoEditorSettings::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

AST · строки 164–177

```
166 Вызывает Super::PostReloadConfig(PropertyThatWasLoaded)
168 Вызывает SyncFromLevelEditorSettings()
170 Вызывает BroadcastNewTRSGizmoChange()
171 Вызывает BroadcastGizmosParametersChange()
173 Если (GEditor)
175   Вызывает GEditor->RedrawAllViewports()
```

<a id="sym-1034117"></a>

## UTransformGizmoEditorSettings::SetUseExperimentalGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/TransformGizmoEditorSettings.cpp, строка 180 · function

```
void UTransformGizmoEditorSettings::SetUseExperimentalGizmo(bool bInUseExperimentalGizmo)
```

AST · строки 180–194

```
182 Если (bUseExperimentalGizmo != bInUseExperimentalGizmo)
184   Записывает в bUseExperimentalGizmo значение bInUseExperimentalGizmo
185   Вызывает SaveConfig()
187   Вызывает BroadcastNewTRSGizmoChange()
189   Если (GEditor)
191     Вызывает GEditor->RedrawAllViewports()
```

<a id="sym-1034118"></a>

## UTransformGizmoEditorSettings::SetUseNewTRSGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/TransformGizmoEditorSettings.cpp, строка 196 · function

```
void UTransformGizmoEditorSettings::SetUseNewTRSGizmo(bool bInUseNewTRSGizmo)
```

AST · строки 196–210

```
198 Если (bInUseNewTRSGizmo != bUseEditorTRSGizmo)
200   Записывает в bUseEditorTRSGizmo значение bInUseNewTRSGizmo
201   Вызывает SaveConfig()
203   Вызывает BroadcastNewTRSGizmoChange()
205   Если (GEditor)
207     Вызывает GEditor->RedrawAllViewports()
```

<a id="sym-1034119"></a>

## UTransformGizmoEditorSettings::UsesLegacyGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/TransformGizmoEditorSettings.cpp, строка 212 · function

```
bool UTransformGizmoEditorSettings::UsesLegacyGizmo() const
```

AST · строки 212–215

```
214 Возвращает !(UsesExperimentalGizmo() || UsesNewTRSGizmo())
```

<a id="sym-1034120"></a>

## UTransformGizmoEditorSettings::UsesExperimentalGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/TransformGizmoEditorSettings.cpp, строка 217 · function

```
bool UTransformGizmoEditorSettings::UsesExperimentalGizmo() const
```

AST · строки 217–220

```
219 Возвращает bUseExperimentalGizmo
```

<a id="sym-1034121"></a>

## UTransformGizmoEditorSettings::UsesNewTRSGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/TransformGizmoEditorSettings.cpp, строка 222 · function

```
bool UTransformGizmoEditorSettings::UsesNewTRSGizmo() const
```

AST · строки 222–225

```
224 Возвращает bUseEditorTRSGizmo
```

<a id="sym-1034122"></a>

## UTransformGizmoEditorSettings::SetGizmosParameters

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/TransformGizmoEditorSettings.cpp, строка 227 · function

```
void UTransformGizmoEditorSettings::SetGizmosParameters(const FGizmosParameters & InGizmosParameters)
```

AST · строки 227–233

```
229 Записывает в GizmosParameters значение InGizmosParameters
230 Вызывает SaveConfig()
232 Вызывает BroadcastGizmosParametersChange()
```

<a id="sym-1034123"></a>

## UTransformGizmoEditorSettings::SetTransformGizmoSize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/TransformGizmoEditorSettings.cpp, строка 235 · function

```
void UTransformGizmoEditorSettings::SetTransformGizmoSize(float InTransformGizmoSize)
```

AST · строки 235–251

```
237 Если (TransformGizmoSize != InTransformGizmoSize)
239   Записывает в TransformGizmoSize значение InTransformGizmoSize
242   Вызывает BroadcastGizmosParametersChange()
244   Вызывает SaveConfig()
246   Если (GEditor)
248     Вызывает GEditor->RedrawAllViewports()
```

<a id="sym-1034124"></a>

## UTransformGizmoEditorSettings::SetTransformGizmoAxisMultiplier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/TransformGizmoEditorSettings.cpp, строка 253 · function

```
void UTransformGizmoEditorSettings::SetTransformGizmoAxisMultiplier(float InAxisMultiplier,bool bInteractive)
```

AST · строки 253–270

```
255 Если (GizmosParameters.Style.AxisSizeMultiplier != InAxisMultiplier)
257   Записывает в GizmosParameters.Style.AxisSizeMultiplier значение InAxisMultiplier
258   Вызывает BroadcastGizmosParametersChange()
259   Если (GEditor)
261     Вызывает GEditor->RedrawAllViewports()
266 Если (!bInteractive)
268   Вызывает SaveConfig()
```

<a id="sym-1034125"></a>

## UTransformGizmoEditorSettings::GetTransformGizmoAxisMultiplier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/TransformGizmoEditorSettings.cpp, строка 272 · function

```
float UTransformGizmoEditorSettings::GetTransformGizmoAxisMultiplier() const
```

AST · строки 272–275

```
274 Возвращает GizmosParameters.Style.AxisSizeMultiplier
```

<a id="sym-1034126"></a>

## UTransformGizmoEditorSettings::BroadcastNewTRSGizmoChange

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/TransformGizmoEditorSettings.cpp, строка 277 · function

```
void UTransformGizmoEditorSettings::BroadcastNewTRSGizmoChange() const
```

AST · строки 277–280

```
279 Вызывает UEditorInteractiveGizmoManager::OnUsesNewTRSGizmosChangedDelegate().Broadcast(!UsesLegacyGizmo())
```

<a id="sym-1034127"></a>

## UTransformGizmoEditorSettings::BroadcastGizmosParametersChange

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/TransformGizmoEditorSettings.cpp, строка 282 · function

```
void UTransformGizmoEditorSettings::BroadcastGizmosParametersChange() const
```

AST · строки 282–285

```
284 Вызывает UEditorInteractiveGizmoManager::OnGizmosParametersChangedDelegate().Broadcast(GizmosParameters)
```

<a id="sym-1034128"></a>

## UTransformGizmoEditorSettings::SyncFromLevelEditorSettings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/TransformGizmoEditorSettings.cpp, строка 287 · function

```
void UTransformGizmoEditorSettings::SyncFromLevelEditorSettings()
```

AST · строки 287–296

```
289 Если (ULevelEditorViewportSettings* const ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>())
291   Записывает в bEnableArcballRotate значение ViewportSettings->bAllowArcballRotate
292   Записывает в bEnableScreenRotate значение ViewportSettings->bAllowScreenRotate
293   Записывает в bEnableAxisDrawing значение ViewportSettings->bAllowEditWidgetAxisDisplay
294   Записывает в bEnableCombinedTranslateRotate значение ViewportSettings->bAllowTranslateRotateZWidget
```

<a id="sym-1034129"></a>

## UTransformGizmoEditorSettings::OnLegacySettingChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/TransformGizmoEditorSettings.cpp, строка 298 · function

```
void UTransformGizmoEditorSettings::OnLegacySettingChanged(FName InPropertyName)
```

AST · строки 298–340

```
301 Объявляет — static const FName AllowArcballRotateName = GET_MEMBER_NAME_CHECKED(ULevelEditorViewportSettings, bAllowArcballRotate);
302 Объявляет — static const FName AllowScreenRotateName = GET_MEMBER_NAME_CHECKED(ULevelEditorViewportSettings, bAllowScreenRotate);
303 Объявляет — static const FName AllowEditWidgetAxisDisplayName = GET_MEMBER_NAME_CHECKED(ULevelEditorViewportSettings, bAllowEditWidgetAxisDisplay);
304 Объявляет — static const FName AllowTranslateRotateZWidgetName = GET_MEMBER_NAME_CHECKED(ULevelEditorViewportSettings, bAllowTranslateRotateZWidget);
306 Если (InPropertyName == AllowArcballRotateName)
308   Если (const ULevelEditorViewportSettings* const ViewportSettings = GetDefault<ULevelEditorViewportSettings>())
310     Записывает в bEnableArcballRotate значение ViewportSettings->bAllowArcballRotate
313 Иначе
313   Если (InPropertyName == AllowScreenRotateName)
315     Если (const ULevelEditorViewportSettings* const ViewportSettings = GetDefault<ULevelEditorViewportSettings>())
317       Записывает в bEnableScreenRotate значение ViewportSettings->bAllowScreenRotate
320   Иначе
320     Если (InPropertyName == AllowEditWidgetAxisDisplayName)
322       Если (const ULevelEditorViewportSettings* const ViewportSettings = GetDefault<ULevelEditorViewportSettings>())
324         Записывает в bEnableAxisDrawing значение ViewportSettings->bAllowEditWidgetAxisDisplay
327     Иначе
327       Если (InPropertyName == AllowTranslateRotateZWidgetName)
329         Если (const ULevelEditorViewportSettings* const ViewportSettings = GetDefault<ULevelEditorViewportSettings>())
331           Записывает в bEnableCombinedTranslateRotate значение ViewportSettings->bAllowTranslateRotateZWidget
334           Если (bEnableCombinedTranslateRotate)
336             Вызывает UEditorInteractiveGizmoManager::SetTransformGizmoVersion(0)
```

<a id="sym-1034130"></a>

## UViewportCameraRotateInteraction::UViewportCameraRotateInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraRotateInteraction.cpp, строка 10 · function

```
UViewportCameraRotateInteraction::UViewportCameraRotateInteraction()
```

AST · строки 10–68

```
12 Записывает в InteractionName значение UE::Editor::ViewportInteractions::CameraRotate
13 Записывает в Groups значение { UE::Editor::ViewportInteractions::CameraFly }
15 Объявляет — UKeyInputBehavior* KeyInputBehavior = NewObject<UKeyInputBehavior>();
16 Вызывает KeyInputBehavior->Initialize(this, GetKeys())
17 Вызывает KeyInputBehavior->SetDefaultPriority(UE::Editor::ViewportInteractions::VIEWPORT_INTERACTIONS_DEFAULT_PRIORITY)
18 Записывает в KeyInputBehavior->bRequireAllKeys значение false
20 Записывает в KeyInputBehavior->ModifierCheckFunc значение [this](const FInputDeviceState& InputDeviceState) { if (FInputDeviceState::IsAltKeyDown(InputDeviceState) || FInputDeviceState::IsCtrlKeyDown(InputDeviceState) || FInputDeviceState::IsShiftKeyDown(InputDeviceState) || FInputDeviceState::IsCmdKeyDown(InputDeviceState)) { return false; } bool bResult = true; if (InputDeviceState.InputDevice == EInputDevices::Keyboard) { using namespace UE::Editor::ViewportInteractions; const FKey& ActiveKey = InputDeviceState.Keyboard.ActiveKey.Button; // These commands should only be capture if a mouse button is down (not mapped by default) if (CommandMatchesKey(FViewportNavigationCommands::Get().RotateUp, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().RotateDown, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().RotateLeft, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().RotateRight, ActiveKey)) { bool bIsGizmoDragging = false; if (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource()) { bIsGizmoDragging = BehaviorSource->IsGizmoDragging(); } bResult = IsAnyMouseButtonDown() && !bIsGizmoDragging; // If a mouse button is down, but mouse hasn't been dragged yet, we need to tell the behavior source that
				// User is performing mouse look or at least camera movement. This also prevents regular clicks from performing their action on button release
				// e.g. we don't want a RMB release to summon a context menu after mouse looking if (bResult) { if (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource()) { BehaviorSource->SetIsMouseLooking(true); } } } } return bResult; }
65 Записывает в KeyInputBehaviorWeak значение KeyInputBehavior
67 Вызывает RegisterInputBehavior(KeyInputBehavior)
```

<a id="sym-1034131"></a>

## UViewportCameraRotateInteraction::UViewportCameraRotateInteraction::__anona7aeccc00102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraRotateInteraction.cpp, строка 21 · function

```
UViewportCameraRotateInteraction::UViewportCameraRotateInteraction::__anona7aeccc00102(const FInputDeviceState& InputDeviceState)
```

Лямбда AST · строки 21–63

```
20 Захват лямбды — [this]
22 Если (FInputDeviceState::IsAltKeyDown(InputDeviceState) || FInputDeviceState::IsCtrlKeyDown(InputDeviceState) || FInputDeviceState::IsShiftKeyDown(InputDeviceState) || FInputDeviceState::IsCmdKeyDown(InputDeviceState))
25   Возвращает false
28 Объявляет — bool bResult = true;
30 Если (InputDeviceState.InputDevice == EInputDevices::Keyboard)
32   Объявляет — using namespace UE::Editor::ViewportInteractions;
34   Объявляет — const FKey& ActiveKey = InputDeviceState.Keyboard.ActiveKey.Button;
37   Если (CommandMatchesKey(FViewportNavigationCommands::Get().RotateUp, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().RotateDown, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().RotateLeft, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().RotateRight, ActiveKey))
42     Объявляет — bool bIsGizmoDragging = false;
43     Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
45       Записывает в bIsGizmoDragging значение BehaviorSource->IsGizmoDragging()
48     Записывает в bResult значение IsAnyMouseButtonDown() && !bIsGizmoDragging
52     Если (bResult)
54       Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
56         Вызывает BehaviorSource->SetIsMouseLooking(true)
62 Возвращает bResult
```

<a id="sym-1034132"></a>

## UViewportCameraRotateInteraction::OnKeyPressed

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraRotateInteraction.cpp, строка 70 · function

```
void UViewportCameraRotateInteraction::OnKeyPressed(const FKey & InKeyID)
```

AST · строки 70–77

```
72 Если (IsEnabled())
74   Объявляет — constexpr bool bIsPressed = true;
75   Вызывает UpdateKeyState(InKeyID, bIsPressed)
```

<a id="sym-1034133"></a>

## UViewportCameraRotateInteraction::OnKeyReleased

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraRotateInteraction.cpp, строка 79 · function

```
void UViewportCameraRotateInteraction::OnKeyReleased(const FKey & InKeyID)
```

AST · строки 79–86

```
81 Если (IsEnabled())
83   Объявляет — constexpr bool bIsPressed = false;
84   Вызывает UpdateKeyState(InKeyID, bIsPressed)
```

<a id="sym-1034134"></a>

## UViewportCameraRotateInteraction::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraRotateInteraction.cpp, строка 88 · function

```
void UViewportCameraRotateInteraction::Tick(float InDeltaTime) const
```

AST · строки 88–114

```
90 Объявляет — UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource();
91 Если (!BehaviorSource)
93   Завершает вызов без значения
96 Если (BehaviorSource->IsGizmoDragging())
98   Завершает вызов без значения
101 Если (RotateYawImpulse != 0 || RotatePitchImpulse != 0)
103   Вызывает BehaviorSource->SetCameraHasMoved(true)
105   Если (FEditorViewportClient* EditorViewportClient = GetEditorViewportClient())
107     Если (FViewportClientNavigationHelper* NavigationHelper = EditorViewportClient->GetViewportNavigationHelper())
109       Обновляет NavigationHelper->ImpulseDataDelta.RotateYawImpulse операцией += с RotateYawImpulse
110       Обновляет NavigationHelper->ImpulseDataDelta.RotatePitchImpulse операцией += с RotatePitchImpulse
```

<a id="sym-1034135"></a>

## UViewportCameraRotateInteraction::UpdateKeyState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraRotateInteraction.cpp, строка 116 · function

```
void UViewportCameraRotateInteraction::UpdateKeyState(const FKey & InKeyID,bool bInIsPressed)
```

AST · строки 116–142

```
118 Объявляет — using namespace UE::Editor::ViewportInteractions;
120 Объявляет — constexpr float ImpulseValue = 1.0f;
122 Объявляет — const bool bMouseLookingOrRelease = IsMouseLooking() || !bInIsPressed;
125 Если (CommandMatchesKey(FViewportNavigationCommands::Get().RotateUp, InKeyID) && bMouseLookingOrRelease)
127   Записывает в RotatePitchImpulse значение bInIsPressed ? ImpulseValue : 0.0f
129 Иначе
129   Если (CommandMatchesKey(FViewportNavigationCommands::Get().RotateDown, InKeyID) && bMouseLookingOrRelease)
131     Записывает в RotatePitchImpulse значение bInIsPressed ? -ImpulseValue : 0.0f
134   Иначе
134     Если (CommandMatchesKey(FViewportNavigationCommands::Get().RotateLeft, InKeyID) && bMouseLookingOrRelease)
136       Записывает в RotateYawImpulse значение bInIsPressed ? -ImpulseValue : 0.0f
138     Иначе
138       Если (CommandMatchesKey(FViewportNavigationCommands::Get().RotateRight, InKeyID) && bMouseLookingOrRelease)
140         Записывает в RotateYawImpulse значение bInIsPressed ? ImpulseValue : 0.0f
```

<a id="sym-1034136"></a>

## UViewportCameraRotateInteraction::GetKeys

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraRotateInteraction.cpp, строка 144 · function

```
TArray<FKey> UViewportCameraRotateInteraction::GetKeys() const
```

AST · строки 144–161

```
146 Объявляет — TArray<FKey> Keys;
147 Цикл — for (int32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
149   Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex>(i);
151   Объявляет — TArray<FKey> KeysFromChords;
152   Перебор — for (const TSharedPtr<FUICommandInfo>& Command : GetCommands())
154     Вызывает KeysFromChords.Add(Command->GetActiveChord(ChordIndex)->Key)
157   Вызывает Keys.Append(KeysFromChords)
160 Возвращает Keys
```

<a id="sym-1034137"></a>

## UViewportCameraRotateInteraction::OnCommandChordChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraRotateInteraction.cpp, строка 163 · function

```
void UViewportCameraRotateInteraction::OnCommandChordChanged()
```

AST · строки 163–169

```
165 Если (TStrongObjectPtr<UKeyInputBehavior> KeyInputBehaviorPinned = KeyInputBehaviorWeak.Pin())
167   Вызывает KeyInputBehaviorPinned->Initialize(this, GetKeys())
```

<a id="sym-1034138"></a>

## UViewportCameraRotateInteraction::GetCommands

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraRotateInteraction.cpp, строка 171 · function

```
TArray<TSharedPtr<FUICommandInfo>> UViewportCameraRotateInteraction::GetCommands() const
```

AST · строки 171–181

```
173 Если (FViewportNavigationCommands::IsRegistered())
175   Возвращает { FViewportNavigationCommands::Get().RotateUp, FViewportNavigationCommands::Get().RotateDown, FViewportNavigationCommands::Get().RotateLeft, FViewportNavigationCommands::Get().RotateRight }
180 Возвращает {}
```

<a id="sym-1034139"></a>

## UViewportCameraSpeedMouseWheelInteraction::UViewportCameraSpeedMouseWheelInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraSpeedMouseWheelInteraction.cpp, строка 9 · function

```
UViewportCameraSpeedMouseWheelInteraction::UViewportCameraSpeedMouseWheelInteraction()
```

AST · строки 9–20

```
11 Записывает в InteractionName значение TEXT("Mouse Wheel Camera Speed")
12 Записывает в Groups значение { UE::Editor::ViewportInteractions::CameraFly }
15 Объявляет — UMouseWheelInputBehavior* MouseWheelInputBehavior = NewObject<UMouseWheelModifierInputBehavior>();
16 Вызывает MouseWheelInputBehavior->Initialize(this)
17 Вызывает MouseWheelInputBehavior->SetDefaultPriority(UE::Editor::ViewportInteractions::VIEWPORT_INTERACTIONS_DEFAULT_PRIORITY)
19 Вызывает RegisterInputBehavior(MouseWheelInputBehavior)
```

<a id="sym-1034140"></a>

## UViewportCameraSpeedMouseWheelInteraction::ShouldRespondToMouseWheel

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraSpeedMouseWheelInteraction.cpp, строка 22 · function

```
FInputRayHit UViewportCameraSpeedMouseWheelInteraction::ShouldRespondToMouseWheel(const FInputDeviceRay & CurrentPos)
```

AST · строки 22–25

```
24 Возвращает IsAnyMouseButtonDown() ? FInputRayHit(TNumericLimits<float>::Max()) : FInputRayHit()
```

<a id="sym-1034141"></a>

## UViewportCameraSpeedMouseWheelInteraction::OnMouseWheelScrollUp

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraSpeedMouseWheelInteraction.cpp, строка 27 · function

```
void UViewportCameraSpeedMouseWheelInteraction::OnMouseWheelScrollUp(const FInputDeviceRay & CurrentPos)
```

AST · строки 27–44

```
29 Если (!IsAnyMouseButtonDown())
31   Завершает вызов без значения
34 Если (const FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
36   Если (EditorViewportClient->IsOrtho())
38     Завершает вызов без значения
42 Вызывает UE_LOGF(LogITFViewportInteractions, Verbose, "INCREASE CAMERA SPEED")
43 Вызывает UpdateCameraSpeed(0.1f)
```

<a id="sym-1034142"></a>

## UViewportCameraSpeedMouseWheelInteraction::OnMouseWheelScrollDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraSpeedMouseWheelInteraction.cpp, строка 46 · function

```
void UViewportCameraSpeedMouseWheelInteraction::OnMouseWheelScrollDown(const FInputDeviceRay & CurrentPos)
```

AST · строки 46–63

```
48 Если (!IsAnyMouseButtonDown())
50   Завершает вызов без значения
53 Если (const FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
55   Если (EditorViewportClient->IsOrtho())
57     Завершает вызов без значения
61 Вызывает UE_LOGF(LogITFViewportInteractions, Verbose, "DECREASE CAMERA SPEED")
62 Вызывает UpdateCameraSpeed(-0.1f)
```

<a id="sym-1034143"></a>

## UViewportCameraSpeedMouseWheelInteraction::UpdateCameraSpeed

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraSpeedMouseWheelInteraction.cpp, строка 65 · function

```
void UViewportCameraSpeedMouseWheelInteraction::UpdateCameraSpeed(float InUpdateFactor) const
```

AST · строки 65–77

```
67 Если (FEditorViewportClient* EditorViewportClient = GetEditorViewportClient())
69   Объявляет — FEditorViewportCameraSpeedSettings SpeedSettings = EditorViewportClient->GetCameraSpeedSettings();
70   Объявляет — const float Speed = SpeedSettings.GetCurrentSpeed();
72   Объявляет — float Delta = Speed * InUpdateFactor;
74   Вызывает SpeedSettings.SetCurrentSpeed(Speed + Delta)
75   Вызывает EditorViewportClient->SetCameraSpeedSettings(SpeedSettings)
```

<a id="sym-1034144"></a>

## UE::Editor::ViewportInteractions::Private::KeyBehaviorHasCommand

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraTranslateInteraction.cpp, строка 14 · function

```
bool UE::Editor::ViewportInteractions::Private::KeyBehaviorHasCommand(const UKeyInputBehavior * KeyBehavior,const TSharedPtr<FUICommandInfo> & Command)
```

AST · строки 14–26

```
16 Цикл — for (int32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
18   Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex>(i);
19   Если (KeyBehavior->IsKeyPressed(Command->GetActiveChord(ChordIndex)->Key))
21     Возвращает true
25 Возвращает false
```

<a id="sym-1034145"></a>

## UViewportCameraTranslateInteraction::UViewportCameraTranslateInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraTranslateInteraction.cpp, строка 29 · function

```
UViewportCameraTranslateInteraction::UViewportCameraTranslateInteraction()
```

AST · строки 29–111

```
31 Записывает в InteractionName значение UE::Editor::ViewportInteractions::CameraTranslate
32 Записывает в Groups значение { UE::Editor::ViewportInteractions::CameraFly }
35 Объявляет — UKeyInputBehavior* KeyInputBehavior = NewObject<UKeyInputBehavior>();
36 Вызывает KeyInputBehavior->Initialize(this, GetKeys())
37 Вызывает KeyInputBehavior->SetDefaultPriority(UE::Editor::ViewportInteractions::VIEWPORT_INTERACTIONS_DEFAULT_PRIORITY)
38 Записывает в KeyInputBehavior->bRequireAllKeys значение false
39 Записывает в KeyInputBehavior->ModifierCheckFunc значение [this](const FInputDeviceState& InputDeviceState) { if (FInputDeviceState::IsAltKeyDown(InputDeviceState) || FInputDeviceState::IsCtrlKeyDown(InputDeviceState) || FInputDeviceState::IsShiftKeyDown(InputDeviceState) || FInputDeviceState::IsCmdKeyDown(InputDeviceState)) { return false; } bool bResult = true; if (FEditorViewportClient* ViewportClient = GetEditorViewportClient()) { if (ViewportClient->IsCameraLocked()) { return false; } } if (InputDeviceState.InputDevice == EInputDevices::Keyboard) { using namespace UE::Editor::ViewportInteractions; const FKey& ActiveKey = InputDeviceState.Keyboard.ActiveKey.Button; // These commands should only capture when a mouse button is down or if WASD flight is always on (defaults are W/A/S/D/R/F/Q/E) if (CommandMatchesKey(FViewportNavigationCommands::Get().Forward, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().Backward, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().Right, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().Left, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().WorldUp, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().WorldDown, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().LocalUp, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().LocalDown, ActiveKey)) { const EWASDType FlightControl = GetDefault<ULevelEditorViewportSettings>()->FlightCameraControlType; if (FlightControl == WASD_Never) { return false; } bool bIsGizmoDragging = false; if (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource()) { bIsGizmoDragging = BehaviorSource->IsGizmoDragging(); } if (FlightControl == WASD_RMBOnly) { bResult = IsAnyMouseButtonDown() && !bIsGizmoDragging; // If a mouse button is down, but mouse hasn't been dragged yet, we need to tell the behavior source that
					// User is performing mouse look or at least camera movement. This also prevents regular clicks from performing their action on button release
					// e.g. we don't want a RMB release to summon a context menu after mouse looking if (bResult) { if (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource()) { BehaviorSource->SetIsMouseLooking(!BehaviorSource->IsGizmoDragging()); } } } else if (FlightControl == WASD_Always) { bResult = !bIsGizmoDragging; } } } return bResult || FSlateApplication::Get().IsUsingTrackpad(); }
108 Записывает в KeyInputBehaviorWeak значение KeyInputBehavior
110 Вызывает RegisterInputBehavior(KeyInputBehavior)
```

<a id="sym-1034146"></a>

## UViewportCameraTranslateInteraction::UViewportCameraTranslateInteraction::__anon0798f11f0102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraTranslateInteraction.cpp, строка 40 · function

```
UViewportCameraTranslateInteraction::UViewportCameraTranslateInteraction::__anon0798f11f0102(const FInputDeviceState& InputDeviceState)
```

Лямбда AST · строки 40–107

```
39 Захват лямбды — [this]
41 Если (FInputDeviceState::IsAltKeyDown(InputDeviceState) || FInputDeviceState::IsCtrlKeyDown(InputDeviceState) || FInputDeviceState::IsShiftKeyDown(InputDeviceState) || FInputDeviceState::IsCmdKeyDown(InputDeviceState))
44   Возвращает false
47 Объявляет — bool bResult = true;
49 Если (FEditorViewportClient* ViewportClient = GetEditorViewportClient())
51   Если (ViewportClient->IsCameraLocked())
53     Возвращает false
57 Если (InputDeviceState.InputDevice == EInputDevices::Keyboard)
59   Объявляет — using namespace UE::Editor::ViewportInteractions;
61   Объявляет — const FKey& ActiveKey = InputDeviceState.Keyboard.ActiveKey.Button;
64   Если (CommandMatchesKey(FViewportNavigationCommands::Get().Forward, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().Backward, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().Right, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().Left, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().WorldUp, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().WorldDown, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().LocalUp, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().LocalDown, ActiveKey))
73     Объявляет — const EWASDType FlightControl = GetDefault<ULevelEditorViewportSettings>()->FlightCameraControlType;
74     Если (FlightControl == WASD_Never)
76       Возвращает false
79     Объявляет — bool bIsGizmoDragging = false;
80     Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
82       Записывает в bIsGizmoDragging значение BehaviorSource->IsGizmoDragging()
85     Если (FlightControl == WASD_RMBOnly)
87       Записывает в bResult значение IsAnyMouseButtonDown() && !bIsGizmoDragging
91       Если (bResult)
93         Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
95           Вызывает BehaviorSource->SetIsMouseLooking(!BehaviorSource->IsGizmoDragging())
99     Иначе
99       Если (FlightControl == WASD_Always)
101         Записывает в bResult значение !bIsGizmoDragging
106 Возвращает bResult || FSlateApplication::Get().IsUsingTrackpad()
```

<a id="sym-1034147"></a>

## UViewportCameraTranslateInteraction::OnForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraTranslateInteraction.cpp, строка 113 · function

```
void UViewportCameraTranslateInteraction::OnForceEndCapture()
```

AST · строки 113–115

```
114 Пустое тело функции.
```

<a id="sym-1034148"></a>

## UViewportCameraTranslateInteraction::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraTranslateInteraction.cpp, строка 117 · function

```
void UViewportCameraTranslateInteraction::Tick(float InDeltaTime) const
```

AST · строки 117–203

```
119 Объявляет — UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource();
120 Если (!BehaviorSource)
122   Завершает вызов без значения
125 Если (BehaviorSource->IsGizmoDragging())
127   Завершает вызов без значения
130 Объявляет — using namespace UE::Editor::ViewportInteractions::Private;
132 Объявляет — constexpr float ImpulseValue = 1.0f;
134 Объявляет — float ForwardBackwardImpulse = 0.0f;
135 Объявляет — float RightLeftImpulse = 0.0f;
136 Объявляет — float WorldUpDownImpulse = 0.0f;
137 Объявляет — float LocalUpDownImpulse = 0.0f;
141 Если (UKeyInputBehavior* KeyBehavior = KeyInputBehaviorWeak.Get())
144   Если ((KeyBehaviorHasCommand(KeyBehavior, FViewportNavigationCommands::Get().Forward)) || KeyBehavior->IsKeyPressed(EKeys::NumPadEight) || KeyBehavior->IsKeyPressed(EKeys::Up))
147     Обновляет ForwardBackwardImpulse операцией += с ImpulseValue
149   Если ((KeyBehaviorHasCommand(KeyBehavior, FViewportNavigationCommands::Get().Backward)) || KeyBehavior->IsKeyPressed(EKeys::NumPadTwo) || KeyBehavior->IsKeyPressed(EKeys::Down))
152     Обновляет ForwardBackwardImpulse операцией -= с ImpulseValue
155   Если ((KeyBehaviorHasCommand(KeyBehavior, FViewportNavigationCommands::Get().Right)) || KeyBehavior->IsKeyPressed(EKeys::NumPadSix) || KeyBehavior->IsKeyPressed(EKeys::Right))
158     Обновляет RightLeftImpulse операцией += с ImpulseValue
160   Если ((KeyBehaviorHasCommand(KeyBehavior, FViewportNavigationCommands::Get().Left)) || KeyBehavior->IsKeyPressed(EKeys::NumPadFour) || KeyBehavior->IsKeyPressed(EKeys::Left))
163     Обновляет RightLeftImpulse операцией -= с ImpulseValue
166   Если ((KeyBehaviorHasCommand(KeyBehavior, FViewportNavigationCommands::Get().WorldUp)) || KeyBehavior->IsKeyPressed(EKeys::NumPadNine))
169     Обновляет WorldUpDownImpulse операцией += с ImpulseValue
171   Если ((KeyBehaviorHasCommand(KeyBehavior, FViewportNavigationCommands::Get().WorldDown)) || KeyBehavior->IsKeyPressed(EKeys::NumPadSeven))
174     Обновляет WorldUpDownImpulse операцией -= с ImpulseValue
177   Если (KeyBehaviorHasCommand(KeyBehavior, FViewportNavigationCommands::Get().LocalUp))
179     Обновляет LocalUpDownImpulse операцией += с ImpulseValue
181   Если (KeyBehaviorHasCommand(KeyBehavior, FViewportNavigationCommands::Get().LocalDown))
183     Обновляет LocalUpDownImpulse операцией -= с ImpulseValue
187 Если (ForwardBackwardImpulse != 0 || RightLeftImpulse != 0 || WorldUpDownImpulse != 0 || LocalUpDownImpulse != 0)
189   Вызывает BehaviorSource->SetCameraHasMoved(true)
191   Если (FEditorViewportClient* EditorViewportClient = GetEditorViewportClient())
193     Если (FViewportClientNavigationHelper* NavigationHelper = EditorViewportClient->GetViewportNavigationHelper())
195       Объявляет — FCameraControllerUserImpulseData& ImpulseDataDelta = NavigationHelper->ImpulseDataDelta;
196       Обновляет ImpulseDataDelta.MoveForwardBackwardImpulse операцией += с ForwardBackwardImpulse
197       Обновляет ImpulseDataDelta.MoveRightLeftImpulse операцией += с RightLeftImpulse
198       Обновляет ImpulseDataDelta.MoveWorldUpDownImpulse операцией += с WorldUpDownImpulse
199       Обновляет ImpulseDataDelta.MoveLocalUpDownImpulse операцией += с LocalUpDownImpulse
```

<a id="sym-1034149"></a>

## UViewportCameraTranslateInteraction::GetKeys

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraTranslateInteraction.cpp, строка 205 · function

```
TArray<FKey> UViewportCameraTranslateInteraction::GetKeys() const
```

AST · строки 205–235

```
207 Объявляет — TArray<FKey> Keys = { EKeys::Add, EKeys::Subtract };
211 Цикл — for (int32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
213   Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex>(i);
216   Перебор — for (const TSharedPtr<FUICommandInfo>& Command : GetCommands())
218     Вызывает Keys.Add(Command->GetActiveChord(ChordIndex)->Key)
223 Если (bUseNumpadKey)
225   Объявляет — TArray<FKey> OtherKeys = { EKeys::NumPadTwo, EKeys::NumPadFour, EKeys::NumPadSix, EKeys::NumPadSeven, EKeys::NumPadEight, EKeys::NumPadNine };
228   Вызывает Keys.Append(OtherKeys)
232 Вызывает Keys.Append({ EKeys::Up, EKeys::Down, EKeys::Right, EKeys::Left })
234 Возвращает Keys
```

<a id="sym-1034150"></a>

## UViewportCameraTranslateInteraction::OnCommandChordChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraTranslateInteraction.cpp, строка 237 · function

```
void UViewportCameraTranslateInteraction::OnCommandChordChanged()
```

AST · строки 237–243

```
239 Если (TStrongObjectPtr<UKeyInputBehavior> KeyInputBehaviorPinned = KeyInputBehaviorWeak.Pin())
241   Вызывает KeyInputBehaviorPinned->Initialize(this, GetKeys())
```

<a id="sym-1034151"></a>

## UViewportCameraTranslateInteraction::GetCommands

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCameraTranslateInteraction.cpp, строка 245 · function

```
TArray<TSharedPtr<FUICommandInfo>> UViewportCameraTranslateInteraction::GetCommands() const
```

AST · строки 245–258

```
247 Если (FViewportNavigationCommands::IsRegistered())
249   Возвращает { FViewportNavigationCommands::Get().Forward, FViewportNavigationCommands::Get().Backward, FViewportNavigationCommands::Get().Right, FViewportNavigationCommands::Get().Left, FViewportNavigationCommands::Get().WorldUp, FViewportNavigationCommands::Get().WorldDown, FViewportNavigationCommands::Get().LocalUp, FViewportNavigationCommands::Get().LocalDown, }
257 Возвращает {}
```

<a id="sym-1034152"></a>

## UViewportClickInteraction::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportClickInteraction.cpp, строка 11 · function

```
void UViewportClickInteraction::Initialize(UViewportInteractionsBehaviorSource * const InViewportInteractionsBehaviorSource)
```

AST · строки 11–16

```
13 Вызывает Super::Initialize(InViewportInteractionsBehaviorSource)
15 Вызывает BuildBehaviors()
```

<a id="sym-1034153"></a>

## UViewportClickInteraction::BuildBehaviors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportClickInteraction.cpp, строка 18 · function

```
void UViewportClickInteraction::BuildBehaviors()
```

AST · строки 18–28

```
20 Объявляет — const FName UniqueName = MakeUniqueObjectName(GetTransientPackageAsObject(), UViewportClickBehavior::StaticClass(), *FString::Printf(TEXT("%s_Behavior"), *GetClass()->GetName()));
21 Объявляет — UViewportClickBehavior* ClickBehavior = NewObject<UViewportClickBehavior>(GetTransientPackageAsObject(), UniqueName);
22 Вызывает ClickBehavior->Initialize(this)
24 Вызывает ClickBehavior->SetAllowsCaptureStealing(true)
25 Вызывает RegisterInputBehavior(ClickBehavior)
27 Записывает в ClickBehaviorWeak значение ClickBehavior
```

<a id="sym-1034154"></a>

## UViewportClickInteraction::IsHitByClick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportClickInteraction.cpp, строка 30 · function

```
FInputRayHit UViewportClickInteraction::IsHitByClick(const FInputDeviceRay & InClickPos)
```

AST · строки 30–37

```
32 Если (IsEnabled())
34   Возвращает FInputRayHit(0.0f)
36 Возвращает FInputRayHit()
```

<a id="sym-1034155"></a>

## UViewportClickInteraction::OnClickDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportClickInteraction.cpp, строка 39 · function

```
void UViewportClickInteraction::OnClickDown(const FInputDeviceRay & InClickPos)
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1034156"></a>

## UViewportClickInteraction::OnStateUpdated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportClickInteraction.cpp, строка 43 · function

```
void UViewportClickInteraction::OnStateUpdated(const FInputDeviceState & InInputDeviceState)
```

AST · строки 43–69

```
45 Объявляет — auto CacheChange = [this](const FDeviceButtonState& ButtonState) -> bool { if (ButtonState.bDoubleClicked) { LastChangedMouseButton = ButtonState.Button; LastInputEvent = IE_DoubleClick; return true; } if (ButtonState.bPressed) { LastChangedMouseButton = ButtonState.Button; LastInputEvent = IE_Pressed; return true; } if (ButtonState.bReleased) { LastChangedMouseButton = ButtonState.Button; LastInputEvent = IE_Released; return true; } return false; };
68 Операция — CacheChange(InInputDeviceState.Mouse.Left) || CacheChange(InInputDeviceState.Mouse.Right) || CacheChange(InInputDeviceState.Mouse.Middle)
```

<a id="sym-1034157"></a>

## UViewportClickInteraction::OnStateUpdated::__anonebc9422e0102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportClickInteraction.cpp, строка 46 · function

```
bool UViewportClickInteraction::OnStateUpdated::__anonebc9422e0102(const FDeviceButtonState& ButtonState)
```

Лямбда AST · строки 46–66

```
45 Захват лямбды — [this]
47 Если (ButtonState.bDoubleClicked)
49   Записывает в LastChangedMouseButton значение ButtonState.Button
50   Записывает в LastInputEvent значение IE_DoubleClick
51   Возвращает true
53 Если (ButtonState.bPressed)
55   Записывает в LastChangedMouseButton значение ButtonState.Button
56   Записывает в LastInputEvent значение IE_Pressed
57   Возвращает true
59 Если (ButtonState.bReleased)
61   Записывает в LastChangedMouseButton значение ButtonState.Button
62   Записывает в LastInputEvent значение IE_Released
63   Возвращает true
65 Возвращает false
```

<a id="sym-1034158"></a>

## UViewportClickInteraction::GetHitProxy

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportClickInteraction.cpp, строка 71 · function

```
HHitProxy * UViewportClickInteraction::GetHitProxy(const FInputDeviceRay & InClickPos) const
```

AST · строки 71–84

```
73 Если (FEditorViewportClient* Client = GetEditorViewportClient())
75   Если (Client->Viewport)
77     Объявляет — const int32 CurrentClickPosX = static_cast<int32>(InClickPos.ScreenPosition.X);
78     Объявляет — const int32 CurrentClickPosY = static_cast<int32>(InClickPos.ScreenPosition.Y);
80     Возвращает Client->Viewport->GetHitProxy(CurrentClickPosX, CurrentClickPosY)
83 Возвращает nullptr
```

<a id="sym-1034159"></a>

## UViewportClickInteraction::OnClickUp

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportClickInteraction.cpp, строка 86 · function

```
void UViewportClickInteraction::OnClickUp(const FInputDeviceRay & InClickPos)
```

AST · строки 86–139

```
88 Если (UViewportInteractionsBehaviorSource* const ViewportInteractionBehaviorSource = GetViewportInteractionsBehaviorSource())
90   Вызывает ViewportInteractionBehaviorSource->ClearMouseCursorOverride()
93 Если (IsMouseLooking())
95   Если (UViewportInteractionsBehaviorSource* const ViewportInteractionBehaviorSource = GetViewportInteractionsBehaviorSource())
98     Объявляет — const bool bCameraHasMoved = ViewportInteractionBehaviorSource->HasCameraMoved();
99     Вызывает ViewportInteractionBehaviorSource->SetIsMouseLooking(false)
102     Если (bCameraHasMoved)
104       Завершает вызов без значения
109 Объявляет — const int32 CurrentClickPosX = static_cast<int32>(InClickPos.ScreenPosition.X);
110 Объявляет — const int32 CurrentClickPosY = static_cast<int32>(InClickPos.ScreenPosition.Y);
112 Если (FEditorViewportClient* EditorViewportClient = GetEditorViewportClient())
114   Если (FViewport* Viewport = EditorViewportClient->Viewport)
116     Объявляет — TRefCountPtr<HHitProxy> HitProxy = Viewport->GetHitProxy(CurrentClickPosX, CurrentClickPosY);
119     Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues(Viewport, EditorViewportClient->GetScene(), EditorViewportClient->EngineShowFlags) .SetRealtimeUpdate(EditorViewportClient->IsRealtime()) );
124     Если (FSceneView* View = EditorViewportClient->CalcSceneView(&ViewFamily))
126       Объявляет — const FViewportClick ViewportClick( View, EditorViewportClient, LastChangedMouseButton, LastInputEvent, CurrentClickPosX, CurrentClickPosY );
130       Вызывает ProcessClick_Internal(ViewportClick, HitProxy, *View)
135 Если (UViewportInteractionsBehaviorSource* const ViewportInteractionBehaviorSource = GetViewportInteractionsBehaviorSource())
137   Вызывает ViewportInteractionBehaviorSource->ClearMouseCursorOverride()
```

<a id="sym-1034160"></a>

## UViewportClickInteraction::OnForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportClickInteraction.cpp, строка 141 · function

```
void UViewportClickInteraction::OnForceEndCapture()
```

AST · строки 141–147

```
143 Если (UViewportInteractionsBehaviorSource* const ViewportInteractionBehaviorSource = GetViewportInteractionsBehaviorSource())
145   Вызывает ViewportInteractionBehaviorSource->ClearMouseCursorOverride()
```

<a id="sym-1034161"></a>

## UViewportCommandsInteraction::UViewportCommandsInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCommandsInteraction.cpp, строка 8 · function

```
UViewportCommandsInteraction::UViewportCommandsInteraction()
```

AST · строки 8–26

```
10 Записывает в InteractionName значение UE::Editor::ViewportInteractions::Commands
12 Объявляет — UKeyInputBehavior* KeyInputBehavior = NewObject<UKeyInputBehavior>();
13 Вызывает KeyInputBehavior->Initialize(this, GetKeys())
15 Вызывает KeyInputBehavior->SetDefaultPriority(UE::Editor::ViewportInteractions::VIEWPORT_INTERACTIONS_DEFAULT_PRIORITY)
16 Записывает в KeyInputBehavior->bRequireAllKeys значение false
17 Записывает в KeyInputBehavior->ModifierCheckFunc значение [this](const FInputDeviceState& InputDeviceState) { // We don't want commands to work while controlling the camera with the mouse. return CanBeActivated(); }
22 Записывает в KeyInputBehaviorWeak значение KeyInputBehavior
24 Вызывает RegisterInputBehavior(KeyInputBehavior)
```

<a id="sym-1034162"></a>

## UViewportCommandsInteraction::UViewportCommandsInteraction::__anonf4554ada0102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCommandsInteraction.cpp, строка 18 · function

```
UViewportCommandsInteraction::UViewportCommandsInteraction::__anonf4554ada0102(const FInputDeviceState& InputDeviceState)
```

Лямбда AST · строки 18–21

```
17 Захват лямбды — [this]
20 Возвращает CanBeActivated()
```

<a id="sym-1034163"></a>

## UViewportCommandsInteraction::SetCommands

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCommandsInteraction.cpp, строка 28 · function

```
void UViewportCommandsInteraction::SetCommands(const TSharedPtr<FUICommandList> & InEditorCommandList,const TArray<TSharedPtr<FUICommandInfo>> & InCommands)
```

AST · строки 28–39

```
32 Записывает в EditorCommandList значение InEditorCommandList
33 Записывает в Commands значение InCommands
35 Если (TStrongObjectPtr<UKeyInputBehavior> KeyInputBehaviorPinned = KeyInputBehaviorWeak.Pin())
37   Вызывает KeyInputBehaviorPinned->Initialize(this, GetKeys())
```

<a id="sym-1034164"></a>

## UViewportCommandsInteraction::OnKeyPressed

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCommandsInteraction.cpp, строка 41 · function

```
void UViewportCommandsInteraction::OnKeyPressed(const FKey & InKeyID)
```

AST · строки 41–47

```
43 Если (IsEnabled() && bExecuteOnPress)
45   Вызывает ExecuteCommand(InKeyID)
```

<a id="sym-1034165"></a>

## UViewportCommandsInteraction::OnKeyReleased

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCommandsInteraction.cpp, строка 49 · function

```
void UViewportCommandsInteraction::OnKeyReleased(const FKey & InKeyID)
```

AST · строки 49–55

```
51 Если (IsEnabled() && !bExecuteOnPress)
53   Вызывает ExecuteCommand(InKeyID)
```

<a id="sym-1034166"></a>

## UViewportCommandsInteraction::OnCommandChordChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCommandsInteraction.cpp, строка 57 · function

```
void UViewportCommandsInteraction::OnCommandChordChanged()
```

AST · строки 57–63

```
59 Если (TStrongObjectPtr<UKeyInputBehavior> KeyInputBehaviorPinned = KeyInputBehaviorWeak.Pin())
61   Вызывает KeyInputBehaviorPinned->Initialize(this, GetKeys())
```

<a id="sym-1034167"></a>

## UViewportCommandsInteraction::GetCommands

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCommandsInteraction.cpp, строка 65 · function

```
TArray<TSharedPtr<FUICommandInfo>> UViewportCommandsInteraction::GetCommands() const
```

AST · строки 65–68

```
67 Возвращает Commands
```

<a id="sym-1034168"></a>

## UViewportCommandsInteraction::GetKeys

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCommandsInteraction.cpp, строка 70 · function

```
TArray<FKey> UViewportCommandsInteraction::GetKeys()
```

AST · строки 70–87

```
72 Объявляет — TArray<FKey> Keys;
73 Цикл — for (int32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
75   Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex>(i);
76   Перебор — for (const TSharedPtr<FUICommandInfo>& Command : Commands)
78     Если (Command)
80       Объявляет — TSharedRef<const FInputChord> Chord = Command->GetActiveChord(ChordIndex);
81       Вызывает Keys.AddUnique(Chord->Key)
86 Возвращает Keys
```

<a id="sym-1034169"></a>

## UViewportCommandsInteraction::ExecuteCommand

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCommandsInteraction.cpp, строка 89 · function

```
void UViewportCommandsInteraction::ExecuteCommand(const FKey & InKeyID)
```

AST · строки 89–110

```
91 Если (!EditorCommandList)
93   Завершает вызов без значения
96 Перебор — for (const TSharedPtr<FUICommandInfo>& Command : Commands)
98   Если (Command.IsValid())
100     Если (MatchesCommandKey(Command, InKeyID))
102       Если (EditorCommandList->CanExecuteAction(Command.ToSharedRef()))
104         Вызывает EditorCommandList->ExecuteAction(Command.ToSharedRef())
105         Завершает вызов без значения
```

<a id="sym-1034170"></a>

## UViewportCommandsInteraction::MatchesCommandKey

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCommandsInteraction.cpp, строка 112 · function

```
bool UViewportCommandsInteraction::MatchesCommandKey(const TSharedPtr<FUICommandInfo> & InCommandInfo,const FKey & InKeyID) const
```

AST · строки 112–132

```
114 Цикл — for (int32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
116   Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex>(i);
117   Объявляет — TSharedRef<const FInputChord> InputChord = InCommandInfo->GetActiveChord(ChordIndex);
118   Если (InputChord->Key == InKeyID)
120     Если (!InputChord->HasAnyModifierKeys())
122       Возвращает true
124     Объявляет — bool bSuccess = false;
125     Обновляет bSuccess операцией |= с InputChord->NeedsShift() && IsShiftDown()
126     Обновляет bSuccess операцией |= с InputChord->NeedsControl() && IsCtrlDown()
127     Обновляет bSuccess операцией |= с InputChord->NeedsAlt() && IsAltDown()
128     Возвращает bSuccess
131 Возвращает false
```

<a id="sym-1034171"></a>

## UViewportCommandsInteraction::CanBeActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportCommandsInteraction.cpp, строка 134 · function

```
bool UViewportCommandsInteraction::CanBeActivated() const
```

AST · строки 134–137

```
136 Возвращает !IsAnyMouseButtonDown() && !IsMouseLooking()
```

<a id="sym-1034172"></a>

## UViewportDollyInteraction::UViewportDollyInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportDollyInteraction.cpp, строка 10 · function

```
UViewportDollyInteraction::UViewportDollyInteraction()
```

AST · строки 10–38

```
12 Объявляет — using namespace UE::Editor::ViewportInteractions;
13 Записывает в InteractionName значение PerspectiveDolly
15 Записывает в NormalBindings значение FButtonBindings({ FButtonBinding(EKeys::RightMouseButton).TriggersStart(), FButtonBinding(EKeys::LeftAlt).RequiredToContinue(false) })
20 Записывает в CameraLockedBindings значение FButtonBindings({ FButtonBinding(EKeys::RightMouseButton).TriggersStart(), FButtonBinding(EKeys::LeftAlt).Required(false) })
25 Вызывает ViewportClickDragBehavior->SetBindings(UViewportClickDragBehavior::FGetBindingsDelegate::CreateUObject(this, &UViewportDollyInteraction::GetBindings))
28 Объявляет — UViewportClickDragBehavior* AlternativeBindingBehavior = NewObject<UViewportClickDragBehavior>();
30 Вызывает AlternativeBindingBehavior->Initialize(this)
31 Вызывает AlternativeBindingBehavior->SetBindings({ FButtonBinding(EKeys::LeftMouseButton).TriggersStart(), FButtonBinding(EKeys::MiddleMouseButton).TriggersStart(), FButtonBinding(EKeys::LeftAlt).RequiredToContinue(false) })
37 Вызывает RegisterInputBehavior(AlternativeBindingBehavior)
```

<a id="sym-1034173"></a>

## UViewportDollyInteraction::CanBeActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportDollyInteraction.cpp, строка 40 · function

```
bool UViewportDollyInteraction::CanBeActivated() const
```

AST · строки 40–50

```
42 Если (IsEnabled())
44   Если (FEditorViewportClient* Client = GetEditorViewportClient())
46     Возвращает Client->IsPerspective()
49 Возвращает false
```

<a id="sym-1034174"></a>

## UViewportDollyInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportDollyInteraction.cpp, строка 52 · function

```
void UViewportDollyInteraction::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

AST · строки 52–60

```
54 Вызывает UViewportDragInteraction::OnDragStart(InDragStartPos)
56 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
58   Вызывает BehaviorSource->SetIsMouseLooking(true)
```

<a id="sym-1034175"></a>

## UViewportDollyInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportDollyInteraction.cpp, строка 62 · function

```
void UViewportDollyInteraction::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

AST · строки 62–70

```
64 Вызывает UViewportDragInteraction::OnDragEnd(InDragEndPos)
66 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
68   Вызывает BehaviorSource->SetIsMouseLooking(false)
```

<a id="sym-1034176"></a>

## UViewportDollyInteraction::OnDragDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportDollyInteraction.cpp, строка 72 · function

```
void UViewportDollyInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

AST · строки 72–84

```
74 Если (FEditorViewportClient* Client = GetEditorViewportClient())
76   Если (FViewportClientNavigationHelper* Helper = Client->GetViewportNavigationHelper())
78     Объявляет — const ULevelEditorViewportSettings* Settings = GetDefault<ULevelEditorViewportSettings>();
79     Объявляет — const float Direction = Settings->bInvertRightMouseDollyYAxis ? -1.0f : 1.0f;
81     Обновляет Helper->OrbitDelta.Z операцией += с (InMouseDeltaX + InMouseDeltaY * Direction)
```

<a id="sym-1034177"></a>

## UViewportDollyInteraction::GetBindings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportDollyInteraction.cpp, строка 86 · function

```
const UE::Editor::ViewportInteractions::FButtonBindings & UViewportDollyInteraction::GetBindings() const
```

Границы Ctags · строки 86–96

```
88 Если (FEditorViewportClient* Client = GetEditorViewportClient())
90   Если (Client->IsCameraLocked())
92     Возвращает CameraLockedBindings
95 Возвращает NormalBindings
```

<a id="sym-1034178"></a>

## UViewportDragInteraction::UViewportDragInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportDragInteraction.cpp, строка 8 · function

```
UViewportDragInteraction::UViewportDragInteraction()
```

AST · строки 8–23

```
10 Записывает в bIsDragging значение false
11 Объявляет — const FName UniqueName = MakeUniqueObjectName(GetTransientPackageAsObject(), UViewportClickDragBehavior::StaticClass(), *FString::Printf(TEXT("%s_Behavior"), *GetClass()->GetName()));
13 Объявляет — UViewportClickDragBehavior* ClickDragBehavior = NewObject<UViewportClickDragBehavior>(GetTransientPackageAsObject(), UniqueName);
14 Вызывает ClickDragBehavior->Initialize(this)
17 Вызывает ClickDragBehavior->SetAllowsCaptureStealing(true)
18 Вызывает ClickDragBehavior->SetUsesUnboundedCursor(true)
20 Записывает в ViewportClickDragBehavior значение ClickDragBehavior
22 Вызывает RegisterInputBehavior(ClickDragBehavior)
```

<a id="sym-1034179"></a>

## UViewportDragInteraction::CanBeginClickDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportDragInteraction.cpp, строка 25 · function

```
FInputRayHit UViewportDragInteraction::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

AST · строки 25–28

```
27 Возвращает CanBeActivated() ? FInputRayHit(TNumericLimits<double>::Max()) : FInputRayHit()
```

<a id="sym-1034180"></a>

## UViewportDragInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportDragInteraction.cpp, строка 30 · function

```
void UViewportDragInteraction::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

AST · строки 30–44

```
32 Если (!IsEnabled())
34   Записывает в bIsDragging значение false
35   Завершает вызов без значения
38 Записывает в bIsDragging значение true
40 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
42   Вызывает BehaviorSource->SetMouseCursorOverride(EMouseCursor::None)
```

<a id="sym-1034181"></a>

## UViewportDragInteraction::OnDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportDragInteraction.cpp, строка 46 · function

```
void UViewportDragInteraction::OnDrag(const FDragArgs & InDrag)
```

AST · строки 46–54

```
48 Если (!IsEnabled())
50   Завершает вызов без значения
53 Вызывает OnDragDelta(static_cast<float>(InDrag.ScreenDelta.X), static_cast<float>(InDrag.ScreenDelta.Y))
```

<a id="sym-1034182"></a>

## UViewportDragInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportDragInteraction.cpp, строка 56 · function

```
void UViewportDragInteraction::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

Выполняет присваивание bIsDragging из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в bIsDragging значение false
```

<a id="sym-1034183"></a>

## UViewportDragInteraction::OnEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportDragInteraction.cpp, строка 61 · function

```
void UViewportDragInteraction::OnEndCapture(EEndCaptureReason InReason)
```

AST · строки 61–67

```
63 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
65   Вызывает BehaviorSource->ClearMouseCursorOverride()
```

<a id="sym-1034184"></a>

## UViewportFOVInteraction::UViewportFOVInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportFOVInteraction.cpp, строка 9 · function

```
UViewportFOVInteraction::UViewportFOVInteraction()
```

AST · строки 9–67

```
11 Записывает в InteractionName значение UE::Editor::ViewportInteractions::FOV
12 Записывает в Groups значение { UE::Editor::ViewportInteractions::CameraFly }
18 Объявляет — UKeyInputBehavior* KeyInputBehavior = NewObject<UKeyInputBehavior>();
19 Вызывает KeyInputBehavior->Initialize(this, GetKeys())
20 Вызывает KeyInputBehavior->SetDefaultPriority(UE::Editor::ViewportInteractions::VIEWPORT_INTERACTIONS_DEFAULT_PRIORITY)
21 Записывает в KeyInputBehavior->bRequireAllKeys значение false
22 Записывает в KeyInputBehavior->ModifierCheckFunc значение [this](const FInputDeviceState& InputDeviceState) { if (FInputDeviceState::IsAltKeyDown(InputDeviceState) || FInputDeviceState::IsCtrlKeyDown(InputDeviceState) || FInputDeviceState::IsShiftKeyDown(InputDeviceState) || FInputDeviceState::IsCmdKeyDown(InputDeviceState)) { return false; } bool bResult = true; if (InputDeviceState.InputDevice == EInputDevices::Keyboard) { using namespace UE::Editor::ViewportInteractions; const FKey& ActiveKey = InputDeviceState.Keyboard.ActiveKey.Button; // These commands should only be capture if a mouse button is down (defaults are Z/C) if (CommandMatchesKey(FViewportNavigationCommands::Get().FovZoomOut, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().FovZoomIn, ActiveKey)) { bool bIsGizmoDragging = false; if (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource()) { bIsGizmoDragging = BehaviorSource->IsGizmoDragging(); } bResult = IsAnyMouseButtonDown() && !bIsGizmoDragging; // If a mouse button is down, but mouse hasn't been dragged yet, we need to tell the behavior source that
				// User is performing mouse look or at least camera movement. This also prevents regular clicks from performing their action on button release
				// e.g. we don't want a RMB release to summon a context menu after mouse looking if (bResult) { if (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource()) { BehaviorSource->SetIsMouseLooking(true); } } } } return bResult; }
64 Записывает в KeyInputBehaviorWeak значение KeyInputBehavior
66 Вызывает RegisterInputBehavior(KeyInputBehavior)
```

<a id="sym-1034185"></a>

## UViewportFOVInteraction::UViewportFOVInteraction::__anon3750ab930102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportFOVInteraction.cpp, строка 23 · function

```
UViewportFOVInteraction::UViewportFOVInteraction::__anon3750ab930102(const FInputDeviceState& InputDeviceState)
```

Лямбда AST · строки 23–63

```
22 Захват лямбды — [this]
24 Если (FInputDeviceState::IsAltKeyDown(InputDeviceState) || FInputDeviceState::IsCtrlKeyDown(InputDeviceState) || FInputDeviceState::IsShiftKeyDown(InputDeviceState) || FInputDeviceState::IsCmdKeyDown(InputDeviceState))
27   Возвращает false
30 Объявляет — bool bResult = true;
32 Если (InputDeviceState.InputDevice == EInputDevices::Keyboard)
34   Объявляет — using namespace UE::Editor::ViewportInteractions;
36   Объявляет — const FKey& ActiveKey = InputDeviceState.Keyboard.ActiveKey.Button;
39   Если (CommandMatchesKey(FViewportNavigationCommands::Get().FovZoomOut, ActiveKey) || CommandMatchesKey(FViewportNavigationCommands::Get().FovZoomIn, ActiveKey))
42     Объявляет — bool bIsGizmoDragging = false;
43     Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
45       Записывает в bIsGizmoDragging значение BehaviorSource->IsGizmoDragging()
48     Записывает в bResult значение IsAnyMouseButtonDown() && !bIsGizmoDragging
52     Если (bResult)
54       Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
56         Вызывает BehaviorSource->SetIsMouseLooking(true)
62 Возвращает bResult
```

<a id="sym-1034186"></a>

## UViewportFOVInteraction::BeginDestroy

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportFOVInteraction.cpp, строка 69 · function

```
void UViewportFOVInteraction::BeginDestroy()
```

AST · строки 69–77

```
71 Вызывает Super::BeginDestroy()
73 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
75   Вызывает BehaviorSource->OnMouseLookingStateChanged().RemoveAll(this)
```

<a id="sym-1034187"></a>

## UViewportFOVInteraction::OnKeyPressed

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportFOVInteraction.cpp, строка 79 · function

```
void UViewportFOVInteraction::OnKeyPressed(const FKey & InKeyID)
```

AST · строки 79–86

```
81 Если (IsEnabled())
83   Объявляет — constexpr bool bIsPressed = true;
84   Вызывает UpdateKeyState(InKeyID, bIsPressed)
```

<a id="sym-1034188"></a>

## UViewportFOVInteraction::OnKeyReleased

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportFOVInteraction.cpp, строка 88 · function

```
void UViewportFOVInteraction::OnKeyReleased(const FKey & InKeyID)
```

AST · строки 88–95

```
90 Если (IsEnabled())
92   Объявляет — constexpr bool bIsPressed = false;
93   Вызывает UpdateKeyState(InKeyID, bIsPressed)
```

<a id="sym-1034189"></a>

## UViewportFOVInteraction::OnForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportFOVInteraction.cpp, строка 97 · function

```
void UViewportFOVInteraction::OnForceEndCapture()
```

Передаёт управление ResetImpulse без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает ResetImpulse()
```

<a id="sym-1034190"></a>

## UViewportFOVInteraction::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportFOVInteraction.cpp, строка 102 · function

```
void UViewportFOVInteraction::Tick(float InDeltaTime) const
```

AST · строки 102–119

```
104 Если (const FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
106   Если (FViewportClientNavigationHelper* const NavigationHelper = EditorViewportClient->GetViewportNavigationHelper())
108     Если (ZoomOutInImpulse != 0)
110       Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
112         Вызывает BehaviorSource->SetCameraHasMoved(true)
115       Обновляет NavigationHelper->ImpulseDataDelta.ZoomOutInImpulse операцией += с ZoomOutInImpulse
```

<a id="sym-1034191"></a>

## UViewportFOVInteraction::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportFOVInteraction.cpp, строка 120 · function

```
void UViewportFOVInteraction::Initialize(UViewportInteractionsBehaviorSource * const InViewportInteractionsBehaviorSource)
```

AST · строки 120–128

```
122 Вызывает Super::Initialize(InViewportInteractionsBehaviorSource)
124 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
126   Вызывает BehaviorSource->OnMouseLookingStateChanged().AddUObject(this, &UViewportFOVInteraction::OnMouseLookingChanged)
```

<a id="sym-1034192"></a>

## UViewportFOVInteraction::UpdateKeyState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportFOVInteraction.cpp, строка 130 · function

```
void UViewportFOVInteraction::UpdateKeyState(const FKey & InKeyID,bool bInIsPressed)
```

AST · строки 130–144

```
132 Объявляет — using namespace UE::Editor::ViewportInteractions;
134 Если ((CommandMatchesKey(FViewportNavigationCommands::Get().FovZoomOut, InKeyID) && IsMouseLooking()) || InKeyID == EKeys::NumPadOne)
137   Записывает в ZoomOutInImpulse значение bInIsPressed ? 1.0f : 0.0f
139 Иначе
139   Если ((CommandMatchesKey(FViewportNavigationCommands::Get().FovZoomIn, InKeyID) && IsMouseLooking()) || InKeyID == EKeys::NumPadThree)
142     Записывает в ZoomOutInImpulse значение bInIsPressed ? -1.0f : 0.0f
```

<a id="sym-1034193"></a>

## UViewportFOVInteraction::GetKeys

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportFOVInteraction.cpp, строка 146 · function

```
TArray<FKey> UViewportFOVInteraction::GetKeys() const
```

AST · строки 146–165

```
148 Объявляет — TArray<FKey> Keys;
150 Цикл — for (int32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
152   Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex>(i);
154   Перебор — for (const TSharedPtr<FUICommandInfo>& Command : GetCommands())
156     Вызывает Keys.Add(Command->GetActiveChord(ChordIndex)->Key)
161 Вызывает Keys.Append({ EKeys::Add, EKeys::Subtract })
162 Вызывает Keys.Append(GetNumpadKeys())
164 Возвращает Keys
```

<a id="sym-1034194"></a>

## UViewportFOVInteraction::GetNumpadKeys

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportFOVInteraction.cpp, строка 167 · function

```
TArray<FKey> UViewportFOVInteraction::GetNumpadKeys() const
```

AST · строки 167–171

```
170 Возвращает { EKeys::NumPadOne, EKeys::NumPadThree }
```

<a id="sym-1034195"></a>

## UViewportFOVInteraction::OnCommandChordChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportFOVInteraction.cpp, строка 173 · function

```
void UViewportFOVInteraction::OnCommandChordChanged()
```

AST · строки 173–179

```
175 Если (TStrongObjectPtr<UKeyInputBehavior> KeyInputBehaviorPinned = KeyInputBehaviorWeak.Pin())
177   Вызывает KeyInputBehaviorPinned->Initialize(this, GetKeys())
```

<a id="sym-1034196"></a>

## UViewportFOVInteraction::GetCommands

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportFOVInteraction.cpp, строка 181 · function

```
TArray<TSharedPtr<FUICommandInfo>> UViewportFOVInteraction::GetCommands() const
```

AST · строки 181–189

```
183 Если (FViewportNavigationCommands::IsRegistered())
185   Возвращает { FViewportNavigationCommands::Get().FovZoomOut, FViewportNavigationCommands::Get().FovZoomIn }
188 Возвращает {}
```

<a id="sym-1034197"></a>

## UViewportFOVInteraction::OnMouseLookingChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportFOVInteraction.cpp, строка 191 · function

```
void UViewportFOVInteraction::OnMouseLookingChanged(bool bInIsMouseLooking)
```

Передаёт управление ResetImpulse без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает ResetImpulse()
```

<a id="sym-1034198"></a>

## UViewportFOVInteraction::ResetImpulse

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportFOVInteraction.cpp, строка 196 · function

```
void UViewportFOVInteraction::ResetImpulse()
```

Выполняет присваивание ZoomOutInImpulse из 0.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 196–199

```
198 Записывает в ZoomOutInImpulse значение 0.0f
```

<a id="sym-1034199"></a>

## UViewportInteraction::UViewportInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 10 · function

```
UViewportInteraction::UViewportInteraction()
```

AST · строки 10–16

```
13 Записывает в OnChordChangedDelegateHandle значение FInputBindingManager::Get().RegisterUserDefinedChordChanged( FOnUserDefinedChordChanged::FDelegate::CreateUObject(this, &UViewportInteraction::OnUserDefinedChordChanged) )
```

<a id="sym-1034200"></a>

## UViewportInteraction::IsShiftDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 18 · function

```
bool UViewportInteraction::IsShiftDown() const
```

AST · строки 18–26

```
20 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
22   Возвращает BehaviorSource->IsShiftDown()
25 Возвращает false
```

<a id="sym-1034201"></a>

## UViewportInteraction::IsAltDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 28 · function

```
bool UViewportInteraction::IsAltDown() const
```

AST · строки 28–36

```
30 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
32   Возвращает BehaviorSource->IsAltDown()
35 Возвращает false
```

<a id="sym-1034202"></a>

## UViewportInteraction::IsCtrlDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 38 · function

```
bool UViewportInteraction::IsCtrlDown() const
```

AST · строки 38–46

```
40 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
42   Возвращает BehaviorSource->IsCtrlDown()
45 Возвращает false
```

<a id="sym-1034203"></a>

## UViewportInteraction::IsLeftMouseButtonDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 48 · function

```
bool UViewportInteraction::IsLeftMouseButtonDown() const
```

AST · строки 48–56

```
50 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
52   Возвращает BehaviorSource->IsLeftMouseButtonDown()
55 Возвращает false
```

<a id="sym-1034204"></a>

## UViewportInteraction::IsMiddleMouseButtonDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 58 · function

```
bool UViewportInteraction::IsMiddleMouseButtonDown() const
```

AST · строки 58–66

```
60 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
62   Возвращает BehaviorSource->IsMiddleMouseButtonDown()
65 Возвращает false
```

<a id="sym-1034205"></a>

## UViewportInteraction::IsRightMouseButtonDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 68 · function

```
bool UViewportInteraction::IsRightMouseButtonDown() const
```

AST · строки 68–76

```
70 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
72   Возвращает BehaviorSource->IsRightMouseButtonDown()
75 Возвращает false
```

<a id="sym-1034206"></a>

## UViewportInteraction::IsAnyMouseButtonDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 78 · function

```
bool UViewportInteraction::IsAnyMouseButtonDown() const
```

AST · строки 78–81

```
80 Возвращает IsLeftMouseButtonDown() || IsMiddleMouseButtonDown() || IsRightMouseButtonDown()
```

<a id="sym-1034207"></a>

## UViewportInteraction::IsMouseLooking

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 83 · function

```
bool UViewportInteraction::IsMouseLooking() const
```

AST · строки 83–91

```
85 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
87   Возвращает BehaviorSource->IsMouseLooking()
90 Возвращает false
```

<a id="sym-1034208"></a>

## UViewportInteraction::SetEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 93 · function

```
void UViewportInteraction::SetEnabled(bool bInEnabled)
```

Выполняет присваивание bEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в bEnabled значение bInEnabled
```

<a id="sym-1034209"></a>

## UViewportInteraction::IsEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 98 · function

```
bool UViewportInteraction::IsEnabled() const
```

AST · строки 98–101

```
100 Возвращает bEnabled
```

<a id="sym-1034210"></a>

## UViewportInteraction::GetInteractionName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 103 · function

```
FName UViewportInteraction::GetInteractionName() const
```

AST · строки 103–106

```
105 Возвращает InteractionName.IsNone() ? StaticClass()->GetFName() : InteractionName
```

<a id="sym-1034211"></a>

## UViewportInteraction::GetInteractionGroups

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 108 · function

```
const TArray<FName> & UViewportInteraction::GetInteractionGroups() const
```

Границы Ctags · строки 108–111

```
110 Возвращает Groups
```

<a id="sym-1034212"></a>

## UViewportInteraction::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 113 · function

```
void UViewportInteraction::Initialize(UViewportInteractionsBehaviorSource * const InViewportInteractionsBehaviorSource)
```

AST · строки 113–118

```
115 Записывает в ViewportInteractionsBehaviorSource значение InViewportInteractionsBehaviorSource
117 Вызывает SetEnabled(true)
```

<a id="sym-1034213"></a>

## UViewportInteraction::GetViewportInteractionsBehaviorSource

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 120 · function

```
UViewportInteractionsBehaviorSource * UViewportInteraction::GetViewportInteractionsBehaviorSource() const
```

AST · строки 120–128

```
122 Если (TStrongObjectPtr<UViewportInteractionsBehaviorSource> BehaviorSource = ViewportInteractionsBehaviorSource.Pin())
124   Возвращает BehaviorSource.Get()
127 Возвращает nullptr
```

<a id="sym-1034214"></a>

## UViewportInteraction::BeginDestroy

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 130 · function

```
void UViewportInteraction::BeginDestroy()
```

AST · строки 130–138

```
132 Вызывает Super::BeginDestroy()
134 Если (OnChordChangedDelegateHandle.IsValid())
136   Вызывает FInputBindingManager::Get().UnregisterUserDefinedChordChanged(OnChordChangedDelegateHandle)
```

<a id="sym-1034215"></a>

## UViewportInteraction::GetModeTools

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 140 · function

```
FEditorModeTools * UViewportInteraction::GetModeTools() const
```

AST · строки 140–148

```
142 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
144   Возвращает BehaviorSource->GetModeTools()
147 Возвращает nullptr
```

<a id="sym-1034216"></a>

## UViewportInteraction::GetEditorViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 150 · function

```
FEditorViewportClient * UViewportInteraction::GetEditorViewportClient() const
```

AST · строки 150–158

```
152 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
154   Возвращает BehaviorSource->GetEditorViewportClient()
157 Возвращает nullptr
```

<a id="sym-1034217"></a>

## UViewportInteraction::SetMouseCursorOverride

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 160 · function

```
void UViewportInteraction::SetMouseCursorOverride(EMouseCursor::Type InMouseCursor)
```

AST · строки 160–166

```
162 Если (UViewportInteractionsBehaviorSource* Source = GetViewportInteractionsBehaviorSource())
164   Вызывает Source->SetMouseCursorOverride(InMouseCursor)
```

<a id="sym-1034218"></a>

## UViewportInteraction::ClearMouseCursorOverride

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 168 · function

```
void UViewportInteraction::ClearMouseCursorOverride()
```

AST · строки 168–174

```
170 Если (UViewportInteractionsBehaviorSource* Source = GetViewportInteractionsBehaviorSource())
172   Вызывает Source->ClearMouseCursorOverride()
```

<a id="sym-1034219"></a>

## UViewportInteraction::OnUserDefinedChordChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 176 · function

```
void UViewportInteraction::OnUserDefinedChordChanged(const FUICommandInfo & InCommandInfo)
```

AST · строки 176–190

```
178 Перебор — for (const TSharedPtr<FUICommandInfo>& Command : GetCommands())
180   Если (Command.IsValid())
183     Если (Command->GetBindingContext() == InCommandInfo.GetBindingContext() && Command->GetCommandName() == InCommandInfo.GetCommandName())
186       Вызывает OnCommandChordChanged()
```

<a id="sym-1034220"></a>

## UViewportInteraction::RegisterInputBehavior

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 192 · function

```
void UViewportInteraction::RegisterInputBehavior(UInputBehavior * InBehavior)
```

Передаёт управление InputBehaviors.AddUnique с аргументами InBehavior. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает InputBehaviors.AddUnique(InBehavior)
```

<a id="sym-1034221"></a>

## UViewportInteraction::RegisterInputBehaviors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 197 · function

```
void UViewportInteraction::RegisterInputBehaviors(TArray<UInputBehavior * > InBehaviors)
```

AST · строки 197–203

```
199 Перебор — for (UInputBehavior* InputBehavior : InBehaviors)
201   Вызывает RegisterInputBehavior(InputBehavior)
```

<a id="sym-1034222"></a>

## UViewportInteraction::IsCurrentModeSupported

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteraction.cpp, строка 205 · function

```
bool UViewportInteraction::IsCurrentModeSupported(const FEditorModeTools * InModeTools) const
```

AST · строки 205–219

```
207 Если (InModeTools)
209   Перебор — for (const FEditorModeID UnsupportedMode : GetUnsupportedModes())
211     Если (InModeTools->IsModeActive(UnsupportedMode))
213       Возвращает false
218 Возвращает true
```

<a id="sym-1034223"></a>

## UE::Editor::ViewportInteractions::__anona29965fc0102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 28 · function

```
UE::Editor::ViewportInteractions::__anona29965fc0102(const IConsoleVariable* InVariable)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — []
29 Вызывает ToggleEditorViewportInteractions(UseITFViewportInteractions == 1)
```

<a id="sym-1034224"></a>

## UE::Editor::ViewportInteractions::__anona29965fc0202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 42 · function

```
UE::Editor::ViewportInteractions::__anona29965fc0202(const IConsoleVariable* InVariable)
```

Лямбда AST · строки 42–43

```
41 Захват лямбды — []
42 Пустое тело функции.
```

<a id="sym-1034225"></a>

## UE::Editor::ViewportInteractions::UseEditorViewportInteractions

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 56 · function

```
bool UE::Editor::ViewportInteractions::UseEditorViewportInteractions()
```

Результат определяет оператор == для левого операнда UseITFViewportInteractions и правого операнда 1.

AST · строки 56–59

```
58 Возвращает UseITFViewportInteractions == 1
```

<a id="sym-1034226"></a>

## UE::Editor::ViewportInteractions::IsVerbose

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 61 · function

```
bool UE::Editor::ViewportInteractions::IsVerbose()
```

Результат определяет оператор == для левого операнда VerboseITFViewportInteractions и правого операнда 1.

AST · строки 61–64

```
63 Возвращает VerboseITFViewportInteractions == 1
```

<a id="sym-1034227"></a>

## UE::Editor::ViewportInteractions::ToggleEditorViewportInteractions

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 66 · function

```
void UE::Editor::ViewportInteractions::ToggleEditorViewportInteractions(bool bInEnable)
```

AST · строки 66–77

```
68 Записывает в UseITFViewportInteractions значение bInEnable
69 Если (UseITFViewportInteractions)
71   Вызывает OnEditorViewportInteractionsActivated().Broadcast()
73 Иначе
75   Вызывает OnEditorViewportInteractionsDeactivated().Broadcast()
```

<a id="sym-1034228"></a>

## UE::Editor::ViewportInteractions::OnEditorViewportInteractionsActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 79 · function

```
FOnEditorViewportInteractionsToggleDelegate & UE::Editor::ViewportInteractions::OnEditorViewportInteractionsActivated()
```

Границы Ctags · строки 79–83

```
81 Объявляет — static FOnEditorViewportInteractionsToggleDelegate OnViewportInteractionsActivated;
82 Возвращает OnViewportInteractionsActivated
```

<a id="sym-1034229"></a>

## UE::Editor::ViewportInteractions::OnEditorViewportInteractionsDeactivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 85 · function

```
FOnEditorViewportInteractionsToggleDelegate & UE::Editor::ViewportInteractions::OnEditorViewportInteractionsDeactivated()
```

Границы Ctags · строки 85–89

```
87 Объявляет — static FOnEditorViewportInteractionsToggleDelegate OnViewportInteractionsDeactivated;
88 Возвращает OnViewportInteractionsDeactivated
```

<a id="sym-1034230"></a>

## UE::Editor::ViewportInteractions::CommandMatchesKey

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 91 · function

```
bool UE::Editor::ViewportInteractions::CommandMatchesKey(const TSharedPtr<FUICommandInfo> & InCommandInfo,const FKey & InKeyID)
```

AST · строки 91–103

```
93 Цикл — for (int32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
95   Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex>(i);
96   Если (InCommandInfo->GetActiveChord(ChordIndex)->Key == InKeyID)
98     Возвращает true
102 Возвращает false
```

<a id="sym-1034231"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 109 · function

```
DEFINE_LOG_CATEGORY(LogITFViewportInteractions)
```

Границы Ctags · строки 109–128

```
113 Если (InViewportClient)
115   Если (FEditorModeTools* ModeTools = InViewportClient->GetModeTools())
117     Если (const UModeManagerInteractiveToolsContext* const InteractiveToolsContext = ModeTools->GetInteractiveToolsContext())
119       Если (const UContextObjectStore* const ContextObjectStore = InteractiveToolsContext->ContextObjectStore)
121         Возвращает ContextObjectStore->FindContext<UToolsContextCursorAPI>()
127 Возвращает nullptr
```

<a id="sym-1034232"></a>

## UViewportInteractionsBehaviorSource::OnUpdateModifierState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 130 · function

```
void UViewportInteractionsBehaviorSource::OnUpdateModifierState(int InModifierID,bool bInIsOn)
```

AST · строки 130–156

```
132 Если (InModifierID == UE::Editor::ViewportInteractions::ShiftKeyMod)
134   Вызывает SetShiftKeyState(bInIsOn)
136 Иначе
136   Если (InModifierID == UE::Editor::ViewportInteractions::CtrlKeyMod)
138     Вызывает SetCtrlKeyState(bInIsOn)
140   Иначе
140     Если (InModifierID == UE::Editor::ViewportInteractions::AltKeyMod)
142       Вызывает SetAltKeyState(bInIsOn)
144     Иначе
144       Если (InModifierID == UE::Editor::ViewportInteractions::LeftMouseButtonMod)
146         Записывает в bIsLeftMouseButtonDown значение bInIsOn
148       Иначе
148         Если (InModifierID == UE::Editor::ViewportInteractions::MiddleMouseButtonMod)
150           Записывает в bIsMiddleMouseButtonDown значение bInIsOn
152         Иначе
152           Если (InModifierID == UE::Editor::ViewportInteractions::RightMouseButtonMod)
154             Записывает в bIsRightMouseButtonDown значение bInIsOn
```

<a id="sym-1034233"></a>

## UViewportInteractionsBehaviorSource::OnForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 158 · function

```
void UViewportInteractionsBehaviorSource::OnForceEndCapture()
```

AST · строки 158–173

```
161 Если (!FApp::HasFocus())
163   Вызывает SetShiftKeyState(false)
164   Вызывает SetCtrlKeyState(false)
165   Вызывает SetAltKeyState(false)
168 Записывает в bIsLeftMouseButtonDown значение false
169 Записывает в bIsMiddleMouseButtonDown значение false
170 Записывает в bIsRightMouseButtonDown значение false
172 Вызывает SetIsMouseLooking(false)
```

<a id="sym-1034234"></a>

## UViewportInteractionsBehaviorSource::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 175 · function

```
void UViewportInteractionsBehaviorSource::Initialize(UEditorInteractiveToolsContext * InInteractiveToolsContext)
```

AST · строки 175–232

```
177 Если (!InInteractiveToolsContext)
179   Завершает вызов без значения
182 Записывает в EditorInteractiveToolsContextWeak значение InInteractiveToolsContext
184 Записывает в BehaviorSet значение NewObject<UInputBehaviorSet>()
188 Объявляет — UKeyAsModifierInputBehavior* KeyAsModifierInputBehavior = NewObject<UKeyAsModifierInputBehavior>();
189 Вызывает KeyAsModifierInputBehavior->Initialize( this, UE::Editor::ViewportInteractions::ShiftKeyMod, FInputDeviceState::IsShiftKeyDown )
192 Вызывает KeyAsModifierInputBehavior->Initialize( this, UE::Editor::ViewportInteractions::CtrlKeyMod, FInputDeviceState::IsCtrlKeyDown )
195 Вызывает KeyAsModifierInputBehavior->Initialize( this, UE::Editor::ViewportInteractions::AltKeyMod, FInputDeviceState::IsAltKeyDown )
198 Вызывает KeyAsModifierInputBehavior->SetDefaultPriority(UE::Editor::ViewportInteractions::MODIFIERS_PRIORITY)
199 Вызывает CoreBehaviors.Add(KeyAsModifierInputBehavior)
201 Объявляет — UMouseButtonAsModifierInputBehavior* MouseButtonAsModifierInputBehavior = NewObject<UMouseButtonAsModifierInputBehavior>();
203 Вызывает MouseButtonAsModifierInputBehavior->Initialize( this, UE::Editor::ViewportInteractions::LeftMouseButtonMod, [](const FInputDeviceState& InputState) { return InputState.Mouse.Left.bDown || InputState.Mouse.Left.bPressed; } )
211 Вызывает MouseButtonAsModifierInputBehavior->Initialize( this, UE::Editor::ViewportInteractions::MiddleMouseButtonMod, [](const FInputDeviceState& InputState) { return InputState.Mouse.Middle.bDown || InputState.Mouse.Middle.bPressed; } )
219 Вызывает MouseButtonAsModifierInputBehavior->Initialize( this, UE::Editor::ViewportInteractions::RightMouseButtonMod, [](const FInputDeviceState& InputState) { return InputState.Mouse.Right.bDown || InputState.Mouse.Right.bPressed; } )
227 Вызывает MouseButtonAsModifierInputBehavior->SetDefaultPriority(UE::Editor::ViewportInteractions::MODIFIERS_PRIORITY)
228 Вызывает CoreBehaviors.Add(MouseButtonAsModifierInputBehavior)
231 Вызывает Reset()
```

<a id="sym-1034235"></a>

## UViewportInteractionsBehaviorSource::Initialize::__anona29965fc0302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 207 · function

```
UViewportInteractionsBehaviorSource::Initialize::__anona29965fc0302(const FInputDeviceState& InputState)
```

Лямбда AST · строки 207–209

```
206 Захват лямбды — []
208 Возвращает InputState.Mouse.Left.bDown || InputState.Mouse.Left.bPressed
```

<a id="sym-1034236"></a>

## UViewportInteractionsBehaviorSource::Initialize::__anona29965fc0402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 215 · function

```
UViewportInteractionsBehaviorSource::Initialize::__anona29965fc0402(const FInputDeviceState& InputState)
```

Лямбда AST · строки 215–217

```
214 Захват лямбды — []
216 Возвращает InputState.Mouse.Middle.bDown || InputState.Mouse.Middle.bPressed
```

<a id="sym-1034237"></a>

## UViewportInteractionsBehaviorSource::Initialize::__anona29965fc0502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 223 · function

```
UViewportInteractionsBehaviorSource::Initialize::__anona29965fc0502(const FInputDeviceState& InputState)
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — []
224 Возвращает InputState.Mouse.Right.bDown || InputState.Mouse.Right.bPressed
```

<a id="sym-1034238"></a>

## UViewportInteractionsBehaviorSource::RegisterBehaviorSources

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 234 · function

```
void UViewportInteractionsBehaviorSource::RegisterBehaviorSources()
```

AST · строки 234–281

```
236 Вызывает DeregisterBehaviorSources()
238 Если (const UEditorInteractiveToolsContext* InteractiveToolsContext = EditorInteractiveToolsContextWeak.Get())
240   Если (UInputRouter* InputRouter = InteractiveToolsContext->InputRouter)
242     Вызывает InputRouter->RegisterSource(this)
247   Если (UInteractiveToolManager* ToolManager = InteractiveToolsContext->ToolManager)
250     Если (UInteractiveGizmoManager* PairedGizmoManager = ToolManager->GetPairedGizmoManager())
252       Объявляет — const TArray<UInteractiveGizmo*> Gizmos = PairedGizmoManager->FindAllGizmosOfType("EditorTransformGizmoBuilder");
255       Если (!Gizmos.IsEmpty())
257         Записывает в TransformGizmo значение Cast<UEditorTransformGizmo>(Gizmos[0])
258         Вызывает RegisterProxyDelegates()
263     Если (!TransformGizmo)
267       Если (UContextObjectStore* ContextStore = ToolManager->GetContextObjectStore())
269         Если (UEditorTransformGizmoContextObject* ContextObject = ContextStore->FindContext<UEditorTransformGizmoContextObject>())
272           Вызывает ContextObject->OnGizmoCreatedDelegate().AddUObject( this, &UViewportInteractionsBehaviorSource::OnGizmoCreatedDelegate )
```

<a id="sym-1034239"></a>

## UViewportInteractionsBehaviorSource::DeregisterBehaviorSources

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 283 · function

```
void UViewportInteractionsBehaviorSource::DeregisterBehaviorSources()
```

AST · строки 283–294

```
285 Если (const UEditorInteractiveToolsContext* InteractiveToolsContext = EditorInteractiveToolsContextWeak.Get())
287   Если (UInputRouter* InputRouter = InteractiveToolsContext->InputRouter)
289     Вызывает InputRouter->DeregisterSource(this)
292   Вызывает DeregisterProxyDelegates()
```

<a id="sym-1034240"></a>

## UViewportInteractionsBehaviorSource::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 296 · function

```
void UViewportInteractionsBehaviorSource::Tick(float InDeltaTime)
```

AST · строки 296–319

```
298 Перебор — for (const TPair<FName, TObjectPtr<UViewportInteraction>>& Pair : ViewportInteractions)
300   Если (UViewportInteraction* Interaction = Pair.Value)
302     Вызывает Interaction->Tick(InDeltaTime)
306 Если (CursorOverride != LastCursorOverride)
308   Если (LastCursorOverride.Get(EMouseCursor::Default) == EMouseCursor::None)
310     Вызывает RestoreCursorPosition()
312   Иначе
312     Если (CursorOverride.Get(EMouseCursor::Default) == EMouseCursor::None)
314       Вызывает CacheCursorPosition()
317   Записывает в LastCursorOverride значение CursorOverride
```

<a id="sym-1034241"></a>

## UViewportInteractionsBehaviorSource::RenderTools

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 321 · function

```
void UViewportInteractionsBehaviorSource::RenderTools(IToolsContextRenderAPI * InRenderAPI) const
```

AST · строки 321–330

```
323 Перебор — for (const TPair<FName, TObjectPtr<UViewportInteraction>>& Pair : ViewportInteractions)
325   Если (UViewportInteraction* Interaction = Pair.Value)
327     Вызывает Interaction->Render(InRenderAPI)
```

<a id="sym-1034242"></a>

## UViewportInteractionsBehaviorSource::DrawTools

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 332 · function

```
void UViewportInteractionsBehaviorSource::DrawTools(FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI) const
```

AST · строки 332–341

```
334 Перебор — for (const TPair<FName, TObjectPtr<UViewportInteraction>>& Pair : ViewportInteractions)
336   Если (UViewportInteraction* Interaction = Pair.Value)
338     Вызывает Interaction->Draw(InCanvas, InRenderAPI)
```

<a id="sym-1034243"></a>

## UViewportInteractionsBehaviorSource::AddInteractions

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 343 · function

```
void UViewportInteractionsBehaviorSource::AddInteractions(const TArray<const UClass * > & InInteractions,bool bInReregister)
```

AST · строки 343–355

```
345 Перебор — for (const UClass* InteractionClass : InInteractions)
347   Вызывает AddInteraction(InteractionClass)
350 Если (bInReregister)
353   Вызывает RegisterBehaviorSources()
```

<a id="sym-1034244"></a>

## UViewportInteractionsBehaviorSource::AddInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 357 · function

```
UViewportInteraction * UViewportInteractionsBehaviorSource::AddInteraction(const UClass * InInteractionClass,bool bInReregister)
```

AST · строки 357–414

```
359 Если (!BehaviorSet && EditorInteractiveToolsContextWeak.IsValid())
361   Вызывает Initialize(EditorInteractiveToolsContextWeak.Get())
366 Объявляет — const UViewportInteraction* DefaultInteraction = GetDefault<UViewportInteraction>(InInteractionClass);
368 Если (ViewportInteractions.Contains(DefaultInteraction->GetInteractionName()))
370   Вызывает UE_LOGF(LogITFViewportInteractions, Warning, "Interaction named \"%ls\" has already been added.", *DefaultInteraction->GetInteractionName().ToString())
371   Возвращает nullptr
374 Если (const FEditorModeTools* ModeTools = GetModeTools())
376   Если (!DefaultInteraction->IsCurrentModeSupported(ModeTools))
379     Возвращает nullptr
383 Если (UnsupportedInteractions.Contains(DefaultInteraction->GetInteractionName()))
385   Возвращает nullptr
389 Объявляет — UViewportInteraction* Interaction = NewObject<UViewportInteraction>(GetTransientPackage(), InInteractionClass);
391 Вызывает Interaction->Initialize(this)
393 Вызывает UE_LOGF(LogITFViewportInteractions, Verbose, "Initializing Viewport Interaction \"%ls\"", *InInteractionClass->GetName())
394 Вызывает ViewportInteractions.Add(Interaction->GetInteractionName(), Interaction)
396 Перебор — for (const FName& GroupName : Interaction->GetInteractionGroups())
398   Объявляет — FViewportInteractionGroup& Group = ViewportInteractionGroups.FindOrAdd(GroupName);
399   Вызывает Group.Interactions.Add(Interaction)
402 Перебор — for (UInputBehavior* const InputBehavior : Interaction->GetInputBehaviors())
404   Вызывает BehaviorSet->Add(InputBehavior, Interaction)
407 Если (bInReregister)
410   Вызывает RegisterBehaviorSources()
413 Возвращает Interaction
```

<a id="sym-1034245"></a>

## UViewportInteractionsBehaviorSource::FindInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 416 · function

```
UViewportInteraction * UViewportInteractionsBehaviorSource::FindInteraction(const UClass * InInteractionClass) const
```

AST · строки 416–426

```
418 Перебор — for (const TPair<FName, TObjectPtr<UViewportInteraction>>& Pair : ViewportInteractions)
420   Если (Pair.Value->IsA(InInteractionClass))
422     Возвращает Pair.Value
425 Возвращает nullptr
```

<a id="sym-1034246"></a>

## UViewportInteractionsBehaviorSource::FindInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 428 · function

```
UViewportInteraction * UViewportInteractionsBehaviorSource::FindInteraction(const FName & InName) const
```

Возвращает результат ViewportInteractions.FindRef с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает ViewportInteractions.FindRef(InName)
```

<a id="sym-1034247"></a>

## UViewportInteractionsBehaviorSource::IsAnyInteractionInGroupEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 433 · function

```
bool UViewportInteractionsBehaviorSource::IsAnyInteractionInGroupEnabled(const FName & InName) const
```

AST · строки 433–446

```
435 Если (const FViewportInteractionGroup* Group = ViewportInteractionGroups.Find(InName))
437   Перебор — for (const UViewportInteraction* Interaction : Group->Interactions)
439     Если (Interaction->IsEnabled())
441       Возвращает true
445 Возвращает false
```

<a id="sym-1034248"></a>

## UViewportInteractionsBehaviorSource::IsAnyInteractionInGroupActive

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 448 · function

```
bool UViewportInteractionsBehaviorSource::IsAnyInteractionInGroupActive(const FName & InName) const
```

AST · строки 448–461

```
450 Если (const FViewportInteractionGroup* Group = ViewportInteractionGroups.Find(InName))
452   Перебор — for (const UViewportInteraction* Interaction : Group->Interactions)
454     Если (Interaction->IsActive())
456       Возвращает true
460 Возвращает false
```

<a id="sym-1034249"></a>

## UViewportInteractionsBehaviorSource::RemoveInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 463 · function

```
void UViewportInteractionsBehaviorSource::RemoveInteraction(const FName InInteractionName,bool bInReregister)
```

AST · строки 463–489

```
465 Если (UViewportInteraction* Interaction = ViewportInteractions.FindRef(InInteractionName))
467   Вызывает UE_LOGF(LogITFViewportInteractions, Verbose, "Removing Viewport Interaction \"%ls\"", *Interaction->GetInteractionName().ToString())
469   Вызывает ViewportInteractions.Remove(Interaction->GetInteractionName())
471   Перебор — for (const FName& GroupName : Interaction->GetInteractionGroups())
473     Если (FViewportInteractionGroup* Group = ViewportInteractionGroups.Find(GroupName))
475       Вызывает Group->Interactions.Remove(Interaction)
479   Вызывает Interaction->Shutdown()
481   Вызывает BehaviorSet->RemoveBySource(Interaction)
483   Если (bInReregister)
486     Вызывает RegisterBehaviorSources()
```

<a id="sym-1034250"></a>

## UViewportInteractionsBehaviorSource::Reset

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 491 · function

```
void UViewportInteractionsBehaviorSource::Reset()
```

AST · строки 491–514

```
493 Вызывает DeregisterProxyDelegates()
494 Вызывает DeregisterBehaviorSources()
495 Вызывает BehaviorSet->RemoveAll()
499 Перебор — for (const TTuple<FName, TObjectPtr<UViewportInteraction>>& Pair : ViewportInteractions)
501   Если (UViewportInteraction* const Interaction = Pair.Value)
503     Вызывает Interaction->Shutdown()
507 Вызывает ViewportInteractions.Reset()
508 Вызывает ViewportInteractionGroups.Reset()
510 Перебор — for (const TObjectPtr<UInputBehavior>& Behavior : CoreBehaviors)
512   Вызывает BehaviorSet->Add(Behavior.Get(), this)
```

<a id="sym-1034251"></a>

## UViewportInteractionsBehaviorSource::SetMouseCursorOverride

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 516 · function

```
void UViewportInteractionsBehaviorSource::SetMouseCursorOverride(EMouseCursor::Type InMouseCursor)
```

AST · строки 516–526

```
518 Если (!CursorOverride.IsSet() || CursorOverride.GetValue() != InMouseCursor)
520   Если (UToolsContextCursorAPI* CursorAPI = GetCursorAPI())
522     Вызывает CursorAPI->SetCursorOverride(InMouseCursor)
523     Записывает в CursorOverride значение InMouseCursor
```

<a id="sym-1034252"></a>

## UViewportInteractionsBehaviorSource::ClearMouseCursorOverride

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 528 · function

```
void UViewportInteractionsBehaviorSource::ClearMouseCursorOverride()
```

AST · строки 528–535

```
530 Если (UToolsContextCursorAPI* CursorAPI = GetCursorAPI())
532   Вызывает CursorAPI->ClearCursorOverride()
533   Вызывает CursorOverride.Reset()
```

<a id="sym-1034253"></a>

## UViewportInteractionsBehaviorSource::GetCursorAPI

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 537 · function

```
UToolsContextCursorAPI * UViewportInteractionsBehaviorSource::GetCursorAPI()
```

AST · строки 537–557

```
539 Если (UToolsContextCursorAPI* CachedValue = WeakCursorAPI.Get())
541   Возвращает CachedValue
544 Если (const UEditorInteractiveToolsContext* Context = EditorInteractiveToolsContextWeak.Get())
546   Если (const UContextObjectStore* const ContextObjectStore = Context->ContextObjectStore)
548     Если (UToolsContextCursorAPI* FoundApi = ContextObjectStore->FindContext<UToolsContextCursorAPI>())
550       Записывает в WeakCursorAPI значение FoundApi
551       Возвращает FoundApi
556 Возвращает nullptr
```

<a id="sym-1034254"></a>

## UViewportInteractionsBehaviorSource::CacheCursorPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 559 · function

```
void UViewportInteractionsBehaviorSource::CacheCursorPosition()
```

AST · строки 559–568

```
561 Если (const FEditorViewportClient* EditorViewportClient = GetEditorViewportClient())
563   Записывает в HiddenCursorPosition значение FIntPoint( EditorViewportClient->Viewport->GetMouseX(), EditorViewportClient->Viewport->GetMouseY() )
```

<a id="sym-1034255"></a>

## UViewportInteractionsBehaviorSource::RestoreCursorPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 570 · function

```
void UViewportInteractionsBehaviorSource::RestoreCursorPosition()
```

AST · строки 570–606

```
572 Если (!HiddenCursorPosition.IsSet())
574   Завершает вызов без значения
577 Если (FEditorViewportClient* EditorViewportClient = GetEditorViewportClient())
579   Объявляет — const FIntPoint CursorPosition = HiddenCursorPosition.GetValue();
581   Выбор ветви — switch (UE::Editor::ViewportInteractions::CVarMouseRestoration.GetValueOnAnyThread())
583     Ветка 1
584       Вызывает EditorViewportClient->Viewport->SetMouse(CursorPosition.X, CursorPosition.Y)
585       Выходит из ближайшего цикла или switch — break;
586     Ветка 2
588       Объявляет — FIntPoint CurrentMousePosition;
589       Вызывает EditorViewportClient->Viewport->GetMousePos(CurrentMousePosition)
591       Объявляет — const FIntPoint Size = EditorViewportClient->Viewport->GetSizeXY();
593       Если (CurrentMousePosition.X < 0 || CurrentMousePosition.X > Size.X || CurrentMousePosition.Y < 0 || CurrentMousePosition.Y > Size.Y)
596         Вызывает EditorViewportClient->Viewport->SetMouse(CursorPosition.X, CursorPosition.Y)
598       Выходит из ближайшего цикла или switch — break;
600     Ветка default
601       Выходит из ближайшего цикла или switch — break;
605 Вызывает HiddenCursorPosition.Reset()
```

<a id="sym-1034256"></a>

## UViewportInteractionsBehaviorSource::IsMouseLooking

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 608 · function

```
bool UViewportInteractionsBehaviorSource::IsMouseLooking() const
```

AST · строки 608–621

```
610 Если (FSlateApplication::Get().IsUsingTrackpad())
612   Возвращает true
615 Если (FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
617   Возвращает EditorViewportClient->GetViewportNavigationHelper()->bIsMouseLooking
620 Возвращает false
```

<a id="sym-1034257"></a>

## UViewportInteractionsBehaviorSource::SetIsMouseLooking

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 623 · function

```
void UViewportInteractionsBehaviorSource::SetIsMouseLooking(bool bInIsLooking)
```

AST · строки 623–644

```
625 Если (FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
627   Если (bInIsLooking)
629     Если (CursorOverride.IsSet())
631       Вызывает SetMouseCursorOverride(CursorOverride.GetValue())
634   Иначе
636     Записывает в bCameraHasMoved значение false
637     Вызывает ClearMouseCursorOverride()
640   Записывает в EditorViewportClient->GetViewportNavigationHelper()->bIsMouseLooking значение bInIsLooking
643 Вызывает OnMouseLookingStateChanged().Broadcast(bInIsLooking)
```

<a id="sym-1034258"></a>

## UViewportInteractionsBehaviorSource::SetCameraHasMoved

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 646 · function

```
void UViewportInteractionsBehaviorSource::SetCameraHasMoved(bool bInHasMoved)
```

Выполняет присваивание bCameraHasMoved из bInHasMoved. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 646–649

```
648 Записывает в bCameraHasMoved значение bInHasMoved
```

<a id="sym-1034259"></a>

## UViewportInteractionsBehaviorSource::GetModeTools

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 651 · function

```
FEditorModeTools * UViewportInteractionsBehaviorSource::GetModeTools() const
```

AST · строки 651–658

```
653 Если (const UEditorInteractiveToolsContext* const InteractiveToolsContext = EditorInteractiveToolsContextWeak.Get())
655   Возвращает InteractiveToolsContext->GetParentEditorModeManager()
657 Возвращает nullptr
```

<a id="sym-1034260"></a>

## UViewportInteractionsBehaviorSource::GetEditorViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 660 · function

```
FEditorViewportClient * UViewportInteractionsBehaviorSource::GetEditorViewportClient() const
```

AST · строки 660–687

```
662 Объявляет — FEditorViewportClient* EditorViewportClient = nullptr;
664 Если (const UEditorInteractiveToolsContext* const InteractiveToolsContext = EditorInteractiveToolsContextWeak.Get())
666   Если (const FEditorModeTools* const ModeManager = InteractiveToolsContext->GetParentEditorModeManager())
668     Записывает в EditorViewportClient значение ModeManager->GetFocusedViewportClient()
671   Если (!EditorViewportClient)
673     Если (UInteractiveToolManager* const ToolManager = InteractiveToolsContext->ToolManager)
675       Если (const IToolsContextQueriesAPI* const ContextQueriesAPI = ToolManager->GetContextQueriesAPI())
677         Если (const FViewport* const Viewport = ContextQueriesAPI->GetFocusedViewport())
679           Записывает в EditorViewportClient значение static_cast<FEditorViewportClient*>(Viewport->GetClient())
686 Возвращает EditorViewportClient
```

<a id="sym-1034261"></a>

## UViewportInteractionsBehaviorSource::GetHoveredEditorViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 689 · function

```
FEditorViewportClient * UViewportInteractionsBehaviorSource::GetHoveredEditorViewportClient() const
```

AST · строки 689–716

```
691 Объявляет — FEditorViewportClient* EditorViewportClient = nullptr;
693 Если (const UEditorInteractiveToolsContext* const InteractiveToolsContext = EditorInteractiveToolsContextWeak.Get())
695   Если (const FEditorModeTools* const ModeManager = InteractiveToolsContext->GetParentEditorModeManager())
697     Записывает в EditorViewportClient значение ModeManager->GetHoveredViewportClient()
700   Если (!EditorViewportClient)
702     Если (UInteractiveToolManager* const ToolManager = InteractiveToolsContext->ToolManager)
704       Если (const IToolsContextQueriesAPI* const ContextQueriesAPI = ToolManager->GetContextQueriesAPI())
706         Если (const FViewport* const Viewport = ContextQueriesAPI->GetHoveredViewport())
708           Записывает в EditorViewportClient значение static_cast<FEditorViewportClient*>(Viewport->GetClient())
715 Возвращает EditorViewportClient
```

<a id="sym-1034262"></a>

## UViewportInteractionsBehaviorSource::SetUnsupportedViewportInteractions

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 718 · function

```
void UViewportInteractionsBehaviorSource::SetUnsupportedViewportInteractions(const TArray<FName> & InUnsupportedInteractions)
```

Выполняет присваивание UnsupportedInteractions из InUnsupportedInteractions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 718–721

```
720 Записывает в UnsupportedInteractions значение InUnsupportedInteractions
```

<a id="sym-1034263"></a>

## UViewportInteractionsBehaviorSource::SetAltKeyState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 723 · function

```
void UViewportInteractionsBehaviorSource::SetAltKeyState(bool bInDown)
```

AST · строки 723–727

```
725 Записывает в bIsAltDown значение bInDown
726 Вызывает OnAltKeyStateChangedDelegate.Broadcast(bIsAltDown)
```

<a id="sym-1034264"></a>

## UViewportInteractionsBehaviorSource::SetCtrlKeyState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 729 · function

```
void UViewportInteractionsBehaviorSource::SetCtrlKeyState(bool bInDown)
```

AST · строки 729–733

```
731 Записывает в bIsCtrlDown значение bInDown
732 Вызывает OnCtrlKeyStateChangedDelegate.Broadcast(bIsCtrlDown)
```

<a id="sym-1034265"></a>

## UViewportInteractionsBehaviorSource::SetShiftKeyState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 735 · function

```
void UViewportInteractionsBehaviorSource::SetShiftKeyState(bool bInDown)
```

AST · строки 735–739

```
737 Записывает в bIsShiftDown значение bInDown
738 Вызывает OnShiftKeyStateChangedDelegate.Broadcast(bIsShiftDown)
```

<a id="sym-1034266"></a>

## UViewportInteractionsBehaviorSource::RegisterProxyDelegates

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 741 · function

```
void UViewportInteractionsBehaviorSource::RegisterProxyDelegates()
```

AST · строки 741–752

```
743 Если (TransformGizmo)
746   Если (TObjectPtr<UTransformProxy> TransformProxy = TransformGizmo->ActiveTarget)
748     Вызывает TransformProxy->OnBeginTransformEdit.AddUObject(this, &UViewportInteractionsBehaviorSource::OnGizmoMovementBegin)
749     Вызывает TransformProxy->OnEndTransformEdit.AddUObject(this, &UViewportInteractionsBehaviorSource::OnGizmoMovementEnd)
```

<a id="sym-1034267"></a>

## UViewportInteractionsBehaviorSource::DeregisterProxyDelegates

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 754 · function

```
void UViewportInteractionsBehaviorSource::DeregisterProxyDelegates()
```

AST · строки 754–782

```
756 Если (TransformGizmo)
759   Если (TObjectPtr<UTransformProxy> TransformProxy = TransformGizmo->ActiveTarget)
761     Вызывает TransformProxy->OnBeginTransformEdit.RemoveAll(this)
762     Вызывает TransformProxy->OnTransformChanged.RemoveAll(this)
763     Вызывает TransformProxy->OnEndTransformEdit.RemoveAll(this)
766   Записывает в TransformGizmo значение nullptr
769 Если (TStrongObjectPtr<const UEditorInteractiveToolsContext> InteractiveToolsContext = EditorInteractiveToolsContextWeak.Pin())
771   Если (UInteractiveToolManager* ToolManager = InteractiveToolsContext->ToolManager)
773     Если (UContextObjectStore* ContextStore = ToolManager->GetContextObjectStore())
775       Если (UEditorTransformGizmoContextObject* ContextObject = ContextStore->FindContext<UEditorTransformGizmoContextObject>())
777         Вызывает ContextObject->OnGizmoCreatedDelegate().RemoveAll(this)
```

<a id="sym-1034268"></a>

## UViewportInteractionsBehaviorSource::OnGizmoCreatedDelegate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 784 · function

```
void UViewportInteractionsBehaviorSource::OnGizmoCreatedDelegate(UTransformGizmo * InTransformGizmo)
```

AST · строки 784–792

```
786 Если (!TransformGizmo)
788   Записывает в TransformGizmo значение Cast<UEditorTransformGizmo>(InTransformGizmo)
790   Вызывает RegisterProxyDelegates()
```

<a id="sym-1034269"></a>

## UViewportInteractionsBehaviorSource::OnGizmoMovementBegin

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 794 · function

```
void UViewportInteractionsBehaviorSource::OnGizmoMovementBegin(UTransformProxy * InTransformProxy)
```

Выполняет присваивание bGizmoDragging из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 794–797

```
796 Записывает в bGizmoDragging значение true
```

<a id="sym-1034270"></a>

## UViewportInteractionsBehaviorSource::OnGizmoMovementEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsBehaviorSource.cpp, строка 799 · function

```
void UViewportInteractionsBehaviorSource::OnGizmoMovementEnd(UTransformProxy * InTransformProxy)
```

Выполняет присваивание bGizmoDragging из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 799–802

```
801 Записывает в bGizmoDragging значение false
```

<a id="sym-1034271"></a>

## UE::Editor::ViewportInteractions::AddDefaultCameraMovementInteractions

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsUtilities.cpp, строка 27 · function

```
void UE::Editor::ViewportInteractions::AddDefaultCameraMovementInteractions(UViewportInteractionsBehaviorSource * InInteractionsBehaviorSource)
```

AST · строки 27–50

```
31 Если (InInteractionsBehaviorSource)
33   Вызывает InInteractionsBehaviorSource->AddInteractions( {UViewportCameraSpeedMouseWheelInteraction::StaticClass(), UViewportOrbitInteraction::StaticClass(), UViewportMoveYawInteraction::StaticClass(), UViewportMovePanInteraction::StaticClass(), UViewportTrackpadPanInteraction::StaticClass(), UViewportViewAngleInteraction::StaticClass(), UViewportOrthoPanInteraction::StaticClass(), UViewportPanInteraction::StaticClass(), UViewportDollyInteraction::StaticClass(), UViewportZoomInteraction::StaticClass(), UViewportCameraTranslateInteraction::StaticClass(), UViewportCameraRotateInteraction::StaticClass(), UViewportFOVInteraction::StaticClass(), UViewportSnapToggleInteraction::StaticClass()} )
```

<a id="sym-1034272"></a>

## UE::Editor::ViewportInteractions::AddDefaultDragToolsInteractions

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportInteractionsUtilities.cpp, строка 52 · function

```
void UE::Editor::ViewportInteractions::AddDefaultDragToolsInteractions(UViewportInteractionsBehaviorSource * InInteractionsBehaviorSource)
```

AST · строки 52–61

```
54 Если (InInteractionsBehaviorSource)
56   Вызывает InInteractionsBehaviorSource->AddInteraction<UFrustumSelectInteraction>()
57   Вызывает InInteractionsBehaviorSource->AddInteraction<UBoxSelectInteraction>()
58   Вызывает InInteractionsBehaviorSource->AddInteraction<UMeasureToolInteraction>()
59   Вызывает InInteractionsBehaviorSource->AddInteraction<UViewportChangeInteraction>()
```

<a id="sym-1034273"></a>

## UViewportLegacyClickInteraction::UViewportLegacyClickInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportLegacyClickInteraction.cpp, строка 9 · function

```
UViewportLegacyClickInteraction::UViewportLegacyClickInteraction()
```

AST · строки 9–13

```
11 Записывает в InteractionName значение TEXT("Legacy Viewport Click")
12 Записывает в Groups значение { UE::Editor::ViewportInteractions::ViewportClick }
```

<a id="sym-1034274"></a>

## UViewportLegacyClickInteraction::BuildBehaviors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportLegacyClickInteraction.cpp, строка 15 · function

```
void UViewportLegacyClickInteraction::BuildBehaviors()
```

AST · строки 15–42

```
17 Вызывает Super::BuildBehaviors()
19 Объявляет — using namespace UE::Editor::ViewportInteractions;
21 Если (UViewportClickBehavior* ClickBehavior = ClickBehaviorWeak.Get())
24   Вызывает ClickBehavior->SetDefaultPriority(FInputCapturePriority(CLICK_PRIORITY).MakeLower())
26   Вызывает ClickBehavior->SetBindings({ FButtonBinding(EKeys::LeftMouseButton).Required(false).TriggersStart(true), FButtonBinding(EKeys::RightMouseButton).Required(false).TriggersStart(true), FButtonBinding(EKeys::MiddleMouseButton).Required(false).TriggersStart(true), FButtonBinding(EKeys::LeftControl).Required(false), FButtonBinding(EKeys::LeftCommand).Required(false), FButtonBinding(EKeys::LeftAlt).Required(false), FButtonBinding(EKeys::LeftShift).Required(false) })
38 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>();
39 Вызывает HoverBehavior->Initialize(this)
40 Вызывает HoverBehavior->SetDefaultPriority(CLICK_PRIORITY)
41 Вызывает RegisterInputBehavior(HoverBehavior)
```

<a id="sym-1034275"></a>

## UViewportLegacyClickInteraction::OnClickDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportLegacyClickInteraction.cpp, строка 44 · function

```
void UViewportLegacyClickInteraction::OnClickDown(const FInputDeviceRay & InClickPos)
```

AST · строки 44–50

```
46 Если (!OnUpdateHover(InClickPos))
48   Вызывает SetMouseCursorOverride(EMouseCursor::Default)
```

<a id="sym-1034276"></a>

## UViewportLegacyClickInteraction::BeginHoverSequenceHitTest

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportLegacyClickInteraction.cpp, строка 52 · function

```
FInputRayHit UViewportLegacyClickInteraction::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 52–59

```
54 Если (GetHitProxy(PressPos))
56   Возвращает FInputRayHit(0.0)
58 Возвращает FInputRayHit()
```

<a id="sym-1034277"></a>

## UViewportLegacyClickInteraction::OnBeginHover

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportLegacyClickInteraction.cpp, строка 61 · function

```
void UViewportLegacyClickInteraction::OnBeginHover(const FInputDeviceRay & DevicePos)
```

Передаёт управление OnUpdateHover с аргументами DevicePos. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает OnUpdateHover(DevicePos)
```

<a id="sym-1034278"></a>

## UViewportLegacyClickInteraction::OnUpdateHover

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportLegacyClickInteraction.cpp, строка 66 · function

```
bool UViewportLegacyClickInteraction::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 66–75

```
68 Если (HHitProxy* HitProxy = GetHitProxy(DevicePos))
70   Вызывает SetMouseCursorOverride(HitProxy->GetMouseCursor())
71   Возвращает true
74 Возвращает false
```

<a id="sym-1034279"></a>

## UViewportLegacyClickInteraction::OnEndHover

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportLegacyClickInteraction.cpp, строка 77 · function

```
void UViewportLegacyClickInteraction::OnEndHover()
```

Передаёт управление ClearMouseCursorOverride без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает ClearMouseCursorOverride()
```

<a id="sym-1034280"></a>

## UViewportLegacyClickInteraction::ProcessClick_Internal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportLegacyClickInteraction.cpp, строка 82 · function

```
void UViewportLegacyClickInteraction::ProcessClick_Internal(const FViewportClick & InViewportClick,HHitProxy * InHitProxy,FSceneView & View)
```

AST · строки 82–88

```
84 Если (FEditorViewportClient* ViewportClient = InViewportClick.GetViewportClient())
86   Вызывает ViewportClient->ProcessClick(View, InHitProxy, InViewportClick.GetKey(), InViewportClick.GetEvent(), InViewportClick.GetClickPos().X, InViewportClick.GetClickPos().Y)
```

<a id="sym-1034281"></a>

## UViewportMoveYawInteraction::UViewportMoveYawInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportMoveYawInteraction.cpp, строка 12 · function

```
UViewportMoveYawInteraction::UViewportMoveYawInteraction()
```

AST · строки 12–21

```
14 Записывает в InteractionName значение UE::Editor::ViewportInteractions::PerspectiveMoveYaw
15 Записывает в Groups значение { UE::Editor::ViewportInteractions::CameraDrag, UE::Editor::ViewportInteractions::CameraFly, }
20 Вызывает ViewportClickDragBehavior->SetBindings({ EKeys::LeftMouseButton })
```

<a id="sym-1034282"></a>

## UViewportMoveYawInteraction::CanBeActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportMoveYawInteraction.cpp, строка 23 · function

```
bool UViewportMoveYawInteraction::CanBeActivated() const
```

AST · строки 23–33

```
25 Если (Super::CanBeActivated())
27   Если (FEditorViewportClient* EditorViewportClient = GetEditorViewportClient())
29     Возвращает EditorViewportClient->IsPerspective() && !EditorViewportClient->IsCameraLocked()
32 Возвращает false
```

<a id="sym-1034283"></a>

## UViewportMoveYawInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportMoveYawInteraction.cpp, строка 35 · function

```
void UViewportMoveYawInteraction::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

AST · строки 35–43

```
37 Вызывает UViewportDragInteraction::OnDragStart(InDragStartPos)
39 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
41   Вызывает BehaviorSource->SetIsMouseLooking(true)
```

<a id="sym-1034284"></a>

## UViewportMoveYawInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportMoveYawInteraction.cpp, строка 45 · function

```
void UViewportMoveYawInteraction::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

AST · строки 45–53

```
47 Вызывает UViewportDragInteraction::OnDragEnd(InDragEndPos)
49 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
51   Вызывает BehaviorSource->SetIsMouseLooking(false)
```

<a id="sym-1034285"></a>

## UViewportMoveYawInteraction::OnDragDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportMoveYawInteraction.cpp, строка 55 · function

```
void UViewportMoveYawInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

AST · строки 55–72

```
57 Если (FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
59   Объявляет — FVector LocationDelta = FVector::ZeroVector;
60   Объявляет — FRotator RotDelta = FRotator::ZeroRotator;
62   Объявляет — const double YawRadians = FMath::DegreesToRadians(EditorViewportClient->GetViewRotation().Yaw);
63   Записывает в LocationDelta.X значение -InMouseDeltaY * FMath::Cos(YawRadians)
64   Записывает в LocationDelta.Y значение -InMouseDeltaY * FMath::Sin(YawRadians)
66   Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
67   Записывает в RotDelta.Yaw значение InMouseDeltaX * ViewportSettings->MouseSensitivty
69   Обновляет EditorViewportClient->GetViewportNavigationHelper()->LocationDelta операцией += с LocationDelta
70   Обновляет EditorViewportClient->GetViewportNavigationHelper()->RotationDelta операцией += с RotDelta
```

<a id="sym-1034286"></a>

## UViewportMoveYawInteraction::GetUnsupportedModes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportMoveYawInteraction.cpp, строка 74 · function

```
TArray<FEditorModeID> UViewportMoveYawInteraction::GetUnsupportedModes() const
```

AST · строки 74–78

```
76 Объявляет — const TArray<FEditorModeID> UnsupportedModes = { FBuiltinEditorModes::EM_Landscape, FBuiltinEditorModes::EM_Foliage };
77 Возвращает UnsupportedModes
```

<a id="sym-1034287"></a>

## UViewportOrbitInteraction::UViewportOrbitInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportOrbitInteraction.cpp, строка 11 · function

```
UViewportOrbitInteraction::UViewportOrbitInteraction()
```

AST · строки 11–29

```
13 Записывает в InteractionName значение UE::Editor::ViewportInteractions::Orbit
14 Записывает в Groups значение { UE::Editor::ViewportInteractions::CameraDrag }
16 Объявляет — using namespace UE::Editor::ViewportInteractions;
18 Записывает в NormalBindings значение FButtonBindings({ FButtonBinding(EKeys::LeftMouseButton).TriggersStart(), FButtonBinding(EKeys::LeftAlt).RequiredToContinue(false) })
23 Записывает в CameraLockedBindings значение FButtonBindings({ FButtonBinding(EKeys::LeftMouseButton).TriggersStart(), FButtonBinding(EKeys::LeftAlt).Required(false) })
28 Вызывает ViewportClickDragBehavior->SetBindings(UViewportClickDragBehavior::FGetBindingsDelegate::CreateUObject(this, &UViewportOrbitInteraction::GetBindings))
```

<a id="sym-1034288"></a>

## UViewportOrbitInteraction::CanBeActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportOrbitInteraction.cpp, строка 31 · function

```
bool UViewportOrbitInteraction::CanBeActivated() const
```

AST · строки 31–41

```
33 Если (Super::CanBeActivated())
35   Если (FEditorViewportClient* EditorViewportClient = GetEditorViewportClient())
37     Возвращает EditorViewportClient->IsPerspective()
40 Возвращает false
```

<a id="sym-1034289"></a>

## UViewportOrbitInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportOrbitInteraction.cpp, строка 43 · function

```
void UViewportOrbitInteraction::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

AST · строки 43–51

```
45 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
47   Вызывает BehaviorSource->SetIsMouseLooking(true)
50 Вызывает UViewportDragInteraction::OnDragStart(InDragStartPos)
```

<a id="sym-1034290"></a>

## UViewportOrbitInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportOrbitInteraction.cpp, строка 53 · function

```
void UViewportOrbitInteraction::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

AST · строки 53–61

```
55 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
57   Вызывает BehaviorSource->SetIsMouseLooking(false)
60 Вызывает UViewportDragInteraction::OnDragEnd(InDragEndPos)
```

<a id="sym-1034291"></a>

## UViewportOrbitInteraction::OnDragDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportOrbitInteraction.cpp, строка 63 · function

```
void UViewportOrbitInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

AST · строки 63–77

```
65 Если (FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
67   Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
68   Объявляет — const float Direction = ViewportSettings->bInvertOrbitYAxis ? -1.0f : 1.0f;
71   Объявляет — FVector OrbitDelta = FVector::ZeroVector;
72   Записывает в OrbitDelta.X значение InMouseDeltaX * ViewportSettings->MouseSensitivty
73   Записывает в OrbitDelta.Y значение -InMouseDeltaY * ViewportSettings->MouseSensitivty * Direction
75   Обновляет EditorViewportClient->GetViewportNavigationHelper()->OrbitDelta операцией += с OrbitDelta
```

<a id="sym-1034292"></a>

## UViewportOrbitInteraction::GetBindings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportOrbitInteraction.cpp, строка 79 · function

```
const UE::Editor::ViewportInteractions::FButtonBindings & UViewportOrbitInteraction::GetBindings() const
```

Границы Ctags · строки 79–89

```
81 Если (FEditorViewportClient* Client = GetEditorViewportClient())
83   Если (Client->IsCameraLocked())
85     Возвращает CameraLockedBindings
88 Возвращает NormalBindings
```

<a id="sym-1034293"></a>

## UViewportOrthoPanInteraction::UViewportOrthoPanInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportOrthoPanInteraction.cpp, строка 9 · function

```
UViewportOrthoPanInteraction::UViewportOrthoPanInteraction()
```

AST · строки 9–20

```
11 Объявляет — using namespace UE::Editor::ViewportInteractions;
13 Записывает в InteractionName значение OrthographicPan
14 Записывает в Groups значение { CameraDrag }
16 Вызывает ViewportClickDragBehavior->SetBindings({ FButtonBinding(EKeys::RightMouseButton), FButtonBinding(EKeys::LeftShift).Required(false) })
```

<a id="sym-1034294"></a>

## UViewportOrthoPanInteraction::CanBeActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportOrthoPanInteraction.cpp, строка 22 · function

```
bool UViewportOrthoPanInteraction::CanBeActivated() const
```

AST · строки 22–32

```
24 Если (Super::CanBeActivated())
26   Если (FEditorViewportClient* EditorViewportClient = GetEditorViewportClient())
28     Возвращает EditorViewportClient->IsOrtho()
31 Возвращает false
```

<a id="sym-1034295"></a>

## UViewportOrthoPanInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportOrthoPanInteraction.cpp, строка 34 · function

```
void UViewportOrthoPanInteraction::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

AST · строки 34–43

```
36 Вызывает UViewportDragInteraction::OnDragStart(InDragStartPos)
38 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
40   Вызывает BehaviorSource->SetMouseCursorOverride(EMouseCursor::Type::GrabHandClosed)
41   Вызывает BehaviorSource->SetIsMouseLooking(true)
```

<a id="sym-1034296"></a>

## UViewportOrthoPanInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportOrthoPanInteraction.cpp, строка 45 · function

```
void UViewportOrthoPanInteraction::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

AST · строки 45–53

```
47 Вызывает UViewportDragInteraction::OnDragEnd(InDragEndPos)
49 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
51   Вызывает BehaviorSource->SetIsMouseLooking(false)
```

<a id="sym-1034297"></a>

## UViewportOrthoPanInteraction::OnDragDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportOrthoPanInteraction.cpp, строка 55 · function

```
void UViewportOrthoPanInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

AST · строки 55–98

```
57 Если (FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
61   Объявляет — const float UnitsPerPixel = EditorViewportClient->GetOrthoUnitsPerPixel(EditorViewportClient->Viewport);
62   Объявляет — FVector LocationDelta(-InMouseDeltaX * UnitsPerPixel, InMouseDeltaY * UnitsPerPixel, 0.0f);
64   Выбор ветви — switch (EditorViewportClient->GetViewportType())
66     Ветка LVT_OrthoTop
67       Записывает в LocationDelta значение FVector(-InMouseDeltaY * UnitsPerPixel, InMouseDeltaX * UnitsPerPixel, 0.0f)
68       Выходит из ближайшего цикла или switch — break;
69     Ветка LVT_OrthoLeft
70       Записывает в LocationDelta значение FVector(-InMouseDeltaX * UnitsPerPixel, 0.0f, InMouseDeltaY * UnitsPerPixel)
71       Выходит из ближайшего цикла или switch — break;
72     Ветка LVT_OrthoBack
73       Записывает в LocationDelta значение FVector(0.0f, -InMouseDeltaX * UnitsPerPixel, InMouseDeltaY * UnitsPerPixel)
74       Выходит из ближайшего цикла или switch — break;
75     Ветка LVT_OrthoBottom
76       Записывает в LocationDelta значение FVector(-InMouseDeltaY * UnitsPerPixel, -InMouseDeltaX * UnitsPerPixel, 0.0f)
77       Выходит из ближайшего цикла или switch — break;
78     Ветка LVT_OrthoRight
79       Записывает в LocationDelta значение FVector(InMouseDeltaX * UnitsPerPixel, 0.0f, InMouseDeltaY * UnitsPerPixel)
80       Выходит из ближайшего цикла или switch — break;
81     Ветка LVT_OrthoFront
82       Записывает в LocationDelta значение FVector(0.0f, InMouseDeltaX * UnitsPerPixel, InMouseDeltaY * UnitsPerPixel)
83       Выходит из ближайшего цикла или switch — break;
84     Ветка LVT_OrthoFreelook
85     Ветка LVT_Perspective
86       Выходит из ближайшего цикла или switch — break;
90   Если (IsShiftDown())
92     Обновляет LocationDelta операцией *= с -1.0f
95   Объявляет — FVector& ViewportLocationDelta = EditorViewportClient->GetViewportNavigationHelper()->LocationDelta;
96   Обновляет ViewportLocationDelta операцией += с LocationDelta
```

<a id="sym-1034298"></a>

## UViewportPanInteraction::UViewportPanInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportPanInteraction.cpp, строка 12 · function

```
UViewportPanInteraction::UViewportPanInteraction()
```

AST · строки 12–25

```
14 Записывает в InteractionName значение UE::Editor::ViewportInteractions::PerspectivePan
15 Записывает в Groups значение { UE::Editor::ViewportInteractions::CameraDrag, UE::Editor::ViewportInteractions::CameraFly, }
20 Объявляет — using namespace UE::Editor::ViewportInteractions;
21 Вызывает ViewportClickDragBehavior->SetBindings({ FButtonBinding(EKeys::MiddleMouseButton), FButtonBinding(EKeys::LeftAlt).Required(false) })
```

<a id="sym-1034299"></a>

## UViewportPanInteraction::CanBeActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportPanInteraction.cpp, строка 27 · function

```
bool UViewportPanInteraction::CanBeActivated() const
```

AST · строки 27–37

```
29 Если (Super::CanBeActivated())
31   Если (FEditorViewportClient* EditorViewportClient = GetEditorViewportClient())
33     Возвращает EditorViewportClient->IsPerspective()
36 Возвращает false
```

<a id="sym-1034300"></a>

## UViewportPanInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportPanInteraction.cpp, строка 39 · function

```
void UViewportPanInteraction::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

AST · строки 39–47

```
41 Вызывает UViewportDragInteraction::OnDragStart(InDragStartPos)
43 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
45   Вызывает BehaviorSource->SetIsMouseLooking(true)
```

<a id="sym-1034301"></a>

## UViewportPanInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportPanInteraction.cpp, строка 49 · function

```
void UViewportPanInteraction::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

AST · строки 49–57

```
51 Вызывает UViewportDragInteraction::OnDragEnd(InDragEndPos)
53 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
55   Вызывает BehaviorSource->SetIsMouseLooking(false)
```

<a id="sym-1034302"></a>

## UViewportPanInteraction::OnDragDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportPanInteraction.cpp, строка 59 · function

```
void UViewportPanInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

AST · строки 59–72

```
61 Если (FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
64   Объявляет — const ULevelEditorViewportSettings* Settings = GetDefault<ULevelEditorViewportSettings>();
65   Вызывает PanCamera(*EditorViewportClient, InMouseDeltaX, InMouseDeltaY, Settings->bInvertMiddleMousePan, // Alt should always make the pan relative to the camera !IsAltDown() && Settings->bWorldSpaceVerticalPan )
```

<a id="sym-1034303"></a>

## UViewportPanInteraction::PanCamera

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportPanInteraction.cpp, строка 74 · function

```
void UViewportPanInteraction::PanCamera(FEditorViewportClient & Client,float MouseDeltaX,float MouseDeltaY,bool bInvert,bool bUseWorldSpaceUp)
```

AST · строки 74–94

```
76 Объявляет — FVector LocationDelta;
78 Объявляет — const FRotator& ViewRotation = Client.GetViewRotation();
79 Если (bUseWorldSpaceUp)
81   Объявляет — const float Direction = bInvert ? 1.0f : -1.0f;
82   Объявляет — const double YawRadians = FMath::DegreesToRadians(ViewRotation.Yaw);
83   Записывает в LocationDelta.X значение MouseDeltaX * Direction * FMath::Sin(YawRadians)
84   Записывает в LocationDelta.Y значение MouseDeltaX * -Direction * FMath::Cos(YawRadians)
85   Записывает в LocationDelta.Z значение Direction * MouseDeltaY
87 Иначе
89   Записывает в LocationDelta значение FQuat(ViewRotation) * FVector( 0.0f, MouseDeltaX, -MouseDeltaY) * (bInvert ? -1.0f : 1.0f)
92 Объявляет — FVector& ViewportLocationDelta = Client.GetViewportNavigationHelper()->LocationDelta;
93 Обновляет ViewportLocationDelta операцией += с LocationDelta
```

<a id="sym-1034304"></a>

## UViewportMovePanInteraction::UViewportMovePanInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportPanInteraction.cpp, строка 96 · function

```
UViewportMovePanInteraction::UViewportMovePanInteraction()
```

AST · строки 96–104

```
98 Записывает в InteractionName значение TEXT("Perspective Move/Pan")
100 Вызывает ViewportClickDragBehavior->SetBindings({ EKeys::LeftMouseButton, EKeys::RightMouseButton })
```

<a id="sym-1034305"></a>

## UViewportMovePanInteraction::OnDragDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportPanInteraction.cpp, строка 106 · function

```
void UViewportMovePanInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

AST · строки 106–112

```
108 Если (FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
110   Вызывает PanCamera(*EditorViewportClient, InMouseDeltaX, InMouseDeltaY, /* Invert */ false, /* World Space up */ true)
```

<a id="sym-1034306"></a>

## UViewportTrackpadPanInteraction::UViewportTrackpadPanInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportPanInteraction.cpp, строка 114 · function

```
UViewportTrackpadPanInteraction::UViewportTrackpadPanInteraction()
```

AST · строки 114–119

```
116 Записывает в InteractionName значение TEXT("Perspective Trackpad Pan")
118 Вызывает ViewportClickDragBehavior->SetBindings({ EKeys::RightMouseButton })
```

<a id="sym-1034307"></a>

## UViewportTrackpadPanInteraction::CanBeActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportPanInteraction.cpp, строка 121 · function

```
bool UViewportTrackpadPanInteraction::CanBeActivated() const
```

AST · строки 121–124

```
123 Возвращает IsEnabled() && FSlateApplication::Get().IsUsingTrackpad()
```

<a id="sym-1034308"></a>

## UViewportSnapToggleInteraction::UViewportSnapToggleInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportSnapToggleInteraction.cpp, строка 23 · function

```
UViewportSnapToggleInteraction::UViewportSnapToggleInteraction()
```

AST · строки 23–40

```
25 Объявляет — const FName UniqueName = MakeUniqueObjectName(GetTransientPackageAsObject(), UViewportSnapToggleInteraction::StaticClass(), *FString::Printf(TEXT("%s_Behavior"), *GetClass()->GetName()));
26 Объявляет — UViewportQuickToggleInputBehavior* QuickToggleBehavior = NewObject<UViewportQuickToggleInputBehavior>(GetTransientPackageAsObject(), UniqueName);
28 Записывает в QuickToggleBehavior->bRequireAllKeys значение false
29 Вызывает QuickToggleBehavior->Initialize(this, GetKeys())
30 Вызывает QuickToggleBehavior->SetDefaultPriority(UE::Editor::ViewportInteractions::VIEWPORT_INTERACTIONS_DEFAULT_PRIORITY)
32 Записывает в QuickToggleBehavior->ModifierCheckFunc значение [](const FInputDeviceState& InputDeviceState) -> bool { return !InputDeviceState.bCtrlKeyDown && !InputDeviceState.bShiftKeyDown && !InputDeviceState.bAltKeyDown && !InputDeviceState.bCmdKeyDown; }
37 Записывает в QuickToggleBehaviorWeak значение QuickToggleBehavior
39 Вызывает RegisterInputBehavior(QuickToggleBehavior)
```

<a id="sym-1034309"></a>

## UViewportSnapToggleInteraction::UViewportSnapToggleInteraction::__anon0d11825c0102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportSnapToggleInteraction.cpp, строка 33 · function

```
bool UViewportSnapToggleInteraction::UViewportSnapToggleInteraction::__anon0d11825c0102(const FInputDeviceState& InputDeviceState)
```

Лямбда AST · строки 33–35

```
32 Захват лямбды — []
34 Возвращает !InputDeviceState.bCtrlKeyDown && !InputDeviceState.bShiftKeyDown && !InputDeviceState.bAltKeyDown && !InputDeviceState.bCmdKeyDown
```

<a id="sym-1034310"></a>

## UViewportSnapToggleInteraction::Shutdown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportSnapToggleInteraction.cpp, строка 42 · function

```
void UViewportSnapToggleInteraction::Shutdown()
```

AST · строки 42–57

```
44 Если (bTRSKeyHeld)
46   Вызывает SetTRSSnapping(bCachedTRSSnapping)
47   Записывает в bTRSKeyHeld значение false
50 Если (bSurfaceKeyHeld)
52   Вызывает SetSurfaceSnapping(bCachedSurfaceSnapping)
53   Записывает в bSurfaceKeyHeld значение false
56 Вызывает Super::Shutdown()
```

<a id="sym-1034311"></a>

## UViewportSnapToggleInteraction::OnQuickToggle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportSnapToggleInteraction.cpp, строка 59 · function

```
void UViewportSnapToggleInteraction::OnQuickToggle(const FKey & InKey)
```

AST · строки 59–90

```
61 Если (!FEditorViewportCommands::IsRegistered())
63   Завершает вызов без значения
66 Объявляет — using namespace UE::Editor::ViewportInteractions;
67 Объявляет — const FEditorViewportCommands& ViewportCommands = FEditorViewportCommands::Get();
69 Если (CommandMatchesKey(ViewportCommands.CurrentTRSSnapToggle, InKey))
73   Если (!bTRSKeyHeld)
75     Вызывает SetTRSSnapping(false)
78   Записывает в bTRSKeyHeld значение false
80 Иначе
80   Если (CommandMatchesKey(ViewportCommands.SurfaceSnapping, InKey))
84     Если (!bSurfaceKeyHeld)
86       Вызывает SetSurfaceSnapping(false)
88     Записывает в bSurfaceKeyHeld значение false
```

<a id="sym-1034312"></a>

## UViewportSnapToggleInteraction::OnKeyPressed

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportSnapToggleInteraction.cpp, строка 92 · function

```
void UViewportSnapToggleInteraction::OnKeyPressed(const FKey & InKeyID)
```

AST · строки 92–136

```
101 Объявляет — using namespace UE::Editor::ViewportInteractions;
103 Если (!FEditorViewportCommands::IsRegistered())
105   Завершает вызов без значения
108 Объявляет — const FEditorViewportCommands& ViewportCommands = FEditorViewportCommands::Get();
110 Если (!bTRSKeyHeld && CommandMatchesKey(ViewportCommands.CurrentTRSSnapToggle, InKeyID))
112   Вызывает CacheTRSSnapping()
116   Если (bCachedTRSSnapping && !CanTemporaryDisableSnapping())
118     Завершает вызов без значения
121   Вызывает SetTRSSnapping(!bCachedTRSSnapping)
122   Записывает в bTRSKeyHeld значение true
124 Иначе
124   Если (!bSurfaceKeyHeld && CommandMatchesKey(ViewportCommands.SurfaceSnapping, InKeyID))
126     Вызывает CacheSurfaceSnapping()
128     Если (bCachedSurfaceSnapping && !CanTemporaryDisableSnapping())
130       Завершает вызов без значения
133     Вызывает SetSurfaceSnapping(!bCachedSurfaceSnapping)
134     Записывает в bSurfaceKeyHeld значение true
```

<a id="sym-1034313"></a>

## UViewportSnapToggleInteraction::OnKeyReleased

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportSnapToggleInteraction.cpp, строка 138 · function

```
void UViewportSnapToggleInteraction::OnKeyReleased(const FKey & InKeyID)
```

AST · строки 138–162

```
140 Объявляет — using namespace UE::Editor::ViewportInteractions;
142 Если (!FEditorViewportCommands::IsRegistered())
144   Завершает вызов без значения
147 Объявляет — const FEditorViewportCommands& ViewportCommands = FEditorViewportCommands::Get();
152 Если (bTRSKeyHeld && CommandMatchesKey(ViewportCommands.CurrentTRSSnapToggle, InKeyID))
154   Вызывает SetTRSSnapping(bCachedTRSSnapping)
155   Записывает в bTRSKeyHeld значение false
157 Иначе
157   Если (bSurfaceKeyHeld && CommandMatchesKey(ViewportCommands.SurfaceSnapping, InKeyID))
159     Вызывает SetSurfaceSnapping(bCachedSurfaceSnapping)
160     Записывает в bSurfaceKeyHeld значение false
```

<a id="sym-1034314"></a>

## UViewportSnapToggleInteraction::OnForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportSnapToggleInteraction.cpp, строка 164 · function

```
void UViewportSnapToggleInteraction::OnForceEndCapture()
```

AST · строки 164–177

```
166 Если (bTRSKeyHeld)
168   Вызывает SetTRSSnapping(bCachedTRSSnapping)
169   Записывает в bTRSKeyHeld значение false
172 Если (bSurfaceKeyHeld)
174   Вызывает SetSurfaceSnapping(bCachedSurfaceSnapping)
175   Записывает в bSurfaceKeyHeld значение false
```

<a id="sym-1034315"></a>

## UViewportSnapToggleInteraction::OnCommandChordChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportSnapToggleInteraction.cpp, строка 179 · function

```
void UViewportSnapToggleInteraction::OnCommandChordChanged()
```

AST · строки 179–185

```
181 Если (UViewportQuickToggleInputBehavior* QuickToggleBehavior = QuickToggleBehaviorWeak.Get())
183   Вызывает QuickToggleBehavior->Initialize(this, GetKeys())
```

<a id="sym-1034316"></a>

## UViewportSnapToggleInteraction::GetCommands

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportSnapToggleInteraction.cpp, строка 187 · function

```
TArray<TSharedPtr<FUICommandInfo>> UViewportSnapToggleInteraction::GetCommands() const
```

AST · строки 187–195

```
189 Если (FEditorViewportCommands::IsRegistered())
191   Возвращает { FEditorViewportCommands::Get().CurrentTRSSnapToggle, FEditorViewportCommands::Get().SurfaceSnapping }
194 Возвращает {}
```

<a id="sym-1034317"></a>

## UViewportSnapToggleInteraction::GetKeys

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportSnapToggleInteraction.cpp, строка 197 · function

```
TArray<FKey> UViewportSnapToggleInteraction::GetKeys() const
```

AST · строки 197–212

```
199 Объявляет — TArray<FKey> Keys;
201 Цикл — for (int32 ChordIndex = 0; ChordIndex < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++ChordIndex)
203   Объявляет — const EMultipleKeyBindingIndex BindingIndex = static_cast<EMultipleKeyBindingIndex>(ChordIndex);
205   Перебор — for (const TSharedPtr<FUICommandInfo>& Command : GetCommands())
207     Вызывает Keys.Add(Command->GetActiveChord(BindingIndex)->Key)
211 Возвращает Keys
```

<a id="sym-1034318"></a>

## UViewportSnapToggleInteraction::SetTRSSnapping

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportSnapToggleInteraction.cpp, строка 214 · function

```
void UViewportSnapToggleInteraction::SetTRSSnapping(bool bEnable) const
```

AST · строки 214–247

```
216 Объявляет — using namespace UE::Widget;
218 Если (const ULevelEditorViewportSettings* Settings = GetDefault<ULevelEditorViewportSettings>())
220   Выбор ветви — switch (GetWidgetMode())
222     Ветка WM_Translate
223     Ветка WM_2D
224       Если (Settings->GridEnabled != bEnable)
226         Вызывает GUnrealEd->Exec(GEditor->GetEditorWorldContext().World(), *FString::Printf(TEXT("MODE GRID=%d"), bEnable))
228       Выходит из ближайшего цикла или switch — break;
230     Ветка WM_Rotate
231       Если (Settings->RotGridEnabled != bEnable)
233         Вызывает GUnrealEd->Exec(GEditor->GetEditorWorldContext().World(), *FString::Printf(TEXT("MODE ROTGRID=%d"), bEnable))
235       Выходит из ближайшего цикла или switch — break;
237     Ветка WM_Scale
238       Если (Settings->SnapScaleEnabled != bEnable)
240         Вызывает GUnrealEd->Exec(GEditor->GetEditorWorldContext().World(), *FString::Printf(TEXT("MODE SCALEGRID=%d"), bEnable))
242       Выходит из ближайшего цикла или switch — break;
244     Ветка default
244       Операция — ;
```

<a id="sym-1034319"></a>

## UViewportSnapToggleInteraction::SetSurfaceSnapping

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportSnapToggleInteraction.cpp, строка 249 · function

```
void UViewportSnapToggleInteraction::SetSurfaceSnapping(bool bEnable)
```

AST · строки 249–257

```
251 Объявляет — ULevelEditorViewportSettings* Settings = GetMutableDefault<ULevelEditorViewportSettings>();
253 Если (Settings->SnapToSurface.bEnabled != bEnable)
255   Записывает в Settings->SnapToSurface.bEnabled значение bEnable
```

<a id="sym-1034320"></a>

## UViewportSnapToggleInteraction::CanTemporaryDisableSnapping

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportSnapToggleInteraction.cpp, строка 259 · function

```
bool UViewportSnapToggleInteraction::CanTemporaryDisableSnapping()
```

Возвращает результат UE::ViewportSnapToggle::CVarTemporarySnapDisableAvailable.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает UE::ViewportSnapToggle::CVarTemporarySnapDisableAvailable.GetValueOnAnyThread()
```

<a id="sym-1034321"></a>

## UViewportSnapToggleInteraction::GetWidgetMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportSnapToggleInteraction.cpp, строка 264 · function

```
UE::Widget::EWidgetMode UViewportSnapToggleInteraction::GetWidgetMode() const
```

AST · строки 264–271

```
266 Если (const FEditorViewportClient* Client = GetEditorViewportClient())
268   Возвращает Client->GetWidgetMode()
270 Возвращает UE::Widget::WM_None
```

<a id="sym-1034322"></a>

## UViewportSnapToggleInteraction::CacheTRSSnapping

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportSnapToggleInteraction.cpp, строка 273 · function

```
void UViewportSnapToggleInteraction::CacheTRSSnapping()
```

AST · строки 273–289

```
275 Объявляет — const ULevelEditorViewportSettings* LevelViewportSettings = GetDefault<ULevelEditorViewportSettings>();
277 Выбор ветви — switch (GetWidgetMode())
279   Ветка UE::Widget::EWidgetMode::WM_Rotate
280     Записывает в bCachedTRSSnapping значение LevelViewportSettings->RotGridEnabled
281     Выходит из ближайшего цикла или switch — break;
282   Ветка UE::Widget::EWidgetMode::WM_Scale
283     Записывает в bCachedTRSSnapping значение LevelViewportSettings->SnapScaleEnabled
284     Выходит из ближайшего цикла или switch — break;
285   Ветка default
286     Записывает в bCachedTRSSnapping значение LevelViewportSettings->GridEnabled
287     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1034323"></a>

## UViewportSnapToggleInteraction::CacheSurfaceSnapping

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportSnapToggleInteraction.cpp, строка 291 · function

```
void UViewportSnapToggleInteraction::CacheSurfaceSnapping()
```

AST · строки 291–294

```
293 Записывает в bCachedSurfaceSnapping значение GetDefault<ULevelEditorViewportSettings>()->SnapToSurface.bEnabled
```

<a id="sym-1034324"></a>

## UViewportViewAngleInteraction::UViewportViewAngleInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportViewAngleInteraction.cpp, строка 11 · function

```
UViewportViewAngleInteraction::UViewportViewAngleInteraction()
```

AST · строки 11–22

```
13 Записывает в InteractionName значение UE::Editor::ViewportInteractions::PerspectiveViewAngle
14 Записывает в Groups значение { UE::Editor::ViewportInteractions::CameraDrag, UE::Editor::ViewportInteractions::CameraFly }
19 Вызывает ViewportClickDragBehavior->SetBindings({ EKeys::RightMouseButton })
```

<a id="sym-1034325"></a>

## UViewportViewAngleInteraction::CanBeActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportViewAngleInteraction.cpp, строка 24 · function

```
bool UViewportViewAngleInteraction::CanBeActivated() const
```

AST · строки 24–36

```
28 Если (Super::CanBeActivated() && !FSlateApplication::Get().IsUsingTrackpad())
30   Если (FEditorViewportClient* EditorViewportClient = GetEditorViewportClient())
32     Возвращает EditorViewportClient->IsPerspective() && !EditorViewportClient->IsCameraLocked()
35 Возвращает false
```

<a id="sym-1034326"></a>

## UViewportViewAngleInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportViewAngleInteraction.cpp, строка 38 · function

```
void UViewportViewAngleInteraction::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

AST · строки 38–46

```
40 Вызывает UViewportDragInteraction::OnDragStart(InDragStartPos)
42 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
44   Вызывает BehaviorSource->SetIsMouseLooking(true)
```

<a id="sym-1034327"></a>

## UViewportViewAngleInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportViewAngleInteraction.cpp, строка 48 · function

```
void UViewportViewAngleInteraction::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

AST · строки 48–56

```
50 Вызывает UViewportDragInteraction::OnDragEnd(InDragEndPos)
52 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
54   Вызывает BehaviorSource->SetIsMouseLooking(false)
```

<a id="sym-1034328"></a>

## UViewportViewAngleInteraction::OnDragDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportViewAngleInteraction.cpp, строка 58 · function

```
void UViewportViewAngleInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

AST · строки 58–79

```
60 Если (FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
65   Объявляет — const bool bInvertY = !EditorViewportClient->ShouldOrbitCamera() && GetDefault<ULevelEditorViewportSettings>()->bInvertMouseLookYAxis;
67   Объявляет — float Direction = bInvertY ? -1.0f : 1.0f;
69   Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
71   Объявляет — FRotator RotDelta;
72   Записывает в RotDelta.Yaw значение InMouseDeltaX * ViewportSettings->MouseSensitivty
73   Записывает в RotDelta.Pitch значение -InMouseDeltaY * ViewportSettings->MouseSensitivty * Direction
74   Записывает в RotDelta.Roll значение 0.0f
76   Объявляет — FRotator& ViewportRotationDelta = EditorViewportClient->GetViewportNavigationHelper()->RotationDelta;
77   Обновляет ViewportRotationDelta операцией += с RotDelta
```

<a id="sym-1034329"></a>

## UViewportZoomInteraction::UViewportZoomInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 13 · function

```
UViewportZoomInteraction::UViewportZoomInteraction()
```

AST · строки 13–106

```
15 Объявляет — using namespace UE::Editor::ViewportInteractions;
17 Записывает в InteractionName значение Zoom
18 Записывает в Groups значение { CameraDrag, CameraFly }
24 Объявляет — UMouseWheelInputBehavior* MouseWheelInputBehavior = NewObject<UMouseWheelInputBehavior>();
25 Вызывает MouseWheelInputBehavior->Initialize(this)
26 Вызывает MouseWheelInputBehavior->SetDefaultPriority(VIEWPORT_INTERACTIONS_DEFAULT_PRIORITY)
27 Записывает в MouseWheelInputBehavior->ModifierCheckFunc значение [](const FInputDeviceState& InputDeviceState) { if (FInputDeviceState::IsAltKeyDown(InputDeviceState) || FInputDeviceState::IsCtrlKeyDown(InputDeviceState) || FInputDeviceState::IsShiftKeyDown(InputDeviceState) || FInputDeviceState::IsCmdKeyDown(InputDeviceState)) { return false; } return true; }
39 Объявляет — UKeyInputBehavior* KeyInputBehavior = NewObject<UKeyInputBehavior>();
41 Вызывает KeyInputBehavior->Initialize(this, { ZoomIn, ZoomOut })
42 Записывает в KeyInputBehavior->bRequireAllKeys значение false
43 Вызывает KeyInputBehavior->SetDefaultPriority(VIEWPORT_INTERACTIONS_DEFAULT_PRIORITY)
46 Объявляет — TArray<ULocalViewportClickDragBehavior*, TInlineAllocator<2>> OrthoZoomBehaviors;
48 Объявляет — ULocalViewportClickDragBehavior* LmbAndRmbBehavior = NewObject<ULocalViewportClickDragBehavior>();
49 Вызывает LmbAndRmbBehavior->Initialize()
50 Вызывает LmbAndRmbBehavior->SetBindings({ // The legacy binding EKeys::LeftMouseButton, EKeys::RightMouseButton })
55 Вызывает OrthoZoomBehaviors.Add(LmbAndRmbBehavior)
57 Объявляет — ULocalViewportClickDragBehavior* AltRmbBehavior = NewObject<ULocalViewportClickDragBehavior>();
58 Вызывает AltRmbBehavior->Initialize()
59 Вызывает AltRmbBehavior->SetBindings({ // This matches the binding in `UViewportDollyInteraction` FButtonBinding(EKeys::RightMouseButton).TriggersStart(), FButtonBinding(EKeys::LeftAlt).RequiredToContinue(false) })
64 Вызывает OrthoZoomBehaviors.Add(AltRmbBehavior)
66 Перебор — for (ULocalViewportClickDragBehavior* Behavior : OrthoZoomBehaviors)
68   Записывает в Behavior->CanBeginClickDragFunc значение [this](const FInputDeviceRay&) { bool bSuccess = IsEnabled(); if (FEditorViewportClient* EditorViewportClient = GetEditorViewportClient()) { bSuccess &= EditorViewportClient->IsOrtho(); } return bSuccess ? FInputRayHit(TNumericLimits<float>::Max()) : FInputRayHit(); }
79   Записывает в Behavior->OnDragStartFunc значение [this](const FInputDeviceRay& InDragStartPos) { OnDragStart(); }
84   Записывает в Behavior->OnDragEndFunc значение [this](const FInputDeviceRay& InDragEndPos) { OnDragEnd(); }
89   Записывает в Behavior->OnDragFunc значение [this](const IViewportClickDragBehaviorTarget::FDragArgs& InDrag) { OnClickDrag(InDrag.ScreenDelta); }
94   Записывает в Behavior->OnEndCaptureFunc значение [this](const IViewportClickDragBehaviorTarget::EEndCaptureReason InReason) { OnForceEndCapture(); }
100 Вызывает RegisterInputBehaviors({ MouseWheelInputBehavior, KeyInputBehavior, LmbAndRmbBehavior, AltRmbBehavior })
```

<a id="sym-1034330"></a>

## UViewportZoomInteraction::UViewportZoomInteraction::__anon67e07fed0102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 28 · function

```
UViewportZoomInteraction::UViewportZoomInteraction::__anon67e07fed0102(const FInputDeviceState& InputDeviceState)
```

Лямбда AST · строки 28–36

```
27 Захват лямбды — []
29 Если (FInputDeviceState::IsAltKeyDown(InputDeviceState) || FInputDeviceState::IsCtrlKeyDown(InputDeviceState) || FInputDeviceState::IsShiftKeyDown(InputDeviceState) || FInputDeviceState::IsCmdKeyDown(InputDeviceState))
32   Возвращает false
35 Возвращает true
```

<a id="sym-1034331"></a>

## UViewportZoomInteraction::UViewportZoomInteraction::__anon67e07fed0202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 69 · function

```
UViewportZoomInteraction::UViewportZoomInteraction::__anon67e07fed0202(const FInputDeviceRay&)
```

Лямбда AST · строки 69–77

```
68 Захват лямбды — [this]
70 Объявляет — bool bSuccess = IsEnabled();
71 Если (FEditorViewportClient* EditorViewportClient = GetEditorViewportClient())
73   Обновляет bSuccess операцией &= с EditorViewportClient->IsOrtho()
76 Возвращает bSuccess ? FInputRayHit(TNumericLimits<float>::Max()) : FInputRayHit()
```

<a id="sym-1034332"></a>

## UViewportZoomInteraction::UViewportZoomInteraction::__anon67e07fed0302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 80 · function

```
UViewportZoomInteraction::UViewportZoomInteraction::__anon67e07fed0302(const FInputDeviceRay& InDragStartPos)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [this]
81 Вызывает OnDragStart()
```

<a id="sym-1034333"></a>

## UViewportZoomInteraction::UViewportZoomInteraction::__anon67e07fed0402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 85 · function

```
UViewportZoomInteraction::UViewportZoomInteraction::__anon67e07fed0402(const FInputDeviceRay& InDragEndPos)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [this]
86 Вызывает OnDragEnd()
```

<a id="sym-1034334"></a>

## UViewportZoomInteraction::UViewportZoomInteraction::__anon67e07fed0502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 90 · function

```
UViewportZoomInteraction::UViewportZoomInteraction::__anon67e07fed0502(const IViewportClickDragBehaviorTarget::FDragArgs& InDrag)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [this]
91 Вызывает OnClickDrag(InDrag.ScreenDelta)
```

<a id="sym-1034335"></a>

## UViewportZoomInteraction::UViewportZoomInteraction::__anon67e07fed0602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 95 · function

```
UViewportZoomInteraction::UViewportZoomInteraction::__anon67e07fed0602(const IViewportClickDragBehaviorTarget::EEndCaptureReason InReason)
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [this]
96 Вызывает OnForceEndCapture()
```

<a id="sym-1034336"></a>

## UViewportZoomInteraction::ShouldRespondToMouseWheel

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 108 · function

```
FInputRayHit UViewportZoomInteraction::ShouldRespondToMouseWheel(const FInputDeviceRay & InCurrentPos)
```

AST · строки 108–111

```
110 Возвращает IsEnabled() && !IsAnyMouseButtonDown() ? FInputRayHit(TNumericLimits<float>::Max()) : FInputRayHit()
```

<a id="sym-1034337"></a>

## UViewportZoomInteraction::OnMouseWheelScrollUp

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 113 · function

```
void UViewportZoomInteraction::OnMouseWheelScrollUp(const FInputDeviceRay & InCurrentPos)
```

AST · строки 113–120

```
115 Если (!IsAnyMouseButtonDown())
117   Объявляет — constexpr bool bZoomIn = false;
118   Вызывает MouseWheelZoom(bZoomIn)
```

<a id="sym-1034338"></a>

## UViewportZoomInteraction::OnMouseWheelScrollDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 122 · function

```
void UViewportZoomInteraction::OnMouseWheelScrollDown(const FInputDeviceRay & InCurrentPos)
```

AST · строки 122–129

```
124 Если (!IsAnyMouseButtonDown())
126   Объявляет — constexpr bool bZoomIn = true;
127   Вызывает MouseWheelZoom(bZoomIn)
```

<a id="sym-1034339"></a>

## UViewportZoomInteraction::OnKeyPressed

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 131 · function

```
void UViewportZoomInteraction::OnKeyPressed(const FKey & InKeyID)
```

AST · строки 131–141

```
133 Если (InKeyID == ZoomIn)
135   Записывает в ZoomDirection значение -1
137 Иначе
137   Если (InKeyID == ZoomOut)
139     Записывает в ZoomDirection значение 1
```

<a id="sym-1034340"></a>

## UViewportZoomInteraction::OnKeyReleased

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 143 · function

```
void UViewportZoomInteraction::OnKeyReleased(const FKey & InKeyID)
```

AST · строки 143–149

```
145 Если (InKeyID == EKeys::Add || InKeyID == EKeys::Subtract)
147   Записывает в ZoomDirection значение 0
```

<a id="sym-1034341"></a>

## UViewportZoomInteraction::OnForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 151 · function

```
void UViewportZoomInteraction::OnForceEndCapture()
```

AST · строки 151–155

```
153 Записывает в ZoomDirection значение 0
154 Вызывает OnDragEnd()
```

<a id="sym-1034342"></a>

## UViewportZoomInteraction::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 157 · function

```
void UViewportZoomInteraction::Tick(float InDeltaTime) const
```

AST · строки 157–177

```
159 Если (FEditorViewportClient* EditorViewportClient = GetEditorViewportClient())
161   Если (ZoomDirection != 0)
163     Объявляет — const bool bZoomIn = ZoomDirection > 0;
164     Если (EditorViewportClient->IsPerspective())
166       Вызывает PerspectiveZoom(bZoomIn)
168     Иначе
171       Вызывает OrthographicZoom(bZoomIn, 0.25f, true)
176 Вызывает UViewportInteraction::Tick(InDeltaTime)
```

<a id="sym-1034343"></a>

## UViewportZoomInteraction::OrthographicZoom

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 179 · function

```
void UViewportZoomInteraction::OrthographicZoom(bool bInZoomIn,float InZoomMultiplier,bool bInForceZoomToCenter) const
```

AST · строки 179–283

```
181 Объявляет — FEditorViewportClient* EditorViewportClient = GetEditorViewportClient();
182 Если (!EditorViewportClient)
184   Завершает вызов без значения
187 Если (const FViewport* const Viewport = EditorViewportClient->Viewport)
189   Объявляет — constexpr float Scale = 1.0f;
192   Объявляет — float NewOrthoRatio = 1.0f + ((25.0f * Scale) / CAMERA_ZOOM_DAMPEN) * InZoomMultiplier;
193   Если (!bInZoomIn)
195     Записывает в NewOrthoRatio значение 1.0f / NewOrthoRatio
199   Объявляет — int32 ViewportWidth = Viewport->GetSizeXY().X;
200   Объявляет — int32 ViewportHeight = Viewport->GetSizeXY().Y;
202   Объявляет — FVector OldOffsetFromCenter;
204   Объявляет — const bool bCenterZoomAroundCursor = GetDefault<ULevelEditorViewportSettings>()->bCenterZoomAroundCursor;
206   Если (bCenterZoomAroundCursor && !bInForceZoomToCenter)
212     Объявляет — int32 CenterX = Viewport->GetMouseX();
213     Объявляет — int32 CenterY = Viewport->GetMouseY();
222     Объявляет — int32 DeltaFromCenterX = -(CenterX - (ViewportWidth >> 1));
223     Объявляет — int32 DeltaFromCenterY = (CenterY - (ViewportHeight >> 1));
225     Выбор ветви — switch (EditorViewportClient->GetViewportType())
227       Ветка LVT_OrthoTop
228         Вызывает OldOffsetFromCenter.Set(-DeltaFromCenterY, -DeltaFromCenterX, 0.0f)
229         Выходит из ближайшего цикла или switch — break;
230       Ветка LVT_OrthoLeft
231         Вызывает OldOffsetFromCenter.Set(DeltaFromCenterX, 0.0f, DeltaFromCenterY)
232         Выходит из ближайшего цикла или switch — break;
233       Ветка LVT_OrthoBack
234         Вызывает OldOffsetFromCenter.Set(0.0f, DeltaFromCenterX, DeltaFromCenterY)
235         Выходит из ближайшего цикла или switch — break;
236       Ветка LVT_OrthoBottom
237         Вызывает OldOffsetFromCenter.Set(-DeltaFromCenterY, DeltaFromCenterX, 0.0f)
238         Выходит из ближайшего цикла или switch — break;
239       Ветка LVT_OrthoRight
240         Вызывает OldOffsetFromCenter.Set(-DeltaFromCenterX, 0.0f, DeltaFromCenterY)
241         Выходит из ближайшего цикла или switch — break;
242       Ветка LVT_OrthoFront
243         Вызывает OldOffsetFromCenter.Set(0.0f, -DeltaFromCenterX, DeltaFromCenterY)
244         Выходит из ближайшего цикла или switch — break;
245       Ветка LVT_OrthoFreelook
247         Выходит из ближайшего цикла или switch — break;
248       Ветка LVT_Perspective
249         Выходит из ближайшего цикла или switch — break;
254   Объявляет — const float OldUnitsPerPixel = EditorViewportClient->GetOrthoUnitsPerPixel(Viewport);
257   Объявляет — const float Zoom = EditorViewportClient->GetOrthoZoom() * NewOrthoRatio;
259   Объявляет — const float MinOrthoZoom = static_cast<float>( FMath::Max(GetDefault<ULevelEditorViewportSettings>()->MinimumOrthographicZoom, MIN_ORTHOZOOM) );
263   Вызывает EditorViewportClient->SetOrthoZoom(static_cast<float>(FMath::Clamp(Zoom, MinOrthoZoom, MAX_ORTHOZOOM)))
265   Если (bCenterZoomAroundCursor)
268     Объявляет — const FVector FinalDelta = (EditorViewportClient->GetOrthoUnitsPerPixel(Viewport) - OldUnitsPerPixel) * OldOffsetFromCenter;
272     Вызывает EditorViewportClient->SetViewLocation(EditorViewportClient->GetViewLocation() + FinalDelta)
275   Объявляет — constexpr bool bInvalidateViews = true;
278   Вызывает EditorViewportClient->UpdateLinkedOrthoViewports(bInvalidateViews)
279   Вызывает EditorViewportClient->Invalidate(true, true)
281   Вызывает UE_LOGF(LogITFViewportInteractions, Verbose, "ITF CAMERA ORTHO ZOOM")
```

<a id="sym-1034344"></a>

## UViewportZoomInteraction::PerspectiveZoom

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 285 · function

```
void UViewportZoomInteraction::PerspectiveZoom(bool bInZoomIn) const
```

AST · строки 285–317

```
287 Объявляет — FEditorViewportClient* EditorViewportClient = GetEditorViewportClient();
288 Если (!EditorViewportClient)
290   Завершает вызов без значения
294 Объявляет — FVector Drag;
296 Объявляет — const FRotator& ViewRotation = EditorViewportClient->GetViewRotation();
297 Записывает в Drag.X значение FMath::Cos(ViewRotation.Yaw * PI / 180.0f) * FMath::Cos(ViewRotation.Pitch * PI / 180.0f)
298 Записывает в Drag.Y значение FMath::Sin(ViewRotation.Yaw * PI / 180.0f) * FMath::Cos(ViewRotation.Pitch * PI / 180.0f)
299 Записывает в Drag.Z значение FMath::Sin(ViewRotation.Pitch * PI / 180.0f)
301 Если (bInZoomIn)
303   Записывает в Drag значение -Drag
306 Объявляет — const float CameraSpeed = EditorViewportClient->GetCameraSpeedSettings().GetCurrentSpeed();
307 Обновляет Drag операцией *= с CameraSpeed * 32.0f
309 Объявляет — constexpr bool bDollyCamera = true;
310 Вызывает EditorViewportClient->MoveViewportCamera(Drag, FRotator::ZeroRotator, bDollyCamera)
312 Вызывает FEditorDelegates::OnDollyPerspectiveCamera.Broadcast(Drag, EditorViewportClient->ViewIndex)
314 Вызывает EditorViewportClient->Invalidate(true, true)
316 Вызывает UE_LOGF(LogITFViewportInteractions, Verbose, "ITF CAMERA PERSPECTIVE ZOOM")
```

<a id="sym-1034345"></a>

## UViewportZoomInteraction::MouseWheelZoom

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 319 · function

```
void UViewportZoomInteraction::MouseWheelZoom(bool bInZoomIn) const
```

AST · строки 319–332

```
321 Если (const FEditorViewportClient* EditorViewportClient = GetEditorViewportClient())
323   Если (EditorViewportClient->IsPerspective())
325     Вызывает PerspectiveZoom(bInZoomIn)
327   Иначе
329     Вызывает OrthographicZoom(bInZoomIn)
```

<a id="sym-1034346"></a>

## UViewportZoomInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 334 · function

```
void UViewportZoomInteraction::OnDragStart()
```

AST · строки 334–343

```
336 Вызывает UE_LOGF(LogITFViewportInteractions, Verbose, "ORTHO ZOOM LMB + RMB 1")
338 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
340   Вызывает BehaviorSource->SetMouseCursorOverride(EMouseCursor::None)
341   Вызывает BehaviorSource->SetIsMouseLooking(true)
```

<a id="sym-1034347"></a>

## UViewportZoomInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 345 · function

```
void UViewportZoomInteraction::OnDragEnd()
```

AST · строки 345–354

```
347 Вызывает UE_LOGF(LogITFViewportInteractions, Verbose, "ORTHO ZOOM LMB + RMB 0")
349 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
351   Вызывает BehaviorSource->ClearMouseCursorOverride()
352   Вызывает BehaviorSource->SetIsMouseLooking(false)
```

<a id="sym-1034348"></a>

## UViewportZoomInteraction::OnClickDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/ViewportInteractions/ViewportZoomInteraction.cpp, строка 356 · function

```
void UViewportZoomInteraction::OnClickDrag(const FVector2D & InDelta)
```

AST · строки 356–365

```
358 Если (FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient())
360   Объявляет — const ULevelEditorViewportSettings* Settings = GetDefault<ULevelEditorViewportSettings>();
361   Объявляет — const float Direction = Settings->bInvertRightMouseDollyYAxis ? -1.0f : 1.0f;
362   Объявляет — FVector LocationDelta(0.0f, 0.0f, -InDelta.Y - InDelta.X);
363   Обновляет EditorViewportClient->GetViewportNavigationHelper()->OrbitDelta операцией += с LocationDelta * Direction
```

<a id="sym-1034349"></a>

## CoordinateSystemMaskLocals::GetCoordinateSystemDisplayName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.cpp, строка 17 · function

```
FText CoordinateSystemMaskLocals::GetCoordinateSystemDisplayName(const ECoordSystem InCoordinateSystem)
```

AST · строки 17–32

```
19 Выбор ветви — switch (InCoordinateSystem)
21   Ветка COORD_World
22     Возвращает LOCTEXT("COORD_World", "World")
23   Ветка COORD_Local
24     Возвращает LOCTEXT("COORD_Local", "Local")
25   Ветка COORD_Parent
26     Возвращает LOCTEXT("COORD_Parent", "Parent")
27   Ветка COORD_Explicit
28     Возвращает LOCTEXT("COORD_Explicit", "Explicit")
29   Ветка default
30     Возвращает FText::GetEmpty()
```

<a id="sym-1034350"></a>

## CoordinateSystemMaskLocals::GetCoordinateSystemTooltipText

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.cpp, строка 35 · function

```
FText CoordinateSystemMaskLocals::GetCoordinateSystemTooltipText(const ECoordSystem InCoordinateSystem)
```

AST · строки 35–50

```
37 Выбор ветви — switch (InCoordinateSystem)
39   Ветка COORD_World
40     Возвращает LOCTEXT("COORD_World_Tooltip", "Transform relative to the world origin.")
41   Ветка COORD_Local
42     Возвращает LOCTEXT("COORD_Local_Tooltip", "Transform relative to the selected object's local axes.")
43   Ветка COORD_Parent
44     Возвращает LOCTEXT("COORD_Parent_Tooltip", "Transform relative to the parent object's axes.")
45   Ветка COORD_Explicit
46     Возвращает LOCTEXT("COORD_Explicit_Tooltip", "Transform relative to an explicitly set coordinate frame.")
47   Ветка default
48     Возвращает FText::GetEmpty()
```

<a id="sym-1034351"></a>

## CoordinateSystemMaskLocals::GetIconFromCoordinateSystem

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.cpp, строка 52 · function

```
FSlateIcon CoordinateSystemMaskLocals::GetIconFromCoordinateSystem(ECoordSystem InCoordinateSystem)
```

AST · строки 52–83

```
54 Выбор ветви — switch (InCoordinateSystem)
56   Ветка COORD_World
58     Объявляет — static FName WorldIcon("EditorViewport.RelativeCoordinateSystem_World");
59     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), WorldIcon)
62   Ветка COORD_Parent
64     Объявляет — static const FName ParentIcon("EditorViewport.RelativeCoordinateSystem_Parent");
65     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), ParentIcon)
68   Ветка COORD_Explicit
70     Объявляет — static const FName ExplicitIcon("EditorViewport.RelativeCoordinateSystem_Explicit");
71     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), ExplicitIcon)
74   Ветка COORD_Local
76     Объявляет — static FName LocalIcon("EditorViewport.RelativeCoordinateSystem_Local");
77     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), LocalIcon)
80   Ветка default
81     Возвращает FSlateIcon()
```

<a id="sym-1034352"></a>

## ENUM_RANGE_BY_COUNT

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.cpp, строка 86 · prototype

```
ENUM_RANGE_BY_COUNT(ECoordSystem,ECoordSystem::COORD_Max)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-1034353"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.cpp, строка 90 · function

```
SLATE_IMPLEMENT_WIDGET(SCoordinateSystemBitmask)
```

Передаёт управление SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION с аргументами AttributeInitializer, ValueAttribute, EInvalidateWidgetReason::Paint. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 90–94

```
93 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, ValueAttribute, EInvalidateWidgetReason::Paint)
```

<a id="sym-1034354"></a>

## SCoordinateSystemBitmask::SCoordinateSystemBitmask

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.cpp, строка 96 · function

```
SCoordinateSystemBitmask::SCoordinateSystemBitmask()
```

AST · строки 96–99

```
97 Инициализирует — : ValueAttribute(*this, INDEX_NONE)
98 Пустое тело функции.
```

<a id="sym-1034355"></a>

## SCoordinateSystemBitmask::Construct

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.cpp, строка 101 · function

```
void SCoordinateSystemBitmask::Construct(const FArguments & InArgs)
```

AST · строки 101–267

```
103 Вызывает ValueAttribute.Assign(*this, InArgs._Value)
104 Записывает в OnSetValue значение InArgs._OnSetValue
106 Объявляет — auto CreateBitmaskFlagsArray = [ValuesToHide = InArgs._ValuesToHide]() { TArray<FCoordinateSystemFlagInfo> Flags; Flags.Empty(ECoordSystem::COORD_Max); auto AddFlag = [&Flags](ECoordSystem InCoordSystem, bool bIsEditable) { using namespace CoordinateSystemMaskLocals; FCoordinateSystemFlagInfo& Flag = Flags.AddDefaulted_GetRef(); Flag.Value = (1 << static_cast<int32>(InCoordSystem)); Flag.DisplayName = GetCoordinateSystemDisplayName(InCoordSystem); Flag.ToolTipText = GetCoordinateSystemTooltipText(InCoordSystem); Flag.Icon = GetIconFromCoordinateSystem(InCoordSystem); Flag.bIsEditable = bIsEditable; }; for (ECoordSystem CoordSystemValue : TEnumRange<ECoordSystem>()) { if (ValuesToHide.Contains(CoordSystemValue)) { continue; } AddFlag(CoordSystemValue, true); } // @todo: only allow changing explicit, until EditorTRS -> EditorITF if (FCoordinateSystemFlagInfo* ParentFlag = Flags.FindByKey(COORD_Parent)) { ParentFlag->bIsEditable = false; } return Flags; };
142 Объявляет — const FComboBoxStyle& ComboBoxStyle = FCoreStyle::Get().GetWidgetStyle<FComboBoxStyle>("ComboBox");
144 Объявляет — auto GetComboButtonText = [this, CreateBitmaskFlagsArray]() -> FText { TOptional<int32> Value = GetValue(); if (Value.IsSet()) { int32 BitmaskValue = Value.GetValue(); if (BitmaskValue != 0) { TArray<FCoordinateSystemFlagInfo> BitmaskFlags = CreateBitmaskFlagsArray(); TArray<FText> SetFlags; SetFlags.Reserve(BitmaskFlags.Num()); for (const FCoordinateSystemFlagInfo& FlagInfo : BitmaskFlags) { if ((Value.GetValue() & FlagInfo.Value) != 0) { SetFlags.Add(FlagInfo.DisplayName); } } if (SetFlags.Num() > 3) { SetFlags.SetNum(3); SetFlags.Add(FText::FromString(TEXT("..."))); } return FText::Join(FText::FromString(TEXT(" | ")), SetFlags); } return LOCTEXT("CoordSystemBitmaskNoFlagsSet", "(No Coordinate Systems)"); } else { return LOCTEXT("CoordSystemBitmaskUndetermined", "Multiple Values"); } };
183 Вызывает SAssignNew(PrimaryWidget, SComboButton) .ComboButtonStyle(&ComboBoxStyle.ComboButtonStyle) .ToolTipText_Lambda([this, CreateBitmaskFlagsArray]() { TOptional<int32> Value = GetValue(); if (Value.IsSet()) { TArray<FCoordinateSystemFlagInfo> BitmaskFlags = CreateBitmaskFlagsArray(); TArray<FText> SetFlags; SetFlags.Reserve(BitmaskFlags.Num()); for (const FCoordinateSystemFlagInfo& FlagInfo : BitmaskFlags) { if ((Value.GetValue() & FlagInfo.Value) != 0) { SetFlags.Add(FlagInfo.DisplayName); } } return FText::Join(FText::FromString(TEXT(" | ")), SetFlags); } return FText::GetEmpty(); }) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda(GetComboButtonText) ] .OnGetMenuContent_Lambda([this, CreateBitmaskFlagsArray]() { FMenuBuilder MenuBuilder(false, nullptr); TArray<FCoordinateSystemFlagInfo> BitmaskFlags = CreateBitmaskFlagsArray(); for (int32 FlagIndex = 0; FlagIndex < BitmaskFlags.Num(); ++FlagIndex) { const FCoordinateSystemFlagInfo FlagInfo = BitmaskFlags[FlagIndex]; MenuBuilder.AddMenuEntry( BitmaskFlags[FlagIndex].DisplayName, BitmaskFlags[FlagIndex].ToolTipText, BitmaskFlags[FlagIndex].Icon, FUIAction ( FExecuteAction::CreateLambda([this, FlagInfo]() { // Don't allow toggling non-editable flags if (!FlagInfo.bIsEditable) { return; } TOptional<int32> Value = GetValue(); if (Value.IsSet()) { SetValue(Value.GetValue() ^ FlagInfo.Value); } }), FCanExecuteAction::CreateLambda([FlagInfo]() { return FlagInfo.bIsEditable; }), FIsActionChecked::CreateLambda([this, FlagInfo]() -> bool { TOptional<int32> Value = GetValue(); if (Value.IsSet()) { return (Value.GetValue() & FlagInfo.Value) != 0; } return false; }) ), NAME_None, EUserInterfaceActionType::Check); } return MenuBuilder.MakeWidget(); })
263 Операция — ChildSlot [ PrimaryWidget.ToSharedRef() ]
```

<a id="sym-1034356"></a>

## SCoordinateSystemBitmask::Construct::__anone3c621180102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.cpp, строка 107 · function

```
SCoordinateSystemBitmask::Construct::__anone3c621180102()
```

Лямбда AST · строки 107–140

```
106 Захват лямбды — [ValuesToHide = InArgs._ValuesToHide]
108 Объявляет — TArray<FCoordinateSystemFlagInfo> Flags;
109 Вызывает Flags.Empty(ECoordSystem::COORD_Max)
111 Объявляет — auto AddFlag = [&Flags](ECoordSystem InCoordSystem, bool bIsEditable) { using namespace CoordinateSystemMaskLocals; FCoordinateSystemFlagInfo& Flag = Flags.AddDefaulted_GetRef(); Flag.Value = (1 << static_cast<int32>(InCoordSystem)); Flag.DisplayName = GetCoordinateSystemDisplayName(InCoordSystem); Flag.ToolTipText = GetCoordinateSystemTooltipText(InCoordSystem); Flag.Icon = GetIconFromCoordinateSystem(InCoordSystem); Flag.bIsEditable = bIsEditable; };
123 Перебор — for (ECoordSystem CoordSystemValue : TEnumRange<ECoordSystem>())
125   Если (ValuesToHide.Contains(CoordSystemValue))
127     Переходит к следующей итерации — continue;
130   Вызывает AddFlag(CoordSystemValue, true)
134 Если (FCoordinateSystemFlagInfo* ParentFlag = Flags.FindByKey(COORD_Parent))
136   Записывает в ParentFlag->bIsEditable значение false
139 Возвращает Flags
```

<a id="sym-1034357"></a>

## SCoordinateSystemBitmask::Construct::__anone3c621180102::__anone3c621180202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.cpp, строка 112 · function

```
SCoordinateSystemBitmask::Construct::__anone3c621180102::__anone3c621180202(ECoordSystem InCoordSystem, bool bIsEditable)
```

Лямбда AST · строки 112–121

```
111 Захват лямбды — [&Flags]
113 Объявляет — using namespace CoordinateSystemMaskLocals;
115 Объявляет — FCoordinateSystemFlagInfo& Flag = Flags.AddDefaulted_GetRef();
116 Записывает в Flag.Value значение (1 << static_cast<int32>(InCoordSystem))
117 Записывает в Flag.DisplayName значение GetCoordinateSystemDisplayName(InCoordSystem)
118 Записывает в Flag.ToolTipText значение GetCoordinateSystemTooltipText(InCoordSystem)
119 Записывает в Flag.Icon значение GetIconFromCoordinateSystem(InCoordSystem)
120 Записывает в Flag.bIsEditable значение bIsEditable
```

<a id="sym-1034358"></a>

## SCoordinateSystemBitmask::Construct::__anone3c621180302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.cpp, строка 145 · function

```
FText SCoordinateSystemBitmask::Construct::__anone3c621180302()
```

Лямбда AST · строки 145–180

```
144 Захват лямбды — [this, CreateBitmaskFlagsArray]
146 Объявляет — TOptional<int32> Value = GetValue();
147 Если (Value.IsSet())
149   Объявляет — int32 BitmaskValue = Value.GetValue();
150   Если (BitmaskValue != 0)
152     Объявляет — TArray<FCoordinateSystemFlagInfo> BitmaskFlags = CreateBitmaskFlagsArray();
154     Объявляет — TArray<FText> SetFlags;
155     Вызывает SetFlags.Reserve(BitmaskFlags.Num())
157     Перебор — for (const FCoordinateSystemFlagInfo& FlagInfo : BitmaskFlags)
159       Если ((Value.GetValue() & FlagInfo.Value) != 0)
161         Вызывает SetFlags.Add(FlagInfo.DisplayName)
165     Если (SetFlags.Num() > 3)
167       Вызывает SetFlags.SetNum(3)
168       Вызывает SetFlags.Add(FText::FromString(TEXT("...")))
171     Возвращает FText::Join(FText::FromString(TEXT(" | ")), SetFlags)
174   Возвращает LOCTEXT("CoordSystemBitmaskNoFlagsSet", "(No Coordinate Systems)")
176 Иначе
178   Возвращает LOCTEXT("CoordSystemBitmaskUndetermined", "Multiple Values")
```

<a id="sym-1034359"></a>

## SCoordinateSystemBitmask::Construct::__anone3c621180402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.cpp, строка 186 · function

```
SCoordinateSystemBitmask::Construct::__anone3c621180402()
```

Лямбда AST · строки 186–207

```
185 Захват лямбды — [this, CreateBitmaskFlagsArray]
187 Объявляет — TOptional<int32> Value = GetValue();
188 Если (Value.IsSet())
190   Объявляет — TArray<FCoordinateSystemFlagInfo> BitmaskFlags = CreateBitmaskFlagsArray();
192   Объявляет — TArray<FText> SetFlags;
193   Вызывает SetFlags.Reserve(BitmaskFlags.Num())
195   Перебор — for (const FCoordinateSystemFlagInfo& FlagInfo : BitmaskFlags)
197     Если ((Value.GetValue() & FlagInfo.Value) != 0)
199       Вызывает SetFlags.Add(FlagInfo.DisplayName)
203   Возвращает FText::Join(FText::FromString(TEXT(" | ")), SetFlags)
206 Возвращает FText::GetEmpty()
```

<a id="sym-1034360"></a>

## SCoordinateSystemBitmask::Construct::__anone3c621180502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.cpp, строка 215 · function

```
SCoordinateSystemBitmask::Construct::__anone3c621180502()
```

Лямбда AST · строки 215–261

```
214 Захват лямбды — [this, CreateBitmaskFlagsArray]
216 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
218 Объявляет — TArray<FCoordinateSystemFlagInfo> BitmaskFlags = CreateBitmaskFlagsArray();
219 Цикл — for (int32 FlagIndex = 0; FlagIndex < BitmaskFlags.Num(); ++FlagIndex)
221   Объявляет — const FCoordinateSystemFlagInfo FlagInfo = BitmaskFlags[FlagIndex];
222   Вызывает MenuBuilder.AddMenuEntry( BitmaskFlags[FlagIndex].DisplayName, BitmaskFlags[FlagIndex].ToolTipText, BitmaskFlags[FlagIndex].Icon, FUIAction ( FExecuteAction::CreateLambda([this, FlagInfo]() { // Don't allow toggling non-editable flags if (!FlagInfo.bIsEditable) { return; } TOptional<int32> Value = GetValue(); if (Value.IsSet()) { SetValue(Value.GetValue() ^ FlagInfo.Value); } }), FCanExecuteAction::CreateLambda([FlagInfo]() { return FlagInfo.bIsEditable; }), FIsActionChecked::CreateLambda([this, FlagInfo]() -> bool { TOptional<int32> Value = GetValue(); if (Value.IsSet()) { return (Value.GetValue() & FlagInfo.Value) != 0; } return false; }) ), NAME_None, EUserInterfaceActionType::Check)
260 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1034361"></a>

## SCoordinateSystemBitmask::Construct::__anone3c621180502::__anone3c621180602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.cpp, строка 229 · function

```
SCoordinateSystemBitmask::Construct::__anone3c621180502::__anone3c621180602()
```

Лямбда AST · строки 229–241

```
228 Захват лямбды — [this, FlagInfo]
231 Если (!FlagInfo.bIsEditable)
233   Завершает вызов без значения
236 Объявляет — TOptional<int32> Value = GetValue();
237 Если (Value.IsSet())
239   Вызывает SetValue(Value.GetValue() ^ FlagInfo.Value)
```

<a id="sym-1034362"></a>

## SCoordinateSystemBitmask::Construct::__anone3c621180502::__anone3c621180702

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.cpp, строка 243 · function

```
SCoordinateSystemBitmask::Construct::__anone3c621180502::__anone3c621180702()
```

Лямбда AST · строки 243–245

```
242 Захват лямбды — [FlagInfo]
244 Возвращает FlagInfo.bIsEditable
```

<a id="sym-1034363"></a>

## SCoordinateSystemBitmask::Construct::__anone3c621180502::__anone3c621180802

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.cpp, строка 247 · function

```
bool SCoordinateSystemBitmask::Construct::__anone3c621180502::__anone3c621180802()
```

Лямбда AST · строки 247–254

```
246 Захват лямбды — [this, FlagInfo]
248 Объявляет — TOptional<int32> Value = GetValue();
249 Если (Value.IsSet())
251   Возвращает (Value.GetValue() & FlagInfo.Value) != 0
253 Возвращает false
```

<a id="sym-1034364"></a>

## SCoordinateSystemBitmask::GetValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.cpp, строка 269 · function

```
TOptional<int32> SCoordinateSystemBitmask::GetValue() const
```

Возвращает результат ValueAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает ValueAttribute.Get()
```

<a id="sym-1034365"></a>

## SCoordinateSystemBitmask::SetValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.cpp, строка 274 · function

```
void SCoordinateSystemBitmask::SetValue(int32 NewValue)
```

AST · строки 274–280

```
276 Если (NewValue != GetValue())
278   Вызывает OnSetValue.ExecuteIfBound(NewValue)
```

<a id="sym-1034366"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.h, строка 15 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–15

```
15 Возвращает true
```

<a id="sym-1034367"></a>

## SCoordinateSystemBitmask::FCoordinateSystemFlagInfo::operator ==

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.h, строка 37 · function

```
bool SCoordinateSystemBitmask::FCoordinateSystemFlagInfo::operator ==(const ECoordSystem InCoordSystemValue) const
```

AST · строки 37–40

```
39 Возвращает Value == (1 << static_cast<int32>(InCoordSystemValue))
```

<a id="sym-1034368"></a>

## SCoordinateSystemBitmask::SLATE_BEGIN_ARGS

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.h, строка 44 · function

```
SCoordinateSystemBitmask::SLATE_BEGIN_ARGS(SCoordinateSystemBitmask)
```

AST · строки 44–46

```
45 Инициализирует — : _Value(INDEX_NONE)
46 Пустое тело функции.
```

<a id="sym-1034369"></a>

## SCoordinateSystemBitmask::SLATE_ARGUMENT

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.h, строка 47 · prototype

```
SCoordinateSystemBitmask::SLATE_ARGUMENT(TSet<ECoordSystem>,ValuesToHide)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1034370"></a>

## SCoordinateSystemBitmask::Construct

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.h, строка 54 · prototype

```
void SCoordinateSystemBitmask::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034355)

<a id="sym-1034371"></a>

## SCoordinateSystemBitmask::GetValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.h, строка 58 · prototype

```
TOptional<int32> SCoordinateSystemBitmask::GetValue() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034364)

Комментарий исходника

```
Gets the current bitmask value from the property.
```

<a id="sym-1034372"></a>

## SCoordinateSystemBitmask::SetValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SCoordinateSystemMask.h, строка 61 · prototype

```
void SCoordinateSystemBitmask::SetValue(int32 NewValue)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034365)

Комментарий исходника

```
Commits a new bitmask value to the property.
```

<a id="sym-1034373"></a>

## GizmoSettingsLocals::RemoveDefaultJson

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 46 · prototype

```
bool GizmoSettingsLocals::RemoveDefaultJson(const JsonType & InDefaultJson,const JsonType & InOutJson)
```

Комментарий исходника

```
@return true if one or more fields removed.
```

<a id="sym-1034374"></a>

## GizmoSettingsLocals::RemoveDefaultJson

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 49 · prototype

```
bool GizmoSettingsLocals::RemoveDefaultJson(const TSharedPtr<FJsonValue> & InDefaultJson,const TSharedPtr<FJsonValue> & InOutJson)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034377)

<a id="sym-1034375"></a>

## GizmoSettingsLocals::RemoveDefaultJson

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 52 · prototype

```
bool GizmoSettingsLocals::RemoveDefaultJson(const TArray<TSharedPtr<FJsonValue>> & InDefaultJson,const TArray<TSharedPtr<FJsonValue>> & InOutJson)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034378)

<a id="sym-1034376"></a>

## GizmoSettingsLocals::RemoveDefaultJson

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 55 · prototype

```
bool GizmoSettingsLocals::RemoveDefaultJson(const TSharedPtr<FJsonObject> & InDefaultJson,const TSharedPtr<FJsonObject> & InOutJson)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034379)

<a id="sym-1034377"></a>

## GizmoSettingsLocals::RemoveDefaultJson

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 58 · function

```
bool GizmoSettingsLocals::RemoveDefaultJson(const TSharedPtr<FJsonValue> & InDefaultJson,const TSharedPtr<FJsonValue> & InOutJson)
```

AST · строки 58–87

```
60 Объявляет — bool bAnyFieldsRemoved = false;
61 Выбор ветви — switch (InDefaultJson->Type)
63   Ветка EJson::Array
64     Обновляет bAnyFieldsRemoved операцией |= с RemoveDefaultJson(InDefaultJson->AsArray(), InOutJson->AsArray())
65     Выходит из ближайшего цикла или switch — break;
67   Ветка EJson::Object
68     Обновляет bAnyFieldsRemoved операцией |= с RemoveDefaultJson(InDefaultJson->AsObject(), InOutJson->AsObject())
69     Выходит из ближайшего цикла или switch — break;
71   Ветка EJson::None
72   Ветка EJson::Null
73   Ветка EJson::String
74   Ветка EJson::Number
75   Ветка EJson::Boolean
76     Если (!FJsonValue::CompareEqual(*InOutJson, *InDefaultJson))
78       Записывает в bAnyFieldsRemoved значение true
80     Выходит из ближайшего цикла или switch — break;
82   Ветка default
83     Выходит из ближайшего цикла или switch — break;
86 Возвращает bAnyFieldsRemoved
```

<a id="sym-1034378"></a>

## GizmoSettingsLocals::RemoveDefaultJson

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 90 · function

```
bool GizmoSettingsLocals::RemoveDefaultJson(const TArray<TSharedPtr<FJsonValue>> & InDefaultJson,const TArray<TSharedPtr<FJsonValue>> & InOutJson)
```

AST · строки 90–108

```
92 Объявляет — bool bAnyFieldsRemoved = false;
93 Если (InDefaultJson.Num() != InOutJson.Num())
95   Возвращает false
98 Цикл — for (int32 ValueIndex = 0; ValueIndex < InDefaultJson.Num(); ++ValueIndex)
100   Объявляет — const TSharedPtr<FJsonValue>& DefaultJsonFieldValue = InDefaultJson[ValueIndex];
101   Объявляет — const TSharedPtr<FJsonValue>& JsonFieldValue = InOutJson[ValueIndex];
102   Обновляет bAnyFieldsRemoved операцией |= с RemoveDefaultJson(DefaultJsonFieldValue, JsonFieldValue)
107 Возвращает bAnyFieldsRemoved
```

<a id="sym-1034379"></a>

## GizmoSettingsLocals::RemoveDefaultJson

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 111 · function

```
bool GizmoSettingsLocals::RemoveDefaultJson(const TSharedPtr<FJsonObject> & InDefaultJson,const TSharedPtr<FJsonObject> & InOutJson)
```

AST · строки 111–133

```
113 Объявляет — bool bAnyFieldsRemoved = false;
114 Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& JsonFieldPair : InDefaultJson->Values)
116   Объявляет — const FJsonObject::FStringType& JsonFieldName = JsonFieldPair.Key;
117   Объявляет — const TSharedPtr<FJsonValue>& DefaultJsonFieldValue = JsonFieldPair.Value;
118   Если (TSharedPtr<FJsonValue> JsonFieldValue = InOutJson->TryGetField(JsonFieldName))
120     Если (RemoveDefaultJson(DefaultJsonFieldValue, JsonFieldValue))
122       Если (JsonFieldValue->Type != EJson::Object && JsonFieldValue->Type != EJson::Array)
124         Вызывает InOutJson->RemoveField(JsonFieldName)
127       Записывает в bAnyFieldsRemoved значение true
132 Возвращает bAnyFieldsRemoved
```

<a id="sym-1034380"></a>

## FGizmoSettingsDisplayManager::OverrideCreateCategoryNodes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 141 · function

```
TOptional<bool> FGizmoSettingsDisplayManager::OverrideCreateCategoryNodes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 141–144

```
143 Возвращает true
```

<a id="sym-1034381"></a>

## FGizmoSettingsObjectFilter::FGizmoSettingsObjectFilter

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 150 · function

```
FGizmoSettingsObjectFilter::FGizmoSettingsObjectFilter()
```

AST · строки 150–153

```
152 Записывает в DisplayManager значение MakeShared<FGizmoSettingsDisplayManager>()
```

<a id="sym-1034382"></a>

## FGizmoSettingsObjectFilter::FilterObjects

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 155 · function

```
TArray<FDetailsViewObjectRoot> FGizmoSettingsObjectFilter::FilterObjects(const TArray<UObject * > & SourceObjects)
```

AST · строки 155–161

```
157 Объявляет — TArray<FDetailsViewObjectRoot> Roots;
158 Вызывает Roots.Emplace(SourceObjects)
160 Возвращает Roots
```

<a id="sym-1034383"></a>

## SGizmoSettings::~SGizmoSettings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 164 · function

```
SGizmoSettings::~SGizmoSettings()
```

AST · строки 164–173

```
166 Если (StyleDetailsView.IsValid())
168   Вызывает StyleDetailsView->OnFinishedChangingProperties().RemoveAll(this)
169   Вызывает StyleDetailsView.Reset()
172 Вызывает FCoreUObjectDelegates::OnObjectTransacted.RemoveAll(this)
```

<a id="sym-1034384"></a>

## SGizmoSettings::Construct

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 175 · function

```
void SGizmoSettings::Construct(const FArguments & InArgs)
```

AST · строки 175–395

```
177 Записывает в CVarDebugDraw значение MakeShared<TCVarToggle<bool>>(TEXT("Gizmos.DebugDraw"))
179 Объявляет — auto MakeCVarToggleButton = [](const TSharedPtr<TCVarToggle<bool>>& InCVarToggle, const FString& InLabel) { return SNew(SCheckBox) .Type(ESlateCheckBoxType::Type::ToggleButton) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckBox")) .IsChecked_Lambda([WeakCVarToggle = InCVarToggle.ToWeakPtr()]() { if (const TSharedPtr<TCVarToggle<bool>> CVarToggle = WeakCVarToggle.Pin()) { return CVarToggle->GetValue() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([WeakCVarToggle = InCVarToggle.ToWeakPtr()](const ECheckBoxState& InCheckState) { if (const TSharedPtr<TCVarToggle<bool>> CVarToggle = WeakCVarToggle.Pin()) { return CVarToggle->SetValue(InCheckState == ECheckBoxState::Checked); } }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(InLabel)) ] ]; };
213 Записывает в TabSwitcher значение SNew(SWidgetSwitcher) + SWidgetSwitcher::Slot() [ MakeStyleDetailsView() ] + SWidgetSwitcher::Slot() [ MakeInteractionDetailsView() ] + SWidgetSwitcher::Slot() [ MakeDebugDetailsView() ]
231 Объявляет — TSharedRef<SWidget> TogglePropertyViewWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SCheckBox) .IsChecked_Lambda([]() { const UTransformGizmoEditorSettings* Settings = GetDefault<UTransformGizmoEditorSettings>(); return Settings->bUseEditorTRSGizmo ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([](ECheckBoxState InCheckState) { const bool bEnable = (InCheckState == ECheckBoxState::Checked); UTransformGizmoEditorSettings* Settings = GetMutableDefault<UTransformGizmoEditorSettings>(); Settings->bUseEditorTRSGizmo = bEnable; Settings->SetUseExperimentalGizmo(bEnable); Settings->SaveConfig(); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("EnableEditorTRSGizmo", "Enable EditorTRS Gizmo (5.8+)")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) ];
262 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Left) .Padding(0.0f, 8.0f) [ TogglePropertyViewWidget ] + SVerticalBox::Slot() .Padding(0.0f, 8.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(FText::FromString(TEXT("Editor Settings"))) .OnClicked_Lambda([]() -> FReply { const UTransformGizmoEditorSettings* TransformGizmoEditorSettings = GetDefault<UTransformGizmoEditorSettings>(); FModuleManager::LoadModuleChecked<ISettingsModule>("Settings") .ShowViewer(TransformGizmoEditorSettings->GetContainerName(), TransformGizmoEditorSettings->GetCategoryName(), TransformGizmoEditorSettings->GetSectionName()); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f, 0.0f)) .VAlign(VAlign_Center) [ MakeCVarToggleButton(CVarDebugDraw, TEXT("Debug Draw")) ] // + SHorizontalBox::Slot() // .AutoWidth() // .Padding(FMargin(2.0f, 0.0f)) // .VAlign(VAlign_Center) // [ // MakeCVarToggleButton(CVarDebugHitDraw, TEXT("Debug Hit")) // ] ] + SVerticalBox::Slot() .Padding(0.0f, 8.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(FText::FromString(TEXT("Export Settings"))) .OnClicked(this, &SGizmoSettings::SaveSettings) .IsEnabled(this, &SGizmoSettings::IsGizmoEnabled) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(FText::FromString(TEXT("Import Settings"))) .OnClicked(this, &SGizmoSettings::LoadSettings) .IsEnabled(this, &SGizmoSettings::IsGizmoEnabled) ] + SHorizontalBox::Slot() .FillContentWidth(1.0f, 0.01f) .HAlign(HAlign_Fill) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(SButton) .Text(FText::FromString(TEXT("Reset All Settings"))) .OnClicked(this, &SGizmoSettings::ResetSettings) .IsEnabled(this, &SGizmoSettings::IsGizmoEnabled) ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ // Details tab switcher, details view stack SNew(SVerticalBox) .IsEnabled(this, &SGizmoSettings::IsGizmoEnabled) + SVerticalBox::Slot() .AutoHeight() [ SNew(SSegmentedControl<int32>) .Value(0) .OnValueChanged_Lambda([Switcher = TabSwitcher](int32 InValue) { Switcher->SetActiveWidgetIndex(InValue); }) + SSegmentedControl<int32>::Slot(0) .Text(LOCTEXT("StyleTab", "Style")) .Icon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "MeshPaint.Brush").GetIcon()) + SSegmentedControl<int32>::Slot(1) .Text(LOCTEXT("InteractionTab", "Interaction")) .Icon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.EnableViewportHoverFeedback").GetIcon()) + SSegmentedControl<int32>::Slot(2) .Text(LOCTEXT("DebugTab", "Debug")) .Icon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Debug").GetIcon()) ] + SVerticalBox::Slot() .FillHeight(1.0f) .HAlign(HAlign_Fill) [ TabSwitcher.ToSharedRef() ] ] ]
```

<a id="sym-1034385"></a>

## SGizmoSettings::Construct::__anon43b16b960102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 180 · function

```
SGizmoSettings::Construct::__anon43b16b960102(const TSharedPtr<TCVarToggle<bool>>& InCVarToggle, const FString& InLabel)
```

Лямбда AST · строки 180–211

```
179 Захват лямбды — []
181 Возвращает SNew(SCheckBox) .Type(ESlateCheckBoxType::Type::ToggleButton) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckBox")) .IsChecked_Lambda([WeakCVarToggle = InCVarToggle.ToWeakPtr()]() { if (const TSharedPtr<TCVarToggle<bool>> CVarToggle = WeakCVarToggle.Pin()) { return CVarToggle->GetValue() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([WeakCVarToggle = InCVarToggle.ToWeakPtr()](const ECheckBoxState& InCheckState) { if (const TSharedPtr<TCVarToggle<bool>> CVarToggle = WeakCVarToggle.Pin()) { return CVarToggle->SetValue(InCheckState == ECheckBoxState::Checked); } }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(InLabel)) ] ]
```

<a id="sym-1034386"></a>

## SGizmoSettings::Construct::__anon43b16b960102::__anon43b16b960202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 185 · function

```
SGizmoSettings::Construct::__anon43b16b960102::__anon43b16b960202()
```

Лямбда AST · строки 185–192

```
184 Захват лямбды — [WeakCVarToggle = InCVarToggle.ToWeakPtr()]
186 Если (const TSharedPtr<TCVarToggle<bool>> CVarToggle = WeakCVarToggle.Pin())
188   Возвращает CVarToggle->GetValue() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
191 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1034387"></a>

## SGizmoSettings::Construct::__anon43b16b960102::__anon43b16b960302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 194 · function

```
SGizmoSettings::Construct::__anon43b16b960102::__anon43b16b960302(const ECheckBoxState& InCheckState)
```

Лямбда AST · строки 194–199

```
193 Захват лямбды — [WeakCVarToggle = InCVarToggle.ToWeakPtr()]
195 Если (const TSharedPtr<TCVarToggle<bool>> CVarToggle = WeakCVarToggle.Pin())
197   Возвращает CVarToggle->SetValue(InCheckState == ECheckBoxState::Checked)
```

<a id="sym-1034388"></a>

## SGizmoSettings::Construct::__anon43b16b960402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 240 · function

```
SGizmoSettings::Construct::__anon43b16b960402()
```

Лямбда AST · строки 240–243

```
239 Захват лямбды — []
241 Объявляет — const UTransformGizmoEditorSettings* Settings = GetDefault<UTransformGizmoEditorSettings>();
242 Возвращает Settings->bUseEditorTRSGizmo ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1034389"></a>

## SGizmoSettings::Construct::__anon43b16b960502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 245 · function

```
SGizmoSettings::Construct::__anon43b16b960502(ECheckBoxState InCheckState)
```

Лямбда AST · строки 245–251

```
244 Захват лямбды — []
246 Объявляет — const bool bEnable = (InCheckState == ECheckBoxState::Checked);
247 Объявляет — UTransformGizmoEditorSettings* Settings = GetMutableDefault<UTransformGizmoEditorSettings>();
248 Записывает в Settings->bUseEditorTRSGizmo значение bEnable
249 Вызывает Settings->SetUseExperimentalGizmo(bEnable)
250 Вызывает Settings->SaveConfig()
```

<a id="sym-1034390"></a>

## SGizmoSettings::Construct::__anon43b16b960602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 289 · function

```
FReply SGizmoSettings::Construct::__anon43b16b960602()
```

Лямбда AST · строки 289–295

```
288 Захват лямбды — []
290 Объявляет — const UTransformGizmoEditorSettings* TransformGizmoEditorSettings = GetDefault<UTransformGizmoEditorSettings>();
291 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings") .ShowViewer(TransformGizmoEditorSettings->GetContainerName(), TransformGizmoEditorSettings->GetCategoryName(), TransformGizmoEditorSettings->GetSectionName())
294 Возвращает FReply::Handled()
```

<a id="sym-1034391"></a>

## SGizmoSettings::Construct::__anon43b16b960702

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 370 · function

```
SGizmoSettings::Construct::__anon43b16b960702(int32 InValue)
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — [Switcher = TabSwitcher]
371 Вызывает Switcher->SetActiveWidgetIndex(InValue)
```

<a id="sym-1034392"></a>

## SGizmoSettings::MakeStyleDetailsView

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 397 · function

```
TSharedRef<SWidget> SGizmoSettings::MakeStyleDetailsView()
```

AST · строки 397–408

```
399 Возвращает MakeDetailsView<FTransformGizmoStyleCustomization>( [](UTransformGizmoEditorSettings* InSettings) { TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>( FTransformGizmoStyle::StaticStruct(), reinterpret_cast<uint8*>(&const_cast<FTransformGizmoStyle&>(InSettings->GizmosParameters.Style))); return StructOnScope; }) .ToSharedRef()
```

<a id="sym-1034393"></a>

## SGizmoSettings::MakeStyleDetailsView::__anon43b16b960802

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 401 · function

```
SGizmoSettings::MakeStyleDetailsView::__anon43b16b960802(UTransformGizmoEditorSettings* InSettings)
```

Лямбда AST · строки 401–406

```
400 Захват лямбды — []
402 Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>( FTransformGizmoStyle::StaticStruct(), reinterpret_cast<uint8*>(&const_cast<FTransformGizmoStyle&>(InSettings->GizmosParameters.Style)));
405 Возвращает StructOnScope
```

<a id="sym-1034394"></a>

## SGizmoSettings::MakeInteractionDetailsView

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 410 · function

```
TSharedRef<SWidget> SGizmoSettings::MakeInteractionDetailsView()
```

AST · строки 410–421

```
412 Возвращает MakeDetailsView<FTransformGizmoInteractionCustomization>( [](UTransformGizmoEditorSettings* InSettings) { TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>( FTransformGizmoInteraction::StaticStruct(), reinterpret_cast<uint8*>(&const_cast<FTransformGizmoInteraction&>(InSettings->GizmosParameters.Interaction))); return StructOnScope; }) .ToSharedRef()
```

<a id="sym-1034395"></a>

## SGizmoSettings::MakeInteractionDetailsView::__anon43b16b960902

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 414 · function

```
SGizmoSettings::MakeInteractionDetailsView::__anon43b16b960902(UTransformGizmoEditorSettings* InSettings)
```

Лямбда AST · строки 414–419

```
413 Захват лямбды — []
415 Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>( FTransformGizmoInteraction::StaticStruct(), reinterpret_cast<uint8*>(&const_cast<FTransformGizmoInteraction&>(InSettings->GizmosParameters.Interaction)));
418 Возвращает StructOnScope
```

<a id="sym-1034396"></a>

## SGizmoSettings::MakeDebugDetailsView

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 423 · function

```
TSharedRef<SWidget> SGizmoSettings::MakeDebugDetailsView()
```

AST · строки 423–434

```
425 Возвращает MakeDetailsView<FGizmoDebugSettingsCustomization>( [](UTransformGizmoEditorSettings* InSettings) { TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>( FGizmoDebugSettings::StaticStruct(), reinterpret_cast<uint8*>(&const_cast<FGizmoDebugSettings&>(InSettings->GizmosParameters.Debug))); return StructOnScope; }) .ToSharedRef()
```

<a id="sym-1034397"></a>

## SGizmoSettings::MakeDebugDetailsView::__anon43b16b960a02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 427 · function

```
SGizmoSettings::MakeDebugDetailsView::__anon43b16b960a02(UTransformGizmoEditorSettings* InSettings)
```

Лямбда AST · строки 427–432

```
426 Захват лямбды — []
428 Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>( FGizmoDebugSettings::StaticStruct(), reinterpret_cast<uint8*>(&const_cast<FGizmoDebugSettings&>(InSettings->GizmosParameters.Debug)));
431 Возвращает StructOnScope
```

<a id="sym-1034398"></a>

## SGizmoSettings::MakeDetailsView

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 436 · function

```
TSharedPtr<IDetailsView> SGizmoSettings::MakeDetailsView(TUniqueFunction<TSharedPtr<FStructOnScope> (UTransformGizmoEditorSettings *)> && InStructProvider,FOnGetDetailCustomizationInstance InCustomizationGetter)
```

AST · строки 436–484

```
440 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
442 Объявляет — FDetailsViewArgs DetailsViewArgs;
443 Записывает в DetailsViewArgs.bAllowSearch значение true
444 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
445 Записывает в DetailsViewArgs.bShowSectionSelector значение true
446 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение false
447 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение true
448 Записывает в DetailsViewArgs.bShowKeyablePropertiesOption значение false
449 Записывает в DetailsViewArgs.bShowAnimatedPropertiesOption значение false
450 Записывает в DetailsViewArgs.bShowHiddenPropertiesWhilePlayingOption значение false
451 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ObjectsUseNameArea
452 Записывает в DetailsViewArgs.bHideSelectionTip значение true
453 Записывает в DetailsViewArgs.NotifyHook значение this
454 Записывает в DetailsViewArgs.bShowOptions значение true
455 Записывает в DetailsViewArgs.StyleKey значение MakeShared<FDetailsViewStyleKey>(FDetailsViewStyleKeys::Card())
456 Записывает в DetailsViewArgs.ObjectFilter значение MakeShared<FGizmoSettingsObjectFilter>()
458 Если (!FCoreUObjectDelegates::OnObjectTransacted.IsBoundToObject(this))
460   Вызывает FCoreUObjectDelegates::OnObjectTransacted.AddSP(this, &SGizmoSettings::OnObjectTransacted)
463 Объявляет — TSharedPtr<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
469 Вызывает DetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateSP(this, &SGizmoSettings::IsPropertyVisible))
471 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout( UTransformGizmoEditorSettings::StaticClass(), InCustomizationGetter)
475 Вызывает DetailsView->SetObject(GetMutableDefault<UTransformGizmoEditorSettings>(), true)
477 Вызывает DetailsView->OnFinishedChangingProperties().AddSPLambda( DetailsView.Get(), [](const FPropertyChangedEvent& PropertyChangedEvent){ GetMutableDefault<UTransformGizmoEditorSettings>()->SaveConfig(); })
483 Возвращает DetailsView
```

<a id="sym-1034399"></a>

## SGizmoSettings::MakeDetailsView::__anon43b16b960b02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 479 · function

```
SGizmoSettings::MakeDetailsView::__anon43b16b960b02(const FPropertyChangedEvent& PropertyChangedEvent)
```

Лямбда AST · строки 479–481

```
479 Захват лямбды — []
480 Вызывает GetMutableDefault<UTransformGizmoEditorSettings>()->SaveConfig()
```

<a id="sym-1034400"></a>

## SGizmoSettings::IsPropertyVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 486 · function

```
bool SGizmoSettings::IsPropertyVisible(const FPropertyAndParent & InPropertyAndParent)
```

AST · строки 486–508

```
488 Объявляет — static TArray<FName> VisibleTopLevelPropertyNames{ "Style", "Interaction", "Debug" };
494 Если (VisibleTopLevelPropertyNames.Contains(InPropertyAndParent.Property.GetFName()))
496   Возвращает true
499 Перебор — for (const FProperty* ParentProperty : InPropertyAndParent.ParentProperties)
501   Если (ParentProperty && VisibleTopLevelPropertyNames.Contains(ParentProperty->GetFName()))
503     Возвращает true
507 Возвращает true
```

<a id="sym-1034401"></a>

## SGizmoSettings::NotifyPreChange

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 510 · function

```
void SGizmoSettings::NotifyPreChange(FEditPropertyChain * InPropertyAboutToChange)
```

AST · строки 510–512

```
511 Пустое тело функции.
```

<a id="sym-1034402"></a>

## SGizmoSettings::NotifyPostChange

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 514 · function

```
void SGizmoSettings::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FEditPropertyChain * InPropertyThatChanged)
```

Передаёт управление BroadcastGizmoParametersChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 514–517

```
516 Вызывает BroadcastGizmoParametersChanged()
```

<a id="sym-1034403"></a>

## SGizmoSettings::OnObjectTransacted

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 519 · function

```
void SGizmoSettings::OnObjectTransacted(UObject * InObject,const FTransactionObjectEvent & InTransactionObjectEvent)
```

AST · строки 519–527

```
521 Если (InObject && InObject->GetClass() == UTransformGizmoEditorSettings::StaticClass() && InTransactionObjectEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
524   Вызывает GetMutableDefault<UTransformGizmoEditorSettings>()->SaveConfig()
525   Вызывает BroadcastGizmoParametersChanged()
```

<a id="sym-1034404"></a>

## SGizmoSettings::BroadcastGizmoParametersChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 529 · function

```
void SGizmoSettings::BroadcastGizmoParametersChanged() const
```

AST · строки 529–533

```
531 Вызывает UEditorInteractiveGizmoManager::OnGizmosParametersChangedDelegate().Broadcast( GetDefault<UTransformGizmoEditorSettings>()->GizmosParameters)
```

<a id="sym-1034405"></a>

## SGizmoSettings::IsGizmoEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 535 · function

```
bool SGizmoSettings::IsGizmoEnabled() const
```

AST · строки 535–538

```
537 Возвращает GetDefault<UTransformGizmoEditorSettings>()->bUseEditorTRSGizmo
```

<a id="sym-1034406"></a>

## SGizmoSettings::SetGizmoEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 540 · function

```
FReply SGizmoSettings::SetGizmoEnabled(const bool bInEnabled)
```

AST · строки 540–548

```
542 Объявляет — UTransformGizmoEditorSettings* Settings = GetMutableDefault<UTransformGizmoEditorSettings>();
543 Записывает в Settings->bUseEditorTRSGizmo значение bInEnabled
544 Вызывает Settings->SetUseExperimentalGizmo(bInEnabled)
545 Вызывает Settings->SaveConfig()
547 Возвращает FReply::Handled()
```

<a id="sym-1034407"></a>

## SGizmoSettings::SaveSettings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 550 · function

```
FReply SGizmoSettings::SaveSettings()
```

AST · строки 550–625

```
552 Объявляет — auto MakeJsonObject = [](const FTransformGizmoStyle& InStyle, const FTransformGizmoInteraction& InInteraction) -> TSharedPtr<FJsonObject> { TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); const TSharedPtr<FJsonObject> StyleJsonObject = FJsonObjectConverter::UStructToJsonObject(InStyle); JsonObject->SetObjectField(TEXT("Style"), StyleJsonObject); const TSharedPtr<FJsonObject> InteractionJsonObject = FJsonObjectConverter::UStructToJsonObject(InInteraction); JsonObject->SetObjectField(TEXT("Interaction"), InteractionJsonObject); return JsonObject; };
565 Объявляет — TSharedPtr<FJsonObject> DefaultJsonObject = MakeJsonObject(FTransformGizmoStyle(), FTransformGizmoInteraction());
567 Объявляет — const UTransformGizmoEditorSettings* Settings = GetDefault<UTransformGizmoEditorSettings>();
568 Объявляет — TSharedPtr<FJsonObject> SettingsJsonObject = MakeJsonObject(Settings->GizmosParameters.Style, Settings->GizmosParameters.Interaction);
569 Вызывает SettingsJsonObject->SetNumberField(TEXT("Version"), GizmoSettingsLocals::CurrentSettingsVersion)
573 Если (SettingsJsonObject)
575   Объявляет — FString FilePath;
579   Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
580   Если (DesktopPlatform == nullptr)
582     Возвращает FReply::Handled()
585   Объявляет — const FString DefaultPath = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_SAVE);
586   Объявляет — const FString DefaultFilename = TEXT("GizmoSettings.json");
587   Объявляет — const FString FileTypes = TEXT("JSON Files (*.json)|*.json");
590   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
591   Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
595   Объявляет — TArray<FString> OutFiles;
596   Если (!DesktopPlatform->SaveFileDialog( ParentWindowHandle, TEXT("Export Settings to Json"), DefaultPath, DefaultFilename, FileTypes, EFileDialogFlags::None, OutFiles) || OutFiles.IsEmpty())
606     Возвращает FReply::Handled()
609   Записывает в FilePath значение OutFiles.Last()
612   Объявляет — FString JsonString;
613   Если (!FJsonSerializer::Serialize(SettingsJsonObject.ToSharedRef(), TJsonWriterFactory<>::Create(&JsonString, 0)))
615     Возвращает FReply::Unhandled()
618   Если (FFileHelper::SaveStringToFile(JsonString, *FilePath))
620     Возвращает FReply::Handled()
624 Возвращает FReply::Unhandled()
```

<a id="sym-1034408"></a>

## SGizmoSettings::SaveSettings::__anon43b16b960c02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 553 · function

```
TSharedPtr<FJsonObject> SGizmoSettings::SaveSettings::__anon43b16b960c02(const FTransformGizmoStyle& InStyle, const FTransformGizmoInteraction& InInteraction)
```

Лямбда AST · строки 553–563

```
552 Захват лямбды — []
554 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
556 Объявляет — const TSharedPtr<FJsonObject> StyleJsonObject = FJsonObjectConverter::UStructToJsonObject(InStyle);
557 Вызывает JsonObject->SetObjectField(TEXT("Style"), StyleJsonObject)
559 Объявляет — const TSharedPtr<FJsonObject> InteractionJsonObject = FJsonObjectConverter::UStructToJsonObject(InInteraction);
560 Вызывает JsonObject->SetObjectField(TEXT("Interaction"), InteractionJsonObject)
562 Возвращает JsonObject
```

<a id="sym-1034409"></a>

## SGizmoSettings::LoadSettings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 627 · function

```
FReply SGizmoSettings::LoadSettings()
```

AST · строки 627–733

```
629 Объявляет — FString FilePath;
633 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
634 Если (DesktopPlatform == nullptr)
636   Возвращает FReply::Handled()
639 Объявляет — const FString DefaultPath = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN);
640 Объявляет — const FString DefaultFilename = TEXT("GizmoSettings.json");
641 Объявляет — const FString FileTypes = TEXT("JSON Files (*.json)|*.json");
644 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
645 Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
649 Объявляет — TArray<FString> OutFiles;
650 Если (!DesktopPlatform->OpenFileDialog( ParentWindowHandle, TEXT("Import Settings from Json"), DefaultPath, DefaultFilename, FileTypes, EFileDialogFlags::None, OutFiles) || OutFiles.IsEmpty())
660   Возвращает FReply::Handled()
663 Записывает в FilePath значение OutFiles.Last()
666 Объявляет — UTransformGizmoEditorSettings* Settings = GetMutableDefault<UTransformGizmoEditorSettings>();
668 Объявляет — FString JsonString;
669 Если (!FFileHelper::LoadFileToString(JsonString, *FilePath))
671   Возвращает FReply::Unhandled()
674 Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
675 Если (!FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(JsonString), RootJsonObject))
677   Возвращает FReply::Unhandled()
680 Объявляет — auto BroadcastPropertyChanged = [Settings]() { FProperty* RootProperty = FindFProperty<FProperty>(FGizmosParameters::StaticStruct(), GET_MEMBER_NAME_CHECKED(FGizmosParameters, Style)); FEditPropertyChain PropertyChain; PropertyChain.AddHead(RootProperty); FPropertyChangedEvent ChangedEvent(RootProperty, EPropertyChangeType::ValueSet); FPropertyChangedChainEvent ChangedChainEvent(PropertyChain, ChangedEvent); Settings->PostEditChangeChainProperty(ChangedChainEvent); };
693 Вызывает ResetSettings()
695 Объявляет — int32 Version = INDEX_NONE;
696 Если (RootJsonObject->TryGetNumberField(TEXT("Version"), Version))
698   Объявляет — const TSharedPtr<FJsonObject>* StyleJsonObject = nullptr;
699   Если (RootJsonObject->TryGetObjectField(TEXT("Style"), StyleJsonObject))
701     Вызывает FJsonObjectConverter::JsonObjectToUStruct(StyleJsonObject->ToSharedRef(), &Settings->GizmosParameters.Style)
704   Объявляет — const TSharedPtr<FJsonObject>* InteractionJsonObject = nullptr;
705   Если (RootJsonObject->TryGetObjectField(TEXT("Interaction"), InteractionJsonObject))
707     Вызывает FJsonObjectConverter::JsonObjectToUStruct(InteractionJsonObject->ToSharedRef(), &Settings->GizmosParameters.Interaction)
710   Объявляет — const TSharedPtr<FJsonObject>* DebugJsonObject = nullptr;
711   Если (RootJsonObject->TryGetObjectField(TEXT("Debug"), DebugJsonObject))
713     Вызывает FJsonObjectConverter::JsonObjectToUStruct(DebugJsonObject->ToSharedRef(), &Settings->GizmosParameters.Debug)
716   Вызывает BroadcastPropertyChanged()
717   Вызывает BroadcastGizmoParametersChanged()
719   Возвращает FReply::Handled()
721 Иначе
724   Если (FJsonObjectConverter::JsonObjectToUStruct(RootJsonObject.ToSharedRef(), &Settings->GizmosParameters.Style))
726     Вызывает BroadcastPropertyChanged()
728     Возвращает FReply::Handled()
732 Возвращает FReply::Unhandled()
```

<a id="sym-1034410"></a>

## SGizmoSettings::LoadSettings::__anon43b16b960d02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 681 · function

```
SGizmoSettings::LoadSettings::__anon43b16b960d02()
```

Лямбда AST · строки 681–690

```
680 Захват лямбды — [Settings]
682 Объявляет — FProperty* RootProperty = FindFProperty<FProperty>(FGizmosParameters::StaticStruct(), GET_MEMBER_NAME_CHECKED(FGizmosParameters, Style));
684 Объявляет — FEditPropertyChain PropertyChain;
685 Вызывает PropertyChain.AddHead(RootProperty)
687 Объявляет — FPropertyChangedEvent ChangedEvent(RootProperty, EPropertyChangeType::ValueSet);
688 Объявляет — FPropertyChangedChainEvent ChangedChainEvent(PropertyChain, ChangedEvent);
689 Вызывает Settings->PostEditChangeChainProperty(ChangedChainEvent)
```

<a id="sym-1034411"></a>

## SGizmoSettings::ResetSettings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 735 · function

```
FReply SGizmoSettings::ResetSettings()
```

AST · строки 735–760

```
737 Объявляет — UTransformGizmoEditorSettings* Settings = GetMutableDefault<UTransformGizmoEditorSettings>();
739 Объявляет — auto BroadcastPropertyChanged = [Settings](const FName InPropertyName) { FProperty* RootProperty = FindFProperty<FProperty>(FGizmosParameters::StaticStruct(), InPropertyName); FEditPropertyChain PropertyChain; PropertyChain.AddHead(RootProperty); FPropertyChangedEvent ChangedEvent(RootProperty, EPropertyChangeType::ValueSet); FPropertyChangedChainEvent ChangedChainEvent(PropertyChain, ChangedEvent); Settings->PostEditChangeChainProperty(ChangedChainEvent); };
751 Записывает в Settings->GizmosParameters.Style значение FTransformGizmoStyle()
752 Записывает в Settings->GizmosParameters.Interaction значение FTransformGizmoInteraction()
755 Вызывает BroadcastPropertyChanged(GET_MEMBER_NAME_CHECKED(FGizmosParameters, Style))
756 Вызывает BroadcastPropertyChanged(GET_MEMBER_NAME_CHECKED(FGizmosParameters, Interaction))
757 Вызывает BroadcastGizmoParametersChanged()
759 Возвращает FReply::Handled()
```

<a id="sym-1034412"></a>

## SGizmoSettings::ResetSettings::__anon43b16b960e02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.cpp, строка 740 · function

```
SGizmoSettings::ResetSettings::__anon43b16b960e02(const FName InPropertyName)
```

Лямбда AST · строки 740–749

```
739 Захват лямбды — [Settings]
741 Объявляет — FProperty* RootProperty = FindFProperty<FProperty>(FGizmosParameters::StaticStruct(), InPropertyName);
743 Объявляет — FEditPropertyChain PropertyChain;
744 Вызывает PropertyChain.AddHead(RootProperty)
746 Объявляет — FPropertyChangedEvent ChangedEvent(RootProperty, EPropertyChangeType::ValueSet);
747 Объявляет — FPropertyChangedChainEvent ChangedChainEvent(PropertyChain, ChangedEvent);
748 Вызывает Settings->PostEditChangeChainProperty(ChangedChainEvent)
```

<a id="sym-1034413"></a>

## SGizmoSettings::SLATE_BEGIN_ARGS

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.h, строка 21 · function

```
SGizmoSettings::SLATE_BEGIN_ARGS(SGizmoSettings)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-1034414"></a>

## SGizmoSettings::~SGizmoSettings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.h, строка 25 · prototype

```
SLATE_END_ARGS () SGizmoSettings::~SGizmoSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1034415"></a>

## SGizmoSettings::Construct

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.h, строка 27 · prototype

```
void SGizmoSettings::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034384)

<a id="sym-1034416"></a>

## SGizmoSettings::MakeStyleDetailsView

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.h, строка 30 · prototype

```
TSharedRef<SWidget> SGizmoSettings::MakeStyleDetailsView()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034392)

<a id="sym-1034417"></a>

## SGizmoSettings::MakeInteractionDetailsView

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.h, строка 31 · prototype

```
TSharedRef<SWidget> SGizmoSettings::MakeInteractionDetailsView()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034394)

<a id="sym-1034418"></a>

## SGizmoSettings::MakeDebugDetailsView

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.h, строка 32 · prototype

```
TSharedRef<SWidget> SGizmoSettings::MakeDebugDetailsView()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034396)

<a id="sym-1034419"></a>

## SGizmoSettings::MakeDetailsView

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.h, строка 34 · prototype

```
TSharedPtr<IDetailsView> SGizmoSettings::MakeDetailsView(TUniqueFunction<TSharedPtr<FStructOnScope> (UTransformGizmoEditorSettings *)> && InStructProvider,FOnGetDetailCustomizationInstance InCustomizationGetter)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034398)

<a id="sym-1034420"></a>

## SGizmoSettings::MakeDetailsView

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.h, строка 37 · function

```
TSharedPtr<IDetailsView> SGizmoSettings::MakeDetailsView(TUniqueFunction<TSharedPtr<FStructOnScope> (UTransformGizmoEditorSettings *)> && InStructProvider)
```

AST · строки 37–42

```
39 Возвращает MakeDetailsView( MoveTemp(InStructProvider), FOnGetDetailCustomizationInstance::CreateLambda([]() -> TSharedRef<IDetailCustomization> { return MakeShared<CustomizationType>(); }))
```

<a id="sym-1034421"></a>

## SGizmoSettings::MakeDetailsView::__anondf26b73b0102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.h, строка 41 · function

```
TSharedRef<IDetailCustomization> SGizmoSettings::MakeDetailsView::__anondf26b73b0102()
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — []
41 Возвращает MakeShared<CustomizationType>()
```

<a id="sym-1034422"></a>

## SGizmoSettings::IsPropertyVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.h, строка 44 · prototype

```
bool SGizmoSettings::IsPropertyVisible(const FPropertyAndParent & InPropertyAndParent)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034400)

<a id="sym-1034423"></a>

## SGizmoSettings::NotifyPreChange

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.h, строка 47 · prototype

```
void SGizmoSettings::NotifyPreChange(FEditPropertyChain * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034401)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-1034424"></a>

## SGizmoSettings::NotifyPostChange

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.h, строка 48 · prototype

```
void SGizmoSettings::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FEditPropertyChain * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034402)

<a id="sym-1034425"></a>

## SGizmoSettings::OnObjectTransacted

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.h, строка 51 · prototype

```
void SGizmoSettings::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & TransactionObjectEvent)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034403)

<a id="sym-1034426"></a>

## SGizmoSettings::BroadcastGizmoParametersChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.h, строка 53 · prototype

```
void SGizmoSettings::BroadcastGizmoParametersChanged() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034404)

<a id="sym-1034427"></a>

## SGizmoSettings::IsGizmoEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.h, строка 55 · prototype

```
bool SGizmoSettings::IsGizmoEnabled() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034405)

<a id="sym-1034428"></a>

## SGizmoSettings::SetGizmoEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.h, строка 56 · prototype

```
FReply SGizmoSettings::SetGizmoEnabled(const bool bInEnabled)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034406)

<a id="sym-1034429"></a>

## SGizmoSettings::SaveSettings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.h, строка 58 · prototype

```
FReply SGizmoSettings::SaveSettings()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034407)

<a id="sym-1034430"></a>

## SGizmoSettings::LoadSettings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.h, строка 59 · prototype

```
FReply SGizmoSettings::LoadSettings()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034409)

<a id="sym-1034431"></a>

## SGizmoSettings::ResetSettings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoSettings.h, строка 62 · prototype

```
FReply SGizmoSettings::ResetSettings()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034411)

Комментарий исходника

```
Resets style and interaction.
```

<a id="sym-1034432"></a>

## UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::Color

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 48 · function

```
const FName & UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::Color()
```

Границы Ctags · строки 48–52

```
50 Объявляет — static FName Color("Color");
51 Возвращает Color
```

<a id="sym-1034433"></a>

## UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::Name

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 54 · function

```
const FName & UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::Name()
```

Границы Ctags · строки 54–58

```
56 Объявляет — static FName Name("Name");
57 Возвращает Name
```

<a id="sym-1034434"></a>

## UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::PartId

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 60 · function

```
const FName & UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::PartId()
```

Границы Ctags · строки 60–64

```
62 Объявляет — static FName PartId("PartId");
63 Возвращает PartId
```

<a id="sym-1034435"></a>

## UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::PreviousState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 66 · function

```
const FName & UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::PreviousState()
```

Границы Ctags · строки 66–70

```
68 Объявляет — static FName PreviousState("Previous State");
69 Возвращает PreviousState
```

<a id="sym-1034436"></a>

## UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::VertexColor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 72 · function

```
const FName & UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::VertexColor()
```

Границы Ctags · строки 72–76

```
74 Объявляет — static FName FillColor("Fill Color");
75 Возвращает FillColor
```

<a id="sym-1034437"></a>

## UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::LineColor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 78 · function

```
const FName & UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::LineColor()
```

Границы Ctags · строки 78–82

```
80 Объявляет — static FName LineColor("Line Color");
81 Возвращает LineColor
```

<a id="sym-1034438"></a>

## UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::Material

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 84 · function

```
const FName & UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::Material()
```

Границы Ctags · строки 84–88

```
86 Объявляет — static FName Material("Material");
87 Возвращает Material
```

<a id="sym-1034439"></a>

## UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::State

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 90 · function

```
const FName & UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::State()
```

Границы Ctags · строки 90–94

```
92 Объявляет — static FName State("State");
93 Возвращает State
```

<a id="sym-1034440"></a>

## UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::Visibility

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 96 · function

```
FName & UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::Visibility()
```

Границы Ctags · строки 96–100

```
98 Объявляет — static FName Visibility("Visibility");
99 Возвращает Visibility
```

<a id="sym-1034441"></a>

## UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::Selected

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 102 · function

```
FName & UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::Selected()
```

Границы Ctags · строки 102–106

```
104 Объявляет — static FName Selected("Selected");
105 Возвращает Selected
```

<a id="sym-1034442"></a>

## UE::Editor::GizmoSettings::Private::GetTransformPartName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 109 · function

```
FName UE::Editor::GizmoSettings::Private::GetTransformPartName(const ETransformGizmoPartIdentifier InPartId)
```

AST · строки 109–131

```
111 Объявляет — static TArray<FName> ValueNames;
114 Если (ValueNames.IsEmpty())
116   Вызывает ValueNames.Reserve(static_cast<int32>(ETransformGizmoPartIdentifier::Max))
118   Объявляет — UEnum* Enum = StaticEnum<ETransformGizmoPartIdentifier>();
119   Если (Enum)
122     Вызывает ValueNames.Emplace(NAME_None)
123     Цикл — for (int32 ValueIdx = 1; ValueIdx < static_cast<int32>(ETransformGizmoPartIdentifier::Max); ++ValueIdx)
125       Вызывает ValueNames.Emplace(FName(Enum->GetDisplayNameTextByIndex(ValueIdx).ToString()))
130 Возвращает ValueNames[static_cast<int32>(InPartId)]
```

<a id="sym-1034443"></a>

## UE::Editor::GizmoSettings::Private::GetInteractionStateName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 133 · function

```
FName UE::Editor::GizmoSettings::Private::GetInteractionStateName(const EGizmoElementInteractionState InState)
```

AST · строки 133–144

```
135 Объявляет — static TArray<FName> ValueNames = { "None", "Hovering", "Interacting", "Selected", "Subdued" };
143 Возвращает ValueNames[static_cast<int32>(InState)]
```

<a id="sym-1034444"></a>

## FGizmoTreeElementViewModel::Construct

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 149 · function

```
TSharedPtr<FGizmoTreeElementViewModel> FGizmoTreeElementViewModel::Construct(const UGizmoElementBase * InGizmoElement,const TFunction<bool (const uint32)> & InGetSelectedFunc,const TSharedPtr<FGizmoTreeElementViewModel> & InParentViewModel)
```

AST · строки 149–184

```
151 Объявляет — TSharedPtr<FGizmoTreeElementViewModel> ViewModel = MakeShared<FGizmoTreeElementViewModel>();
153 Записывает в ViewModel->WeakGizmoElement значение InGizmoElement
154 Записывает в ViewModel->WeakLineElement значение Cast<UGizmoElementLineBase>(InGizmoElement)
155 Записывает в ViewModel->WeakParent значение InParentViewModel
156 Записывает в ViewModel->Level значение InParentViewModel.IsValid() ? InParentViewModel->GetLevel() + 1 : 0
157 Записывает в ViewModel->Color значение FLinearColor::Transparent
158 Записывает в ViewModel->GetSelectedFunc значение InGetSelectedFunc
160 Если (InGizmoElement)
162   Записывает в ViewModel->UniqueId значение InGizmoElement->GetUniqueID()
164   Записывает в ViewModel->Color значение InGizmoElement->GetVertexColor()
165   Если (ViewModel->Color == FLinearColor::White)
167     Если (InParentViewModel.IsValid())
169       Записывает в ViewModel->Color значение InParentViewModel->GetColor()
172     Если (ViewModel->Color == FLinearColor::White)
174       Записывает в ViewModel->Color значение FLinearColor::Transparent
178   Записывает в ViewModel->OwningPropertyName значение ViewModel->ResolveOwningPropertyName(InGizmoElement)
181 Вызывает ViewModel->PopulateChildren()
183 Возвращает ViewModel
```

<a id="sym-1034445"></a>

## FGizmoTreeElementViewModel::GetLevel

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 186 · function

```
const int32 FGizmoTreeElementViewModel::GetLevel() const
```

AST · строки 186–189

```
188 Возвращает Level
```

<a id="sym-1034446"></a>

## FGizmoTreeElementViewModel::GetColor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 191 · function

```
const FLinearColor FGizmoTreeElementViewModel::GetColor() const
```

AST · строки 191–194

```
193 Возвращает Color
```

<a id="sym-1034447"></a>

## FGizmoTreeElementViewModel::GetPartName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 196 · function

```
const FName FGizmoTreeElementViewModel::GetPartName() const
```

AST · строки 196–215

```
198 Если (const UGizmoElementBase* GizmoElement = WeakGizmoElement.Get())
200   Объявляет — using namespace UE::Editor::GizmoSettings::Private;
202   Объявляет — const FName PartName = GetTransformPartName(static_cast<ETransformGizmoPartIdentifier>(GizmoElement->GetPartIdentifier()));
203   Если (PartName == NAME_None)
205     Если (TSharedPtr<FGizmoTreeElementViewModel> StrongParent = WeakParent.Pin())
207       Возвращает StrongParent->GetPartName()
211   Возвращает PartName
214 Возвращает NAME_None
```

<a id="sym-1034448"></a>

## FGizmoTreeElementViewModel::IsPartInherited

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 217 · function

```
const bool FGizmoTreeElementViewModel::IsPartInherited() const
```

AST · строки 217–236

```
219 Если (const UGizmoElementBase* GizmoElement = WeakGizmoElement.Get())
221   Объявляет — using namespace UE::Editor::GizmoSettings::Private;
223   Объявляет — const FName PartName = GetTransformPartName(static_cast<ETransformGizmoPartIdentifier>(GizmoElement->GetPartIdentifier()));
224   Если (PartName == NAME_None)
226     Если (TSharedPtr<FGizmoTreeElementViewModel> StrongParent = WeakParent.Pin())
228       Возвращает true
232   Возвращает false
235 Возвращает false
```

<a id="sym-1034449"></a>

## FGizmoTreeElementViewModel::GetName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 238 · function

```
const FString FGizmoTreeElementViewModel::GetName() const
```

AST · строки 238–253

```
240 Если (OwningPropertyName.IsEmpty())
242   Если (const UGizmoElementBase* GizmoElement = WeakGizmoElement.Get())
244     Возвращает GizmoElement->GetName()
247 Иначе
249   Возвращает OwningPropertyName
252 Возвращает TEXT("")
```

<a id="sym-1034450"></a>

## FGizmoTreeElementViewModel::GetStateName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 255 · function

```
const FName FGizmoTreeElementViewModel::GetStateName() const
```

AST · строки 255–271

```
257 Если (const UGizmoElementBase* GizmoElement = WeakGizmoElement.Get())
259   Объявляет — EGizmoElementInteractionState ElementState = GizmoElement->GetElementInteractionState();
260   Если (ElementState != CurrentState)
262     Записывает в PreviousState значение CurrentState
263     Записывает в CurrentState значение ElementState
266   Объявляет — using namespace UE::Editor::GizmoSettings::Private;
267   Возвращает GetInteractionStateName(CurrentState)
270 Возвращает NAME_None
```

<a id="sym-1034451"></a>

## FGizmoTreeElementViewModel::GetStateColor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 273 · function

```
const FLinearColor FGizmoTreeElementViewModel::GetStateColor() const
```

AST · строки 273–281

```
275 Если (const UGizmoElementBase* GizmoElement = WeakGizmoElement.Get())
277   Возвращает GetStateColorInternal(GizmoElement->GetElementInteractionState())
280 Возвращает FLinearColor::Transparent
```

<a id="sym-1034452"></a>

## FGizmoTreeElementViewModel::GetPreviousStateName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 283 · function

```
const FName FGizmoTreeElementViewModel::GetPreviousStateName() const
```

AST · строки 283–287

```
285 Объявляет — using namespace UE::Editor::GizmoSettings::Private;
286 Возвращает GetInteractionStateName(PreviousState)
```

<a id="sym-1034453"></a>

## FGizmoTreeElementViewModel::GetPreviousStateColor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 289 · function

```
const FLinearColor FGizmoTreeElementViewModel::GetPreviousStateColor() const
```

AST · строки 289–292

```
291 Возвращает GetStateColorInternal(PreviousState)
291 Операция — ;
```

<a id="sym-1034454"></a>

## FGizmoTreeElementViewModel::IsStateInherited

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 294 · function

```
const bool FGizmoTreeElementViewModel::IsStateInherited() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 294–297

```
296 Возвращает false
```

<a id="sym-1034455"></a>

## FGizmoTreeElementViewModel::IsVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 299 · function

```
const bool FGizmoTreeElementViewModel::IsVisible() const
```

AST · строки 299–318

```
301 Объявляет — bool bIsEnabled = false;
302 Если (const UGizmoElementBase* GizmoElement = WeakGizmoElement.Get())
304   Записывает в bIsEnabled значение GizmoElement->GetVisibleState() && FGizmoElementAccessor::IsEnabledForInteractionState(*GizmoElement)
305   Если (bIsEnabled)
307     Если (TSharedPtr<FGizmoTreeElementViewModel> StrongParent = WeakParent.Pin())
309       Если (!StrongParent->IsVisible())
311         Записывает в bIsEnabled значение false
317 Возвращает bIsEnabled
```

<a id="sym-1034456"></a>

## FGizmoTreeElementViewModel::IsSelected

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 320 · function

```
const bool FGizmoTreeElementViewModel::IsSelected() const
```

AST · строки 320–336

```
322 Объявляет — bool bIsSelected = false;
323 Если (const UGizmoElementBase* GizmoElement = WeakGizmoElement.Get())
325   Если (GetSelectedFunc.IsSet())
327     Записывает в bIsSelected значение GetSelectedFunc(GizmoElement->GetPartIdentifier())
329   Иначе
331     Вызывает UE_LOGF(LogTemp, Warning, "GetSelectedFunc not bound!")
335 Возвращает bIsSelected
```

<a id="sym-1034457"></a>

## FGizmoTreeElementViewModel::GetCurrentVertexColor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 338 · function

```
const FLinearColor FGizmoTreeElementViewModel::GetCurrentVertexColor() const
```

AST · строки 338–367

```
340 Если (const UGizmoElementBase* GizmoElement = WeakGizmoElement.Get())
342   Объявляет — const EGizmoElementInteractionState State = GizmoElement->GetElementInteractionState();
343   Выбор ветви — switch (State)
345     Ветка EGizmoElementInteractionState::None
346       Возвращает GizmoElement->GetVertexColor()
348     Ветка EGizmoElementInteractionState::Hovering
349       Возвращает GizmoElement->GetHoverVertexColor()
351     Ветка EGizmoElementInteractionState::Interacting
352       Возвращает GizmoElement->GetInteractVertexColor()
354     Ветка EGizmoElementInteractionState::Selected
355       Возвращает GizmoElement->GetSelectVertexColor()
357     Ветка EGizmoElementInteractionState::Subdued
358       Возвращает GizmoElement->GetSubdueVertexColor()
360     Ветка EGizmoElementInteractionState::Max
361     Ветка default
362       Возвращает FLinearColor::Transparent
366 Возвращает FLinearColor::Transparent
```

<a id="sym-1034458"></a>

## FGizmoTreeElementViewModel::GetCurrentLineColor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 369 · function

```
const FLinearColor FGizmoTreeElementViewModel::GetCurrentLineColor() const
```

AST · строки 369–398

```
371 Если (const UGizmoElementLineBase* LineElement = WeakLineElement.Get())
373   Объявляет — const EGizmoElementInteractionState State = LineElement->GetElementInteractionState();
374   Выбор ветви — switch (State)
376     Ветка EGizmoElementInteractionState::None
377       Возвращает LineElement->GetLineColor()
379     Ветка EGizmoElementInteractionState::Hovering
380       Возвращает LineElement->GetHoverLineColor()
382     Ветка EGizmoElementInteractionState::Interacting
383       Возвращает LineElement->GetInteractLineColor()
385     Ветка EGizmoElementInteractionState::Selected
386       Возвращает LineElement->GetSelectLineColor()
388     Ветка EGizmoElementInteractionState::Subdued
389       Возвращает LineElement->GetSubdueLineColor()
391     Ветка EGizmoElementInteractionState::Max
392     Ветка default
393       Возвращает FLinearColor::Transparent
397 Возвращает FLinearColor::Transparent
```

<a id="sym-1034459"></a>

## FGizmoTreeElementViewModel::GetCurrentMaterialName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 400 · function

```
const FString FGizmoTreeElementViewModel::GetCurrentMaterialName() const
```

AST · строки 400–437

```
402 Если (const UGizmoElementBase* GizmoElement = WeakGizmoElement.Get())
404   Объявляет — const EGizmoElementInteractionState State = GizmoElement->GetElementInteractionState();
405   Объявляет — const UMaterialInterface* Material = nullptr;
406   Выбор ветви — switch (State)
408     Ветка EGizmoElementInteractionState::None
409       Записывает в Material значение GizmoElement->GetMaterial()
410       Выходит из ближайшего цикла или switch — break;
412     Ветка EGizmoElementInteractionState::Hovering
413       Записывает в Material значение GizmoElement->GetHoverMaterial()
414       Выходит из ближайшего цикла или switch — break;
416     Ветка EGizmoElementInteractionState::Interacting
417       Записывает в Material значение GizmoElement->GetInteractMaterial()
418       Выходит из ближайшего цикла или switch — break;
420     Ветка EGizmoElementInteractionState::Selected
421       Записывает в Material значение GizmoElement->GetSelectMaterial()
422       Выходит из ближайшего цикла или switch — break;
424     Ветка EGizmoElementInteractionState::Subdued
425       Записывает в Material значение GizmoElement->GetSubdueMaterial()
426       Выходит из ближайшего цикла или switch — break;
428     Ветка EGizmoElementInteractionState::Max
429     Ветка default
430       Выходит из ближайшего цикла или switch — break;
433   Возвращает Material ? Material->GetName() : TEXT("")
436 Возвращает TEXT("")
```

<a id="sym-1034460"></a>

## FGizmoTreeElementViewModel::GetChildren

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 439 · function

```
TConstArrayView<TSharedPtr<FGizmoTreeElementViewModel>> FGizmoTreeElementViewModel::GetChildren() const
```

AST · строки 439–442

```
441 Возвращает Children
```

<a id="sym-1034461"></a>

## FGizmoTreeElementViewModel::PopulateChildren

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 444 · function

```
void FGizmoTreeElementViewModel::PopulateChildren()
```

AST · строки 444–460

```
446 Вызывает Children.Reset()
447 Если (const UGizmoElementBase* GizmoElement = WeakGizmoElement.Get())
449   Если (const UGizmoElementGroupBase* GroupElement = Cast<UGizmoElementGroupBase>(GizmoElement))
451     Объявляет — const TConstArrayView<UGizmoElementBase*> SubElements = FGizmoElementAccessor::GetSubElements(*GroupElement);
452     Вызывает Children.Reserve(SubElements.Num())
453     Перебор — for (UGizmoElementBase* SubGizmoElement : SubElements)
455       Объявляет — TSharedPtr<FGizmoTreeElementViewModel> NewItem = FGizmoTreeElementViewModel::Construct(SubGizmoElement, GetSelectedFunc, AsShared());
456       Вызывает Children.Emplace(NewItem)
```

<a id="sym-1034462"></a>

## FGizmoTreeElementViewModel::ResolveOwningPropertyName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 462 · function

```
FString FGizmoTreeElementViewModel::ResolveOwningPropertyName(const UGizmoElementBase * InElement)
```

AST · строки 462–593

```
464 Если (!InElement)
466   Возвращает TEXT("")
469 Объявляет — auto FindPropertyContainingObject = [](const UObject* InObject) -> FProperty* { if (!InObject || !InObject->GetOuter()) { return nullptr; } // Get the containing object UObject* OuterObject = InObject->GetOuter(); if (OuterObject == GetTransientPackage()) { TArray<UObject*> CandidateOuterObjects; for (TObjectIterator<UObject> It; It; ++It) { UObject* CandidateOuter = *It; if (!CandidateOuter || CandidateOuter->IsUnreachable() || CandidateOuter == InObject || CandidateOuter->IsA<UClass>()) { continue; } CandidateOuterObjects.Add(CandidateOuter); } for (UObject* CandidateOuter : CandidateOuterObjects) { if (!IsValid(CandidateOuter)) { continue; } UClass* OuterClass = CandidateOuter->GetClass(); if (!OuterClass) { continue; } for (TFieldIterator<FProperty> PropIt(OuterClass); PropIt; ++PropIt) { FProperty* Property = *PropIt; // Check object properties if (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property)) { if (ObjectProperty->ContainerPtrToValuePtr<void>(CandidateOuter)) { UObject* ReferencedObject = ObjectProperty->GetObjectPropertyValue_InContainer(CandidateOuter); if (ReferencedObject == InObject) { return Property; } } } // Check array properties else if (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property)) { if (FObjectProperty* InnerProperty = CastField<FObjectProperty>(ArrayProperty->Inner)) { FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(CandidateOuter)); for (int32 Index = 0; Index < ArrayHelper.Num(); ++Index) { UObject* ElementObject = InnerProperty->GetObjectPropertyValue(ArrayHelper.GetRawPtr(Index)); if (ElementObject == InObject) { return Property; } } } } } } } else { // Get the object's class UClass* OuterClass = OuterObject->GetClass(); if (!OuterClass) { return nullptr; } // Iterate through properties of the outer object for (TFieldIterator<FProperty> PropIt(OuterClass); PropIt; ++PropIt) { FProperty* Property = *PropIt; // Handle object property if (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property)) { const UObject* ReferencedObject = ObjectProperty->GetObjectPropertyValue_InContainer(OuterObject); if (ReferencedObject == InObject) { return Property; } } // Handle array property of objects else if (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property)) { if (FObjectProperty* ObjProperty = CastField<FObjectProperty>(ArrayProperty->Inner)) { FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(OuterObject)); for (int32 Index = 0; Index < ArrayHelper.Num(); ++Index) { const UObject* ElementObject = ObjProperty->GetObjectPropertyValue(ArrayHelper.GetRawPtr(Index)); if (ElementObject == InObject) { return Property; } } } } } } return nullptr; };
585 Если (FProperty* ContainingProperty = FindPropertyContainingObject(InElement))
588   Возвращает ContainingProperty->GetName()
592 Возвращает InElement->GetName()
```

<a id="sym-1034463"></a>

## FGizmoTreeElementViewModel::ResolveOwningPropertyName::__anon8054c5550102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 470 · function

```
FProperty * FGizmoTreeElementViewModel::ResolveOwningPropertyName::__anon8054c5550102(const UObject* InObject)
```

Лямбда AST · строки 470–583

```
469 Захват лямбды — []
471 Если (!InObject || !InObject->GetOuter())
473   Возвращает nullptr
477 Объявляет — UObject* OuterObject = InObject->GetOuter();
478 Если (OuterObject == GetTransientPackage())
480   Объявляет — TArray<UObject*> CandidateOuterObjects;
481   Цикл — for (TObjectIterator<UObject> It; It; ++It)
483     Объявляет — UObject* CandidateOuter = *It;
484     Если (!CandidateOuter || CandidateOuter->IsUnreachable() || CandidateOuter == InObject || CandidateOuter->IsA<UClass>())
486       Переходит к следующей итерации — continue;
489     Вызывает CandidateOuterObjects.Add(CandidateOuter)
492   Перебор — for (UObject* CandidateOuter : CandidateOuterObjects)
494     Если (!IsValid(CandidateOuter))
496       Переходит к следующей итерации — continue;
499     Объявляет — UClass* OuterClass = CandidateOuter->GetClass();
500     Если (!OuterClass)
502       Переходит к следующей итерации — continue;
505     Цикл — for (TFieldIterator<FProperty> PropIt(OuterClass); PropIt; ++PropIt)
507       Объявляет — FProperty* Property = *PropIt;
510       Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
512         Если (ObjectProperty->ContainerPtrToValuePtr<void>(CandidateOuter))
514           Объявляет — UObject* ReferencedObject = ObjectProperty->GetObjectPropertyValue_InContainer(CandidateOuter);
515           Если (ReferencedObject == InObject)
517             Возвращает Property
522       Иначе
522         Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
524           Если (FObjectProperty* InnerProperty = CastField<FObjectProperty>(ArrayProperty->Inner))
526             Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(CandidateOuter));
527             Цикл — for (int32 Index = 0; Index < ArrayHelper.Num(); ++Index)
529               Объявляет — UObject* ElementObject = InnerProperty->GetObjectPropertyValue(ArrayHelper.GetRawPtr(Index));
530               Если (ElementObject == InObject)
532                 Возвращает Property
540 Иначе
543   Объявляет — UClass* OuterClass = OuterObject->GetClass();
544   Если (!OuterClass)
546     Возвращает nullptr
550   Цикл — for (TFieldIterator<FProperty> PropIt(OuterClass); PropIt; ++PropIt)
552     Объявляет — FProperty* Property = *PropIt;
555     Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
557       Объявляет — const UObject* ReferencedObject = ObjectProperty->GetObjectPropertyValue_InContainer(OuterObject);
558       Если (ReferencedObject == InObject)
560         Возвращает Property
564     Иначе
564       Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
566         Если (FObjectProperty* ObjProperty = CastField<FObjectProperty>(ArrayProperty->Inner))
568           Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(OuterObject));
569           Цикл — for (int32 Index = 0; Index < ArrayHelper.Num(); ++Index)
571             Объявляет — const UObject* ElementObject = ObjProperty->GetObjectPropertyValue(ArrayHelper.GetRawPtr(Index));
572             Если (ElementObject == InObject)
574               Возвращает Property
582 Возвращает nullptr
```

<a id="sym-1034464"></a>

## FGizmoTreeElementViewModel::GetStateColorInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 595 · function

```
const FLinearColor FGizmoTreeElementViewModel::GetStateColorInternal(const EGizmoElementInteractionState InState) const
```

AST · строки 595–612

```
597 Выбор ветви — switch (InState)
599   Ветка EGizmoElementInteractionState::None
600     Возвращает FLinearColor::Transparent
601   Ветка EGizmoElementInteractionState::Hovering
602     Возвращает FLinearColor(0.57f, 0.17f, 0.0f)
603   Ветка EGizmoElementInteractionState::Interacting
604     Возвращает FLinearColor(0.47f, 0.015f, 0.015f)
605   Ветка EGizmoElementInteractionState::Selected
606     Возвращает FLinearColor(0.17f, 0.315f, 0.015f)
607   Ветка EGizmoElementInteractionState::Subdued
608     Возвращает FLinearColor::Gray * 0.5f
609   Ветка default
610     Возвращает FLinearColor::Transparent
```

<a id="sym-1034465"></a>

## FGizmoTreeViewModel::FGizmoTreeContextObjectViewModel::Construct

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 614 · function

```
TSharedPtr<FGizmoTreeViewModel::FGizmoTreeContextObjectViewModel> FGizmoTreeViewModel::FGizmoTreeContextObjectViewModel::Construct(const UObject * InContextObject)
```

Границы Ctags · строки 614–645

```
616 Объявляет — TSharedPtr<FGizmoTreeContextObjectViewModel> ViewModel = MakeShared<FGizmoTreeContextObjectViewModel>();
618 Если (InContextObject)
620   Если (const UClass* ContextObjectClass = InContextObject->GetClass())
622     Записывает в ViewModel->Name значение ContextObjectClass->GetFName()
624     Цикл — for (TFieldIterator<FProperty> PropertyIt(ContextObjectClass, EFieldIterationFlags::IncludeSuper); PropertyIt; ++PropertyIt)
626       Если (const FProperty* Property = *PropertyIt; Property->GetOwnerClass() != UObject::StaticClass())
629         Вызывает ViewModel->PropertyNames.Add(Property->GetFName())
633     Цикл — for (TFieldIterator<UFunction> FunctionIt(ContextObjectClass, EFieldIterationFlags::IncludeSuper); FunctionIt; ++FunctionIt)
635       Если (const UFunction* Function = *FunctionIt; Function->GetOuterUClass() != UObject::StaticClass())
638         Вызывает ViewModel->FunctionNames.Add(Function->GetFName())
644 Возвращает ViewModel
```

<a id="sym-1034466"></a>

## FGizmoTreeViewModel::~FGizmoTreeViewModel

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 647 · function

```
FGizmoTreeViewModel::~FGizmoTreeViewModel()
```

AST · строки 647–653

```
649 Если (IConsoleVariable* DebugDrawCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Gizmos.DebugDraw"), false))
651   Вызывает DebugDrawCVar->OnChangedDelegate().RemoveAll(this)
```

<a id="sym-1034467"></a>

## FGizmoTreeViewModel::Construct

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 655 · function

```
TSharedPtr<FGizmoTreeViewModel> FGizmoTreeViewModel::Construct(const UTransformGizmo * InGizmo)
```

AST · строки 655–694

```
657 Объявляет — TSharedPtr<FGizmoTreeViewModel> ViewModel = MakeShared<FGizmoTreeViewModel>();
659 Записывает в ViewModel->WeakGizmo значение InGizmo
661 Если (IConsoleVariable* DebugDrawCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Gizmos.DebugDraw"), false))
663   Записывает в ViewModel->bIsDebugDrawing значение DebugDrawCVar->GetBool()
664   Вызывает DebugDrawCVar->OnChangedDelegate().AddSP(ViewModel.Get(), &FGizmoTreeViewModel::OnDebugDrawChanged)
667 Если (const UInteractiveGizmoManager* GizmoManager = InGizmo->GetGizmoManager())
669   Если (const UContextObjectStore* ContextObjectStore = GizmoManager->GetContextObjectStore())
671     Объявляет — const FName ContextObjectsPropertyName = "ContextObjects";
672     Если (FProperty* ContextObjectsProperty = ContextObjectStore->StaticClass()->FindPropertyByName(ContextObjectsPropertyName))
674       Если (const FArrayProperty* ContextObjectsArrayProperty = CastField<FArrayProperty>(ContextObjectsProperty))
676         Если (const FObjectProperty* ContextObjectProperty = CastField<FObjectProperty>(ContextObjectsArrayProperty->Inner))
678           Объявляет — FScriptArrayHelper ArrayHelper(ContextObjectsArrayProperty, ContextObjectsProperty->ContainerPtrToValuePtr<void>(ContextObjectStore));
679           Вызывает ViewModel->ContextObjects.Reserve(ArrayHelper.Num())
680           Цикл — for (int32 Index = 0; Index < ArrayHelper.Num(); ++Index)
682             Если (const UObject* ContextObject = ContextObjectProperty->GetObjectPropertyValue(ArrayHelper.GetRawPtr(Index)))
684               Вызывает ViewModel->ContextObjects.Emplace(FGizmoTreeContextObjectViewModel::Construct(ContextObject))
693 Возвращает ViewModel
```

<a id="sym-1034468"></a>

## FGizmoTreeViewModel::GetHitPartName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 696 · function

```
const FName FGizmoTreeViewModel::GetHitPartName() const
```

AST · строки 696–708

```
698 Если (const UTransformGizmo* StrongGizmo = WeakGizmo.Get())
700   Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
701   Объявляет — using namespace UE::Editor::GizmoSettings::Private;
703   Объявляет — const FTransformGizmoAccessor Accessor;
704   Возвращает GetTransformPartName(Accessor.GetLastHitPart(*StrongGizmo))
707 Возвращает NAME_None
```

<a id="sym-1034469"></a>

## FGizmoTreeViewModel::GetLastSelectedPartName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 710 · function

```
const FName FGizmoTreeViewModel::GetLastSelectedPartName() const
```

AST · строки 710–722

```
712 Если (const UTransformGizmo* StrongGizmo = WeakGizmo.Get())
714   Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
715   Объявляет — using namespace UE::Editor::GizmoSettings::Private;
717   Объявляет — const FTransformGizmoAccessor Accessor;
718   Возвращает GetTransformPartName(Accessor.GetLastHitPart(*StrongGizmo))
721 Возвращает NAME_None
```

<a id="sym-1034470"></a>

## FGizmoTreeViewModel::GetLastHoveredPartName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 724 · function

```
const FName FGizmoTreeViewModel::GetLastHoveredPartName() const
```

AST · строки 724–736

```
726 Если (const UTransformGizmo* StrongGizmo = WeakGizmo.Get())
728   Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
729   Объявляет — using namespace UE::Editor::GizmoSettings::Private;
731   Объявляет — const FTransformGizmoAccessor Accessor;
732   Возвращает GetTransformPartName(Accessor.GetLastHitPart(*StrongGizmo))
735 Возвращает NAME_None
```

<a id="sym-1034471"></a>

## FGizmoTreeViewModel::GetLastInteractedPartName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 738 · function

```
const FName FGizmoTreeViewModel::GetLastInteractedPartName() const
```

AST · строки 738–750

```
740 Если (const UTransformGizmo* StrongGizmo = WeakGizmo.Get())
742   Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
743   Объявляет — using namespace UE::Editor::GizmoSettings::Private;
745   Объявляет — const FTransformGizmoAccessor Accessor;
746   Возвращает GetTransformPartName(Accessor.GetLastHitPart(*StrongGizmo))
749 Возвращает NAME_None
```

<a id="sym-1034472"></a>

## FGizmoTreeViewModel::GetLastSubduedPartName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 752 · function

```
const FName FGizmoTreeViewModel::GetLastSubduedPartName() const
```

AST · строки 752–764

```
754 Если (const UTransformGizmo* StrongGizmo = WeakGizmo.Get())
756   Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
757   Объявляет — using namespace UE::Editor::GizmoSettings::Private;
759   Объявляет — const FTransformGizmoAccessor Accessor;
760   Возвращает GetTransformPartName(Accessor.GetLastHitPart(*StrongGizmo))
763 Возвращает NAME_None
```

<a id="sym-1034473"></a>

## FGizmoTreeViewModel::GetInputRay

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 766 · function

```
const FText FGizmoTreeViewModel::GetInputRay() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 766–769

```
768 Возвращает FText()
```

<a id="sym-1034474"></a>

## FGizmoTreeViewModel::GetInputPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 771 · function

```
const FText FGizmoTreeViewModel::GetInputPosition() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 771–774

```
773 Возвращает FText()
```

<a id="sym-1034475"></a>

## FGizmoTreeViewModel::GetContextObjects

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 776 · function

```
const TArray<TSharedPtr<FGizmoTreeViewModel::FGizmoTreeContextObjectViewModel>> & FGizmoTreeViewModel::GetContextObjects() const
```

Границы Ctags · строки 776–779

```
778 Возвращает ContextObjects
```

<a id="sym-1034476"></a>

## FGizmoTreeViewModel::IsDebugDrawing

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 781 · function

```
bool FGizmoTreeViewModel::IsDebugDrawing() const
```

AST · строки 781–784

```
783 Возвращает bIsDebugDrawing
```

<a id="sym-1034477"></a>

## FGizmoTreeViewModel::SetDebugDraw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 786 · function

```
void FGizmoTreeViewModel::SetDebugDraw(const bool bInValue)
```

AST · строки 786–792

```
788 Если (IConsoleVariable* DebugDrawCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Gizmos.DebugDraw"), false))
790   Вызывает DebugDrawCVar->Set(bInValue)
```

<a id="sym-1034478"></a>

## FGizmoTreeViewModel::OnDebugDrawChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 794 · function

```
void FGizmoTreeViewModel::OnDebugDrawChanged(IConsoleVariable * InCVar)
```

AST · строки 794–800

```
796 Если (InCVar)
798   Вызывает bIsDebugDrawing.store(InCVar->GetBool())
```

<a id="sym-1034479"></a>

## SGizmoTreeTableRow::Construct

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 802 · function

```
void SGizmoTreeTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InTreeView)
```

AST · строки 802–811

```
804 Записывает в Item значение InArgs._Item
806 Объявляет — const FSuperRowType::FArguments Args = FSuperRowType::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow"));
810 Вызывает SMultiColumnTableRow<TSharedPtr<FGizmoTreeElementViewModel>>::Construct(Args, InTreeView)
```

<a id="sym-1034480"></a>

## SGizmoTreeTableRow::GenerateWidgetForColumn

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 813 · function

```
TSharedRef<SWidget> SGizmoTreeTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 813–1054

```
815 Объявляет — using namespace UE::Editor::GizmoSettings::Private;
817 Объявляет — TSharedRef<SWidget> ItemWidget = SNullWidget::NullWidget;
819 Если (Item.IsValid())
821   Объявляет — auto MakeStateWidget = [&]( TMemFunPtrType<true, FGizmoTreeElementViewModel, const FName()>::Type InNameGetter, TMemFunPtrType<true, FGizmoTreeElementViewModel, const FLinearColor()>::Type InColorGetter) { return SNew(SBox) .WidthOverride(128.0f) .HeightOverride(16.0f) [ SNew(SBorder) .BorderImage(new FSlateRoundedBoxBrush(FStyleColors::White, 4.0f)) .BorderBackgroundColor_Lambda([WeakItem = Item.ToWeakPtr(), InColorGetter]() { if (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin()) { return FSlateColor(Invoke(InColorGetter, StrongItem.Get())); } return FSlateColor(FLinearColor::Transparent); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ArrowUp")) .Visibility_Lambda([WeakItem = Item.ToWeakPtr()]() { if (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin()) { return StrongItem->IsStateInherited() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text_Lambda([WeakItem = Item.ToWeakPtr(), InNameGetter]() { if (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin()) { return FText::FromName(Invoke(InNameGetter, StrongItem.Get())); } return FText(); }) .ColorAndOpacity_Lambda([WeakItem = Item.ToWeakPtr(), InNameGetter]() -> FSlateColor { if (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin()) { return Invoke(InNameGetter, StrongItem.Get()) == "Hovering" ? FLinearColor::Black : FLinearColor::White; } return FLinearColor::White; }) ] ] ]; };
888   Объявляет — auto MakeColorWidget = [&](TMemFunPtrType<true, FGizmoTreeElementViewModel, const FLinearColor()>::Type InColorGetter) { return SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) [ SNew(SBorder) .Padding(1.0f) .BorderImage(new FSlateRoundedBoxBrush(FStyleColors::White, 4.0f)) .BorderBackgroundColor_Lambda([WeakItem = Item.ToWeakPtr(), InColorGetter]() { if (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin()) { return FSlateColor(Invoke(InColorGetter, StrongItem.Get())); } return FSlateColor(FLinearColor::Transparent); }) ]; };
909   Если (InColumnName == FGizmoTreeColumns::Color())
911     Записывает в ItemWidget значение MakeColorWidget(&FGizmoTreeElementViewModel::GetColor)
913   Иначе
913     Если (InColumnName == FGizmoTreeColumns::PartId())
915       Записывает в ItemWidget значение SNew(SBox) .Padding_Lambda([WeakItem = Item.ToWeakPtr()]() { if (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin()) { return FMargin(static_cast<float>(StrongItem->GetLevel()) * 32.0f, 0.0f, 0.0f, 0.0f); } return FMargin(0); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ArrowUp")) .Visibility_Lambda([WeakItem = Item.ToWeakPtr()]() { if (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin()) { return StrongItem->IsPartInherited() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text_Lambda([WeakItem = Item.ToWeakPtr()]() { if (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin()) { const FName PartName = StrongItem->GetPartName(); if (PartName.IsNone()) { return FText(); } return FText::FromName(PartName); } return FText(); }) ] ]
967     Иначе
967       Если (InColumnName == FGizmoTreeColumns::Name())
969         Записывает в ItemWidget значение SNew(STextBlock) .Text_Lambda([WeakItem = Item.ToWeakPtr()]() { if (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin()) { return FText::FromString(StrongItem->GetName()); } return FText(); })
980       Иначе
980         Если (InColumnName == FGizmoTreeColumns::PreviousState())
982           Записывает в ItemWidget значение MakeStateWidget(&FGizmoTreeElementViewModel::GetPreviousStateName, &FGizmoTreeElementViewModel::GetPreviousStateColor)
984         Иначе
984           Если (InColumnName == FGizmoTreeColumns::State())
986             Записывает в ItemWidget значение MakeStateWidget(&FGizmoTreeElementViewModel::GetStateName, &FGizmoTreeElementViewModel::GetStateColor)
988           Иначе
988             Если (InColumnName == FGizmoTreeColumns::VertexColor())
990               Записывает в ItemWidget значение MakeColorWidget(&FGizmoTreeElementViewModel::GetCurrentVertexColor)
992             Иначе
992               Если (InColumnName == FGizmoTreeColumns::LineColor())
994                 Записывает в ItemWidget значение MakeColorWidget(&FGizmoTreeElementViewModel::GetCurrentLineColor)
996               Иначе
996                 Если (InColumnName == FGizmoTreeColumns::Material())
998                   Записывает в ItemWidget значение SNew(STextBlock) .Text_Lambda([WeakItem = Item.ToWeakPtr()]() { if (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin()) { return FText::FromString(StrongItem->GetCurrentMaterialName()); } return FText(); })
1009                 Иначе
1009                   Если (InColumnName == FGizmoTreeColumns::Visibility())
1011                     Записывает в ItemWidget значение SNew(SCheckBox) .IsEnabled(false) .IsChecked_Lambda([WeakItem = Item.ToWeakPtr()]() { if (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin()) { return StrongItem->IsVisible() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Checked; })
1023                   Иначе
1023                     Если (InColumnName == FGizmoTreeColumns::Selected())
1025                       Записывает в ItemWidget значение SNew(SCheckBox) .IsEnabled(false) .IsChecked_Lambda([WeakItem = Item.ToWeakPtr()]() { if (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin()) { return StrongItem->IsSelected() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Checked; })
1039 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(2.0f) .IsEnabled_Lambda([WeakItem = Item.ToWeakPtr()]() { if (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin()) { return StrongItem->IsVisible(); } return false; }) [ ItemWidget ]
```

<a id="sym-1034481"></a>

## SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 824 · function

```
SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550202( TMemFunPtrType<true, FGizmoTreeElementViewModel, const FName()>::Type InNameGetter, TMemFunPtrType<true, FGizmoTreeElementViewModel, const FLinearColor()>::Type InColorGetter)
```

Лямбда AST · строки 824–886

```
821 Захват лямбды — [&]
825 Возвращает SNew(SBox) .WidthOverride(128.0f) .HeightOverride(16.0f) [ SNew(SBorder) .BorderImage(new FSlateRoundedBoxBrush(FStyleColors::White, 4.0f)) .BorderBackgroundColor_Lambda([WeakItem = Item.ToWeakPtr(), InColorGetter]() { if (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin()) { return FSlateColor(Invoke(InColorGetter, StrongItem.Get())); } return FSlateColor(FLinearColor::Transparent); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ArrowUp")) .Visibility_Lambda([WeakItem = Item.ToWeakPtr()]() { if (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin()) { return StrongItem->IsStateInherited() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text_Lambda([WeakItem = Item.ToWeakPtr(), InNameGetter]() { if (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin()) { return FText::FromName(Invoke(InNameGetter, StrongItem.Get())); } return FText(); }) .ColorAndOpacity_Lambda([WeakItem = Item.ToWeakPtr(), InNameGetter]() -> FSlateColor { if (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin()) { return Invoke(InNameGetter, StrongItem.Get()) == "Hovering" ? FLinearColor::Black : FLinearColor::White; } return FLinearColor::White; }) ] ] ]
```

<a id="sym-1034482"></a>

## SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550202::__anon8054c5550302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 832 · function

```
SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550202::__anon8054c5550302()
```

Лямбда AST · строки 832–839

```
831 Захват лямбды — [WeakItem = Item.ToWeakPtr(), InColorGetter]
833 Если (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin())
835   Возвращает FSlateColor(Invoke(InColorGetter, StrongItem.Get()))
838 Возвращает FSlateColor(FLinearColor::Transparent)
```

<a id="sym-1034483"></a>

## SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550202::__anon8054c5550402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 849 · function

```
SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550202::__anon8054c5550402()
```

Лямбда AST · строки 849–856

```
848 Захват лямбды — [WeakItem = Item.ToWeakPtr()]
850 Если (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin())
852   Возвращает StrongItem->IsStateInherited() ? EVisibility::Visible : EVisibility::Collapsed
855 Возвращает EVisibility::Collapsed
```

<a id="sym-1034484"></a>

## SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550202::__anon8054c5550502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 864 · function

```
SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550202::__anon8054c5550502()
```

Лямбда AST · строки 864–871

```
863 Захват лямбды — [WeakItem = Item.ToWeakPtr(), InNameGetter]
865 Если (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin())
867   Возвращает FText::FromName(Invoke(InNameGetter, StrongItem.Get()))
870 Возвращает FText()
```

<a id="sym-1034485"></a>

## SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550202::__anon8054c5550602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 873 · function

```
FSlateColor SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550202::__anon8054c5550602()
```

Лямбда AST · строки 873–882

```
872 Захват лямбды — [WeakItem = Item.ToWeakPtr(), InNameGetter]
874 Если (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin())
876   Возвращает Invoke(InNameGetter, StrongItem.Get()) == "Hovering" ? FLinearColor::Black : FLinearColor::White
881 Возвращает FLinearColor::White
```

<a id="sym-1034486"></a>

## SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550702

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 889 · function

```
SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550702(TMemFunPtrType<true, FGizmoTreeElementViewModel, const FLinearColor()>::Type InColorGetter)
```

Лямбда AST · строки 889–907

```
888 Захват лямбды — [&]
890 Возвращает SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) [ SNew(SBorder) .Padding(1.0f) .BorderImage(new FSlateRoundedBoxBrush(FStyleColors::White, 4.0f)) .BorderBackgroundColor_Lambda([WeakItem = Item.ToWeakPtr(), InColorGetter]() { if (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin()) { return FSlateColor(Invoke(InColorGetter, StrongItem.Get())); } return FSlateColor(FLinearColor::Transparent); }) ]
```

<a id="sym-1034487"></a>

## SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550702::__anon8054c5550802

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 898 · function

```
SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550702::__anon8054c5550802()
```

Лямбда AST · строки 898–905

```
897 Захват лямбды — [WeakItem = Item.ToWeakPtr(), InColorGetter]
899 Если (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin())
901   Возвращает FSlateColor(Invoke(InColorGetter, StrongItem.Get()))
904 Возвращает FSlateColor(FLinearColor::Transparent)
```

<a id="sym-1034488"></a>

## SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550902

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 918 · function

```
SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550902()
```

Лямбда AST · строки 918–925

```
917 Захват лямбды — [WeakItem = Item.ToWeakPtr()]
919 Если (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin())
921   Возвращает FMargin(static_cast<float>(StrongItem->GetLevel()) * 32.0f, 0.0f, 0.0f, 0.0f)
924 Возвращает FMargin(0)
```

<a id="sym-1034489"></a>

## SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550a02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 935 · function

```
SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550a02()
```

Лямбда AST · строки 935–942

```
934 Захват лямбды — [WeakItem = Item.ToWeakPtr()]
936 Если (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin())
938   Возвращает StrongItem->IsPartInherited() ? EVisibility::Visible : EVisibility::Collapsed
941 Возвращает EVisibility::Collapsed
```

<a id="sym-1034490"></a>

## SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550b02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 950 · function

```
SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550b02()
```

Лямбда AST · строки 950–963

```
949 Захват лямбды — [WeakItem = Item.ToWeakPtr()]
951 Если (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin())
953   Объявляет — const FName PartName = StrongItem->GetPartName();
954   Если (PartName.IsNone())
956     Возвращает FText()
959   Возвращает FText::FromName(PartName)
962 Возвращает FText()
```

<a id="sym-1034491"></a>

## SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550c02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 971 · function

```
SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550c02()
```

Лямбда AST · строки 971–978

```
970 Захват лямбды — [WeakItem = Item.ToWeakPtr()]
972 Если (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin())
974   Возвращает FText::FromString(StrongItem->GetName())
977 Возвращает FText()
```

<a id="sym-1034492"></a>

## SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550d02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1000 · function

```
SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550d02()
```

Лямбда AST · строки 1000–1007

```
999 Захват лямбды — [WeakItem = Item.ToWeakPtr()]
1001 Если (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin())
1003   Возвращает FText::FromString(StrongItem->GetCurrentMaterialName())
1006 Возвращает FText()
```

<a id="sym-1034493"></a>

## SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550e02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1014 · function

```
SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550e02()
```

Лямбда AST · строки 1014–1021

```
1013 Захват лямбды — [WeakItem = Item.ToWeakPtr()]
1015 Если (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin())
1017   Возвращает StrongItem->IsVisible() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1020 Возвращает ECheckBoxState::Checked
```

<a id="sym-1034494"></a>

## SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550f02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1028 · function

```
SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5550f02()
```

Лямбда AST · строки 1028–1035

```
1027 Захват лямбды — [WeakItem = Item.ToWeakPtr()]
1029 Если (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin())
1031   Возвращает StrongItem->IsSelected() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1034 Возвращает ECheckBoxState::Checked
```

<a id="sym-1034495"></a>

## SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5551002

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1043 · function

```
SGizmoTreeTableRow::GenerateWidgetForColumn::__anon8054c5551002()
```

Лямбда AST · строки 1043–1050

```
1042 Захват лямбды — [WeakItem = Item.ToWeakPtr()]
1044 Если (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin())
1046   Возвращает StrongItem->IsVisible()
1049 Возвращает false
```

<a id="sym-1034496"></a>

## SGizmoTree::Construct

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1056 · function

```
void SGizmoTree::Construct(const FArguments & InArgs)
```

AST · строки 1056–1350

```
1059 Если (UInteractiveToolManager* ToolManager = GetToolManager())
1061   Записывает в WeakTransformGizmo значение UE::EditorTransformGizmoUtil::FindDefaultTransformGizmo(ToolManager)
1064 Объявляет — constexpr float ColorColumnWidth = 32.0f;
1066 Операция — SAssignNew(HeaderRowWidget, SHeaderRow) + SHeaderRow::Column(UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::Color()) .DefaultLabel(FText::FromString(TEXT(""))) .FixedWidth(ColorColumnWidth) + SHeaderRow::Column(UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::PartId()) .DefaultLabel(FText::FromString(TEXT("Part Identifier"))) .FillWidth(0.3f) + SHeaderRow::Column(UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::Name()) .DefaultLabel(FText::FromString(TEXT("Name"))) .FillWidth(0.3f) + SHeaderRow::Column(UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::PreviousState()) .DefaultLabel(FText::FromString(TEXT("Prev. State"))) .FillWidth(0.2f) + SHeaderRow::Column(UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::State()) .DefaultLabel(FText::FromString(TEXT("State"))) .FillWidth(0.2f) + SHeaderRow::Column(UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::VertexColor()) .DefaultLabel(FText::FromString(TEXT("Fill Color"))) .FixedWidth(ColorColumnWidth) + SHeaderRow::Column(UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::LineColor()) .DefaultLabel(FText::FromString(TEXT("Stroke Color"))) .FixedWidth(ColorColumnWidth) + SHeaderRow::Column(UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::Selected()) .DefaultLabel(FText::FromString(TEXT("Selected"))) .FixedWidth(ColorColumnWidth) + SHeaderRow::Column(UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::Visibility()) .DefaultLabel(FText::FromString(TEXT("Visibility"))) .FixedWidth(ColorColumnWidth) + SHeaderRow::Column(UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::Material()) .DefaultLabel(FText::FromString(TEXT("Material"))) .FillWidth(0.3f)
1107 Записывает в ViewModel значение FGizmoTreeViewModel::Construct(WeakTransformGizmo.Get())
1109 Вызывает UpdateGizmoChoices()
1110 Вызывает UpdateTreeItems()
1111 Вызывает OnShowLastStateChanged(bShowLastState ? ECheckBoxState::Checked : ECheckBoxState::Unchecked)
1113 Объявляет — auto MakeRowWidget = [&](const FText& InLabel, TMemFunPtrType<true, FGizmoTreeViewModel, const FText()>::Type InValueGetter, const FLinearColor& InBackgroundColor = FLinearColor::Transparent) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.2f) [ SNew(STextBlock) .Text(InLabel) ] + SHorizontalBox::Slot() .FillWidth(0.8f) [ SNew(STextBlock) .Text_Lambda([WeakViewModel = ViewModel.ToWeakPtr(), InValueGetter]() { if (TSharedPtr<FGizmoTreeViewModel> StrongViewModel = WeakViewModel.Pin()) { return Invoke(InValueGetter, StrongViewModel.Get()); } return FText(); }) ]; };
1140 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .Type(ESlateCheckBoxType::Type::ToggleButton) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckBox")) .IsChecked_Lambda([WeakViewModel = ViewModel.ToWeakPtr()]() { if (TSharedPtr<FGizmoTreeViewModel> StrongViewModel = WeakViewModel.Pin()) { return StrongViewModel->IsDebugDrawing() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([WeakViewModel = ViewModel.ToWeakPtr()](const ECheckBoxState& InCheckState) { if (TSharedPtr<FGizmoTreeViewModel> StrongViewModel = WeakViewModel.Pin()) { StrongViewModel->SetDebugDraw(InCheckState == ECheckBoxState::Checked); } }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(TEXT("Draw Debug"))) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(0) [ SNew(SExpandableArea) .AreaTitle(LOCTEXT("DebugAreaTitle", "Debug Info")) .AreaTitlePadding(8.0f) .InitiallyCollapsed(false) .Padding(8.0f) .BodyContent() [ // Input Stuff SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f) [ MakeRowWidget(LOCTEXT("InputRay", "Input Ray"), &FGizmoTreeViewModel::GetInputRay) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f) [ MakeRowWidget(LOCTEXT("InputPosition", "Input Position"), &FGizmoTreeViewModel::GetInputPosition) ] ] ] ] + SVerticalBox::Slot() .FillContentHeight(1.0f, 0.01f) .Padding(0.0f, 8.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(0) [ SNew(SExpandableArea) .AreaTitle(LOCTEXT("ContextObjectsTitle", "Context Objects")) .AreaTitlePadding(8.0f) .InitiallyCollapsed(false) .Padding(8.0f) .BodyContent() [ SNew(SListView<TSharedPtr<FGizmoTreeViewModel::FGizmoTreeContextObjectViewModel>>) .SelectionMode(ESelectionMode::None) .ListItemsSource(&ViewModel->GetContextObjects()) .OnGenerateRow(this, &SGizmoTree::GenerateContextObjectRow) ] ] ] /* + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f) [ MakeLabelPartWidget(TEXT("Last Hit Part"), &FGizmoTreeViewModel::GetHitPartName) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f) [ MakeLabelPartWidget(TEXT("Last Hovered Part"), &FGizmoTreeViewModel::GetLastHoveredPartName) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f) [ MakeLabelPartWidget(TEXT("Last Interacted Part"), &FGizmoTreeViewModel::GetLastInteractedPartName) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f) [ MakeLabelPartWidget(TEXT("Last Selected Part"), &FGizmoTreeViewModel::GetLastSelectedPartName) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f) [ MakeLabelPartWidget(TEXT("Last Subdued Part"), &FGizmoTreeViewModel::GetLastSubduedPartName) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f, 8.0f) [ SNew(SComboBox<TSharedPtr<FName>>) .OnGenerateWidget(this, &SGizmoTree::GenerateGizmoChoiceWidget) .OptionsSource(&GizmoChoiceNames) .OnSelectionChanged(this, &SGizmoTree::OnGizmoChoiceChanged) .InitiallySelectedItem(GizmoChoiceNames.Last()) .Content() [ SNew(STextBlock) .Text(this, &SGizmoTree::GetGizmoChoiceLabel) ] ] ] */ + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &SGizmoTree::IsShowingHidden) .OnCheckStateChanged(this, &SGizmoTree::OnShowHiddenChanged) [ SNew(STextBlock) .Text(FText::FromString(TEXT("Show Hidden Elements"))) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &SGizmoTree::IsShowingLastState) .OnCheckStateChanged(this, &SGizmoTree::OnShowLastStateChanged) [ SNew(STextBlock) .Text(FText::FromString(TEXT("Show Last State"))) ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(TreeViewWidget, STreeView<TSharedPtr<FGizmoTreeElementViewModel>>) .SelectionMode(ESelectionMode::None) .TreeItemsSource(&TreeItems) .OnGetChildren(this, &SGizmoTree::GetTreeChildren) .OnGenerateRow(this, &SGizmoTree::GenerateTreeRow) .HeaderRow(HeaderRowWidget) ] ]
```

<a id="sym-1034497"></a>

## SGizmoTree::Construct::__anon8054c5551102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1114 · function

```
TSharedRef<SWidget> SGizmoTree::Construct::__anon8054c5551102(const FText& InLabel, TMemFunPtrType<true, FGizmoTreeViewModel, const FText()>::Type InValueGetter, const FLinearColor& InBackgroundColor = FLinearColor::Transparent)
```

Лямбда AST · строки 1114–1138

```
1113 Захват лямбды — [&]
1115 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.2f) [ SNew(STextBlock) .Text(InLabel) ] + SHorizontalBox::Slot() .FillWidth(0.8f) [ SNew(STextBlock) .Text_Lambda([WeakViewModel = ViewModel.ToWeakPtr(), InValueGetter]() { if (TSharedPtr<FGizmoTreeViewModel> StrongViewModel = WeakViewModel.Pin()) { return Invoke(InValueGetter, StrongViewModel.Get()); } return FText(); }) ]
```

<a id="sym-1034498"></a>

## SGizmoTree::Construct::__anon8054c5551102::__anon8054c5551202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1129 · function

```
SGizmoTree::Construct::__anon8054c5551102::__anon8054c5551202()
```

Лямбда AST · строки 1129–1136

```
1128 Захват лямбды — [WeakViewModel = ViewModel.ToWeakPtr(), InValueGetter]
1130 Если (TSharedPtr<FGizmoTreeViewModel> StrongViewModel = WeakViewModel.Pin())
1132   Возвращает Invoke(InValueGetter, StrongViewModel.Get())
1135 Возвращает FText()
```

<a id="sym-1034499"></a>

## SGizmoTree::Construct::__anon8054c5551302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1158 · function

```
SGizmoTree::Construct::__anon8054c5551302()
```

Лямбда AST · строки 1158–1165

```
1157 Захват лямбды — [WeakViewModel = ViewModel.ToWeakPtr()]
1159 Если (TSharedPtr<FGizmoTreeViewModel> StrongViewModel = WeakViewModel.Pin())
1161   Возвращает StrongViewModel->IsDebugDrawing() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1164 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1034500"></a>

## SGizmoTree::Construct::__anon8054c5551402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1167 · function

```
SGizmoTree::Construct::__anon8054c5551402(const ECheckBoxState& InCheckState)
```

Лямбда AST · строки 1167–1172

```
1166 Захват лямбды — [WeakViewModel = ViewModel.ToWeakPtr()]
1168 Если (TSharedPtr<FGizmoTreeViewModel> StrongViewModel = WeakViewModel.Pin())
1170   Вызывает StrongViewModel->SetDebugDraw(InCheckState == ECheckBoxState::Checked)
```

<a id="sym-1034501"></a>

## SGizmoTree::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1352 · function

```
void SGizmoTree::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1352–1366

```
1354 Если (TryUpdateTreeItems())
1356   Вызывает TreeViewWidget->RequestTreeRefresh()
1359   Перебор — for (const TSharedPtr<FGizmoTreeElementViewModel>& Item : TreeItems)
1361     Вызывает TreeViewWidget->SetItemExpansion(Item, true)
1365 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1034502"></a>

## SGizmoTree::GenerateContextObjectRow

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1368 · function

```
TSharedRef<ITableRow> SGizmoTree::GenerateContextObjectRow(TSharedPtr<FGizmoTreeViewModel::FGizmoTreeContextObjectViewModel> InContextObject,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 1368–1451

```
1370 Если (InContextObject->PropertyNames.IsEmpty() && InContextObject->FunctionNames.IsEmpty())
1372   Возвращает SNew(STableRow<TSharedPtr<FGizmoTreeViewModel::FGizmoTreeContextObjectViewModel>>, InOwnerTable) .Padding(FMargin(0.0f, 2.0f)) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ExpandableArea.Border")) .BorderBackgroundColor(FLinearColor::White) .Padding(8.0f) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("NoBorder")) .Padding(FMargin(4.0f, 2.0f)) [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle("ExpandableArea.TitleFont")) .Text(FText::FromName(InContextObject->Name)) ] ] ]
1392 Возвращает SNew(STableRow<TSharedPtr<FGizmoTreeViewModel::FGizmoTreeContextObjectViewModel>>, InOwnerTable) .Padding(FMargin(0.0f, 2.0f)) [ SNew(SExpandableArea) .AreaTitle(FText::FromName(InContextObject->Name)) .AreaTitlePadding(8.0f) .InitiallyCollapsed(false) .Padding(8.0f) .BodyContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(20.0f) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SListView<FName>) .SelectionMode(ESelectionMode::None) .ListItemsSource(&InContextObject->PropertyNames) .OnGenerateRow_Lambda([](FName InPropertyName, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(STableRow<FName>, OwnerTable) [ SNew(STextBlock) .Text(FText::FromName(InPropertyName)) ]; }) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SListView<FName>) .SelectionMode(ESelectionMode::None) .ListItemsSource(&InContextObject->FunctionNames) .OnGenerateRow_Lambda([](FName InFunctionName, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(STableRow<FName>, OwnerTable) [ SNew(STextBlock) .Text(FText::FromName(InFunctionName)) .Font(FSlateFontInfo(FCoreStyle::GetDefaultFont(), 10, TEXT("Italic"))) ]; }) ] ] ] ]
```

<a id="sym-1034503"></a>

## SGizmoTree::GenerateContextObjectRow::__anon8054c5551502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1423 · function

```
SGizmoTree::GenerateContextObjectRow::__anon8054c5551502(FName InPropertyName, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 1423–1429

```
1422 Захват лямбды — []
1424 Возвращает SNew(STableRow<FName>, OwnerTable) [ SNew(STextBlock) .Text(FText::FromName(InPropertyName)) ]
```

<a id="sym-1034504"></a>

## SGizmoTree::GenerateContextObjectRow::__anon8054c5551602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1439 · function

```
SGizmoTree::GenerateContextObjectRow::__anon8054c5551602(FName InFunctionName, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 1439–1446

```
1438 Захват лямбды — []
1440 Возвращает SNew(STableRow<FName>, OwnerTable) [ SNew(STextBlock) .Text(FText::FromName(InFunctionName)) .Font(FSlateFontInfo(FCoreStyle::GetDefaultFont(), 10, TEXT("Italic"))) ]
```

<a id="sym-1034505"></a>

## SGizmoTree::UpdateGizmoChoices

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1453 · function

```
void SGizmoTree::UpdateGizmoChoices()
```

AST · строки 1453–1475

```
1455 Объявляет — const FString GizmoType = TEXT("EditorTransformGizmoBuilder");
1457 Вызывает GizmoChoiceNames.Reset()
1459 Если (UEditorInteractiveGizmoManager* GizmoManager = GetGizmoManager())
1461   Объявляет — TArray<UInteractiveGizmo*> GizmosOfType = GizmoManager->FindAllGizmosOfType(GizmoType);
1462   Если (GizmosOfType.IsEmpty())
1464     Завершает вызов без значения
1467   Перебор — for (const UInteractiveGizmo* Gizmo : GizmosOfType)
1469     Если (Gizmo)
1471       Вызывает GizmoChoiceNames.Emplace(MakeShared<FName>(Gizmo->GetFName()))
```

<a id="sym-1034506"></a>

## SGizmoTree::GetGizmoChoiceLabel

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1477 · function

```
FText SGizmoTree::GetGizmoChoiceLabel() const
```

AST · строки 1477–1485

```
1479 Если (const UTransformGizmo* TransformGizmo = WeakTransformGizmo.Get())
1481   Возвращает FText::FromName(TransformGizmo->GetFName())
1484 Возвращает FText()
```

<a id="sym-1034507"></a>

## SGizmoTree::GenerateGizmoChoiceWidget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1487 · function

```
TSharedRef<SWidget> SGizmoTree::GenerateGizmoChoiceWidget(TSharedPtr<FName> InName)
```

AST · строки 1487–1492

```
1489 Возвращает SNew(STextBlock) .Text(FText::FromName(*InName)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-1034508"></a>

## SGizmoTree::OnGizmoChoiceChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1494 · function

```
void SGizmoTree::OnGizmoChoiceChanged(TSharedPtr<FName> InName,ESelectInfo::Type InSelectInfo)
```

AST · строки 1494–1501

```
1497 Если (UInteractiveToolManager* ToolManager = GetToolManager())
1499   Записывает в WeakTransformGizmo значение UE::EditorTransformGizmoUtil::FindDefaultTransformGizmo(ToolManager)
```

<a id="sym-1034509"></a>

## SGizmoTree::IsShowingHidden

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1503 · function

```
ECheckBoxState SGizmoTree::IsShowingHidden() const
```

Выбирает возвращаемое выражение по условию bShowHiddenItems. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1503–1506

```
1505 Возвращает bShowHiddenItems ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1034510"></a>

## SGizmoTree::OnShowHiddenChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1508 · function

```
void SGizmoTree::OnShowHiddenChanged(ECheckBoxState CheckBoxState)
```

AST · строки 1508–1525

```
1510 Если (CheckBoxState == ECheckBoxState::Checked && !bShowHiddenItems)
1513   Записывает в bShowHiddenItems значение true
1515 Иначе
1515   Если (CheckBoxState == ECheckBoxState::Unchecked && bShowHiddenItems)
1518     Записывает в bShowHiddenItems значение false
1521 Если (TreeViewWidget.IsValid())
1523   Вызывает TreeViewWidget->RequestTreeRefresh()
```

<a id="sym-1034511"></a>

## SGizmoTree::IsShowingLastState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1527 · function

```
ECheckBoxState SGizmoTree::IsShowingLastState() const
```

Выбирает возвращаемое выражение по условию bShowLastState. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1527–1530

```
1529 Возвращает bShowLastState ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1034512"></a>

## SGizmoTree::OnShowLastStateChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1532 · function

```
void SGizmoTree::OnShowLastStateChanged(ECheckBoxState CheckBoxState)
```

AST · строки 1532–1550

```
1534 Если (CheckBoxState == ECheckBoxState::Checked && !bShowLastState)
1537   Записывает в bShowLastState значение true
1539 Иначе
1539   Если (CheckBoxState == ECheckBoxState::Unchecked && bShowLastState)
1542     Записывает в bShowLastState значение false
1545 Если (TreeViewWidget.IsValid())
1547   Вызывает HeaderRowWidget->SetShowGeneratedColumn(UE::Editor::GizmoSettings::Private::FGizmoTreeColumns::PreviousState(), bShowLastState)
1548   Вызывает TreeViewWidget->RequestTreeRefresh()
```

<a id="sym-1034513"></a>

## SGizmoTree::TryUpdateTreeItems

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1552 · function

```
bool SGizmoTree::TryUpdateTreeItems()
```

AST · строки 1552–1565

```
1554 Объявляет — bool bAnyItemChanged = false;
1556 Если (const UTransformGizmo* TransformGizmo = WeakTransformGizmo.Get())
1558   Если (ensure(TransformGizmo->GizmoElementRoot))
1560     Обновляет bAnyItemChanged операцией |= с UpdateTreeItems()
1564 Возвращает bAnyItemChanged
```

<a id="sym-1034514"></a>

## SGizmoTree::UpdateTreeItems

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1567 · function

```
bool SGizmoTree::UpdateTreeItems()
```

AST · строки 1567–1598

```
1569 Объявляет — TArray<TSharedPtr<FGizmoTreeElementViewModel>> NewTreeItems;
1570 Вызывает NewTreeItems.Reserve(TreeItems.Num())
1572 Объявляет — bool bAnyItemChanged = false;
1574 Если (const UTransformGizmo* TransformGizmo = WeakTransformGizmo.Get())
1576   Если (ensure(TransformGizmo->GizmoElementRoot))
1578     Обновляет bAnyItemChanged операцией |= с UpdateTreeItems(TransformGizmo->GizmoElementRoot, nullptr, NewTreeItems)
1581     Если (const TObjectPtr<UGizmoElementBase>* FoundElement = TransformGizmo->GizmoElementRoot->GetSubElements().FindByPredicate( [&](const UGizmoElementBase* InElement) { return InElement->GetClass()->IsChildOf(UGizmoElementGimbal::StaticClass()); }))
1587       Если (const UGizmoElementGimbal* GimbalElement = Cast<UGizmoElementGimbal>(*FoundElement))
1589         Обновляет bAnyItemChanged операцией |= с UpdateTreeItems(GimbalElement, nullptr, NewTreeItems)
1595 Записывает в TreeItems значение NewTreeItems
1597 Возвращает bAnyItemChanged
```

<a id="sym-1034515"></a>

## SGizmoTree::UpdateTreeItems::__anon8054c5551702

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1583 · function

```
SGizmoTree::UpdateTreeItems::__anon8054c5551702(const UGizmoElementBase* InElement)
```

Лямбда AST · строки 1583–1585

```
1582 Захват лямбды — [&]
1584 Возвращает InElement->GetClass()->IsChildOf(UGizmoElementGimbal::StaticClass())
```

<a id="sym-1034516"></a>

## SGizmoTree::UpdateTreeItems

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1600 · function

```
bool SGizmoTree::UpdateTreeItems(const UGizmoElementGroupBase * InGroupElement,const TSharedPtr<FGizmoTreeElementViewModel> & InParentItem,TArray<TSharedPtr<FGizmoTreeElementViewModel>> & OutChildren)
```

AST · строки 1600–1658

```
1602 Если (!InGroupElement)
1604   Возвращает false
1607 Объявляет — TArray<TSharedPtr<FGizmoTreeElementViewModel>> NewChildren;
1608 Вызывает NewChildren.Reserve(OutChildren.Num())
1610 Объявляет — const TConstArrayView<UGizmoElementBase*> SubElements = FGizmoElementAccessor::GetSubElements(*InGroupElement);
1611 Вызывает NewChildren.Reserve(SubElements.Num())
1613 Объявляет — bool bAnyItemChanged = SubElements.Num() != NewChildren.Num();
1615 Перебор — for (UGizmoElementBase* SubElement : SubElements)
1618   Если (const TSharedPtr<FGizmoTreeElementViewModel>* FoundExistingItem = TreeItems.FindByPredicate( [SubElement](const TSharedPtr<FGizmoTreeElementViewModel>& InOldItem) { return InOldItem->UniqueId == SubElement->GetUniqueID(); }); FoundExistingItem && FoundExistingItem->IsValid())
1625     Обновляет bAnyItemChanged операцией |= с true
1626     Вызывает NewChildren.Emplace(*FoundExistingItem)
1628   Иначе
1630     Объявляет — TSharedPtr<FGizmoTreeElementViewModel> NewItem = FGizmoTreeElementViewModel::Construct( SubElement, [WeakTransformGizmo = WeakTransformGizmo](const uint32 InPartId) -> bool { using namespace UE::Editor::InteractiveToolsFramework; using namespace UE::Editor::GizmoSettings::Private; if (UTransformGizmo* StrongTransformGizmo = WeakTransformGizmo.Get()) { FTransformGizmoAccessor Accessor; return Accessor.IsPartSelected(*StrongTransformGizmo, static_cast<ETransformGizmoPartIdentifier>(InPartId)); } else { UE_LOGF(LogTemp, Warning, "WeakTransformGizmo invalid!"); } return false; }, InParentItem);
1651     Вызывает NewChildren.Emplace(NewItem)
1655 Вызывает OutChildren.Append(NewChildren)
1657 Возвращает bAnyItemChanged
```

<a id="sym-1034517"></a>

## SGizmoTree::UpdateTreeItems::__anon8054c5551802

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1620 · function

```
SGizmoTree::UpdateTreeItems::__anon8054c5551802(const TSharedPtr<FGizmoTreeElementViewModel>& InOldItem)
```

Лямбда AST · строки 1620–1622

```
1619 Захват лямбды — [SubElement]
1621 Возвращает InOldItem->UniqueId == SubElement->GetUniqueID()
```

<a id="sym-1034518"></a>

## SGizmoTree::UpdateTreeItems::__anon8054c5551902

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1633 · function

```
bool SGizmoTree::UpdateTreeItems::__anon8054c5551902(const uint32 InPartId)
```

Лямбда AST · строки 1633–1648

```
1632 Захват лямбды — [WeakTransformGizmo = WeakTransformGizmo]
1634 Объявляет — using namespace UE::Editor::InteractiveToolsFramework;
1635 Объявляет — using namespace UE::Editor::GizmoSettings::Private;
1637 Если (UTransformGizmo* StrongTransformGizmo = WeakTransformGizmo.Get())
1639   Объявляет — FTransformGizmoAccessor Accessor;
1640   Возвращает Accessor.IsPartSelected(*StrongTransformGizmo, static_cast<ETransformGizmoPartIdentifier>(InPartId))
1642 Иначе
1644   Вызывает UE_LOGF(LogTemp, Warning, "WeakTransformGizmo invalid!")
1647 Возвращает false
```

<a id="sym-1034519"></a>

## SGizmoTree::GetTreeChildren

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1660 · function

```
void SGizmoTree::GetTreeChildren(TSharedPtr<FGizmoTreeElementViewModel> InViewModel,TArray<TSharedPtr<FGizmoTreeElementViewModel>> & OutChildren)
```

AST · строки 1660–1673

```
1662 Если (bShowHiddenItems)
1664   Вызывает OutChildren.Append(InViewModel->GetChildren())
1666 Иначе
1668   Вызывает Algo::CopyIf(InViewModel->GetChildren(), OutChildren, [](const TSharedPtr<FGizmoTreeElementViewModel>& InItem) { return InItem->IsVisible(); })
```

<a id="sym-1034520"></a>

## SGizmoTree::GetTreeChildren::__anon8054c5551a02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1669 · function

```
SGizmoTree::GetTreeChildren::__anon8054c5551a02(const TSharedPtr<FGizmoTreeElementViewModel>& InItem)
```

Лямбда AST · строки 1669–1671

```
1668 Захват лямбды — []
1670 Возвращает InItem->IsVisible()
```

<a id="sym-1034521"></a>

## SGizmoTree::GenerateTreeRow

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1675 · function

```
TSharedRef<ITableRow> SGizmoTree::GenerateTreeRow(TSharedPtr<FGizmoTreeElementViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 1675–1691

```
1677 Объявляет — TSharedRef<SGizmoTreeTableRow> Item = SNew(SGizmoTreeTableRow, InOwnerTable) .Item(InViewModel) .Visibility_Lambda([this, WeakItem = InViewModel.ToWeakPtr()]() { if (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin()) { return bShowHiddenItems || StrongItem->IsVisible() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Visible; });
1690 Возвращает Item
```

<a id="sym-1034522"></a>

## SGizmoTree::GenerateTreeRow::__anon8054c5551b02

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1681 · function

```
SGizmoTree::GenerateTreeRow::__anon8054c5551b02()
```

Лямбда AST · строки 1681–1688

```
1680 Захват лямбды — [this, WeakItem = InViewModel.ToWeakPtr()]
1682 Если (TSharedPtr<FGizmoTreeElementViewModel> StrongItem = WeakItem.Pin())
1684   Возвращает bShowHiddenItems || StrongItem->IsVisible() ? EVisibility::Visible : EVisibility::Collapsed
1687 Возвращает EVisibility::Visible
```

<a id="sym-1034523"></a>

## SGizmoTree::GetToolManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1693 · function

```
UInteractiveToolManager * SGizmoTree::GetToolManager() const
```

AST · строки 1693–1702

```
1695 Объявляет — UInteractiveToolManager* ToolManager = Cast<UInteractiveToolManager>(GLevelEditorModeTools().GetInteractiveToolsContext()->ToolManager);
1696 Если (!ToolManager)
1698   Возвращает nullptr
1701 Возвращает ToolManager
```

<a id="sym-1034524"></a>

## SGizmoTree::GetGizmoManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.cpp, строка 1704 · function

```
UEditorInteractiveGizmoManager * SGizmoTree::GetGizmoManager() const
```

AST · строки 1704–1713

```
1706 Объявляет — UEditorInteractiveGizmoManager* GizmoManager = Cast<UEditorInteractiveGizmoManager>(GLevelEditorModeTools().GetInteractiveToolsContext()->GizmoManager);
1707 Если (!GizmoManager)
1709   Возвращает nullptr
1712 Возвращает GizmoManager
```

<a id="sym-1034525"></a>

## FGizmoTreeElementViewModel::FGizmoTreeElementViewModel

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 25 · prototype

```
FGizmoTreeElementViewModel::FGizmoTreeElementViewModel()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1034526"></a>

## FGizmoTreeElementViewModel::Construct

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 27 · prototype

```
TSharedPtr<FGizmoTreeElementViewModel> FGizmoTreeElementViewModel::Construct(const UGizmoElementBase * InGizmoElement,const TFunction<bool (const uint32)> & InGetSelectedFunc,const TSharedPtr<FGizmoTreeElementViewModel> & InParentViewModel=nullptr)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034444)

<a id="sym-1034527"></a>

## FGizmoTreeElementViewModel::GetLevel

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 29 · prototype

```
const int32 FGizmoTreeElementViewModel::GetLevel() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034445)

<a id="sym-1034528"></a>

## FGizmoTreeElementViewModel::GetColor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 31 · prototype

```
const FLinearColor FGizmoTreeElementViewModel::GetColor() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034446)

<a id="sym-1034529"></a>

## FGizmoTreeElementViewModel::GetPartName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 33 · prototype

```
const FName FGizmoTreeElementViewModel::GetPartName() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034447)

<a id="sym-1034530"></a>

## FGizmoTreeElementViewModel::IsPartInherited

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 35 · prototype

```
const bool FGizmoTreeElementViewModel::IsPartInherited() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034448)

<a id="sym-1034531"></a>

## FGizmoTreeElementViewModel::GetName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 37 · prototype

```
const FString FGizmoTreeElementViewModel::GetName() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034449)

<a id="sym-1034532"></a>

## FGizmoTreeElementViewModel::GetStateName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 39 · prototype

```
const FName FGizmoTreeElementViewModel::GetStateName() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034450)

<a id="sym-1034533"></a>

## FGizmoTreeElementViewModel::GetStateColor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 41 · prototype

```
const FLinearColor FGizmoTreeElementViewModel::GetStateColor() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034451)

<a id="sym-1034534"></a>

## FGizmoTreeElementViewModel::GetPreviousStateName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 43 · prototype

```
const FName FGizmoTreeElementViewModel::GetPreviousStateName() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034452)

<a id="sym-1034535"></a>

## FGizmoTreeElementViewModel::GetPreviousStateColor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 45 · prototype

```
const FLinearColor FGizmoTreeElementViewModel::GetPreviousStateColor() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034453)

<a id="sym-1034536"></a>

## FGizmoTreeElementViewModel::IsStateInherited

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 47 · prototype

```
const bool FGizmoTreeElementViewModel::IsStateInherited() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034454)

<a id="sym-1034537"></a>

## FGizmoTreeElementViewModel::IsVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 49 · prototype

```
const bool FGizmoTreeElementViewModel::IsVisible() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034455)

<a id="sym-1034538"></a>

## FGizmoTreeElementViewModel::IsSelected

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 51 · prototype

```
const bool FGizmoTreeElementViewModel::IsSelected() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034456)

<a id="sym-1034539"></a>

## FGizmoTreeElementViewModel::GetCurrentVertexColor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 53 · prototype

```
const FLinearColor FGizmoTreeElementViewModel::GetCurrentVertexColor() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034457)

<a id="sym-1034540"></a>

## FGizmoTreeElementViewModel::GetCurrentLineColor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 55 · prototype

```
const FLinearColor FGizmoTreeElementViewModel::GetCurrentLineColor() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034458)

<a id="sym-1034541"></a>

## FGizmoTreeElementViewModel::GetCurrentMaterialName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 57 · prototype

```
const FString FGizmoTreeElementViewModel::GetCurrentMaterialName() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034459)

<a id="sym-1034542"></a>

## FGizmoTreeElementViewModel::GetChildren

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 59 · prototype

```
TConstArrayView<TSharedPtr<FGizmoTreeElementViewModel>> FGizmoTreeElementViewModel::GetChildren() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034460)

<a id="sym-1034543"></a>

## FGizmoTreeElementViewModel::PopulateChildren

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 64 · prototype

```
void FGizmoTreeElementViewModel::PopulateChildren()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034461)

<a id="sym-1034544"></a>

## FGizmoTreeElementViewModel::ResolveOwningPropertyName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 66 · prototype

```
FString FGizmoTreeElementViewModel::ResolveOwningPropertyName(const UGizmoElementBase * InElement)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034462)

<a id="sym-1034545"></a>

## FGizmoTreeElementViewModel::GetStateColorInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 68 · prototype

```
const FLinearColor FGizmoTreeElementViewModel::GetStateColorInternal(const EGizmoElementInteractionState InState) const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034464)

<a id="sym-1034546"></a>

## FGizmoTreeViewModel::FGizmoTreeContextObjectViewModel::Construct

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 90 · prototype

```
TSharedPtr<FGizmoTreeContextObjectViewModel> FGizmoTreeViewModel::FGizmoTreeContextObjectViewModel::Construct(const UObject * InContextObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1034547"></a>

## FGizmoTreeViewModel::FGizmoTreeViewModel

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 98 · prototype

```
FGizmoTreeViewModel::FGizmoTreeViewModel()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1034548"></a>

## FGizmoTreeViewModel::~FGizmoTreeViewModel

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 100 · prototype

```
FGizmoTreeViewModel::~FGizmoTreeViewModel()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034466)

<a id="sym-1034549"></a>

## FGizmoTreeViewModel::Construct

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 102 · prototype

```
TSharedPtr<FGizmoTreeViewModel> FGizmoTreeViewModel::Construct(const UTransformGizmo * InGizmo)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034467)

<a id="sym-1034550"></a>

## FGizmoTreeViewModel::GetHitPartName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 104 · prototype

```
const FName FGizmoTreeViewModel::GetHitPartName() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034468)

<a id="sym-1034551"></a>

## FGizmoTreeViewModel::GetLastSelectedPartName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 106 · prototype

```
const FName FGizmoTreeViewModel::GetLastSelectedPartName() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034469)

<a id="sym-1034552"></a>

## FGizmoTreeViewModel::GetLastHoveredPartName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 107 · prototype

```
const FName FGizmoTreeViewModel::GetLastHoveredPartName() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034470)

<a id="sym-1034553"></a>

## FGizmoTreeViewModel::GetLastInteractedPartName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 108 · prototype

```
const FName FGizmoTreeViewModel::GetLastInteractedPartName() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034471)

<a id="sym-1034554"></a>

## FGizmoTreeViewModel::GetLastSubduedPartName

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 109 · prototype

```
const FName FGizmoTreeViewModel::GetLastSubduedPartName() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034472)

<a id="sym-1034555"></a>

## FGizmoTreeViewModel::GetInputRay

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 110 · prototype

```
const FText FGizmoTreeViewModel::GetInputRay() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034473)

<a id="sym-1034556"></a>

## FGizmoTreeViewModel::GetInputPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 111 · prototype

```
const FText FGizmoTreeViewModel::GetInputPosition() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034474)

<a id="sym-1034557"></a>

## FGizmoTreeViewModel::GetContextObjects

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 112 · prototype

```
const TArray<TSharedPtr<FGizmoTreeContextObjectViewModel>> & FGizmoTreeViewModel::GetContextObjects() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1034558"></a>

## FGizmoTreeViewModel::IsDebugDrawing

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 114 · prototype

```
bool FGizmoTreeViewModel::IsDebugDrawing() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034476)

<a id="sym-1034559"></a>

## FGizmoTreeViewModel::SetDebugDraw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 115 · prototype

```
void FGizmoTreeViewModel::SetDebugDraw(const bool bInValue)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034477)

<a id="sym-1034560"></a>

## FGizmoTreeViewModel::OnDebugDrawChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 116 · prototype

```
void FGizmoTreeViewModel::OnDebugDrawChanged(IConsoleVariable * InCVar)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034478)

<a id="sym-1034561"></a>

## SGizmoTreeTableRow::SLATE_BEGIN_ARGS

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 127 · function

```
SGizmoTreeTableRow::SLATE_BEGIN_ARGS(SGizmoTreeTableRow)
```

AST · строки 127–128

```
128 Пустое тело функции.
```

<a id="sym-1034562"></a>

## SGizmoTreeTableRow::SLATE_ARGUMENT

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 129 · prototype

```
SGizmoTreeTableRow::SLATE_ARGUMENT(TSharedPtr<FGizmoTreeElementViewModel>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1034563"></a>

## SGizmoTreeTableRow::GenerateWidgetForColumn

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 136 · prototype

```
TSharedRef<SWidget> SGizmoTreeTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034480)

Комментарий исходника

```
Overridden from SMultiColumnTableRow.  Generates a widget for this column of the tree row.
```

<a id="sym-1034564"></a>

## SGizmoTree::SLATE_BEGIN_ARGS

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 146 · function

```
SGizmoTree::SLATE_BEGIN_ARGS(SGizmoTree)
```

AST · строки 146–147

```
147 Пустое тело функции.
```

<a id="sym-1034565"></a>

## SGizmoTree::SLATE_END_ARGS

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 148 · prototype

```
SGizmoTree::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1034566"></a>

## SGizmoTree::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 153 · prototype

```
void SGizmoTree::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034501)

<a id="sym-1034567"></a>

## SGizmoTree::GenerateContextObjectRow

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 155 · prototype

```
TSharedRef<ITableRow> SGizmoTree::GenerateContextObjectRow(TSharedPtr<FGizmoTreeViewModel::FGizmoTreeContextObjectViewModel> InContextObjectName,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034502)

<a id="sym-1034568"></a>

## SGizmoTree::UpdateGizmoChoices

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 157 · prototype

```
void SGizmoTree::UpdateGizmoChoices()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034505)

<a id="sym-1034569"></a>

## SGizmoTree::GetGizmoChoiceLabel

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 158 · prototype

```
FText SGizmoTree::GetGizmoChoiceLabel() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034506)

<a id="sym-1034570"></a>

## SGizmoTree::GenerateGizmoChoiceWidget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 159 · prototype

```
TSharedRef<SWidget> SGizmoTree::GenerateGizmoChoiceWidget(TSharedPtr<FName> InName)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034507)

<a id="sym-1034571"></a>

## SGizmoTree::OnGizmoChoiceChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 160 · prototype

```
void SGizmoTree::OnGizmoChoiceChanged(TSharedPtr<FName> InName,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034508)

<a id="sym-1034572"></a>

## SGizmoTree::IsShowingHidden

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 162 · prototype

```
ECheckBoxState SGizmoTree::IsShowingHidden() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034509)

<a id="sym-1034573"></a>

## SGizmoTree::OnShowHiddenChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 163 · prototype

```
void SGizmoTree::OnShowHiddenChanged(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034510)

<a id="sym-1034574"></a>

## SGizmoTree::IsShowingLastState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 165 · prototype

```
ECheckBoxState SGizmoTree::IsShowingLastState() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034511)

<a id="sym-1034575"></a>

## SGizmoTree::OnShowLastStateChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 166 · prototype

```
void SGizmoTree::OnShowLastStateChanged(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034512)

<a id="sym-1034576"></a>

## SGizmoTree::TryUpdateTreeItems

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 168 · prototype

```
bool SGizmoTree::TryUpdateTreeItems()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034513)

<a id="sym-1034577"></a>

## SGizmoTree::UpdateTreeItems

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 169 · prototype

```
bool SGizmoTree::UpdateTreeItems()
```

[Разбор связанной реализации](symbols-1035.md#sym-1034514)

<a id="sym-1034578"></a>

## SGizmoTree::UpdateTreeItems

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 170 · prototype

```
bool SGizmoTree::UpdateTreeItems(const UGizmoElementGroupBase * InGroupElement,const TSharedPtr<FGizmoTreeElementViewModel> & InParentItem,TArray<TSharedPtr<FGizmoTreeElementViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034516)

<a id="sym-1034579"></a>

## SGizmoTree::GetTreeChildren

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 171 · prototype

```
void SGizmoTree::GetTreeChildren(TSharedPtr<FGizmoTreeElementViewModel> InViewModel,TArray<TSharedPtr<FGizmoTreeElementViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034519)

<a id="sym-1034580"></a>

## SGizmoTree::GenerateTreeRow

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 172 · prototype

```
TSharedRef<ITableRow> SGizmoTree::GenerateTreeRow(TSharedPtr<FGizmoTreeElementViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-1035.md#sym-1034521)

<a id="sym-1034581"></a>

## SGizmoTree::GetToolManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 174 · prototype

```
UInteractiveToolManager * SGizmoTree::GetToolManager() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034523)

<a id="sym-1034582"></a>

## SGizmoTree::GetGizmoManager

Source/Editor/Experimental/EditorInteractiveToolsFramework/Private/Widgets/SGizmoTree.h, строка 175 · prototype

```
UEditorInteractiveGizmoManager * SGizmoTree::GetGizmoManager() const
```

[Разбор связанной реализации](symbols-1035.md#sym-1034524)

<a id="sym-1034583"></a>

## FEditor2DScrollBehaviorTarget::FEditor2DScrollBehaviorTarget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/2DViewportBehaviorTargets.h, строка 22 · prototype

```
UE_API FEditor2DScrollBehaviorTarget::FEditor2DScrollBehaviorTarget(FEditorViewportClient * ViewportClientIn)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032293)

<a id="sym-1034584"></a>

## FEditor2DScrollBehaviorTarget::CanBeginClickDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/2DViewportBehaviorTargets.h, строка 25 · prototype

```
UE_API FInputRayHit FEditor2DScrollBehaviorTarget::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032294)

Комментарий исходника

```
IClickDragBehaviorTarget
```

<a id="sym-1034585"></a>

## FEditor2DScrollBehaviorTarget::OnClickPress

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/2DViewportBehaviorTargets.h, строка 26 · prototype

```
UE_API void FEditor2DScrollBehaviorTarget::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032295)

<a id="sym-1034586"></a>

## FEditor2DScrollBehaviorTarget::OnClickDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/2DViewportBehaviorTargets.h, строка 27 · prototype

```
UE_API void FEditor2DScrollBehaviorTarget::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032296)

<a id="sym-1034587"></a>

## FEditor2DScrollBehaviorTarget::OnClickRelease

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/2DViewportBehaviorTargets.h, строка 28 · prototype

```
UE_API void FEditor2DScrollBehaviorTarget::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032297)

<a id="sym-1034588"></a>

## FEditor2DScrollBehaviorTarget::OnTerminateDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/2DViewportBehaviorTargets.h, строка 29 · prototype

```
UE_API void FEditor2DScrollBehaviorTarget::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032298)

<a id="sym-1034589"></a>

## FEditor2DMouseWheelZoomBehaviorTarget::FEditor2DMouseWheelZoomBehaviorTarget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/2DViewportBehaviorTargets.h, строка 47 · prototype

```
UE_API FEditor2DMouseWheelZoomBehaviorTarget::FEditor2DMouseWheelZoomBehaviorTarget(FEditorViewportClient * ViewportClientIn)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032299)

<a id="sym-1034590"></a>

## FEditor2DMouseWheelZoomBehaviorTarget::ShouldRespondToMouseWheel

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/2DViewportBehaviorTargets.h, строка 50 · prototype

```
UE_API FInputRayHit FEditor2DMouseWheelZoomBehaviorTarget::ShouldRespondToMouseWheel(const FInputDeviceRay & CurrentPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032300)

Комментарий исходника

```
IMouseWheelBehaviorTarget
```

<a id="sym-1034591"></a>

## FEditor2DMouseWheelZoomBehaviorTarget::OnMouseWheelScrollUp

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/2DViewportBehaviorTargets.h, строка 51 · prototype

```
UE_API void FEditor2DMouseWheelZoomBehaviorTarget::OnMouseWheelScrollUp(const FInputDeviceRay & CurrentPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032301)

<a id="sym-1034592"></a>

## FEditor2DMouseWheelZoomBehaviorTarget::OnMouseWheelScrollDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/2DViewportBehaviorTargets.h, строка 52 · prototype

```
UE_API void FEditor2DMouseWheelZoomBehaviorTarget::OnMouseWheelScrollDown(const FInputDeviceRay & CurrentPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032302)

<a id="sym-1034593"></a>

## FEditor2DMouseWheelZoomBehaviorTarget::SetZoomAmount

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/2DViewportBehaviorTargets.h, строка 61 · prototype

```
UE_API void FEditor2DMouseWheelZoomBehaviorTarget::SetZoomAmount(double PercentZoomIn)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032303)

Комментарий исходника

```
@param PercentZoomIn How much to move forward on each mouse wheel forward scroll. For instance,
 passing 20 here will decrease the distance to the XY plane by 20% each time. The zoom out amount
 will be set in such a way that it undoes the same effect. For instance if 20 was passed here,
 zoom out amount will be 25% since zooming in by 20% and then out by 25% of the result gets you
 back to where you were.
```

<a id="sym-1034594"></a>

## FEditor2DMouseWheelZoomBehaviorTarget::SetZoomLimits

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/2DViewportBehaviorTargets.h, строка 62 · prototype

```
UE_API void FEditor2DMouseWheelZoomBehaviorTarget::SetZoomLimits(double ZoomInLimitIn,double ZoomOutLimitIn)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032304)

<a id="sym-1034595"></a>

## FEditor2DMouseWheelZoomBehaviorTarget::SetCameraFarPlaneWorldZ

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/2DViewportBehaviorTargets.h, строка 64 · prototype

```
UE_API void FEditor2DMouseWheelZoomBehaviorTarget::SetCameraFarPlaneWorldZ(double CameraFarPlaneWorldZIn)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032305)

<a id="sym-1034596"></a>

## FEditor2DMouseWheelZoomBehaviorTarget::SetCameraNearPlaneProportionZ

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/2DViewportBehaviorTargets.h, строка 65 · prototype

```
UE_API void FEditor2DMouseWheelZoomBehaviorTarget::SetCameraNearPlaneProportionZ(double CameraFarPlaneProportionZIn)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032306)

<a id="sym-1034597"></a>

## UMultiButtonClickDragBehavior::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 30 · prototype

```
UE_API void UMultiButtonClickDragBehavior::Initialize()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032307)

Комментарий исходника

```
UClickDragInputBehavior  implementation
```

<a id="sym-1034598"></a>

## UMultiButtonClickDragBehavior::CanBeginClickDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 32 · prototype

```
FInputRayHit UMultiButtonClickDragBehavior::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032311)

<a id="sym-1034599"></a>

## UMultiButtonClickDragBehavior::OnClickPress

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 33 · prototype

```
void UMultiButtonClickDragBehavior::OnClickPress(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032312)

<a id="sym-1034600"></a>

## UMultiButtonClickDragBehavior::OnClickDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 34 · prototype

```
void UMultiButtonClickDragBehavior::OnClickDrag(const FInputDeviceRay & InDragPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032313)

<a id="sym-1034601"></a>

## UMultiButtonClickDragBehavior::OnClickRelease

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 35 · prototype

```
void UMultiButtonClickDragBehavior::OnClickRelease(const FInputDeviceRay & InReleasePos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032314)

<a id="sym-1034602"></a>

## UMultiButtonClickDragBehavior::OnTerminateDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 36 · prototype

```
void UMultiButtonClickDragBehavior::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032315)

<a id="sym-1034603"></a>

## UMultiButtonClickDragBehavior::WantsCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 40 · prototype

```
FInputCaptureRequest UMultiButtonClickDragBehavior::WantsCapture(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032308)

<a id="sym-1034604"></a>

## UMultiButtonClickDragBehavior::BeginCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 41 · prototype

```
FInputCaptureUpdate UMultiButtonClickDragBehavior::BeginCapture(const FInputDeviceState & Input,EInputCaptureSide Side)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032309)

<a id="sym-1034605"></a>

## UMultiButtonClickDragBehavior::UpdateCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 42 · prototype

```
FInputCaptureUpdate UMultiButtonClickDragBehavior::UpdateCapture(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032310)

<a id="sym-1034606"></a>

## UMultiButtonClickDragBehavior::__anon52e1d7dc0102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 45 · function

```
UMultiButtonClickDragBehavior::__anon52e1d7dc0102(const FInputDeviceRay&)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — []
45 Возвращает FInputRayHit()
```

<a id="sym-1034607"></a>

## UMultiButtonClickDragBehavior::__anon52e1d7dc0202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 48 · function

```
UMultiButtonClickDragBehavior::__anon52e1d7dc0202(const FInputDeviceRay&)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — []
48 Пустое тело функции.
```

<a id="sym-1034608"></a>

## UMultiButtonClickDragBehavior::__anon52e1d7dc0302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 51 · function

```
UMultiButtonClickDragBehavior::__anon52e1d7dc0302(const FInputDeviceRay&)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — []
51 Пустое тело функции.
```

<a id="sym-1034609"></a>

## UMultiButtonClickDragBehavior::__anon52e1d7dc0402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 54 · function

```
UMultiButtonClickDragBehavior::__anon52e1d7dc0402(const FInputDeviceRay&)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — []
54 Пустое тело функции.
```

<a id="sym-1034610"></a>

## UMultiButtonClickDragBehavior::__anon52e1d7dc0502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 57 · function

```
UMultiButtonClickDragBehavior::__anon52e1d7dc0502()
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — []
57 Пустое тело функции.
```

<a id="sym-1034611"></a>

## UMultiButtonClickDragBehavior::__anon52e1d7dc0602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 60 · function

```
UMultiButtonClickDragBehavior::__anon52e1d7dc0602(const FInputDeviceState&)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — []
60 Пустое тело функции.
```

<a id="sym-1034612"></a>

## UMultiButtonClickDragBehavior::EnableButton

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 63 · prototype

```
UE_API void UMultiButtonClickDragBehavior::EnableButton(const FKey & InButton)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032316)

Комментарий исходника

```
enable InButton so that in can be captured
```

<a id="sym-1034613"></a>

## UMultiButtonClickDragBehavior::DisableButton

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 66 · prototype

```
UE_API void UMultiButtonClickDragBehavior::DisableButton(const FKey & InButton)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032317)

Комментарий исходника

```
disable InButton so that it's not captured
```

<a id="sym-1034614"></a>

## UMultiButtonClickDragBehavior::IsAnyButtonDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 71 · prototype

```
bool UMultiButtonClickDragBehavior::IsAnyButtonDown(const FInputDeviceState & InInput)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032321)

Комментарий исходника

```
@return true if any captured button is down.
```

<a id="sym-1034615"></a>

## UMultiButtonClickDragBehavior::DidAnyButtonChangeState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 74 · prototype

```
bool UMultiButtonClickDragBehavior::DidAnyButtonChangeState(const FInputDeviceState & InInput) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032322)

Комментарий исходника

```
@return true if any captured button changed its bPressed/bReleased state.
```

<a id="sym-1034616"></a>

## UMultiButtonClickDragBehavior::HandlesLeftMouseButton

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 77 · prototype

```
bool UMultiButtonClickDragBehavior::HandlesLeftMouseButton() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032318)

Комментарий исходника

```
@return true if left mouse button is handled.
```

<a id="sym-1034617"></a>

## UMultiButtonClickDragBehavior::HandlesMiddleMouseButton

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 80 · prototype

```
bool UMultiButtonClickDragBehavior::HandlesMiddleMouseButton() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032319)

Комментарий исходника

```
@return true if middle mouse button is handled.
```

<a id="sym-1034618"></a>

## UMultiButtonClickDragBehavior::HandlesRightMouseButton

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/MultiButtonClickDragBehavior.h, строка 83 · prototype

```
bool UMultiButtonClickDragBehavior::HandlesRightMouseButton() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032320)

Комментарий исходника

```
@return true if right mouse button is handled.
```

<a id="sym-1034619"></a>

## ISingleClickAndDragBehaviorTarget::~ISingleClickAndDragBehaviorTarget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 20 · prototype

```
ISingleClickAndDragBehaviorTarget::~ISingleClickAndDragBehaviorTarget()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1034620"></a>

## ISingleClickAndDragBehaviorTarget::CanBeginSingleClickAndDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 27 · prototype

```
FInputRayHit ISingleClickAndDragBehaviorTarget::CanBeginSingleClickAndDragSequence(const FInputDeviceRay & InPressPos)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1034621"></a>

## ISingleClickAndDragBehaviorTarget::OnClickPress

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 33 · prototype

```
void ISingleClickAndDragBehaviorTarget::OnClickPress(const FInputDeviceRay & InPressPos)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1034622"></a>

## ISingleClickAndDragBehaviorTarget::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 39 · prototype

```
void ISingleClickAndDragBehaviorTarget::OnDragStart(const FInputDeviceRay & InDragPos)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1034623"></a>

## ISingleClickAndDragBehaviorTarget::OnClickDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 45 · prototype

```
void ISingleClickAndDragBehaviorTarget::OnClickDrag(const FInputDeviceRay & InDragPos)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1034624"></a>

## ISingleClickAndDragBehaviorTarget::OnClickRelease

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 51 · prototype

```
void ISingleClickAndDragBehaviorTarget::OnClickRelease(const FInputDeviceRay & InReleasePos,bool bInIsDragOperation)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1034625"></a>

## ISingleClickAndDragBehaviorTarget::OnTerminateSingleClickAndDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 56 · prototype

```
void ISingleClickAndDragBehaviorTarget::OnTerminateSingleClickAndDragSequence()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1034626"></a>

## USingleClickAndDragBehavior::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 93 · prototype

```
UE_API void USingleClickAndDragBehavior::Initialize(ISingleClickAndDragBehaviorTarget * InTarget)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032323)

Комментарий исходника

```
Set the targets for Click and Drag interactions
```

<a id="sym-1034627"></a>

## USingleClickAndDragBehavior::GetPriority

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 100 · prototype

```
FInputCapturePriority USingleClickAndDragBehavior::GetPriority()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032324)

<a id="sym-1034628"></a>

## USingleClickAndDragBehavior::WantsCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 101 · prototype

```
FInputCaptureRequest USingleClickAndDragBehavior::WantsCapture(const FInputDeviceState & InInputState)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032325)

<a id="sym-1034629"></a>

## USingleClickAndDragBehavior::BeginCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 102 · prototype

```
FInputCaptureUpdate USingleClickAndDragBehavior::BeginCapture(const FInputDeviceState & InInputState,EInputCaptureSide InCaptureSide)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032326)

<a id="sym-1034630"></a>

## USingleClickAndDragBehavior::UpdateCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 103 · prototype

```
FInputCaptureUpdate USingleClickAndDragBehavior::UpdateCapture(const FInputDeviceState & InInputState,const FInputCaptureData & InCaptureData)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032327)

<a id="sym-1034631"></a>

## USingleClickAndDragBehavior::ForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 104 · prototype

```
void USingleClickAndDragBehavior::ForceEndCapture(const FInputCaptureData & InCaptureData)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032328)

<a id="sym-1034632"></a>

## USingleClickAndDragBehavior::GetDeviceRay

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 106 · prototype

```
FInputDeviceRay USingleClickAndDragBehavior::GetDeviceRay(const FInputDeviceState & InInputDeviceState)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032330)

<a id="sym-1034633"></a>

## USingleClickAndDragBehavior::UsesUnboundedCursor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 108 · prototype

```
UE_API bool USingleClickAndDragBehavior::UsesUnboundedCursor() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032331)

<a id="sym-1034634"></a>

## USingleClickAndDragBehavior::SetUsesUnboundedCursor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 109 · prototype

```
UE_API void USingleClickAndDragBehavior::SetUsesUnboundedCursor(TAttribute<bool> InUsesUnboundedCursor)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032332)

<a id="sym-1034635"></a>

## USingleClickAndDragBehavior::SetPendingDragPriority

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 111 · prototype

```
UE_API void USingleClickAndDragBehavior::SetPendingDragPriority(TOptional<FInputCapturePriority> InPriority)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032333)

<a id="sym-1034636"></a>

## USingleClickAndDragBehavior::OnClickPressInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 132 · prototype

```
void USingleClickAndDragBehavior::OnClickPressInternal(const FInputDeviceState & InInput,EInputCaptureSide InSide)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032334)

Комментарий исходника

```
Internal function that forwards click evens to Target::OnClickPress, you can customize behavior here
```

<a id="sym-1034637"></a>

## USingleClickAndDragBehavior::OnDragStartedInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 137 · prototype

```
void USingleClickAndDragBehavior::OnDragStartedInternal(const FInputDeviceState & InInput,const FInputCaptureData & InData)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032335)

Комментарий исходника

```
Internal function that forwards click evens to Target::OnDragStarted, you can customize behavior here
```

<a id="sym-1034638"></a>

## USingleClickAndDragBehavior::OnClickDragInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 142 · prototype

```
void USingleClickAndDragBehavior::OnClickDragInternal(const FInputDeviceState & InInput,const FInputCaptureData & InData)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032336)

Комментарий исходника

```
Internal function that forwards click evens to Target::OnClickDrag, you can customize behavior here
```

<a id="sym-1034639"></a>

## USingleClickAndDragBehavior::OnClickReleaseInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 147 · prototype

```
void USingleClickAndDragBehavior::OnClickReleaseInternal(const FInputDeviceState & InInput,const FInputCaptureData & InData)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032337)

Комментарий исходника

```
Internal function that forwards click evens to Target::OnClickRelease, you can customize behavior here
```

<a id="sym-1034640"></a>

## USingleClickAndDragBehavior::UpdateDragDistance

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 150 · prototype

```
void USingleClickAndDragBehavior::UpdateDragDistance(const FInputDeviceState & InInputState)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032329)

<a id="sym-1034641"></a>

## ULocalSingleClickAndDragBehavior::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 199 · prototype

```
void ULocalSingleClickAndDragBehavior::Initialize(ISingleClickAndDragBehaviorTarget * InTarget)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032338)

Комментарий исходника

```
Initializes the behavior with a fallback target. Any null function pointers will fall back to the provided target.
```

<a id="sym-1034642"></a>

## ULocalSingleClickAndDragBehavior::CanBeginSingleClickAndDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 200 · prototype

```
FInputRayHit ULocalSingleClickAndDragBehavior::CanBeginSingleClickAndDragSequence(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032339)

<a id="sym-1034643"></a>

## ULocalSingleClickAndDragBehavior::OnClickPress

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 201 · prototype

```
void ULocalSingleClickAndDragBehavior::OnClickPress(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032340)

<a id="sym-1034644"></a>

## ULocalSingleClickAndDragBehavior::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 202 · prototype

```
void ULocalSingleClickAndDragBehavior::OnDragStart(const FInputDeviceRay & InDragPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032341)

<a id="sym-1034645"></a>

## ULocalSingleClickAndDragBehavior::OnClickDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 203 · prototype

```
void ULocalSingleClickAndDragBehavior::OnClickDrag(const FInputDeviceRay & InDragPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032342)

<a id="sym-1034646"></a>

## ULocalSingleClickAndDragBehavior::OnClickRelease

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 204 · prototype

```
void ULocalSingleClickAndDragBehavior::OnClickRelease(const FInputDeviceRay & InReleasePos,bool bInIsDragOperation)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032343)

<a id="sym-1034647"></a>

## ULocalSingleClickAndDragBehavior::OnTerminateSingleClickAndDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/SingleClickAndDragBehavior.h, строка 205 · prototype

```
void ULocalSingleClickAndDragBehavior::OnTerminateSingleClickAndDragSequence()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032344)

<a id="sym-1034648"></a>

## IViewportClickBehaviorTarget::~IViewportClickBehaviorTarget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickBehavior.h, строка 16 · prototype

```
IViewportClickBehaviorTarget::~IViewportClickBehaviorTarget()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1034649"></a>

## IViewportClickBehaviorTarget::IsHitByClick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickBehavior.h, строка 23 · prototype

```
FInputRayHit IViewportClickBehaviorTarget::IsHitByClick(const FInputDeviceRay & PressPos)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1034650"></a>

## IViewportClickBehaviorTarget::OnClickDown

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickBehavior.h, строка 28 · prototype

```
void IViewportClickBehaviorTarget::OnClickDown(const FInputDeviceRay & InClickPos)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1034651"></a>

## IViewportClickBehaviorTarget::OnClickUp

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickBehavior.h, строка 33 · prototype

```
void IViewportClickBehaviorTarget::OnClickUp(const FInputDeviceRay & InClickPos)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1034652"></a>

## IViewportClickBehaviorTarget::OnStateUpdated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickBehavior.h, строка 38 · prototype

```
void IViewportClickBehaviorTarget::OnStateUpdated(const FInputDeviceState & InInputDeviceState)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1034653"></a>

## IViewportClickBehaviorTarget::OnForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickBehavior.h, строка 43 · function

```
void IViewportClickBehaviorTarget::OnForceEndCapture()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-1034654"></a>

## UViewportClickBehavior::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickBehavior.h, строка 55 · prototype

```
UE_API void UViewportClickBehavior::Initialize(IViewportClickBehaviorTarget * InTarget)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032345)

<a id="sym-1034655"></a>

## UViewportClickBehavior::GetPriority

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickBehavior.h, строка 57 · prototype

```
UE_API FInputCapturePriority UViewportClickBehavior::GetPriority()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032346)

<a id="sym-1034656"></a>

## UViewportClickBehavior::WantsCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickBehavior.h, строка 58 · prototype

```
UE_API FInputCaptureRequest UViewportClickBehavior::WantsCapture(const FInputDeviceState & InputState)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032347)

<a id="sym-1034657"></a>

## UViewportClickBehavior::BeginCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickBehavior.h, строка 59 · prototype

```
UE_API FInputCaptureUpdate UViewportClickBehavior::BeginCapture(const FInputDeviceState & InputState,EInputCaptureSide eSide)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032348)

<a id="sym-1034658"></a>

## UViewportClickBehavior::UpdateCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickBehavior.h, строка 60 · prototype

```
UE_API FInputCaptureUpdate UViewportClickBehavior::UpdateCapture(const FInputDeviceState & InputState,const FInputCaptureData & CaptureData)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032349)

<a id="sym-1034659"></a>

## UViewportClickBehavior::ForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickBehavior.h, строка 62 · prototype

```
UE_API void UViewportClickBehavior::ForceEndCapture(const FInputCaptureData & CaptureData)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032350)

<a id="sym-1034660"></a>

## UViewportClickBehavior::SetBindings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickBehavior.h, строка 64 · prototype

```
UE_API void UViewportClickBehavior::SetBindings(const TArray<UE::Editor::ViewportInteractions::FButtonBinding> & InBindings)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032351)

<a id="sym-1034661"></a>

## UViewportClickBehavior::GetDeviceRay

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickBehavior.h, строка 67 · prototype

```
UE_API FInputDeviceRay UViewportClickBehavior::GetDeviceRay(const FInputDeviceState & InInputDeviceState)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032352)

Комментарий исходника

```
@return current 3D world ray and optional 2D position for Target Device
```

<a id="sym-1034662"></a>

## UViewportClickBehavior::GetMousePosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickBehavior.h, строка 69 · prototype

```
UE_API const FVector2D & UViewportClickBehavior::GetMousePosition(const FInputDeviceState & InInputDeviceState) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032353)

<a id="sym-1034663"></a>

## UViewportClickBehavior::OnStateUpdatedInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickBehavior.h, строка 72 · prototype

```
UE_API void UViewportClickBehavior::OnStateUpdatedInternal(const FInputDeviceState & InInputDeviceState)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032356)

<a id="sym-1034664"></a>

## UViewportClickBehavior::OnClickDownInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickBehavior.h, строка 73 · prototype

```
UE_API void UViewportClickBehavior::OnClickDownInternal(const FInputDeviceState & InputState)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032354)

<a id="sym-1034665"></a>

## UViewportClickBehavior::OnClickUpInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickBehavior.h, строка 74 · prototype

```
UE_API void UViewportClickBehavior::OnClickUpInternal(const FInputDeviceState & InputState)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032355)

<a id="sym-1034666"></a>

## UViewportClickBehavior::GetCapturePriority

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickBehavior.h, строка 76 · prototype

```
UE_API TOptional<FInputCapturePriority> UViewportClickBehavior::GetCapturePriority(UE::Editor::ViewportInteractions::EInputStage Stage,const FInputDeviceState & InputState) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032357)

<a id="sym-1034667"></a>

## IViewportClickDragBehaviorTarget::~IViewportClickDragBehaviorTarget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 32 · prototype

```
IViewportClickDragBehaviorTarget::~IViewportClickDragBehaviorTarget()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1034668"></a>

## IViewportClickDragBehaviorTarget::CanBeginClickDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 39 · prototype

```
FInputRayHit IViewportClickDragBehaviorTarget::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1034669"></a>

## IViewportClickDragBehaviorTarget::OnBeginCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 45 · function

```
void IViewportClickDragBehaviorTarget::OnBeginCapture(const FInputDeviceRay & InClickPressPos)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1034670"></a>

## IViewportClickDragBehaviorTarget::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 51 · prototype

```
void IViewportClickDragBehaviorTarget::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1034671"></a>

## IViewportClickDragBehaviorTarget::OnDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 57 · prototype

```
void IViewportClickDragBehaviorTarget::OnDrag(const FDragArgs & InDrag)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1034672"></a>

## IViewportClickDragBehaviorTarget::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 63 · prototype

```
void IViewportClickDragBehaviorTarget::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1034673"></a>

## IViewportClickDragBehaviorTarget::OnStateUpdated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 69 · prototype

```
void IViewportClickDragBehaviorTarget::OnStateUpdated(const FInputDeviceState & InInputDeviceState)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1034674"></a>

## IViewportClickDragBehaviorTarget::OnEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 74 · function

```
void IViewportClickDragBehaviorTarget::OnEndCapture(EEndCaptureReason InReason)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1034675"></a>

## UViewportClickDragBehavior::DECLARE_DELEGATE_RetVal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 89 · prototype

```
UViewportClickDragBehavior::DECLARE_DELEGATE_RetVal(const UE::Editor::ViewportInteractions::FButtonBindings &,FGetBindingsDelegate)
```

Явное объявление · строки 89–89

```
Объявляет одноадресный делегат. Аргументы объявления — (const UE::Editor::ViewportInteractions::FButtonBindings &,FGetBindingsDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1034676"></a>

## UViewportClickDragBehavior::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 91 · prototype

```
UE_API void UViewportClickDragBehavior::Initialize(IViewportClickDragBehaviorTarget * InTarget)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032358)

<a id="sym-1034677"></a>

## UViewportClickDragBehavior::SetDragConfirmedPriority

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 97 · prototype

```
UE_API void UViewportClickDragBehavior::SetDragConfirmedPriority(FInputCapturePriority InDragConfirmedPriority)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032359)

Комментарий исходника

```
Set the priority this Drag Behavior will return from GetPriority once the current interaction is confirmed to be a drag.
Should be higher than its DefaultPriority, and higher than the priority of any other behavior it wants to steal capture from
```

<a id="sym-1034678"></a>

## UViewportClickDragBehavior::GetPriority

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 99 · prototype

```
UE_API FInputCapturePriority UViewportClickDragBehavior::GetPriority()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032360)

<a id="sym-1034679"></a>

## UViewportClickDragBehavior::WantsCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 101 · prototype

```
UE_API FInputCaptureRequest UViewportClickDragBehavior::WantsCapture(const FInputDeviceState & InputState)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032361)

<a id="sym-1034680"></a>

## UViewportClickDragBehavior::BeginCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 102 · prototype

```
UE_API FInputCaptureUpdate UViewportClickDragBehavior::BeginCapture(const FInputDeviceState & InputState,EInputCaptureSide eSide)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032362)

<a id="sym-1034681"></a>

## UViewportClickDragBehavior::UpdateCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 103 · prototype

```
UE_API FInputCaptureUpdate UViewportClickDragBehavior::UpdateCapture(const FInputDeviceState & InputState,const FInputCaptureData & CaptureData)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032363)

<a id="sym-1034682"></a>

## UViewportClickDragBehavior::ForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 104 · prototype

```
UE_API void UViewportClickDragBehavior::ForceEndCapture(const FInputCaptureData & CaptureData)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032364)

<a id="sym-1034683"></a>

## UViewportClickDragBehavior::SetBindings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 106 · prototype

```
UE_API void UViewportClickDragBehavior::SetBindings(const TArray<UE::Editor::ViewportInteractions::FButtonBinding> & InBindings)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032365)

<a id="sym-1034684"></a>

## UViewportClickDragBehavior::SetBindings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 107 · prototype

```
UE_API void UViewportClickDragBehavior::SetBindings(const FGetBindingsDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032366)

<a id="sym-1034685"></a>

## UViewportClickDragBehavior::GetDeviceRay

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 110 · prototype

```
UE_API FInputDeviceRay UViewportClickDragBehavior::GetDeviceRay(const FInputDeviceState & InInputDeviceState)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032367)

Комментарий исходника

```
@return current 3D world ray and optional 2D position for Target Device
```

<a id="sym-1034686"></a>

## UViewportClickDragBehavior::GetMousePosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 113 · prototype

```
UE_API const FVector2D & UViewportClickDragBehavior::GetMousePosition(const FInputDeviceState & InInputDeviceState) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032368)

Комментарий исходника

```
Extract the current mouse position from the Input Device State
```

<a id="sym-1034687"></a>

## UViewportClickDragBehavior::UsesUnboundedCursor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 115 · prototype

```
UE_API bool UViewportClickDragBehavior::UsesUnboundedCursor() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032369)

<a id="sym-1034688"></a>

## UViewportClickDragBehavior::SetUsesUnboundedCursor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 120 · prototype

```
UE_API void UViewportClickDragBehavior::SetUsesUnboundedCursor(TAttribute<bool> InUsesUnboundedCursor)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032370)

Комментарий исходника

```
Call to set the default unbounded cursor attribute.
```

<a id="sym-1034689"></a>

## UViewportClickDragBehavior::SetRequireDistanceThresholdOnCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 126 · prototype

```
UE_API void UViewportClickDragBehavior::SetRequireDistanceThresholdOnCapture(TAttribute<bool> InRequireDistanceThresholdOnCapture)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032371)

Комментарий исходника

```
Call to set whether drag starts should be contingent on the distance threshold when this behavior has capture.
Default false. When false, this behavior will immediately start the drag operation when it wins capture.
```

<a id="sym-1034690"></a>

## UViewportClickDragBehavior::ResetDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 131 · prototype

```
UE_API void UViewportClickDragBehavior::ResetDrag(const FInputDeviceState & InputState)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032372)

Комментарий исходника

```
Reset drag state and tracked drag distance. Calls OnDragEnd() but does not exit the behavior.
```

<a id="sym-1034691"></a>

## UViewportClickDragBehavior::IsDragging

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 133 · function

```
bool UViewportClickDragBehavior::IsDragging() const
```

AST · строки 133–133

```
133 Возвращает bDragging
```

<a id="sym-1034692"></a>

## UViewportClickDragBehavior::GetMouseDownPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 134 · function

```
FVector2D UViewportClickDragBehavior::GetMouseDownPosition() const
```

AST · строки 134–134

```
134 Возвращает MouseDownPosition
```

<a id="sym-1034693"></a>

## UViewportClickDragBehavior::OnDragStartInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 138 · prototype

```
UE_API void UViewportClickDragBehavior::OnDragStartInternal(const FInputDeviceState & InputState)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032373)

<a id="sym-1034694"></a>

## UViewportClickDragBehavior::OnClickDragInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 139 · prototype

```
UE_API void UViewportClickDragBehavior::OnClickDragInternal(const FInputDeviceState & InputState,const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032374)

<a id="sym-1034695"></a>

## UViewportClickDragBehavior::OnDragEndInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 142 · prototype

```
UE_API void UViewportClickDragBehavior::OnDragEndInternal(const FInputDeviceState & InputState,const FInputCaptureData & Data)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032375)

<a id="sym-1034696"></a>

## UViewportClickDragBehavior::OnStateUpdatedInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 146 · prototype

```
void UViewportClickDragBehavior::OnStateUpdatedInternal(const FInputDeviceState & InInputDeviceState)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032376)

<a id="sym-1034697"></a>

## UViewportClickDragBehavior::HasMovedEnoughForDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 148 · prototype

```
bool UViewportClickDragBehavior::HasMovedEnoughForDrag() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032377)

<a id="sym-1034698"></a>

## UViewportClickDragBehavior::GetBindings

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 149 · prototype

```
const UE::Editor::ViewportInteractions::FButtonBindings & UViewportClickDragBehavior::GetBindings() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032378)

<a id="sym-1034699"></a>

## UViewportClickDragBehavior::GetCapturePriority

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 150 · prototype

```
UE_API TOptional<FInputCapturePriority> UViewportClickDragBehavior::GetCapturePriority(UE::Editor::ViewportInteractions::EInputStage Stage,const FInputDeviceState & InputState) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032379)

<a id="sym-1034700"></a>

## ULocalViewportClickDragBehavior::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 201 · function

```
void ULocalViewportClickDragBehavior::Initialize()
```

Передаёт управление Initialize с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает Initialize(this)
```

<a id="sym-1034701"></a>

## ULocalViewportClickDragBehavior::__anon41058c550102

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 208 · function

```
ULocalViewportClickDragBehavior::__anon41058c550102(const FInputDeviceRay&)
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — []
209 Возвращает FInputRayHit()
```

<a id="sym-1034702"></a>

## ULocalViewportClickDragBehavior::__anon41058c550202

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 214 · function

```
ULocalViewportClickDragBehavior::__anon41058c550202(const FInputDeviceRay&)
```

Лямбда AST · строки 214–215

```
213 Захват лямбды — []
214 Пустое тело функции.
```

<a id="sym-1034703"></a>

## ULocalViewportClickDragBehavior::__anon41058c550302

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 219 · function

```
ULocalViewportClickDragBehavior::__anon41058c550302(const FDragArgs&)
```

Лямбда AST · строки 219–220

```
218 Захват лямбды — []
219 Пустое тело функции.
```

<a id="sym-1034704"></a>

## ULocalViewportClickDragBehavior::__anon41058c550402

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 224 · function

```
ULocalViewportClickDragBehavior::__anon41058c550402(const FInputDeviceRay&)
```

Лямбда AST · строки 224–225

```
223 Захват лямбды — []
224 Пустое тело функции.
```

<a id="sym-1034705"></a>

## ULocalViewportClickDragBehavior::__anon41058c550502

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 229 · function

```
ULocalViewportClickDragBehavior::__anon41058c550502(EEndCaptureReason Reason)
```

Лямбда AST · строки 229–230

```
228 Захват лямбды — []
229 Пустое тело функции.
```

<a id="sym-1034706"></a>

## ULocalViewportClickDragBehavior::__anon41058c550602

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 234 · function

```
ULocalViewportClickDragBehavior::__anon41058c550602(const FInputDeviceState&)
```

Лямбда AST · строки 234–235

```
233 Захват лямбды — []
234 Пустое тело функции.
```

<a id="sym-1034707"></a>

## ULocalViewportClickDragBehavior::CanBeginClickDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 237 · function

```
FInputRayHit ULocalViewportClickDragBehavior::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

Возвращает результат CanBeginClickDragFunc с аргументами PressPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает CanBeginClickDragFunc(PressPos)
```

<a id="sym-1034708"></a>

## ULocalViewportClickDragBehavior::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 242 · function

```
void ULocalViewportClickDragBehavior::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

Передаёт управление OnDragStartFunc с аргументами InDragStartPos. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает OnDragStartFunc(InDragStartPos)
```

<a id="sym-1034709"></a>

## ULocalViewportClickDragBehavior::OnDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 247 · function

```
void ULocalViewportClickDragBehavior::OnDrag(const FDragArgs & DragPos)
```

Передаёт управление OnDragFunc с аргументами DragPos. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает OnDragFunc(DragPos)
```

<a id="sym-1034710"></a>

## ULocalViewportClickDragBehavior::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 252 · function

```
void ULocalViewportClickDragBehavior::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

Передаёт управление OnDragEndFunc с аргументами InDragEndPos. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает OnDragEndFunc(InDragEndPos)
```

<a id="sym-1034711"></a>

## ULocalViewportClickDragBehavior::OnStateUpdated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 257 · function

```
void ULocalViewportClickDragBehavior::OnStateUpdated(const FInputDeviceState & InInputDeviceState)
```

Передаёт управление OnStateUpdatedFunc с аргументами InInputDeviceState. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает OnStateUpdatedFunc(InInputDeviceState)
```

<a id="sym-1034712"></a>

## ULocalViewportClickDragBehavior::OnEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportClickDragBehavior.h, строка 262 · function

```
void ULocalViewportClickDragBehavior::OnEndCapture(EEndCaptureReason InReason)
```

Передаёт управление OnEndCaptureFunc с аргументами InReason. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает OnEndCaptureFunc(InReason)
```

<a id="sym-1034713"></a>

## IQuickToggleBehaviorTarget::~IQuickToggleBehaviorTarget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportQuickToggleInputBehavior.h, строка 13 · prototype

```
IQuickToggleBehaviorTarget::~IQuickToggleBehaviorTarget()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1034714"></a>

## IQuickToggleBehaviorTarget::OnQuickToggle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportQuickToggleInputBehavior.h, строка 15 · function

```
void IQuickToggleBehaviorTarget::OnQuickToggle(const FKey & InKey)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1034715"></a>

## UViewportQuickToggleInputBehavior::UViewportQuickToggleInputBehavior

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportQuickToggleInputBehavior.h, строка 24 · function

```
UViewportQuickToggleInputBehavior::UViewportQuickToggleInputBehavior()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1034716"></a>

## UViewportQuickToggleInputBehavior::GetSupportedDevices

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportQuickToggleInputBehavior.h, строка 26 · function

```
EInputDevices UViewportQuickToggleInputBehavior::GetSupportedDevices()
```

AST · строки 26–29

```
28 Возвращает EInputDevices::Keyboard
```

<a id="sym-1034717"></a>

## UViewportQuickToggleInputBehavior::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportQuickToggleInputBehavior.h, строка 31 · prototype

```
void UViewportQuickToggleInputBehavior::Initialize(IQuickToggleBehaviorTarget * InTarget,const FKey & InKey)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032386)

<a id="sym-1034718"></a>

## UViewportQuickToggleInputBehavior::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportQuickToggleInputBehavior.h, строка 32 · prototype

```
void UViewportQuickToggleInputBehavior::Initialize(IQuickToggleBehaviorTarget * InTarget,const TArray<FKey> & InKeys)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032387)

<a id="sym-1034719"></a>

## UViewportQuickToggleInputBehavior::WantsCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportQuickToggleInputBehavior.h, строка 34 · prototype

```
FInputCaptureRequest UViewportQuickToggleInputBehavior::WantsCapture(const FInputDeviceState & InputState)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032388)

<a id="sym-1034720"></a>

## UViewportQuickToggleInputBehavior::WantsForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportQuickToggleInputBehavior.h, строка 35 · prototype

```
bool UViewportQuickToggleInputBehavior::WantsForceEndCapture()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032389)

<a id="sym-1034721"></a>

## UViewportQuickToggleInputBehavior::ForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportQuickToggleInputBehavior.h, строка 36 · prototype

```
void UViewportQuickToggleInputBehavior::ForceEndCapture(const FInputCaptureData & CaptureData)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032390)

<a id="sym-1034722"></a>

## UViewportQuickToggleInputBehavior::OnKeyPressedInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportQuickToggleInputBehavior.h, строка 38 · prototype

```
void UViewportQuickToggleInputBehavior::OnKeyPressedInternal(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032391)

<a id="sym-1034723"></a>

## UViewportQuickToggleInputBehavior::OnKeyReleasedInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportQuickToggleInputBehavior.h, строка 39 · prototype

```
void UViewportQuickToggleInputBehavior::OnKeyReleasedInternal(const FInputDeviceState & Input)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032392)

<a id="sym-1034724"></a>

## UViewportQuickToggleInputBehavior::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportQuickToggleInputBehavior.h, строка 45 · function

```
void UViewportQuickToggleInputBehavior::Initialize(IKeyInputBehaviorTarget * InTarget,const FKey & InKey)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1034725"></a>

## UViewportQuickToggleInputBehavior::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportQuickToggleInputBehavior.h, строка 46 · function

```
void UViewportQuickToggleInputBehavior::Initialize(IKeyInputBehaviorTarget * InTarget,const TArray<FKey> & InKeys)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1034726"></a>

## UViewportQuickToggleInputBehavior::CanQuickToggle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/Behaviors/ViewportQuickToggleInputBehavior.h, строка 48 · prototype

```
bool UViewportQuickToggleInputBehavior::CanQuickToggle(const FInputDeviceState & Input) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032393)

<a id="sym-1034727"></a>

## UBoxSelectInteraction::UBoxSelectInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/BoxSelectInteraction.h, строка 19 · prototype

```
UBoxSelectInteraction::UBoxSelectInteraction()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032531)

<a id="sym-1034728"></a>

## UBoxSelectInteraction::CanBeginClickDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/BoxSelectInteraction.h, строка 22 · prototype

```
FInputRayHit UBoxSelectInteraction::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032532)

Комментарий исходника

```
~ Begin IViewportClickDragBehaviorTarget
```

<a id="sym-1034729"></a>

## UBoxSelectInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/BoxSelectInteraction.h, строка 23 · prototype

```
void UBoxSelectInteraction::OnDragStart(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032533)

<a id="sym-1034730"></a>

## UBoxSelectInteraction::OnDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/BoxSelectInteraction.h, строка 24 · prototype

```
void UBoxSelectInteraction::OnDrag(const FDragArgs & InDrag)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032534)

<a id="sym-1034731"></a>

## UBoxSelectInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/BoxSelectInteraction.h, строка 25 · prototype

```
void UBoxSelectInteraction::OnDragEnd(const FInputDeviceRay & InReleasePos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032535)

<a id="sym-1034732"></a>

## UBoxSelectInteraction::GetUnsupportedModes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/BoxSelectInteraction.h, строка 29 · prototype

```
TArray<FEditorModeID> UBoxSelectInteraction::GetUnsupportedModes() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032536)

<a id="sym-1034733"></a>

## UBoxSelectInteraction::IntersectsBox

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/BoxSelectInteraction.h, строка 40 · prototype

```
bool UBoxSelectInteraction::IntersectsBox(const UModel & InModel,int32 InNodeIndex,const FBox & InBox,bool bInUseStrictSelection)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032538)

Комментарий исходника

```
Returns true if the provided BSP node intersects with the provided frustum

@param InModel				The model containing BSP nodes to check
@param InNodeIndex				The index to a BSP node in the model.  This node is used for the bounds check.
@param InBox			The frustum to check against.
@param bInUseStrictSelection	true if the node must be entirely within the frustum
```

<a id="sym-1034734"></a>

## UBoxSelectInteraction::AddHoverEffect

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/BoxSelectInteraction.h, строка 43 · prototype

```
void UBoxSelectInteraction::AddHoverEffect(AActor & InActor)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032539)

Комментарий исходника

```
Adds a hover effect to the passed in actor
```

<a id="sym-1034735"></a>

## UBoxSelectInteraction::AddHoverEffect

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/BoxSelectInteraction.h, строка 46 · prototype

```
void UBoxSelectInteraction::AddHoverEffect(UModel & InModel,int32 InSurfIndex)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032540)

Комментарий исходника

```
Adds a hover effect to the passed in bsp surface
```

<a id="sym-1034736"></a>

## UBoxSelectInteraction::RemoveHoverEffect

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/BoxSelectInteraction.h, строка 49 · prototype

```
void UBoxSelectInteraction::RemoveHoverEffect(AActor & InActor)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032541)

Комментарий исходника

```
Removes a hover effect from the passed in actor
```

<a id="sym-1034737"></a>

## UBoxSelectInteraction::RemoveHoverEffect

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/BoxSelectInteraction.h, строка 52 · prototype

```
void UBoxSelectInteraction::RemoveHoverEffect(UModel & InModel,int32 InSurfIndex)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032542)

Комментарий исходника

```
Removes a hover effect from the passed in bsp surface
```

<a id="sym-1034738"></a>

## UBoxSelectInteraction::CalculateBox

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/BoxSelectInteraction.h, строка 59 · prototype

```
void UBoxSelectInteraction::CalculateBox(FBox & OutBox) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032537)

Комментарий исходника

```
Calculates a box to check actors against

@param OutBox	The created box.
```

<a id="sym-1034739"></a>

## UE::Editor::DragTools::DECLARE_MULTICAST_DELEGATE

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/DragToolInteraction.h, строка 29 · prototype

```
FOnEditorDragToolsToggleDelegate UE::Editor::DragTools::DECLARE_MULTICAST_DELEGATE(FOnOnViewportChangeToolToggleDelegate)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOnViewportChangeToolToggleDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1034740"></a>

## UE::Editor::DragTools::IsViewportChangeToolEnabled

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/DragToolInteraction.h, строка 36 · prototype

```
UE_API bool UE::Editor::DragTools::IsViewportChangeToolEnabled()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032548)

<a id="sym-1034741"></a>

## UE::Editor::DragTools::OnEditorDragToolsActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/DragToolInteraction.h, строка 38 · prototype

```
UE_API FOnEditorDragToolsToggleDelegate & UE::Editor::DragTools::OnEditorDragToolsActivated()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032546)

<a id="sym-1034742"></a>

## UE::Editor::DragTools::OnEditorDragToolsDeactivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/DragToolInteraction.h, строка 39 · prototype

```
UE_API FOnEditorDragToolsToggleDelegate & UE::Editor::DragTools::OnEditorDragToolsDeactivated()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032547)

<a id="sym-1034743"></a>

## UE::Editor::DragTools::OnViewportChangeToolActivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/DragToolInteraction.h, строка 41 · prototype

```
UE_API FOnOnViewportChangeToolToggleDelegate & UE::Editor::DragTools::OnViewportChangeToolActivated()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032549)

<a id="sym-1034744"></a>

## UE::Editor::DragTools::OnViewportChangeToolDeactivated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/DragToolInteraction.h, строка 42 · prototype

```
UE_API FOnOnViewportChangeToolToggleDelegate & UE::Editor::DragTools::OnViewportChangeToolDeactivated()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032550)

<a id="sym-1034745"></a>

## UDragToolInteraction::UDragToolInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/DragToolInteraction.h, строка 56 · prototype

```
UE_API UDragToolInteraction::UDragToolInteraction()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032551)

<a id="sym-1034746"></a>

## UDragToolInteraction::Initialize

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/DragToolInteraction.h, строка 58 · prototype

```
UE_API void UDragToolInteraction::Initialize(UViewportInteractionsBehaviorSource * const InViewportInteractionsBehaviorSource)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032552)

<a id="sym-1034747"></a>

## UDragToolInteraction::IsDragging

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/DragToolInteraction.h, строка 61 · function

```
bool UDragToolInteraction::IsDragging() const
```

AST · строки 61–64

```
63 Возвращает bIsDragging
```

<a id="sym-1034748"></a>

## UDragToolInteraction::CanBeginClickDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/DragToolInteraction.h, строка 70 · function

```
FInputRayHit UDragToolInteraction::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

Возвращает результат FInputRayHit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FInputRayHit()
```

<a id="sym-1034749"></a>

## UDragToolInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/DragToolInteraction.h, строка 75 · function

```
void UDragToolInteraction::OnDragStart(const FInputDeviceRay & InDragStartPos)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1034750"></a>

## UDragToolInteraction::OnDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/DragToolInteraction.h, строка 76 · function

```
void UDragToolInteraction::OnDrag(const FDragArgs & InDrag)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1034751"></a>

## UDragToolInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/DragToolInteraction.h, строка 77 · prototype

```
UE_API void UDragToolInteraction::OnDragEnd(const FInputDeviceRay & InDragEndPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032555)

<a id="sym-1034752"></a>

## UDragToolInteraction::OnEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/DragToolInteraction.h, строка 78 · prototype

```
UE_API void UDragToolInteraction::OnEndCapture(EEndCaptureReason InReason)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032556)

<a id="sym-1034753"></a>

## UDragToolInteraction::OnStateUpdated

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/DragToolInteraction.h, строка 79 · prototype

```
UE_API void UDragToolInteraction::OnStateUpdated(const FInputDeviceState & InInputDeviceState)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032553)

<a id="sym-1034754"></a>

## UDragToolInteraction::DECLARE_MULTICAST_DELEGATE

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/DragToolInteraction.h, строка 82 · prototype

```
UDragToolInteraction::DECLARE_MULTICAST_DELEGATE(FOnToolStateChange)
```

Явное объявление · строки 82–82

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnToolStateChange). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1034755"></a>

## UDragToolInteraction::OnActivateTool

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/DragToolInteraction.h, строка 83 · function

```
FOnToolStateChange & UDragToolInteraction::OnActivateTool()
```

Границы Ctags · строки 83–86

```
85 Возвращает OnToolActivatedDelegate
```

<a id="sym-1034756"></a>

## UDragToolInteraction::OnDeactivateTool

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/DragToolInteraction.h, строка 87 · function

```
FOnToolStateChange & UDragToolInteraction::OnDeactivateTool()
```

Границы Ctags · строки 87–90

```
89 Возвращает OnToolDeactivatedDelegate
```

<a id="sym-1034757"></a>

## UDragToolInteraction::ShouldDraw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/DragToolInteraction.h, строка 93 · prototype

```
UE_API bool UDragToolInteraction::ShouldDraw(const EViewInteractionState InInteractionState)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032554)

<a id="sym-1034758"></a>

## IEditorViewportClientProxy::~IEditorViewportClientProxy

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/EditorViewportClientProxy.h, строка 19 · prototype

```
IEditorViewportClientProxy::~IEditorViewportClientProxy()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1034759"></a>

## IEditorViewportClientProxy::CreateViewportClientProxy

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/EditorViewportClientProxy.h, строка 22 · prototype

```
UE_API IEditorViewportClientProxy * IEditorViewportClientProxy::CreateViewportClientProxy(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032557)

<a id="sym-1034760"></a>

## IEditorViewportClientProxy::CreateViewportClientProxy

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/EditorViewportClientProxy.h, строка 23 · prototype

```
UE_API IEditorViewportClientProxy * IEditorViewportClientProxy::CreateViewportClientProxy(UModeManagerInteractiveToolsContext * InInteractiveToolsContext)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032558)

<a id="sym-1034761"></a>

## IEditorViewportClientProxy::IsActorVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/EditorViewportClientProxy.h, строка 25 · prototype

```
bool IEditorViewportClientProxy::IsActorVisible(const AActor * InActor) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1034762"></a>

## IEditorViewportClientProxy::GetHiddenLayers

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/EditorViewportClientProxy.h, строка 27 · prototype

```
const TArray<FName> IEditorViewportClientProxy::GetHiddenLayers() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1034763"></a>

## IEditorViewportClientProxy::GetEditorViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/EditorViewportClientProxy.h, строка 29 · prototype

```
FEditorViewportClient * IEditorViewportClientProxy::GetEditorViewportClient() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1034764"></a>

## FEditorViewportClientProxy::FEditorViewportClientProxy

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/EditorViewportClientProxy.h, строка 35 · prototype

```
FEditorViewportClientProxy::FEditorViewportClientProxy(UModeManagerInteractiveToolsContext * InInteractiveToolsContext)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032559)

<a id="sym-1034765"></a>

## FEditorViewportClientProxy::IsActorVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/EditorViewportClientProxy.h, строка 37 · prototype

```
bool FEditorViewportClientProxy::IsActorVisible(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032560)

<a id="sym-1034766"></a>

## FEditorViewportClientProxy::GetHiddenLayers

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/EditorViewportClientProxy.h, строка 38 · prototype

```
const TArray<FName> FEditorViewportClientProxy::GetHiddenLayers() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032561)

<a id="sym-1034767"></a>

## FEditorViewportClientProxy::GetEditorViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/EditorViewportClientProxy.h, строка 39 · prototype

```
FEditorViewportClient * FEditorViewportClientProxy::GetEditorViewportClient() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032562)

<a id="sym-1034768"></a>

## FLevelEditorViewportClientProxy::FLevelEditorViewportClientProxy

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/EditorViewportClientProxy.h, строка 48 · prototype

```
FLevelEditorViewportClientProxy::FLevelEditorViewportClientProxy(UModeManagerInteractiveToolsContext * InInteractiveToolsContext)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032563)

<a id="sym-1034769"></a>

## FLevelEditorViewportClientProxy::IsActorVisible

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/EditorViewportClientProxy.h, строка 50 · prototype

```
bool FLevelEditorViewportClientProxy::IsActorVisible(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032564)

<a id="sym-1034770"></a>

## FLevelEditorViewportClientProxy::GetHiddenLayers

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/EditorViewportClientProxy.h, строка 51 · prototype

```
const TArray<FName> FLevelEditorViewportClientProxy::GetHiddenLayers() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032565)

<a id="sym-1034771"></a>

## FLevelEditorViewportClientProxy::GetEditorViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/EditorViewportClientProxy.h, строка 52 · prototype

```
FEditorViewportClient * FLevelEditorViewportClientProxy::GetEditorViewportClient() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032566)

<a id="sym-1034772"></a>

## FLevelEditorViewportClientProxy::GetLevelEditorViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/EditorViewportClientProxy.h, строка 53 · prototype

```
FLevelEditorViewportClient * FLevelEditorViewportClientProxy::GetLevelEditorViewportClient() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032567)

<a id="sym-1034773"></a>

## UFrustumSelectInteraction::UFrustumSelectInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/FrustumSelectInteraction.h, строка 29 · prototype

```
UE_API UFrustumSelectInteraction::UFrustumSelectInteraction()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032572)

<a id="sym-1034774"></a>

## UFrustumSelectInteraction::CanBeginClickDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/FrustumSelectInteraction.h, строка 32 · prototype

```
UE_API FInputRayHit UFrustumSelectInteraction::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032573)

Комментарий исходника

```
~ Begin IViewportClickDragBehaviorTarget
```

<a id="sym-1034775"></a>

## UFrustumSelectInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/FrustumSelectInteraction.h, строка 33 · prototype

```
UE_API void UFrustumSelectInteraction::OnDragStart(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032574)

<a id="sym-1034776"></a>

## UFrustumSelectInteraction::OnDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/FrustumSelectInteraction.h, строка 34 · prototype

```
UE_API void UFrustumSelectInteraction::OnDrag(const FDragArgs & InDrag)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032575)

<a id="sym-1034777"></a>

## UFrustumSelectInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/FrustumSelectInteraction.h, строка 35 · prototype

```
UE_API void UFrustumSelectInteraction::OnDragEnd(const FInputDeviceRay & InReleasePos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032576)

<a id="sym-1034778"></a>

## UFrustumSelectInteraction::GetUnsupportedModes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/FrustumSelectInteraction.h, строка 39 · prototype

```
UE_API TArray<FEditorModeID> UFrustumSelectInteraction::GetUnsupportedModes() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032579)

<a id="sym-1034779"></a>

## UFrustumSelectInteraction::IntersectsFrustum

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/FrustumSelectInteraction.h, строка 50 · prototype

```
bool UFrustumSelectInteraction::IntersectsFrustum(const UModel & InModel,int32 NodeIndex,const FConvexVolume & InFrustum,bool bUseStrictSelection)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032580)

Комментарий исходника

```
Returns true if the provided BSP node intersects with the provided frustum

@param InModel				The model containing BSP nodes to check
@param NodeIndex				The index to a BSP node in the model.  This node is used for the bounds check.
@param InFrustum				The frustum to check against.
@param bUseStrictSelection	true if the node must be entirely within the frustum
```

<a id="sym-1034780"></a>

## UFrustumSelectInteraction::CalculateFrustum

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/FrustumSelectInteraction.h, строка 59 · prototype

```
void UFrustumSelectInteraction::CalculateFrustum(const FSceneView * InView,FConvexVolume & OutFrustum,bool bUseBoxFrustum) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032581)

Комментарий исходника

```
Calculates a frustum to check actors against

@param InView			Information about scene projection
@param OutFrustum		The created frustum
@param bUseBoxFrustum	If true a frustum out of the current dragged box will be created.  false will use the view frustum.
```

<a id="sym-1034781"></a>

## UE::EditorDragTools::FViewportFrustum::FViewportFrustum

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/FrustumSelectInteraction.h, строка 79 · prototype

```
UE_API UE::EditorDragTools::FViewportFrustum::FViewportFrustum(const FEditorViewportClient & InViewportClient,const FSceneView & InView,const FVector & InStart,const FVector & InEnd,const bool InUseBoxFrustum)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032569)

Комментарий исходника

```
@param InViewportClient	Information about the viewport client (view location)
@param InView			Information about scene projection
@param InStart			The 2D screen space start position of the dragged box
@param InEnd				The 2D screen space end position of the dragged box
@param InUseBoxFrustum	If true a frustum out of the current dragged box will be created (false will use the view frustum)
```

<a id="sym-1034782"></a>

## UE::EditorDragTools::FViewportFrustum::Calculate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/FrustumSelectInteraction.h, строка 85 · prototype

```
UE_API void UE::EditorDragTools::FViewportFrustum::Calculate(FConvexVolume & OutFrustum) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032570)

Комментарий исходника

```
@param OutFrustum		The created frustum
```

<a id="sym-1034783"></a>

## UMarqueeSelectInteraction::UMarqueeSelectInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/MarqueeSelectInteraction.h, строка 24 · prototype

```
UMarqueeSelectInteraction::UMarqueeSelectInteraction()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032582)

<a id="sym-1034784"></a>

## UMarqueeSelectInteraction::Draw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/MarqueeSelectInteraction.h, строка 26 · prototype

```
UE_API void UMarqueeSelectInteraction::Draw(FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032583)

<a id="sym-1034785"></a>

## UMarqueeSelectInteraction::IsWindowSelection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/MarqueeSelectInteraction.h, строка 33 · prototype

```
bool UMarqueeSelectInteraction::IsWindowSelection() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032584)

Комментарий исходника

```
@return Whether selection should only include items completely contained by the box.
```

<a id="sym-1034786"></a>

## UMeasureToolInteraction::UMeasureToolInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/MeasureToolInteraction.h, строка 17 · prototype

```
UMeasureToolInteraction::UMeasureToolInteraction()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032585)

<a id="sym-1034787"></a>

## UMeasureToolInteraction::Draw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/MeasureToolInteraction.h, строка 19 · prototype

```
void UMeasureToolInteraction::Draw(FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032586)

<a id="sym-1034788"></a>

## UMeasureToolInteraction::CanBeginClickDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/MeasureToolInteraction.h, строка 22 · prototype

```
FInputRayHit UMeasureToolInteraction::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032587)

Комментарий исходника

```
~ Begin IViewportClickDragBehaviorTarget
```

<a id="sym-1034789"></a>

## UMeasureToolInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/MeasureToolInteraction.h, строка 23 · prototype

```
void UMeasureToolInteraction::OnDragStart(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032588)

<a id="sym-1034790"></a>

## UMeasureToolInteraction::OnDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/MeasureToolInteraction.h, строка 24 · prototype

```
void UMeasureToolInteraction::OnDrag(const FDragArgs & InDrag)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032589)

<a id="sym-1034791"></a>

## UMeasureToolInteraction::GetSnappedPixelPos

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/MeasureToolInteraction.h, строка 31 · prototype

```
FVector2D UMeasureToolInteraction::GetSnappedPixelPos(FVector2D InPixelPos) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032590)

Комментарий исходника

```
Gets the world-space snapped position of the specified pixel position
```

<a id="sym-1034792"></a>

## UViewportChangeInteraction::UViewportChangeInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/ViewportChangeInteraction.h, строка 21 · prototype

```
UViewportChangeInteraction::UViewportChangeInteraction()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032591)

<a id="sym-1034793"></a>

## UViewportChangeInteraction::Draw

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/ViewportChangeInteraction.h, строка 23 · prototype

```
void UViewportChangeInteraction::Draw(FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032592)

<a id="sym-1034794"></a>

## UViewportChangeInteraction::CanBeginClickDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/ViewportChangeInteraction.h, строка 26 · prototype

```
FInputRayHit UViewportChangeInteraction::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032593)

Комментарий исходника

```
~ Begin IViewportClickDragBehaviorTarget
```

<a id="sym-1034795"></a>

## UViewportChangeInteraction::OnBeginCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/ViewportChangeInteraction.h, строка 27 · prototype

```
void UViewportChangeInteraction::OnBeginCapture(const FInputDeviceRay & InClickPressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032594)

<a id="sym-1034796"></a>

## UViewportChangeInteraction::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/ViewportChangeInteraction.h, строка 28 · prototype

```
void UViewportChangeInteraction::OnDragStart(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032595)

<a id="sym-1034797"></a>

## UViewportChangeInteraction::OnDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/ViewportChangeInteraction.h, строка 29 · prototype

```
void UViewportChangeInteraction::OnDrag(const FDragArgs & InDrag)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032596)

<a id="sym-1034798"></a>

## UViewportChangeInteraction::OnDragEnd

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/ViewportChangeInteraction.h, строка 30 · prototype

```
void UViewportChangeInteraction::OnDragEnd(const FInputDeviceRay & InReleasePos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032597)

<a id="sym-1034799"></a>

## UViewportChangeInteraction::GetDesiredViewportType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/ViewportChangeInteraction.h, строка 34 · prototype

```
ELevelViewportType UViewportChangeInteraction::GetDesiredViewportType() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032598)

<a id="sym-1034800"></a>

## UViewportChangeInteraction::GetDesiredViewportTypeText

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorDragTools/ViewportChangeInteraction.h, строка 35 · prototype

```
FText UViewportChangeInteraction::GetDesiredViewportTypeText() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032599)

<a id="sym-1034801"></a>

## UE::Editor::InteractiveToolsFramework::ApplyMaterialsToElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoElementShared.h, строка 21 · prototype

```
UE_API void UE::Editor::InteractiveToolsFramework::ApplyMaterialsToElement(UGizmoElementBase * InElement,const FGizmoPerStateValueMaterialVariant & InMaterials)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032744)

<a id="sym-1034802"></a>

## UE::Editor::InteractiveToolsFramework::ApplyMaterialOverrides

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoElementShared.h, строка 23 · prototype

```
UE_API void UE::Editor::InteractiveToolsFramework::ApplyMaterialOverrides(FGizmoMaterialVariant & InMaterialToOverride,const FGizmoMaterialVariant & InMaterialToOverrideFrom)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032746)

<a id="sym-1034803"></a>

## UE::Editor::InteractiveToolsFramework::ApplyMaterialOverrides

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoElementShared.h, строка 26 · prototype

```
UE_API void UE::Editor::InteractiveToolsFramework::ApplyMaterialOverrides(FGizmoPerStateValueMaterialVariant & InMaterialsToOverride,const FGizmoPerStateValueMaterialVariant & InMaterialsToOverrideFrom)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032747)

Комментарий исходника

```
Overrides materials in MaterialsToOverride with those in MaterialsToOverrideFrom, if set.
```

<a id="sym-1034804"></a>

## UE::Editor::InteractiveToolsFramework::ApplyColorsToElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoElementShared.h, строка 28 · prototype

```
UE_API void UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(UGizmoElementBase * InElement,const FGizmoPerStateValueLinearColor & InColors)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032749)

<a id="sym-1034805"></a>

## UE::Editor::InteractiveToolsFramework::ApplyColorsToElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoElementShared.h, строка 30 · prototype

```
UE_API void UE::Editor::InteractiveToolsFramework::ApplyColorsToElement(UGizmoElementLineBase * InElement,const FGizmoPerStateValueLinearColor & InColors)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032750)

<a id="sym-1034806"></a>

## UE::Editor::InteractiveToolsFramework::ApplyColorOverrides

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoElementShared.h, строка 32 · prototype

```
UE_API void UE::Editor::InteractiveToolsFramework::ApplyColorOverrides(FGizmoPerStateValueLinearColor & InColorsToOverride,const FGizmoPerStateValueLinearColor & InColorsToOverrideFrom)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032751)

<a id="sym-1034807"></a>

## FGizmoMaterialVariant::operator ==

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoElementShared.h, строка 108 · function

```
bool FGizmoMaterialVariant::operator ==(const FGizmoMaterialVariant & InOther) const
```

AST · строки 108–112

```
110 Возвращает Solid == InOther.Solid && Translucent == InOther.Translucent
```

<a id="sym-1034808"></a>

## FGizmoPerStateValueMaterialVariant::GetValueForState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoElementShared.h, строка 150 · prototype

```
UE_API const FGizmoMaterialVariant & FGizmoPerStateValueMaterialVariant::GetValueForState(const EGizmoElementInteractionState InState) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032753)

Комментарий исходника

```
Get the value for the given Interaction State, or Default if not set.
```

<a id="sym-1034809"></a>

## FGizmoPerStateValueMaterialVariant::GetDefaultValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoElementShared.h, строка 153 · prototype

```
UE_API const FGizmoMaterialVariant & FGizmoPerStateValueMaterialVariant::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032754)

Комментарий исходника

```
Get the Default value if set, otherwise FLinearColor::Transparent.
```

<a id="sym-1034810"></a>

## FGizmoPerStateValueMaterialVariant::GetHoverValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoElementShared.h, строка 156 · function

```
const FGizmoMaterialVariant & FGizmoPerStateValueMaterialVariant::GetHoverValue() const
```

Границы Ctags · строки 156–156

```
156 Возвращает Hover.Get(GetDefaultValue())
```

<a id="sym-1034811"></a>

## FGizmoPerStateValueMaterialVariant::GetInteractValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoElementShared.h, строка 159 · function

```
const FGizmoMaterialVariant & FGizmoPerStateValueMaterialVariant::GetInteractValue() const
```

Границы Ctags · строки 159–159

```
159 Возвращает Interact.Get(GetDefaultValue())
```

<a id="sym-1034812"></a>

## FGizmoPerStateValueMaterialVariant::GetSelectValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoElementShared.h, строка 162 · function

```
const FGizmoMaterialVariant & FGizmoPerStateValueMaterialVariant::GetSelectValue() const
```

Границы Ctags · строки 162–162

```
162 Возвращает Select.Get(GetDefaultValue())
```

<a id="sym-1034813"></a>

## FGizmoPerStateValueMaterialVariant::GetSubdueValue

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoElementShared.h, строка 165 · function

```
const FGizmoMaterialVariant & FGizmoPerStateValueMaterialVariant::GetSubdueValue() const
```

Границы Ctags · строки 165–165

```
165 Возвращает Subdue.Get(GetDefaultValue())
```

<a id="sym-1034814"></a>

## operator ==

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoElementShared.h, строка 167 · function

```
bool operator ==(const FGizmoPerStateValueMaterialVariant & InLeft,const FGizmoPerStateValueMaterialVariant & InRight)
```

AST · строки 167–174

```
169 Возвращает InLeft.Default == InRight.Default && InLeft.Hover == InRight.Hover && InLeft.Interact == InRight.Interact && InLeft.Select == InRight.Select && InLeft.Subdue == InRight.Subdue
```

<a id="sym-1034815"></a>

## operator !=

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoElementShared.h, строка 176 · function

```
bool operator !=(const FGizmoPerStateValueMaterialVariant & InLeft,const FGizmoPerStateValueMaterialVariant & InRight)
```

AST · строки 176–179

```
178 Возвращает !(InLeft == InRight)
```

<a id="sym-1034816"></a>

## FGizmoStyleBase::ApplyTo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoElementShared.h, строка 236 · function

```
void FGizmoStyleBase::ApplyTo(const FromType & InFrom,ToType & InTo)
```

AST · строки 236–247

```
238 Записывает в InTo.Materials значение InTo.Materials == InTo.DefaultMaterials ? InFrom.Materials : InTo.Materials
239 Записывает в InTo.Colors значение InTo.Colors == InTo.DefaultColors ? InFrom.Colors : InTo.Colors
240 Записывает в InTo.LineMaterials значение InTo.LineMaterials == InTo.DefaultLineMaterials ? InFrom.LineMaterials : InTo.LineMaterials
241 Записывает в InTo.LineColors значение InTo.LineColors == InTo.DefaultLineColors ? InFrom.LineColors : InTo.LineColors
242 Записывает в InTo.MinLineThickness значение InTo.MinLineThickness == InTo.DefaultMinLineThickness ? InFrom.MinLineThickness : InTo.MinLineThickness
243 Записывает в InTo.LineThicknessMultiplier значение InTo.LineThicknessMultiplier == InTo.DefaultLineThicknessMultiplier ? InFrom.LineThicknessMultiplier : InTo.LineThicknessMultiplier
244 Записывает в InTo.HoverLineThicknessMultiplier значение InTo.HoverLineThicknessMultiplier == InTo.DefaultHoverLineThicknessMultiplier ? InFrom.HoverLineThicknessMultiplier : InTo.HoverLineThicknessMultiplier
245 Записывает в InTo.PixelHitDistanceThreshold значение InTo.PixelHitDistanceThreshold == InTo.DefaultPixelHitDistanceThreshold ? InFrom.PixelHitDistanceThreshold : InTo.PixelHitDistanceThreshold
246 Записывает в InTo.MinimumPixelHitDistanceThreshold значение InTo.MinimumPixelHitDistanceThreshold == InTo.DefaultMinimumPixelHitDistanceThreshold ? InFrom.MinimumPixelHitDistanceThreshold : InTo.MinimumPixelHitDistanceThreshold
```

<a id="sym-1034817"></a>

## operator ==

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoElementShared.h, строка 249 · function

```
bool operator ==(const FGizmoStyleBase & InLeft,const FGizmoStyleBase & InRight)
```

AST · строки 249–260

```
251 Возвращает InLeft.Materials == InRight.Materials && InLeft.Colors == InRight.Colors && InLeft.LineMaterials == InRight.LineMaterials && InLeft.LineColors == InRight.LineColors && InLeft.MinLineThickness == InRight.MinLineThickness && InLeft.LineThicknessMultiplier == InRight.LineThicknessMultiplier && InLeft.HoverLineThicknessMultiplier == InRight.HoverLineThicknessMultiplier && InLeft.PixelHitDistanceThreshold == InRight.PixelHitDistanceThreshold && InLeft.MinimumPixelHitDistanceThreshold == InRight.MinimumPixelHitDistanceThreshold
```

<a id="sym-1034818"></a>

## operator !=

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoElementShared.h, строка 262 · function

```
bool operator !=(const FGizmoStyleBase & InLeft,const FGizmoStyleBase & InRight)
```

AST · строки 262–265

```
264 Возвращает !(InLeft == InRight)
```

<a id="sym-1034819"></a>

## UEditorGizmoStateTarget::BeginUpdate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoStateTarget.h, строка 34 · prototype

```
void UEditorGizmoStateTarget::BeginUpdate()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032781)

Комментарий исходника

```
BeginUpdate is called before the gizmo starts modifying the transform.
```

<a id="sym-1034820"></a>

## UEditorGizmoStateTarget::EndUpdate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoStateTarget.h, строка 39 · prototype

```
void UEditorGizmoStateTarget::EndUpdate()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032782)

Комментарий исходника

```
EndUpdate is called after the gizmo finished modifying the transform.
```

<a id="sym-1034821"></a>

## UEditorGizmoStateTarget::CancelUpdate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoStateTarget.h, строка 44 · prototype

```
void UEditorGizmoStateTarget::CancelUpdate()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032783)

Комментарий исходника

```
CancelUpdate is called if a gizmo cancels a modification.
```

<a id="sym-1034822"></a>

## UEditorGizmoStateTarget::Construct

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoStateTarget.h, строка 68 · prototype

```
UEditorGizmoStateTarget * UEditorGizmoStateTarget::Construct(FEditorModeTools * InModeManager,const FText & InDescription,IToolContextTransactionProvider * TransactionManagerIn,UObject * Outer=(UObject *)GetTransientPackage ())
```

[Разбор связанной реализации](symbols-1033.md#sym-1032784)

Комментарий исходника

```
Create and initialize an standard instance of UGizmoEditorStateTarget
@param InModeManager the context object this StateTarget will retrieve the mode manager from
@param InDescription Localized text description of the transaction (if no Begin/End functions is provided by BeginUpdate)
@param TransactionManagerIn pointer to the object to manage transactions (if no Begin/End functions is provided by BeginUpdate)
```

<a id="sym-1034823"></a>

## UEditorGizmoStateTarget::SetTransformGizmo

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoStateTarget.h, строка 77 · prototype

```
void UEditorGizmoStateTarget::SetTransformGizmo(UTransformGizmo * InGizmo)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032785)

Комментарий исходника

```
Sets the transform gizmo from which we can get data if required.
```

<a id="sym-1034824"></a>

## UEditorGizmoStateTarget::GetTransformMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorGizmoStateTarget.h, строка 81 · prototype

```
EGizmoTransformMode UEditorGizmoStateTarget::GetTransformMode() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032786)

Комментарий исходника

```
Gets the current TransformMode, from the associated TransformGizmo (if available).
```

<a id="sym-1034825"></a>

## UEditorTRSGizmo::Setup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 105 · prototype

```
void UEditorTRSGizmo::Setup()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032847)

Комментарий исходника

```
UInteractiveGizmo overrides
```

<a id="sym-1034826"></a>

## UEditorTRSGizmo::Render

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 106 · prototype

```
UE_API void UEditorTRSGizmo::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032874)

<a id="sym-1034827"></a>

## UEditorTRSGizmo::DrawHUD

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 107 · prototype

```
UE_API void UEditorTRSGizmo::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032875)

<a id="sym-1034828"></a>

## UEditorTRSGizmo::Tick

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 108 · prototype

```
UE_API void UEditorTRSGizmo::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032909)

<a id="sym-1034829"></a>

## UEditorTRSGizmo::BeginHoverSequenceHitTest

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 111 · prototype

```
UE_API FInputRayHit UEditorTRSGizmo::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032888)

Комментарий исходника

```
IHoverBehaviorTarget implementation
```

<a id="sym-1034830"></a>

## UEditorTRSGizmo::OnBeginHover

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 112 · prototype

```
UE_API void UEditorTRSGizmo::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032889)

<a id="sym-1034831"></a>

## UEditorTRSGizmo::OnUpdateHover

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 113 · prototype

```
UE_API bool UEditorTRSGizmo::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032890)

<a id="sym-1034832"></a>

## UEditorTRSGizmo::OnEndHover

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 114 · prototype

```
UE_API void UEditorTRSGizmo::OnEndHover()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032891)

<a id="sym-1034833"></a>

## UEditorTRSGizmo::CanBeginSingleClickAndDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 117 · prototype

```
UE_API FInputRayHit UEditorTRSGizmo::CanBeginSingleClickAndDragSequence(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032998)

Комментарий исходника

```
~ Begin ISingleClickAndDragBehaviorTarget
```

<a id="sym-1034834"></a>

## UEditorTRSGizmo::OnClickPress

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 118 · prototype

```
UE_API void UEditorTRSGizmo::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032995)

<a id="sym-1034835"></a>

## UEditorTRSGizmo::OnDragStart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 119 · prototype

```
UE_API void UEditorTRSGizmo::OnDragStart(const FInputDeviceRay & InDragPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032999)

<a id="sym-1034836"></a>

## UEditorTRSGizmo::OnClickDrag

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 120 · prototype

```
UE_API void UEditorTRSGizmo::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032996)

<a id="sym-1034837"></a>

## UEditorTRSGizmo::OnClickRelease

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 121 · prototype

```
UE_API void UEditorTRSGizmo::OnClickRelease(const FInputDeviceRay & InReleasePos,bool bInIsDragOperation)
```

[Разбор связанной реализации](symbols-1033.md#sym-1033000)

<a id="sym-1034838"></a>

## UEditorTRSGizmo::OnTerminateSingleClickAndDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 122 · prototype

```
UE_API void UEditorTRSGizmo::OnTerminateSingleClickAndDragSequence()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033001)

<a id="sym-1034839"></a>

## UEditorTRSGizmo::OnKeyPressed

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 126 · prototype

```
UE_API void UEditorTRSGizmo::OnKeyPressed(const FKey & KeyID)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033002)

Комментарий исходника

```
~ Begin IKeyInputBehaviorTarget interface
```

<a id="sym-1034840"></a>

## UEditorTRSGizmo::OnKeyReleased

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 127 · prototype

```
UE_API void UEditorTRSGizmo::OnKeyReleased(const FKey & KeyID)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033003)

<a id="sym-1034841"></a>

## UEditorTRSGizmo::OnForceEndCapture

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 128 · prototype

```
UE_API void UEditorTRSGizmo::OnForceEndCapture()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033004)

<a id="sym-1034842"></a>

## UEditorTRSGizmo::OnUpdateModifierState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 132 · prototype

```
void UEditorTRSGizmo::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033005)

Комментарий исходника

```
~ Begin IModifierToggleBehaviorTarget
```

<a id="sym-1034843"></a>

## UEditorTRSGizmo::OnClickRelease

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 137 · prototype

```
void UEditorTRSGizmo::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033006)

Комментарий исходника

```
The IClickDragBehaviorTarget functions are not used
```

<a id="sym-1034844"></a>

## UEditorTRSGizmo::OnTerminateDragSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 138 · prototype

```
void UEditorTRSGizmo::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033007)

<a id="sym-1034845"></a>

## UEditorTRSGizmo::BeginTransformEditSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 142 · prototype

```
void UEditorTRSGizmo::BeginTransformEditSequence()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033008)

<a id="sym-1034846"></a>

## UEditorTRSGizmo::EndTransformEditSequence

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 143 · prototype

```
void UEditorTRSGizmo::EndTransformEditSequence()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033009)

<a id="sym-1034847"></a>

## UEditorTRSGizmo::GetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 145 · prototype

```
const FTransformGizmoStyle & UEditorTRSGizmo::GetStyle() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033010)

<a id="sym-1034848"></a>

## UEditorTRSGizmo::SetStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 148 · prototype

```
void UEditorTRSGizmo::SetStyle(const FTransformGizmoStyle & InStyle)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033011)

Комментарий исходника

```
Sets and applies the given Style.
```

<a id="sym-1034849"></a>

## UEditorTRSGizmo::SetGizmoViewContext

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 151 · prototype

```
UE_API void UEditorTRSGizmo::SetGizmoViewContext(UGizmoViewContext * InGizmoViewContext)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032941)

Комментарий исходника

```
Sets the Gizmo view context, needed for screen space interactions
```

<a id="sym-1034850"></a>

## UEditorTRSGizmo::HandleWidgetModeChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 156 · prototype

```
UE_API void UEditorTRSGizmo::HandleWidgetModeChanged(UE::Widget::EWidgetMode InWidgetMode)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032910)

Комментарий исходника

```
Handle widget mode changed.
```

<a id="sym-1034851"></a>

## UEditorTRSGizmo::OnParametersChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 161 · prototype

```
UE_API void UEditorTRSGizmo::OnParametersChanged(const FGizmosParameters & InParameters)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032913)

Комментарий исходника

```
Handle user parameters changes
```

<a id="sym-1034852"></a>

## UEditorTRSGizmo::GetCursorWidget

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 275 · prototype

```
TSharedPtr<SWidget> UEditorTRSGizmo::GetCursorWidget(const ETransformGizmoPartIdentifier InHitPartId) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032876)

<a id="sym-1034853"></a>

## UEditorTRSGizmo::GetCursorRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 277 · prototype

```
UE_API float UEditorTRSGizmo::GetCursorRotation() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032877)

<a id="sym-1034854"></a>

## UEditorTRSGizmo::UpdateCursorRotation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 279 · prototype

```
UE_API void UEditorTRSGizmo::UpdateCursorRotation(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032878)

<a id="sym-1034855"></a>

## UEditorTRSGizmo::UpdateCursor

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 280 · prototype

```
UE_API void UEditorTRSGizmo::UpdateCursor(const EGizmoElementInteractionState InState,const ETransformGizmoPartIdentifier InHitPartId,const bool bIsExitingState=false)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032881)

<a id="sym-1034856"></a>

## UEditorTRSGizmo::DrawDebug

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 283 · prototype

```
void UEditorTRSGizmo::DrawDebug(FCanvas * InCanvas,IToolsContextRenderAPI * RenderAPI,const double InPixelToWorldScale)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032882)

Комментарий исходника

```
Renders various debug visualizations, if enabled. Canvas is only valid when called from DrawHUD.
```

<a id="sym-1034857"></a>

## UEditorTRSGizmo::SetupBehaviors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 286 · prototype

```
UE_API void UEditorTRSGizmo::SetupBehaviors()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032848)

Комментарий исходника

```
Setup behaviors
```

<a id="sym-1034858"></a>

## UEditorTRSGizmo::SetupIndirectBehaviors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 289 · prototype

```
UE_API void UEditorTRSGizmo::SetupIndirectBehaviors()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032856)

Комментарий исходника

```
Setup indirect behaviors
```

<a id="sym-1034859"></a>

## UEditorTRSGizmo::SetupMaterials

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 292 · prototype

```
UE_API void UEditorTRSGizmo::SetupMaterials()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032873)

Комментарий исходника

```
Setup materials
```

<a id="sym-1034860"></a>

## UEditorTRSGizmo::SetupOnClickFunctions

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 295 · prototype

```
UE_API void UEditorTRSGizmo::SetupOnClickFunctions()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032980)

Комментарий исходника

```
Setup on click functions
```

<a id="sym-1034861"></a>

## UEditorTRSGizmo::UpdateMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 298 · prototype

```
UE_API void UEditorTRSGizmo::UpdateMode()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032893)

Комментарий исходника

```
Update current gizmo mode based on transform source
```

<a id="sym-1034862"></a>

## UEditorTRSGizmo::UpdateRotationMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 301 · prototype

```
UE_API void UEditorTRSGizmo::UpdateRotationMode()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032896)

Комментарий исходника

```
Update current gizmo rotation mode (default or gimbal)
```

<a id="sym-1034863"></a>

## UEditorTRSGizmo::EnableMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 304 · prototype

```
UE_API void UEditorTRSGizmo::EnableMode(EGizmoTransformMode InGizmoMode,EAxisList::Type InAxisListToDraw)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032897)

Комментарий исходника

```
Enable the given mode with the specified axes, EAxisList::Type::None will hide objects associated with mode
```

<a id="sym-1034864"></a>

## UEditorTRSGizmo::EnableTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 307 · prototype

```
UE_API void UEditorTRSGizmo::EnableTranslate(EAxisList::Type InAxisListToDraw)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032898)

Комментарий исходника

```
Enable translate using specified axis list
```

<a id="sym-1034865"></a>

## UEditorTRSGizmo::EnableRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 310 · prototype

```
UE_API void UEditorTRSGizmo::EnableRotate(EAxisList::Type InAxisListToDraw)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032899)

Комментарий исходника

```
Enable rotate using specified axis list
```

<a id="sym-1034866"></a>

## UEditorTRSGizmo::EnableScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 313 · prototype

```
UE_API void UEditorTRSGizmo::EnableScale(EAxisList::Type InAxisListToDraw)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032901)

Комментарий исходника

```
Enable scale using specified axis list
```

<a id="sym-1034867"></a>

## UEditorTRSGizmo::MakeTranslateGroup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 316 · prototype

```
UE_API UGizmoElementTranslateGroup * UEditorTRSGizmo::MakeTranslateGroup(const EAxisList::Type InAxisList)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032914)

Комментарий исходника

```
Construct translate group. AxisList should be XYZ or LUF, not the subset of axis' being currently edited.
```

<a id="sym-1034868"></a>

## UEditorTRSGizmo::UpdateTranslateGroup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 319 · prototype

```
UE_API void UEditorTRSGizmo::UpdateTranslateGroup(UGizmoElementTranslateGroup * InElement)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032916)

Комментарий исходника

```
Updates the given translate group with the current parameters (ie. size coefficient)
```

<a id="sym-1034869"></a>

## UEditorTRSGizmo::MakeScaleGroup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 322 · prototype

```
UE_API UGizmoElementScaleGroup * UEditorTRSGizmo::MakeScaleGroup(const EAxisList::Type InAxisList)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032917)

Комментарий исходника

```
Construct scale group. AxisList should be XYZ or LUF, not the subset of axis' being currently edited.
```

<a id="sym-1034870"></a>

## UEditorTRSGizmo::UpdateScaleGroup

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 325 · prototype

```
UE_API void UEditorTRSGizmo::UpdateScaleGroup(UGizmoElementScaleGroup * InElement)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032919)

Комментарий исходника

```
Updates the given scale group with the current parameters (ie. size coefficient)
```

<a id="sym-1034871"></a>

## UEditorTRSGizmo::MakeRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 328 · prototype

```
UE_API UGizmoElementTorus * UEditorTRSGizmo::MakeRotateAxis(ETransformGizmoPartIdentifier InPartId,const FVector & TorusAxis0,const FVector & TorusAxis1,UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032920)

Комментарий исходника

```
Construct rotate axis handle
```

<a id="sym-1034872"></a>

## UEditorTRSGizmo::UpdateRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 331 · prototype

```
UE_API void UEditorTRSGizmo::UpdateRotateAxis(UGizmoElementTorus * InElement)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032921)

Комментарий исходника

```
Updates the given rotate axis handle with the current parameters (ie. size coefficient)
```

<a id="sym-1034873"></a>

## UEditorTRSGizmo::MakeRotateAxisSet

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 334 · prototype

```
UE_API UGizmoElementRotateAxisSet * UEditorTRSGizmo::MakeRotateAxisSet(const EAxisList::Type InAxisList)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032922)

Комментарий исходника

```
Construct rotate axis set. AxisList should be XYZ or LUF, not the subset of axis' being currently edited.
```

<a id="sym-1034874"></a>

## UEditorTRSGizmo::UpdateRotateAxisSet

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 337 · prototype

```
UE_API void UEditorTRSGizmo::UpdateRotateAxisSet(UGizmoElementRotateAxisSet * InElement)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032923)

Комментарий исходника

```
Updates the given rotate axis set with the current parameters (ie. size coefficient)
```

<a id="sym-1034875"></a>

## UEditorTRSGizmo::MakeRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 340 · prototype

```
UE_API UGizmoElementRotateAxis * UEditorTRSGizmo::MakeRotateAxis(const ETransformGizmoPartIdentifier InPartId,const EAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032924)

Комментарий исходника

```
Construct rotate axis.
```

<a id="sym-1034876"></a>

## UEditorTRSGizmo::MakeRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 343 · prototype

```
UE_API UGizmoElementTorus * UEditorTRSGizmo::MakeRotateAxis(ETransformGizmoPartIdentifier InPartId,const FVector & TorusAxis0,const FVector & TorusAxis1,UMaterialInterface * InMaterial,UMaterialInterface * InCurrentMaterial)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032925)

Комментарий исходника

```
Construct rotate axis.
```

<a id="sym-1034877"></a>

## UEditorTRSGizmo::UpdateRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 347 · prototype

```
UE_API void UEditorTRSGizmo::UpdateRotateAxis(UGizmoElementRotateAxis * InElement,const EAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032926)

Комментарий исходника

```
Updates the given rotate axis with the current parameters (ie. size coefficient).
```

<a id="sym-1034878"></a>

## UEditorTRSGizmo::MakeRotateAxisArc

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 350 · prototype

```
UE_API UGizmoElementArc * UEditorTRSGizmo::MakeRotateAxisArc(ETransformGizmoPartIdentifier InPartId,const FVector & InAxis0,const FVector & InAxis1,UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032927)

Комментарий исходника

```
Construct rotate axis arc handle
```

<a id="sym-1034879"></a>

## UEditorTRSGizmo::UpdateRotateAxisArc

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 353 · prototype

```
UE_API void UEditorTRSGizmo::UpdateRotateAxisArc(UGizmoElementArc * InElement,UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032928)

Комментарий исходника

```
Updates the given rotate axis arc handle with the current parameters (ie. size coefficient)
```

<a id="sym-1034880"></a>

## UEditorTRSGizmo::MakeArcballCircleHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 356 · prototype

```
UE_API UGizmoElementCircle * UEditorTRSGizmo::MakeArcballCircleHandle(ETransformGizmoPartIdentifier InPartId,float InRadius,const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032929)

Комментарий исходника

```
Construct arcball screen space handle
```

<a id="sym-1034881"></a>

## UEditorTRSGizmo::UpdateArcballCircleHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 359 · prototype

```
UE_API void UEditorTRSGizmo::UpdateArcballCircleHandle(UGizmoElementCircle * InElement)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032930)

Комментарий исходника

```
Updates the given arcball handle with the current parameters (ie. size coefficient)
```

<a id="sym-1034882"></a>

## UEditorTRSGizmo::MakeRotateScreenSpaceHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 362 · prototype

```
UE_API UGizmoElementRotateAxis * UEditorTRSGizmo::MakeRotateScreenSpaceHandle()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032931)

Комментарий исходника

```
Construct rotate screen space handle
```

<a id="sym-1034883"></a>

## UEditorTRSGizmo::UpdateRotateScreenSpaceHandle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 365 · prototype

```
UE_API void UEditorTRSGizmo::UpdateRotateScreenSpaceHandle(UGizmoElementRotateAxis * InElement)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032932)

Комментарий исходника

```
Updates the given rotate screen space handle with the current parameters (ie. size coefficient)
```

<a id="sym-1034884"></a>

## UEditorTRSGizmo::UpdateElement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 368 · prototype

```
UE_API void UEditorTRSGizmo::UpdateElement(UGizmoElementBase * InElement,const TOptional<FGizmoStyleBase> & InStyle=TOptional<FGizmoStyleBase> ())
```

[Разбор связанной реализации](symbols-1033.md#sym-1032933)

Комментарий исходника

```
Updates the given element with properties common to all.
```

<a id="sym-1034885"></a>

## UEditorTRSGizmo::UpdateElements

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 371 · prototype

```
UE_API void UEditorTRSGizmo::UpdateElements()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032934)

Комментарий исходника

```
Updates all gizmo elements based on current parameters
```

<a id="sym-1034886"></a>

## UEditorTRSGizmo::GetGizmoTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 374 · prototype

```
UE_API FTransform UEditorTRSGizmo::GetGizmoTransform() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032935)

Комментарий исходника

```
Get gizmo transform based on cached current transform.
```

<a id="sym-1034887"></a>

## UEditorTRSGizmo::UpdateMaterials

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 377 · prototype

```
UE_API void UEditorTRSGizmo::UpdateMaterials()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032936)

Комментарий исходника

```
Updated referenced materials according to current parameters.
```

<a id="sym-1034888"></a>

## UEditorTRSGizmo::UpdateHoveredPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 380 · prototype

```
UE_API FInputRayHit UEditorTRSGizmo::UpdateHoveredPart(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032892)

Комментарий исходника

```
Determine hit part and update hover state based on current input ray
```

<a id="sym-1034889"></a>

## UEditorTRSGizmo::GetRayParamIntersectionWithInteractionPlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 383 · prototype

```
UE_API bool UEditorTRSGizmo::GetRayParamIntersectionWithInteractionPlane(const FInputDeviceRay & InRay,FVector::FReal & OutHitParam)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032981)

Комментарий исходника

```
Return true if input ray intersects current interaction plane and return param along ray in OutHitParam
```

<a id="sym-1034890"></a>

## UEditorTRSGizmo::GetRayParamIntersectionWithPlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 386 · prototype

```
UE_API bool UEditorTRSGizmo::GetRayParamIntersectionWithPlane(const FRay & InRay,const FVector & InPlaneOrigin,const FVector & InPlaneNormal,FVector::FReal & OutHitParam)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032982)

Комментарий исходника

```
Return true if input ray intersects the given plane and return param along ray in OutHitParam
```

<a id="sym-1034891"></a>

## UEditorTRSGizmo::UpdateHoverState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 389 · prototype

```
UE_API void UEditorTRSGizmo::UpdateHoverState(const bool bInHover,const ETransformGizmoPartIdentifier InPartId)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032983)

Комментарий исходника

```
Update hover state for given part id
```

<a id="sym-1034892"></a>

## UEditorTRSGizmo::UpdateInteractingState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 392 · prototype

```
UE_API void UEditorTRSGizmo::UpdateInteractingState(const bool bInInteracting,const ETransformGizmoPartIdentifier InPartId,const bool bIdOnly=false)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032984)

Комментарий исходника

```
Update interacting state for given part id
```

<a id="sym-1034893"></a>

## UEditorTRSGizmo::ResetInteractingStates

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 395 · prototype

```
UE_API void UEditorTRSGizmo::ResetInteractingStates(const EGizmoTransformMode InMode)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032988)

Комментарий исходника

```
Reset all interacting states related to the transform mode to false
```

<a id="sym-1034894"></a>

## UEditorTRSGizmo::UpdateSelectedState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 398 · prototype

```
UE_API void UEditorTRSGizmo::UpdateSelectedState(const bool bInSelected,const ETransformGizmoPartIdentifier InPartId,const bool bIdOnly=false)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032990)

Комментарий исходника

```
Update selected state for given part id
```

<a id="sym-1034895"></a>

## UEditorTRSGizmo::ResetSelectedStates

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 401 · prototype

```
UE_API void UEditorTRSGizmo::ResetSelectedStates(const EGizmoTransformMode InMode)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032991)

Комментарий исходника

```
Reset all selected states related to the transform mode to false
```

<a id="sym-1034896"></a>

## UEditorTRSGizmo::UpdateSubdueState

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 404 · prototype

```
UE_API void UEditorTRSGizmo::UpdateSubdueState(const bool bInSubdued,const ETransformGizmoPartIdentifier InPartId,const bool bIdOnly=false)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032992)

Комментарий исходника

```
Update subdued state for given part id
```

<a id="sym-1034897"></a>

## UEditorTRSGizmo::ResetSubdueStates

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 407 · prototype

```
UE_API void UEditorTRSGizmo::ResetSubdueStates(const EGizmoTransformMode InMode)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032993)

Комментарий исходника

```
Reset all subdued states related to the transform mode to false
```

<a id="sym-1034898"></a>

## UEditorTRSGizmo::EndDeltas

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 410 · prototype

```
UE_API void UEditorTRSGizmo::EndDeltas()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032994)

Комментарий исходника

```
Ends all Delta states/visuals.
```

<a id="sym-1034899"></a>

## UEditorTRSGizmo::OnClickPressAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 417 · prototype

```
UE_API void UEditorTRSGizmo::OnClickPressAxis(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033012)

Комментарий исходника

```
Handle click press for translate axes
```

<a id="sym-1034900"></a>

## UEditorTRSGizmo::OnDragStartTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 420 · prototype

```
UE_API void UEditorTRSGizmo::OnDragStartTranslateAxis(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033013)

Комментарий исходника

```
Handle drag start for translate axes
```

<a id="sym-1034901"></a>

## UEditorTRSGizmo::OnClickDragTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 423 · prototype

```
UE_API void UEditorTRSGizmo::OnClickDragTranslateAxis(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033031)

Комментарий исходника

```
Handle click drag for translate axes
```

<a id="sym-1034902"></a>

## UEditorTRSGizmo::OnClickReleaseTranslateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 426 · prototype

```
UE_API void UEditorTRSGizmo::OnClickReleaseTranslateAxis(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033032)

Комментарий исходника

```
Handle click release for translate axes
```

<a id="sym-1034903"></a>

## UEditorTRSGizmo::OnClickPressTranslatePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 432 · prototype

```
UE_API void UEditorTRSGizmo::OnClickPressTranslatePlanar(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033033)

<a id="sym-1034904"></a>

## UEditorTRSGizmo::OnClickDragTranslatePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 435 · prototype

```
UE_API void UEditorTRSGizmo::OnClickDragTranslatePlanar(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033034)

Комментарий исходника

```
Handle click drag for translate planar
```

<a id="sym-1034905"></a>

## UEditorTRSGizmo::OnClickReleaseTranslatePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 438 · prototype

```
UE_API void UEditorTRSGizmo::OnClickReleaseTranslatePlanar(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033035)

Комментарий исходника

```
Handle click release for translate planar
```

<a id="sym-1034906"></a>

## UEditorTRSGizmo::OnClickPressScreenSpaceTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 445 · prototype

```
UE_API void UEditorTRSGizmo::OnClickPressScreenSpaceTranslate(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033036)

Комментарий исходника

```
Handle click press for screen-space translate
```

<a id="sym-1034907"></a>

## UEditorTRSGizmo::OnClickDragScreenSpaceTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 448 · prototype

```
UE_API void UEditorTRSGizmo::OnClickDragScreenSpaceTranslate(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033037)

Комментарий исходника

```
Handle click drag for screen-space translate
```

<a id="sym-1034908"></a>

## UEditorTRSGizmo::OnClickReleaseScreenSpaceTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 451 · prototype

```
UE_API void UEditorTRSGizmo::OnClickReleaseScreenSpaceTranslate(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033038)

Комментарий исходника

```
Handle click release for screen-space translate
```

<a id="sym-1034909"></a>

## UEditorTRSGizmo::OnClickPressRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 458 · prototype

```
UE_API void UEditorTRSGizmo::OnClickPressRotateAxis(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033039)

Комментарий исходника

```
Handle click press for any rotate axis
```

<a id="sym-1034910"></a>

## UEditorTRSGizmo::OnClickDragRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 461 · prototype

```
UE_API void UEditorTRSGizmo::OnClickDragRotateAxis(const FInputDeviceRay & InDragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033062)

Комментарий исходника

```
Handle click drag for rotate axis
```

<a id="sym-1034911"></a>

## UEditorTRSGizmo::OnClickReleaseRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 464 · prototype

```
UE_API void UEditorTRSGizmo::OnClickReleaseRotateAxis(const FInputDeviceRay & InReleasePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033065)

Комментарий исходника

```
Handle click release for rotate axes
```

<a id="sym-1034912"></a>

## UEditorTRSGizmo::OnClickPressRotateArc

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 467 · prototype

```
UE_API bool UEditorTRSGizmo::OnClickPressRotateArc(const FInputDeviceRay & InPressPos,const FVector & InPlaneNormal,const FVector & InPlaneAxis1,const FVector & InPlaneAxis2,const EAxis::Type InAxis=EAxis::None)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033060)

Комментарий исходника

```
Prepares data for arc rotation. This will return false if this is not possible (the rotate handle is perpendicular to the view)
```

<a id="sym-1034913"></a>

## UEditorTRSGizmo::ComputeAxisRotateDeltaAngle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 471 · prototype

```
UE_API double UEditorTRSGizmo::ComputeAxisRotateDeltaAngle(const FVector2D & InStartPos,const FInputDeviceRay & InDragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033061)

Комментарий исходника

```
Compute angle (degrees) delta based on screen-space start/end positions. Intended to be used in combination with ComputeAxisRotateDelta
```

<a id="sym-1034914"></a>

## UEditorTRSGizmo::ComputeGimbalRotateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 474 · prototype

```
UE_API FQuat UEditorTRSGizmo::ComputeGimbalRotateDelta(const FVector2D & InStartPos,const FVector2D & InEndPos,const double InAngleSign=1.0)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033071)

Комментарий исходника

```
Compute gimbal rotate delta based on screen-space start/end positions
```

<a id="sym-1034915"></a>

## UEditorTRSGizmo::GetGimbalRotationAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 476 · prototype

```
UE_API FVector UEditorTRSGizmo::GetGimbalRotationAxis(const int32 InAxis) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033072)

<a id="sym-1034916"></a>

## UEditorTRSGizmo::GetScreenGimbalRotateAxisDir

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 480 · prototype

```
UE_API FVector2D UEditorTRSGizmo::GetScreenGimbalRotateAxisDir(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033073)

Комментарий исходника

```
Get screen-space axis for gimbal rotation drag
```

<a id="sym-1034917"></a>

## UEditorTRSGizmo::GetScreenRotateAxisDir

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 484 · prototype

```
UE_API FVector2D UEditorTRSGizmo::GetScreenRotateAxisDir(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033074)

Комментарий исходника

```
Get screen-space axis for rotation drag
```

<a id="sym-1034918"></a>

## UEditorTRSGizmo::OnClickPressGimbalRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 492 · prototype

```
UE_API void UEditorTRSGizmo::OnClickPressGimbalRotateAxis(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033067)

Комментарий исходника

```
Handle click press for any gimbal rotate axis
```

<a id="sym-1034919"></a>

## UEditorTRSGizmo::OnClickDragGimbalRotateAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 495 · prototype

```
UE_API void UEditorTRSGizmo::OnClickDragGimbalRotateAxis(const FInputDeviceRay & InDragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033068)

Комментарий исходника

```
Handle click drag for gimbal rotate axis
```

<a id="sym-1034920"></a>

## UEditorTRSGizmo::OnClickPressScreenSpaceRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 502 · prototype

```
UE_API void UEditorTRSGizmo::OnClickPressScreenSpaceRotate(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033075)

Комментарий исходника

```
Handle click press for screen-space rotate
```

<a id="sym-1034921"></a>

## UEditorTRSGizmo::OnClickDragScreenSpaceRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 505 · prototype

```
UE_API void UEditorTRSGizmo::OnClickDragScreenSpaceRotate(const FInputDeviceRay & InDragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033076)

Комментарий исходника

```
Handle click drag for screen-space rotate
```

<a id="sym-1034922"></a>

## UEditorTRSGizmo::OnClickReleaseScreenSpaceRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 508 · prototype

```
UE_API void UEditorTRSGizmo::OnClickReleaseScreenSpaceRotate(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033077)

Комментарий исходника

```
Handle click release for screen-space rotate
```

<a id="sym-1034923"></a>

## UEditorTRSGizmo::OnClickPressArcBallRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 515 · prototype

```
UE_API void UEditorTRSGizmo::OnClickPressArcBallRotate(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033079)

Комментарий исходника

```
Handle click press for arc ball rotate
```

<a id="sym-1034924"></a>

## UEditorTRSGizmo::OnClickDragArcBallRotate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 518 · prototype

```
UE_API void UEditorTRSGizmo::OnClickDragArcBallRotate(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033081)

Комментарий исходника

```
Handle click drag for arc ball rotate
```

<a id="sym-1034925"></a>

## UEditorTRSGizmo::OnClickPressScaleXAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 525 · prototype

```
UE_API void UEditorTRSGizmo::OnClickPressScaleXAxis(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033040)

Комментарий исходника

```
Handle click press for scale X axis
```

<a id="sym-1034926"></a>

## UEditorTRSGizmo::OnClickPressScaleYAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 528 · prototype

```
UE_API void UEditorTRSGizmo::OnClickPressScaleYAxis(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033041)

Комментарий исходника

```
Handle click press for scale Y axis
```

<a id="sym-1034927"></a>

## UEditorTRSGizmo::OnClickPressScaleZAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 531 · prototype

```
UE_API void UEditorTRSGizmo::OnClickPressScaleZAxis(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033042)

Комментарий исходника

```
Handle click press for scale Z axis
```

<a id="sym-1034928"></a>

## UEditorTRSGizmo::OnClickPressScaleXYPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 534 · prototype

```
UE_API void UEditorTRSGizmo::OnClickPressScaleXYPlanar(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033043)

Комментарий исходника

```
Handle click press for scale XY planar
```

<a id="sym-1034929"></a>

## UEditorTRSGizmo::OnClickPressScaleYZPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 537 · prototype

```
UE_API void UEditorTRSGizmo::OnClickPressScaleYZPlanar(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033044)

Комментарий исходника

```
Handle click press for scale YZ planar
```

<a id="sym-1034930"></a>

## UEditorTRSGizmo::OnClickPressScaleXZPlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 540 · prototype

```
UE_API void UEditorTRSGizmo::OnClickPressScaleXZPlanar(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033045)

Комментарий исходника

```
Handle click press for scale XZ planar
```

<a id="sym-1034931"></a>

## UEditorTRSGizmo::OnClickPressScalePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 543 · prototype

```
UE_API void UEditorTRSGizmo::OnClickPressScalePlanar(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033046)

Комментарий исходника

```
Handle click press for scale planar
```

<a id="sym-1034932"></a>

## UEditorTRSGizmo::OnClickPressScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 546 · prototype

```
UE_API void UEditorTRSGizmo::OnClickPressScale(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033047)

Комментарий исходника

```
Handle click press for all scale methods
```

<a id="sym-1034933"></a>

## UEditorTRSGizmo::OnClickDragScale

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 549 · prototype

```
UE_API void UEditorTRSGizmo::OnClickDragScale(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033048)

Комментарий исходника

```
Handle click drag for all scale
```

<a id="sym-1034934"></a>

## UEditorTRSGizmo::OnClickReleaseScaleAxis

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 552 · prototype

```
UE_API void UEditorTRSGizmo::OnClickReleaseScaleAxis(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033049)

Комментарий исходника

```
Handle click release for scale axes
```

<a id="sym-1034935"></a>

## UEditorTRSGizmo::OnClickReleaseScalePlanar

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 555 · prototype

```
UE_API void UEditorTRSGizmo::OnClickReleaseScalePlanar(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033050)

Комментарий исходника

```
Handle click release for scale planar
```

<a id="sym-1034936"></a>

## UEditorTRSGizmo::OnClickReleaseScaleXYZ

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 558 · prototype

```
UE_API void UEditorTRSGizmo::OnClickReleaseScaleXYZ(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033051)

Комментарий исходника

```
Handle click release for uniform scale
```

<a id="sym-1034937"></a>

## UEditorTRSGizmo::ComputeScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 561 · prototype

```
UE_API FVector UEditorTRSGizmo::ComputeScaleDelta(const FVector2D & InStartPos,const FVector2D & InEndPos,FVector2D & OutScreenDelta)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033052)

Комментарий исходника

```
Compute scale delta based on screen space start/end positions
```

<a id="sym-1034938"></a>

## UEditorTRSGizmo::ApplyScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 563 · prototype

```
UE_API void UEditorTRSGizmo::ApplyScaleDelta(const FVector & InScaleDelta)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033059)

<a id="sym-1034939"></a>

## UEditorTRSGizmo::ApplyTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 573 · prototype

```
UE_API void UEditorTRSGizmo::ApplyTranslate(const FVector & InTranslate)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033082)

<a id="sym-1034940"></a>

## UEditorTRSGizmo::SnapTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 579 · prototype

```
UE_API void UEditorTRSGizmo::SnapTranslate(FVector & InOutWorldDelta,const EAxisList::Type InAxisList,const FRay & InRay=FRay ()) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033014)

<a id="sym-1034941"></a>

## UEditorTRSGizmo::SnapRotateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 580 · prototype

```
UE_API void UEditorTRSGizmo::SnapRotateDelta(FQuat & InOutWorldDelta,const EAxisList::Type InAxisList) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033015)

<a id="sym-1034942"></a>

## UEditorTRSGizmo::SnapRotateAngleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 581 · prototype

```
UE_API void UEditorTRSGizmo::SnapRotateAngleDelta(double & InOutAngleDelta,const EAxisList::Type InAxisList) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033016)

<a id="sym-1034943"></a>

## UEditorTRSGizmo::SnapScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 582 · prototype

```
UE_API void UEditorTRSGizmo::SnapScaleDelta(FVector & InOutLocalScaleDelta,const EAxisList::Type InAxisList,const FRay & InRay=FRay ()) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033017)

<a id="sym-1034944"></a>

## UEditorTRSGizmo::OnSelectionChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 584 · prototype

```
UE_API void UEditorTRSGizmo::OnSelectionChanged(const UTypedElementSelectionSet * InElementSelectionSet)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033018)

<a id="sym-1034945"></a>

## UEditorTRSGizmo::GetActiveTransform

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 586 · prototype

```
FTransform UEditorTRSGizmo::GetActiveTransform() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033019)

<a id="sym-1034946"></a>

## UEditorTRSGizmo::CacheCursorPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 588 · prototype

```
void UEditorTRSGizmo::CacheCursorPosition()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033020)

<a id="sym-1034947"></a>

## UEditorTRSGizmo::RestoreCursorPosition

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 589 · prototype

```
void UEditorTRSGizmo::RestoreCursorPosition() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033021)

<a id="sym-1034948"></a>

## UEditorTRSGizmo::ApplySnappingUpdateDeltas

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 592 · prototype

```
void UEditorTRSGizmo::ApplySnappingUpdateDeltas(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033022)

Комментарий исходника

```
Used when TRS Snapping flag has changed, and gizmo needs to adjust accordingly
```

<a id="sym-1034949"></a>

## UEditorTRSGizmo::ApplySurfaceSnappingUpdateDeltas

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 595 · prototype

```
void UEditorTRSGizmo::ApplySurfaceSnappingUpdateDeltas(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033027)

Комментарий исходника

```
Used when Surface Snapping flag has changed, and gizmo needs to adjust accordingly
```

<a id="sym-1034950"></a>

## UEditorTRSGizmo::CacheSnappingStates

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 597 · prototype

```
void UEditorTRSGizmo::CacheSnappingStates()
```

[Разбор связанной реализации](symbols-1034.md#sym-1033023)

<a id="sym-1034951"></a>

## UEditorTRSGizmo::HasCurrentTRSSnappingChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 599 · prototype

```
bool UEditorTRSGizmo::HasCurrentTRSSnappingChanged() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033024)

<a id="sym-1034952"></a>

## UEditorTRSGizmo::HasSurfaceSnappingChanged

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 600 · prototype

```
bool UEditorTRSGizmo::HasSurfaceSnappingChanged() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033025)

<a id="sym-1034953"></a>

## UEditorTRSGizmo::HandleSnappingChanges

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 601 · prototype

```
void UEditorTRSGizmo::HandleSnappingChanges(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1034.md#sym-1033026)

<a id="sym-1034954"></a>

## UEditorTRSGizmo::CanRender

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 604 · prototype

```
UE_API bool UEditorTRSGizmo::CanRender(IToolsContextRenderAPI * InRenderAPI) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033028)

Комментарий исходника

```
Returns true if the gizmo should be rendered.
```

<a id="sym-1034955"></a>

## UEditorTRSGizmo::CanInteract

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 607 · prototype

```
UE_API bool UEditorTRSGizmo::CanInteract(const EViewportContext InViewportContext=EViewportContext::Focused) const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033029)

Комментарий исходника

```
Returns true if the gizmo can be interacted with.
```

<a id="sym-1034956"></a>

## UEditorTRSGizmo::GetCurrentPartCoordinateSystem

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 612 · prototype

```
EToolContextCoordinateSystem UEditorTRSGizmo::GetCurrentPartCoordinateSystem() const
```

[Разбор связанной реализации](symbols-1034.md#sym-1033030)

Комментарий исходника

```
Get's the coordinate system for the current part, in case of override - ie. uniform translate is always in screen-space.
```

<a id="sym-1034957"></a>

## UEditorTRSGizmo::GetCoordinateSystem

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 614 · prototype

```
EToolContextCoordinateSystem UEditorTRSGizmo::GetCoordinateSystem() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032902)

<a id="sym-1034958"></a>

## UEditorTRSGizmo::GetScaleType

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 615 · prototype

```
EGizmoTransformScaleType UEditorTRSGizmo::GetScaleType() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032903)

<a id="sym-1034959"></a>

## UEditorTRSGizmo::GetAxisMaterials

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 617 · prototype

```
FGizmoPerStateValueMaterialVariant UEditorTRSGizmo::GetAxisMaterials(const EAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032904)

<a id="sym-1034960"></a>

## UEditorTRSGizmo::GetAxisColors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 618 · prototype

```
FGizmoPerStateValueLinearColor UEditorTRSGizmo::GetAxisColors(const EAxis::Type InAxis) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032905)

<a id="sym-1034961"></a>

## UEditorTRSGizmo::GetAxisColors

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 619 · prototype

```
FGizmoPerStateValueLinearColor UEditorTRSGizmo::GetAxisColors(const EAxisList::Type InAxis) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032906)

<a id="sym-1034962"></a>

## UEditorTRSGizmo::GetAxisMaterialSolid

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 620 · prototype

```
UMaterialInterface * UEditorTRSGizmo::GetAxisMaterialSolid(const EAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032907)

<a id="sym-1034963"></a>

## UEditorTRSGizmo::GetAxisMaterialTranslucent

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 621 · prototype

```
UMaterialInterface * UEditorTRSGizmo::GetAxisMaterialTranslucent(const EAxis::Type InAxis,const bool bInSubdued=false)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032908)

<a id="sym-1034964"></a>

## UEditorTRSGizmo::SetupOnHoverFunctions

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 624 · prototype

```
void UEditorTRSGizmo::SetupOnHoverFunctions()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032942)

Комментарий исходника

```
Setup on hover functions
```

<a id="sym-1034965"></a>

## UEditorTRSGizmo::GetMaterialPermutation

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 630 · prototype

```
UMaterialInterface * UEditorTRSGizmo::GetMaterialPermutation(const bool bInUseShading,const bool bInTranslucent,const bool bInVertexColored) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032943)

Комментарий исходника

```
Get a material for the given static parameters (that require a separate material, not just different material parameters).
Note that you should create an MID from this, rather than use it directly.
```

<a id="sym-1034966"></a>

## UEditorTRSGizmo::CanInteractWithPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 633 · prototype

```
UE_API bool UEditorTRSGizmo::CanInteractWithPart(const ETransformGizmoPartIdentifier InPartId) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032945)

Комментарий исходника

```
Returns whether the given part can interact, which can differ depending on the context (ie. arcball rotation is not interactable in gimbal rotation mode).
```

<a id="sym-1034967"></a>

## UEditorTRSGizmo::GetHitPartInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 635 · prototype

```
ETransformGizmoPartIdentifier UEditorTRSGizmo::GetHitPartInternal(const FInputDeviceRay & InDeviceRay,FInputRayHit & OutRayHit) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032946)

<a id="sym-1034968"></a>

## UEditorTRSGizmo::InitializeInteractionPlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 638 · prototype

```
void UEditorTRSGizmo::InitializeInteractionPlane(const EAxisList::Type InAxisList)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032947)

Комментарий исходника

```
Initializes the interaction plane according to the current state.
```

<a id="sym-1034969"></a>

## UEditorTRSGizmo::InitializeInteractionPlane

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 641 · prototype

```
void UEditorTRSGizmo::InitializeInteractionPlane(const UE::Geometry::FFrame3d & InFrame)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032948)

Комментарий исходника

```
Initializes the interaction plane according to the current state.
```

<a id="sym-1034970"></a>

## UEditorTRSGizmo::InitializeInteractionPlanes

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 644 · prototype

```
void UEditorTRSGizmo::InitializeInteractionPlanes(const UE::Geometry::FFrame3d & InFrame)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032949)

Комментарий исходника

```
Initializes both the interaction and aligned planes to the input value.
```

<a id="sym-1034971"></a>

## UEditorTRSGizmo::InitializeScreenInteraction

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 647 · prototype

```
void UEditorTRSGizmo::InitializeScreenInteraction(const FInputDeviceRay & InDeviceRay)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032950)

Комментарий исходника

```
Initializes screen-space interaction according to the input ray and current state.
```

<a id="sym-1034972"></a>

## UEditorTRSGizmo::InitializeInteractionSign

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 650 · prototype

```
void UEditorTRSGizmo::InitializeInteractionSign()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032951)

Комментарий исходника

```
Initializes the interaction sign such that positive movements in the interaction plane appear to be applied in the correct direction on the object.
```

<a id="sym-1034973"></a>

## UEditorTRSGizmo::ApplyStyle

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 652 · prototype

```
void UEditorTRSGizmo::ApplyStyle()
```

[Разбор связанной реализации](symbols-1033.md#sym-1032952)

<a id="sym-1034974"></a>

## UEditorTRSGizmo::GetAxisForIndex

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 656 · prototype

```
EAxis::Type UEditorTRSGizmo::GetAxisForIndex(const int32 InIndex) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032953)

<a id="sym-1034975"></a>

## UEditorTRSGizmo::GetAxisForPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 657 · prototype

```
EAxis::Type UEditorTRSGizmo::GetAxisForPart(const ETransformGizmoPartIdentifier InPartId) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032954)

<a id="sym-1034976"></a>

## UEditorTRSGizmo::GetAxisListForPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 658 · prototype

```
EAxisList::Type UEditorTRSGizmo::GetAxisListForPart(const ETransformGizmoPartIdentifier InPartId) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032955)

<a id="sym-1034977"></a>

## UEditorTRSGizmo::GetPartForAxisList

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 660 · prototype

```
ETransformGizmoPartIdentifier UEditorTRSGizmo::GetPartForAxisList(const EAxisList::Type InAxisList) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032956)

<a id="sym-1034978"></a>

## UEditorTRSGizmo::InitializeScreenSpaceTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 662 · prototype

```
void UEditorTRSGizmo::InitializeScreenSpaceTranslate(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032957)

<a id="sym-1034979"></a>

## UEditorTRSGizmo::ResetDragTranslate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 663 · prototype

```
void UEditorTRSGizmo::ResetDragTranslate(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032958)

<a id="sym-1034980"></a>

## UEditorTRSGizmo::CameraFollowsMovement

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 664 · prototype

```
bool UEditorTRSGizmo::CameraFollowsMovement() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032959)

<a id="sym-1034981"></a>

## UEditorTRSGizmo::DuplicateSelection

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 666 · prototype

```
void UEditorTRSGizmo::DuplicateSelection(bool bDroppingDuplicate=false) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032960)

<a id="sym-1034982"></a>

## UEditorTRSGizmo::AllowsDragDuplicate

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 675 · prototype

```
bool UEditorTRSGizmo::AllowsDragDuplicate(EDragDuplicateContext Context) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032961)

<a id="sym-1034983"></a>

## UEditorTRSGizmo::IsRotationPrecisionMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 677 · prototype

```
bool UEditorTRSGizmo::IsRotationPrecisionMode() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032962)

<a id="sym-1034984"></a>

## UEditorTRSGizmo::GetRotationPrecisionModeMultiplier

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 678 · prototype

```
double UEditorTRSGizmo::GetRotationPrecisionModeMultiplier() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032963)

<a id="sym-1034985"></a>

## UEditorTRSGizmo::GetEditorViewportClient

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 680 · prototype

```
FEditorViewportClient * UEditorTRSGizmo::GetEditorViewportClient() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032964)

<a id="sym-1034986"></a>

## UEditorTRSGizmo::GetTranslateAxisIndexForPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 684 · prototype

```
int32 UEditorTRSGizmo::GetTranslateAxisIndexForPart(const ETransformGizmoPartIdentifier InPartId)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032965)

<a id="sym-1034987"></a>

## UEditorTRSGizmo::BeginTranslateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 686 · prototype

```
void UEditorTRSGizmo::BeginTranslateDelta() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032966)

<a id="sym-1034988"></a>

## UEditorTRSGizmo::UpdateTranslateDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 687 · prototype

```
void UEditorTRSGizmo::UpdateTranslateDelta() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032967)

<a id="sym-1034989"></a>

## UEditorTRSGizmo::SetRotateMode

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 694 · prototype

```
void UEditorTRSGizmo::SetRotateMode(const TEnumAsByte<EAxisRotateMode::Type> InRotateMode)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032968)

Комментарий исходника

```
Allows interception for debugging purposes, etc.
```

<a id="sym-1034990"></a>

## UEditorTRSGizmo::OnClickDragRotateAxisInternal

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 697 · prototype

```
void UEditorTRSGizmo::OnClickDragRotateAxisInternal(const FInputDeviceRay & InDragPos,UGizmoElementRotateAxis * InElement,MakePullQuatFunc && InMakePullQuat,MakeArcQuatFunc && InMakeArcQuat)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032969)

<a id="sym-1034991"></a>

## UEditorTRSGizmo::GetRotateAxisVectorForPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 704 · prototype

```
bool UEditorTRSGizmo::GetRotateAxisVectorForPart(const ETransformGizmoPartIdentifier InPartId,FVector & OutAxisVector) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032970)

Комментарий исходника

```
Gets a corresponding axis vector in world space for the given PartId.
```

<a id="sym-1034992"></a>

## UEditorTRSGizmo::GetRotateAxisIndexForPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 706 · prototype

```
int32 UEditorTRSGizmo::GetRotateAxisIndexForPart(const ETransformGizmoPartIdentifier InPartId)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032971)

<a id="sym-1034993"></a>

## UEditorTRSGizmo::BeginRotateAxisDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 708 · prototype

```
void UEditorTRSGizmo::BeginRotateAxisDelta(UGizmoElementRotateAxis * InElement) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032972)

<a id="sym-1034994"></a>

## UEditorTRSGizmo::UpdateRotateAxisDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 709 · prototype

```
void UEditorTRSGizmo::UpdateRotateAxisDelta(UGizmoElementRotateAxis * InElement) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032973)

<a id="sym-1034995"></a>

## UEditorTRSGizmo::GetScaleAxisIndexForPart

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 715 · prototype

```
int32 UEditorTRSGizmo::GetScaleAxisIndexForPart(const ETransformGizmoPartIdentifier InPartId)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032974)

<a id="sym-1034996"></a>

## UEditorTRSGizmo::GetScreenSign

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 717 · prototype

```
double UEditorTRSGizmo::GetScreenSign(const FVector2D & InScreenPosition)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032975)

<a id="sym-1034997"></a>

## UEditorTRSGizmo::GetScreenSign

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 718 · prototype

```
double UEditorTRSGizmo::GetScreenSign(const FVector2D & InScreenPosition,const FVector2D & InSignAxisOrigin)
```

[Разбор связанной реализации](symbols-1033.md#sym-1032976)

<a id="sym-1034998"></a>

## UEditorTRSGizmo::BeginScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 720 · prototype

```
void UEditorTRSGizmo::BeginScaleDelta() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032977)

<a id="sym-1034999"></a>

## UEditorTRSGizmo::UpdateScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 721 · prototype

```
void UEditorTRSGizmo::UpdateScaleDelta() const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032978)

<a id="sym-1035000"></a>

## UEditorTRSGizmo::UpdateScaleDelta

Source/Editor/Experimental/EditorInteractiveToolsFramework/Public/EditorGizmos/EditorTRSGizmo.h, строка 724 · prototype

```
void UEditorTRSGizmo::UpdateScaleDelta(const FVector & InDeltaScale) const
```

[Разбор связанной реализации](symbols-1033.md#sym-1032979)

Комментарий исходника

```
Overload with a user-specified delta scale, which can differ to the actual one applied (ie. to match the cursor).
```


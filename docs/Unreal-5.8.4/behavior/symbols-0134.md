# Записи 133001–134000

[По модулям](README.md) · [Предыдущий том](symbols-0133.md) · [Следующий том](symbols-0135.md)

<a id="sym-133001"></a>

## UDataflowEditorSkinWeightsPaintTool::PoseMesh::__anon6fcc01360702

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 404 · function

```
UDataflowEditorSkinWeightsPaintTool::PoseMesh::__anon6fcc01360702(FDynamicMesh3& VisualMesh)
```

Лямбда AST · строки 404–413

```
403 Захват лямбды — [this, &BoneMatrices]
405 Объявляет — auto WriteFunc = [&VisualMesh](SkeletalMeshToolsHelper::FVertInfo VertInfo, const FVector& PosedVertPos) { VisualMesh.SetVertex(VertInfo.VertID, PosedVertPos); };
410 Объявляет — const TMap<FName, float> MorphTargetWeights;
411 Вызывает SkeletalMeshToolsHelper::GetPosedMesh(WriteFunc, EditedMesh, BoneMatrices, NAME_None, MorphTargetWeights)
412 Вызывает UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(VisualMesh)
```

<a id="sym-133002"></a>

## UDataflowEditorSkinWeightsPaintTool::PoseMesh::__anon6fcc01360702::__anon6fcc01360802

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.cpp, строка 406 · function

```
UDataflowEditorSkinWeightsPaintTool::PoseMesh::__anon6fcc01360702::__anon6fcc01360802(SkeletalMeshToolsHelper::FVertInfo VertInfo, const FVector& PosedVertPos)
```

Лямбда AST · строки 406–408

```
405 Захват лямбды — [&VisualMesh]
407 Вызывает VisualMesh.SetVertex(VertInfo.VertID, PosedVertPos)
```

<a id="sym-133003"></a>

## UDataflowEditorSkinWeightsPaintToolBuilder::GetSupportedConstructionViewModes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.h, строка 32 · prototype

```
UE_API void UDataflowEditorSkinWeightsPaintToolBuilder::GetSupportedConstructionViewModes(const UDataflowContextObject & ContextObject,TArray<const UE::Dataflow::IDataflowConstructionViewMode * > & Modes) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132981)

Комментарий исходника

```
~ Begin IDataflowEditorToolBuilder interface
```

<a id="sym-133004"></a>

## UDataflowEditorSkinWeightsPaintToolBuilder::CanSetConstructionViewWireframeActive

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.h, строка 33 · function

```
bool UDataflowEditorSkinWeightsPaintToolBuilder::CanSetConstructionViewWireframeActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-133005"></a>

## UDataflowEditorSkinWeightsPaintToolBuilder::CanBuildTool

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.h, строка 37 · prototype

```
UE_API bool UDataflowEditorSkinWeightsPaintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132982)

Комментарий исходника

```
~ Begin USkinWeightsPaintToolBuilder interface
```

<a id="sym-133006"></a>

## UDataflowEditorSkinWeightsPaintToolBuilder::CreateNewTool

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.h, строка 38 · prototype

```
UE_API UMeshSurfacePointTool * UDataflowEditorSkinWeightsPaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132986)

<a id="sym-133007"></a>

## UDataflowEditorSkinWeightsPaintToolBuilder::GetTargetRequirements

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.h, строка 42 · prototype

```
UE_API const FToolTargetTypeRequirements & UDataflowEditorSkinWeightsPaintToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132985)

<a id="sym-133008"></a>

## UDataflowEditorSkinWeightsPaintTool::SetSkinWeightNode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.h, строка 54 · prototype

```
void UDataflowEditorSkinWeightsPaintTool::SetSkinWeightNode(FDataflowCollectionEditSkinWeightsNode * Node)
```

[Разбор связанной реализации](symbols-0133.md#sym-132987)

<a id="sym-133009"></a>

## UDataflowEditorSkinWeightsPaintTool::SetDataflowEditorContextObject

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.h, строка 57 · prototype

```
void UDataflowEditorSkinWeightsPaintTool::SetDataflowEditorContextObject(TObjectPtr<UDataflowContextObject> InDataflowEditorContextObject)
```

[Разбор связанной реализации](symbols-0133.md#sym-132992)

Комментарий исходника

```
Set the dataflow context object
```

<a id="sym-133010"></a>

## UDataflowEditorSkinWeightsPaintTool::GetViewportClient

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.h, строка 61 · function

```
FEditorViewportClient * UDataflowEditorSkinWeightsPaintTool::GetViewportClient() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 61–61

```
61 Возвращает nullptr
```

<a id="sym-133011"></a>

## UDataflowEditorSkinWeightsPaintTool::Setup

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.h, строка 62 · prototype

```
UE_API void UDataflowEditorSkinWeightsPaintTool::Setup()
```

[Разбор связанной реализации](symbols-0133.md#sym-132995)

<a id="sym-133012"></a>

## UDataflowEditorSkinWeightsPaintTool::OnShutdown

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.h, строка 63 · prototype

```
UE_API void UDataflowEditorSkinWeightsPaintTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0133.md#sym-132998)

<a id="sym-133013"></a>

## UDataflowEditorSkinWeightsPaintTool::CanAccept

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.h, строка 64 · function

```
bool UDataflowEditorSkinWeightsPaintTool::CanAccept() const
```

AST · строки 64–64

```
64 Возвращает bWeightsHaveChanged
```

<a id="sym-133014"></a>

## UDataflowEditorSkinWeightsPaintTool::ToggleBoneManipulation

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.h, строка 65 · prototype

```
UE_API void UDataflowEditorSkinWeightsPaintTool::ToggleBoneManipulation(bool bEnable)
```

[Разбор связанной реализации](symbols-0133.md#sym-132989)

<a id="sym-133015"></a>

## UDataflowEditorSkinWeightsPaintTool::GetComponentSpaceBoneTransforms

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.h, строка 66 · prototype

```
UE_API const TArray<FTransform> & UDataflowEditorSkinWeightsPaintTool::GetComponentSpaceBoneTransforms()
```

[Разбор связанной реализации](symbols-0133.md#sym-132988)

<a id="sym-133016"></a>

## UDataflowEditorSkinWeightsPaintTool::HandleOnBoneSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.h, строка 69 · prototype

```
void UDataflowEditorSkinWeightsPaintTool::HandleOnBoneSelectionChanged(const TArray<FName> & BoneNames)
```

[Разбор связанной реализации](symbols-0133.md#sym-132990)

<a id="sym-133017"></a>

## UDataflowEditorSkinWeightsPaintTool::HandleOnUpdateRefSkeletonToDraw

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.h, строка 70 · prototype

```
void UDataflowEditorSkinWeightsPaintTool::HandleOnUpdateRefSkeletonToDraw(FReferenceSkeleton & InOutRefSkeletonToUpdate)
```

Реализация для этой записи пока не установлена.

<a id="sym-133018"></a>

## UDataflowEditorSkinWeightsPaintTool::ExtractSkinWeights

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.h, строка 73 · prototype

```
bool UDataflowEditorSkinWeightsPaintTool::ExtractSkinWeights(TArray<TArray<int32>> & OutCurrentIndices,TArray<TArray<float>> & OutCurrentWeights,TArray<TArray<int32>> & OutSetupIndices,TArray<TArray<float>> & OutSetupWeights)
```

[Разбор связанной реализации](symbols-0133.md#sym-132994)

Комментарий исходника

```
extract the initial weights and indices values as well as the delta values
```

<a id="sym-133019"></a>

## UDataflowEditorSkinWeightsPaintTool::PoseMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.h, строка 75 · prototype

```
void UDataflowEditorSkinWeightsPaintTool::PoseMesh(URefSkeletonPoser * Poser)
```

[Разбор связанной реализации](symbols-0133.md#sym-133000)

<a id="sym-133020"></a>

## UDataflowEditorSkinWeightsPaintTool::GetVertexOffset

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorSkinWeightsPaintTool.h, строка 78 · prototype

```
int32 UDataflowEditorSkinWeightsPaintTool::GetVertexOffset() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132993)

Комментарий исходника

```
Get the skeletal mesh vertex offset in the node collection
```

<a id="sym-133021"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 52 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDataflowEditorVertexAttributePaintTool,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-133022"></a>

## UE::DataflowEditorVertexAttributePaintTool::Private::HasManagedArrayCollection

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 79 · function

```
bool UE::DataflowEditorVertexAttributePaintTool::Private::HasManagedArrayCollection(const FDataflowNode * InDataflowNode,const TSharedPtr<UE::Dataflow::FEngineContext> Context)
```

AST · строки 79–93

```
81 Объявляет — static const FName CollectionTypeName = "FManagedArrayCollection";
82 Если (InDataflowNode && Context)
84   Перебор — for (const FDataflowOutput* const Output : InDataflowNode->GetOutputs())
86     Если (Output->GetType() == CollectionTypeName)
88       Возвращает true
92 Возвращает false
```

<a id="sym-133023"></a>

## UE::DataflowEditorVertexAttributePaintTool::Private::ShowEditorMessage

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 95 · function

```
void UE::DataflowEditorVertexAttributePaintTool::Private::ShowEditorMessage(ELogVerbosity::Type InMessageType,const FText & InMessage)
```

AST · строки 95–117

```
97 Объявляет — FNotificationInfo Notification(InMessage);
98 Записывает в Notification.bUseSuccessFailIcons значение true
99 Записывает в Notification.ExpireDuration значение 5.0f
101 Объявляет — SNotificationItem::ECompletionState State = SNotificationItem::CS_Success;
103 Выбор ветви — switch (InMessageType)
105   Ветка ELogVerbosity::Warning
106     Вызывает UE_LOGF(LogDataflowEditorVertexAttributePaintTool, Warning, "%ls", *InMessage.ToString())
107     Выходит из ближайшего цикла или switch — break;
108   Ветка ELogVerbosity::Error
109     Записывает в State значение SNotificationItem::CS_Fail
110     Вызывает UE_LOGF(LogDataflowEditorVertexAttributePaintTool, Error, "%ls", *InMessage.ToString())
111     Выходит из ближайшего цикла или switch — break;
112   Ветка default
113     Выходит из ближайшего цикла или switch — break;
116 Вызывает FSlateNotificationManager::Get().AddNotification(Notification)->SetCompletionState(State)
```

<a id="sym-133024"></a>

## UE::DataflowEditorVertexAttributePaintTool::Private::FMeshChange::FMeshChange

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 126 · function

```
UE::DataflowEditorVertexAttributePaintTool::Private::FMeshChange::FMeshChange(UDynamicMeshComponent * DynamicMeshComponentIn,TUniquePtr<UE::Geometry::FDynamicMeshChange> DynamicMeshChangeIn)
```

AST · строки 126–132

```
127 Инициализирует — : DynamicMeshComponent(DynamicMeshComponentIn) , DynamicMeshChange(MoveTemp(DynamicMeshChangeIn))
130 Вызывает ensure(DynamicMeshComponentIn)
131 Вызывает ensure(DynamicMeshChange)
```

<a id="sym-133025"></a>

## UE::DataflowEditorVertexAttributePaintTool::Private::FMeshChange::Apply

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 134 · function

```
void UE::DataflowEditorVertexAttributePaintTool::Private::FMeshChange::Apply(UObject * Object)
```

AST · строки 134–137

```
136 Вызывает DynamicMeshChange->Apply(DynamicMeshComponent->GetMesh(), false)
```

<a id="sym-133026"></a>

## UE::DataflowEditorVertexAttributePaintTool::Private::FMeshChange::Revert

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 139 · function

```
void UE::DataflowEditorVertexAttributePaintTool::Private::FMeshChange::Revert(UObject * Object)
```

AST · строки 139–142

```
141 Вызывает DynamicMeshChange->Apply(DynamicMeshComponent->GetMesh(), true)
```

<a id="sym-133027"></a>

## UE::DataflowEditorVertexAttributePaintTool::Private::FMeshChange::HasExpired

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 144 · function

```
bool UE::DataflowEditorVertexAttributePaintTool::Private::FMeshChange::HasExpired(UObject * Object) const
```

AST · строки 144–147

```
146 Возвращает !(DynamicMeshComponent.IsValid() && DynamicMeshChange)
```

<a id="sym-133028"></a>

## UE::DataflowEditorVertexAttributePaintTool::Private::FMeshChange::ToString

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 149 · function

```
FString UE::DataflowEditorVertexAttributePaintTool::Private::FMeshChange::ToString() const
```

Возвращает результат TEXT с аргументами "DataflowEditorVertexAttributePaintToolMeshChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает TEXT("DataflowEditorVertexAttributePaintToolMeshChange")
```

<a id="sym-133029"></a>

## UDataflowEditorVertexAttributePaintToolBuilder::GetSupportedConstructionViewModes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 166 · function

```
void UDataflowEditorVertexAttributePaintToolBuilder::GetSupportedConstructionViewModes(const UDataflowContextObject & ContextObject,TArray<const UE::Dataflow::IDataflowConstructionViewMode * > & Modes) const
```

AST · строки 166–194

```
168 Если (!UE::DataflowEditorVertexAttributePaintTool::CVars::DataflowEditorUseNewWeightMapTool && FallbackToolBuilder)
170   Если (const IDataflowEditorToolBuilder* FallbackDataflowToolBuilder = Cast<IDataflowEditorToolBuilder>(FallbackToolBuilder))
172     Вызывает FallbackDataflowToolBuilder->GetSupportedConstructionViewModes(ContextObject, Modes)
173     Завершает вызов без значения
177 Если (const FDataflowVertexAttributeEditableNode* SelectedNode = ContextObject.GetSelectedNodeOfType<FDataflowVertexAttributeEditableNode>())
179   Если (const TSharedPtr<UE::Dataflow::FEngineContext>& EvalContext = ContextObject.GetDataflowContext())
181     Объявляет — TArray<FName> ViewModeNames;
182     Вызывает SelectedNode->GetSupportedViewModes(*EvalContext, ViewModeNames)
184     Объявляет — const UE::Dataflow::FRenderingViewModeFactory& Factory = UE::Dataflow::FRenderingViewModeFactory::GetInstance();
185     Перебор — for (FName ViewModeName : ViewModeNames)
187       Если (const UE::Dataflow::IDataflowConstructionViewMode* ViewMode = Factory.GetViewMode(ViewModeName))
189         Вызывает Modes.Add(ViewMode)
```

<a id="sym-133030"></a>

## UDataflowEditorVertexAttributePaintToolBuilder::CanBuildTool

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 196 · function

```
bool UDataflowEditorVertexAttributePaintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 196–226

```
198 Если (!UE::DataflowEditorVertexAttributePaintTool::CVars::DataflowEditorUseNewWeightMapTool && FallbackToolBuilder)
200   Возвращает FallbackToolBuilder->CanBuildTool(SceneState)
203 Если (UMeshSurfacePointMeshEditingToolBuilder::CanBuildTool(SceneState))
205   Если (SceneState.SelectedComponents.Num() == 1)
207     Если (TObjectPtr<UDataflowEditorCollectionComponent> Component = Cast<UDataflowEditorCollectionComponent>(SceneState.SelectedComponents[0]))
209       Если (UDataflowBaseContent* ContextObject = SceneState.ToolManager->GetContextObjectStore()->FindContext<UDataflowBaseContent>())
211         Если (ContextObject->GetSelectedNode() == Component->Node)
213           Если (const TSharedPtr<UE::Dataflow::FEngineContext> EvaluationContext = ContextObject->GetDataflowContext())
215             Если (const FDataflowNode* PrimarySelection = ContextObject->GetSelectedNodeOfType<FDataflowVertexAttributeEditableNode>())
217               Возвращает UE::DataflowEditorVertexAttributePaintTool::Private::HasManagedArrayCollection(PrimarySelection, EvaluationContext)
225 Возвращает false
```

<a id="sym-133031"></a>

## UDataflowEditorVertexAttributePaintToolBuilder::SetEditorMode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 228 · function

```
void UDataflowEditorVertexAttributePaintToolBuilder::SetEditorMode(UDataflowEditorMode * InMode)
```

Передаёт управление UE::Dataflow::RegisterModeForToolManager с аргументами ModeForToolManager, InMode. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает UE::Dataflow::RegisterModeForToolManager(ModeForToolManager, InMode)
```

<a id="sym-133032"></a>

## UDataflowEditorVertexAttributePaintToolBuilder::CreateNewTool

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 233 · function

```
UMeshSurfacePointTool * UDataflowEditorVertexAttributePaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 233–264

```
235 Объявляет — UDataflowContextObject* ContextObject = SceneState.ToolManager->GetContextObjectStore()->FindContext<UDataflowContextObject>();
236 Объявляет — UDataflowEditorMode* OwningMode = UE::Dataflow::FindModeForToolManager(ModeForToolManager, SceneState.ToolManager);
238 Если (UE::DataflowEditorVertexAttributePaintTool::CVars::DataflowEditorUseNewWeightMapTool)
240   Объявляет — UDataflowEditorVertexAttributePaintTool* PaintTool = NewObject<UDataflowEditorVertexAttributePaintTool>(SceneState.ToolManager);
241   Вызывает PaintTool->SetEditorMode(OwningMode)
242   Вызывает PaintTool->SetWorld(SceneState.World)
243   Если (ContextObject)
245     Вызывает PaintTool->SetDataflowEditorContextObject(ContextObject)
247   Возвращает PaintTool
249 Иначе
249   Если (FallbackToolBuilder)
251     Возвращает FallbackToolBuilder->CreateNewTool(SceneState)
256 Объявляет — UDataflowEditorWeightMapPaintTool* PaintTool = NewObject<UDataflowEditorWeightMapPaintTool>(SceneState.ToolManager);
257 Вызывает PaintTool->SetEditorMode(OwningMode)
258 Вызывает PaintTool->SetWorld(SceneState.World)
259 Если (ContextObject)
261   Вызывает PaintTool->SetDataflowEditorContextObject(ContextObject)
263 Возвращает PaintTool
```

<a id="sym-133033"></a>

## FDataflowEditorVertexAttributePaintToolDataAdapter::Setup

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 271 · function

```
void FDataflowEditorVertexAttributePaintToolDataAdapter::Setup(const FDynamicMesh3 & InMesh,UE::Geometry::FDynamicMeshWeightAttribute * InActiveWeightMap,FDataflowVertexAttributeEditableNode * InNodeToUpdate,TObjectPtr<UDataflowContextObject> InDataflowEditorContextObject)
```

AST · строки 271–376

```
278 Записывает в ActiveWeightMap значение InActiveWeightMap
279 Записывает в NodeToUpdate значение InNodeToUpdate
281 Если (InDataflowEditorContextObject)
283   Объявляет — TArray<int32> ExtraMappingToWeight;
284   Объявляет — TArray<TArray<int32>> ExtraMappingFromWeight;
285   Если (NodeToUpdate && InDataflowEditorContextObject)
287     Если (const UE::Dataflow::IDataflowConstructionViewMode* ViewMode = InDataflowEditorContextObject->GetConstructionViewMode())
289       Если (TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = InDataflowEditorContextObject->GetDataflowContext())
291         Вызывает NodeToUpdate->GetExtraVertexMapping(*DataflowContext, ViewMode->GetName(), ExtraMappingToWeight, ExtraMappingFromWeight)
298   Если (const TSharedPtr<const FManagedArrayCollection> Collection = InDataflowEditorContextObject->GetRenderCollection())
300     Объявляет — using namespace UE::Dataflow;
301     Объявляет — const UE::Geometry::FNonManifoldMappingSupport NonManifoldMapping(InMesh);
302     Объявляет — const bool bHasNonManifoldMapping = NonManifoldMapping.IsNonManifoldVertexInSource();
303     Объявляет — const bool bHasExtraMapping = (ExtraMappingToWeight.Num() != 0 && ExtraMappingFromWeight.Num() != 0);
305     Записывает в bHaveDynamicMeshToWeightConversion значение bHasNonManifoldMapping || bHasExtraMapping
307     Если (bHasNonManifoldMapping)
309       Вызывает DynamicMeshToWeight.SetNumUninitialized(InMesh.VertexCount())
310       Вызывает WeightToDynamicMesh.Reset()
311       Вызывает WeightToDynamicMesh.SetNum(Collection->NumElements("Vertices"))
312       Цикл — for (int32 DynamicMeshVert = 0; DynamicMeshVert < InMesh.VertexCount(); ++DynamicMeshVert)
314         Записывает в DynamicMeshToWeight[DynamicMeshVert] значение NonManifoldMapping.GetOriginalNonManifoldVertexID(DynamicMeshVert)
315         Если (bHasExtraMapping)
317           Записывает в DynamicMeshToWeight[DynamicMeshVert] значение ExtraMappingToWeight[DynamicMeshToWeight[DynamicMeshVert]]
319         Если (WeightToDynamicMesh.IsValidIndex(DynamicMeshToWeight[DynamicMeshVert]))
321           Вызывает WeightToDynamicMesh[DynamicMeshToWeight[DynamicMeshVert]].Add(DynamicMeshVert)
323         Иначе
325           Записывает в bHaveDynamicMeshToWeightConversion значение false
326           Вызывает UE_LOGF(LogTemp, Warning, "Weight map misalignment, disabling remapping")
327           Выходит из ближайшего цикла или switch — break;
331     Иначе
331       Если (bHasExtraMapping)
333         Записывает в DynamicMeshToWeight значение ExtraMappingToWeight
334         Записывает в WeightToDynamicMesh значение ExtraMappingFromWeight
338   Если (NodeToUpdate)
341     Объявляет — const int32 NumExpectedWeights = bHaveDynamicMeshToWeightConversion ? WeightToDynamicMesh.Num() : InMesh.MaxVertexID();
343     Объявляет — TArray<float> CurrentWeights;
345     Если (TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = InDataflowEditorContextObject->GetDataflowContext())
347       Вызывает NodeToUpdate->GetVertexAttributeValues(*DataflowContext, CurrentWeights)
349     Вызывает ensure(CurrentWeights.Num() == NumExpectedWeights)
351     Если (bHaveDynamicMeshToWeightConversion)
353       Если (WeightToDynamicMesh.Num() == CurrentWeights.Num())
355         Цикл — for (int32 WeightID = 0; WeightID < CurrentWeights.Num(); ++WeightID)
357           Перебор — for (const int32 VertexID : WeightToDynamicMesh[WeightID])
359             Вызывает ActiveWeightMap->SetValue(VertexID, &CurrentWeights[WeightID])
364     Иначе
366       Если (InMesh.MaxVertexID() == CurrentWeights.Num())
368         Цикл — for (int32 VertexID = 0; VertexID < CurrentWeights.Num(); ++VertexID)
370           Вызывает ActiveWeightMap->SetValue(VertexID, &CurrentWeights[VertexID])
```

<a id="sym-133034"></a>

## FDataflowEditorVertexAttributePaintToolDataAdapter::CommitToNode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 378 · function

```
void FDataflowEditorVertexAttributePaintToolDataAdapter::CommitToNode(TObjectPtr<UDataflowContextObject> InDataflowEditorContextObject,IToolsContextTransactionsAPI * TransactionAPI)
```

AST · строки 378–414

```
380 Если (ActiveWeightMap && NodeToUpdate)
382   Если (const FDynamicMesh3* Mesh = ActiveWeightMap->GetParent())
384     Если (TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = InDataflowEditorContextObject->GetDataflowContext())
387       Если (TObjectPtr<UDataflow> Dataflow = InDataflowEditorContextObject ? InDataflowEditorContextObject->GetDataflowAsset(): nullptr)
389         Если (TransactionAPI)
391           Вызывает TransactionAPI->AppendChange( Dataflow, NodeToUpdate->MakeEditNodeToolChange(), LOCTEXT("DataflowEditorVertexAttributePaintTool_ChangeDescription", "Update Weight Map Node") )
397         Вызывает Dataflow->MarkPackageDirty()
401       Объявляет — TArray<float> WeightsToApply;
402       Объявляет — const int32 NumVertices = Mesh->VertexCount();
403       Вызывает WeightsToApply.SetNumUninitialized(NumVertices)
404       Цикл — for (int32 VertexID = 0; VertexID < NumVertices; ++VertexID)
406         Вызывает ActiveWeightMap->GetValue(VertexID, &WeightsToApply[VertexID])
409       Вызывает NodeToUpdate->SetVertexAttributeValues(*DataflowContext, WeightsToApply, DynamicMeshToWeight)
410       Вызывает NodeToUpdate->Invalidate()
```

<a id="sym-133035"></a>

## UDataflowEditorVertexAttributePaintTool::SetupToolMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 422 · function

```
bool UDataflowEditorVertexAttributePaintTool::SetupToolMesh(FDynamicMesh3 & InOutToolMesh,int32 & OutInitialAttributeIndex)
```

AST · строки 422–440

```
425 Объявляет — const int32 NumAttributeLayers = InOutToolMesh.Attributes()->NumWeightLayers();
427 Вызывает InOutToolMesh.Attributes()->SetNumWeightLayers(NumAttributeLayers + 1)
428 Объявляет — UE::Geometry::FDynamicMeshWeightAttribute* ActiveWeightMap = InOutToolMesh.Attributes()->GetWeightLayer(NumAttributeLayers);
429 Вызывает ActiveWeightMap->SetName(FName("PaintLayer"))
431 Объявляет — FDataflowVertexAttributeEditableNode* NodeToUpdate = DataflowEditorContextObject->GetSelectedNodeOfType<FDataflowVertexAttributeEditableNode>();
432 Вызывает checkf(NodeToUpdate, TEXT("No Node is currently selected, or more than one node is selected"))
435 Вызывает DataAdapter.Setup(InOutToolMesh, ActiveWeightMap, NodeToUpdate, DataflowEditorContextObject)
437 Записывает в OutInitialAttributeIndex значение NumAttributeLayers
439 Возвращает true
```

<a id="sym-133036"></a>

## UDataflowEditorVertexAttributePaintTool::CommitToolMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 442 · function

```
void UDataflowEditorVertexAttributePaintTool::CommitToolMesh(FDynamicMesh3 & InToolMesh)
```

AST · строки 442–452

```
444 Если (UInteractiveToolManager* ToolManager = GetToolManager())
446   Вызывает ToolManager->BeginUndoTransaction(LOCTEXT("DataflowEditorVertexAttributePaintTool_TransactionName", "Paint Weights"))
448   Вызывает DataAdapter.CommitToNode(DataflowEditorContextObject, ToolManager->GetContextTransactionsAPI())
450   Вызывает ToolManager->EndUndoTransaction()
```

<a id="sym-133037"></a>

## UDataflowEditorVertexAttributePaintTool::Setup

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 454 · function

```
void UDataflowEditorVertexAttributePaintTool::Setup()
```

AST · строки 454–483

```
456 Вызывает Super::Setup()
459 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Paint Weight Maps"))
462 Если (ensure(Mode))
464   Если (const TSharedPtr<FDataflowConstructionScene> Scene = Mode->GetDataflowConstructionScene().Pin())
466     Вызывает Scene->SetVisibility(false)
467     Объявляет — TWeakObjectPtr<UDataflowEditorVertexAttributePaintTool> WeakThis = this;
468     Вызывает Scene->OnConstructionSceneUpdated.AddWeakLambda(this, [WeakThis, WeakScene = TWeakPtr<FDataflowConstructionScene>(Scene)]() { if (TStrongObjectPtr<UDataflowEditorVertexAttributePaintTool> This = WeakThis.Pin()) { if (This->PreviewMesh) { if (const TSharedPtr<FDataflowConstructionScene> PinnedScene = WeakScene.Pin()) { PinnedScene->SetVisibility(false); } } } })
```

<a id="sym-133038"></a>

## UDataflowEditorVertexAttributePaintTool::Setup::__anon462f3e780102

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 469 · function

```
UDataflowEditorVertexAttributePaintTool::Setup::__anon462f3e780102()
```

Лямбда AST · строки 469–480

```
468 Захват лямбды — [WeakThis, WeakScene = TWeakPtr<FDataflowConstructionScene>(Scene)]
470 Если (TStrongObjectPtr<UDataflowEditorVertexAttributePaintTool> This = WeakThis.Pin())
472   Если (This->PreviewMesh)
474     Если (const TSharedPtr<FDataflowConstructionScene> PinnedScene = WeakScene.Pin())
476       Вызывает PinnedScene->SetVisibility(false)
```

<a id="sym-133039"></a>

## UDataflowEditorVertexAttributePaintTool::SetFocusInViewport

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 485 · function

```
void UDataflowEditorVertexAttributePaintTool::SetFocusInViewport() const
```

AST · строки 485–496

```
487 Если (ensure(Mode))
489   Вызывает Mode->SetInputFocusOnConstructionViewport()
```

<a id="sym-133040"></a>

## UDataflowEditorVertexAttributePaintTool::SetDataflowEditorContextObject

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 498 · function

```
void UDataflowEditorVertexAttributePaintTool::SetDataflowEditorContextObject(TObjectPtr<UDataflowContextObject> InDataflowEditorContextObject)
```

Выполняет присваивание DataflowEditorContextObject из InDataflowEditorContextObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 498–501

```
500 Записывает в DataflowEditorContextObject значение InDataflowEditorContextObject
```

<a id="sym-133041"></a>

## UDataflowEditorVertexAttributePaintTool::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.cpp, строка 503 · function

```
void UDataflowEditorVertexAttributePaintTool::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 503–508

```
505 Объявляет — UDataflowEditorVertexAttributePaintTool* This = CastChecked<UDataflowEditorVertexAttributePaintTool>(InThis);
506 Вызывает Collector.AddReferencedObject(This->DataflowEditorContextObject)
507 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-133042"></a>

## FDataflowWeightMapPaintBrushOp::ApplyStampByVertices

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.cpp, строка 12 · function

```
void FDataflowWeightMapPaintBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & NewAttributesOut)
```

AST · строки 12–40

```
18 Объявляет — UDataflowWeightMapPaintBrushOpProps* const Props = GetPropertySetAs<UDataflowWeightMapPaintBrushOpProps>();
19 Объявляет — const double TargetValue = (double)Props->GetAttribute();
21 Объявляет — const int32 NumVertices = Vertices.Num();
22 Вызывает ParallelFor(NumVertices, [&](int32 k) { if (bApplyRadiusLimit) { const FVector3d& StampPos = Stamp.LocalFrame.Origin; const int32 VertIdx = Vertices[k]; const FVector3d VertexPos = Mesh->GetVertex(VertIdx); const double DistanceSquared = (VertexPos - StampPos).SquaredLength(); if (DistanceSquared >= Stamp.Radius * Stamp.Radius) { return; } } const double ExistingValue = NewAttributesOut[k]; const double ValueDiff = TargetValue - ExistingValue; NewAttributesOut[k] = FMath::Clamp(ExistingValue + Stamp.Power * ValueDiff, 0.0, 1.0); })
```

<a id="sym-133043"></a>

## FDataflowWeightMapPaintBrushOp::ApplyStampByVertices::__anon4c4e76e40102

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.cpp, строка 23 · function

```
FDataflowWeightMapPaintBrushOp::ApplyStampByVertices::__anon4c4e76e40102(int32 k)
```

Лямбда AST · строки 23–39

```
22 Захват лямбды — [&]
24 Если (bApplyRadiusLimit)
26   Объявляет — const FVector3d& StampPos = Stamp.LocalFrame.Origin;
27   Объявляет — const int32 VertIdx = Vertices[k];
28   Объявляет — const FVector3d VertexPos = Mesh->GetVertex(VertIdx);
29   Объявляет — const double DistanceSquared = (VertexPos - StampPos).SquaredLength();
30   Если (DistanceSquared >= Stamp.Radius * Stamp.Radius)
32     Завершает вызов без значения
36 Объявляет — const double ExistingValue = NewAttributesOut[k];
37 Объявляет — const double ValueDiff = TargetValue - ExistingValue;
38 Записывает в NewAttributesOut[k] значение FMath::Clamp(ExistingValue + Stamp.Power * ValueDiff, 0.0, 1.0)
```

<a id="sym-133044"></a>

## FDataflowWeightMapEraseBrushOp::ApplyStampByVertices

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.cpp, строка 47 · function

```
void FDataflowWeightMapEraseBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & NewAttributesOut)
```

AST · строки 47–76

```
53 Объявляет — UDataflowWeightMapEraseBrushOpProps* Props = GetPropertySetAs<UDataflowWeightMapEraseBrushOpProps>();
54 Объявляет — const double EraseAttribute = (double)Props->GetAttribute();
59 Вызывает check(NewAttributesOut.Num() == Vertices.Num())
61 Цикл — for (int32 k = 0; k < Vertices.Num(); ++k)
63   Если (bApplyRadiusLimit)
65     Объявляет — const FVector3d& StampPos = Stamp.LocalFrame.Origin;
66     Объявляет — const int32 VertIdx = Vertices[k];
67     Объявляет — const FVector3d VertexPos = Mesh->GetVertex(VertIdx);
68     Объявляет — const double DistanceSquared = (VertexPos - StampPos).SquaredLength();
69     Если (DistanceSquared >= Stamp.Radius * Stamp.Radius)
71       Переходит к следующей итерации — continue;
74   Записывает в NewAttributesOut[k] значение EraseAttribute
```

<a id="sym-133045"></a>

## FDataflowWeightMapSmoothBrushOp::ApplyStampByVertices

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.cpp, строка 83 · function

```
void FDataflowWeightMapSmoothBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & VertexWeightValues)
```

Передаёт управление ApplyStampByVerticesStatic с аргументами Mesh, Stamp, Vertices, VertexWeightValues, bApplyRadiusLimit, Falloff. Сам вызов записан как отдельная инструкция.

AST · строки 83–90

```
89 Вызывает ApplyStampByVerticesStatic(Mesh, Stamp, Vertices, VertexWeightValues, bApplyRadiusLimit, Falloff)
```

<a id="sym-133046"></a>

## FDataflowWeightMapSmoothBrushOp::ApplyStampByVerticesStatic

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.cpp, строка 93 · function

```
void FDataflowWeightMapSmoothBrushOp::ApplyStampByVerticesStatic(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & VertexWeightValues,bool bApplyRadiusLimit,TSharedPtr<FMeshSculptFallofFunc> FalloffFunc)
```

AST · строки 93–110

```
101 Объявляет — auto FalloffFunction = [&Stamp, &FalloffFunc](const FVector& Position) { if (FalloffFunc) { return (float)FalloffFunc->Evaluate(Stamp, Position); } return 1.0f; };
109 Вызывает FDataflowWeightMapSmoothBrushOp::ApplyToVerticesStatic(Mesh, Vertices, VertexWeightValues, Stamp.Power, bApplyRadiusLimit, Stamp.LocalFrame.Origin, Stamp.Radius, FalloffFunction)
```

<a id="sym-133047"></a>

## FDataflowWeightMapSmoothBrushOp::ApplyStampByVerticesStatic::__anon4c4e76e40202

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.cpp, строка 102 · function

```
FDataflowWeightMapSmoothBrushOp::ApplyStampByVerticesStatic::__anon4c4e76e40202(const FVector& Position)
```

Лямбда AST · строки 102–108

```
101 Захват лямбды — [&Stamp, &FalloffFunc]
103 Если (FalloffFunc)
105   Возвращает (float)FalloffFunc->Evaluate(Stamp, Position)
107 Возвращает 1.0f
```

<a id="sym-133048"></a>

## FDataflowWeightMapSmoothBrushOp::ApplyToVerticesStatic

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.cpp, строка 112 · function

```
void FDataflowWeightMapSmoothBrushOp::ApplyToVerticesStatic(const FDynamicMesh3 * Mesh,const TArray<int32> & Vertices,TArray<double> & VertexWeightValues,const double SmoothingFactor,bool bApplyRadiusLimit,const FVector Center,const float Radius,FalloffFunction FalloffFunc)
```

AST · строки 112–189

```
124 Объявляет — const int32 NumVertices = Vertices.Num();
126 Объявляет — TMap<int32, int32> VertexToBufferIndexMap;
127 Цикл — for (int32 BufferIndex = 0; BufferIndex < NumVertices; ++BufferIndex)
129   Объявляет — const int32 VertexIndex = Vertices[BufferIndex];
130   Вызывает VertexToBufferIndexMap.Add(VertexIndex, BufferIndex)
134 Объявляет — TArray<double> OneRingAverages;
135 Вызывает OneRingAverages.SetNumUninitialized(NumVertices)
137 Объявляет — const TMap<int32, int32>& VertexToBufferIndexMapConst = VertexToBufferIndexMap;
138 Объявляет — const TArray<double>& VertexWeightValuesConst = VertexWeightValues;
139 Вызывает ParallelFor(NumVertices, [&Vertices, &Mesh, &VertexToBufferIndexMapConst, &VertexWeightValuesConst, &OneRingAverages] (int32 BufferIndex) { const int32 VertexIndex = Vertices[BufferIndex]; // average include the vertex we are processing to avoid loosing information double Accumulator = VertexWeightValuesConst[BufferIndex]; int32 NumNeighbors = 1; for (const int32 NeighborIndex : Mesh->VtxVerticesItr(VertexIndex)) { if (VertexToBufferIndexMapConst.Contains(NeighborIndex)) { const int32 NeighborBufferIndex = VertexToBufferIndexMapConst[NeighborIndex]; Accumulator += VertexWeightValuesConst[NeighborBufferIndex]; ++NumNeighbors; } } OneRingAverages[BufferIndex] = Accumulator / NumNeighbors; }, EParallelForFlags::None )
165 Вызывает ParallelFor(NumVertices, [&OneRingAverages, &VertexWeightValues, bApplyRadiusLimit, &Center, &Radius, &SmoothingFactor, &Vertices, &Mesh, &FalloffFunc](int32 BufferIndex) { float FalloffScalar = 1.0; if (bApplyRadiusLimit) { const FVector3d& StampPos = Center; const int32 VertexIndex = Vertices[BufferIndex]; const FVector3d VertexPos = Mesh->GetVertex(VertexIndex); const double DistanceSquared = (VertexPos - StampPos).SquaredLength(); if (DistanceSquared >= Radius * Radius) { return; } if (FalloffFunc.IsSet()) { FalloffScalar = FalloffFunc(VertexPos); } } const float NewValue = FMath::Lerp(VertexWeightValues[BufferIndex], OneRingAverages[BufferIndex], SmoothingFactor * FalloffScalar); VertexWeightValues[BufferIndex] = FMath::Clamp(NewValue, 0.f, 1.f); }, EParallelForFlags::None )
```

<a id="sym-133049"></a>

## FDataflowWeightMapSmoothBrushOp::ApplyToVerticesStatic::__anon4c4e76e40302

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.cpp, строка 142 · function

```
FDataflowWeightMapSmoothBrushOp::ApplyToVerticesStatic::__anon4c4e76e40302(int32 BufferIndex)
```

Лямбда AST · строки 142–160

```
140 Захват лямбды — [&Vertices, &Mesh, &VertexToBufferIndexMapConst, &VertexWeightValuesConst, &OneRingAverages]
143 Объявляет — const int32 VertexIndex = Vertices[BufferIndex];
146 Объявляет — double Accumulator = VertexWeightValuesConst[BufferIndex];
147 Объявляет — int32 NumNeighbors = 1;
149 Перебор — for (const int32 NeighborIndex : Mesh->VtxVerticesItr(VertexIndex))
151   Если (VertexToBufferIndexMapConst.Contains(NeighborIndex))
153     Объявляет — const int32 NeighborBufferIndex = VertexToBufferIndexMapConst[NeighborIndex];
154     Обновляет Accumulator операцией += с VertexWeightValuesConst[NeighborBufferIndex]
155     Операция — ++NumNeighbors
159 Записывает в OneRingAverages[BufferIndex] значение Accumulator / NumNeighbors
```

<a id="sym-133050"></a>

## FDataflowWeightMapSmoothBrushOp::ApplyToVerticesStatic::__anon4c4e76e40402

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.cpp, строка 167 · function

```
FDataflowWeightMapSmoothBrushOp::ApplyToVerticesStatic::__anon4c4e76e40402(int32 BufferIndex)
```

Лямбда AST · строки 167–186

```
166 Захват лямбды — [&OneRingAverages, &VertexWeightValues, bApplyRadiusLimit, &Center, &Radius, &SmoothingFactor, &Vertices, &Mesh, &FalloffFunc]
168 Объявляет — float FalloffScalar = 1.0;
169 Если (bApplyRadiusLimit)
171   Объявляет — const FVector3d& StampPos = Center;
172   Объявляет — const int32 VertexIndex = Vertices[BufferIndex];
173   Объявляет — const FVector3d VertexPos = Mesh->GetVertex(VertexIndex);
174   Объявляет — const double DistanceSquared = (VertexPos - StampPos).SquaredLength();
175   Если (DistanceSquared >= Radius * Radius)
177     Завершает вызов без значения
179   Если (FalloffFunc.IsSet())
181     Записывает в FalloffScalar значение FalloffFunc(VertexPos)
184 Объявляет — const float NewValue = FMath::Lerp(VertexWeightValues[BufferIndex], OneRingAverages[BufferIndex], SmoothingFactor * FalloffScalar);
185 Записывает в VertexWeightValues[BufferIndex] значение FMath::Clamp(NewValue, 0.f, 1.f)
```

<a id="sym-133051"></a>

## FDataflowVertexAttributePaintBrushOp::ApplyStampByVertices

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.cpp, строка 193 · function

```
void FDataflowVertexAttributePaintBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & OutValues)
```

AST · строки 193–205

```
199 Вызывает check(OutValues.Num() == Vertices.Num())
201 Если (UDataflowVertexAttributePaintBrushOpProps* Props = GetPropertySetAs<UDataflowVertexAttributePaintBrushOpProps>())
203   Вызывает ApplyStampByVerticesStatic(Mesh, Stamp, Vertices, OutValues, Props->EditOperation, Props->GetAttribute(), bApplyRadiusLimit, Falloff)
```

<a id="sym-133052"></a>

## FDataflowVertexAttributePaintBrushOp::ApplyStampByVerticesStatic

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.cpp, строка 207 · function

```
void FDataflowVertexAttributePaintBrushOp::ApplyStampByVerticesStatic(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & OutValues,EDataflowEditorToolEditOperation EditOperation,const double ToolValue,bool bApplyRadiusLimit,TSharedPtr<FMeshSculptFallofFunc> FalloffFunc)
```

AST · строки 207–226

```
217 Объявляет — auto FalloffFunction = [&Stamp, &FalloffFunc](const FVector& Position) { if (FalloffFunc) { return (float)FalloffFunc->Evaluate(Stamp, Position); } return 1.0f; };
225 Вызывает FDataflowVertexAttributePaintBrushOp::ApplyToVerticesStatic(Mesh, Vertices, OutValues, EditOperation, ToolValue, bApplyRadiusLimit, Stamp.LocalFrame.Origin, Stamp.Radius, FalloffFunction)
```

<a id="sym-133053"></a>

## FDataflowVertexAttributePaintBrushOp::ApplyStampByVerticesStatic::__anon4c4e76e40502

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.cpp, строка 218 · function

```
FDataflowVertexAttributePaintBrushOp::ApplyStampByVerticesStatic::__anon4c4e76e40502(const FVector& Position)
```

Лямбда AST · строки 218–224

```
217 Захват лямбды — [&Stamp, &FalloffFunc]
219 Если (FalloffFunc)
221   Возвращает (float)FalloffFunc->Evaluate(Stamp, Position)
223 Возвращает 1.0f
```

<a id="sym-133054"></a>

## FDataflowVertexAttributePaintBrushOp::ApplyToVerticesStatic

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.cpp, строка 228 · function

```
void FDataflowVertexAttributePaintBrushOp::ApplyToVerticesStatic(const FDynamicMesh3 * Mesh,const TArray<int32> & Vertices,TArray<double> & OutValues,EDataflowEditorToolEditOperation EditOperation,const double ToolValue,bool bApplyRadiusLimit,const FVector Center,const float Radius,FalloffFunction FalloffFunc)
```

AST · строки 228–295

```
241 Если (EditOperation == EDataflowEditorToolEditOperation::Relax)
243   Вызывает FDataflowWeightMapSmoothBrushOp::ApplyToVerticesStatic(Mesh, Vertices, OutValues, ToolValue, bApplyRadiusLimit, Center, Radius)
244   Завершает вызов без значения
247 Объявляет — const int32 NumVertices = Vertices.Num();
248 Вызывает ParallelFor(NumVertices, [bApplyRadiusLimit, ToolValue, EditOperation, &Center, &Radius, &Mesh, &Vertices, &OutValues, &FalloffFunc] (int32 BufferIndex) { float FalloffScalar = 1.0; if (bApplyRadiusLimit) { const FVector3d& StampPos = Center; const int32 MeshVertIdx = Vertices[BufferIndex]; const FVector3d VertexPos = Mesh->GetVertex(MeshVertIdx); const double DistanceSquared = (VertexPos - StampPos).SquaredLength(); if (DistanceSquared >= Radius * Radius) { return; } if (FalloffFunc.IsSet()) { FalloffScalar = FalloffFunc(VertexPos); } } const double CurrentValue = OutValues[BufferIndex]; double NewValue = CurrentValue; switch (EditOperation) { case EDataflowEditorToolEditOperation::Add: NewValue = CurrentValue + ToolValue; break; case EDataflowEditorToolEditOperation::Replace: NewValue = ToolValue; break; case EDataflowEditorToolEditOperation::Multiply: NewValue = CurrentValue * ToolValue; break; case EDataflowEditorToolEditOperation::Invert: NewValue = 1.0 - CurrentValue; // no falloff break; case EDataflowEditorToolEditOperation::Relax: ensure(false); // already handled by SmoothBrush.ApplyStampByVertices } NewValue = FMath::Lerp(OutValues[BufferIndex], NewValue, FalloffScalar); OutValues[BufferIndex] = FMath::Clamp(NewValue, 0.0, 1.0); }, EParallelForFlags::None )
```

<a id="sym-133055"></a>

## FDataflowVertexAttributePaintBrushOp::ApplyToVerticesStatic::__anon4c4e76e40602

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.cpp, строка 251 · function

```
FDataflowVertexAttributePaintBrushOp::ApplyToVerticesStatic::__anon4c4e76e40602(int32 BufferIndex)
```

Лямбда AST · строки 251–292

```
249 Захват лямбды — [bApplyRadiusLimit, ToolValue, EditOperation, &Center, &Radius, &Mesh, &Vertices, &OutValues, &FalloffFunc]
252 Объявляет — float FalloffScalar = 1.0;
253 Если (bApplyRadiusLimit)
255   Объявляет — const FVector3d& StampPos = Center;
256   Объявляет — const int32 MeshVertIdx = Vertices[BufferIndex];
257   Объявляет — const FVector3d VertexPos = Mesh->GetVertex(MeshVertIdx);
258   Объявляет — const double DistanceSquared = (VertexPos - StampPos).SquaredLength();
259   Если (DistanceSquared >= Radius * Radius)
261     Завершает вызов без значения
263   Если (FalloffFunc.IsSet())
265     Записывает в FalloffScalar значение FalloffFunc(VertexPos)
269 Объявляет — const double CurrentValue = OutValues[BufferIndex];
270 Объявляет — double NewValue = CurrentValue;
272 Выбор ветви — switch (EditOperation)
274   Ветка EDataflowEditorToolEditOperation::Add
275     Записывает в NewValue значение CurrentValue + ToolValue
276     Выходит из ближайшего цикла или switch — break;
277   Ветка EDataflowEditorToolEditOperation::Replace
278     Записывает в NewValue значение ToolValue
279     Выходит из ближайшего цикла или switch — break;
280   Ветка EDataflowEditorToolEditOperation::Multiply
281     Записывает в NewValue значение CurrentValue * ToolValue
282     Выходит из ближайшего цикла или switch — break;
283   Ветка EDataflowEditorToolEditOperation::Invert
284     Записывает в NewValue значение 1.0 - CurrentValue
285     Выходит из ближайшего цикла или switch — break;
286   Ветка EDataflowEditorToolEditOperation::Relax
287     Вызывает ensure(false)
290 Записывает в NewValue значение FMath::Lerp(OutValues[BufferIndex], NewValue, FalloffScalar)
291 Записывает в OutValues[BufferIndex] значение FMath::Clamp(NewValue, 0.0, 1.0)
```

<a id="sym-133056"></a>

## FDataflowMeshVertexWeightMapEditBrushOp::ApplyStamp

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 20 · function

```
void FDataflowMeshVertexWeightMapEditBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewColorsOut)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 20–27

```
26 Вызывает check(false)
```

<a id="sym-133057"></a>

## FDataflowMeshVertexWeightMapEditBrushOp::ApplyStampByVertices

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 30 · prototype

```
void FDataflowMeshVertexWeightMapEditBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & NewAttributesOut)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-133058"></a>

## UDataflowWeightMapEraseBrushOpProps::GetAttribute

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 57 · function

```
double UDataflowWeightMapEraseBrushOpProps::GetAttribute()
```

AST · строки 57–57

```
57 Возвращает AttributeValue
```

<a id="sym-133059"></a>

## UDataflowWeightMapEraseBrushOpProps::GetFalloff

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 59 · function

```
float UDataflowWeightMapEraseBrushOpProps::GetFalloff()
```

AST · строки 59–59

```
59 Возвращает 0.0f
```

<a id="sym-133060"></a>

## FDataflowWeightMapEraseBrushOp::ApplyStampByVertices

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 68 · prototype

```
void FDataflowWeightMapEraseBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & NewAttributesOut)
```

[Разбор связанной реализации](symbols-0134.md#sym-133044)

<a id="sym-133061"></a>

## UDataflowWeightMapPaintBrushOpProps::GetAttribute

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 99 · function

```
double UDataflowWeightMapPaintBrushOpProps::GetAttribute()
```

AST · строки 99–99

```
99 Возвращает AttributeValue
```

<a id="sym-133062"></a>

## UDataflowWeightMapPaintBrushOpProps::GetStrength

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 101 · function

```
float UDataflowWeightMapPaintBrushOpProps::GetStrength()
```

AST · строки 101–101

```
101 Возвращает Strength
```

<a id="sym-133063"></a>

## UDataflowWeightMapPaintBrushOpProps::SetStrength

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 102 · function

```
void UDataflowWeightMapPaintBrushOpProps::SetStrength(float NewStrength)
```

Выполняет присваивание Strength из NewStrength. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–102

```
102 Записывает в Strength значение NewStrength
```

<a id="sym-133064"></a>

## UDataflowWeightMapPaintBrushOpProps::SetFalloff

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 104 · function

```
void UDataflowWeightMapPaintBrushOpProps::SetFalloff(float NewFalloff)
```

AST · строки 104–104

```
104 Записывает в Falloff значение FMath::Clamp(NewFalloff, 0.f, 1.f)
```

<a id="sym-133065"></a>

## UDataflowWeightMapPaintBrushOpProps::GetFalloff

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 105 · function

```
float UDataflowWeightMapPaintBrushOpProps::GetFalloff()
```

AST · строки 105–105

```
105 Возвращает Falloff
```

<a id="sym-133066"></a>

## FDataflowWeightMapPaintBrushOp::IgnoreZeroMovements

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 113 · function

```
bool FDataflowWeightMapPaintBrushOp::IgnoreZeroMovements() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 113–116

```
115 Возвращает false
```

<a id="sym-133067"></a>

## FDataflowWeightMapPaintBrushOp::ApplyStampByVertices

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 118 · prototype

```
void FDataflowWeightMapPaintBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & NewAttributesOut)
```

[Разбор связанной реализации](symbols-0134.md#sym-133042)

<a id="sym-133068"></a>

## UDataflowWeightMapSmoothBrushOpProps::GetStrength

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 141 · function

```
float UDataflowWeightMapSmoothBrushOpProps::GetStrength()
```

AST · строки 141–141

```
141 Возвращает Strength
```

<a id="sym-133069"></a>

## UDataflowWeightMapSmoothBrushOpProps::SetStrength

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 142 · function

```
void UDataflowWeightMapSmoothBrushOpProps::SetStrength(float NewStrength)
```

Выполняет присваивание Strength из NewStrength. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–142

```
142 Записывает в Strength значение NewStrength
```

<a id="sym-133070"></a>

## UDataflowWeightMapSmoothBrushOpProps::GetFalloff

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 144 · function

```
float UDataflowWeightMapSmoothBrushOpProps::GetFalloff()
```

AST · строки 144–144

```
144 Возвращает 0.0f
```

<a id="sym-133071"></a>

## FDataflowWeightMapSmoothBrushOp::IgnoreZeroMovements

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 152 · function

```
bool FDataflowWeightMapSmoothBrushOp::IgnoreZeroMovements() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 152–155

```
154 Возвращает false
```

<a id="sym-133072"></a>

## FDataflowWeightMapSmoothBrushOp::ApplyStampByVertices

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 157 · prototype

```
void FDataflowWeightMapSmoothBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & NewAttributesOut)
```

[Разбор связанной реализации](symbols-0134.md#sym-133045)

<a id="sym-133073"></a>

## FDataflowWeightMapSmoothBrushOp::ApplyStampByVerticesStatic

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 163 · prototype

```
void FDataflowWeightMapSmoothBrushOp::ApplyStampByVerticesStatic(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & NewAttributesOut,bool bApplyRadiusLimit,TSharedPtr<FMeshSculptFallofFunc> FalloffFunc={})
```

[Разбор связанной реализации](symbols-0134.md#sym-133046)

<a id="sym-133074"></a>

## FDataflowWeightMapSmoothBrushOp::ApplyToVerticesStatic

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 171 · prototype

```
void FDataflowWeightMapSmoothBrushOp::ApplyToVerticesStatic(const FDynamicMesh3 * Mesh,const TArray<int32> & Vertices,TArray<double> & NewAttributesOut,const double SmoothingFactor,bool bApplyRadiusLimit,const FVector Center,const float Radius,FalloffFunction FalloffFunc={})
```

[Разбор связанной реализации](symbols-0134.md#sym-133048)

<a id="sym-133075"></a>

## UDataflowVertexAttributePaintBrushOpProps::GetAttribute

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 201 · function

```
double UDataflowVertexAttributePaintBrushOpProps::GetAttribute()
```

AST · строки 201–201

```
201 Возвращает AttributeValue
```

<a id="sym-133076"></a>

## UDataflowVertexAttributePaintBrushOpProps::GetStrength

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 202 · function

```
float UDataflowVertexAttributePaintBrushOpProps::GetStrength()
```

AST · строки 202–202

```
202 Возвращает Strength
```

<a id="sym-133077"></a>

## UDataflowVertexAttributePaintBrushOpProps::SetStrength

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 203 · function

```
void UDataflowVertexAttributePaintBrushOpProps::SetStrength(float NewStrength)
```

Выполняет присваивание Strength из NewStrength. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–203

```
203 Записывает в Strength значение NewStrength
```

<a id="sym-133078"></a>

## UDataflowVertexAttributePaintBrushOpProps::SetFalloff

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 205 · function

```
void UDataflowVertexAttributePaintBrushOpProps::SetFalloff(float NewFalloff)
```

AST · строки 205–205

```
205 Записывает в Falloff значение FMath::Clamp(NewFalloff, 0.f, 1.f)
```

<a id="sym-133079"></a>

## UDataflowVertexAttributePaintBrushOpProps::GetFalloff

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 206 · function

```
float UDataflowVertexAttributePaintBrushOpProps::GetFalloff()
```

AST · строки 206–206

```
206 Возвращает Falloff
```

<a id="sym-133080"></a>

## FDataflowVertexAttributePaintBrushOp::IgnoreZeroMovements

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 214 · function

```
bool FDataflowVertexAttributePaintBrushOp::IgnoreZeroMovements() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 214–217

```
216 Возвращает false
```

<a id="sym-133081"></a>

## FDataflowVertexAttributePaintBrushOp::ApplyStampByVertices

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 219 · prototype

```
void FDataflowVertexAttributePaintBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & NewAttributesOut)
```

[Разбор связанной реализации](symbols-0134.md#sym-133051)

<a id="sym-133082"></a>

## FDataflowVertexAttributePaintBrushOp::ApplyStampByVerticesStatic

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 225 · prototype

```
void FDataflowVertexAttributePaintBrushOp::ApplyStampByVerticesStatic(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & NewAttributesOut,EDataflowEditorToolEditOperation EditOperation,const double ToolValue,bool bApplyRadiusLimit,TSharedPtr<FMeshSculptFallofFunc> FalloffFunc={})
```

[Разбор связанной реализации](symbols-0134.md#sym-133052)

<a id="sym-133083"></a>

## FDataflowVertexAttributePaintBrushOp::ApplyToVerticesStatic

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintBrushOps.h, строка 235 · prototype

```
void FDataflowVertexAttributePaintBrushOp::ApplyToVerticesStatic(const FDynamicMesh3 * Mesh,const TArray<int32> & Vertices,TArray<double> & NewAttributesOut,EDataflowEditorToolEditOperation EditOperation,const double ToolValue,bool bApplyRadiusLimit,const FVector Center,const float Radius,FalloffFunction FalloffFunc={})
```

[Разбор связанной реализации](symbols-0134.md#sym-133054)

<a id="sym-133084"></a>

## UDataflowEditorWeightMapPaintToolBuilder::GetSupportedConstructionViewModes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 72 · function

```
void UDataflowEditorWeightMapPaintToolBuilder::GetSupportedConstructionViewModes(const UDataflowContextObject & ContextObject,TArray<const UE::Dataflow::IDataflowConstructionViewMode * > & Modes) const
```

AST · строки 72–76

```
73 Пустое тело функции.
```

<a id="sym-133085"></a>

## UDataflowEditorWeightMapPaintToolBuilder::CanBuildTool

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 78 · function

```
bool UDataflowEditorWeightMapPaintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 78–119

```
80 Объявляет — auto HasManagedArrayCollection = [](const FDataflowNode* InDataflowNode, const TSharedPtr<UE::Dataflow::FEngineContext> Context) { if (InDataflowNode && Context) { for (const FDataflowOutput* const Output : InDataflowNode->GetOutputs()) { if (Output->GetType() == FName("FManagedArrayCollection")) { return true; } } } return false; };
96 Если (UMeshSurfacePointMeshEditingToolBuilder::CanBuildTool(SceneState))
98   Если (SceneState.SelectedComponents.Num() == 1)
100     Если (TObjectPtr<UDataflowEditorCollectionComponent> Component = Cast<UDataflowEditorCollectionComponent>(SceneState.SelectedComponents[0]))
102       Если (UDataflowBaseContent* ContextObject = SceneState.ToolManager->GetContextObjectStore()->FindContext<UDataflowBaseContent>())
104         Если (ContextObject->GetSelectedNode() == Component->Node)
106           Если (const TSharedPtr<UE::Dataflow::FEngineContext> EvaluationContext = ContextObject->GetDataflowContext())
108             Если (const FDataflowNode* PrimarySelection = ContextObject->GetSelectedNodeOfType<FDataflowCollectionAddScalarVertexPropertyNode>())
110               Возвращает HasManagedArrayCollection(PrimarySelection, EvaluationContext)
118 Возвращает false
```

<a id="sym-133086"></a>

## UDataflowEditorWeightMapPaintToolBuilder::CanBuildTool::__anone40ff14c0102

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 81 · function

```
UDataflowEditorWeightMapPaintToolBuilder::CanBuildTool::__anone40ff14c0102(const FDataflowNode* InDataflowNode, const TSharedPtr<UE::Dataflow::FEngineContext> Context)
```

Лямбда AST · строки 81–94

```
80 Захват лямбды — []
82 Если (InDataflowNode && Context)
84   Перебор — for (const FDataflowOutput* const Output : InDataflowNode->GetOutputs())
86     Если (Output->GetType() == FName("FManagedArrayCollection"))
88       Возвращает true
93 Возвращает false
```

<a id="sym-133087"></a>

## UDataflowEditorWeightMapPaintToolBuilder::SetEditorMode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 122 · function

```
void UDataflowEditorWeightMapPaintToolBuilder::SetEditorMode(UDataflowEditorMode * InMode)
```

Передаёт управление UE::Dataflow::RegisterModeForToolManager с аргументами ModeForToolManager, InMode. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает UE::Dataflow::RegisterModeForToolManager(ModeForToolManager, InMode)
```

<a id="sym-133088"></a>

## UDataflowEditorWeightMapPaintToolBuilder::CreateNewTool

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 127 · function

```
UMeshSurfacePointTool * UDataflowEditorWeightMapPaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 127–141

```
129 Объявляет — UDataflowEditorWeightMapPaintTool* PaintTool = NewObject<UDataflowEditorWeightMapPaintTool>(SceneState.ToolManager);
131 Объявляет — UDataflowEditorMode* OwningMode = UE::Dataflow::FindModeForToolManager(ModeForToolManager, SceneState.ToolManager);
132 Вызывает PaintTool->SetEditorMode(OwningMode)
133 Вызывает PaintTool->SetWorld(SceneState.World)
135 Если (UDataflowContextObject* ContextObject = SceneState.ToolManager->GetContextObjectStore()->FindContext<UDataflowContextObject>())
137   Вызывает PaintTool->SetDataflowEditorContextObject(ContextObject)
140 Возвращает PaintTool
```

<a id="sym-133089"></a>

## UDataflowEditorMeshWeightMapPaintToolActions::PostAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 147 · function

```
void UDataflowEditorMeshWeightMapPaintToolActions::PostAction(EDataflowEditorWeightMapPaintToolActions Action)
```

AST · строки 147–153

```
149 Если (ParentTool.IsValid())
151   Вызывает ParentTool->RequestAction(Action)
```

<a id="sym-133090"></a>

## UDataflowEditorUpdateWeightMapProperties::PostEditChangeProperty

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 159 · function

```
void UDataflowEditorUpdateWeightMapProperties::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 159–166

```
162 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UDataflowEditorUpdateWeightMapProperties, Name))
```

<a id="sym-133091"></a>

## UDataflowEditorWeightMapPaintTool::SetupBrushEditBehaviorSetup

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 173 · function

```
void UDataflowEditorWeightMapPaintTool::SetupBrushEditBehaviorSetup(ULocalTwoAxisPropertyEditInputBehavior & OutBehavior)
```

AST · строки 173–195

```
176 Вызывает UMeshSculptToolBase::MapHorizontalBrushEditBehaviorToBrushSize(OutBehavior)
179 Записывает в OutBehavior.VerticalProperty.GetValueFunc значение [this]() { return FilterProperties->AttributeValue; }
184 Записывает в OutBehavior.VerticalProperty.SetValueFunc значение [this](float NewValue) { FilterProperties->AttributeValue = FMath::Min(1.0f, FMath::Max(NewValue, 0.f)); #if WITH_EDITOR FPropertyChangedEvent PropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDataflowEditorWeightMapPaintBrushFilterProperties, AttributeValue))); FilterProperties->PostEditChangeProperty(PropertyChangedEvent); #endif }
192 Записывает в OutBehavior.VerticalProperty.Name значение LOCTEXT("AttributeValue", "Attribute Value")
193 Записывает в OutBehavior.VerticalProperty.EditRate значение 0.005f
194 Записывает в OutBehavior.VerticalProperty.bEnabled значение true
```

<a id="sym-133092"></a>

## UDataflowEditorWeightMapPaintTool::SetupBrushEditBehaviorSetup::__anone40ff14c0202

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 180 · function

```
UDataflowEditorWeightMapPaintTool::SetupBrushEditBehaviorSetup::__anone40ff14c0202()
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [this]
181 Возвращает FilterProperties->AttributeValue
```

<a id="sym-133093"></a>

## UDataflowEditorWeightMapPaintTool::SetupBrushEditBehaviorSetup::__anone40ff14c0302

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 185 · function

```
UDataflowEditorWeightMapPaintTool::SetupBrushEditBehaviorSetup::__anone40ff14c0302(float NewValue)
```

Лямбда AST · строки 185–191

```
184 Захват лямбды — [this]
186 Записывает в FilterProperties->AttributeValue значение FMath::Min(1.0f, FMath::Max(NewValue, 0.f))
187 Ветка препроцессора — #if WITH_EDITOR
188   Объявляет — FPropertyChangedEvent PropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDataflowEditorWeightMapPaintBrushFilterProperties, AttributeValue)));
189   Вызывает FilterProperties->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-133094"></a>

## UDataflowEditorWeightMapPaintTool::Setup

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 197 · function

```
void UDataflowEditorWeightMapPaintTool::Setup()
```

AST с фрагментами · строки 197–492

```
199 Вызывает UMeshSculptToolBase::Setup()
202 Записывает в WeightMapNodeToUpdate значение DataflowEditorContextObject->GetSelectedNodeOfType<FDataflowCollectionAddScalarVertexPropertyNode>()
203 Вызывает checkf(WeightMapNodeToUpdate, TEXT("No Weight Map Node is currently selected, or more than one node is selected"))
205 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Paint Weight Maps"))
210 Если (const TSharedPtr<FDataflowConstructionScene> Scene = Mode->GetDataflowConstructionScene().Pin())
212   Вызывает Scene->SetVisibility(false)
213   Вызывает Scene->OnConstructionSceneUpdated.AddWeakLambda(this, [WeakScene = TWeakPtr<FDataflowConstructionScene>(Scene)]() { if (const TSharedPtr<FDataflowConstructionScene> PinnedScene = WeakScene.Pin()) { PinnedScene->SetVisibility(false); } })
223 Объявляет — FActorSpawnParameters SpawnInfo;
224 Записывает в PreviewMeshActor значение TargetWorld->SpawnActor<AInternalToolFrameworkActor>(FVector::ZeroVector, FRotator::ZeroRotator, SpawnInfo)
225 Записывает в DynamicMeshComponent значение NewObject<UDynamicMeshComponent>(PreviewMeshActor)
226 Вызывает InitializeSculptMeshComponent(DynamicMeshComponent, PreviewMeshActor)
229 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
230 Цикл — for (int k = 0; k < MaterialSet.Materials.Num(); ++k)
232   Вызывает DynamicMeshComponent->SetMaterial(k, MaterialSet.Materials[k])
235 Вызывает DynamicMeshComponent->SetInvalidateProxyOnChangeEnabled(false)
236 Записывает в OnDynamicMeshComponentChangedHandle значение DynamicMeshComponent->OnMeshVerticesChanged.AddUObject(this, &UDataflowEditorWeightMapPaintTool::OnDynamicMeshComponentChanged)
238 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
239 Вызывает Mesh->EnableVertexColors(FVector3f::One())
240 Вызывает Mesh->Attributes()->EnablePrimaryColors()
241 Вызывает Mesh->Attributes()->PrimaryColors()->CreatePerVertex(0.f)
242 Объявляет — FAxisAlignedBox3d Bounds = Mesh->GetBounds(true);
244 Объявляет — TFuture<void> PrecomputeFuture = Async(UE::Dataflow::Private::WeightPaintToolAsyncExecTarget, [&]() { PrecomputeFilterData(); });
249 Объявляет — TFuture<void> OctreeFuture = Async(UE::Dataflow::Private::WeightPaintToolAsyncExecTarget, [&]() { // initialize dynamic octree if (Mesh->TriangleCount() > 100000) { Octree.RootDimension = Bounds.MaxDim() / 10.0; Octree.SetMaxTreeDepth(4); } else { Octree.RootDimension = Bounds.MaxDim(); Octree.SetMaxTreeDepth(8); } Octree.Initialize(Mesh); });
266 Объявляет — TUniquePtr<FMeshRenderDecomposition> Decomp = MakeUnique<FMeshRenderDecomposition>();
267 Вызывает FMeshRenderDecomposition::BuildChunkedDecomposition(Mesh, &MaterialSet, *Decomp)
268 Вызывает Decomp->BuildAssociations(Mesh)
269 Вызывает DynamicMeshComponent->SetExternalDecomposition(MoveTemp(Decomp))
272 Вызывает UMeshSculptToolBase::InitializeBrushSizeRange(Bounds)
275 Записывает в PolyLassoMechanic значение NewObject<UPolyLassoMarqueeMechanic>(this)
276 Вызывает PolyLassoMechanic->Setup(this)
277 Вызывает PolyLassoMechanic->SetIsEnabled(false)
278 Записывает в PolyLassoMechanic->SpacingTolerance значение 10.0f
279 Вызывает PolyLassoMechanic->OnDrawPolyLassoFinished.AddUObject(this, &UDataflowEditorWeightMapPaintTool::OnPolyLassoFinished)
283 Записывает в PolygonSelectionMechanic значение NewObject<UPolygonSelectionMechanic>(this)
284 Записывает в PolygonSelectionMechanic->bAddSelectionFilterPropertiesToParentTool значение false
285 Вызывает PolygonSelectionMechanic->Setup(this)
286 Вызывает PolygonSelectionMechanic->SetIsEnabled(false)
287 Вызывает PolygonSelectionMechanic->OnSelectionChanged.AddUObject(this, &UDataflowEditorWeightMapPaintTool::OnSelectionModified)
290 Вызывает PolygonSelectionMechanic->SetShouldRemoveFromSelectionFunc([]() { return false; })
292 Записывает в PolygonSelectionMechanic->Properties->bSelectEdges значение false
293 Записывает в PolygonSelectionMechanic->Properties->bSelectFaces значение false
294 Записывает в PolygonSelectionMechanic->Properties->bSelectVertices значение true
296 Объявляет — constexpr bool bAutoBuild = true;
297 Записывает в GradientSelectionTopology значение MakeUnique<UE::Geometry::FTriangleGroupTopology>(DynamicMeshComponent->GetMesh(), bAutoBuild)
299 Записывает в MeshSpatial значение MakeUnique<UE::Geometry::FDynamicMeshAABBTree3>(DynamicMeshComponent->GetMesh(), bAutoBuild)
300 Вызывает PolygonSelectionMechanic->Initialize(DynamicMeshComponent, GradientSelectionTopology.Get(), [this]() { return MeshSpatial.Get(); })
302 Записывает в UpdateWeightMapProperties значение NewObject<UDataflowEditorUpdateWeightMapProperties>(this)
303 Записывает в UpdateWeightMapProperties->Name значение WeightMapNodeToUpdate->Name
305 Вызывает UpdateWeightMapProperties->WatchProperty(WeightMapNodeToUpdate->Name, [this](const FString& NewName) { UpdateWeightMapProperties->Name = NewName; })
309 Вызывает AddToolPropertySource(UpdateWeightMapProperties)
312 Записывает в FilterProperties значение NewObject<UDataflowEditorWeightMapPaintBrushFilterProperties>(this)
313 Вызывает FilterProperties->WatchProperty(FilterProperties->SubToolType, [this](EDataflowEditorWeightMapPaintInteractionType NewType) { UpdateSubToolType(NewType); })
315 Вызывает FilterProperties->WatchProperty(FilterProperties->BrushSize, [this](float NewSize) { UMeshSculptToolBase::BrushProperties->BrushSize.AdaptiveSize = NewSize; })
317 Записывает в FilterProperties->BrushSize значение UMeshSculptToolBase::BrushProperties->BrushSize.AdaptiveSize
318 Вызывает FilterProperties->RestoreProperties(this)
319 Вызывает AddToolPropertySource(FilterProperties)
321 Вызывает InitializeIndicator()
324 Вызывает AddToolPropertySource(UMeshSculptToolBase::BrushProperties)
325 Записывает в UMeshSculptToolBase::BrushProperties->bShowPerBrushProps значение false
326 Записывает в UMeshSculptToolBase::BrushProperties->bShowFalloff значение true
327 Записывает в UMeshSculptToolBase::BrushProperties->bShowLazyness значение false
328 Записывает в UMeshSculptToolBase::BrushProperties->FlowRate значение 0.0f
329 Вызывает CalculateBrushRadius()
331 Записывает в PaintBrushOpProperties значение NewObject<UDataflowWeightMapPaintBrushOpProps>(this)
332 Вызывает RegisterBrushType((int32)EDataflowEditorWeightMapPaintBrushType::Paint, LOCTEXT("Paint", "Paint"), MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { return MakeUnique<FDataflowWeightMapPaintBrushOp>(); }), PaintBrushOpProperties)
336 Записывает в SmoothBrushOpProperties значение NewObject<UDataflowWeightMapSmoothBrushOpProps>(this)
337 Вызывает RegisterBrushType((int32)EDataflowEditorWeightMapPaintBrushType::Smooth, LOCTEXT("SmoothBrushType", "Smooth"), MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { return MakeUnique<FDataflowWeightMapSmoothBrushOp>(); }), SmoothBrushOpProperties)
342 Записывает в EraseBrushOpProperties значение NewObject<UDataflowWeightMapEraseBrushOpProps>(this)
344 Вызывает RegisterSecondaryBrushType((int32)EDataflowEditorWeightMapPaintBrushType::Erase, LOCTEXT("Erase", "Erase"), MakeUnique<TBasicMeshSculptBrushOpFactory<FDataflowWeightMapEraseBrushOp>>(), EraseBrushOpProperties)
348 Вызывает AddToolPropertySource(UMeshSculptToolBase::ViewProperties)
349 Вызывает SetToolPropertySourceEnabled(UMeshSculptToolBase::ViewProperties, true)
351 Вызывает AddToolPropertySource(UMeshSculptToolBase::GizmoProperties)
352 Вызывает SetToolPropertySourceEnabled(UMeshSculptToolBase::GizmoProperties, false)
356 Вызывает FilterProperties->WatchProperty( FilterProperties->PrimaryBrushType, [this](EDataflowEditorWeightMapPaintBrushType NewType) { UpdateBrushType(NewType); })
360 Вызывает UMeshSculptToolBase::OnCompleteSetup()
362 Вызывает UpdateBrushType(FilterProperties->PrimaryBrushType)
363 Вызывает SetActiveSecondaryBrushType((int32)EDataflowEditorWeightMapPaintBrushType::Erase)
365 Записывает в ActionsProps значение NewObject<UDataflowEditorMeshWeightMapPaintToolActions>(this)
366 Вызывает ActionsProps->Initialize(this)
367 Вызывает AddToolPropertySource(ActionsProps)
369 Записывает в MeshElementsDisplay значение NewObject<UMeshElementsVisualizer>(this)
370 Вызывает MeshElementsDisplay->CreateInWorld(DynamicMeshComponent->GetWorld(), DynamicMeshComponent->GetComponentTransform())
371 Если (ensure(MeshElementsDisplay->Settings))
373   Записывает в MeshElementsDisplay->Settings->bShowNormalSeams значение false
374   Записывает в MeshElementsDisplay->Settings->ThicknessScale значение 0.5f
375   Записывает в MeshElementsDisplay->Settings->BoundaryEdgeColor значение FColor(164, 73, 164)
376   Вызывает MeshElementsDisplay->Settings->RestoreProperties(this, TEXT("DataflowEditorWeightMapPaintTool2"))
377   Вызывает AddToolPropertySource(MeshElementsDisplay->Settings)
379 Вызывает MeshElementsDisplay->SetMeshAccessFunction([this](UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc) { ProcessFunc(*GetSculptMesh()); })
384 Вызывает SetViewPropertiesEnabled(false)
385 Вызывает UpdateMaterialMode(EMeshEditingMaterialModes::VertexColor)
386 Вызывает UpdateWireframeVisibility(false)
387 Вызывает UpdateFlatShadingSetting(false)
390 Вызывает UpdateSubToolType(FilterProperties->SubToolType)
393 Если (DataflowEditorContextObject)
395   Если (const TSharedPtr<const FManagedArrayCollection> Collection = DataflowEditorContextObject->GetRenderCollection())
397     Объявляет — using namespace UE::Dataflow;
398     Объявляет — const FNonManifoldMappingSupport NonManifoldMapping(*Mesh);
400     Записывает в bHaveDynamicMeshToWeightConversion значение NonManifoldMapping.IsNonManifoldVertexInSource()
401     Если (bHaveDynamicMeshToWeightConversion)
403       Вызывает DynamicMeshToWeight.SetNumUninitialized(Mesh->VertexCount())
404       Вызывает WeightToDynamicMesh.Reset()
405       Вызывает WeightToDynamicMesh.SetNum(Collection->NumElements("Vertices"))
406       Цикл — for (int32 DynamicMeshVert = 0; DynamicMeshVert < Mesh->VertexCount(); ++DynamicMeshVert)
408         Записывает в DynamicMeshToWeight[DynamicMeshVert] значение NonManifoldMapping.GetOriginalNonManifoldVertexID(DynamicMeshVert)
409         Если (0 <= DynamicMeshToWeight[DynamicMeshVert] && DynamicMeshToWeight[DynamicMeshVert] < WeightToDynamicMesh.Num())
411           Вызывает WeightToDynamicMesh[DynamicMeshToWeight[DynamicMeshVert]].Add(DynamicMeshVert)
413         Иначе
415           Записывает в bHaveDynamicMeshToWeightConversion значение false
416           Вызывает UE_LOGF(LogTemp, Warning, "Weight map misalignment.")
417           Выходит из ближайшего цикла или switch — break;
424 Вызывает PrecomputeFuture.Wait()
425 Вызывает OctreeFuture.Wait()
429 Объявляет — const int NumAttributeLayers = Mesh->Attributes()->NumWeightLayers();
430 Вызывает Mesh->Attributes()->SetNumWeightLayers(NumAttributeLayers + 1)
431 Записывает в ActiveWeightMap значение Mesh->Attributes()->GetWeightLayer(NumAttributeLayers)
432 Вызывает ActiveWeightMap->SetName(FName("PaintLayer"))
435 Объявляет — const int32 NumExpectedWeights = bHaveDynamicMeshToWeightConversion ? WeightToDynamicMesh.Num() : GetSculptMesh()->MaxVertexID();
436 Вызывает SetupWeights.SetNumZeroed(NumExpectedWeights)
438 Если (DataflowEditorContextObject && WeightMapNodeToUpdate)
441   Если (TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = DataflowEditorContextObject->GetDataflowContext())
444     Объявляет — FCollectionAttributeKey AttributeKey = WeightMapNodeToUpdate->GetWeightAttributeKey(*DataflowContext);
447     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS WeightMapNodeToUpdate->FillAttributeWeights(DataflowEditorContextObject->GetSelectedCollection(), AttributeKey, SetupWeights);
449     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
454 Объявляет — TArray<float> CurrentWeights;
455 Вызывает CurrentWeights.SetNumZeroed(NumExpectedWeights)
456 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS WeightMapNodeToUpdate->ExtractVertexWeights(SetupWeights, TArrayView<float>(CurrentWeights));
458 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
473 Операция — else { if (Mesh->MaxVertexID() == CurrentWeights.Num()) // Only copy node weights if they match the number of mesh vertices { for (int32 VertexID = 0; VertexID < CurrentWeights.Num(); ++VertexID) { ActiveWeightMap->SetValue(VertexID, &CurrentWeights[VertexID]); } } }
484 Записывает в UpdateWeightMapProperties->Name значение WeightMapNodeToUpdate->Name
485 Вызывает SetToolPropertySourceEnabled(UpdateWeightMapProperties, true)
488 Вызывает UpdateVertexColorOverlay()
489 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
490 Вызывает GetToolManager()->PostInvalidation()
```

<a id="sym-133095"></a>

## UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0402

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 214 · function

```
UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0402()
```

Лямбда AST · строки 214–219

```
213 Захват лямбды — [WeakScene = TWeakPtr<FDataflowConstructionScene>(Scene)]
215 Если (const TSharedPtr<FDataflowConstructionScene> PinnedScene = WeakScene.Pin())
217   Вызывает PinnedScene->SetVisibility(false)
```

<a id="sym-133096"></a>

## UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0502

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 245 · function

```
UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0502()
```

Лямбда AST · строки 245–247

```
244 Захват лямбды — [&]
246 Вызывает PrecomputeFilterData()
```

<a id="sym-133097"></a>

## UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0602

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 250 · function

```
UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0602()
```

Лямбда AST · строки 250–263

```
249 Захват лямбды — [&]
252 Если (Mesh->TriangleCount() > 100000)
254   Записывает в Octree.RootDimension значение Bounds.MaxDim() / 10.0
255   Вызывает Octree.SetMaxTreeDepth(4)
257 Иначе
259   Записывает в Octree.RootDimension значение Bounds.MaxDim()
260   Вызывает Octree.SetMaxTreeDepth(8)
262 Вызывает Octree.Initialize(Mesh)
```

<a id="sym-133098"></a>

## UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0702

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 290 · function

```
UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0702()
```

Лямбда AST · строки 290–290

```
290 Захват лямбды — []
290 Возвращает false
```

<a id="sym-133099"></a>

## UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0802

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 300 · function

```
UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0802()
```

Лямбда AST · строки 300–300

```
300 Захват лямбды — [this]
300 Возвращает MeshSpatial.Get()
```

<a id="sym-133100"></a>

## UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0902

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 306 · function

```
UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0902(const FString& NewName)
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [this]
307 Записывает в UpdateWeightMapProperties->Name значение NewName
```

<a id="sym-133101"></a>

## UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0a02

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 314 · function

```
UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0a02(EDataflowEditorWeightMapPaintInteractionType NewType)
```

Лямбда AST · строки 314–314

```
314 Захват лямбды — [this]
314 Вызывает UpdateSubToolType(NewType)
```

<a id="sym-133102"></a>

## UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0b02

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 316 · function

```
UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0b02(float NewSize)
```

Лямбда AST · строки 316–316

```
316 Захват лямбды — [this]
316 Записывает в UMeshSculptToolBase::BrushProperties->BrushSize.AdaptiveSize значение NewSize
```

<a id="sym-133103"></a>

## UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0c02

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 333 · function

```
UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0c02()
```

Лямбда AST · строки 333–333

```
333 Захват лямбды — [this]
333 Возвращает MakeUnique<FDataflowWeightMapPaintBrushOp>()
```

<a id="sym-133104"></a>

## UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0d02

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 338 · function

```
UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0d02()
```

Лямбда AST · строки 338–338

```
338 Захват лямбды — [this]
338 Возвращает MakeUnique<FDataflowWeightMapSmoothBrushOp>()
```

<a id="sym-133105"></a>

## UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0e02

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 357 · function

```
UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0e02(EDataflowEditorWeightMapPaintBrushType NewType)
```

Лямбда AST · строки 357–357

```
357 Захват лямбды — [this]
357 Вызывает UpdateBrushType(NewType)
```

<a id="sym-133106"></a>

## UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0f02

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 379 · function

```
UDataflowEditorWeightMapPaintTool::Setup::__anone40ff14c0f02(UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc)
```

Лямбда AST · строки 379–381

```
379 Захват лямбды — [this]
380 Вызывает ProcessFunc(*GetSculptMesh())
```

<a id="sym-133107"></a>

## UDataflowEditorWeightMapPaintTool::SetDataflowEditorContextObject

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 495 · function

```
void UDataflowEditorWeightMapPaintTool::SetDataflowEditorContextObject(TObjectPtr<UDataflowContextObject> InDataflowEditorContextObject)
```

Выполняет присваивание DataflowEditorContextObject из InDataflowEditorContextObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 495–498

```
497 Записывает в DataflowEditorContextObject значение InDataflowEditorContextObject
```

<a id="sym-133108"></a>

## UDataflowEditorWeightMapPaintTool::Shutdown

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 500 · function

```
void UDataflowEditorWeightMapPaintTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 500–539

```
502 Если (DynamicMeshComponent != nullptr)
504   Вызывает DynamicMeshComponent->OnMeshChanged.Remove(OnDynamicMeshComponentChangedHandle)
507 Если (MeshElementsDisplay)
509   Если (ensure(MeshElementsDisplay->Settings))
511     Вызывает MeshElementsDisplay->Settings->SaveProperties(this, TEXT("DataflowEditorWeightMapPaintTool2"))
513   Вызывает MeshElementsDisplay->Disconnect()
516 Если (FilterProperties)
518   Вызывает FilterProperties->SaveProperties(this)
521 Если (PreviewMeshActor != nullptr)
523   Вызывает PreviewMeshActor->Destroy()
524   Записывает в PreviewMeshActor значение nullptr
527 Если (PolygonSelectionMechanic)
529   Вызывает PolygonSelectionMechanic->Shutdown()
530   Записывает в PolygonSelectionMechanic значение nullptr
533 Если (WeightMapNodeToUpdate)
535   Вызывает WeightMapNodeToUpdate->Invalidate()
538 Вызывает UMeshSculptToolBase::Shutdown(ShutdownType)
```

<a id="sym-133109"></a>

## UDataflowEditorWeightMapPaintTool::CommitResult

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 542 · function

```
void UDataflowEditorWeightMapPaintTool::CommitResult(UBaseDynamicMeshComponent * Component,bool bModifiedTopology)
```

AST · строки 542–549

```
544 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("WeightPaintToolTransactionName", "Paint Weights"))
546 Вызывает UpdateSelectedNode()
548 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-133110"></a>

## UDataflowEditorWeightMapPaintTool::RegisterActions

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 552 · function

```
void UDataflowEditorWeightMapPaintTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 552–562

```
554 Вызывает UMeshSculptToolBase::RegisterActions(ActionSet)
556 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 500, TEXT("PickWeightValueUnderCursor"), LOCTEXT("PickWeightValueUnderCursor", "Pick Weight Value"), LOCTEXT("PickWeightValueUnderCursorTooltip", "Set the active weight painting value to that currently under the cursor"), EModifierKey::Shift, EKeys::G, [this]() { bPendingPickWeight = true; })
```

<a id="sym-133111"></a>

## UDataflowEditorWeightMapPaintTool::RegisterActions::__anone40ff14c1002

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 561 · function

```
UDataflowEditorWeightMapPaintTool::RegisterActions::__anone40ff14c1002()
```

Лямбда AST · строки 561–561

```
561 Захват лямбды — [this]
561 Записывает в bPendingPickWeight значение true
```

<a id="sym-133112"></a>

## UDataflowEditorWeightMapPaintTool::GetActiveBrushOp

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 565 · function

```
TUniquePtr<FMeshSculptBrushOp> & UDataflowEditorWeightMapPaintTool::GetActiveBrushOp()
```

Границы Ctags · строки 565–575

```
567 Если (GetInEraseStroke())
569   Возвращает SecondaryBrushOp
571 Иначе
573   Возвращает PrimaryBrushOp
```

<a id="sym-133113"></a>

## UDataflowEditorWeightMapPaintTool::OnPropertyModified

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 578 · function

```
void UDataflowEditorWeightMapPaintTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

Передаёт управление CalculateBrushRadius без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 578–581

```
580 Вызывает CalculateBrushRadius()
```

<a id="sym-133114"></a>

## UDataflowEditorWeightMapPaintTool::IncreaseBrushRadiusAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 584 · function

```
void UDataflowEditorWeightMapPaintTool::IncreaseBrushRadiusAction()
```

AST · строки 584–589

```
586 Вызывает Super::IncreaseBrushRadiusAction()
587 Записывает в FilterProperties->BrushSize значение BrushProperties->BrushSize.AdaptiveSize
588 Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
```

<a id="sym-133115"></a>

## UDataflowEditorWeightMapPaintTool::DecreaseBrushRadiusAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 591 · function

```
void UDataflowEditorWeightMapPaintTool::DecreaseBrushRadiusAction()
```

AST · строки 591–596

```
593 Вызывает Super::DecreaseBrushRadiusAction()
594 Записывает в FilterProperties->BrushSize значение BrushProperties->BrushSize.AdaptiveSize
595 Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
```

<a id="sym-133116"></a>

## UDataflowEditorWeightMapPaintTool::IncreaseBrushRadiusSmallStepAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 598 · function

```
void UDataflowEditorWeightMapPaintTool::IncreaseBrushRadiusSmallStepAction()
```

AST · строки 598–603

```
600 Вызывает Super::IncreaseBrushRadiusSmallStepAction()
601 Записывает в FilterProperties->BrushSize значение BrushProperties->BrushSize.AdaptiveSize
602 Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
```

<a id="sym-133117"></a>

## UDataflowEditorWeightMapPaintTool::DecreaseBrushRadiusSmallStepAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 605 · function

```
void UDataflowEditorWeightMapPaintTool::DecreaseBrushRadiusSmallStepAction()
```

AST · строки 605–610

```
607 Вызывает Super::DecreaseBrushRadiusSmallStepAction()
608 Записывает в FilterProperties->BrushSize значение BrushProperties->BrushSize.AdaptiveSize
609 Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
```

<a id="sym-133118"></a>

## UDataflowEditorWeightMapPaintTool::IsInBrushSubMode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 613 · function

```
bool UDataflowEditorWeightMapPaintTool::IsInBrushSubMode() const
```

AST · строки 613–617

```
615 Возвращает FilterProperties->SubToolType == EDataflowEditorWeightMapPaintInteractionType::Brush || FilterProperties->SubToolType == EDataflowEditorWeightMapPaintInteractionType::Fill
```

<a id="sym-133119"></a>

## UDataflowEditorWeightMapPaintTool::OnBeginStroke

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 620 · function

```
void UDataflowEditorWeightMapPaintTool::OnBeginStroke(const FRay & WorldRay)
```

AST · строки 620–664

```
622 Если (!ActiveWeightMap)
624   Завершает вызов без значения
627 Вызывает UpdateBrushPosition(WorldRay)
629 Если (PaintBrushOpProperties)
631   Записывает в PaintBrushOpProperties->AttributeValue значение FilterProperties->AttributeValue
632   Записывает в PaintBrushOpProperties->Strength значение FilterProperties->Strength * FilterProperties->Strength
634 Если (EraseBrushOpProperties)
636   Записывает в EraseBrushOpProperties->AttributeValue значение 0.0
638 Если (SmoothBrushOpProperties)
640   Записывает в SmoothBrushOpProperties->Strength значение FilterProperties->Strength * FilterProperties->Strength
644 Записывает в LastStamp.WorldFrame значение GetBrushFrameWorld()
645 Записывает в LastStamp.LocalFrame значение GetBrushFrameLocal()
646 Записывает в LastStamp.Radius значение GetCurrentBrushRadius()
647 Записывает в LastStamp.Falloff значение GetCurrentBrushFalloff()
648 Записывает в LastStamp.Direction значение GetInInvertStroke() ? -1.0 : 1.0
649 Записывает в LastStamp.Depth значение GetCurrentBrushDepth()
650 Записывает в LastStamp.Power значение GetActivePressure() * GetCurrentBrushStrength()
651 Записывает в LastStamp.TimeStamp значение FDateTime::Now()
653 Объявляет — FSculptBrushOptions SculptOptions;
654 Записывает в SculptOptions.ConstantReferencePlane значение GetCurrentStrokeReferencePlane()
656 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
657 Вызывает UseBrushOp->ConfigureOptions(SculptOptions)
658 Вызывает UseBrushOp->BeginStroke(GetSculptMesh(), LastStamp, VertexROI)
660 Вызывает AccumulatedTriangleROI.Reset()
663 Вызывает BeginChange()
```

<a id="sym-133120"></a>

## UDataflowEditorWeightMapPaintTool::OnEndStroke

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 666 · function

```
void UDataflowEditorWeightMapPaintTool::OnEndStroke()
```

AST · строки 666–680

```
668 Если (!ActiveWeightMap)
670   Завершает вызов без значения
673 Вызывает GetActiveBrushOp()->EndStroke(GetSculptMesh(), LastStamp, VertexROI)
675 Вызывает UpdateVertexColorOverlay(&TriangleROI)
676 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
679 Вызывает EndChange()
```

<a id="sym-133121"></a>

## UDataflowEditorWeightMapPaintTool::UpdateROI

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 685 · function

```
void UDataflowEditorWeightMapPaintTool::UpdateROI(const FSculptBrushStamp & BrushStamp)
```

AST · строки 685–798

```
687 Вызывает SCOPE_CYCLE_COUNTER(WeightMapPaintTool_UpdateROI)
689 Объявляет — const FVector3d& BrushPos = BrushStamp.LocalFrame.Origin;
690 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
691 Объявляет — float RadiusSqr = GetCurrentBrushRadius() * GetCurrentBrushRadius();
692 Объявляет — FAxisAlignedBox3d BrushBox( BrushPos - GetCurrentBrushRadius() * FVector3d::One(), BrushPos + GetCurrentBrushRadius() * FVector3d::One());
696 Вызывает TriangleROI.Reset()
698 Объявляет — int32 CenterTID = GetBrushTriangleID();
699 Если (Mesh->IsTriangle(CenterTID))
701   Вызывает TriangleROI.Add(CenterTID)
704 Объявляет — FVector3d CenterNormal = Mesh->IsTriangle(CenterTID) ? TriNormals[CenterTID] : FVector3d::One();
706 Объявляет — bool bVolumetric = (FilterProperties->BrushAreaMode == EMeshVertexPaintBrushAreaType::Volumetric);
707 Объявляет — bool bUseAngleThreshold = FilterProperties->AngleThreshold < 180.0f;
708 Объявляет — double DotAngleThreshold = FMathd::Cos(FilterProperties->AngleThreshold * FMathd::DegToRad);
709 Объявляет — bool bStopAtUVSeams = FilterProperties->bUVSeams;
710 Объявляет — bool bStopAtNormalSeams = FilterProperties->bNormalSeams;
712 Объявляет — auto CheckEdgeCriteria = [&](int32 t1, int32 t2) -> bool { if (bUseAngleThreshold == false || CenterNormal.Dot(TriNormals[t2]) > DotAngleThreshold) { int32 eid = Mesh->FindEdgeFromTriPair(t1, t2); if (bStopAtUVSeams == false || UVSeamEdges[eid] == false) { if (bStopAtNormalSeams == false || NormalSeamEdges[eid] == false) { return true; } } } return false; };
727 Объявляет — bool bFill = (FilterProperties->SubToolType == EDataflowEditorWeightMapPaintInteractionType::Fill);
729 Если (bVolumetric)
731   Вызывает Octree.RangeQuery(BrushBox, [&](int TriIdx) { if ((Mesh->GetTriCentroid(TriIdx) - BrushPos).SquaredLength() < RadiusSqr) { TriangleROI.Add(TriIdx); } })
739 Иначе
741   Если (Mesh->IsTriangle(CenterTID))
743     Объявляет — TArray<int32> StartROI;
744     Вызывает StartROI.Add(CenterTID)
745     Вызывает FMeshConnectedComponents::GrowToConnectedTriangles(Mesh, StartROI, TriangleROI, &TempROIBuffer, [&](int t1, int t2) { if ((Mesh->GetTriCentroid(t2) - BrushPos).SquaredLength() < RadiusSqr) { return CheckEdgeCriteria(t1, t2); } return false; })
756 Если (bFill)
758   Объявляет — TArray<int32> StartROI;
759   Перебор — for (int32 tid : TriangleROI)
761     Вызывает StartROI.Add(tid)
763   Вызывает FMeshConnectedComponents::GrowToConnectedTriangles(Mesh, StartROI, TriangleROI, &TempROIBuffer, [&](int t1, int t2) { return CheckEdgeCriteria(t1, t2); })
771 Вызывает VertexSetBuffer.Reset()
772 Перебор — for (int32 tid : TriangleROI)
774   Объявляет — FIndex3i Tri = Mesh->GetTriangle(tid);
775   Вызывает VertexSetBuffer.Add(Tri.A)
775   Вызывает VertexSetBuffer.Add(Tri.B)
775   Вызывает VertexSetBuffer.Add(Tri.C)
779 Если (FilterProperties->VisibilityFilter != EDataflowEditorWeightMapPaintVisibilityType::None)
781   Объявляет — TArray<int32> ResultBuffer;
782   Вызывает ApplyVisibilityFilter(VertexSetBuffer, TempROIBuffer, ResultBuffer)
785 Вызывает VertexROI.SetNum(0, EAllowShrinking::No)
787 Вызывает BufferUtil::AppendElements(VertexROI, VertexSetBuffer)
790 Вызывает ROITriangleBuffer.Reserve(TriangleROI.Num())
791 Вызывает ROITriangleBuffer.SetNum(0, EAllowShrinking::No)
792 Перебор — for (int32 tid : TriangleROI)
794   Вызывает ROITriangleBuffer.Add(tid)
796 Вызывает ROIWeightValueBuffer.SetNum(VertexROI.Num(), EAllowShrinking::No)
797 Вызывает SyncWeightBufferWithMesh(Mesh)
```

<a id="sym-133122"></a>

## UDataflowEditorWeightMapPaintTool::UpdateROI::__anone40ff14c1102

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 713 · function

```
bool UDataflowEditorWeightMapPaintTool::UpdateROI::__anone40ff14c1102(int32 t1, int32 t2)
```

Лямбда AST · строки 713–726

```
712 Захват лямбды — [&]
714 Если (bUseAngleThreshold == false || CenterNormal.Dot(TriNormals[t2]) > DotAngleThreshold)
716   Объявляет — int32 eid = Mesh->FindEdgeFromTriPair(t1, t2);
717   Если (bStopAtUVSeams == false || UVSeamEdges[eid] == false)
719     Если (bStopAtNormalSeams == false || NormalSeamEdges[eid] == false)
721       Возвращает true
725 Возвращает false
```

<a id="sym-133123"></a>

## UDataflowEditorWeightMapPaintTool::UpdateROI::__anone40ff14c1202

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 732 · function

```
UDataflowEditorWeightMapPaintTool::UpdateROI::__anone40ff14c1202(int TriIdx)
```

Лямбда AST · строки 732–737

```
732 Захват лямбды — [&]
733 Если ((Mesh->GetTriCentroid(TriIdx) - BrushPos).SquaredLength() < RadiusSqr)
735   Вызывает TriangleROI.Add(TriIdx)
```

<a id="sym-133124"></a>

## UDataflowEditorWeightMapPaintTool::UpdateROI::__anone40ff14c1302

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 747 · function

```
UDataflowEditorWeightMapPaintTool::UpdateROI::__anone40ff14c1302(int t1, int t2)
```

Лямбда AST · строки 747–753

```
746 Захват лямбды — [&]
748 Если ((Mesh->GetTriCentroid(t2) - BrushPos).SquaredLength() < RadiusSqr)
750   Возвращает CheckEdgeCriteria(t1, t2)
752 Возвращает false
```

<a id="sym-133125"></a>

## UDataflowEditorWeightMapPaintTool::UpdateROI::__anone40ff14c1402

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 765 · function

```
UDataflowEditorWeightMapPaintTool::UpdateROI::__anone40ff14c1402(int t1, int t2)
```

Лямбда AST · строки 765–767

```
764 Захват лямбды — [&]
766 Возвращает CheckEdgeCriteria(t1, t2)
```

<a id="sym-133126"></a>

## UDataflowEditorWeightMapPaintTool::UpdateStampPosition

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 800 · function

```
bool UDataflowEditorWeightMapPaintTool::UpdateStampPosition(const FRay & WorldRay)
```

AST · строки 800–842

```
802 Вызывает CalculateBrushRadius()
804 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
806 Объявляет — ESculptBrushOpTargetType TargetType = UseBrushOp->GetBrushTargetType();
807 Выбор ветви — switch (TargetType)
809   Ветка ESculptBrushOpTargetType::SculptMesh
810   Ветка ESculptBrushOpTargetType::TargetMesh
811     Вызывает UpdateBrushPositionOnSculptMesh(WorldRay, true)
812     Выходит из ближайшего цикла или switch — break;
813   Ветка ESculptBrushOpTargetType::ActivePlane
814     Вызывает check(false)
815     Вызывает UpdateBrushPositionOnActivePlane(WorldRay)
816     Выходит из ближайшего цикла или switch — break;
819 Объявляет — const bool bVolumetric = (FilterProperties->BrushAreaMode == EMeshVertexPaintBrushAreaType::Volumetric);
820 Если (UseBrushOp->GetAlignStampToView() || bVolumetric)
822   Вызывает AlignBrushToView()
825 Записывает в CurrentStamp значение LastStamp
826 Записывает в CurrentStamp.DeltaTime значение FMathd::Min((FDateTime::Now() - LastStamp.TimeStamp).GetTotalSeconds(), 1.0)
827 Записывает в CurrentStamp.WorldFrame значение GetBrushFrameWorld()
828 Записывает в CurrentStamp.LocalFrame значение GetBrushFrameLocal()
829 Записывает в CurrentStamp.Power значение GetActivePressure() * GetCurrentBrushStrength()
831 Записывает в CurrentStamp.PrevLocalFrame значение LastStamp.LocalFrame
832 Записывает в CurrentStamp.PrevWorldFrame значение LastStamp.WorldFrame
834 Объявляет — FVector3d MoveDelta = CurrentStamp.LocalFrame.Origin - CurrentStamp.PrevLocalFrame.Origin;
836 Если (UseBrushOp->IgnoreZeroMovements() && MoveDelta.SquaredLength() < 0.1 * CurrentBrushRadius)
838   Возвращает false
841 Возвращает true
```

<a id="sym-133127"></a>

## UDataflowEditorWeightMapPaintTool::ApplyStamp

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 845 · function

```
bool UDataflowEditorWeightMapPaintTool::ApplyStamp()
```

AST · строки 845–872

```
847 Вызывает SCOPE_CYCLE_COUNTER(WeightMapPaintToolApplyStamp)
849 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
852 Объявляет — FDataflowMeshVertexWeightMapEditBrushOp* WeightBrushOp = (FDataflowMeshVertexWeightMapEditBrushOp*)UseBrushOp.Get();
854 Если (FilterProperties->SubToolType == EDataflowEditorWeightMapPaintInteractionType::Brush)
856   Записывает в WeightBrushOp->bApplyRadiusLimit значение true
858 Иначе
860   Записывает в WeightBrushOp->bApplyRadiusLimit значение false
863 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
864 Вызывает WeightBrushOp->ApplyStampByVertices(Mesh, CurrentStamp, VertexROI, ROIWeightValueBuffer)
866 Объявляет — bool bUpdated = SyncMeshWithWeightBuffer(Mesh);
868 Записывает в LastStamp значение CurrentStamp
869 Записывает в LastStamp.TimeStamp значение FDateTime::Now()
871 Возвращает bUpdated
```

<a id="sym-133128"></a>

## UDataflowEditorWeightMapPaintTool::SyncMeshWithWeightBuffer

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 877 · function

```
bool UDataflowEditorWeightMapPaintTool::SyncMeshWithWeightBuffer(FDynamicMesh3 * Mesh)
```

AST · строки 877–909

```
879 Объявляет — int NumModified = 0;
880 Объявляет — const int32 NumT = VertexROI.Num();
881 Если (ActiveWeightMap)
884   Цикл — for (int32 k = 0; k < NumT; ++k)
886     Объявляет — int VertIdx = VertexROI[k];
887     Объявляет — double CurWeight = GetCurrentWeightValue(VertIdx);
889     Если (ROIWeightValueBuffer[k] != CurWeight)
891       Если (bHaveDynamicMeshToWeightConversion)
893         Перебор — for (const int32 Idx : WeightToDynamicMesh[DynamicMeshToWeight[VertIdx]])
895           Вызывает ActiveWeightEditChangeTracker->SaveVertexOneRingTriangles(Idx, true)
896           Вызывает ActiveWeightMap->SetValue(Idx, &ROIWeightValueBuffer[k])
899       Иначе
901         Вызывает ActiveWeightEditChangeTracker->SaveVertexOneRingTriangles(VertIdx, true)
902         Вызывает ActiveWeightMap->SetValue(VertIdx, &ROIWeightValueBuffer[k])
904       Операция — NumModified++
908 Возвращает (NumModified > 0)
```

<a id="sym-133129"></a>

## UDataflowEditorWeightMapPaintTool::SyncWeightBufferWithMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 911 · function

```
bool UDataflowEditorWeightMapPaintTool::SyncWeightBufferWithMesh(const FDynamicMesh3 * Mesh)
```

AST · строки 911–930

```
913 Объявляет — int NumModified = 0;
914 Объявляет — const int32 NumT = VertexROI.Num();
915 Если (ActiveWeightMap)
918   Цикл — for (int32 k = 0; k < NumT; ++k)
920     Объявляет — int VertIdx = VertexROI[k];
921     Объявляет — double CurWeight = GetCurrentWeightValue(VertIdx);
922     Если (ROIWeightValueBuffer[k] != CurWeight)
924       Записывает в ROIWeightValueBuffer[k] значение CurWeight
925       Операция — NumModified++
929 Возвращает (NumModified > 0)
```

<a id="sym-133130"></a>

## UE::Dataflow::FindPolylineSelfIntersection

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 935 · function

```
bool UE::Dataflow::FindPolylineSelfIntersection(const TArray<UE::Math::TVector2<RealType>> & Polyline,UE::Math::TVector2<RealType> & IntersectionPointOut,FIndex2i & IntersectionIndexOut,bool bParallel=true)
```

AST · строки 935–965

```
941 Объявляет — int32 N = Polyline.Num();
942 Объявляет — std::atomic<bool> bSelfIntersects(false);
943 Вызывает ParallelFor(N - 1, [&](int32 i) { TSegment2<RealType> SegA(Polyline[i], Polyline[i + 1]); for (int32 j = i + 2; j < N - 1 && bSelfIntersects == false; ++j) { TSegment2<RealType> SegB(Polyline[j], Polyline[j + 1]); if (SegA.Intersects(SegB) && bSelfIntersects == false) { bool ExpectedValue = false; if (std::atomic_compare_exchange_strong(&bSelfIntersects, &ExpectedValue, true)) { TIntrSegment2Segment2<RealType> Intersection(SegA, SegB); Intersection.Find(); IntersectionPointOut = Intersection.Point0; IntersectionIndexOut = FIndex2i(i, j); return; } } } }, (bParallel) ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
964 Возвращает bSelfIntersects
```

<a id="sym-133131"></a>

## UE::Dataflow::FindPolylineSelfIntersection::__anone40ff14c1502

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 944 · function

```
UE::Dataflow::FindPolylineSelfIntersection::__anone40ff14c1502(int32 i)
```

Лямбда AST · строки 944–962

```
943 Захват лямбды — [&]
945 Объявляет — TSegment2<RealType> SegA(Polyline[i], Polyline[i + 1]);
946 Цикл — for (int32 j = i + 2; j < N - 1 && bSelfIntersects == false; ++j)
948   Объявляет — TSegment2<RealType> SegB(Polyline[j], Polyline[j + 1]);
949   Если (SegA.Intersects(SegB) && bSelfIntersects == false)
951     Объявляет — bool ExpectedValue = false;
952     Если (std::atomic_compare_exchange_strong(&bSelfIntersects, &ExpectedValue, true))
954       Объявляет — TIntrSegment2Segment2<RealType> Intersection(SegA, SegB);
955       Вызывает Intersection.Find()
956       Записывает в IntersectionPointOut значение Intersection.Point0
957       Записывает в IntersectionIndexOut значение FIndex2i(i, j)
958       Завершает вызов без значения
```

<a id="sym-133132"></a>

## UE::Dataflow::FindPolylineSegmentIntersection

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 970 · function

```
bool UE::Dataflow::FindPolylineSegmentIntersection(const TArray<UE::Math::TVector2<RealType>> & Polyline,const TSegment2<RealType> & Segment,UE::Math::TVector2<RealType> & IntersectionPointOut,int & IntersectionIndexOut)
```

AST · строки 970–991

```
977 Объявляет — int32 N = Polyline.Num();
978 Цикл — for (int32 i = 0; i < N - 1; ++i)
980   Объявляет — TSegment2<RealType> PolySeg(Polyline[i], Polyline[i + 1]);
981   Если (Segment.Intersects(PolySeg))
983     Объявляет — TIntrSegment2Segment2<RealType> Intersection(Segment, PolySeg);
984     Вызывает Intersection.Find()
985     Записывает в IntersectionPointOut значение Intersection.Point0
986     Записывает в IntersectionIndexOut значение i
987     Возвращает true
990 Возвращает false
```

<a id="sym-133133"></a>

## UE::Dataflow::ApproxSelfClipPolyline

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 994 · function

```
bool UE::Dataflow::ApproxSelfClipPolyline(TArray<FVector2f> & Polyline)
```

AST · строки 994–1059

```
996 Объявляет — int32 N = Polyline.Num();
999 Если (Distance(Polyline[0], Polyline[N - 1]) < 0.0001f)
1001   Возвращает true
1004 Объявляет — FVector2f IntersectPoint;
1005 Объявляет — FIndex2i IntersectionIndex(-1, -1);
1006 Объявляет — bool bSelfIntersects = FindPolylineSelfIntersection(Polyline, IntersectPoint, IntersectionIndex);
1007 Если (bSelfIntersects)
1009   Объявляет — TArray<FVector2f> NewPolyline;
1010   Вызывает NewPolyline.Add(IntersectPoint)
1011   Цикл — for (int32 i = IntersectionIndex.A; i <= IntersectionIndex.B; ++i)
1013     Вызывает NewPolyline.Add(Polyline[i])
1015   Вызывает NewPolyline.Add(IntersectPoint)
1016   Записывает в Polyline значение MoveTemp(NewPolyline)
1017   Возвращает true
1021 Объявляет — FVector2f StartDirOut = UE::Geometry::Normalized(Polyline[0] - Polyline[1]);
1022 Объявляет — FLine2f StartLine(Polyline[0], StartDirOut);
1023 Объявляет — FVector2f EndDirOut = UE::Geometry::Normalized(Polyline[N - 1] - Polyline[N - 2]);
1024 Объявляет — FLine2f EndLine(Polyline[N - 1], EndDirOut);
1025 Объявляет — FIntrLine2Line2f LineIntr(StartLine, EndLine);
1026 Объявляет — bool bIntersects = false;
1027 Если (LineIntr.Find())
1029   Записывает в bIntersects значение LineIntr.IsSimpleIntersection() && (LineIntr.Segment1Parameter > 0) && (LineIntr.Segment2Parameter > 0)
1030   Если (bIntersects)
1032     Вызывает Polyline.Add(StartLine.PointAt(LineIntr.Segment1Parameter))
1033     Вызывает Polyline.Add(StartLine.Origin)
1034     Возвращает true
1039 Объявляет — FAxisAlignedBox2f Bounds;
1040 Перебор — for (const FVector2f& P : Polyline)
1042   Вызывает Bounds.Contain(P)
1044 Объявляет — float Size = Bounds.DiagonalLength();
1046 Объявляет — FVector2f StartPos = Polyline[0] + 0.001f * StartDirOut;
1047 Если (FindPolylineSegmentIntersection(Polyline, FSegment2f(StartPos, StartPos + 2 * Size * StartDirOut), IntersectPoint, IntersectionIndex.A))
1049   Возвращает true
1052 Объявляет — FVector2f EndPos = Polyline[N - 1] + 0.001f * EndDirOut;
1053 Если (FindPolylineSegmentIntersection(Polyline, FSegment2f(EndPos, EndPos + 2 * Size * EndDirOut), IntersectPoint, IntersectionIndex.A))
1055   Возвращает true
1058 Возвращает false
```

<a id="sym-133134"></a>

## UDataflowEditorWeightMapPaintTool::OnPolyLassoFinished

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1063 · function

```
void UDataflowEditorWeightMapPaintTool::OnPolyLassoFinished(const FCameraPolyLasso & Lasso,bool bCanceled)
```

AST · строки 1063–1138

```
1066 Объявляет — TArray<FVector2f> Polyline;
1067 Перебор — for (FVector2D Pos : Lasso.Polyline)
1069   Вызывает Polyline.Add((FVector2f)Pos)
1071 Объявляет — int32 N = Polyline.Num();
1072 Если (N < 2)
1074   Завершает вызов без значения
1080 Если (UE::Dataflow::ApproxSelfClipPolyline(Polyline) == false)
1082   Объявляет — FVector2f StartDirOut = UE::Geometry::Normalized(Polyline[0] - Polyline[1]);
1083   Объявляет — FLine2f StartLine(Polyline[0], StartDirOut);
1084   Объявляет — FVector2f EndDirOut = UE::Geometry::Normalized(Polyline[N-1] - Polyline[N-2]);
1085   Объявляет — FLine2f EndLine(Polyline[N-1], EndDirOut);
1090   Объявляет — FPolygon2f Polygon(Polyline);
1091   Объявляет — float PerpSign = Polygon.IsClockwise() ? -1.0 : 1.0;
1093   Вызывает Polyline.Insert(StartLine.PointAt(10000.0f), 0)
1094   Вызывает Polyline.Insert(Polyline[0] + 1000 * PerpSign * UE::Geometry::PerpCW(StartDirOut), 0)
1096   Вызывает Polyline.Add(EndLine.PointAt(10000.0f))
1097   Вызывает Polyline.Add(Polyline.Last() + 1000 * PerpSign * UE::Geometry::PerpCW(EndDirOut))
1098   Объявляет — FVector2f StartPos = Polyline[0];
1099   Вызывает Polyline.Add(StartPos)
1102 Записывает в N значение Polyline.Num()
1105 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
1106 Вызывает TempROIBuffer.SetNum(Mesh->MaxVertexID())
1107 Вызывает ParallelFor(Mesh->MaxVertexID(), [&](int32 VertexIdx) { if (Mesh->IsVertex(VertexIdx)) { FVector3d WorldPos = CurTargetTransform.TransformPosition(Mesh->GetVertex(VertexIdx)); FVector2f PlanePos = (FVector2f)Lasso.GetProjectedPoint((FVector)WorldPos); double WindingSum = 0; FVector2f a = Polyline[0] - PlanePos, b = FVector2f::Zero(); for (int32 i = 1; i < N; ++i) { b = Polyline[i] - PlanePos; WindingSum += (double)FMathf::Atan2(a.X*b.Y - a.Y*b.X, a.X*b.X + a.Y*b.Y); a = b; } WindingSum /= FMathd::TwoPi; bool bInside = FMathd::Abs(WindingSum) > 0.3; TempROIBuffer[VertexIdx] = bInside ? 1 : 0; } else { TempROIBuffer[VertexIdx] = -1; } })
1133 Объявляет — FMeshVertexSelection VertexSelection(Mesh);
1134 Вызывает VertexSelection.SelectByVertexID([&](int32 VertexIdx) { return TempROIBuffer[VertexIdx] == 1; })
1136 Объявляет — double SetWeightValue = GetInEraseStroke() ? 0.0 : FilterProperties->AttributeValue;
1137 Вызывает SetVerticesToWeightMap(VertexSelection.AsSet(), SetWeightValue, GetInEraseStroke())
```

<a id="sym-133135"></a>

## UDataflowEditorWeightMapPaintTool::OnPolyLassoFinished::__anone40ff14c1602

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1108 · function

```
UDataflowEditorWeightMapPaintTool::OnPolyLassoFinished::__anone40ff14c1602(int32 VertexIdx)
```

Лямбда AST · строки 1108–1130

```
1107 Захват лямбды — [&]
1109 Если (Mesh->IsVertex(VertexIdx))
1111   Объявляет — FVector3d WorldPos = CurTargetTransform.TransformPosition(Mesh->GetVertex(VertexIdx));
1112   Объявляет — FVector2f PlanePos = (FVector2f)Lasso.GetProjectedPoint((FVector)WorldPos);
1114   Объявляет — double WindingSum = 0;
1115   Объявляет — FVector2f a = Polyline[0] - PlanePos, b = FVector2f::Zero();
1116   Цикл — for (int32 i = 1; i < N; ++i)
1118     Записывает в b значение Polyline[i] - PlanePos
1119     Обновляет WindingSum операцией += с (double)FMathf::Atan2(a.X*b.Y - a.Y*b.X, a.X*b.X + a.Y*b.Y)
1120     Записывает в a значение b
1122   Обновляет WindingSum операцией /= с FMathd::TwoPi
1123   Объявляет — bool bInside = FMathd::Abs(WindingSum) > 0.3;
1124   Записывает в TempROIBuffer[VertexIdx] значение bInside ? 1 : 0
1126 Иначе
1128   Записывает в TempROIBuffer[VertexIdx] значение -1
```

<a id="sym-133136"></a>

## UDataflowEditorWeightMapPaintTool::OnPolyLassoFinished::__anone40ff14c1702

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1134 · function

```
UDataflowEditorWeightMapPaintTool::OnPolyLassoFinished::__anone40ff14c1702(int32 VertexIdx)
```

Лямбда AST · строки 1134–1134

```
1134 Захват лямбды — [&]
1134 Возвращает TempROIBuffer[VertexIdx] == 1
```

<a id="sym-133137"></a>

## UDataflowEditorWeightMapPaintTool::ComputeGradient

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1141 · function

```
void UDataflowEditorWeightMapPaintTool::ComputeGradient()
```

AST · строки 1141–1227

```
1143 Если (!ensure(ActiveWeightMap))
1145   Вызывает UE_LOGF(LogTemp, Warning, "No active weight map")
1146   Завершает вызов без значения
1149 Вызывает BeginChange()
1151 Объявляет — const FDynamicMesh3* const Mesh = DynamicMeshComponent->GetMesh();
1152 Вызывает TempROIBuffer.SetNum(0, EAllowShrinking::No)
1153 Перебор — for (int32 VertexIdx : Mesh->VertexIndicesItr())
1155   Вызывает TempROIBuffer.Add(VertexIdx)
1158 Если (bHaveDynamicMeshToWeightConversion)
1160   Перебор — for (int32 VertexIdx : TempROIBuffer)
1162     Перебор — for (const int32 Idx : WeightToDynamicMesh[DynamicMeshToWeight[VertexIdx]])
1164       Вызывает ActiveWeightEditChangeTracker->SaveVertexOneRingTriangles(Idx, true)
1168 Иначе
1170   Перебор — for (int32 VertexIdx : TempROIBuffer)
1172     Вызывает ActiveWeightEditChangeTracker->SaveVertexOneRingTriangles(VertexIdx, true)
1177 Перебор — for (const int32 VertexIndex : TempROIBuffer)
1179   Объявляет — const FVector3d Vert = Mesh->GetVertex(VertexIndex);
1185   Объявляет — float DistanceToLowSq = MAX_flt;
1186   Перебор — for (const int32& LowIndex : LowValueGradientVertexSelection.SelectedCornerIDs)
1188     Объявляет — const FVector3d LowPoint = Mesh->GetVertex(LowIndex);
1189     Объявляет — const float DistanceSq = (LowPoint - Vert).SizeSquared();
1190     Если (DistanceSq < DistanceToLowSq)
1192       Записывает в DistanceToLowSq значение DistanceSq
1196   Объявляет — float DistanceToHighSq = MAX_flt;
1197   Перебор — for (const int32& HighIndex : HighValueGradientVertexSelection.SelectedCornerIDs)
1199     Объявляет — const FVector3d HighPoint = Mesh->GetVertex(HighIndex);
1200     Объявляет — const float DistanceSq = (HighPoint - Vert).SizeSquared();
1201     Если (DistanceSq < DistanceToHighSq)
1203       Записывает в DistanceToHighSq значение DistanceSq
1207   Объявляет — const float Value = FMath::LerpStable(FilterProperties->GradientLowValue, FilterProperties->GradientHighValue, DistanceToLowSq / (DistanceToLowSq + DistanceToHighSq));
1208   Если (bHaveDynamicMeshToWeightConversion)
1210     Перебор — for (const int32 Idx : WeightToDynamicMesh[DynamicMeshToWeight[VertexIndex]])
1212       Вызывает ActiveWeightMap->SetValue(Idx, &Value)
1215   Иначе
1217     Вызывает ActiveWeightMap->SetValue(VertexIndex, &Value)
1222 Вызывает UpdateVertexColorOverlay()
1223 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
1224 Вызывает GetToolManager()->PostInvalidation()
1225 Вызывает EndChange()
```

<a id="sym-133138"></a>

## UDataflowEditorWeightMapPaintTool::OnSelectionModified

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1230 · function

```
void UDataflowEditorWeightMapPaintTool::OnSelectionModified()
```

AST · строки 1230–1255

```
1232 Объявляет — const bool bToolTypeIsGradient = (FilterProperties->SubToolType == EDataflowEditorWeightMapPaintInteractionType::Gradient);
1233 Если (bToolTypeIsGradient && PolygonSelectionMechanic)
1235   Объявляет — const FGroupTopologySelection NewSelection = PolygonSelectionMechanic->GetActiveSelection();
1237   Объявляет — const bool bSelectingLowValueGradientVertices = GetCtrlToggle();
1238   Если (bSelectingLowValueGradientVertices)
1240     Записывает в LowValueGradientVertexSelection значение NewSelection
1242   Иначе
1244     Записывает в HighValueGradientVertexSelection значение NewSelection
1247   Если (LowValueGradientVertexSelection.SelectedCornerIDs.Num() > 0 && HighValueGradientVertexSelection.SelectedCornerIDs.Num() > 0)
1249     Вызывает ComputeGradient()
1252   Объявляет — constexpr bool bBroadcast = false;
1253   Вызывает PolygonSelectionMechanic->SetSelection(FGroupTopologySelection(), bBroadcast)
```

<a id="sym-133139"></a>

## UDataflowEditorWeightMapPaintTool::SetVerticesToWeightMap

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1258 · function

```
void UDataflowEditorWeightMapPaintTool::SetVerticesToWeightMap(const TSet<int32> & Vertices,double WeightValue,bool bIsErase)
```

AST · строки 1258–1307

```
1260 Вызывает BeginChange()
1262 Вызывает TempROIBuffer.SetNum(0, EAllowShrinking::No)
1263 Перебор — for (int32 VertexIdx : Vertices)
1265   Вызывает TempROIBuffer.Add(VertexIdx)
1268 Если (HaveVisibilityFilter())
1270   Объявляет — TArray<int32> VisibleVertices;
1271   Вызывает VisibleVertices.Reserve(TempROIBuffer.Num())
1272   Вызывает ApplyVisibilityFilter(TempROIBuffer, VisibleVertices)
1273   Записывает в TempROIBuffer значение MoveTemp(VisibleVertices)
1276 Если (bHaveDynamicMeshToWeightConversion)
1278   Перебор — for (int32 VertexIdx : TempROIBuffer)
1280     Перебор — for (const int32 Idx : WeightToDynamicMesh[DynamicMeshToWeight[VertexIdx]])
1282       Вызывает ActiveWeightEditChangeTracker->SaveVertexOneRingTriangles(Idx, true)
1283       Вызывает ActiveWeightMap->SetValue(Idx, &WeightValue)
1287 Иначе
1289   Перебор — for (int32 VertexIdx : TempROIBuffer)
1291     Вызывает ActiveWeightEditChangeTracker->SaveVertexOneRingTriangles(VertexIdx, true)
1293   Перебор — for (int32 VertexIdx : TempROIBuffer)
1295     Вызывает ActiveWeightMap->SetValue(VertexIdx, &WeightValue)
1300 Вызывает UpdateVertexColorOverlay()
1301 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
1302 Вызывает GetToolManager()->PostInvalidation()
1305 Вызывает EndChange()
```

<a id="sym-133140"></a>

## UDataflowEditorWeightMapPaintTool::HaveVisibilityFilter

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1311 · function

```
bool UDataflowEditorWeightMapPaintTool::HaveVisibilityFilter() const
```

Результат определяет оператор != для левого операнда FilterProperties->VisibilityFilter и правого операнда EDataflowEditorWeightMapPaintVisibilityType::None.

AST · строки 1311–1314

```
1313 Возвращает FilterProperties->VisibilityFilter != EDataflowEditorWeightMapPaintVisibilityType::None
```

<a id="sym-133141"></a>

## UDataflowEditorWeightMapPaintTool::ApplyVisibilityFilter

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1317 · function

```
void UDataflowEditorWeightMapPaintTool::ApplyVisibilityFilter(TSet<int32> & Vertices,TArray<int32> & ROIBuffer,TArray<int32> & OutputBuffer)
```

AST · строки 1317–1334

```
1319 Вызывает ROIBuffer.SetNum(0, EAllowShrinking::No)
1320 Вызывает ROIBuffer.Reserve(Vertices.Num())
1321 Перебор — for (int32 VertexIdx : Vertices)
1323   Вызывает ROIBuffer.Add(VertexIdx)
1326 Вызывает OutputBuffer.Reset()
1327 Вызывает ApplyVisibilityFilter(TempROIBuffer, OutputBuffer)
1329 Вызывает Vertices.Reset()
1330 Перебор — for (int32 VertexIdx : OutputBuffer)
1332   Вызывает Vertices.Add(VertexIdx)
```

<a id="sym-133142"></a>

## UDataflowEditorWeightMapPaintTool::ApplyVisibilityFilter

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1336 · function

```
void UDataflowEditorWeightMapPaintTool::ApplyVisibilityFilter(const TArray<int32> & Vertices,TArray<int32> & VisibleVertices)
```

AST · строки 1336–1388

```
1338 Если (!HaveVisibilityFilter())
1340   Записывает в VisibleVertices значение Vertices
1341   Завершает вызов без значения
1344 Объявляет — FViewCameraState StateOut;
1345 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(StateOut)
1346 Объявляет — FTransform3d LocalToWorld = UE::ToolTarget::GetLocalToWorldTransform(Target);
1347 Объявляет — FVector3d LocalEyePosition(LocalToWorld.InverseTransformPosition(StateOut.Position));
1349 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
1351 Объявляет — int32 NumVertices = Vertices.Num();
1353 Вызывает VisibilityFilterBuffer.SetNum(NumVertices, EAllowShrinking::No)
1354 Вызывает ParallelFor(NumVertices, [&](int32 idx) { VisibilityFilterBuffer[idx] = true; UE::Geometry::FVertexInfo VertexInfo; Mesh->GetVertex(Vertices[idx], VertexInfo, true, false, false); FVector3d Centroid = VertexInfo.Position; FVector3d FaceNormal = (FVector3d)VertexInfo.Normal; if (FaceNormal.Dot((Centroid - LocalEyePosition)) > 0) { VisibilityFilterBuffer[idx] = false; } if (FilterProperties->VisibilityFilter == EDataflowEditorWeightMapPaintVisibilityType::Unoccluded) { int32 HitTID = Octree.FindNearestHitObject(FRay3d(LocalEyePosition, UE::Geometry::Normalized(Centroid - LocalEyePosition))); if (HitTID != IndexConstants::InvalidID && Mesh->IsTriangle(HitTID)) { // Check to see if our vertex has been occulded by another triangle. FIndex3i TriVertices = Mesh->GetTriangle(HitTID); if (TriVertices[0] != Vertices[idx] && TriVertices[1] != Vertices[idx] && TriVertices[2] != Vertices[idx]) { VisibilityFilterBuffer[idx] = false; } } } })
1380 Вызывает VisibleVertices.Reset()
1381 Цикл — for (int32 k = 0; k < NumVertices; ++k)
1383   Если (VisibilityFilterBuffer[k])
1385     Вызывает VisibleVertices.Add(Vertices[k])
```

<a id="sym-133143"></a>

## UDataflowEditorWeightMapPaintTool::ApplyVisibilityFilter::__anone40ff14c1802

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1355 · function

```
UDataflowEditorWeightMapPaintTool::ApplyVisibilityFilter::__anone40ff14c1802(int32 idx)
```

Лямбда AST · строки 1355–1378

```
1354 Захват лямбды — [&]
1356 Записывает в VisibilityFilterBuffer[idx] значение true
1357 Объявляет — UE::Geometry::FVertexInfo VertexInfo;
1358 Вызывает Mesh->GetVertex(Vertices[idx], VertexInfo, true, false, false)
1359 Объявляет — FVector3d Centroid = VertexInfo.Position;
1360 Объявляет — FVector3d FaceNormal = (FVector3d)VertexInfo.Normal;
1361 Если (FaceNormal.Dot((Centroid - LocalEyePosition)) > 0)
1363   Записывает в VisibilityFilterBuffer[idx] значение false
1365 Если (FilterProperties->VisibilityFilter == EDataflowEditorWeightMapPaintVisibilityType::Unoccluded)
1367   Объявляет — int32 HitTID = Octree.FindNearestHitObject(FRay3d(LocalEyePosition, UE::Geometry::Normalized(Centroid - LocalEyePosition)));
1368   Если (HitTID != IndexConstants::InvalidID && Mesh->IsTriangle(HitTID))
1371     Объявляет — FIndex3i TriVertices = Mesh->GetTriangle(HitTID);
1372     Если (TriVertices[0] != Vertices[idx] && TriVertices[1] != Vertices[idx] && TriVertices[2] != Vertices[idx])
1374       Записывает в VisibilityFilterBuffer[idx] значение false
```

<a id="sym-133144"></a>

## UDataflowEditorWeightMapPaintTool::FindHitSculptMeshTriangleConst

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1392 · function

```
int32 UDataflowEditorWeightMapPaintTool::FindHitSculptMeshTriangleConst(const FRay3d & LocalRay) const
```

AST · строки 1392–1419

```
1394 Если (!IsInBrushSubMode())
1396   Возвращает IndexConstants::InvalidID
1399 Если (GetBrushCanHitBackFaces())
1401   Возвращает Octree.FindNearestHitObject(LocalRay)
1403 Иначе
1405   Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
1407   Объявляет — FViewCameraState StateOut;
1408   Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(StateOut)
1409   Объявляет — FVector3d LocalEyePosition(CurTargetTransform.InverseTransformPosition((FVector3d)StateOut.Position));
1410   Объявляет — int HitTID = Octree.FindNearestHitObject(LocalRay, [this, Mesh, &LocalEyePosition](int TriangleID) { FVector3d Normal, Centroid; double Area; Mesh->GetTriInfo(TriangleID, Normal, Area, Centroid); return Normal.Dot((Centroid - LocalEyePosition)) < 0; });
1417   Возвращает HitTID
```

<a id="sym-133145"></a>

## UDataflowEditorWeightMapPaintTool::FindHitSculptMeshTriangleConst::__anone40ff14c1902

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1411 · function

```
UDataflowEditorWeightMapPaintTool::FindHitSculptMeshTriangleConst::__anone40ff14c1902(int TriangleID)
```

Лямбда AST · строки 1411–1416

```
1411 Захват лямбды — [this, Mesh, &LocalEyePosition]
1412 Объявляет — FVector3d Normal, Centroid;
1413 Объявляет — double Area;
1414 Вызывает Mesh->GetTriInfo(TriangleID, Normal, Area, Centroid)
1415 Возвращает Normal.Dot((Centroid - LocalEyePosition)) < 0
```

<a id="sym-133146"></a>

## UDataflowEditorWeightMapPaintTool::FindHitTargetMeshTriangleConst

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1421 · function

```
int32 UDataflowEditorWeightMapPaintTool::FindHitTargetMeshTriangleConst(const FRay3d & LocalRay) const
```

AST · строки 1421–1425

```
1423 Вызывает check(false)
1424 Возвращает IndexConstants::InvalidID
```

<a id="sym-133147"></a>

## UDataflowEditorWeightMapPaintTool::UpdateHitSculptMeshTriangle

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1427 · function

```
void UDataflowEditorWeightMapPaintTool::UpdateHitSculptMeshTriangle(int32 TriangleID,const FRay3d & LocalRay)
```

AST · строки 1427–1431

```
1430 Записывает в CurrentBaryCentricCoords значение FVector3d(1.0 / 3.0, 1.0 / 3.0, 1.0 / 3.0)
```

<a id="sym-133148"></a>

## UDataflowEditorWeightMapPaintTool::UpdateBrushPosition

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1433 · function

```
bool UDataflowEditorWeightMapPaintTool::UpdateBrushPosition(const FRay & WorldRay)
```

AST · строки 1433–1458

```
1435 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
1437 Объявляет — bool bHit = false;
1438 Объявляет — ESculptBrushOpTargetType TargetType = UseBrushOp->GetBrushTargetType();
1439 Выбор ветви — switch (TargetType)
1441   Ветка ESculptBrushOpTargetType::SculptMesh
1442   Ветка ESculptBrushOpTargetType::TargetMesh
1443     Записывает в bHit значение UpdateBrushPositionOnSculptMesh(WorldRay, false)
1444     Выходит из ближайшего цикла или switch — break;
1445   Ветка ESculptBrushOpTargetType::ActivePlane
1446     Вызывает check(false)
1447     Записывает в bHit значение UpdateBrushPositionOnSculptMesh(WorldRay, false)
1448     Выходит из ближайшего цикла или switch — break;
1451 Объявляет — const bool bVolumetric = (FilterProperties->BrushAreaMode == EMeshVertexPaintBrushAreaType::Volumetric);
1452 Если (bHit && (UseBrushOp->GetAlignStampToView() || bVolumetric))
1454   Вызывает AlignBrushToView()
1457 Возвращает bHit
```

<a id="sym-133149"></a>

## UDataflowEditorWeightMapPaintTool::OnUpdateHover

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1463 · function

```
bool UDataflowEditorWeightMapPaintTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 1463–1472

```
1465 Записывает в PendingStampType значение FilterProperties->PrimaryBrushType
1467 Если (ensure(InStroke() == false))
1469   Вызывает UpdateBrushPosition(DevicePos.WorldRay)
1471 Возвращает true
```

<a id="sym-133150"></a>

## UDataflowEditorWeightMapPaintTool::DrawHUD

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1475 · function

```
void UDataflowEditorWeightMapPaintTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1475–1512

```
1477 Если (PolyLassoMechanic)
1480   Записывает в PolyLassoMechanic->LineColor значение GetInEraseStroke() ? FLinearColor::Red : FLinearColor::Green
1481   Вызывает PolyLassoMechanic->DrawHUD(Canvas, RenderAPI)
1484 Если (PolygonSelectionMechanic)
1486   Вызывает PolygonSelectionMechanic->DrawHUD(Canvas, RenderAPI)
1489 Если (Canvas && RenderAPI && BrushIndicator)
1492   Объявляет — const float BrushRadius = BrushIndicator->BrushRadius;
1493   Объявляет — const FVector Offset = (-RenderAPI->GetSceneView()->GetViewUp() * BrushRadius * 1.1f);
1494   Объявляет — const FVector BrushPos = BrushIndicator->BrushPosition + Offset;
1496   Объявляет — FVector4 ScreenBrushPos = RenderAPI->GetSceneView()->WorldToScreen(BrushPos);
1497   Объявляет — FVector2D ScreenBrushPos2D = FVector2D(ScreenBrushPos.X, ScreenBrushPos.Y);
1499   Вызывает RenderAPI->GetSceneView()->ScreenToPixel(ScreenBrushPos, ScreenBrushPos2D)
1501   Объявляет — const bool bShouldShowValueAtBrush = IsInBrushSubMode();
1502   Если (bShouldShowValueAtBrush)
1504     Объявляет — const FText BaseText = LOCTEXT("DataflowWeightMapPaintTool_ValueAtBrush_TextFormat", "Value: {0}");
1505     Объявляет — const FText ValueAtBrushText = FText::Format(BaseText, FText::AsNumber(FilterProperties->ValueAtBrush));
1506     Объявляет — FCanvasTextItem TextItem(ScreenBrushPos2D, ValueAtBrushText, GEngine->GetLargeFont(), FLinearColor::White);
1507     Вызывает TextItem.EnableShadow(FLinearColor::Black)
1508     Записывает в TextItem.bCentreX значение true
1509     Вызывает Canvas->DrawItem(TextItem)
```

<a id="sym-133151"></a>

## UDataflowEditorWeightMapPaintTool::Render

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1514 · function

```
void UDataflowEditorWeightMapPaintTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1514–1548

```
1516 Вызывает UMeshSculptToolBase::Render(RenderAPI)
1518 Если (PolygonSelectionMechanic)
1520   Вызывает PolygonSelectionMechanic->RenderMarquee(RenderAPI)
1522   Объявляет — const FViewCameraState RenderCameraState = RenderAPI->GetCameraState();
1523   Вызывает GradientSelectionRenderer.BeginFrame(RenderAPI, RenderCameraState)
1525   Объявляет — const FTransform Transform = DynamicMeshComponent->GetComponentTransform();
1526   Вызывает GradientSelectionRenderer.SetTransform(Transform)
1528   Вызывает GradientSelectionRenderer.SetPointParameters(FLinearColor::Red, 1.0)
1529   Вызывает PolygonSelectionMechanic->UMeshTopologySelectionMechanic::GetTopologySelector()->DrawSelection(LowValueGradientVertexSelection, &GradientSelectionRenderer, &RenderCameraState)
1531   Вызывает GradientSelectionRenderer.SetPointParameters(FLinearColor::Green, 1.0)
1532   Вызывает PolygonSelectionMechanic->UMeshTopologySelectionMechanic::GetTopologySelector()->DrawSelection(HighValueGradientVertexSelection, &GradientSelectionRenderer, &RenderCameraState)
1535   Если (GetCtrlToggle())
1537     Вызывает GradientSelectionRenderer.SetPointParameters(FLinearColor::Red, 1.0)
1539   Иначе
1541     Вызывает GradientSelectionRenderer.SetPointParameters(FLinearColor::Green, 1.0)
1544   Вызывает PolygonSelectionMechanic->UMeshTopologySelectionMechanic::GetTopologySelector()->DrawSelection(PolygonSelectionMechanic->GetActiveSelection(), &GradientSelectionRenderer, &RenderCameraState)
1546   Вызывает GradientSelectionRenderer.EndFrame()
```

<a id="sym-133152"></a>

## UDataflowEditorWeightMapPaintTool::UpdateMaterialMode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1551 · function

```
void UDataflowEditorWeightMapPaintTool::UpdateMaterialMode(EMeshEditingMaterialModes MaterialMode)
```

AST · строки 1551–1568

```
1553 Если (MaterialMode == EMeshEditingMaterialModes::VertexColor)
1555   Объявляет — constexpr bool bUseTwoSidedMaterial = true;
1556   Записывает в ActiveOverrideMaterial значение ToolSetupUtil::GetVertexColorMaterial(GetToolManager(), bUseTwoSidedMaterial)
1557   Если (ensure(ActiveOverrideMaterial != nullptr))
1559     Вызывает GetSculptMeshComponent()->SetOverrideRenderMaterial(ActiveOverrideMaterial)
1560     Вызывает ActiveOverrideMaterial->SetScalarParameterValue(TEXT("FlatShading"), (ViewProperties->bFlatShading) ? 1.0f : 0.0f)
1562   Вызывает GetSculptMeshComponent()->SetShadowsEnabled(false)
1564 Иначе
1566   Вызывает UMeshSculptToolBase::UpdateMaterialMode(MaterialMode)
```

<a id="sym-133153"></a>

## UDataflowEditorWeightMapPaintTool::OnTick

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1570 · function

```
void UDataflowEditorWeightMapPaintTool::OnTick(float DeltaTime)
```

AST · строки 1570–1672

```
1572 Вызывает UMeshSculptToolBase::OnTick(DeltaTime)
1573 Вызывает MeshElementsDisplay->OnTick(DeltaTime)
1575 Объявляет — const bool bIsLasso = (FilterProperties->SubToolType == EDataflowEditorWeightMapPaintInteractionType::PolyLasso);
1576 Вызывает PolyLassoMechanic->SetIsEnabled(bIsLasso)
1578 Объявляет — const bool bIsGradient = (FilterProperties->SubToolType == EDataflowEditorWeightMapPaintInteractionType::Gradient);
1579 Вызывает PolygonSelectionMechanic->SetIsEnabled(bIsGradient)
1581 Вызывает check(!(bIsLasso && bIsGradient))
1583 Вызывает ConfigureIndicator(FilterProperties->BrushAreaMode == EMeshVertexPaintBrushAreaType::Volumetric)
1584 Вызывает SetIndicatorVisibility(!bIsLasso && !bIsGradient)
1586 Если (bHavePendingAction)
1588   Вызывает ApplyAction(PendingAction)
1589   Записывает в bHavePendingAction значение false
1590   Записывает в PendingAction значение EDataflowEditorWeightMapPaintToolActions::NoAction
1593 Вызывает SCOPE_CYCLE_COUNTER(WeightMapPaintToolTick)
1596 Если (bUndoUpdatePending)
1599   Вызывает WaitForPendingUndoRedoUpdate()
1602   Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(AccumulatedTriangleROI, EMeshRenderAttributeFlags::VertexColors)
1603   Вызывает GetToolManager()->PostInvalidation()
1606   Записывает в bUndoUpdatePending значение false
1607   Завершает вызов без значения
1611 Объявляет — const bool bShouldPickWeight = bPendingPickWeight && IsStampPending() == false;
1612 Объявляет — const bool bShouldUpdateValueAtBrush = IsInBrushSubMode();
1614 Если (bShouldPickWeight || bShouldUpdateValueAtBrush)
1616   Если (GetSculptMesh()->IsTriangle(GetBrushTriangleID()))
1618     Объявляет — const double HitWeightValue = GetCurrentWeightValueUnderBrush();
1620     Если (bShouldPickWeight)
1622       Записывает в FilterProperties->AttributeValue значение HitWeightValue
1623       Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
1626     Если (bShouldUpdateValueAtBrush)
1628       Записывает в FilterProperties->ValueAtBrush значение HitWeightValue
1631   Записывает в bPendingPickWeight значение false
1634 Объявляет — auto ExecuteStampOperation = [this](int StampIndex, const FRay& StampRay) { SCOPE_CYCLE_COUNTER(WeightMapPaintTool_Tick_ApplyStampBlock); // update sculpt ROI UpdateROI(CurrentStamp); // append updated ROI to modified region (async) FDynamicMesh3* Mesh = GetSculptMesh(); TFuture<void> AccumulateROI = Async(UE::Dataflow::Private::WeightPaintToolAsyncExecTarget, [&]() { UE::Geometry::VertexToTriangleOneRing(Mesh, VertexROI, AccumulatedTriangleROI); }); // apply the stamp bool bWeightsModified = ApplyStamp(); if (bWeightsModified) { SCOPE_CYCLE_COUNTER(WeightMapPaintTool_Tick_UpdateMeshBlock); UpdateVertexColorOverlay(&TriangleROI); DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(TriangleROI, EMeshRenderAttributeFlags::VertexColors); GetToolManager()->PostInvalidation(); } // we don't really need to wait for these to happen to end Tick()... AccumulateROI.Wait(); };
1664 Если (IsInBrushSubMode())
1666   Вызывает ProcessPerTickStamps( [this](const FRay& StampRay) -> bool { return UpdateStampPosition(StampRay); }, ExecuteStampOperation)
```

<a id="sym-133154"></a>

## UDataflowEditorWeightMapPaintTool::OnTick::__anone40ff14c1a02

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1635 · function

```
UDataflowEditorWeightMapPaintTool::OnTick::__anone40ff14c1a02(int StampIndex, const FRay& StampRay)
```

Лямбда AST · строки 1635–1661

```
1634 Захват лямбды — [this]
1636 Вызывает SCOPE_CYCLE_COUNTER(WeightMapPaintTool_Tick_ApplyStampBlock)
1639 Вызывает UpdateROI(CurrentStamp)
1642 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
1643 Объявляет — TFuture<void> AccumulateROI = Async(UE::Dataflow::Private::WeightPaintToolAsyncExecTarget, [&]() { UE::Geometry::VertexToTriangleOneRing(Mesh, VertexROI, AccumulatedTriangleROI); });
1649 Объявляет — bool bWeightsModified = ApplyStamp();
1651 Если (bWeightsModified)
1653   Вызывает SCOPE_CYCLE_COUNTER(WeightMapPaintTool_Tick_UpdateMeshBlock)
1654   Вызывает UpdateVertexColorOverlay(&TriangleROI)
1655   Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(TriangleROI, EMeshRenderAttributeFlags::VertexColors)
1656   Вызывает GetToolManager()->PostInvalidation()
1660 Вызывает AccumulateROI.Wait()
```

<a id="sym-133155"></a>

## UDataflowEditorWeightMapPaintTool::OnTick::__anone40ff14c1a02::__anone40ff14c1b02

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1644 · function

```
UDataflowEditorWeightMapPaintTool::OnTick::__anone40ff14c1a02::__anone40ff14c1b02()
```

Лямбда AST · строки 1644–1646

```
1643 Захват лямбды — [&]
1645 Вызывает UE::Geometry::VertexToTriangleOneRing(Mesh, VertexROI, AccumulatedTriangleROI)
```

<a id="sym-133156"></a>

## UDataflowEditorWeightMapPaintTool::OnTick::__anone40ff14c1c02

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1667 · function

```
bool UDataflowEditorWeightMapPaintTool::OnTick::__anone40ff14c1c02(const FRay& StampRay)
```

Лямбда AST · строки 1667–1669

```
1667 Захват лямбды — [this]
1668 Возвращает UpdateStampPosition(StampRay)
```

<a id="sym-133157"></a>

## UDataflowEditorWeightMapPaintTool::CanAccept

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1674 · function

```
bool UDataflowEditorWeightMapPaintTool::CanAccept() const
```

AST · строки 1674–1677

```
1676 Возвращает bAnyChangeMade || UpdateWeightMapProperties->Name != WeightMapNodeToUpdate->Name
```

<a id="sym-133158"></a>

## UDataflowEditorWeightMapPaintTool::GetColorForWeightValue

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1681 · function

```
FColor UDataflowEditorWeightMapPaintTool::GetColorForWeightValue(double WeightValue)
```

AST · строки 1681–1693

```
1683 Объявляет — FColor MaxColor = LinearColors::White3b();
1684 Объявляет — FColor MinColor = LinearColors::Black3b();
1685 Объявляет — FColor Color;
1686 Объявляет — double ClampedValue = FMath::Clamp(WeightValue, 0.0, 1.0);
1687 Записывает в Color.R значение FMath::LerpStable(MinColor.R, MaxColor.R, ClampedValue)
1688 Записывает в Color.G значение FMath::LerpStable(MinColor.G, MaxColor.G, ClampedValue)
1689 Записывает в Color.B значение FMath::LerpStable(MinColor.B, MaxColor.B, ClampedValue)
1690 Записывает в Color.A значение 1.0
1692 Возвращает Color
```

<a id="sym-133159"></a>

## UDataflowEditorWeightMapPaintTool::FloodFillCurrentWeightAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1695 · function

```
void UDataflowEditorWeightMapPaintTool::FloodFillCurrentWeightAction()
```

AST · строки 1695–1740

```
1697 Если (!ActiveWeightMap)
1699   Завершает вызов без значения
1702 Вызывает BeginChange()
1704 Объявляет — const float SetWeightValue = FilterProperties->AttributeValue;
1705 Объявляет — const FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1706 Вызывает TempROIBuffer.SetNum(0, EAllowShrinking::No)
1707 Перебор — for (int32 VertexIdx : Mesh->VertexIndicesItr())
1709   Вызывает TempROIBuffer.Add(VertexIdx)
1712 Если (bHaveDynamicMeshToWeightConversion)
1714   Перебор — for (int32 VertexIdx : TempROIBuffer)
1716     Перебор — for (const int32 Idx : WeightToDynamicMesh[DynamicMeshToWeight[VertexIdx]])
1718       Вызывает ActiveWeightEditChangeTracker->SaveVertexOneRingTriangles(Idx, true)
1719       Вызывает ActiveWeightMap->SetValue(Idx, &SetWeightValue)
1723 Иначе
1725   Перебор — for (int32 VertexIdx : TempROIBuffer)
1727     Вызывает ActiveWeightEditChangeTracker->SaveVertexOneRingTriangles(VertexIdx, true)
1729   Перебор — for (int32 VertexIdx : TempROIBuffer)
1731     Вызывает ActiveWeightMap->SetValue(VertexIdx, &SetWeightValue)
1736 Вызывает UpdateVertexColorOverlay()
1737 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
1738 Вызывает GetToolManager()->PostInvalidation()
1739 Вызывает EndChange()
```

<a id="sym-133160"></a>

## UDataflowEditorWeightMapPaintTool::ClearAllWeightsAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1742 · function

```
void UDataflowEditorWeightMapPaintTool::ClearAllWeightsAction()
```

AST · строки 1742–1787

```
1744 Если (!ActiveWeightMap)
1746   Завершает вызов без значения
1749 Вызывает BeginChange()
1751 Объявляет — float SetWeightValue = 0.0f;
1752 Объявляет — const FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1753 Вызывает TempROIBuffer.SetNum(0, EAllowShrinking::No)
1754 Перебор — for (int32 VertexIdx : Mesh->VertexIndicesItr())
1756   Вызывает TempROIBuffer.Add(VertexIdx)
1759 Если (bHaveDynamicMeshToWeightConversion)
1761   Перебор — for (int32 VertexIdx : TempROIBuffer)
1763     Перебор — for (const int32 Idx : WeightToDynamicMesh[DynamicMeshToWeight[VertexIdx]])
1765       Вызывает ActiveWeightEditChangeTracker->SaveVertexOneRingTriangles(Idx, true)
1766       Вызывает ActiveWeightMap->SetValue(Idx, &SetWeightValue)
1770 Иначе
1772   Перебор — for (int32 VertexIdx : TempROIBuffer)
1774     Вызывает ActiveWeightEditChangeTracker->SaveVertexOneRingTriangles(VertexIdx, true)
1776   Перебор — for (int32 VertexIdx : TempROIBuffer)
1778     Вызывает ActiveWeightMap->SetValue(VertexIdx, &SetWeightValue)
1783 Вызывает UpdateVertexColorOverlay()
1784 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
1785 Вызывает GetToolManager()->PostInvalidation()
1786 Вызывает EndChange()
```

<a id="sym-133161"></a>

## UDataflowEditorWeightMapPaintTool::InvertCurrentWeightAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1789 · function

```
void UDataflowEditorWeightMapPaintTool::InvertCurrentWeightAction(bool bInvertSurfaceOnly)
```

AST · строки 1789–1843

```
1791 Если (!ActiveWeightMap)
1793   Завершает вызов без значения
1796 Вызывает BeginChange()
1799 Объявляет — const FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
1800 Вызывает TempROIBuffer.SetNum(0, EAllowShrinking::No)
1801 Перебор — for (int32 VertexIdx : Mesh->VertexIndicesItr())
1803   Если (!bInvertSurfaceOnly || Mesh->IsReferencedVertex(VertexIdx))
1805     Вызывает TempROIBuffer.Add(VertexIdx)
1809 Если (bHaveDynamicMeshToWeightConversion)
1811   Перебор — for (int32 VertexIdx : TempROIBuffer)
1813     Перебор — for (const int32 Idx : WeightToDynamicMesh[DynamicMeshToWeight[VertexIdx]])
1815       Вызывает ActiveWeightEditChangeTracker->SaveVertexOneRingTriangles(Idx, true)
1816       Объявляет — float CurrentValue;
1817       Вызывает ActiveWeightMap->GetValue(Idx, &CurrentValue)
1818       Объявляет — float SetWeightValue = 1.f - CurrentValue;
1819       Вызывает ActiveWeightMap->SetValue(Idx, &SetWeightValue)
1823 Иначе
1825   Перебор — for (int32 VertexIdx : TempROIBuffer)
1827     Вызывает ActiveWeightEditChangeTracker->SaveVertexOneRingTriangles(VertexIdx, true)
1829   Перебор — for (int32 VertexIdx : TempROIBuffer)
1831     Объявляет — float CurrentValue;
1832     Вызывает ActiveWeightMap->GetValue(VertexIdx, &CurrentValue)
1833     Объявляет — float SetWeightValue = 1.f - CurrentValue;
1834     Вызывает ActiveWeightMap->SetValue(VertexIdx, &SetWeightValue)
1839 Вызывает UpdateVertexColorOverlay()
1840 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
1841 Вызывает GetToolManager()->PostInvalidation()
1842 Вызывает EndChange()
```

<a id="sym-133162"></a>

## UDataflowEditorWeightMapPaintTool::UpdateSelectedNode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1845 · function

```
void UDataflowEditorWeightMapPaintTool::UpdateSelectedNode()
```

AST с фрагментами · строки 1845–1867

```
1847 Вызывает check(ActiveWeightMap)
1848 Объявляет — TArray<float> CurrentWeights;
1849 Вызывает GetCurrentWeightMap(CurrentWeights)
1851 Вызывает check(WeightMapNodeToUpdate)
1853 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1858 Операция — else { WeightMapNodeToUpdate->ReportVertexWeights(SetupWeights, CurrentWeights, {})
```

<a id="sym-133163"></a>

## UE::DataflowWeightPaintLocals::FDataflowWeightPaintMeshChange::FDataflowWeightPaintMeshChange

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1884 · function

```
UE::DataflowWeightPaintLocals::FDataflowWeightPaintMeshChange::FDataflowWeightPaintMeshChange(UDynamicMeshComponent * DynamicMeshComponentIn,TUniquePtr<FDynamicMeshChange> DynamicMeshChangeIn)
```

AST · строки 1884–1890

```
1885 Инициализирует — : DynamicMeshComponent(DynamicMeshComponentIn) , DynamicMeshChange(MoveTemp(DynamicMeshChangeIn))
1888 Вызывает ensure(DynamicMeshComponentIn)
1889 Вызывает ensure(DynamicMeshChange)
```

<a id="sym-133164"></a>

## UE::DataflowWeightPaintLocals::FDataflowWeightPaintMeshChange::Apply

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1892 · function

```
void UE::DataflowWeightPaintLocals::FDataflowWeightPaintMeshChange::Apply(UObject * Object)
```

AST · строки 1892–1895

```
1894 Вызывает DynamicMeshChange->Apply(DynamicMeshComponent->GetMesh(), false)
```

<a id="sym-133165"></a>

## UE::DataflowWeightPaintLocals::FDataflowWeightPaintMeshChange::Revert

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1897 · function

```
void UE::DataflowWeightPaintLocals::FDataflowWeightPaintMeshChange::Revert(UObject * Object)
```

AST · строки 1897–1900

```
1899 Вызывает DynamicMeshChange->Apply(DynamicMeshComponent->GetMesh(), true)
```

<a id="sym-133166"></a>

## UE::DataflowWeightPaintLocals::FDataflowWeightPaintMeshChange::HasExpired

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1902 · function

```
bool UE::DataflowWeightPaintLocals::FDataflowWeightPaintMeshChange::HasExpired(UObject * Object) const
```

AST · строки 1902–1905

```
1904 Возвращает !(DynamicMeshComponent.IsValid() && DynamicMeshChange)
```

<a id="sym-133167"></a>

## UE::DataflowWeightPaintLocals::FDataflowWeightPaintMeshChange::ToString

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1908 · function

```
FString UE::DataflowWeightPaintLocals::FDataflowWeightPaintMeshChange::ToString() const
```

Возвращает результат TEXT с аргументами "FDataflowWeightPaintMeshChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1908–1911

```
1910 Возвращает TEXT("FDataflowWeightPaintMeshChange")
```

<a id="sym-133168"></a>

## UDataflowEditorWeightMapPaintTool::BeginChange

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1919 · function

```
void UDataflowEditorWeightMapPaintTool::BeginChange()
```

AST · строки 1919–1927

```
1922 Вызывает check(ActiveWeightEditChangeTracker == nullptr)
1924 Записывает в ActiveWeightEditChangeTracker значение MakeUnique<FDynamicMeshChangeTracker>(GetSculptMesh())
1925 Вызывает ActiveWeightEditChangeTracker->BeginChange()
1926 Вызывает LongTransactions.Open(LOCTEXT("WeightPaintChange", "Weight Stroke"), GetToolManager())
```

<a id="sym-133169"></a>

## UDataflowEditorWeightMapPaintTool::EndChange

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1929 · function

```
void UDataflowEditorWeightMapPaintTool::EndChange()
```

AST · строки 1929–1950

```
1931 Вызывает check(ActiveWeightEditChangeTracker)
1933 Записывает в bAnyChangeMade значение true
1935 Объявляет — TUniquePtr<FDynamicMeshChange> EditResult = ActiveWeightEditChangeTracker->EndChange();
1937 Объявляет — TUniquePtr<UE::DataflowWeightPaintLocals::FDataflowWeightPaintMeshChange> DataflowWeightPaintMeshChange = MakeUnique<UE::DataflowWeightPaintLocals::FDataflowWeightPaintMeshChange>(DynamicMeshComponent.Get(), MoveTemp(EditResult));
1939 Записывает в ActiveWeightEditChangeTracker значение nullptr
1941 Объявляет — TUniquePtr<TWrappedToolCommandChange<UE::DataflowWeightPaintLocals::FDataflowWeightPaintMeshChange>> NewChange = MakeUnique<TWrappedToolCommandChange<UE::DataflowWeightPaintLocals::FDataflowWeightPaintMeshChange>>();
1942 Записывает в NewChange->WrappedChange значение MoveTemp(DataflowWeightPaintMeshChange)
1943 Записывает в NewChange->BeforeModify значение [this](bool bRevert) { this->WaitForPendingUndoRedoUpdate(); }
1948 Вызывает GetToolManager()->EmitObjectChange(DynamicMeshComponent, MoveTemp(NewChange), LOCTEXT("WeightPaintChange", "Weight Stroke"))
1949 Вызывает LongTransactions.Close(GetToolManager())
```

<a id="sym-133170"></a>

## UDataflowEditorWeightMapPaintTool::EndChange::__anone40ff14c1d02

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1944 · function

```
UDataflowEditorWeightMapPaintTool::EndChange::__anone40ff14c1d02(bool bRevert)
```

Лямбда AST · строки 1944–1946

```
1943 Захват лямбды — [this]
1945 Вызывает this->WaitForPendingUndoRedoUpdate()
```

<a id="sym-133171"></a>

## UDataflowEditorWeightMapPaintTool::WaitForPendingUndoRedoUpdate

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1953 · function

```
void UDataflowEditorWeightMapPaintTool::WaitForPendingUndoRedoUpdate()
```

AST · строки 1953–1959

```
1955 Если (bUndoUpdatePending)
1957   Записывает в bUndoUpdatePending значение false
```

<a id="sym-133172"></a>

## UDataflowEditorWeightMapPaintTool::OnDynamicMeshComponentChanged

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1961 · function

```
void UDataflowEditorWeightMapPaintTool::OnDynamicMeshComponentChanged(UDynamicMeshComponent * Component,const FMeshVertexChange * Change,bool bRevert)
```

AST · строки 1961–1983

```
1964 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
1967 Если (bUndoUpdatePending)
1970   Вызывает WaitForPendingUndoRedoUpdate()
1973   Вызывает UE::Geometry::VertexToTriangleOneRing(Mesh, Change->Vertices, AccumulatedTriangleROI)
1975 Иначе
1977   Вызывает AccumulatedTriangleROI.Reset()
1978   Вызывает UE::Geometry::VertexToTriangleOneRing(Mesh, Change->Vertices, AccumulatedTriangleROI)
1982 Записывает в bUndoUpdatePending значение true
```

<a id="sym-133173"></a>

## UDataflowEditorWeightMapPaintTool::PrecomputeFilterData

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1986 · function

```
void UDataflowEditorWeightMapPaintTool::PrecomputeFilterData()
```

AST · строки 1986–2011

```
1988 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
1990 Вызывает TriNormals.SetNum(Mesh->MaxTriangleID())
1991 Вызывает ParallelFor(Mesh->MaxTriangleID(), [&](int32 tid) { if (Mesh->IsTriangle(tid)) { TriNormals[tid] = Mesh->GetTriNormal(tid); } })
1999 Объявляет — const FDynamicMeshNormalOverlay* Normals = Mesh->Attributes()->PrimaryNormals();
2000 Объявляет — const FDynamicMeshUVOverlay* UVs = Mesh->Attributes()->PrimaryUV();
2001 Вызывает UVSeamEdges.SetNum(Mesh->MaxEdgeID())
2002 Вызывает NormalSeamEdges.SetNum(Mesh->MaxEdgeID())
2003 Вызывает ParallelFor(Mesh->MaxEdgeID(), [&](int32 eid) { if (Mesh->IsEdge(eid)) { UVSeamEdges[eid] = UVs ? UVs->IsSeamEdge(eid) : false; NormalSeamEdges[eid] = Normals ? Normals->IsSeamEdge(eid) : false; } })
```

<a id="sym-133174"></a>

## UDataflowEditorWeightMapPaintTool::PrecomputeFilterData::__anone40ff14c1e02

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 1992 · function

```
UDataflowEditorWeightMapPaintTool::PrecomputeFilterData::__anone40ff14c1e02(int32 tid)
```

Лямбда AST · строки 1992–1997

```
1991 Захват лямбды — [&]
1993 Если (Mesh->IsTriangle(tid))
1995   Записывает в TriNormals[tid] значение Mesh->GetTriNormal(tid)
```

<a id="sym-133175"></a>

## UDataflowEditorWeightMapPaintTool::PrecomputeFilterData::__anone40ff14c1f02

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 2004 · function

```
UDataflowEditorWeightMapPaintTool::PrecomputeFilterData::__anone40ff14c1f02(int32 eid)
```

Лямбда AST · строки 2004–2010

```
2003 Захват лямбды — [&]
2005 Если (Mesh->IsEdge(eid))
2007   Записывает в UVSeamEdges[eid] значение UVs ? UVs->IsSeamEdge(eid) : false
2008   Записывает в NormalSeamEdges[eid] значение Normals ? Normals->IsSeamEdge(eid) : false
```

<a id="sym-133176"></a>

## UDataflowEditorWeightMapPaintTool::GetCurrentWeightValue

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 2013 · function

```
double UDataflowEditorWeightMapPaintTool::GetCurrentWeightValue(int32 VertexId) const
```

AST · строки 2013–2021

```
2015 Объявляет — float WeightValue = 0.0;
2016 Если (ActiveWeightMap && VertexId != IndexConstants::InvalidID)
2018   Вызывает ActiveWeightMap->GetValue(VertexId, &WeightValue)
2020 Возвращает WeightValue
```

<a id="sym-133177"></a>

## UDataflowEditorWeightMapPaintTool::GetCurrentWeightValueUnderBrush

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 2023 · function

```
double UDataflowEditorWeightMapPaintTool::GetCurrentWeightValueUnderBrush() const
```

AST · строки 2023–2032

```
2025 Объявляет — float WeightValue = 0.0;
2026 Объявляет — int32 VertexID = GetBrushNearestVertex();
2027 Если (ActiveWeightMap && VertexID != IndexConstants::InvalidID)
2029   Вызывает ActiveWeightMap->GetValue(VertexID, &WeightValue)
2031 Возвращает WeightValue
```

<a id="sym-133178"></a>

## UDataflowEditorWeightMapPaintTool::GetBrushNearestVertex

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 2034 · function

```
int32 UDataflowEditorWeightMapPaintTool::GetBrushNearestVertex() const
```

AST · строки 2034–2063

```
2036 Объявляет — int TriangleVertex = 0;
2038 Если (CurrentBaryCentricCoords.X >= CurrentBaryCentricCoords.Y && CurrentBaryCentricCoords.X >= CurrentBaryCentricCoords.Z)
2040   Записывает в TriangleVertex значение 0
2042 Иначе
2044   Если (CurrentBaryCentricCoords.Y >= CurrentBaryCentricCoords.X && CurrentBaryCentricCoords.Y >= CurrentBaryCentricCoords.Z)
2046     Записывает в TriangleVertex значение 1
2048   Иначе
2050     Записывает в TriangleVertex значение 2
2053 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
2055 Объявляет — int32 Tid = GetBrushTriangleID();
2056 Если (Tid == IndexConstants::InvalidID)
2058   Возвращает IndexConstants::InvalidID
2061 Объявляет — FIndex3i Vertices = Mesh->GetTriangle(Tid);
2062 Возвращает Vertices[TriangleVertex]
```

<a id="sym-133179"></a>

## UDataflowEditorWeightMapPaintTool::GetCurrentWeightMap

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 2065 · function

```
void UDataflowEditorWeightMapPaintTool::GetCurrentWeightMap(TArray<float> & OutWeights) const
```

AST · строки 2065–2077

```
2067 Если (ActiveWeightMap)
2069   Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
2070   Объявляет — const int32 NumVertices = Mesh->VertexCount();
2071   Вызывает OutWeights.SetNumUninitialized(NumVertices)
2072   Цикл — for (int32 VertexID = 0; VertexID < NumVertices; ++VertexID)
2074     Вызывает ActiveWeightMap->GetValue(VertexID, &OutWeights[VertexID])
```

<a id="sym-133180"></a>

## UDataflowEditorWeightMapPaintTool::UpdateSubToolType

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 2081 · function

```
void UDataflowEditorWeightMapPaintTool::UpdateSubToolType(EDataflowEditorWeightMapPaintInteractionType NewType)
```

AST · строки 2081–2097

```
2087 Вызывает SetToolPropertySourceEnabled(UMeshSculptToolBase::BrushProperties, false)
2089 Вызывает SetToolPropertySourceEnabled(FilterProperties, true)
2090 Вызывает SetBrushOpPropsVisibility(false)
2092 Если (NewType != EDataflowEditorWeightMapPaintInteractionType::Gradient)
2094   Вызывает LowValueGradientVertexSelection.Clear()
2095   Вызывает HighValueGradientVertexSelection.Clear()
```

<a id="sym-133181"></a>

## UDataflowEditorWeightMapPaintTool::UpdateBrushType

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 2100 · function

```
void UDataflowEditorWeightMapPaintTool::UpdateBrushType(EDataflowEditorWeightMapPaintBrushType BrushType)
```

AST · строки 2100–2111

```
2102 Объявляет — static const FText BaseMessage = LOCTEXT("OnStartTool", "Hold Shift to Erase. [/] and S/D change Size (+Shift to small-step)");
2103 Объявляет — FTextBuilder Builder;
2104 Вызывает Builder.AppendLine(BaseMessage)
2106 Вызывает SetActivePrimaryBrushType((int32)BrushType)
2108 Вызывает SetToolPropertySourceEnabled(GizmoProperties, false)
2110 Вызывает GetToolManager()->DisplayMessage(Builder.ToText(), EToolMessageLevel::UserNotification)
```

<a id="sym-133182"></a>

## UDataflowEditorWeightMapPaintTool::RequestAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 2116 · function

```
void UDataflowEditorWeightMapPaintTool::RequestAction(EDataflowEditorWeightMapPaintToolActions ActionType)
```

AST · строки 2116–2123

```
2118 Если (!bHavePendingAction)
2120   Записывает в PendingAction значение ActionType
2121   Записывает в bHavePendingAction значение true
```

<a id="sym-133183"></a>

## UDataflowEditorWeightMapPaintTool::ApplyAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 2126 · function

```
void UDataflowEditorWeightMapPaintTool::ApplyAction(EDataflowEditorWeightMapPaintToolActions ActionType)
```

AST · строки 2126–2146

```
2128 Выбор ветви — switch (ActionType)
2130   Ветка EDataflowEditorWeightMapPaintToolActions::FloodFillCurrent
2131     Вызывает FloodFillCurrentWeightAction()
2132     Выходит из ближайшего цикла или switch — break;
2134   Ветка EDataflowEditorWeightMapPaintToolActions::ClearAll
2135     Вызывает ClearAllWeightsAction()
2136     Выходит из ближайшего цикла или switch — break;
2138   Ветка EDataflowEditorWeightMapPaintToolActions::InvertCurrent
2139     Вызывает InvertCurrentWeightAction(false)
2140     Выходит из ближайшего цикла или switch — break;
2142   Ветка EDataflowEditorWeightMapPaintToolActions::InvertCurrentSurface
2143     Вызывает InvertCurrentWeightAction(true)
2144     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-133184"></a>

## UDataflowEditorWeightMapPaintTool::UpdateVertexColorOverlay

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 2149 · function

```
void UDataflowEditorWeightMapPaintTool::UpdateVertexColorOverlay(const TSet<int> * TrianglesToUpdate)
```

AST · строки 2149–2187

```
2151 Объявляет — FDynamicMesh3* const Mesh = GetSculptMesh();
2152 Вызывает check(Mesh->HasAttributes())
2153 Вызывает check(Mesh->Attributes()->PrimaryColors())
2154 Вызывает check(ActiveWeightMap)
2156 Объявляет — FDynamicMeshColorOverlay* const ColorOverlay = Mesh->Attributes()->PrimaryColors();
2158 Объявляет — auto SetColorsFromWeights = [&](int TriangleID) { const FIndex3i Tri = Mesh->GetTriangle(TriangleID); const FIndex3i ColorElementTri = ColorOverlay->GetTriangle(TriangleID); for (int TriVertIndex = 0; TriVertIndex < 3; ++TriVertIndex) { float VertexWeight; ActiveWeightMap->GetValue(Tri[TriVertIndex], &VertexWeight); const FVector4f NewColor = FVector4f(VertexWeight, VertexWeight, VertexWeight, 1.0f); ColorOverlay->SetElement(ColorElementTri[TriVertIndex], NewColor); } };
2173 Если (TrianglesToUpdate)
2175   Перебор — for (const int TriangleID : *TrianglesToUpdate)
2177     Вызывает SetColorsFromWeights(TriangleID)
2180 Иначе
2182   Перебор — for (const int TriangleID : Mesh->TriangleIndicesItr())
2184     Вызывает SetColorsFromWeights(TriangleID)
```

<a id="sym-133185"></a>

## UDataflowEditorWeightMapPaintTool::UpdateVertexColorOverlay::__anone40ff14c2002

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 2159 · function

```
UDataflowEditorWeightMapPaintTool::UpdateVertexColorOverlay::__anone40ff14c2002(int TriangleID)
```

Лямбда AST · строки 2159–2171

```
2158 Захват лямбды — [&]
2160 Объявляет — const FIndex3i Tri = Mesh->GetTriangle(TriangleID);
2161 Объявляет — const FIndex3i ColorElementTri = ColorOverlay->GetTriangle(TriangleID);
2163 Цикл — for (int TriVertIndex = 0; TriVertIndex < 3; ++TriVertIndex)
2165   Объявляет — float VertexWeight;
2166   Вызывает ActiveWeightMap->GetValue(Tri[TriVertIndex], &VertexWeight)
2168   Объявляет — const FVector4f NewColor = FVector4f(VertexWeight, VertexWeight, VertexWeight, 1.0f);
2169   Вызывает ColorOverlay->SetElement(ColorElementTri[TriVertIndex], NewColor)
```

<a id="sym-133186"></a>

## UDataflowEditorWeightMapPaintTool::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.cpp, строка 2189 · function

```
void UDataflowEditorWeightMapPaintTool::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 2189–2197

```
2191 Объявляет — UDataflowEditorWeightMapPaintTool* This = CastChecked<UDataflowEditorWeightMapPaintTool>(InThis);
2192 Вызывает Collector.AddReferencedObject(This->PreviewMeshActor)
2193 Вызывает Collector.AddReferencedObject(This->DynamicMeshComponent)
2194 Вызывает Collector.AddReferencedObject(This->MeshElementsDisplay)
2195 Вызывает Collector.AddReferencedObject(This->DataflowEditorContextObject)
2196 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-133187"></a>

## UDataflowEditorWeightMapPaintToolBuilder::SetEditorMode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 67 · prototype

```
UE_API void UDataflowEditorWeightMapPaintToolBuilder::SetEditorMode(UDataflowEditorMode * InMode)
```

[Разбор связанной реализации](symbols-0134.md#sym-133087)

<a id="sym-133188"></a>

## UDataflowEditorWeightMapPaintToolBuilder::GetSupportedConstructionViewModes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 70 · prototype

```
UE_API void UDataflowEditorWeightMapPaintToolBuilder::GetSupportedConstructionViewModes(const UDataflowContextObject & ContextObject,TArray<const UE::Dataflow::IDataflowConstructionViewMode * > & Modes) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133084)

<a id="sym-133189"></a>

## UDataflowEditorWeightMapPaintToolBuilder::CanBuildTool

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 71 · prototype

```
UE_API bool UDataflowEditorWeightMapPaintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133085)

<a id="sym-133190"></a>

## UDataflowEditorWeightMapPaintToolBuilder::CreateNewTool

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 72 · prototype

```
UE_API UMeshSurfacePointTool * UDataflowEditorWeightMapPaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133088)

<a id="sym-133191"></a>

## UDataflowEditorWeightMapPaintToolBuilder::CanSetConstructionViewWireframeActive

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 73 · function

```
bool UDataflowEditorWeightMapPaintToolBuilder::CanSetConstructionViewWireframeActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–73

```
73 Возвращает false
```

<a id="sym-133192"></a>

## UDataflowEditorMeshWeightMapPaintToolActions::Initialize

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 224 · function

```
void UDataflowEditorMeshWeightMapPaintToolActions::Initialize(UDataflowEditorWeightMapPaintTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 224–224

```
224 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-133193"></a>

## UDataflowEditorMeshWeightMapPaintToolActions::PostAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 226 · prototype

```
UE_API void UDataflowEditorMeshWeightMapPaintToolActions::PostAction(EDataflowEditorWeightMapPaintToolActions Action)
```

[Разбор связанной реализации](symbols-0134.md#sym-133089)

<a id="sym-133194"></a>

## UDataflowEditorMeshWeightMapPaintToolActions::ClearAll

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 229 · function

```
void UDataflowEditorMeshWeightMapPaintToolActions::ClearAll()
```

Передаёт управление PostAction с аргументами EDataflowEditorWeightMapPaintToolActions::ClearAll. Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает PostAction(EDataflowEditorWeightMapPaintToolActions::ClearAll)
```

<a id="sym-133195"></a>

## UDataflowEditorMeshWeightMapPaintToolActions::FloodFillCurrent

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 235 · function

```
void UDataflowEditorMeshWeightMapPaintToolActions::FloodFillCurrent()
```

Передаёт управление PostAction с аргументами EDataflowEditorWeightMapPaintToolActions::FloodFillCurrent. Сам вызов записан как отдельная инструкция.

AST · строки 235–238

```
237 Вызывает PostAction(EDataflowEditorWeightMapPaintToolActions::FloodFillCurrent)
```

<a id="sym-133196"></a>

## UDataflowEditorMeshWeightMapPaintToolActions::InvertCurrent

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 242 · function

```
void UDataflowEditorMeshWeightMapPaintToolActions::InvertCurrent()
```

Передаёт управление PostAction с аргументами EDataflowEditorWeightMapPaintToolActions::InvertCurrent. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает PostAction(EDataflowEditorWeightMapPaintToolActions::InvertCurrent)
```

<a id="sym-133197"></a>

## UDataflowEditorMeshWeightMapPaintToolActions::InvertCurrentSurface

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 249 · function

```
void UDataflowEditorMeshWeightMapPaintToolActions::InvertCurrentSurface()
```

Передаёт управление PostAction с аргументами EDataflowEditorWeightMapPaintToolActions::InvertCurrentSurface. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает PostAction(EDataflowEditorWeightMapPaintToolActions::InvertCurrentSurface)
```

<a id="sym-133198"></a>

## UDataflowEditorUpdateWeightMapProperties::PostEditChangeProperty

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 267 · prototype

```
UE_API void UDataflowEditorUpdateWeightMapProperties::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0134.md#sym-133090)

<a id="sym-133199"></a>

## UDataflowEditorWeightMapPaintTool::RegisterActions

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 279 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0134.md#sym-133110)

<a id="sym-133200"></a>

## UDataflowEditorWeightMapPaintTool::Setup

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 281 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::Setup()
```

[Разбор связанной реализации](symbols-0134.md#sym-133094)

<a id="sym-133201"></a>

## UDataflowEditorWeightMapPaintTool::Shutdown

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 282 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0134.md#sym-133108)

<a id="sym-133202"></a>

## UDataflowEditorWeightMapPaintTool::DrawHUD

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 283 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0134.md#sym-133150)

<a id="sym-133203"></a>

## UDataflowEditorWeightMapPaintTool::Render

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 284 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0134.md#sym-133151)

<a id="sym-133204"></a>

## UDataflowEditorWeightMapPaintTool::UpdateMaterialMode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 285 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::UpdateMaterialMode(EMeshEditingMaterialModes MaterialMode)
```

[Разбор связанной реализации](symbols-0134.md#sym-133152)

<a id="sym-133205"></a>

## UDataflowEditorWeightMapPaintTool::OnTick

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 286 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0134.md#sym-133153)

<a id="sym-133206"></a>

## UDataflowEditorWeightMapPaintTool::HasCancel

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 288 · function

```
bool UDataflowEditorWeightMapPaintTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 288–288

```
288 Возвращает true
```

<a id="sym-133207"></a>

## UDataflowEditorWeightMapPaintTool::HasAccept

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 289 · function

```
bool UDataflowEditorWeightMapPaintTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 289–289

```
289 Возвращает true
```

<a id="sym-133208"></a>

## UDataflowEditorWeightMapPaintTool::CanAccept

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 290 · prototype

```
UE_API bool UDataflowEditorWeightMapPaintTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133157)

<a id="sym-133209"></a>

## UDataflowEditorWeightMapPaintTool::OnUpdateHover

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 292 · prototype

```
UE_API bool UDataflowEditorWeightMapPaintTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0134.md#sym-133149)

<a id="sym-133210"></a>

## UDataflowEditorWeightMapPaintTool::OnPropertyModified

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 294 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0134.md#sym-133113)

<a id="sym-133211"></a>

## UDataflowEditorWeightMapPaintTool::IsInBrushSubMode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 296 · prototype

```
UE_API bool UDataflowEditorWeightMapPaintTool::IsInBrushSubMode() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133118)

<a id="sym-133212"></a>

## UDataflowEditorWeightMapPaintTool::CommitResult

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 298 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::CommitResult(UBaseDynamicMeshComponent * Component,bool bModifiedTopology)
```

[Разбор связанной реализации](symbols-0134.md#sym-133109)

<a id="sym-133213"></a>

## UDataflowEditorWeightMapPaintTool::SetDataflowEditorContextObject

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 300 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::SetDataflowEditorContextObject(TObjectPtr<UDataflowContextObject> InDataflowEditorContextObject)
```

[Разбор связанной реализации](symbols-0134.md#sym-133107)

<a id="sym-133214"></a>

## UDataflowEditorWeightMapPaintTool::SetEditorMode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 301 · function

```
void UDataflowEditorWeightMapPaintTool::SetEditorMode(UDataflowEditorMode * InMode)
```

Выполняет присваивание Mode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–301

```
301 Записывает в Mode значение InMode
```

<a id="sym-133215"></a>

## UDataflowEditorWeightMapPaintTool::SetupBrushEditBehaviorSetup

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 303 · prototype

```
void UDataflowEditorWeightMapPaintTool::SetupBrushEditBehaviorSetup(ULocalTwoAxisPropertyEditInputBehavior & OutBehavior)
```

[Разбор связанной реализации](symbols-0134.md#sym-133091)

<a id="sym-133216"></a>

## UDataflowEditorWeightMapPaintTool::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 307 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0134.md#sym-133186)

<a id="sym-133217"></a>

## UDataflowEditorWeightMapPaintTool::FloodFillCurrentWeightAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 328 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::FloodFillCurrentWeightAction()
```

[Разбор связанной реализации](symbols-0134.md#sym-133159)

<a id="sym-133218"></a>

## UDataflowEditorWeightMapPaintTool::ClearAllWeightsAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 329 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::ClearAllWeightsAction()
```

[Разбор связанной реализации](symbols-0134.md#sym-133160)

<a id="sym-133219"></a>

## UDataflowEditorWeightMapPaintTool::InvertCurrentWeightAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 330 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::InvertCurrentWeightAction(bool bInvertSurfaceOnly=true)
```

[Разбор связанной реализации](symbols-0134.md#sym-133161)

<a id="sym-133220"></a>

## UDataflowEditorWeightMapPaintTool::SetVerticesToWeightMap

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 332 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::SetVerticesToWeightMap(const TSet<int32> & Vertices,double WeightValue,bool bIsErase)
```

[Разбор связанной реализации](symbols-0134.md#sym-133139)

<a id="sym-133221"></a>

## UDataflowEditorWeightMapPaintTool::HaveVisibilityFilter

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 334 · prototype

```
UE_API bool UDataflowEditorWeightMapPaintTool::HaveVisibilityFilter() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133140)

<a id="sym-133222"></a>

## UDataflowEditorWeightMapPaintTool::ApplyVisibilityFilter

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 335 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::ApplyVisibilityFilter(const TArray<int32> & Vertices,TArray<int32> & VisibleVertices)
```

[Разбор связанной реализации](symbols-0134.md#sym-133142)

<a id="sym-133223"></a>

## UDataflowEditorWeightMapPaintTool::ApplyVisibilityFilter

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 336 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::ApplyVisibilityFilter(TSet<int32> & Triangles,TArray<int32> & ROIBuffer,TArray<int32> & OutputBuffer)
```

[Разбор связанной реализации](symbols-0134.md#sym-133141)

<a id="sym-133224"></a>

## UDataflowEditorWeightMapPaintTool::IncreaseBrushRadiusAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 339 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::IncreaseBrushRadiusAction()
```

[Разбор связанной реализации](symbols-0134.md#sym-133114)

Комментарий исходника

```
we override these so we can update the separate BrushSize property added for this tool
```

<a id="sym-133225"></a>

## UDataflowEditorWeightMapPaintTool::DecreaseBrushRadiusAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 340 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::DecreaseBrushRadiusAction()
```

[Разбор связанной реализации](symbols-0134.md#sym-133115)

<a id="sym-133226"></a>

## UDataflowEditorWeightMapPaintTool::IncreaseBrushRadiusSmallStepAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 341 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::IncreaseBrushRadiusSmallStepAction()
```

[Разбор связанной реализации](symbols-0134.md#sym-133116)

<a id="sym-133227"></a>

## UDataflowEditorWeightMapPaintTool::DecreaseBrushRadiusSmallStepAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 342 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::DecreaseBrushRadiusSmallStepAction()
```

[Разбор связанной реализации](symbols-0134.md#sym-133117)

<a id="sym-133228"></a>

## UDataflowEditorWeightMapPaintTool::GetSculptMeshComponent

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 346 · function

```
UBaseDynamicMeshComponent * UDataflowEditorWeightMapPaintTool::GetSculptMeshComponent()
```

AST · строки 346–346

```
346 Возвращает DynamicMeshComponent
```

<a id="sym-133229"></a>

## UDataflowEditorWeightMapPaintTool::GetBaseMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 347 · function

```
FDynamicMesh3 * UDataflowEditorWeightMapPaintTool::GetBaseMesh()
```

AST · строки 347–347

```
347 Вызывает check(false)
347 Возвращает nullptr
```

<a id="sym-133230"></a>

## UDataflowEditorWeightMapPaintTool::GetBaseMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 348 · function

```
const FDynamicMesh3 * UDataflowEditorWeightMapPaintTool::GetBaseMesh() const
```

AST · строки 348–348

```
348 Вызывает check(false)
348 Возвращает nullptr
```

<a id="sym-133231"></a>

## UDataflowEditorWeightMapPaintTool::FindHitSculptMeshTriangleConst

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 350 · prototype

```
UE_API int32 UDataflowEditorWeightMapPaintTool::FindHitSculptMeshTriangleConst(const FRay3d & LocalRay) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133144)

<a id="sym-133232"></a>

## UDataflowEditorWeightMapPaintTool::FindHitTargetMeshTriangleConst

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 351 · prototype

```
UE_API int32 UDataflowEditorWeightMapPaintTool::FindHitTargetMeshTriangleConst(const FRay3d & LocalRay) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133146)

<a id="sym-133233"></a>

## UDataflowEditorWeightMapPaintTool::UpdateHitSculptMeshTriangle

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 352 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::UpdateHitSculptMeshTriangle(int32 TriangleID,const FRay3d & LocalRay)
```

[Разбор связанной реализации](symbols-0134.md#sym-133147)

<a id="sym-133234"></a>

## UDataflowEditorWeightMapPaintTool::OnBeginStroke

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 354 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::OnBeginStroke(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0134.md#sym-133119)

<a id="sym-133235"></a>

## UDataflowEditorWeightMapPaintTool::OnEndStroke

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 355 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::OnEndStroke()
```

[Разбор связанной реализации](symbols-0134.md#sym-133120)

<a id="sym-133236"></a>

## UDataflowEditorWeightMapPaintTool::GetActiveBrushOp

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 357 · prototype

```
UE_API TUniquePtr<FMeshSculptBrushOp> & UDataflowEditorWeightMapPaintTool::GetActiveBrushOp()
```

[Разбор связанной реализации](symbols-0134.md#sym-133112)

<a id="sym-133237"></a>

## UDataflowEditorWeightMapPaintTool::SharesBrushPropertiesChanges

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 359 · function

```
bool UDataflowEditorWeightMapPaintTool::SharesBrushPropertiesChanges() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 359–359

```
359 Возвращает false
```

<a id="sym-133238"></a>

## UDataflowEditorWeightMapPaintTool::RequestAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 369 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::RequestAction(EDataflowEditorWeightMapPaintToolActions ActionType)
```

[Разбор связанной реализации](symbols-0134.md#sym-133182)

<a id="sym-133239"></a>

## UDataflowEditorWeightMapPaintTool::ApplyAction

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 380 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::ApplyAction(EDataflowEditorWeightMapPaintToolActions ActionType)
```

[Разбор связанной реализации](symbols-0134.md#sym-133183)

<a id="sym-133240"></a>

## UDataflowEditorWeightMapPaintTool::OnPolyLassoFinished

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 392 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::OnPolyLassoFinished(const FCameraPolyLasso & Lasso,bool bCanceled)
```

[Разбор связанной реализации](symbols-0134.md#sym-133134)

<a id="sym-133241"></a>

## UDataflowEditorWeightMapPaintTool::ComputeGradient

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 410 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::ComputeGradient()
```

[Разбор связанной реализации](symbols-0134.md#sym-133137)

<a id="sym-133242"></a>

## UDataflowEditorWeightMapPaintTool::OnSelectionModified

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 411 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::OnSelectionModified()
```

[Разбор связанной реализации](symbols-0134.md#sym-133138)

<a id="sym-133243"></a>

## UDataflowEditorWeightMapPaintTool::OnDynamicMeshComponentChanged

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 432 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::OnDynamicMeshComponentChanged(UDynamicMeshComponent * Component,const FMeshVertexChange * Change,bool bRevert)
```

[Разбор связанной реализации](symbols-0134.md#sym-133172)

Комментарий исходника

```
realtime visualization
```

<a id="sym-133244"></a>

## UDataflowEditorWeightMapPaintTool::GetCurrentWeightValue

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 436 · prototype

```
UE_API double UDataflowEditorWeightMapPaintTool::GetCurrentWeightValue(int32 VertexId) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133176)

<a id="sym-133245"></a>

## UDataflowEditorWeightMapPaintTool::GetCurrentWeightValueUnderBrush

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 437 · prototype

```
UE_API double UDataflowEditorWeightMapPaintTool::GetCurrentWeightValueUnderBrush() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133177)

<a id="sym-133246"></a>

## UDataflowEditorWeightMapPaintTool::GetBrushNearestVertex

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 439 · prototype

```
UE_API int32 UDataflowEditorWeightMapPaintTool::GetBrushNearestVertex() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133178)

<a id="sym-133247"></a>

## UDataflowEditorWeightMapPaintTool::GetCurrentWeightMap

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 441 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::GetCurrentWeightMap(TArray<float> & OutWeights) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133179)

<a id="sym-133248"></a>

## UDataflowEditorWeightMapPaintTool::UpdateSubToolType

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 443 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::UpdateSubToolType(EDataflowEditorWeightMapPaintInteractionType NewType)
```

[Разбор связанной реализации](symbols-0134.md#sym-133180)

<a id="sym-133249"></a>

## UDataflowEditorWeightMapPaintTool::UpdateBrushType

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 445 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::UpdateBrushType(EDataflowEditorWeightMapPaintBrushType BrushType)
```

[Разбор связанной реализации](symbols-0134.md#sym-133181)

<a id="sym-133250"></a>

## UDataflowEditorWeightMapPaintTool::WaitForPendingUndoRedoUpdate

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 450 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::WaitForPendingUndoRedoUpdate()
```

[Разбор связанной реализации](symbols-0134.md#sym-133171)

<a id="sym-133251"></a>

## UDataflowEditorWeightMapPaintTool::UpdateROI

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 457 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::UpdateROI(const FSculptBrushStamp & CurrentStamp)
```

[Разбор связанной реализации](symbols-0134.md#sym-133121)

<a id="sym-133252"></a>

## UDataflowEditorWeightMapPaintTool::UpdateStampPosition

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 461 · prototype

```
UE_API bool UDataflowEditorWeightMapPaintTool::UpdateStampPosition(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0134.md#sym-133126)

<a id="sym-133253"></a>

## UDataflowEditorWeightMapPaintTool::ApplyStamp

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 462 · prototype

```
UE_API bool UDataflowEditorWeightMapPaintTool::ApplyStamp()
```

[Разбор связанной реализации](symbols-0134.md#sym-133127)

<a id="sym-133254"></a>

## UDataflowEditorWeightMapPaintTool::UpdateBrushPosition

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 466 · prototype

```
UE_API bool UDataflowEditorWeightMapPaintTool::UpdateBrushPosition(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0134.md#sym-133148)

<a id="sym-133255"></a>

## UDataflowEditorWeightMapPaintTool::GetInEraseStroke

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 468 · function

```
bool UDataflowEditorWeightMapPaintTool::GetInEraseStroke()
```

Возвращает результат GetInSmoothingStroke без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–472

```
471 Возвращает GetInSmoothingStroke()
```

<a id="sym-133256"></a>

## UDataflowEditorWeightMapPaintTool::SyncMeshWithWeightBuffer

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 479 · prototype

```
UE_API bool UDataflowEditorWeightMapPaintTool::SyncMeshWithWeightBuffer(FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-0134.md#sym-133128)

<a id="sym-133257"></a>

## UDataflowEditorWeightMapPaintTool::SyncWeightBufferWithMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 480 · prototype

```
UE_API bool UDataflowEditorWeightMapPaintTool::SyncWeightBufferWithMesh(const FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-0134.md#sym-133129)

<a id="sym-133258"></a>

## UDataflowEditorWeightMapPaintTool::BeginChange

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 483 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::BeginChange()
```

[Разбор связанной реализации](symbols-0134.md#sym-133168)

<a id="sym-133259"></a>

## UDataflowEditorWeightMapPaintTool::EndChange

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 484 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::EndChange()
```

[Разбор связанной реализации](symbols-0134.md#sym-133169)

<a id="sym-133260"></a>

## UDataflowEditorWeightMapPaintTool::GetColorForWeightValue

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 486 · prototype

```
UE_API FColor UDataflowEditorWeightMapPaintTool::GetColorForWeightValue(double WeightValue)
```

[Разбор связанной реализации](symbols-0134.md#sym-133158)

<a id="sym-133261"></a>

## UDataflowEditorWeightMapPaintTool::PrecomputeFilterData

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 491 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::PrecomputeFilterData()
```

[Разбор связанной реализации](symbols-0134.md#sym-133173)

<a id="sym-133262"></a>

## UDataflowEditorWeightMapPaintTool::ShowWorkPlane

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 502 · function

```
bool UDataflowEditorWeightMapPaintTool::ShowWorkPlane() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 502–502

```
502 Возвращает false
```

<a id="sym-133263"></a>

## UDataflowEditorWeightMapPaintTool::UpdateSelectedNode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 512 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::UpdateSelectedNode()
```

[Разбор связанной реализации](symbols-0134.md#sym-133162)

<a id="sym-133264"></a>

## UDataflowEditorWeightMapPaintTool::UpdateVertexColorOverlay

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowEditorWeightMapPaintTool.h, строка 514 · prototype

```
UE_API void UDataflowEditorWeightMapPaintTool::UpdateVertexColorOverlay(const TSet<int> * TrianglesToUpdate=nullptr)
```

[Разбор связанной реализации](symbols-0134.md#sym-133184)

<a id="sym-133265"></a>

## UDataflowGizmoModeSource::GetGizmoMode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowGizmoModeSource.h, строка 23 · function

```
EGizmoTransformMode UDataflowGizmoModeSource::GetGizmoMode() const
```

AST · строки 23–26

```
25 Возвращает FixedMode
```

<a id="sym-133266"></a>

## UDataflowGizmoModeSource::GetGizmoAxisToDraw

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowGizmoModeSource.h, строка 28 · function

```
EAxisList::Type UDataflowGizmoModeSource::GetGizmoAxisToDraw(EGizmoTransformMode InGizmoMode) const
```

AST · строки 28–31

```
30 Возвращает InGizmoMode == FixedMode ? EAxisList::All : EAxisList::None
```

<a id="sym-133267"></a>

## UDataflowGizmoModeSource::GetGizmoCoordSystemSpace

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowGizmoModeSource.h, строка 33 · function

```
EToolContextCoordinateSystem UDataflowGizmoModeSource::GetGizmoCoordSystemSpace() const
```

AST · строки 33–36

```
35 Возвращает EToolContextCoordinateSystem::Local
```

<a id="sym-133268"></a>

## UDataflowGizmoModeSource::GetGizmoScale

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowGizmoModeSource.h, строка 38 · function

```
float UDataflowGizmoModeSource::GetGizmoScale() const
```

AST · строки 38–41

```
40 Возвращает 1.0f
```

<a id="sym-133269"></a>

## UDataflowGizmoModeSource::GetVisible

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowGizmoModeSource.h, строка 43 · function

```
bool UDataflowGizmoModeSource::GetVisible(const EViewportContext InViewportContext=EViewportContext::Focused) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-133270"></a>

## UDataflowGizmoModeSource::CanInteract

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowGizmoModeSource.h, строка 48 · function

```
bool UDataflowGizmoModeSource::CanInteract(const EViewportContext InViewportContext=EViewportContext::Focused) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–51

```
50 Возвращает true
```

<a id="sym-133271"></a>

## UDataflowGizmoModeSource::GetScaleType

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowGizmoModeSource.h, строка 53 · function

```
EGizmoTransformScaleType UDataflowGizmoModeSource::GetScaleType() const
```

AST · строки 53–56

```
55 Возвращает EGizmoTransformScaleType::Default
```

<a id="sym-133272"></a>

## UDataflowGizmoModeSource::GetRotationContext

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowGizmoModeSource.h, строка 58 · function

```
const FRotationContext & UDataflowGizmoModeSource::GetRotationContext() const
```

Границы Ctags · строки 58–62

```
60 Объявляет — static const FRotationContext DefaultContext;
61 Возвращает DefaultContext
```

<a id="sym-133273"></a>

## UDataflowSelectionToolNodeDataProvider::BindToNode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 25 · function

```
void UDataflowSelectionToolNodeDataProvider::BindToNode(FDataflowSelectionToolNode & InNode,UE::Dataflow::FContext & Context)
```

AST · строки 25–29

```
27 Записывает в WeakNode значение StaticCastWeakPtr<FDataflowSelectionToolNode>(InNode.AsWeak())
28 Вызывает InNode.LoadData(Context, NodeData)
```

<a id="sym-133274"></a>

## UDataflowSelectionToolNodeDataProvider::Init

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 31 · function

```
void UDataflowSelectionToolNodeDataProvider::Init(const UE::Geometry::FDynamicMesh3 & Mesh)
```

Передаёт управление MeshMapping.Init с аргументами Mesh. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает MeshMapping.Init(Mesh)
```

<a id="sym-133275"></a>

## UDataflowSelectionToolNodeDataProvider::Shutdown

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 36 · function

```
void UDataflowSelectionToolNodeDataProvider::Shutdown()
```

Передаёт управление MeshMapping.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает MeshMapping.Reset()
```

<a id="sym-133276"></a>

## UDataflowSelectionToolNodeDataProvider::GetVertexSelection

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 41 · function

```
void UDataflowSelectionToolNodeDataProvider::GetVertexSelection(TSet<int32> & OutSelection) const
```

AST · строки 41–47

```
43 Объявляет — using namespace UE::Dataflow;
44 Объявляет — TSet<int32> SelectedVertices;
45 Вызывает NodeData.GetSelectedVertices(SelectedVertices)
46 Вызывает MeshMapping.RemapVertices(SelectedVertices, OutSelection, FDynamicMeshMapping::ERemapDirection::SourceToDynamicMesh)
```

<a id="sym-133277"></a>

## UDataflowSelectionToolNodeDataProvider::SetVertexSelection

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 49 · function

```
void UDataflowSelectionToolNodeDataProvider::SetVertexSelection(const TSet<int32> & InSelection)
```

AST · строки 49–69

```
51 Объявляет — using namespace UE::Dataflow;
52 Если (TSharedPtr<FDataflowSelectionToolNode> Node = WeakNode.Pin())
54   Объявляет — TSet<int32> SourceVerticesToSelect;
55   Вызывает MeshMapping.RemapVertices(InSelection, SourceVerticesToSelect, FDynamicMeshMapping::ERemapDirection::DynamicMeshToSource)
56   Объявляет — const TArray<int32>& MappedSourceVertices = MeshMapping.GetMappedSourceVertices();
57   Если (MappedSourceVertices.IsEmpty())
59     Вызывает NodeData.DeselectAllVertices()
61   Иначе
63     Вызывает NodeData.DeselectVertices(MeshMapping.GetMappedSourceVertices())
65   Вызывает NodeData.SelectVertices(SourceVerticesToSelect)
67   Вызывает Node->SaveData(NodeData)
```

<a id="sym-133278"></a>

## UDataflowMeshSelectionToolBuilder::GetSupportedConstructionViewModes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 80 · function

```
void UDataflowMeshSelectionToolBuilder::GetSupportedConstructionViewModes(const UDataflowContextObject & ContextObject,TArray<const UE::Dataflow::IDataflowConstructionViewMode * > & Modes) const
```

AST · строки 80–101

```
83 Объявляет — static const FName DataflowConstruction3DViewModeName = TEXT("3DView");
84 Объявляет — static const FName Cloth3DSimView = TEXT("Cloth3DSimView");
85 Объявляет — static const FName ClothRenderView = TEXT("ClothRenderView");
87 Объявляет — TArray<FName> ViewModeNames;
89 Вызывает ViewModeNames.Add(DataflowConstruction3DViewModeName)
90 Вызывает ViewModeNames.Add(Cloth3DSimView)
91 Вызывает ViewModeNames.Add(ClothRenderView)
93 Объявляет — const UE::Dataflow::FRenderingViewModeFactory& Factory = UE::Dataflow::FRenderingViewModeFactory::GetInstance();
94 Перебор — for (FName ViewModeName : ViewModeNames)
96   Если (const UE::Dataflow::IDataflowConstructionViewMode* ViewMode = Factory.GetViewMode(ViewModeName))
98     Вызывает Modes.Add(ViewMode)
```

<a id="sym-133279"></a>

## UDataflowMeshSelectionToolBuilder::CanSceneStateChange

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 103 · function

```
bool UDataflowMeshSelectionToolBuilder::CanSceneStateChange(const UInteractiveTool * ActiveTool,const FToolBuilderState & SceneState) const
```

AST · строки 103–106

```
105 Возвращает ActiveTool->IsA<UDataflowMeshSelectionTool>()
```

<a id="sym-133280"></a>

## UDataflowMeshSelectionToolBuilder::SceneStateChanged

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 108 · function

```
void UDataflowMeshSelectionToolBuilder::SceneStateChanged(UInteractiveTool * ActiveTool,const FToolBuilderState & SceneState)
```

AST · строки 108–140

```
110 Вызывает check(CanSceneStateChange(ActiveTool, SceneState))
112 Если (UDataflowMeshSelectionTool* const SelectionTool = Cast<UDataflowMeshSelectionTool>(ActiveTool))
114   Объявляет — UToolTarget* const Target = SceneState.TargetManager->BuildFirstSelectedTargetable(SceneState, GetTargetRequirements());
115   Вызывает check(Target)
116   Вызывает check(Target->IsValid())
117   Вызывает SelectionTool->SetTarget(Target)
118   Вызывает check(SelectionTool->GetTargetWorld() == SceneState.World)
119   Если (UDataflowSelectionToolNodeDataProvider* DataProvider = NewObject<UDataflowSelectionToolNodeDataProvider>(SelectionTool))
121     Если (UDataflowBaseContent* ContextObject = SceneState.ToolManager->GetContextObjectStore()->FindContext<UDataflowBaseContent>())
123       Если (FDataflowSelectionToolNode* Node = ContextObject->GetSelectedNodeOfType<FDataflowSelectionToolNode>())
125         Если (TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = ContextObject->GetDataflowContext())
127           Вызывает DataProvider->BindToNode(*Node, *DataflowContext)
128           Записывает в SelectionTool->DataProvider значение DataProvider
133   Вызывает SelectionTool->NotifyTargetChanged()
136   Вызывает PostBuildTool(ActiveTool, SceneState)
137   Вызывает PostSetupTool(ActiveTool, SceneState)
```

<a id="sym-133281"></a>

## UDataflowMeshSelectionToolBuilder::GetTargetRequirements

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 142 · function

```
const FToolTargetTypeRequirements & UDataflowMeshSelectionToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 142–146

```
144 Объявляет — static FToolTargetTypeRequirements TypeRequirements(UPrimitiveComponentBackedTarget::StaticClass());
145 Возвращает TypeRequirements
```

<a id="sym-133282"></a>

## UDataflowMeshSelectionToolBuilder::CanBuildTool

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 148 · function

```
bool UDataflowMeshSelectionToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 148–162

```
150 Если (SceneState.SelectedComponents.Num() == 1)
152   Объявляет — const bool bIsADynamicMesh = SceneState.SelectedComponents[0]->IsA<UDynamicMeshComponent>();
153   Возвращает bIsADynamicMesh
155 Возвращает false
```

<a id="sym-133283"></a>

## UDataflowMeshSelectionToolBuilder::BuildTool

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 164 · function

```
UInteractiveTool * UDataflowMeshSelectionToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 164–197

```
166 Объявляет — UDataflowMeshSelectionTool* const SelectionTool = NewObject<UDataflowMeshSelectionTool>(SceneState.ToolManager);
168 Объявляет — UToolTarget* const Target = SceneState.TargetManager->BuildFirstSelectedTargetable(SceneState, GetTargetRequirements());
169 Вызывает SelectionTool->SetTarget(Target)
170 Вызывает SelectionTool->SetWorld(SceneState.World)
172 Если (UDataflowSelectionToolNodeDataProvider* DataProvider = NewObject<UDataflowSelectionToolNodeDataProvider>(SelectionTool))
174   Если (UDataflowBaseContent* ContextObject = SceneState.ToolManager->GetContextObjectStore()->FindContext<UDataflowBaseContent>())
176     Если (FDataflowSelectionToolNode* Node = ContextObject->GetSelectedNodeOfType<FDataflowSelectionToolNode>())
178       Если (TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = ContextObject->GetDataflowContext())
180         Вызывает DataProvider->BindToNode(*Node, *DataflowContext)
181         Записывает в SelectionTool->DataProvider значение DataProvider
196 Возвращает SelectionTool
```

<a id="sym-133284"></a>

## UDataflowMeshSelectionTool::InitializeSculptMeshFromTarget

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 201 · function

```
void UDataflowMeshSelectionTool::InitializeSculptMeshFromTarget()
```

AST · строки 201–250

```
203 Объявляет — using namespace UE::Geometry;
206 Если (PreviewMesh)
208   Вызывает PreviewMesh->Disconnect()
211 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this, TEXT("PreviewMesh"))
212 Если (!PreviewMesh)
214   Завершает вызов без значения
217 Вызывает PreviewMesh->CreateInWorld(GetTargetWorld(), FTransform::Identity)
218 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewMesh, Target)
221 Записывает в PreviewMesh->bBuildSpatialDataStructure значение true
224 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
225 Вызывает PreviewMesh->SetMaterials(MaterialSet.Materials)
229 Объявляет — UMaterialInterface* Material = LoadObject<UMaterialInterface>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/SculptMaterial"));
230 Если (Material != nullptr)
232   Если (UMaterialInstanceDynamic* MatInstance = UMaterialInstanceDynamic::Create(Material, GetToolManager()))
234     Вызывает MatInstance->SetVectorParameterValue(TEXT("Color"), FLinearColor::Yellow)
235     Вызывает PreviewMesh->SetSecondaryRenderMaterial(MatInstance)
239 Вызывает PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
240 Вызывает PreviewMesh->UpdatePreview(UE::ToolTarget::GetDynamicMeshCopy(Target))
241 Вызывает PreviewMesh->SetVisible(true)
244 Вызывает UE::ToolTarget::HideSourceObject(Target)
246 Если (DataProvider && PreviewMesh->GetMesh())
248   Вызывает DataProvider->Init(*PreviewMesh->GetMesh())
```

<a id="sym-133285"></a>

## UDataflowMeshSelectionTool::InitializeMeshSelector

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 252 · function

```
void UDataflowMeshSelectionTool::InitializeMeshSelector()
```

AST · строки 252–306

```
255 Записывает в MeshSelector значение NewObject<UToolMeshSelector>(this)
256 Если (MeshSelector)
258   Объявляет — auto OnSelectionChangedLambda = [this]() { OnSelectionModified(); };
259   Вызывает MeshSelector->InitialSetup(TargetWorld.Get(), this, OnSelectionChangedLambda)
260   Вызывает MeshSelector->SetMesh(PreviewMesh, FTransform::Identity)
261   Вызывает MeshSelector->SetComponentSelectionMode(EComponentSelectionMode::Vertices)
262   Вызывает MeshSelector->SetSelectionTool(EMeshSelectorTool::Marquee)
263   Вызывает MeshSelector->SetIsEnabled(true)
265   Если (UPolygonSelectionMechanic* SelectionMechanic = MeshSelector->GetSelectionMechanic())
267     Вызывает SelectionMechanic->SetSelectionDragToolUpdateType(ESelectionDragToolUpdateType::OnTickAndRelease)
268     Если (SelectionMechanic->Properties)
270       Вызывает SelectionMechanic->Properties->RestoreProperties(this)
271       Записывает в SelectionMechanic->Properties->bCanSelectEdges значение false
272       Записывает в SelectionMechanic->Properties->bSelectVertices значение true
273       Записывает в SelectionMechanic->Properties->bSelectFaces значение false
274       Записывает в SelectionMechanic->Properties->bDisplaySelectionDragToolsControls значение true
275       Записывает в SelectionMechanic->Properties->bDisplayPolygroupReliantControls значение false
276       Вызывает AddToolPropertySource(SelectionMechanic->Properties)
279       Вызывает SelectionMechanic->Properties->WatchProperty(SelectionMechanic->Properties->bSelectVertices, [this, SelectionMechanic = SelectionMechanic](bool bSelectVertices) { if (bSelectVertices && SelectionMechanic->Properties) { if (SelectionMechanic->Properties->bSelectFaces == true) { SelectionMechanic->Properties->bSelectFaces = false; SelectionMechanic->SetShowSelectableCorners(true); SelectionMechanic->SetShowEdges(false); ConvertFaceToVertexSelection(); } } })
291       Вызывает SelectionMechanic->Properties->WatchProperty(SelectionMechanic->Properties->bSelectFaces, [this, SelectionMechanic = SelectionMechanic](bool bSelectFaces) { if (bSelectFaces && SelectionMechanic->Properties) { if (SelectionMechanic->Properties->bSelectVertices == true) { SelectionMechanic->Properties->bSelectVertices = false; SelectionMechanic->SetShowSelectableCorners(false); SelectionMechanic->SetShowEdges(true); ConvertVertexToFaceSelection(); } } })
```

<a id="sym-133286"></a>

## UDataflowMeshSelectionTool::InitializeMeshSelector::__anon3e4e51b60102

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 258 · function

```
UDataflowMeshSelectionTool::InitializeMeshSelector::__anon3e4e51b60102()
```

Лямбда AST · строки 258–258

```
258 Захват лямбды — [this]
258 Вызывает OnSelectionModified()
```

<a id="sym-133287"></a>

## UDataflowMeshSelectionTool::InitializeMeshSelector::__anon3e4e51b60202

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 279 · function

```
UDataflowMeshSelectionTool::InitializeMeshSelector::__anon3e4e51b60202(bool bSelectVertices)
```

Лямбда AST · строки 279–290

```
279 Захват лямбды — [this, SelectionMechanic = SelectionMechanic]
280 Если (bSelectVertices && SelectionMechanic->Properties)
282   Если (SelectionMechanic->Properties->bSelectFaces == true)
284     Записывает в SelectionMechanic->Properties->bSelectFaces значение false
285     Вызывает SelectionMechanic->SetShowSelectableCorners(true)
286     Вызывает SelectionMechanic->SetShowEdges(false)
287     Вызывает ConvertFaceToVertexSelection()
```

<a id="sym-133288"></a>

## UDataflowMeshSelectionTool::InitializeMeshSelector::__anon3e4e51b60302

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 291 · function

```
UDataflowMeshSelectionTool::InitializeMeshSelector::__anon3e4e51b60302(bool bSelectFaces)
```

Лямбда AST · строки 291–302

```
291 Захват лямбды — [this, SelectionMechanic = SelectionMechanic]
292 Если (bSelectFaces && SelectionMechanic->Properties)
294   Если (SelectionMechanic->Properties->bSelectVertices == true)
296     Записывает в SelectionMechanic->Properties->bSelectVertices значение false
297     Вызывает SelectionMechanic->SetShowSelectableCorners(false)
298     Вызывает SelectionMechanic->SetShowEdges(true)
299     Вызывает ConvertVertexToFaceSelection()
```

<a id="sym-133289"></a>

## UDataflowMeshSelectionTool::ConvertFaceToVertexSelection

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 308 · function

```
void UDataflowMeshSelectionTool::ConvertFaceToVertexSelection()
```

AST · строки 308–332

```
310 Если (PreviewMesh && MeshSelector)
312   Если (const UE::Geometry::FDynamicMesh3* Mesh = PreviewMesh->GetMesh())
314     Если (UPolygonSelectionMechanic* SelectionMechanic = MeshSelector->GetSelectionMechanic())
316       Объявляет — FGroupTopologySelection NewSelection;
317       Объявляет — const FGroupTopologySelection& Selection = SelectionMechanic->GetActiveSelection();
318       Перебор — for (const int32 GroupId : Selection.SelectedGroupIDs)
320         Если (Mesh->IsTriangle(GroupId))
322           Объявляет — UE::Geometry::FIndex3i Indices = Mesh->GetTriangle(GroupId);
323           Вызывает NewSelection.SelectedCornerIDs.Add(Indices[0])
324           Вызывает NewSelection.SelectedCornerIDs.Add(Indices[1])
325           Вызывает NewSelection.SelectedCornerIDs.Add(Indices[2])
328       Вызывает SelectionMechanic->SetSelection(NewSelection)
```

<a id="sym-133290"></a>

## UDataflowMeshSelectionTool::ConvertVertexToFaceSelection

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 334 · function

```
void UDataflowMeshSelectionTool::ConvertVertexToFaceSelection()
```

AST · строки 334–361

```
336 Если (PreviewMesh && MeshSelector)
338   Если (const UE::Geometry::FDynamicMesh3* Mesh = PreviewMesh->GetMesh())
340     Если (UPolygonSelectionMechanic* SelectionMechanic = MeshSelector->GetSelectionMechanic())
342       Объявляет — FGroupTopologySelection NewSelection;
343       Объявляет — const FGroupTopologySelection& Selection = SelectionMechanic->GetActiveSelection();
344       Перебор — for (const int32 TriangleId : Mesh->TriangleIndicesItr())
346         Если (Mesh->IsTriangle(TriangleId))
348           Объявляет — UE::Geometry::FIndex3i Indices = Mesh->GetTriangle(TriangleId);
349           Если (Selection.SelectedCornerIDs.Contains(Indices[0]) && Selection.SelectedCornerIDs.Contains(Indices[1]) && Selection.SelectedCornerIDs.Contains(Indices[2]))
353             Вызывает NewSelection.SelectedGroupIDs.Add(TriangleId)
357       Вызывает SelectionMechanic->SetSelection(NewSelection)
```

<a id="sym-133291"></a>

## UDataflowMeshSelectionTool::Setup

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 363 · function

```
void UDataflowMeshSelectionTool::Setup()
```

AST · строки 363–374

```
365 Объявляет — using namespace UE::Geometry;
367 Вызывает InitializeSculptMeshFromTarget()
369 Вызывает InitializeMeshSelector()
371 Вызывает LoadFromDataProvider()
373 Записывает в bAnyChangeMade значение false
```

<a id="sym-133292"></a>

## UDataflowMeshSelectionTool::OnSelectionModified

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 376 · function

```
void UDataflowMeshSelectionTool::OnSelectionModified()
```

Выполняет присваивание bAnyChangeMade из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 376–379

```
378 Записывает в bAnyChangeMade значение true
```

<a id="sym-133293"></a>

## UDataflowMeshSelectionTool::OnShutdown

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 381 · function

```
void UDataflowMeshSelectionTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 381–413

```
383 Если (ShutdownType == EToolShutdownType::Accept && CanAccept())
385   Вызывает SaveToDataProvider()
388 Если (DataProvider)
390   Вызывает DataProvider->Shutdown()
393 Если (MeshSelector)
395   Если (UPolygonSelectionMechanic* SelectionMechanic = MeshSelector->GetSelectionMechanic())
397     Если (SelectionMechanic->Properties)
399       Вызывает SelectionMechanic->Properties->SaveProperties(this)
403   Вызывает MeshSelector->Shutdown()
404   Записывает в MeshSelector значение nullptr
407 Если (PreviewMesh != nullptr)
409   Вызывает UE::ToolTarget::ShowSourceObject(Target)
410   Вызывает PreviewMesh->Disconnect()
411   Записывает в PreviewMesh значение nullptr
```

<a id="sym-133294"></a>

## UDataflowMeshSelectionTool::LoadFromDataProvider

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 415 · function

```
void UDataflowMeshSelectionTool::LoadFromDataProvider()
```

AST · строки 415–428

```
417 Если (MeshSelector && DataProvider)
419   Если (UPolygonSelectionMechanic* SelectionMechanic = MeshSelector->GetSelectionMechanic())
421     Объявляет — FGroupTopologySelection Selection;
422     Вызывает DataProvider->GetVertexSelection(Selection.SelectedCornerIDs)
424     Объявляет — constexpr bool bBroadcastChange = false;
425     Вызывает SelectionMechanic->SetSelection(Selection, bBroadcastChange)
```

<a id="sym-133295"></a>

## UDataflowMeshSelectionTool::SaveToDataProvider

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 430 · function

```
void UDataflowMeshSelectionTool::SaveToDataProvider()
```

AST · строки 430–443

```
432 Если (MeshSelector && DataProvider)
434   Если (UPolygonSelectionMechanic* SelectionMechanic = MeshSelector->GetSelectionMechanic())
436     Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("SelectionToolTransactionName", "Mesh Selection"))
438     Объявляет — const FGroupTopologySelection& Selection = SelectionMechanic->GetActiveSelection();
439     Вызывает DataProvider->SetVertexSelection(Selection.SelectedCornerIDs)
440     Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-133296"></a>

## UDataflowMeshSelectionTool::Render

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 445 · function

```
void UDataflowMeshSelectionTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 445–452

```
447 Вызывает USingleSelectionMeshEditingTool::Render(RenderAPI)
448 Если (MeshSelector)
450   Вызывает MeshSelector->Render(RenderAPI)
```

<a id="sym-133297"></a>

## UDataflowMeshSelectionTool::DrawHUD

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 454 · function

```
void UDataflowMeshSelectionTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 454–485

```
456 Вызывает USingleSelectionMeshEditingTool::DrawHUD(Canvas, RenderAPI)
457 Если (MeshSelector)
459   Вызывает MeshSelector->DrawHUD(Canvas, RenderAPI)
461   Если (Canvas && RenderAPI)
463     Если (UPolygonSelectionMechanic* SelectionMechanic = MeshSelector->GetSelectionMechanic())
465       Объявляет — const UE::Geometry::FGroupTopologySelection& Selection = SelectionMechanic->GetActiveSelection();
467       Объявляет — const UE::Geometry::FDynamicMesh3* Mesh = PreviewMesh ? PreviewMesh->GetPreviewDynamicMesh() : nullptr;
469       Объявляет — const FText BaseText = LOCTEXT("UClothMeshSelectionTool_Info", "Selected : Vertices: {0} / {1} - Triangles: {2} / {3}");
470       Объявляет — const FText InfoText = FText::Format(BaseText, FText::AsNumber(Selection.SelectedCornerIDs.Num()), FText::AsNumber(Mesh ? Mesh->VertexCount() : 0), FText::AsNumber(Selection.SelectedGroupIDs.Num()), FText::AsNumber(Mesh ? Mesh->TriangleCount() : 0) );
476       Объявляет — const FVector2D TextPosition = { 0.5f * Canvas->GetViewRect().Width() * Canvas->GetDPIScale(), 10 };
477       Объявляет — FCanvasTextItem TextItem(TextPosition, InfoText, GEngine->GetLargeFont(), FLinearColor::White);
478       Вызывает TextItem.EnableShadow(FLinearColor::Black)
479       Записывает в TextItem.bCentreX значение true
480       Записывает в TextItem.Scale значение FVector2D(1.2)
481       Вызывает Canvas->DrawItem(TextItem)
```

<a id="sym-133298"></a>

## UDataflowMeshSelectionTool::OnTick

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 487 · function

```
void UDataflowMeshSelectionTool::OnTick(float DeltaTime)
```

AST · строки 487–502

```
489 Вызывает USingleSelectionMeshEditingTool::OnTick(DeltaTime)
491 Если (MeshSelector)
493   Вызывает MeshSelector->Tick(DeltaTime)
```

<a id="sym-133299"></a>

## UDataflowMeshSelectionTool::CanAccept

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 504 · function

```
bool UDataflowMeshSelectionTool::CanAccept() const
```

AST · строки 504–507

```
506 Возвращает bAnyChangeMade
```

<a id="sym-133300"></a>

## UDataflowMeshSelectionTool::GetWorldSpaceFocusBox

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 509 · function

```
FBox UDataflowMeshSelectionTool::GetWorldSpaceFocusBox()
```

AST · строки 509–520

```
511 Если (MeshSelector)
513   Если (UPolygonSelectionMechanic* SelectionMechanic = MeshSelector->GetSelectionMechanic())
515     Объявляет — static constexpr bool bWorld = true;
516     Возвращает FBox(SelectionMechanic->GetSelectionBounds(bWorld))
519 Возвращает FBox(EForceInit::ForceInitToZero)
```

<a id="sym-133301"></a>

## UDataflowMeshSelectionTool::NotifyTargetChanged

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.cpp, строка 523 · function

```
void UDataflowMeshSelectionTool::NotifyTargetChanged()
```

AST · строки 523–532

```
525 Вызывает InitializeSculptMeshFromTarget()
527 Если (MeshSelector)
529   Вызывает MeshSelector->SetMesh(PreviewMesh, FTransform::Identity)
531 Вызывает GetToolManager()->PostInvalidation()
```

<a id="sym-133302"></a>

## IDataflowMeshSelectionToolDataProviderInterface::Init

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 36 · prototype

```
void IDataflowMeshSelectionToolDataProviderInterface::Init(const UE::Geometry::FDynamicMesh3 & Mesh)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-133303"></a>

## IDataflowMeshSelectionToolDataProviderInterface::Shutdown

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 37 · prototype

```
void IDataflowMeshSelectionToolDataProviderInterface::Shutdown()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-133304"></a>

## IDataflowMeshSelectionToolDataProviderInterface::GetVertexSelection

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 40 · prototype

```
void IDataflowMeshSelectionToolDataProviderInterface::GetVertexSelection(TSet<int32> & OutSelection) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-133305"></a>

## IDataflowMeshSelectionToolDataProviderInterface::SetVertexSelection

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 41 · prototype

```
void IDataflowMeshSelectionToolDataProviderInterface::SetVertexSelection(const TSet<int32> & InSelection)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-133306"></a>

## UDataflowSelectionToolNodeDataProvider::BindToNode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 54 · prototype

```
void UDataflowSelectionToolNodeDataProvider::BindToNode(FDataflowSelectionToolNode & InNode,UE::Dataflow::FContext & Context)
```

[Разбор связанной реализации](symbols-0134.md#sym-133273)

<a id="sym-133307"></a>

## UDataflowSelectionToolNodeDataProvider::Init

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 57 · prototype

```
void UDataflowSelectionToolNodeDataProvider::Init(const UE::Geometry::FDynamicMesh3 & Mesh)
```

[Разбор связанной реализации](symbols-0134.md#sym-133274)

Комментарий исходника

```
~ Begin IDataflowMeshSelectionToolDataProviderInterface
```

<a id="sym-133308"></a>

## UDataflowSelectionToolNodeDataProvider::Shutdown

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 58 · prototype

```
void UDataflowSelectionToolNodeDataProvider::Shutdown()
```

[Разбор связанной реализации](symbols-0134.md#sym-133275)

<a id="sym-133309"></a>

## UDataflowSelectionToolNodeDataProvider::GetVertexSelection

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 59 · prototype

```
void UDataflowSelectionToolNodeDataProvider::GetVertexSelection(TSet<int32> & OutSelection) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133276)

<a id="sym-133310"></a>

## UDataflowSelectionToolNodeDataProvider::SetVertexSelection

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 60 · prototype

```
void UDataflowSelectionToolNodeDataProvider::SetVertexSelection(const TSet<int32> & InSelection)
```

[Разбор связанной реализации](symbols-0134.md#sym-133277)

<a id="sym-133311"></a>

## UDataflowToolNodeSnapshotProvider::BindToNode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 77 · prototype

```
void UDataflowToolNodeSnapshotProvider::BindToNode(FDataflowToolNode & InNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-133312"></a>

## UDataflowToolNodeSnapshotProvider::GetSnapshots

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 79 · prototype

```
TConstArrayView<FDataflowToolNodeSnapshot> UDataflowToolNodeSnapshotProvider::GetSnapshots() const
```

Реализация для этой записи пока не установлена.

<a id="sym-133313"></a>

## UDataflowToolNodeSnapshotProvider::RemoveSnapshot

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 80 · prototype

```
void UDataflowToolNodeSnapshotProvider::RemoveSnapshot()
```

Реализация для этой записи пока не установлена.

<a id="sym-133314"></a>

## UDataflowToolNodeSnapshotProvider::MoveSnapshot

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 81 · prototype

```
void UDataflowToolNodeSnapshotProvider::MoveSnapshot(int32 FromPosition,int32 ToPosition)
```

Реализация для этой записи пока не установлена.

<a id="sym-133315"></a>

## UDataflowMeshSelectionToolBuilder::GetSupportedConstructionViewModes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 103 · prototype

```
UE_API void UDataflowMeshSelectionToolBuilder::GetSupportedConstructionViewModes(const UDataflowContextObject & ContextObject,TArray<const UE::Dataflow::IDataflowConstructionViewMode * > & Modes) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133278)

Комментарий исходника

```
IDataflowEditorToolBuilder
```

<a id="sym-133316"></a>

## UDataflowMeshSelectionToolBuilder::CanSceneStateChange

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 104 · prototype

```
UE_API bool UDataflowMeshSelectionToolBuilder::CanSceneStateChange(const UInteractiveTool * ActiveTool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133279)

<a id="sym-133317"></a>

## UDataflowMeshSelectionToolBuilder::SceneStateChanged

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 105 · prototype

```
UE_API void UDataflowMeshSelectionToolBuilder::SceneStateChanged(UInteractiveTool * ActiveTool,const FToolBuilderState & SceneState)
```

[Разбор связанной реализации](symbols-0134.md#sym-133280)

<a id="sym-133318"></a>

## UDataflowMeshSelectionToolBuilder::CanBuildTool

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 108 · prototype

```
UE_API bool UDataflowMeshSelectionToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133282)

Комментарий исходника

```
UInteractiveToolWithToolTargetsBuilder
```

<a id="sym-133319"></a>

## UDataflowMeshSelectionToolBuilder::BuildTool

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 109 · prototype

```
UE_API UInteractiveTool * UDataflowMeshSelectionToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133283)

<a id="sym-133320"></a>

## UDataflowMeshSelectionToolBuilder::GetTargetRequirements

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 110 · prototype

```
UE_API const FToolTargetTypeRequirements & UDataflowMeshSelectionToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133281)

<a id="sym-133321"></a>

## UDataflowMeshSelectionTool::Setup

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 123 · prototype

```
void UDataflowMeshSelectionTool::Setup()
```

[Разбор связанной реализации](symbols-0134.md#sym-133291)

Комментарий исходника

```
~ Begin UInteractiveTool interface
```

<a id="sym-133322"></a>

## UDataflowMeshSelectionTool::OnShutdown

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 124 · prototype

```
void UDataflowMeshSelectionTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0134.md#sym-133293)

<a id="sym-133323"></a>

## UDataflowMeshSelectionTool::Render

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 126 · prototype

```
void UDataflowMeshSelectionTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0134.md#sym-133296)

<a id="sym-133324"></a>

## UDataflowMeshSelectionTool::DrawHUD

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 127 · prototype

```
void UDataflowMeshSelectionTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0134.md#sym-133297)

<a id="sym-133325"></a>

## UDataflowMeshSelectionTool::OnTick

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 128 · prototype

```
void UDataflowMeshSelectionTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0134.md#sym-133298)

<a id="sym-133326"></a>

## UDataflowMeshSelectionTool::HasCancel

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 130 · function

```
bool UDataflowMeshSelectionTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 130–130

```
130 Возвращает true
```

<a id="sym-133327"></a>

## UDataflowMeshSelectionTool::HasAccept

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 131 · function

```
bool UDataflowMeshSelectionTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 131–131

```
131 Возвращает true
```

<a id="sym-133328"></a>

## UDataflowMeshSelectionTool::CanAccept

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 132 · prototype

```
bool UDataflowMeshSelectionTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133299)

<a id="sym-133329"></a>

## UDataflowMeshSelectionTool::GetWorldSpaceFocusBox

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 136 · prototype

```
FBox UDataflowMeshSelectionTool::GetWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-0134.md#sym-133300)

Комментарий исходника

```
~ Begin IInteractiveToolCameraFocusAPI interface
```

<a id="sym-133330"></a>

## UDataflowMeshSelectionTool::OnSelectionModified

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 139 · prototype

```
void UDataflowMeshSelectionTool::OnSelectionModified()
```

[Разбор связанной реализации](symbols-0134.md#sym-133292)

<a id="sym-133331"></a>

## UDataflowMeshSelectionTool::NotifyTargetChanged

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 142 · prototype

```
UE_API void UDataflowMeshSelectionTool::NotifyTargetChanged()
```

[Разбор связанной реализации](symbols-0134.md#sym-133301)

<a id="sym-133332"></a>

## UDataflowMeshSelectionTool::InitializeSculptMeshFromTarget

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 154 · prototype

```
void UDataflowMeshSelectionTool::InitializeSculptMeshFromTarget()
```

[Разбор связанной реализации](symbols-0134.md#sym-133284)

<a id="sym-133333"></a>

## UDataflowMeshSelectionTool::InitializeMeshSelector

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 155 · prototype

```
void UDataflowMeshSelectionTool::InitializeMeshSelector()
```

[Разбор связанной реализации](symbols-0134.md#sym-133285)

<a id="sym-133334"></a>

## UDataflowMeshSelectionTool::LoadFromDataProvider

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 157 · prototype

```
void UDataflowMeshSelectionTool::LoadFromDataProvider()
```

[Разбор связанной реализации](symbols-0134.md#sym-133294)

<a id="sym-133335"></a>

## UDataflowMeshSelectionTool::SaveToDataProvider

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 158 · prototype

```
void UDataflowMeshSelectionTool::SaveToDataProvider()
```

[Разбор связанной реализации](symbols-0134.md#sym-133295)

<a id="sym-133336"></a>

## UDataflowMeshSelectionTool::ConvertFaceToVertexSelection

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 160 · prototype

```
void UDataflowMeshSelectionTool::ConvertFaceToVertexSelection()
```

[Разбор связанной реализации](symbols-0134.md#sym-133289)

<a id="sym-133337"></a>

## UDataflowMeshSelectionTool::ConvertVertexToFaceSelection

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowMeshSelectionTool.h, строка 161 · prototype

```
void UDataflowMeshSelectionTool::ConvertVertexToFaceSelection()
```

[Разбор связанной реализации](symbols-0134.md#sym-133290)

<a id="sym-133338"></a>

## UDataflowPropertyGizmoManager::Setup

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.cpp, строка 30 · function

```
void UDataflowPropertyGizmoManager::Setup(UInteractiveToolManager * InToolManager,UDataflowEdNode * InEdNode)
```

AST · строки 30–147

```
32 Если (!ensure(InToolManager) || !ensure(InEdNode))
34   Завершает вызов без значения
37 Записывает в TrackedEdNode значение InEdNode
39 Объявляет — TSharedPtr<FDataflowNode> DataflowNode = InEdNode->GetDataflowNode();
40 Если (!DataflowNode.IsValid())
42   Завершает вызов без значения
45 Объявляет — const UScriptStruct* ScriptStruct = DataflowNode->TypedScriptStruct();
46 Если (!ScriptStruct)
48   Завершает вызов без значения
51 Объявляет — void* const NodeMemory = DataflowNode.Get();
53 Цикл — for (TFieldIterator<FProperty> PropIt(ScriptStruct, EFieldIteratorFlags::IncludeSuper); PropIt; ++PropIt)
55   Объявляет — FProperty* Property = *PropIt;
56   Если (!Property->HasMetaData(TEXT("GizmoType")))
58     Переходит к следующей итерации — continue;
61   Если (!IsPropertyEditable(*DataflowNode, *Property))
63     Переходит к следующей итерации — continue;
67   Объявляет — const int32 EntryIndex = TransformProxies.Num();
68   Объявляет — FPropertyGizmoEntry Entry;
69   Записывает в Entry.Property значение Property
70   Записывает в Entry.ArrayIndex значение EntryIndex
72   Объявляет — const FString GizmoTypeStr = Property->GetMetaData(TEXT("GizmoType"));
73   Записывает в Entry.GizmoType значение GizmoTypeFromString(GizmoTypeStr)
74   Объявляет — const ETransformGizmoSubElements SubElements = GizmoTypeToSubElements(Entry.GizmoType);
75   Если (SubElements == ETransformGizmoSubElements::None)
77     Переходит к следующей итерации — continue;
80   Записывает в Entry.PositionProperty значение nullptr
81   Если (Entry.GizmoType != EGizmoType::Transform && Entry.GizmoType != EGizmoType::Translate)
83     Объявляет — const FString GizmoPositionStr = Property->GetMetaData(TEXT("GizmoPosition"));
84     Если (!GizmoPositionStr.IsEmpty())
86       Записывает в Entry.PositionProperty значение ScriptStruct->FindPropertyByName(FName(GizmoPositionStr))
90   Объявляет — const FTransform InitialTransform = ReadPropertyAsTransform(Entry, NodeMemory);
91   Вызывает ensureAlways(!InitialTransform.ContainsNaN())
93   Объявляет — UTransformProxy* Proxy = NewObject<UTransformProxy>(this);
94   Вызывает Proxy->SetTransform(InitialTransform)
95   Вызывает Proxy->OnEndTransformEdit.AddUObject(this, &UDataflowPropertyGizmoManager::OnEndTransformEdit)
96   Вызывает TransformProxies.Add(Proxy)
98   Объявляет — UCombinedTransformGizmo* LegacyGizmo = nullptr;
99   Объявляет — UTransformGizmo* TRSGizmo = nullptr;
100   Объявляет — UDataflowGizmoModeSource* ModeSource = nullptr;
102   Объявляет — const bool bUseNewTRS = UEditorInteractiveGizmoManager::UsesNewTRSGizmos();
103   Если (bUseNewTRS)
105     Записывает в TRSGizmo значение UE::EditorTransformGizmoUtil::CreateTransformGizmo(InToolManager, FString(), this)
108   Если (TRSGizmo)
111     Если (Entry.GizmoType != EGizmoType::Transform)
113       Записывает в ModeSource значение NewObject<UDataflowGizmoModeSource>(this)
114       Записывает в ModeSource->FixedMode значение GizmoTypeToTransformMode(Entry.GizmoType)
115       Записывает в TRSGizmo->TransformGizmoSource значение ModeSource
117     Иначе
119       Записывает в TRSGizmo->TransformGizmoSource значение nullptr
122     Вызывает TRSGizmo->SetActiveTarget(Proxy, InToolManager->GetPairedGizmoManager())
123     Если (UGizmoElementHitMultiTarget* HitMultiTarget = Cast<UGizmoElementHitMultiTarget>(TRSGizmo->HitTarget))
125       Записывает в HitMultiTarget->GizmoTransformProxy значение Proxy
127     Вызывает TRSGizmo->SetVisibility(true)
129   Иначе
131     Записывает в LegacyGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(InToolManager, SubElements, this)
132     Вызывает LegacyGizmo->SetActiveTarget(Proxy, InToolManager->GetPairedGizmoManager())
133     Вызывает LegacyGizmo->ReinitializeGizmoTransform(InitialTransform, /*bKeepGizmoUnscaled=*/true)
134     Вызывает LegacyGizmo->SetVisibility(true)
135     Записывает в LegacyGizmo->ActiveGizmoMode значение EToolContextTransformGizmoMode::Combined
136     Записывает в LegacyGizmo->bUseContextCoordinateSystem значение false
137     Записывает в LegacyGizmo->bUseContextGizmoMode значение false
138     Записывает в LegacyGizmo->CurrentCoordinateSystem значение EToolContextCoordinateSystem::Local
141   Вызывает TransformGizmos.Add(LegacyGizmo)
142   Вызывает TRSGizmos.Add(TRSGizmo)
143   Вызывает GizmoModeSources.Add(ModeSource)
145   Вызывает PropertyEntries.Add(Entry)
```

<a id="sym-133339"></a>

## UDataflowPropertyGizmoManager::Teardown

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.cpp, строка 149 · function

```
void UDataflowPropertyGizmoManager::Teardown(UInteractiveToolManager * InToolManager)
```

AST · строки 149–170

```
151 Перебор — for (UTransformProxy* Proxy : TransformProxies)
153   Если (Proxy)
155     Вызывает Proxy->OnEndTransformEdit.RemoveAll(this)
159 Если (ensure(InToolManager))
161   Вызывает InToolManager->GetPairedGizmoManager()->DestroyAllGizmosByOwner(this)
164 Вызывает TransformGizmos.Reset()
165 Вызывает TRSGizmos.Reset()
166 Вызывает GizmoModeSources.Reset()
167 Вызывает TransformProxies.Reset()
168 Вызывает PropertyEntries.Reset()
169 Вызывает TrackedEdNode.Reset()
```

<a id="sym-133340"></a>

## UDataflowPropertyGizmoManager::RefreshGizmo

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.cpp, строка 176 · function

```
void UDataflowPropertyGizmoManager::RefreshGizmo(const FPropertyGizmoEntry & Entry,const TSharedPtr<const FDataflowNode> & Node)
```

AST · строки 176–197

```
178 Если (!TransformProxies.IsValidIndex(Entry.ArrayIndex) || !TransformProxies[Entry.ArrayIndex])
180   Завершает вызов без значения
183 Объявляет — const FTransform NewTransform = ReadPropertyAsTransform(Entry, Node.Get());
184 Вызывает ensureAlways(!NewTransform.ContainsNaN())
185 Вызывает TransformProxies[Entry.ArrayIndex]->SetTransform(NewTransform)
187 Если (TRSGizmos.IsValidIndex(Entry.ArrayIndex) && TRSGizmos[Entry.ArrayIndex])
189   Вызывает TRSGizmos[Entry.ArrayIndex]->SetVisibility(true)
191 Иначе
191   Если (TransformGizmos.IsValidIndex(Entry.ArrayIndex) && TransformGizmos[Entry.ArrayIndex])
193     Вызывает TransformGizmos[Entry.ArrayIndex]->SetVisibility(true)
194     Записывает в TransformGizmos[Entry.ArrayIndex]->ActiveGizmoMode значение EToolContextTransformGizmoMode::Combined
195     Вызывает TransformGizmos[Entry.ArrayIndex]->ReinitializeGizmoTransform(NewTransform, /*bKeepGizmoUnscaled=*/true)
```

<a id="sym-133341"></a>

## UDataflowPropertyGizmoManager::SyncGizmosFromNodeProperties

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.cpp, строка 199 · function

```
void UDataflowPropertyGizmoManager::SyncGizmosFromNodeProperties()
```

AST · строки 199–217

```
201 Объявляет — const UDataflowEdNode* EdNode = TrackedEdNode.Get();
202 Если (!EdNode)
204   Завершает вызов без значения
207 Объявляет — TSharedPtr<const FDataflowNode> DataflowNode = EdNode->GetDataflowNode();
208 Если (!DataflowNode.IsValid())
210   Завершает вызов без значения
213 Перебор — for (const FPropertyGizmoEntry& Entry : PropertyEntries)
215   Вызывает RefreshGizmo(Entry, DataflowNode)
```

<a id="sym-133342"></a>

## UDataflowPropertyGizmoManager::OnEndTransformEdit

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.cpp, строка 222 · function

```
void UDataflowPropertyGizmoManager::OnEndTransformEdit(UTransformProxy * Proxy)
```

AST · строки 222–257

```
224 Объявляет — UDataflowEdNode* EdNode = TrackedEdNode.Get();
225 Если (!EdNode)
227   Завершает вызов без значения
230 Объявляет — TSharedPtr<FDataflowNode> DataflowNode = EdNode->GetDataflowNode();
231 Если (!DataflowNode.IsValid())
233   Завершает вызов без значения
236 Перебор — for (const FPropertyGizmoEntry& Entry : PropertyEntries)
238   Если (TransformProxies.IsValidIndex(Entry.ArrayIndex) && TransformProxies[Entry.ArrayIndex] == Proxy)
240     Вызывает EdNode->Modify()
241     Вызывает ensureAlways(!Proxy->GetTransform().ContainsNaN())
242     Вызывает WriteTransformToProperty(Entry, DataflowNode.Get(), Proxy->GetTransform())
245     Перебор — for (const FPropertyGizmoEntry& DependentEntry : PropertyEntries)
247       Если (DependentEntry.PositionProperty == Entry.Property)
249         Вызывает RefreshGizmo(DependentEntry, DataflowNode)
253     Вызывает DataflowNode->Invalidate()
254     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-133343"></a>

## UDataflowPropertyGizmoManager::ReadPropertyAsTransform

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.cpp, строка 262 · function

```
FTransform UDataflowPropertyGizmoManager::ReadPropertyAsTransform(const FPropertyGizmoEntry & Entry,const void * NodeMemory) const
```

AST · строки 262–278

```
264 Объявляет — FTransform Transform = ReadPropertyAsTransform(Entry.Property, Entry.GizmoType, NodeMemory);
265 Вызывает ensureAlways(!Transform.ContainsNaN())
267 Если (Entry.PositionProperty && Entry.GizmoType != EGizmoType::Transform && Entry.GizmoType != EGizmoType::Translate)
269   Объявляет — FPropertyGizmoEntry PositionEntry{ Entry };
270   Записывает в PositionEntry.Property значение Entry.PositionProperty
271   Записывает в PositionEntry.PositionProperty значение nullptr
272   Записывает в PositionEntry.GizmoType значение EGizmoType::Translate
273   Объявляет — FTransform PositionTransform = ReadPropertyAsTransform(PositionEntry, NodeMemory);
274   Вызывает Transform.SetTranslation(PositionTransform.GetTranslation())
275   Вызывает ensureAlways(!Transform.ContainsNaN())
277 Возвращает Transform
```

<a id="sym-133344"></a>

## UDataflowPropertyGizmoManager::ReadPropertyAsTransform

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.cpp, строка 280 · function

```
FTransform UDataflowPropertyGizmoManager::ReadPropertyAsTransform(const FProperty * Property,const EGizmoType GizmoType,const void * NodeMemory) const
```

AST · строки 280–370

```
282 Если (const FStructProperty* StructProp = CastField<const FStructProperty>(Property))
284   Объявляет — const void* PropAddr = StructProp->ContainerPtrToValuePtr<void>(NodeMemory);
286   Если (StructProp->Struct == TBaseStructure<FTransform>::Get())
288     Объявляет — const FTransform Value = *static_cast<const FTransform*>(PropAddr);
289     Если (GizmoType == EGizmoType::Transform)
291       Возвращает Value
293     Иначе
293       Если (GizmoType == EGizmoType::Translate)
295         Возвращает FTransform(FQuat::Identity, Value.GetTranslation(), FVector::OneVector)
297       Иначе
297         Если (GizmoType == EGizmoType::Rotate)
299           Возвращает FTransform(Value.GetRotation(), FVector::ZeroVector, FVector::OneVector)
301         Иначе
301           Если (GizmoType == EGizmoType::Scale)
303             Возвращает FTransform(FQuat::Identity, FVector::ZeroVector, Value.GetScale3D())
306   Если (StructProp->Struct == TBaseStructure<FVector>::Get())
308     Объявляет — const FVector Value = *static_cast<const FVector*>(PropAddr);
309     Если (GizmoType == EGizmoType::Translate)
311       Возвращает FTransform(FQuat::Identity, Value, FVector::OneVector)
313     Иначе
313       Если (GizmoType == EGizmoType::Rotate)
315         Возвращает FTransform(FQuat::MakeFromEuler(Value), FVector::ZeroVector, FVector::OneVector)
317       Иначе
317         Если (GizmoType == EGizmoType::Scale)
319           Возвращает FTransform(FQuat::Identity, FVector::ZeroVector, Value)
322   Если (StructProp->Struct == TVariantStructure<FVector3f>::Get())
324     Объявляет — const FVector Value = FVector(*static_cast<const FVector3f*>(PropAddr));
325     Если (GizmoType == EGizmoType::Translate)
327       Возвращает FTransform(FQuat::Identity, Value, FVector::OneVector)
329     Иначе
329       Если (GizmoType == EGizmoType::Rotate)
331         Возвращает FTransform(FQuat::MakeFromEuler(Value), FVector::ZeroVector, FVector::OneVector)
333       Иначе
333         Если (GizmoType == EGizmoType::Scale)
335           Возвращает FTransform(FQuat::Identity, FVector::ZeroVector, Value)
338   Если (StructProp->Struct == TBaseStructure<FQuat>::Get())
340     Если (GizmoType == EGizmoType::Rotate)
342       Возвращает FTransform(*static_cast<const FQuat*>(PropAddr))
345   Если (StructProp->Struct == TBaseStructure<FRotator>::Get())
347     Если (GizmoType == EGizmoType::Rotate)
349       Возвращает FTransform(static_cast<const FRotator*>(PropAddr)->Quaternion())
353 Иначе
353   Если (const FFloatProperty* FloatProp = CastField<const FFloatProperty>(Property))
355     Если (GizmoType == EGizmoType::Scale)
357       Объявляет — const float Scale = *FloatProp->ContainerPtrToValuePtr<float>(NodeMemory);
358       Возвращает FTransform(FQuat::Identity, FVector::ZeroVector, FVector(Scale))
361   Иначе
361     Если (const FDoubleProperty* DoubleProp = CastField<const FDoubleProperty>(Property))
363       Если (GizmoType == EGizmoType::Scale)
365         Объявляет — const double Scale = *DoubleProp->ContainerPtrToValuePtr<double>(NodeMemory);
366         Возвращает FTransform(FQuat::Identity, FVector::ZeroVector, FVector(Scale))
369 Возвращает FTransform::Identity
```

<a id="sym-133345"></a>

## UDataflowPropertyGizmoManager::WriteTransformToProperty

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.cpp, строка 372 · function

```
void UDataflowPropertyGizmoManager::WriteTransformToProperty(const FPropertyGizmoEntry & Entry,void * NodeMemory,const FTransform & NewTransform) const
```

AST · строки 372–459

```
374 Если (const FStructProperty* StructProp = CastField<const FStructProperty>(Entry.Property))
376   Объявляет — void* PropAddr = StructProp->ContainerPtrToValuePtr<void>(NodeMemory);
378   Если (StructProp->Struct == TBaseStructure<FTransform>::Get())
380     Объявляет — FTransform& ValueToSet = *static_cast<FTransform*>(PropAddr);
381     Если (Entry.GizmoType == EGizmoType::Transform)
383       Записывает в ValueToSet значение NewTransform
385     Иначе
385       Если (Entry.GizmoType == EGizmoType::Translate)
387         Вызывает ValueToSet.SetTranslation(NewTransform.GetTranslation())
389       Иначе
389         Если (Entry.GizmoType == EGizmoType::Rotate)
391           Вызывает ValueToSet.SetRotation(NewTransform.GetRotation())
393         Иначе
393           Если (Entry.GizmoType == EGizmoType::Scale)
395             Вызывает ValueToSet.SetScale3D(NewTransform.GetScale3D())
398   Иначе
398     Если (StructProp->Struct == TBaseStructure<FVector>::Get())
400       Объявляет — FVector& ValueToSet = *static_cast<FVector*>(PropAddr);
401       Если (Entry.GizmoType == EGizmoType::Translate)
403         Записывает в ValueToSet значение NewTransform.GetTranslation()
405       Иначе
405         Если (Entry.GizmoType == EGizmoType::Rotate)
407           Записывает в ValueToSet значение NewTransform.GetRotation().Rotator().Euler()
409         Иначе
409           Если (Entry.GizmoType == EGizmoType::Scale)
411             Записывает в ValueToSet значение NewTransform.GetScale3D()
414     Иначе
414       Если (StructProp->Struct == TVariantStructure<FVector3f>::Get())
416         Объявляет — FVector3f& ValueToSet = *static_cast<FVector3f*>(PropAddr);
417         Если (Entry.GizmoType == EGizmoType::Translate)
419           Записывает в ValueToSet значение FVector3f(NewTransform.GetTranslation())
421         Если (Entry.GizmoType == EGizmoType::Rotate)
423           Записывает в ValueToSet значение FVector3f(NewTransform.GetRotation().Rotator().Euler())
425         Если (Entry.GizmoType == EGizmoType::Scale)
427           Записывает в ValueToSet значение FVector3f(NewTransform.GetScale3D())
430       Иначе
430         Если (StructProp->Struct == TBaseStructure<FQuat>::Get())
432           Если (Entry.GizmoType == EGizmoType::Rotate)
434             Записывает в *static_cast<FQuat*>(PropAddr) значение NewTransform.GetRotation()
437         Иначе
437           Если (StructProp->Struct == TBaseStructure<FRotator>::Get())
439             Если (Entry.GizmoType == EGizmoType::Rotate)
441               Записывает в *static_cast<FRotator*>(PropAddr) значение NewTransform.GetRotation().Rotator()
445 Иначе
445   Если (const FFloatProperty* FloatProp = CastField<const FFloatProperty>(Entry.Property))
447     Если (Entry.GizmoType == EGizmoType::Scale)
449       Записывает в *FloatProp->ContainerPtrToValuePtr<float>(NodeMemory) значение (float)NewTransform.GetScale3D().X
452   Иначе
452     Если (const FDoubleProperty* DoubleProp = CastField<const FDoubleProperty>(Entry.Property))
454       Если (Entry.GizmoType == EGizmoType::Scale)
456         Записывает в *DoubleProp->ContainerPtrToValuePtr<double>(NodeMemory) значение NewTransform.GetScale3D().X
```

<a id="sym-133346"></a>

## UDataflowPropertyGizmoManager::DrawPropertyLabels

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.cpp, строка 465 · function

```
void UDataflowPropertyGizmoManager::DrawPropertyLabels(FCanvas * Canvas,const FSceneView * SceneView) const
```

AST · строки 465–491

```
467 Ветка препроцессора — #if WITH_EDITOR
468   Если (!Canvas || !SceneView)
470     Завершает вызов без значения
472   Объявляет — const float DPIScale = Canvas->GetDPIScale();
473   Перебор — for (const FPropertyGizmoEntry& Entry : PropertyEntries)
475     Если (!TransformProxies.IsValidIndex(Entry.ArrayIndex) || !TransformProxies[Entry.ArrayIndex])
477       Переходит к следующей итерации — continue;
479     Объявляет — const FVector Origin = TransformProxies[Entry.ArrayIndex]->GetTransform().GetTranslation();
480     Объявляет — FVector2D PixelLocation;
481     Если (SceneView->WorldToPixel(Origin, PixelLocation))
483       Объявляет — const FString LabelText = Entry.Property->GetDisplayNameText().ToString();
484       Объявляет — FCanvasTextItem TextItem(PixelLocation / DPIScale, FText::FromString(LabelText), GEngine->GetSmallFont(), FLinearColor::White);
485       Записывает в TextItem.Scale значение FVector2D::UnitVector
486       Вызывает TextItem.EnableShadow(FLinearColor::Black)
487       Вызывает TextItem.Draw(Canvas)
```

<a id="sym-133347"></a>

## UDataflowPropertyGizmoManager::IsPropertyEditable

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.cpp, строка 493 · function

```
bool UDataflowPropertyGizmoManager::IsPropertyEditable(const FDataflowNode & DataflowNode,const FProperty & Property)
```

AST · строки 493–505

```
496 Если (const FDataflowInput* Input = DataflowNode.FindInput(Property.GetFName()))
498   Если (Input->IsConnected())
500     Возвращает false
504 Возвращает EditConditionEvaluator::IsPropertyEditable(&Property, DataflowNode.TypedScriptStruct(), &DataflowNode)
```

<a id="sym-133348"></a>

## UDataflowPropertyGizmoManager::GizmoTypeFromString

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.cpp, строка 507 · function

```
UDataflowPropertyGizmoManager::EGizmoType UDataflowPropertyGizmoManager::GizmoTypeFromString(const FString & GizmoTypeStr)
```

AST · строки 507–526

```
509 Если (GizmoTypeStr == TEXT("Translate"))
511   Возвращает EGizmoType::Translate
513 Если (GizmoTypeStr == TEXT("Rotate"))
515   Возвращает EGizmoType::Rotate
517 Если (GizmoTypeStr == TEXT("Scale"))
519   Возвращает EGizmoType::Scale
521 Если (GizmoTypeStr == TEXT("Transform"))
523   Возвращает EGizmoType::Transform
525 Возвращает EGizmoType::None
```

<a id="sym-133349"></a>

## UDataflowPropertyGizmoManager::GizmoTypeToTransformMode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.cpp, строка 528 · function

```
EGizmoTransformMode UDataflowPropertyGizmoManager::GizmoTypeToTransformMode(const EGizmoType GizmoType)
```

AST · строки 528–537

```
530 Выбор ветви — switch (GizmoType)
532   Ветка EGizmoType::Translate
532     Возвращает EGizmoTransformMode::Translate
533   Ветка EGizmoType::Rotate
533     Возвращает EGizmoTransformMode::Rotate
534   Ветка EGizmoType::Scale
534     Возвращает EGizmoTransformMode::Scale
535   Ветка default
535     Возвращает EGizmoTransformMode::None
```

<a id="sym-133350"></a>

## UDataflowPropertyGizmoManager::GizmoTypeToSubElements

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.cpp, строка 539 · function

```
ETransformGizmoSubElements UDataflowPropertyGizmoManager::GizmoTypeToSubElements(const EGizmoType GizmoType)
```

AST · строки 539–563

```
541 Выбор ветви — switch (GizmoType)
543   Ветка EGizmoType::Translate
545     Возвращает ETransformGizmoSubElements::TranslateAllAxes | ETransformGizmoSubElements::TranslateAllPlanes
547   Ветка EGizmoType::Rotate
549     Возвращает ETransformGizmoSubElements::RotateAllAxes | ETransformGizmoSubElements::FreeRotate
551   Ветка EGizmoType::Scale
553     Возвращает ETransformGizmoSubElements::ScaleAllAxes | ETransformGizmoSubElements::ScaleAllPlanes | ETransformGizmoSubElements::ScaleUniform
555   Ветка EGizmoType::Transform
557     Возвращает ETransformGizmoSubElements::TranslateAllAxes | ETransformGizmoSubElements::TranslateAllPlanes | ETransformGizmoSubElements::RotateAllAxes | ETransformGizmoSubElements::ScaleAllAxes | ETransformGizmoSubElements::ScaleAllPlanes | ETransformGizmoSubElements::ScaleUniform
562 Возвращает ETransformGizmoSubElements::None
```

<a id="sym-133351"></a>

## UDataflowPropertyGizmoManager::Setup

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.h, строка 55 · prototype

```
UE_API void UDataflowPropertyGizmoManager::Setup(UInteractiveToolManager * ToolManager,UDataflowEdNode * EdNode)
```

[Разбор связанной реализации](symbols-0134.md#sym-133338)

Комментарий исходника

```
Create gizmos for all GizmoType-annotated properties on the given node. Call when a node is selected.
```

<a id="sym-133352"></a>

## UDataflowPropertyGizmoManager::Teardown

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.h, строка 58 · prototype

```
UE_API void UDataflowPropertyGizmoManager::Teardown(UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-0134.md#sym-133339)

Комментарий исходника

```
Destroy all active gizmos. Call when the node is deselected or the editor closes.
```

<a id="sym-133353"></a>

## UDataflowPropertyGizmoManager::SyncGizmosFromNodeProperties

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.h, строка 62 · prototype

```
UE_API void UDataflowPropertyGizmoManager::SyncGizmosFromNodeProperties()
```

[Разбор связанной реализации](symbols-0134.md#sym-133341)

Комментарий исходника

```
Sync gizmo world transforms to match the current node property values.
 Call after an external property edit (e.g. via the details panel).
```

<a id="sym-133354"></a>

## UDataflowPropertyGizmoManager::HasActiveGizmos

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.h, строка 64 · function

```
bool UDataflowPropertyGizmoManager::HasActiveGizmos() const
```

AST · строки 64–64

```
64 Возвращает TransformProxies.Num() > 0
```

<a id="sym-133355"></a>

## UDataflowPropertyGizmoManager::DrawPropertyLabels

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.h, строка 67 · prototype

```
UE_API void UDataflowPropertyGizmoManager::DrawPropertyLabels(FCanvas * Canvas,const FSceneView * SceneView) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133346)

Комментарий исходника

```
Draw the property name as a text overlay at each gizmo's world-space origin. Call from viewport DrawCanvas.
```

<a id="sym-133356"></a>

## UDataflowPropertyGizmoManager::ReadPropertyAsTransform

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.h, строка 80 · prototype

```
FTransform UDataflowPropertyGizmoManager::ReadPropertyAsTransform(const FPropertyGizmoEntry & Entry,const void * NodeMemory) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133343)

<a id="sym-133357"></a>

## UDataflowPropertyGizmoManager::ReadPropertyAsTransform

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.h, строка 81 · prototype

```
FTransform UDataflowPropertyGizmoManager::ReadPropertyAsTransform(const FProperty * Property,const EGizmoType GizmoType,const void * NodeMemory) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133344)

<a id="sym-133358"></a>

## UDataflowPropertyGizmoManager::WriteTransformToProperty

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.h, строка 82 · prototype

```
void UDataflowPropertyGizmoManager::WriteTransformToProperty(const FPropertyGizmoEntry & Entry,void * NodeMemory,const FTransform & NewTransform) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133345)

<a id="sym-133359"></a>

## UDataflowPropertyGizmoManager::RefreshGizmo

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.h, строка 84 · prototype

```
void UDataflowPropertyGizmoManager::RefreshGizmo(const FPropertyGizmoEntry & Entry,const TSharedPtr<const FDataflowNode> & Node)
```

[Разбор связанной реализации](symbols-0134.md#sym-133340)

<a id="sym-133360"></a>

## UDataflowPropertyGizmoManager::GizmoTypeFromString

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.h, строка 86 · prototype

```
EGizmoType UDataflowPropertyGizmoManager::GizmoTypeFromString(const FString & GizmoTypeStr)
```

[Разбор связанной реализации](symbols-0134.md#sym-133348)

<a id="sym-133361"></a>

## UDataflowPropertyGizmoManager::GizmoTypeToSubElements

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.h, строка 87 · prototype

```
ETransformGizmoSubElements UDataflowPropertyGizmoManager::GizmoTypeToSubElements(const EGizmoType GizmoTypeStr)
```

[Разбор связанной реализации](symbols-0134.md#sym-133350)

<a id="sym-133362"></a>

## UDataflowPropertyGizmoManager::GizmoTypeToTransformMode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.h, строка 88 · prototype

```
EGizmoTransformMode UDataflowPropertyGizmoManager::GizmoTypeToTransformMode(const EGizmoType GizmoType)
```

[Разбор связанной реализации](symbols-0134.md#sym-133349)

<a id="sym-133363"></a>

## UDataflowPropertyGizmoManager::IsPropertyEditable

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.h, строка 89 · prototype

```
bool UDataflowPropertyGizmoManager::IsPropertyEditable(const FDataflowNode & DataflowNode,const FProperty & Property)
```

[Разбор связанной реализации](symbols-0134.md#sym-133347)

<a id="sym-133364"></a>

## UDataflowPropertyGizmoManager::OnEndTransformEdit

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowEditorTools/DataflowPropertyGizmoManager.h, строка 91 · prototype

```
void UDataflowPropertyGizmoManager::OnEndTransformEdit(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0134.md#sym-133342)

<a id="sym-133365"></a>

## UE::Dataflow::Private::FBoxSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowBoxRenderableType.cpp, строка 30 · prototype

```
UE::Dataflow::Private::FBoxSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FBox,Box)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133366"></a>

## UE::Dataflow::Private::FBoxSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowBoxRenderableType.cpp, строка 31 · prototype

```
UE::Dataflow::Private::FBoxSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Surface)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133367"></a>

## UE::Dataflow::Private::FBoxSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowBoxRenderableType.cpp, строка 32 · prototype

```
UE::Dataflow::Private::FBoxSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133368"></a>

## UE::Dataflow::Private::FBoxSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowBoxRenderableType.cpp, строка 33 · prototype

```
UE::Dataflow::Private::FBoxSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS(UDataflowBoxRenderSettings)
```

[Одноимённые определения макроса](macros.md#macro-1914)

<a id="sym-133369"></a>

## UE::Dataflow::Private::FBoxSurfaceRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowBoxRenderableType.cpp, строка 35 · function

```
void UE::Dataflow::Private::FBoxSurfaceRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 35–83

```
37 Объявляет — const FBox Box = GetBox(Instance, {});
39 Объявляет — const FName BoxComponentName = Instance.GetComponentName(TEXT("Box"));
41 Объявляет — UStaticMesh* BoxMesh = UE::Dataflow::RenderGeometry::GetDataflowBox();
42 Если (BoxMesh)
44   Если (UStaticMeshComponent* Component = OutComponents.AddNewComponent<UStaticMeshComponent>(BoxComponentName))
46     Вызывает Component->SetStaticMesh(BoxMesh)
48     Объявляет — FTransform BoxTransform;
49     Вызывает BoxTransform.SetTranslation(Box.GetCenter())
50     Вызывает BoxTransform.SetScale3D(Box.GetExtent() / 50.f)
52     Вызывает Component->SetWorldTransform(BoxTransform)
53     Вызывает Component->SetCollisionEnabled(ECollisionEnabled::NoCollision)
55     Объявляет — const UDataflowBoxRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowBoxRenderSettings>();
56     Если (Settings)
58       Объявляет — const FVector BoxExtent = Box.GetExtent();
59       Объявляет — FLinearColor BoxColor = Settings->ColorSettings.Color;
61       Если (BoxExtent.X < 0.0 || BoxExtent.Y < 0.0 || BoxExtent.Z < 0.0)
63         Записывает в BoxColor значение FLinearColor::Red
66       Объявляет — UMaterialInterface* Material = Settings->ColorSettings.bWireframe ? UE::Dataflow::RenderMaterial::GetDataflowColorWireframeMaterial() : UE::Dataflow::RenderMaterial::GetDataflowColorMaterial();
69       Если (Material)
71         Объявляет — UMaterialInstanceDynamic* MaterialInstance = UMaterialInstanceDynamic::Create(Material, Component);
72         Если (MaterialInstance)
74           Вызывает Component->SetMaterial(0, MaterialInstance)
76           Вызывает MaterialInstance->SetVectorParameterValue(FName("Color"), BoxColor)
77           Вызывает MaterialInstance->SetScalarParameterValue(FName("Transparency"), Settings->ColorSettings.Transparency)
```

<a id="sym-133370"></a>

## UE::Dataflow::Private::FBoxArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowBoxRenderableType.cpp, строка 90 · prototype

```
UE::Dataflow::Private::FBoxArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TArray<FBox>,BoxArray)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133371"></a>

## UE::Dataflow::Private::FBoxArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowBoxRenderableType.cpp, строка 91 · prototype

```
UE::Dataflow::Private::FBoxArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Surface)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133372"></a>

## UE::Dataflow::Private::FBoxArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowBoxRenderableType.cpp, строка 92 · prototype

```
UE::Dataflow::Private::FBoxArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133373"></a>

## UE::Dataflow::Private::FBoxArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowBoxRenderableType.cpp, строка 93 · prototype

```
UE::Dataflow::Private::FBoxArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS(UDataflowBoxArrayRenderSettings)
```

[Одноимённые определения макроса](macros.md#macro-1914)

<a id="sym-133374"></a>

## UE::Dataflow::Private::FBoxArraySurfaceRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowBoxRenderableType.cpp, строка 95 · function

```
void UE::Dataflow::Private::FBoxArraySurfaceRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 95–171

```
97 Объявляет — UStaticMesh* BoxMesh = UE::Dataflow::RenderGeometry::GetDataflowBox();
98 Если (BoxMesh)
100   Объявляет — const TArray<FBox>& BoxArray = GetBoxArray(Instance, {});
102   Если (BoxArray.Num())
104     Объявляет — const FName BoxArrayComponentName = Instance.GetComponentName(TEXT("BoxArray"));
106     Объявляет — const int32 NumBoxes = BoxArray.Num();
108     Объявляет — UInstancedStaticMeshComponent* ISMComponent = OutComponents.AddNewComponent<UInstancedStaticMeshComponent>(BoxArrayComponentName);
109     Если (ISMComponent)
111       Вызывает ISMComponent->PreAllocateInstancesMemory(NumBoxes)
112       Вызывает ISMComponent->SetStaticMesh(BoxMesh)
114       Вызывает ISMComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
116       Объявляет — FBox ComponentBoundingBox;
117       Перебор — for (const FBox& Box : BoxArray)
119         Обновляет ComponentBoundingBox операцией += с Box
121         Объявляет — FTransform BoxTransform;
122         Вызывает BoxTransform.SetTranslation(Box.GetCenter())
123         Вызывает BoxTransform.SetScale3D(Box.GetExtent() / 50.f)
125         Вызывает ISMComponent->AddInstance(BoxTransform)
128       Вызывает ISMComponent->SetNumCustomDataFloats(3)
130       Объявляет — const UDataflowBoxArrayRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowBoxArrayRenderSettings>();
131       Если (Settings)
133         Объявляет — UMaterialInterface* Material = Settings->ColorSettings.bWireframe ? UE::Dataflow::RenderMaterial::GetDataflowColorWireframeMaterial() : UE::Dataflow::RenderMaterial::GetDataflowColorMaterial();
136         Если (Material)
138           Объявляет — UMaterialInstanceDynamic* MaterialInstance = UMaterialInstanceDynamic::Create(Material, ISMComponent);
139           Если (MaterialInstance)
141             Вызывает ISMComponent->SetMaterial(0, MaterialInstance)
143             Вызывает MaterialInstance->SetScalarParameterValue(FName("Transparency"), Settings->ColorSettings.Transparency)
145             Объявляет — TArray<float> Colors;
146             Вызывает Colors.Init(1.0, BoxArray.Num() * 3)
148             Объявляет — int32 Idx = 0;
149             Перебор — for (const FBox& Box : BoxArray)
151               Объявляет — FLinearColor Color = UE::Dataflow::Rendering::GetColor(Idx, ComponentBoundingBox, Box.GetCenter(), 2.0 * Box.GetExtent().GetMax(), Settings->ColorSettings);
157               Записывает в Colors[3 * Idx + 0] значение Color.R
158               Записывает в Colors[3 * Idx + 1] значение Color.G
159               Записывает в Colors[3 * Idx + 2] значение Color.B
161               Операция — Idx++
164             Вызывает ISMComponent->SetCustomData(0, BoxArray.Num() - 1, Colors)
```

<a id="sym-133375"></a>

## UE::Dataflow::Private::RegisterBoxRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowBoxRenderableType.cpp, строка 179 · function

```
void UE::Dataflow::Private::RegisterBoxRenderableTypes()
```

AST · строки 179–183

```
181 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FBoxSurfaceRenderableType)
182 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FBoxArraySurfaceRenderableType)
```

<a id="sym-133376"></a>

## UE::Dataflow::Private::RegisterBoxRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowBoxRenderableType.h, строка 32 · prototype

```
void UE::Dataflow::Private::RegisterBoxRenderableTypes()
```

[Разбор связанной реализации](symbols-0134.md#sym-133375)

<a id="sym-133377"></a>

## UDataflowDebugMeshRenderSettings::UDataflowDebugMeshRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDebugMeshRenderableType.cpp, строка 17 · function

```
UDataflowDebugMeshRenderSettings::UDataflowDebugMeshRenderSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–32

```
19 Записывает в VertexSettings.IDsColor значение FColor::Cyan
20 Записывает в VertexSettings.NormalsColor значение FColor::Blue
22 Записывает в FaceSettings.IDsColor значение FColor::Orange
23 Записывает в FaceSettings.NormalsColor значение FColor::Red
25 Объявляет — UMaterialInterface* Material = UE::Dataflow::RenderMaterial::GetDataflowCheckerBoardMaterial();
26 Если (Material)
28   Записывает в UVSettings.UVMaterial значение Material
31 Записывает в UVSettings.UVColor значение FLinearColor(0.178f, 0.287f, 1.0f).ToFColor(true)
```

<a id="sym-133378"></a>

## FDataflowDebugMeshSceneProxy::FDataflowDebugMeshSceneProxy

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDebugMeshRenderableType.cpp, строка 40 · function

```
FDataflowDebugMeshSceneProxy::FDataflowDebugMeshSceneProxy(const UPrimitiveComponent * InComponent)
```

AST · строки 40–43

```
41 Инициализирует — : FDebugRenderSceneProxy(InComponent)
42 Пустое тело функции.
```

<a id="sym-133379"></a>

## FDataflowDebugMeshSceneProxy::GetViewRelevance

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDebugMeshRenderableType.cpp, строка 45 · function

```
FPrimitiveViewRelevance FDataflowDebugMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 45–53

```
47 Объявляет — FPrimitiveViewRelevance Result;
48 Записывает в Result.bDrawRelevance значение IsShown(View)
49 Записывает в Result.bDynamicRelevance значение true
51 Записывает в Result.bSeparateTranslucency значение Result.bNormalTranslucency = true
52 Возвращает Result
```

<a id="sym-133380"></a>

## UDataflowDebugMeshComponent::CreateDebugSceneProxy

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDebugMeshRenderableType.cpp, строка 58 · function

```
FDebugRenderSceneProxy * UDataflowDebugMeshComponent::CreateDebugSceneProxy()
```

AST · строки 58–70

```
60 Объявляет — FDataflowDebugMeshSceneProxy* NewProxy = new FDataflowDebugMeshSceneProxy(this);
61 Если (NewProxy)
63   Записывает в NewProxy->Texts значение IDs
64   Записывает в NewProxy->Lines значение Normals
66   Вызывает GetDebugDrawDelegateHelper().InitDelegateHelper(NewProxy)
68 Вызывает GetDebugDrawDelegateHelper().ProcessDeferredRegister()
69 Возвращает NewProxy
```

<a id="sym-133381"></a>

## UDataflowDebugMeshComponent::CalcBounds

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDebugMeshRenderableType.cpp, строка 72 · function

```
FBoxSphereBounds UDataflowDebugMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 72–90

```
74 Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
75 Обновляет BoundsBuilder операцией += с LocalToWorld.GetLocation()
77 Перебор — for (const UDataflowDebugMeshComponent::FLine& Line : Normals)
79   Обновляет BoundsBuilder операцией += с LocalToWorld.TransformPosition(Line.Start)
80   Обновляет BoundsBuilder операцией += с LocalToWorld.TransformPosition(Line.End)
82 Перебор — for (const UDataflowDebugMeshComponent::FText3d& Text : IDs)
84   Обновляет BoundsBuilder операцией += с FSphere(LocalToWorld.TransformPosition(Text.Location), 10.0f)
87 Объявляет — FBoxSphereBounds ReturnBounds(BoundsBuilder);
88 Записывает в ReturnBounds значение ReturnBounds.ExpandBy(5)
89 Возвращает ReturnBounds
```

<a id="sym-133382"></a>

## UE::Dataflow::Private::UpdateDebugDrawComponentFromDynamicMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDebugMeshRenderableType.cpp, строка 96 · function

```
void UE::Dataflow::Private::UpdateDebugDrawComponentFromDynamicMesh(UDataflowDebugMeshComponent & DebugDrawComponent,const UE::Geometry::FDynamicMesh3 & Mesh,const UDataflowDebugMeshRenderSettings & Settings)
```

AST · строки 96–236

```
98 Если (Settings.VertexSettings.bShowIDs)
100   Вызывает DebugDrawComponent.IDs.Reserve(DebugDrawComponent.IDs.Num() + Mesh.VertexCount())
101   Перебор — for (const int32 VertexId : Mesh.VertexIndicesItr())
103     Если (Mesh.IsVertex(VertexId))
105       Объявляет — UDataflowDebugMeshComponent::FText3d Text;
106       Записывает в Text.Color значение Settings.VertexSettings.IDsColor
107       Записывает в Text.Location значение Mesh.GetVertex(VertexId)
108       Записывает в Text.Text значение FString::FromInt(VertexId)
109       Вызывает DebugDrawComponent.IDs.Add(MoveTemp(Text))
113 Если (Settings.VertexSettings.bShowNormals)
115   Вызывает DebugDrawComponent.Normals.Reserve(DebugDrawComponent.Normals.Num() + Mesh.VertexCount())
116   Если (Mesh.HasVertexNormals())
118     Перебор — for (const int32 VertexId : Mesh.VertexIndicesItr())
120       Если (Mesh.IsVertex(VertexId))
122         Объявляет — const FVector Position = Mesh.GetVertex(VertexId);
123         Объявляет — UDataflowDebugMeshComponent::FLine Line( /* Start */ Position, /* End */ Position + FVector(Mesh.GetVertexNormal(VertexId) * Settings.VertexSettings.NormalsLength), /* Color */ Settings.VertexSettings.NormalsColor, /* Thickness */ Settings.VertexSettings.NormalsThickness );
129         Вызывает DebugDrawComponent.Normals.Add(MoveTemp(Line))
133   Иначе
133     Если (Mesh.HasAttributes() && Mesh.Attributes()->PrimaryNormals())
135       Объявляет — const UE::Geometry::FDynamicMeshNormalOverlay* const NormalOverlay = Mesh.Attributes()->PrimaryNormals();
137       Объявляет — TArray<int> OverlayElements;
138       Перебор — for (const int32 VertexId : Mesh.VertexIndicesItr())
140         Если (Mesh.IsVertex(VertexId))
142           Вызывает OverlayElements.Reset()
143           Вызывает NormalOverlay->GetVertexElements(VertexId, OverlayElements)
145           Объявляет — FVector3f AvgNormal(0.0f, 0.0f, 0.0f);
146           Если (OverlayElements.Num() > 0)
148             Перебор — for (int32 ElementID : OverlayElements)
150               Обновляет AvgNormal операцией += с NormalOverlay->GetElement(ElementID)
152             Обновляет AvgNormal операцией /= с (float)OverlayElements.Num()
155           Объявляет — const FVector Position = Mesh.GetVertex(VertexId);
156           Объявляет — UDataflowDebugMeshComponent::FLine Line( /* Start */ Position, /* End */ Position + FVector(AvgNormal * Settings.VertexSettings.NormalsLength), /* Color */ Settings.VertexSettings.NormalsColor, /* Thickness */ Settings.VertexSettings.NormalsThickness );
162           Вызывает DebugDrawComponent.Normals.Add(MoveTemp(Line))
167 Если (Settings.FaceSettings.bShowIDs)
169   Вызывает DebugDrawComponent.IDs.Reserve(DebugDrawComponent.IDs.Num() + Mesh.VertexCount())
170   Перебор — for (const int32 TriangleId : Mesh.TriangleIndicesItr())
172     Если (Mesh.IsTriangle(TriangleId))
174       Объявляет — const UE::Geometry::FIndex3i Triangle = Mesh.GetTriangle(TriangleId);
175       Объявляет — const FVector Vtx0 = Mesh.GetVertex(Triangle[0]);
176       Объявляет — const FVector Vtx1 = Mesh.GetVertex(Triangle[1]);
177       Объявляет — const FVector Vtx2 = Mesh.GetVertex(Triangle[2]);
178       Объявляет — const FVector Center = (Vtx0 + Vtx1 + Vtx2) / 3.0;
180       Объявляет — UDataflowDebugMeshComponent::FText3d Text;
181       Записывает в Text.Color значение Settings.FaceSettings.IDsColor
182       Записывает в Text.Location значение Center
183       Записывает в Text.Text значение FString::FromInt(TriangleId)
184       Вызывает DebugDrawComponent.IDs.Add(MoveTemp(Text))
188 Если (Settings.FaceSettings.bShowNormals)
190   Вызывает DebugDrawComponent.Normals.Reserve(DebugDrawComponent.Normals.Num() + Mesh.VertexCount())
191   Перебор — for (const int32 TriangleId : Mesh.TriangleIndicesItr())
193     Если (Mesh.IsTriangle(TriangleId))
195       Объявляет — const UE::Geometry::FIndex3i Triangle = Mesh.GetTriangle(TriangleId);
196       Объявляет — const FVector Vtx0 = Mesh.GetVertex(Triangle[0]);
197       Объявляет — const FVector Vtx1 = Mesh.GetVertex(Triangle[1]);
198       Объявляет — const FVector Vtx2 = Mesh.GetVertex(Triangle[2]);
199       Объявляет — const FVector Center = (Vtx0 + Vtx1 + Vtx2) / 3.0;
201       Объявляет — UDataflowDebugMeshComponent::FLine Line( /* Start */ Center, /* End */ Center + FVector(Mesh.GetTriNormal(TriangleId) * Settings.FaceSettings.NormalsLength), /* Color */ Settings.FaceSettings.NormalsColor, /* Thickness */ Settings.FaceSettings.NormalsThickness );
207       Вызывает DebugDrawComponent.Normals.Add(MoveTemp(Line))
211 Если (Settings.UVSettings.bShowUVs)
213   Объявляет — TArray<FVector2f> UVs;
214   Объявляет — const bool bFoundUVs = UE::Dataflow::Mesh::GetMeshUVs(&Mesh, UVs, Settings.UVSettings.UVChannel);
216   Вызывает DebugDrawComponent.IDs.Reserve(DebugDrawComponent.IDs.Num() + Mesh.VertexCount())
217   Перебор — for (const int32 VertexId : Mesh.VertexIndicesItr())
219     Если (Mesh.IsVertex(VertexId))
221       Объявляет — UDataflowDebugMeshComponent::FText3d Text;
222       Записывает в Text.Color значение Settings.UVSettings.UVColor
223       Записывает в Text.Location значение Mesh.GetVertex(VertexId)
224       Если (bFoundUVs)
226         Записывает в Text.Text значение FString::Printf(TEXT("(%.2f,%.2f)"), UVs[VertexId].X, UVs[VertexId].Y)
228       Иначе
230         Записывает в Text.Text значение TEXT("No UVs")
232       Вызывает DebugDrawComponent.IDs.Add(MoveTemp(Text))
```

<a id="sym-133383"></a>

## UE::Dataflow::Private::SetUVIslandsVertexColors

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDebugMeshRenderableType.cpp, строка 238 · function

```
void UE::Dataflow::Private::SetUVIslandsVertexColors(FDynamicMesh3 & Mesh,const UDataflowDebugMeshRenderSettings & Settings)
```

AST · строки 238–310

```
240 Если (Mesh.HasAttributes())
242   Если (UE::Geometry::FDynamicMeshUVOverlay* UVOverlay = Mesh.Attributes()->GetUVLayer(Settings.UVSettings.UVChannel))
244     Объявляет — UE::Geometry::FMeshConnectedComponents UVIslands(&Mesh);
246     Вызывает UVIslands.FindConnectedTriangles([&](int32 Triangle0, int32 Triangle1) { // Check Mesh if triangles connected if (!Mesh.IsTriangle(Triangle0) || !Mesh.IsTriangle(Triangle1)) return false; UE::Geometry::FIndex3i EdgesTriangle0 = Mesh.GetTriEdges(Triangle0); for (int32 EdgeIdx = 0; EdgeIdx < 3; ++EdgeIdx) { int32 EdgeID = EdgesTriangle0[EdgeIdx]; UE::Geometry::FIndex2i ConnectedTris = Mesh.GetEdgeT(EdgeID); if (ConnectedTris.A == Triangle1 || (Mesh.IsEdge(ConnectedTris.B) && ConnectedTris.B == Triangle1)) { return true; } } return false; })
269     Если (!Mesh.HasAttributes())
271       Вызывает Mesh.EnableAttributes()
273     Если (!Mesh.Attributes()->HasPrimaryColors())
275       Вызывает Mesh.Attributes()->EnablePrimaryColors()
277     Объявляет — UE::Geometry::FDynamicMeshColorOverlay* ColorOverlay = Mesh.Attributes()->PrimaryColors();
278     Если (ColorOverlay)
280       Вызывает ColorOverlay->ClearElements()
282       Вызывает ColorOverlay->CreateFromPredicate([](int ParentVID, int TriIDA, int TriIDB) { return false; // make sure we have a value per corner } , 0.0f)
288       Объявляет — int32 UVIslandCounter = 0;
289       Перебор — for (const UE::Geometry::FMeshConnectedComponents::FComponent& Island : UVIslands.Components)
291         Объявляет — FLinearColor RandomColor = FLinearColor::MakeRandomSeededColor(Settings.UVSettings.ColorRandomSeed + UVIslandCounter);
294         Перебор — for (int32 TriangleID : Island.Indices)
296           Объявляет — UE::Geometry::FIndex3i AttrTri;
297           Если (ColorOverlay->GetTriangleIfValid(TriangleID, AttrTri))
299             Вызывает ColorOverlay->SetElement(AttrTri[0], (FVector4f)RandomColor)
300             Вызывает ColorOverlay->SetElement(AttrTri[1], (FVector4f)RandomColor)
301             Вызывает ColorOverlay->SetElement(AttrTri[2], (FVector4f)RandomColor)
305         Операция — UVIslandCounter++
```

<a id="sym-133384"></a>

## UE::Dataflow::Private::SetUVIslandsVertexColors::__anonc85b03350102

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDebugMeshRenderableType.cpp, строка 247 · function

```
UE::Dataflow::Private::SetUVIslandsVertexColors::__anonc85b03350102(int32 Triangle0, int32 Triangle1)
```

Лямбда AST · строки 247–267

```
246 Захват лямбды — [&]
249 Если (!Mesh.IsTriangle(Triangle0) || !Mesh.IsTriangle(Triangle1))
250   Возвращает false
252 Объявляет — UE::Geometry::FIndex3i EdgesTriangle0 = Mesh.GetTriEdges(Triangle0);
254 Цикл — for (int32 EdgeIdx = 0; EdgeIdx < 3; ++EdgeIdx)
256   Объявляет — int32 EdgeID = EdgesTriangle0[EdgeIdx];
258   Объявляет — UE::Geometry::FIndex2i ConnectedTris = Mesh.GetEdgeT(EdgeID);
260   Если (ConnectedTris.A == Triangle1 || (Mesh.IsEdge(ConnectedTris.B) && ConnectedTris.B == Triangle1))
262     Возвращает true
266 Возвращает false
```

<a id="sym-133385"></a>

## UE::Dataflow::Private::SetUVIslandsVertexColors::__anonc85b03350202

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDebugMeshRenderableType.cpp, строка 283 · function

```
UE::Dataflow::Private::SetUVIslandsVertexColors::__anonc85b03350202(int ParentVID, int TriIDA, int TriIDB)
```

Лямбда AST · строки 283–285

```
282 Захват лямбды — []
284 Возвращает false
```

<a id="sym-133386"></a>

## UE::Dataflow::Private::AddDebugComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDebugMeshRenderableType.cpp, строка 312 · function

```
void UE::Dataflow::Private::AddDebugComponents(FRenderableComponents & OutComponents,const UDataflowDebugMeshRenderSettings & Settings)
```

AST · строки 312–368

```
314 Объявляет — static FName DebugMeshComponentBaseName = TEXT("DebugInfo");
316 Объявляет — const TArray<UPrimitiveComponent*> InputComponents = OutComponents.GetComponents();
317 Перебор — for (UPrimitiveComponent* InComponent : InputComponents)
319   Если (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(InComponent))
321     Если (Settings.UVSettings.bColorUVIslands)
323       Объявляет — UMaterialInterface* Material = UE::Dataflow::RenderMaterial::GetDataflowVertexColorMaterial();
324       Если (Material)
326         Вызывает DynamicMeshComponent->SetOverrideRenderMaterial(Material)
329       Вызывает DynamicMeshComponent->EditMesh([&](FDynamicMesh3& Mesh) { SetUVIslandsVertexColors(Mesh, Settings); })
335     Если (UE::Geometry::FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh())
337       Если (UDataflowDebugMeshComponent* DebugDrawComponent = OutComponents.AddNewComponent<UDataflowDebugMeshComponent>(DebugMeshComponentBaseName, DynamicMeshComponent))
339         Вызывает UpdateDebugDrawComponentFromDynamicMesh(*DebugDrawComponent, *Mesh, Settings)
344   Если (Settings.UVSettings.bUseUVMaterial)
346     Объявляет — UMaterialInterface* Material = UE::Dataflow::RenderMaterial::GetDataflowCheckerBoardMaterial(Settings.UVSettings.bColorUVIslands);
347     Если (Material)
349       Объявляет — UMaterialInstanceDynamic* MaterialInstance = UMaterialInstanceDynamic::Create(Material, InComponent);
350       Если (MaterialInstance)
352         Если (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(InComponent))
354           Вызывает DynamicMeshComponent->SetOverrideRenderMaterial(MaterialInstance)
356         Иначе
358           Цикл — for (int32 MaterialIdx = 0; MaterialIdx < InComponent->GetNumMaterials(); ++MaterialIdx)
360             Вызывает InComponent->SetMaterial(MaterialIdx, MaterialInstance)
363         Вызывает MaterialInstance->SetScalarParameterValue(FName("UVChannel"), Settings.UVSettings.UVChannel)
```

<a id="sym-133387"></a>

## UE::Dataflow::Private::AddDebugComponents::__anonc85b03350302

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDebugMeshRenderableType.cpp, строка 330 · function

```
UE::Dataflow::Private::AddDebugComponents::__anonc85b03350302(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 330–332

```
329 Захват лямбды — [&]
331 Вызывает SetUVIslandsVertexColors(Mesh, Settings)
```

<a id="sym-133388"></a>

## UDataflowDebugMeshRenderSettings::UDataflowDebugMeshRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDebugMeshRenderableType.h, строка 82 · prototype

```
UDataflowDebugMeshRenderSettings::UDataflowDebugMeshRenderSettings(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0134.md#sym-133377)

<a id="sym-133389"></a>

## UE::Dataflow::Private::AddDebugComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDebugMeshRenderableType.h, строка 101 · prototype

```
void UE::Dataflow::Private::AddDebugComponents(FRenderableComponents & OutComponents,const UDataflowDebugMeshRenderSettings & Settings)
```

[Разбор связанной реализации](symbols-0134.md#sym-133386)

<a id="sym-133390"></a>

## UE_DATAFLOW_POLICY_DECLARE_TYPENAME

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 19 · prototype

```
UE_DATAFLOW_POLICY_DECLARE_TYPENAME(TObjectPtr<UMaterialInterface>)
```

[Одноимённые определения макроса](macros.md#macro-1916)

<a id="sym-133391"></a>

## UE::Dataflow::Private::FDynamicMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 27 · prototype

```
UE::Dataflow::Private::FDynamicMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TObjectPtr<UDynamicMesh>,DynamicMesh)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133392"></a>

## UE::Dataflow::Private::FDynamicMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 28 · prototype

```
UE::Dataflow::Private::FDynamicMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Surface)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133393"></a>

## UE::Dataflow::Private::FDynamicMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 29 · prototype

```
UE::Dataflow::Private::FDynamicMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133394"></a>

## UE::Dataflow::Private::FDynamicMeshSurfaceRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 31 · function

```
void UE::Dataflow::Private::FDynamicMeshSurfaceRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 31–55

```
33 Если (const TObjectPtr<UDynamicMesh> DynamicMesh = GetDynamicMesh(Instance, nullptr))
35   Объявляет — const FName ComponentName = Instance.GetComponentName(TEXT("Mesh"));
37   Если (UDynamicMeshComponent* Component = OutComponents.AddNewComponent<UDynamicMeshComponent>(DynamicMesh->GetFName()))
39     Вызывает Component->SetDynamicMesh(DynamicMesh)
41     Операция — using FMaterialArray = TArray<TObjectPtr<UMaterialInterface>>;
42     Объявляет — const FMaterialArray EmptyArray;
43     Объявляет — const FMaterialArray& Materials = Instance.GetOutputValueByType<FMaterialArray>(EmptyArray);
44     Цикл — for (int32 Index = 0; Index < Materials.Num(); ++Index)
46       Вызывает Component->SetMaterial(Index, Materials[Index])
49     Если (Materials.IsEmpty())
51       Вызывает Component->SetMaterial(0, nullptr)
```

<a id="sym-133395"></a>

## UE::Dataflow::Private::FDataflowMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 62 · prototype

```
UE::Dataflow::Private::FDataflowMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TObjectPtr<UDataflowMesh>,DataflowMesh)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133396"></a>

## UE::Dataflow::Private::FDataflowMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 63 · prototype

```
UE::Dataflow::Private::FDataflowMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Surface)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133397"></a>

## UE::Dataflow::Private::FDataflowMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 64 · prototype

```
UE::Dataflow::Private::FDataflowMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133398"></a>

## UE::Dataflow::Private::FDataflowMeshSurfaceRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 66 · function

```
void UE::Dataflow::Private::FDataflowMeshSurfaceRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 66–87

```
68 Если (const TObjectPtr<UDataflowMesh> DataflowMesh = GetDataflowMesh(Instance, nullptr))
70   Если (const UE::Geometry::FDynamicMesh3* DynamicMesh = DataflowMesh->GetDynamicMesh())
72     Объявляет — const FName ComponentName = Instance.GetComponentName(TEXT("Mesh"));
74     Если (UDynamicMeshComponent* Component = OutComponents.AddNewComponent<UDynamicMeshComponent>(DataflowMesh->GetFName()))
76       Объявляет — UE::Geometry::FDynamicMesh3 MeshToSet = *DynamicMesh;
77       Вызывает Component->SetMesh(MoveTemp(MeshToSet))
79       Объявляет — const TArray<TObjectPtr<UMaterialInterface>>& Materials = DataflowMesh->GetMaterials();
80       Цикл — for (int32 Index = 0; Index < Materials.Num(); ++Index)
82         Вызывает Component->SetMaterial(Index, Materials[Index])
```

<a id="sym-133399"></a>

## UE::Dataflow::Private::FDynamicMeshArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 94 · prototype

```
UE::Dataflow::Private::FDynamicMeshArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TArray<TObjectPtr<UDynamicMesh>>,DynamicMeshArray)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133400"></a>

## UE::Dataflow::Private::FDynamicMeshArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 95 · prototype

```
UE::Dataflow::Private::FDynamicMeshArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Surface)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133401"></a>

## UE::Dataflow::Private::FDynamicMeshArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 96 · prototype

```
UE::Dataflow::Private::FDynamicMeshArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133402"></a>

## UE::Dataflow::Private::FDynamicMeshArraySurfaceRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 98 · function

```
void UE::Dataflow::Private::FDynamicMeshArraySurfaceRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 98–114

```
100 Объявляет — const TArray<TObjectPtr<UDynamicMesh>>& DynamicMeshArray = GetDynamicMeshArray(Instance, {});
102 Перебор — for (const TObjectPtr<UDynamicMesh>& DynamicMesh : DynamicMeshArray)
104   Если (DynamicMesh)
106     Объявляет — const FName ComponentName = Instance.GetComponentName(DynamicMesh->GetFName());
108     Если (UDynamicMeshComponent* Component = OutComponents.AddNewComponent<UDynamicMeshComponent>(ComponentName))
110       Вызывает Component->SetDynamicMesh(DynamicMesh)
```

<a id="sym-133403"></a>

## UE::Dataflow::Private::FDynamicMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 121 · prototype

```
UE::Dataflow::Private::FDynamicMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TObjectPtr<UDynamicMesh>,DynamicMesh)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133404"></a>

## UE::Dataflow::Private::FDynamicMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 122 · prototype

```
UE::Dataflow::Private::FDynamicMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Uvs)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133405"></a>

## UE::Dataflow::Private::FDynamicMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 123 · prototype

```
UE::Dataflow::Private::FDynamicMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstructionUVViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133406"></a>

## UE::Dataflow::Private::FDynamicMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 124 · prototype

```
UE::Dataflow::Private::FDynamicMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS(UDataflowUVsRenderSettings)
```

[Одноимённые определения макроса](macros.md#macro-1914)

<a id="sym-133407"></a>

## UE::Dataflow::Private::FDynamicMeshUvsRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 126 · function

```
void UE::Dataflow::Private::FDynamicMeshUvsRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 126–137

```
128 Объявляет — const UDataflowUVsRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowUVsRenderSettings>();
130 Если (const TObjectPtr<UDynamicMesh> DynamicMesh = GetDynamicMesh(Instance, nullptr))
132   Объявляет — const int32 UVChannel = Settings ? Settings->GetUVChannel(Rendering::GetUVChannelFromInstance(Instance)) : 0;
135   Вызывает Rendering::AddUvDynamicMeshComponent(DynamicMesh->GetMeshRef(), UVChannel, OutComponents)
```

<a id="sym-133408"></a>

## UE::Dataflow::Private::FDataflowMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 144 · prototype

```
UE::Dataflow::Private::FDataflowMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TObjectPtr<UDataflowMesh>,DataflowMesh)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133409"></a>

## UE::Dataflow::Private::FDataflowMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 145 · prototype

```
UE::Dataflow::Private::FDataflowMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Uvs)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133410"></a>

## UE::Dataflow::Private::FDataflowMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 146 · prototype

```
UE::Dataflow::Private::FDataflowMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstructionUVViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133411"></a>

## UE::Dataflow::Private::FDataflowMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 147 · prototype

```
UE::Dataflow::Private::FDataflowMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS(UDataflowUVsRenderSettings)
```

[Одноимённые определения макроса](macros.md#macro-1914)

<a id="sym-133412"></a>

## UE::Dataflow::Private::FDataflowMeshUvsRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 149 · function

```
void UE::Dataflow::Private::FDataflowMeshUvsRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 149–163

```
151 Объявляет — const UDataflowUVsRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowUVsRenderSettings>();
153 Если (const TObjectPtr<UDataflowMesh> DataflowMesh = GetDataflowMesh(Instance, nullptr))
155   Если (const UE::Geometry::FDynamicMesh3* DynamicMesh = DataflowMesh->GetDynamicMesh())
157     Объявляет — const int32 UVChannel = Settings ? Settings->GetUVChannel(Rendering::GetUVChannelFromInstance(Instance)) : 0;
160     Вызывает Rendering::AddUvDynamicMeshComponent(*DynamicMesh, UVChannel, OutComponents)
```

<a id="sym-133413"></a>

## UE::Dataflow::Private::RegisterDynamicMeshRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.cpp, строка 168 · function

```
void UE::Dataflow::Private::RegisterDynamicMeshRenderableTypes()
```

AST · строки 168–175

```
170 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FDynamicMeshSurfaceRenderableType)
171 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FDataflowMeshSurfaceRenderableType)
172 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FDynamicMeshArraySurfaceRenderableType)
173 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FDynamicMeshUvsRenderableType)
174 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FDataflowMeshUvsRenderableType)
```

<a id="sym-133414"></a>

## UE::Dataflow::Private::RegisterDynamicMeshRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowDynamicMeshRenderableType.h, строка 7 · prototype

```
void UE::Dataflow::Private::RegisterDynamicMeshRenderableTypes()
```

[Разбор связанной реализации](symbols-0134.md#sym-133413)

<a id="sym-133415"></a>

## UE::Dataflow::Private::FGeometryCollectionProximityRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionProximityRenderableType.cpp, строка 34 · prototype

```
UE::Dataflow::Private::FGeometryCollectionProximityRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FManagedArrayCollection,Collection)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133416"></a>

## UE::Dataflow::Private::FGeometryCollectionProximityRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionProximityRenderableType.cpp, строка 35 · prototype

```
UE::Dataflow::Private::FGeometryCollectionProximityRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Proximity)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133417"></a>

## UE::Dataflow::Private::FGeometryCollectionProximityRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionProximityRenderableType.cpp, строка 36 · prototype

```
UE::Dataflow::Private::FGeometryCollectionProximityRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133418"></a>

## UE::Dataflow::Private::FGeometryCollectionProximityRenderableType::GetSettingsClasses

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionProximityRenderableType.cpp, строка 38 · function

```
void UE::Dataflow::Private::FGeometryCollectionProximityRenderableType::GetSettingsClasses(TArray<const UClass * > & OutArray) const
```

AST · строки 38–42

```
40 Вызывает OutArray.Add(UDataflowExplodedViewRenderSettings::StaticClass())
41 Вызывает OutArray.Add(UDataflowGeometryCollectionProximityRenderSettings::StaticClass())
```

<a id="sym-133419"></a>

## UE::Dataflow::Private::FGeometryCollectionProximityRenderableType::FGeometryCollectionProximityRenderableType

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionProximityRenderableType.cpp, строка 45 · function

```
UE::Dataflow::Private::FGeometryCollectionProximityRenderableType::FGeometryCollectionProximityRenderableType()
```

AST · строки 45–51

```
47 Объявляет — constexpr bool bDepthTested = false;
48 Записывает в Material значение (bDepthTested) ? LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/PointSetComponentMaterial")) : LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/PointSetOverlaidComponentMaterial"))
```

<a id="sym-133420"></a>

## UE::Dataflow::Private::FGeometryCollectionProximityRenderableType::CanRender

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionProximityRenderableType.cpp, строка 54 · function

```
bool UE::Dataflow::Private::FGeometryCollectionProximityRenderableType::CanRender(const FRenderableTypeInstance & Instance) const
```

AST · строки 54–59

```
56 Объявляет — const FManagedArrayCollection& Collection = GetCollection(Instance);
57 Возвращает Collection.HasAttribute(ProximityAttributeName, FGeometryCollection::GeometryGroup) && Collection.HasAttribute(BoundingBoxAttributeName, FGeometryCollection::GeometryGroup)
```

<a id="sym-133421"></a>

## UE::Dataflow::Private::FGeometryCollectionProximityRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionProximityRenderableType.cpp, строка 61 · function

```
void UE::Dataflow::Private::FGeometryCollectionProximityRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 61–161

```
63 Объявляет — const UDataflowGeometryCollectionProximityRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowGeometryCollectionProximityRenderSettings>();
64 Объявляет — const UDataflowExplodedViewRenderSettings* ExplodedViewSettings = Instance.GetTypedRenderSettings<UDataflowExplodedViewRenderSettings>();
66 Объявляет — const bool bShowCenters = Settings ? Settings->bShowCenters : true;
67 Объявляет — const bool bShowConnections = Settings ? Settings->bShowConnections : true;
69 Объявляет — const FManagedArrayCollection& Collection = GetCollection(Instance);
71 Если (Collection.HasAttribute(ProximityAttributeName, FGeometryCollection::GeometryGroup) && Collection.HasAttribute(BoundingBoxAttributeName, FGeometryCollection::GeometryGroup))
74   Объявляет — const GeometryCollection::Facades::FBoundsFacade BoundsFacade(Collection);
75   Объявляет — const TArray<FVector> CollectionSpaceCentroids = BoundsFacade.GetTransformCentroidsInCollectionSpace();
77   Объявляет — TArray<FVector> PerTransformOffsets;
78   Если (ExplodedViewSettings)
80     Вызывает ExplodedViewSettings->ComputePerTransformExplodedVectors(BoundsFacade, PerTransformOffsets)
83   Объявляет — const TManagedArray<TSet<int32>>& Proximity = Collection.GetAttribute<TSet<int32>>(ProximityAttributeName, FGeometryCollection::GeometryGroup);
84   Объявляет — const TManagedArray<int32>* GeometryToTransformIndex = Collection.FindAttributeTyped<int32>(FGeometryCollection::TransformIndexAttribute, FGeometryCollection::GeometryGroup);
86   Объявляет — const int32 NumGeometry = Collection.NumElements(FGeometryCollection::GeometryGroup);
87   Объявляет — TArray<FVector> Centers;
88   Если (bShowCenters)
90     Вызывает Centers.Reserve(CollectionSpaceCentroids.Num())
92   Объявляет — TArray<FVector> LineStarts;
93   Объявляет — TArray<FVector> LineEnds;
94   Если (bShowConnections)
97     Вызывает LineStarts.Reserve(CollectionSpaceCentroids.Num() * 2)
98     Вызывает LineEnds.Reserve(CollectionSpaceCentroids.Num() * 2)
101   Цикл — for (int32 GeoIndex = 0; GeoIndex < NumGeometry; ++GeoIndex)
103     Если (GeometryToTransformIndex && GeometryToTransformIndex->IsValidIndex(GeoIndex) && Proximity[GeoIndex].Num() > 0)
105       Объявляет — const int32 TransformIndex = (*GeometryToTransformIndex)[GeoIndex];
106       Объявляет — const FVector Offset = PerTransformOffsets.IsValidIndex(TransformIndex)? PerTransformOffsets[TransformIndex] : FVector::ZeroVector;
107       Объявляет — const FVector Center = Offset + (CollectionSpaceCentroids.IsValidIndex(TransformIndex) ? CollectionSpaceCentroids[TransformIndex] : FVector::ZeroVector);
109       Если (bShowCenters)
111         Вызывает Centers.Add(Center)
114       Если (bShowConnections)
116         Перебор — for (const int32 OtherGeoIndex : Proximity[GeoIndex])
118           Если (OtherGeoIndex > GeoIndex && GeometryToTransformIndex->IsValidIndex(OtherGeoIndex))
120             Объявляет — const int32 OtherTransformIndex = (*GeometryToTransformIndex)[OtherGeoIndex];
121             Объявляет — const FVector OtherOffset = PerTransformOffsets.IsValidIndex(OtherTransformIndex) ? PerTransformOffsets[OtherTransformIndex] : FVector::ZeroVector;
122             Объявляет — const FVector OtherCenter = OtherOffset + (CollectionSpaceCentroids.IsValidIndex(OtherTransformIndex) ? CollectionSpaceCentroids[OtherTransformIndex] : FVector::ZeroVector);
124             Вызывает LineStarts.Add(Center)
125             Вызывает LineEnds.Add(OtherCenter)
133   Если (bShowCenters && Centers.Num())
135     Объявляет — const FName PointComponentName = Instance.GetComponentName(TEXT("Connectivity_Points"));
137     Если (UPointSetComponent* PointComponent = OutComponents.AddNewComponent<UPointSetComponent>(PointComponentName))
139       Объявляет — const float PointSize = Settings ? Settings->PointSize : 15.0f;
140       Объявляет — const FColor PointColor = Settings ? Settings->PointColor : FColor::Blue;
142       Вызывает PointComponent->AddPoints(Centers, PointColor, PointSize)
143       Вызывает PointComponent->SetPointMaterial(Material)
147   Если (bShowConnections && LineStarts.Num() && LineStarts.Num() == LineEnds.Num())
149     Объявляет — const FName LineComponentName = Instance.GetComponentName(TEXT("Connectivity_Lines"));
151     Если (ULineSetComponent* LineComponent = OutComponents.AddNewComponent<ULineSetComponent>(LineComponentName))
153       Объявляет — const float LineThickness = Settings? Settings->LineThickness: 4.0f;
154       Объявляет — const FColor LineColor = Settings ? Settings->LineColor: FColor::Yellow;
156       Вызывает LineComponent->AddLines(LineStarts, LineEnds, LineColor, LineThickness)
157       Вызывает LineComponent->SetLineMaterial(Material)
```

<a id="sym-133422"></a>

## UE::Dataflow::Private::RegisterGeometryCollectionProximityRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionProximityRenderableType.cpp, строка 172 · function

```
void UE::Dataflow::Private::RegisterGeometryCollectionProximityRenderableTypes()
```

Передаёт управление UE_DATAFLOW_REGISTER_RENDERABLE_TYPE с аргументами FGeometryCollectionProximityRenderableType. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FGeometryCollectionProximityRenderableType)
```

<a id="sym-133423"></a>

## UE::Dataflow::Private::RegisterGeometryCollectionProximityRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionProximityRenderableType.h, строка 36 · prototype

```
void UE::Dataflow::Private::RegisterGeometryCollectionProximityRenderableTypes()
```

[Разбор связанной реализации](symbols-0134.md#sym-133422)

<a id="sym-133424"></a>

## GeometryCollectionSurfaceRenderableType::Private::AddLeavesToSelection

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 51 · function

```
void GeometryCollectionSurfaceRenderableType::Private::AddLeavesToSelection(int32 TransformIndex,const TManagedArray<TSet<int32>> & ChildrenAttribute,FDataflowSelection & OutSelection)
```

AST · строки 51–65

```
53 Объявляет — const TSet<int32>& Children = ChildrenAttribute[TransformIndex];
54 Если (Children.IsEmpty())
56   Вызывает OutSelection.SetSelected(TransformIndex)
58 Иначе
60   Перебор — for (const int32 Child : Children)
62     Вызывает AddLeavesToSelection(Child, ChildrenAttribute, OutSelection)
```

<a id="sym-133425"></a>

## GeometryCollectionSurfaceRenderableType::Private::AddLeavesToSelection

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 67 · function

```
void GeometryCollectionSurfaceRenderableType::Private::AddLeavesToSelection(const FManagedArrayCollection & Collection,const FDataflowSelection & InSelection,FDataflowSelection & OutSelection)
```

AST · строки 67–80

```
69 Если (const TManagedArray<TSet<int32>>* ChildrenAttributePtr = Collection.FindAttribute<TSet<int32>>(FTransformCollection::ChildrenAttribute, FTransformCollection::TransformGroup))
71   Объявляет — const int32 NumTransforms = ChildrenAttributePtr->Num();
72   Цикл — for (int32 TransformIndex = 0; TransformIndex < NumTransforms; ++TransformIndex)
74     Если (InSelection.IsSelected(TransformIndex))
76       Вызывает AddLeavesToSelection(TransformIndex, *ChildrenAttributePtr, OutSelection)
```

<a id="sym-133426"></a>

## GeometryCollectionSurfaceRenderableType::Private::GeometryCollectionToDynamicMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 82 · function

```
void GeometryCollectionSurfaceRenderableType::Private::GeometryCollectionToDynamicMesh(const FManagedArrayCollection & Collection,int32 TransformIndex,FDynamicMesh3 & OutMesh)
```

AST · строки 82–222

```
84 Объявляет — GeometryCollection::Facades::FCollectionMeshFacade MeshFacade(Collection);
85 Если (!MeshFacade.IsValid())
87   Завершает вызов без значения
90 Объявляет — const int32 GeometryIndex = MeshFacade.TransformToGeometryIndexAttribute.IsValidIndex(TransformIndex) ? MeshFacade.TransformToGeometryIndexAttribute[TransformIndex] : INDEX_NONE;
94 Если (GeometryIndex == INDEX_NONE)
96   Завершает вызов без значения
99 Объявляет — const int32 VtxStart = MeshFacade.VertexStartAttribute.IsValidIndex(GeometryIndex) ? MeshFacade.VertexStartAttribute[GeometryIndex] : 0;
102 Объявляет — const int32 VtxCount = MeshFacade.VertexCountAttribute.IsValidIndex(GeometryIndex) ? MeshFacade.VertexCountAttribute[GeometryIndex] : 0;
106 Если (VtxCount == 0)
108   Завершает вызов без значения
111 Объявляет — const int32 TriStart = MeshFacade.FaceStartAttribute.IsValidIndex(GeometryIndex) ? MeshFacade.FaceStartAttribute[GeometryIndex] : 0;
114 Объявляет — const int32 TriCount = MeshFacade.FaceCountAttribute.IsValidIndex(GeometryIndex) ? MeshFacade.FaceCountAttribute[GeometryIndex] : 0;
118 Если (TriCount == 0)
120   Завершает вызов без значения
123 Объявляет — int32 VisibleTriCount = TriCount;
124 Если (MeshFacade.VisibleAttribute.Num() >= TriStart + TriCount)
126   Объявляет — int32 NumVisible = 0;
127   Цикл — for (int32 Index = 0; Index < TriCount; ++Index)
129     Если (MeshFacade.VisibleAttribute.Get()[TriStart + Index])
131       Операция — ++NumVisible
134   Записывает в VisibleTriCount значение NumVisible
137 Если (VisibleTriCount == 0)
139   Завершает вызов без значения
142 Объявляет — TArrayView<const FIntVector> InTriangles = MeshFacade.GetTriangles(TransformIndex);
144 Объявляет — UE::Geometry::FDynamicMeshBulkEdit BulkEdit(OutMesh);
147 Вызывает BulkEdit.Initialize(VtxCount, VisibleTriCount, /*EdgeCount*/0)
150 Объявляет — constexpr int VertexBatchSize = 1000;
151 Объявляет — TArrayView<const FVector3f> InPositions = MeshFacade.GetVertexPositions(TransformIndex);
152 Вызывает ParallelFor(TEXT("CopyCollectionVerticesToDynamicMesh"), InPositions.Num(), VertexBatchSize, [&BulkEdit, &InPositions](int32 VertexIndex) { BulkEdit.SetVertex(VertexIndex, FVector(InPositions[VertexIndex])); })
159 Объявляет — int32 TriangleToAdd = 0;
160 Цикл — for (int32 TriangleIndex = 0; TriangleIndex < TriCount; ++TriangleIndex)
162   Объявляет — const UE::Geometry::FIndex3i LocalTriangle( InTriangles[TriangleIndex].X - VtxStart, InTriangles[TriangleIndex].Y - VtxStart, InTriangles[TriangleIndex].Z - VtxStart );
167   Объявляет — const int32 GlobalTriIndex = TriStart + TriangleIndex;
168   Объявляет — bool bIsVisible = true;
169   Если (MeshFacade.VisibleAttribute.IsValidIndex(GlobalTriIndex))
171     Записывает в bIsVisible значение MeshFacade.VisibleAttribute.Get()[GlobalTriIndex]
173   Если (bIsVisible)
175     Вызывает BulkEdit.SetTriVertexIndices(TriangleToAdd, LocalTriangle)
176     Операция — ++TriangleToAdd
178 Операция — ;
180 Вызывает OutMesh.EnableAttributes()
182 Объявляет — TArray<UE::Tasks::FTask> OtherTasks;
185 Если (MeshFacade.NormalAttribute.Num() >= (VtxStart + VtxCount))
187   Вызывает OtherTasks.Add( UE::Tasks::Launch(TEXT("CopyCollectionNormalsToDynamicMesh"), [&OutMesh, &VtxStart, &VtxCount, &InNormals = MeshFacade.NormalAttribute]() { OutMesh.EnableVertexNormals(FVector3f(FLinearColor::White)); for (int32 VertexIndex = 0; VertexIndex < VtxCount; ++VertexIndex) { OutMesh.SetVertexNormal(VertexIndex, InNormals[VtxStart+VertexIndex]); } }))
200 Если (MeshFacade.ColorAttribute.Num() >= (VtxStart + VtxCount))
202   Вызывает OtherTasks.Add( UE::Tasks::Launch(TEXT("CopyCollectionNormalsToDynamicMesh"), [&OutMesh, &VtxStart, &VtxCount, &InColors = MeshFacade.ColorAttribute]() { OutMesh.Attributes()->EnablePrimaryColors(); if (UE::Geometry::FDynamicMeshColorOverlay* ColorOverlay = OutMesh.Attributes()->PrimaryColors()) { ColorOverlay->CreatePerVertex(0.f); for (int32 VertexIndex = 0; VertexIndex < VtxCount; ++VertexIndex) { ColorOverlay->SetElement(VertexIndex, FVector4f(InColors[VtxStart+VertexIndex])); } } }))
218 Вызывает BulkEdit.Finalize()
220 Вызывает UE::Tasks::Wait(OtherTasks)
```

<a id="sym-133427"></a>

## GeometryCollectionSurfaceRenderableType::Private::GeometryCollectionToDynamicMesh::__anonc89e12590102

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 154 · function

```
GeometryCollectionSurfaceRenderableType::Private::GeometryCollectionToDynamicMesh::__anonc89e12590102(int32 VertexIndex)
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [&BulkEdit, &InPositions]
155 Вызывает BulkEdit.SetVertex(VertexIndex, FVector(InPositions[VertexIndex]))
```

<a id="sym-133428"></a>

## GeometryCollectionSurfaceRenderableType::Private::GeometryCollectionToDynamicMesh::__anonc89e12590202

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 190 · function

```
GeometryCollectionSurfaceRenderableType::Private::GeometryCollectionToDynamicMesh::__anonc89e12590202()
```

Лямбда AST · строки 190–196

```
189 Захват лямбды — [&OutMesh, &VtxStart, &VtxCount, &InNormals = MeshFacade.NormalAttribute]
191 Вызывает OutMesh.EnableVertexNormals(FVector3f(FLinearColor::White))
192 Цикл — for (int32 VertexIndex = 0; VertexIndex < VtxCount; ++VertexIndex)
194   Вызывает OutMesh.SetVertexNormal(VertexIndex, InNormals[VtxStart+VertexIndex])
```

<a id="sym-133429"></a>

## GeometryCollectionSurfaceRenderableType::Private::GeometryCollectionToDynamicMesh::__anonc89e12590302

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 205 · function

```
GeometryCollectionSurfaceRenderableType::Private::GeometryCollectionToDynamicMesh::__anonc89e12590302()
```

Лямбда AST · строки 205–215

```
204 Захват лямбды — [&OutMesh, &VtxStart, &VtxCount, &InColors = MeshFacade.ColorAttribute]
206 Вызывает OutMesh.Attributes()->EnablePrimaryColors()
207 Если (UE::Geometry::FDynamicMeshColorOverlay* ColorOverlay = OutMesh.Attributes()->PrimaryColors())
209   Вызывает ColorOverlay->CreatePerVertex(0.f)
210   Цикл — for (int32 VertexIndex = 0; VertexIndex < VtxCount; ++VertexIndex)
212     Вызывает ColorOverlay->SetElement(VertexIndex, FVector4f(InColors[VtxStart+VertexIndex]))
```

<a id="sym-133430"></a>

## UDataflowGeometryCollectionSurfaceRenderSettings::UDataflowGeometryCollectionSurfaceRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 226 · function

```
UDataflowGeometryCollectionSurfaceRenderSettings::UDataflowGeometryCollectionSurfaceRenderSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 226–241

```
226 Инициализирует — : Super(ObjectInitializer)
228 Записывает в SelectionMaterial значение LoadObject<UMaterialInterface>(nullptr, GeometryCollectionSurfaceRenderableType::Private::DefaultDataflowSelectionMaterialName)
230 Объявляет — constexpr bool bOnlyRGB = true;
231 Вызывает ColorRamp.SetColorAtTime(0.0f, FLinearColor::Black, bOnlyRGB)
232 Вызывает ColorRamp.SetColorAtTime(1.0f, FLinearColor::White, bOnlyRGB)
234 Ветка препроцессора — #if WITH_EDITOR
235   Вызывает ColorRamp.OnColorCurveChangedDelegate.AddWeakLambda(this, [this](const TArray<FRichCurve*>& CHangedCurves) { FPropertyChangedEvent PropertyChangedEvent(UDataflowGeometryCollectionSurfaceRenderSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDataflowGeometryCollectionSurfaceRenderSettings, ColorRamp))); PostEditChangeProperty(PropertyChangedEvent); })
```

<a id="sym-133431"></a>

## UDataflowGeometryCollectionSurfaceRenderSettings::UDataflowGeometryCollectionSurfaceRenderSettings::__anonc89e12590402

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 236 · function

```
UDataflowGeometryCollectionSurfaceRenderSettings::UDataflowGeometryCollectionSurfaceRenderSettings::__anonc89e12590402(const TArray<FRichCurve*>& CHangedCurves)
```

Лямбда AST · строки 236–239

```
235 Захват лямбды — [this]
237 Объявляет — FPropertyChangedEvent PropertyChangedEvent(UDataflowGeometryCollectionSurfaceRenderSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDataflowGeometryCollectionSurfaceRenderSettings, ColorRamp)));
238 Вызывает PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-133432"></a>

## UDataflowGeometryCollectionSurfaceRenderSettings::GetHashFromProperties

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 243 · function

```
const int32 UDataflowGeometryCollectionSurfaceRenderSettings::GetHashFromProperties() const
```

AST · строки 243–262

```
245 Объявляет — int32 TypeHash = 0;
246 Записывает в TypeHash значение HashCombine(TypeHash, GetTypeHash(bShowSelection))
247 Записывает в TypeHash значение HashCombine(TypeHash, GetTypeHash(SelectionMaterial))
248 Записывает в TypeHash значение HashCombine(TypeHash, GetTypeHash(bShowVertexAttributeAsVertexColor))
249 Записывает в TypeHash значение HashCombine(TypeHash, GetTypeHash(bUseVertexAttributeOverride))
250 Записывает в TypeHash значение HashCombine(TypeHash, GetTypeHash(VertexAttributeOverride))
251 Записывает в TypeHash значение HashCombine(TypeHash, GetTypeHash(bUseColorRamp))
253 Объявляет — const TArray<FRichCurveEditInfoConst> Curves = ColorRamp.GetCurves();
254 Перебор — for (const FRichCurveEditInfoConst& Curve : Curves)
256   Записывает в TypeHash значение HashCombine(TypeHash, GetTypeHash(Curve))
259 Записывает в TypeHash значение HashCombine(TypeHash, GetTypeHash(MaxCurveVertices))
261 Возвращает TypeHash
```

<a id="sym-133433"></a>

## UDataflowExplodedViewRenderSettings::ComputeExplodedVector

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 265 · function

```
FVector UDataflowExplodedViewRenderSettings::ComputeExplodedVector(const FVector & Point,const FVector & Center) const
```

AST · строки 265–271

```
267 Объявляет — FVector ExplodedVector = Point - Center - CenterOffset;
268 Вызывает ExplodedVector.Normalize()
269 Обновляет ExplodedVector операцией *= с Amount
270 Возвращает ExplodedVector
```

<a id="sym-133434"></a>

## UDataflowExplodedViewRenderSettings::ComputePerTransformExplodedVectors

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 273 · function

```
void UDataflowExplodedViewRenderSettings::ComputePerTransformExplodedVectors(const GeometryCollection::Facades::FBoundsFacade & BoundsFacade,TArray<FVector> & OutExplodedVectors) const
```

AST · строки 273–289

```
275 Если (bExplodedView)
277   Объявляет — const TArray<FVector> CollectionSpaceCentroids = BoundsFacade.GetTransformCentroidsInCollectionSpace();
278   Объявляет — const FBox CollectionSpaceBounds = BoundsFacade.GetBoundingBoxInCollectionSpace();
280   Объявляет — const int32 NumTransforms = CollectionSpaceCentroids.Num();
282   Вызывает OutExplodedVectors.Init(FVector::ZeroVector, NumTransforms)
283   Цикл — for (int32 TransformIndex = 0; TransformIndex < NumTransforms; ++TransformIndex)
285     Объявляет — const FVector TransformCentroid = CollectionSpaceCentroids[TransformIndex];
286     Записывает в OutExplodedVectors[TransformIndex] значение ComputeExplodedVector(TransformCentroid, CollectionSpaceBounds.GetCenter())
```

<a id="sym-133435"></a>

## UDataflowExplodedViewRenderSettings::ComputePerTransformExplodedVectors

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 291 · function

```
void UDataflowExplodedViewRenderSettings::ComputePerTransformExplodedVectors(const FManagedArrayCollection & Collection,TArray<FVector> & OutExplodedVectors) const
```

AST · строки 291–295

```
293 Объявляет — const GeometryCollection::Facades::FBoundsFacade BoundsFacade(Collection);
294 Вызывает ComputePerTransformExplodedVectors(BoundsFacade, OutExplodedVectors)
```

<a id="sym-133436"></a>

## UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 305 · prototype

```
UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FManagedArrayCollection,Collection)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133437"></a>

## UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 306 · prototype

```
UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Surface)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133438"></a>

## UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 307 · prototype

```
UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133439"></a>

## UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::GetSettingsClasses

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 309 · function

```
void UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::GetSettingsClasses(TArray<const UClass * > & OutArray) const
```

AST · строки 309–313

```
311 Вызывает OutArray.Add(UDataflowExplodedViewRenderSettings::StaticClass())
312 Вызывает OutArray.Add(UDataflowGeometryCollectionSurfaceRenderSettings::StaticClass())
```

<a id="sym-133440"></a>

## UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::CanRender

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 330 · function

```
bool UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::CanRender(const FRenderableTypeInstance & Instance) const
```

AST · строки 330–334

```
332 Объявляет — const FManagedArrayCollection& Collection = GetCollection(Instance);
333 Возвращает Collection.HasGroup(FGeometryCollection::GeometryGroup)
```

<a id="sym-133441"></a>

## UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 336 · function

```
void UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 336–628

```
339 Объявляет — const int32 NumComponentsAtStart = OutComponents.GetComponents().Num();
341 Объявляет — const UDataflowGeometryCollectionSurfaceRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowGeometryCollectionSurfaceRenderSettings>();
342 Объявляет — const UDataflowExplodedViewRenderSettings* ExplodedViewSettings = Instance.GetTypedRenderSettings<UDataflowExplodedViewRenderSettings>();
344 Объявляет — const bool bShowSelection = Settings ? Settings->bShowSelection : true;
346 Объявляет — const FManagedArrayCollection& Collection = GetCollection(Instance);
349 Объявляет — const TManagedArray<FTransform3f>* TransformAttribute = Collection.FindAttribute<FTransform3f>(FTransformCollection::TransformAttribute, FTransformCollection::TransformGroup);
350 Объявляет — const TManagedArray<int32>* TransformIndexAttribute = Collection.FindAttribute<int32>(FGeometryCollection::TransformIndexAttribute, FGeometryCollection::GeometryGroup);
351 Объявляет — const TManagedArray<FString>* BoneNameAttribute = Collection.FindAttribute<FString>(FTransformCollection::BoneNameAttribute, FTransformCollection::TransformGroup);
353 Объявляет — static const FName MeshArrayCacheName = TEXT("MeshArray");
354 Объявляет — static const FName SettingsHashCacheName = TEXT("SettingsHash");
355 Если (TransformAttribute && TransformIndexAttribute)
357   Объявляет — TArray<FDynamicMesh3> DynamicMeshes;
360   Объявляет — const int32 CachedSettingsHash = Instance.GetCachedValue<int32>(SettingsHashCacheName);
361   Объявляет — const int32 CurrentSettingsHash = Settings ? Settings->GetHashFromProperties() : 0;
362   Если (CachedSettingsHash == CurrentSettingsHash)
365     Если (Instance.HasUptoDateCachedValue(MeshArrayCacheName))
367       Объявляет — const TArray<FDynamicMesh3>& CachedDynamicMeshes = Instance.GetCachedValue<TArray<FDynamicMesh3>>(MeshArrayCacheName);
368       Вызывает DynamicMeshes.SetNum(CachedDynamicMeshes.Num())
371       Вызывает ParallelFor(DynamicMeshes.Num(), [&CachedDynamicMeshes, &DynamicMeshes](int32 Index) { DynamicMeshes[Index] = CachedDynamicMeshes[Index]; })
378   Если (DynamicMeshes.Num() != TransformAttribute->Num())
381     Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(Collection.NewCopy<FGeometryCollection>()))
383       Вызывает CullCurvesIfNeeded(*GeomCollection, Settings ? Settings->MaxCurveVertices : -1)
386       Вызывает DynamicMeshes.SetNum(TransformAttribute->Num())
388       Объявляет — TArrayView<const FTransform3f> BoneTransforms = MakeArrayView(TransformAttribute->GetConstArray());
391       Объявляет — const bool bShowAttributeIfAvailable = Settings ? Settings->bShowVertexAttributeAsVertexColor : true;
392       Если (bShowAttributeIfAvailable)
394         Объявляет — FDataflowNode::FAttributeKey AttributeKey;
395         Если (Settings && Settings->bUseVertexAttributeOverride)
397           Записывает в AttributeKey.AttributeName значение Settings ? FName(Settings->VertexAttributeOverride) : NAME_None
398           Записывает в AttributeKey.GroupName значение FGeometryCollection::VerticesGroup
400         Если (AttributeKey.AttributeName.IsNone())
402           Записывает в AttributeKey значение Instance.GetVertexAttributeToVisualize()
404         Вызывает TransferAttributeToVisualizeToVertexColor(*GeomCollection, AttributeKey, Settings)
408       Вызывает ParallelFor(DynamicMeshes.Num(), [&DynamicMeshes, &BoneTransforms, &GeomCollection](int32 TransformIndex) { if (GeomCollection && GeomCollection->TransformToGeometryIndex.IsValidIndex(TransformIndex)) { const int32 GeometryIndex = GeomCollection->TransformToGeometryIndex[TransformIndex]; FDynamicMesh3& DynamicMesh = DynamicMeshes[TransformIndex]; if (GeometryCollectionSurfaceRenderableType::Private::bFastDynamicMeshGeneration) { GeometryCollectionSurfaceRenderableType::Private::GeometryCollectionToDynamicMesh(*GeomCollection, TransformIndex, DynamicMesh); } else { TArrayView<const int32> TransformIndicesToConvert(&TransformIndex, 1); FTransform UnusedTransform; constexpr bool bWeldEdges = false; // disabling this as this can take 43% of the conversion time for large meshes //constexpr bool bAllowInvisible = false; //constexpr bool bCenterPivot = false; ::ConvertGeometryCollectionToDynamicMesh(DynamicMesh, UnusedTransform, false, *GeomCollection, bWeldEdges, BoneTransforms, true, TransformIndicesToConvert); //ConvertGeometryCollectionGeometryToDynamicMesh(*GeomCollection, GeometryIndex, bAllowInvisible, bCenterPivot, DynamicMesh, UnusedTransform); } } })
435     Вызывает Instance.CacheValue(DynamicMeshes, MeshArrayCacheName)
436     Вызывает Instance.CacheValue(CurrentSettingsHash, SettingsHashCacheName)
439   Объявляет — const FColor SelectionColor = FColor::Orange;
440   Объявляет — FSelection Selection;
441   Если (bShowSelection)
443     Вызывает GetSelection(Instance, Collection, Selection)
446   Объявляет — UMaterialInterface* SelectionMaterial = Settings ? Settings->SelectionMaterial.Get() : LoadObject<UMaterialInterface>(nullptr, GeometryCollectionSurfaceRenderableType::Private::DefaultDataflowSelectionMaterialName);
450   Объявляет — TArray<FVector> PerTransformOffsets;
451   Если (ExplodedViewSettings)
453     Вызывает ExplodedViewSettings->ComputePerTransformExplodedVectors(Collection, PerTransformOffsets)
456   Объявляет — const GeometryCollection::Facades::FCollectionTransformFacade TransformFacade(Collection);
459   Объявляет — static FName BaseParentName = TEXT("Collection");
460   Объявляет — UPrimitiveComponent* ParentComponent = OutComponents.AddNewComponent<UStaticMeshComponent>(BaseParentName);
461   Если (ParentComponent)
463     Объявляет — TMap<int32, UPrimitiveComponent*> TransformIndexToComponentMap;
465     Перебор — for (const int32 RootIndex : TransformFacade.GetRootIndices())
467       Вызывает AddComponentsForTransformIndex(Collection, RootIndex, ParentComponent, DynamicMeshes, Selection, SelectionMaterial, OutComponents, /*Out*/TransformIndexToComponentMap)
471     Если (ExplodedViewSettings && ExplodedViewSettings->bExplodedView)
473       Перебор — for (const TPair<int32, UPrimitiveComponent*>& Entry : TransformIndexToComponentMap)
475         Если (UPrimitiveComponent* Component = Entry.Value)
477           Если (PerTransformOffsets.IsValidIndex(Entry.Key))
479             Объявляет — const FTransform NewTransform(PerTransformOffsets[Entry.Key]);
480             Вызывает Component->SetWorldTransform(NewTransform)
488   Если (Selection.bValidVertexSelection)
490     Объявляет — const TManagedArray<FVector3f>* VertexAttribute = Collection.FindAttribute<FVector3f>(FGeometryCollection::VertexPositionAttribute, FGeometryCollection::VerticesGroup);
491     Объявляет — const TManagedArray<int32>* VertexToTransformIndex = Collection.FindAttribute<int32>(FGeometryCollection::VertexBoneMapAttribute, FGeometryCollection::VerticesGroup);
492     Объявляет — const TManagedArray<TSet<int32>>* Children = Collection.FindAttribute<TSet<int32>>(FGeometryCollection::ChildrenAttribute, FGeometryCollection::TransformGroup);
493     Если (VertexAttribute)
495       Объявляет — const TArray<FTransform> CollectionSpaceTransforms = TransformFacade.ComputeCollectionSpaceTransforms();
497       Объявляет — const int32 NumVertices = Selection.VertexSelection.Num();
498       Объявляет — TArray<FVector> Points;
499       Вызывает Points.Reserve(NumVertices)
501       Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
503         Если (Selection.VertexSelection.IsSelected(Index))
505           Объявляет — const int32 TransformIndex = VertexToTransformIndex ? (*VertexToTransformIndex)[Index] : INDEX_NONE;
506           Объявляет — const bool bIsCluster = (Children && (*Children)[TransformIndex].Num() > 0);
507           Если (!bIsCluster)
509             Объявляет — const FVector Offset = (PerTransformOffsets.IsValidIndex(TransformIndex)) ? PerTransformOffsets[TransformIndex] : FVector::ZeroVector;
511             Объявляет — const FTransform Transform = CollectionSpaceTransforms.IsValidIndex(TransformIndex) ? CollectionSpaceTransforms[TransformIndex] : FTransform::Identity;
512             Объявляет — const FVector LocalPoint = FVector((*VertexAttribute)[Index]);
513             Вызывает Points.Add(Transform.TransformPosition(LocalPoint) + Offset)
518       Объявляет — const FName PointComponentName = Instance.GetComponentName(TEXT("VertexSelection"));
520       Если (UPointSetComponent* PointComponent = OutComponents.AddNewComponent<UPointSetComponent>(PointComponentName))
522         Объявляет — constexpr float PointSize = 8.f;
523         Вызывает PointComponent->ReservePoints(Points.Num())
524         Вызывает PointComponent->AddPoints(Points, SelectionColor, PointSize)
525         Объявляет — UMaterialInterface* Material = LoadObject<UMaterialInterface>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/PointSetOverlaidComponentMaterial_Round"));
526         Вызывает PointComponent->SetMaterial(0, Material)
531   Если (Selection.bValidFaceSelection)
533     Объявляет — const TManagedArray<FVector3f>* VertexAttribute = Collection.FindAttribute<FVector3f>(FGeometryCollection::VertexPositionAttribute, FGeometryCollection::VerticesGroup);
534     Объявляет — const TManagedArray<FVector3f>* NormalAttribute = Collection.FindAttribute<FVector3f>(FGeometryCollection::VertexNormalAttribute, FGeometryCollection::VerticesGroup);
535     Объявляет — const TManagedArray<int32>* VertexToTransformIndex = Collection.FindAttribute<int32>(FGeometryCollection::VertexBoneMapAttribute, FGeometryCollection::VerticesGroup);
536     Объявляет — const TManagedArray<FIntVector>* TriangleAttribute = Collection.FindAttribute<FIntVector>(FGeometryCollection::FaceIndicesAttribute, FGeometryCollection::FacesGroup);
538     Если (VertexAttribute && NormalAttribute && TriangleAttribute)
540       Объявляет — const int32 NumSelected = Selection.FaceSelection.NumSelected();
541       Если (NumSelected > 0 && Selection.FaceSelection.Num() == TriangleAttribute->Num())
543         Объявляет — const TArray<FTransform> CollectionSpaceTransforms = TransformFacade.ComputeCollectionSpaceTransforms();
545         Объявляет — const FName TriangleComponentName = Instance.GetComponentName(TEXT("FaceSelection"));
546         Если (UTriangleSetComponent* TriangleComponent = OutComponents.AddNewComponent<UTriangleSetComponent>(TriangleComponentName))
548           Вызывает TriangleComponent->AddTriangles( 1 /*NumIndices*/, // number of time the lambda will be called [&VertexAttribute, &NormalAttribute, &VertexToTransformIndex, &TriangleAttribute, &Selection, &CollectionSpaceTransforms, &SelectionMaterial, &PerTransformOffsets] (int32 Iteration, TArray<FRenderableTriangle>& TrianglesOut) { auto GetPointFromIndex = [&VertexAttribute, &VertexToTransformIndex, &CollectionSpaceTransforms, &PerTransformOffsets](int32 VtxIdx) { if (VertexAttribute->IsValidIndex(VtxIdx)) { if (VertexToTransformIndex && VertexToTransformIndex->IsValidIndex(VtxIdx) && CollectionSpaceTransforms.IsValidIndex((*VertexToTransformIndex)[VtxIdx])) { const int32 TransformIndex = (*VertexToTransformIndex)[VtxIdx]; const FVector Offset = (PerTransformOffsets.IsValidIndex(TransformIndex)) ? PerTransformOffsets[TransformIndex] : FVector::ZeroVector; const FTransform Transform = CollectionSpaceTransforms[TransformIndex]; return Transform.TransformPosition(FVector((*VertexAttribute)[VtxIdx])) + Offset; } return FVector((*VertexAttribute)[VtxIdx]); } return FVector::ZeroVector; }; for (int32 TriIdx = 0; TriIdx < TriangleAttribute->Num(); ++TriIdx) { if (Selection.FaceSelection.IsSelected(TriIdx)) { const FIntVector& Tri = (*TriangleAttribute)[TriIdx]; const FVector Vtx0 = GetPointFromIndex(Tri[0]); const FVector Vtx1 = GetPointFromIndex(Tri[1]); const FVector Vtx2 = GetPointFromIndex(Tri[2]); FRenderableTriangle TriangleToAdd; TriangleToAdd.Material = SelectionMaterial; TriangleToAdd.Vertex0.Position = Vtx0; TriangleToAdd.Vertex0.Normal = FVector((*NormalAttribute)[Tri[0]]); TriangleToAdd.Vertex0.Color = FColor::White; TriangleToAdd.Vertex1.Position = Vtx1; TriangleToAdd.Vertex1.Color = FColor::White; TriangleToAdd.Vertex1.Normal = FVector((*NormalAttribute)[Tri[1]]); TriangleToAdd.Vertex2.Position = Vtx2; TriangleToAdd.Vertex2.Color = FColor::White; TriangleToAdd.Vertex2.Normal = FVector((*NormalAttribute)[Tri[2]]); TrianglesOut.Add(TriangleToAdd); } } }, NumSelected /*TrianglesPerIndexHint*/ )
595           Вызывает TriangleComponent->SetMaterial(0, SelectionMaterial)
596           Вызывает TriangleComponent->SetOverlayMaterial(SelectionMaterial)
604   Если (Selection.bValidCurveSelection)
606     Объявляет — const FName LineComponentName = Instance.GetComponentName(TEXT("CurveSelection"));
608     Если (ULineSetComponent* LineComponent = OutComponents.AddNewComponent<ULineSetComponent>(LineComponentName))
610       Объявляет — GeometryCollection::Facades::FCollectionCurveGeometryFacade CurveFacade(Collection);
611       Объявляет — const int32 NumCurves = CurveFacade.GetNumCurves();
612       Объявляет — TArray<FVector3f> CurvePositions;
613       Цикл — for (int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
615         Если (Selection.CurveSelection.IsSelected(CurveIndex))
617           Вызывает CurveFacade.GetCurvePointPositions(CurveIndex, CurvePositions)
618           Цикл — for (int32 PointIndex = 1; PointIndex < CurvePositions.Num(); ++PointIndex)
620             Вызывает LineComponent->AddLine(FVector(CurvePositions[PointIndex - 1]), FVector(CurvePositions[PointIndex]), SelectionColor, 3.0f)
624       Вызывает LineComponent->SetLineMaterial(LoadObject<UMaterialInterface>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/LineSetOverlaidComponentMaterial")))
```

<a id="sym-133442"></a>

## UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::GetPrimitiveComponents::__anonc89e12590502

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 373 · function

```
UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::GetPrimitiveComponents::__anonc89e12590502(int32 Index)
```

Лямбда AST · строки 373–375

```
372 Захват лямбды — [&CachedDynamicMeshes, &DynamicMeshes]
374 Записывает в DynamicMeshes[Index] значение CachedDynamicMeshes[Index]
```

<a id="sym-133443"></a>

## UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::GetPrimitiveComponents::__anonc89e12590602

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 410 · function

```
UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::GetPrimitiveComponents::__anonc89e12590602(int32 TransformIndex)
```

Лямбда AST · строки 410–433

```
409 Захват лямбды — [&DynamicMeshes, &BoneTransforms, &GeomCollection]
411 Если (GeomCollection && GeomCollection->TransformToGeometryIndex.IsValidIndex(TransformIndex))
413   Объявляет — const int32 GeometryIndex = GeomCollection->TransformToGeometryIndex[TransformIndex];
414   Объявляет — FDynamicMesh3& DynamicMesh = DynamicMeshes[TransformIndex];
416   Если (GeometryCollectionSurfaceRenderableType::Private::bFastDynamicMeshGeneration)
418     Вызывает GeometryCollectionSurfaceRenderableType::Private::GeometryCollectionToDynamicMesh(*GeomCollection, TransformIndex, DynamicMesh)
420   Иначе
422     Объявляет — TArrayView<const int32> TransformIndicesToConvert(&TransformIndex, 1);
424     Объявляет — FTransform UnusedTransform;
425     Объявляет — constexpr bool bWeldEdges = false;
429     Вызывает ::ConvertGeometryCollectionToDynamicMesh(DynamicMesh, UnusedTransform, false, *GeomCollection, bWeldEdges, BoneTransforms, true, TransformIndicesToConvert)
```

<a id="sym-133444"></a>

## UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::GetPrimitiveComponents::__anonc89e12590702

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 552 · function

```
UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::GetPrimitiveComponents::__anonc89e12590702(int32 Iteration, TArray<FRenderableTriangle>& TrianglesOut)
```

Лямбда AST · строки 552–592

```
550 Захват лямбды — [&VertexAttribute, &NormalAttribute, &VertexToTransformIndex, &TriangleAttribute, &Selection, &CollectionSpaceTransforms, &SelectionMaterial, &PerTransformOffsets]
553 Объявляет — auto GetPointFromIndex = [&VertexAttribute, &VertexToTransformIndex, &CollectionSpaceTransforms, &PerTransformOffsets](int32 VtxIdx) { if (VertexAttribute->IsValidIndex(VtxIdx)) { if (VertexToTransformIndex && VertexToTransformIndex->IsValidIndex(VtxIdx) && CollectionSpaceTransforms.IsValidIndex((*VertexToTransformIndex)[VtxIdx])) { const int32 TransformIndex = (*VertexToTransformIndex)[VtxIdx]; const FVector Offset = (PerTransformOffsets.IsValidIndex(TransformIndex)) ? PerTransformOffsets[TransformIndex] : FVector::ZeroVector; const FTransform Transform = CollectionSpaceTransforms[TransformIndex]; return Transform.TransformPosition(FVector((*VertexAttribute)[VtxIdx])) + Offset; } return FVector((*VertexAttribute)[VtxIdx]); } return FVector::ZeroVector; };
569 Цикл — for (int32 TriIdx = 0; TriIdx < TriangleAttribute->Num(); ++TriIdx)
571   Если (Selection.FaceSelection.IsSelected(TriIdx))
573     Объявляет — const FIntVector& Tri = (*TriangleAttribute)[TriIdx];
574     Объявляет — const FVector Vtx0 = GetPointFromIndex(Tri[0]);
575     Объявляет — const FVector Vtx1 = GetPointFromIndex(Tri[1]);
576     Объявляет — const FVector Vtx2 = GetPointFromIndex(Tri[2]);
578     Объявляет — FRenderableTriangle TriangleToAdd;
579     Записывает в TriangleToAdd.Material значение SelectionMaterial
580     Записывает в TriangleToAdd.Vertex0.Position значение Vtx0
581     Записывает в TriangleToAdd.Vertex0.Normal значение FVector((*NormalAttribute)[Tri[0]])
582     Записывает в TriangleToAdd.Vertex0.Color значение FColor::White
583     Записывает в TriangleToAdd.Vertex1.Position значение Vtx1
584     Записывает в TriangleToAdd.Vertex1.Color значение FColor::White
585     Записывает в TriangleToAdd.Vertex1.Normal значение FVector((*NormalAttribute)[Tri[1]])
586     Записывает в TriangleToAdd.Vertex2.Position значение Vtx2
587     Записывает в TriangleToAdd.Vertex2.Color значение FColor::White
588     Записывает в TriangleToAdd.Vertex2.Normal значение FVector((*NormalAttribute)[Tri[2]])
589     Вызывает TrianglesOut.Add(TriangleToAdd)
```

<a id="sym-133445"></a>

## UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::GetPrimitiveComponents::__anonc89e12590702::__anonc89e12590802

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 554 · function

```
UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::GetPrimitiveComponents::__anonc89e12590702::__anonc89e12590802(int32 VtxIdx)
```

Лямбда AST · строки 554–567

```
553 Захват лямбды — [&VertexAttribute, &VertexToTransformIndex, &CollectionSpaceTransforms, &PerTransformOffsets]
555 Если (VertexAttribute->IsValidIndex(VtxIdx))
557   Если (VertexToTransformIndex && VertexToTransformIndex->IsValidIndex(VtxIdx) && CollectionSpaceTransforms.IsValidIndex((*VertexToTransformIndex)[VtxIdx]))
559     Объявляет — const int32 TransformIndex = (*VertexToTransformIndex)[VtxIdx];
560     Объявляет — const FVector Offset = (PerTransformOffsets.IsValidIndex(TransformIndex)) ? PerTransformOffsets[TransformIndex] : FVector::ZeroVector;
561     Объявляет — const FTransform Transform = CollectionSpaceTransforms[TransformIndex];
562     Возвращает Transform.TransformPosition(FVector((*VertexAttribute)[VtxIdx])) + Offset
564   Возвращает FVector((*VertexAttribute)[VtxIdx])
566 Возвращает FVector::ZeroVector
```

<a id="sym-133446"></a>

## UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::AddComponentsForTransformIndex

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 630 · function

```
void UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::AddComponentsForTransformIndex(const FManagedArrayCollection & Collection,const int32 TransformIndex,UPrimitiveComponent * ParentComponent,TArray<FDynamicMesh3> & DynamicMeshes,const FSelection & Selection,UMaterialInterface * SelectionMaterial,FRenderableComponents & OutComponents,TMap<int32,UPrimitiveComponent * > & OutTransformIndexToComponentMap) const
```

AST · строки 630–678

```
641 Объявляет — const TManagedArray<FString>* BoneNameAttributePtr = Collection.FindAttribute<FString>(FTransformCollection::BoneNameAttribute, FTransformCollection::TransformGroup);
642 Объявляет — const TManagedArray<TSet<int32>>* ChildrenAttributePtr = Collection.FindAttribute<TSet<int32>>(FTransformCollection::ChildrenAttribute, FTransformCollection::TransformGroup);
643 Если (BoneNameAttributePtr && ChildrenAttributePtr)
646   Объявляет — static const FString DefaultClusterString = TEXT("Cluster");
647   Объявляет — static const FString DefaultLeafString = TEXT("Leaf");
648   Объявляет — const FString BoneTypeString = ((*ChildrenAttributePtr)[TransformIndex].Num() == 0)? DefaultClusterString: DefaultLeafString;
649   Объявляет — const FName ComponentName = FName(FString::Printf(TEXT("[%03d]_[%s]_GC_%s"), TransformIndex, *BoneTypeString, *(*BoneNameAttributePtr)[TransformIndex]));
651   Если (UDynamicMeshComponent* Component = OutComponents.AddNewComponent<UDynamicMeshComponent>(ComponentName, ParentComponent))
653     Вызывает OutTransformIndexToComponentMap.Add(TransformIndex, Component)
655     Вызывает Component->SetCastShadow(false)
656     Вызывает Component->SetMesh(MoveTemp(DynamicMeshes[TransformIndex]))
657     Если (Selection.bValidTransformSelection && Selection.TransformSelection.IsSelected(TransformIndex))
659       Вызывает Component->SetOverrideRenderMaterial(SelectionMaterial)
661     Иначе
663       Вызывает Component->SetOverrideRenderMaterial(FDataflowEditorStyle::Get().VertexMaterial)
667     Объявляет — const TSet<int32>& Children = (*ChildrenAttributePtr)[TransformIndex];
668     Если (Children.Num() == 0)
670       Завершает вызов без значения
672     Перебор — for (const int32& ChildTransformIndex : Children)
674       Вызывает AddComponentsForTransformIndex(Collection, ChildTransformIndex, Component, DynamicMeshes, Selection, SelectionMaterial, OutComponents, OutTransformIndexToComponentMap)
```

<a id="sym-133447"></a>

## UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::GetSelection

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 680 · function

```
void UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::GetSelection(const FRenderableTypeInstance & Instance,const FManagedArrayCollection & Collection,FSelection & OutSelection) const
```

AST · строки 680–723

```
685 Записывает в OutSelection значение FSelection()
687 Объявляет — FDataflowSelection Selection;
688 Вызывает Instance.GetSelectionToVisualize(Selection)
689 Если (!Selection.IsValidForCollection(Collection))
691   Объявляет — FDataflowSelection DefaultValue;
692   Записывает в Selection значение Instance.GetOutputValueByType<FDataflowSelectionTypes>(DefaultValue)
694 Если (!Selection.IsValidForCollection(Collection))
696   Завершает вызов без значения
698 Если (Selection.AnySelected())
700   Объявляет — const FName GroupName = Selection.GetGroupName();
701   Если (GroupName == FDataflowTransformSelection::TransformGroupName)
703     Вызывает OutSelection.TransformSelection.Initialize(Selection)
704     Вызывает GeometryCollectionSurfaceRenderableType::Private::AddLeavesToSelection(Collection, Selection, OutSelection.TransformSelection)
705     Записывает в OutSelection.bValidTransformSelection значение true
707   Иначе
707     Если (GroupName == FDataflowVertexSelection::VerticesGroupName)
709       Вызывает OutSelection.VertexSelection.Initialize(Selection)
710       Записывает в OutSelection.bValidVertexSelection значение true
712     Иначе
712       Если (GroupName == FDataflowFaceSelection::FacesGroupName)
714         Вызывает OutSelection.FaceSelection.Initialize(Selection)
715         Записывает в OutSelection.bValidFaceSelection значение true
717       Иначе
717         Если (GroupName == FDataflowCurveSelection::CurveGroupName)
719           Вызывает OutSelection.CurveSelection.Initialize(Selection)
720           Записывает в OutSelection.bValidCurveSelection значение true
```

<a id="sym-133448"></a>

## UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::TransferTypedAttributeVertexColor

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 726 · function

```
void UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::TransferTypedAttributeVertexColor(FGeometryCollection & GeomCollection,const FDataflowNode::FAttributeKey & ValueAttributeKey,const UDataflowGeometryCollectionSurfaceRenderSettings * Settings,const T & DefaultValue) const
```

AST · строки 726–791

```
728 Объявляет — TManagedArray<FLinearColor>* ColorAttribute = GeomCollection.FindAttributeTyped<FLinearColor>(FGeometryCollection::ColorAttribute, FGeometryCollection::VerticesGroup);
729 Объявляет — const TManagedArray<T>* ValueAttribute = GeomCollection.FindAttributeTyped<T>(ValueAttributeKey.AttributeName, ValueAttributeKey.GroupName);
730 Если (ColorAttribute && ValueAttribute && ValueAttribute->Num() == ColorAttribute->Num())
732   Объявляет — static const FLinearColorRamp EmptyColorRamp;
734   Объявляет — const FLinearColorRamp& ColorRamp = Settings ? Settings->ColorRamp : EmptyColorRamp;
735   Объявляет — const bool bRemapValue = (Settings && !ColorRamp.IsEmpty()) ? Settings->bUseColorRamp : false;
737   Объявляет — const int32 NumVertices = ColorAttribute->Num();
739   Объявляет — T MaxValue = DefaultValue;
740   Объявляет — T MinValue = DefaultValue;
741   Объявляет — T Range = DefaultValue;
742   Если (std::is_same_v<T, int32>)
744     Если (const int32* MaxValuePtr = Algo::MaxElement(*ValueAttribute))
746       Записывает в MaxValue значение *MaxValuePtr
748     Если (const int32* MinValuePtr = Algo::MinElement(*ValueAttribute))
750       Записывает в MinValue значение *MinValuePtr
752     Записывает в Range значение (MaxValue - MinValue)
755   Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
757     Объявляет — const T& Value = (*ValueAttribute)[Index];
758     Если (std::is_same_v<T, float> || std::is_same_v<T, double>)
760       Записывает в (*ColorAttribute)[Index] значение bRemapValue ? ColorRamp.GetLinearColorValue(Value) : FLinearColor(Value, Value, Value)
764     Иначе
764       Если (std::is_same_v<T, bool>)
766         Объявляет — const float FloatValue = Value ? 1.0f : 0.0f;
767         Записывает в (*ColorAttribute)[Index] значение bRemapValue ? ColorRamp.GetLinearColorValue(Value) : FLinearColor(FloatValue, FloatValue, FloatValue)
771       Иначе
771         Если (std::is_same_v<T, int32>)
773           Объявляет — const float Multiplier = (Range == 0) ? 1.f : (1.f / Range);
774           Объявляет — const float NormalizedValue{ (Value - MinValue) * Multiplier };
775           Записывает в (*ColorAttribute)[Index] значение bRemapValue ? ColorRamp.GetLinearColorValue(NormalizedValue) : FLinearColor(NormalizedValue, NormalizedValue, NormalizedValue)
779         Иначе
779           Если (std::is_same_v<T, FVector3f> || std::is_same_v<T, FVector3d>)
781             Объявляет — FVector3d NormalizedValue{Value};
782             Вызывает NormalizedValue.Normalize()
783             Записывает в (*ColorAttribute)[Index] значение FLinearColor(NormalizedValue)
785           Иначе
785             Если (std::is_same_v<T, FLinearColor>)
787               Записывает в (*ColorAttribute)[Index] значение Value
```

<a id="sym-133449"></a>

## UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::TransferAttributeToVisualizeToVertexColor

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 793 · function

```
void UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::TransferAttributeToVisualizeToVertexColor(FGeometryCollection & GeomCollection,const FDataflowNode::FAttributeKey & ValueAttributeKey,const UDataflowGeometryCollectionSurfaceRenderSettings * Settings) const
```

AST · строки 793–825

```
795 Если (ValueAttributeKey.AttributeName.IsNone() || ValueAttributeKey.GroupName.IsNone())
797   Завершает вызов без значения
799 Объявляет — const FManagedArrayCollection::EArrayType AttributeType = GeomCollection.GetAttributeType(ValueAttributeKey.AttributeName, ValueAttributeKey.GroupName);
800 Выбор ветви — switch (AttributeType)
802   Ветка FManagedArrayCollection::EArrayType::FFloatType
803     Вызывает TransferTypedAttributeVertexColor<float>(GeomCollection, ValueAttributeKey, Settings, 0.f)
804     Выходит из ближайшего цикла или switch — break;
805   Ветка FManagedArrayCollection::EArrayType::FDoubleType
806     Вызывает TransferTypedAttributeVertexColor<double>(GeomCollection, ValueAttributeKey, Settings, 0.0)
807     Выходит из ближайшего цикла или switch — break;
808   Ветка FManagedArrayCollection::EArrayType::FVectorType
809     Вызывает TransferTypedAttributeVertexColor<FVector3f>(GeomCollection, ValueAttributeKey, Settings, FVector3f::ZeroVector)
810     Выходит из ближайшего цикла или switch — break;
811   Ветка FManagedArrayCollection::EArrayType::FVector3dType
812     Вызывает TransferTypedAttributeVertexColor<FVector3d>(GeomCollection, ValueAttributeKey, Settings, FVector3d::ZeroVector)
813     Выходит из ближайшего цикла или switch — break;
814   Ветка FManagedArrayCollection::EArrayType::FInt32Type
815     Вызывает TransferTypedAttributeVertexColor<int32>(GeomCollection, ValueAttributeKey, Settings, 0)
816     Выходит из ближайшего цикла или switch — break;
817   Ветка FManagedArrayCollection::EArrayType::FBoolType
818     Вызывает TransferTypedAttributeVertexColor<bool>(GeomCollection, ValueAttributeKey, Settings, false)
819     Выходит из ближайшего цикла или switch — break;
820   Ветка FManagedArrayCollection::EArrayType::FLinearColorType
821     Вызывает TransferTypedAttributeVertexColor<FLinearColor>(GeomCollection, ValueAttributeKey, Settings, FColor::Black)
822     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-133450"></a>

## UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::CullCurvesIfNeeded

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 827 · function

```
void UE::Dataflow::Private::FGeometryCollectionSurfaceRenderableType::CullCurvesIfNeeded(FGeometryCollection & GeomCollection,int32 MaxCurveVerticesFromSettings) const
```

AST · строки 827–874

```
831 Объявляет — const int32 NumVertices = GeomCollection.NumElements(FGeometryCollection::VerticesGroup);
833 Объявляет — float CullingRatio = 0.0f;
834 Если (MaxCurveVerticesFromSettings > 0 && NumVertices > MaxCurveVerticesFromSettings)
836   Записывает в CullingRatio значение 1.0 - FMath::Clamp((float)MaxCurveVerticesFromSettings / (float)NumVertices, 0, 1)
839 Объявляет — GeometryCollection::Facades::FCollectionCurveGeometryFacade CurveFacade(GeomCollection);
840 Объявляет — const bool bHasCurves = CurveFacade.IsValid();
841 Если (bHasCurves)
843   Объявляет — TManagedArray<bool>& FaceVisible = GeomCollection.AddAttribute<bool>(FGeometryCollection::FaceVisibleAttribute, FGeometryCollection::FacesGroup);
845   Объявляет — FRandomStream Random(0);
848   Объявляет — const TArray<int32>& CurvePointOffsets = CurveFacade.GetCurvePointOffsets();
849   Объявляет — int32 StartFace = 0;
850   Объявляет — const int32 NumCurves = CurvePointOffsets.Num();
851   Цикл — for (int32 CurveIndex = 0; CurveIndex < NumCurves; ++CurveIndex)
853     Объявляет — const float CurveRand = Random.GetFraction();
854     Объявляет — const bool bCurveVisible = (CurveRand >= CullingRatio);
856     Объявляет — const int32 CurvPointIndex = CurvePointOffsets[CurveIndex];
857     Объявляет — const int32 PrevPointIndex = (CurveIndex > 0) ? CurvePointOffsets[CurveIndex - 1] : 0;
858     Объявляет — const int32 CurveLength = FMath::Max(0, CurvPointIndex - PrevPointIndex);
859     Если (CurveLength > 0)
861       Объявляет — const int32 CurveNumFaces = (CurveLength - 1) * 2;
862       Цикл — for (int32 FaceIndex = 0; FaceIndex < CurveNumFaces; ++FaceIndex)
864         Объявляет — const int32 GlobalFaceIndex = StartFace + FaceIndex;
865         Если (FaceVisible.IsValidIndex(GlobalFaceIndex))
867           Записывает в FaceVisible[GlobalFaceIndex] значение bCurveVisible
870       Обновляет StartFace операцией += с CurveNumFaces
```

<a id="sym-133451"></a>

## UE::Dataflow::Private::FGeometryCollectionUvsRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 881 · prototype

```
UE::Dataflow::Private::FGeometryCollectionUvsRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FManagedArrayCollection,Collection)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133452"></a>

## UE::Dataflow::Private::FGeometryCollectionUvsRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 882 · prototype

```
UE::Dataflow::Private::FGeometryCollectionUvsRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Uvs)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133453"></a>

## UE::Dataflow::Private::FGeometryCollectionUvsRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 883 · prototype

```
UE::Dataflow::Private::FGeometryCollectionUvsRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstructionUVViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133454"></a>

## UE::Dataflow::Private::FGeometryCollectionUvsRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 884 · prototype

```
UE::Dataflow::Private::FGeometryCollectionUvsRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS(UDataflowUVsRenderSettings)
```

[Одноимённые определения макроса](macros.md#macro-1914)

<a id="sym-133455"></a>

## UE::Dataflow::Private::FGeometryCollectionUvsRenderableType::CanRender

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 886 · function

```
bool UE::Dataflow::Private::FGeometryCollectionUvsRenderableType::CanRender(const FRenderableTypeInstance & Instance) const
```

AST · строки 886–890

```
888 Объявляет — const FManagedArrayCollection& Collection = GetCollection(Instance);
889 Возвращает Collection.HasGroup(FGeometryCollection::GeometryGroup)
```

<a id="sym-133456"></a>

## UE::Dataflow::Private::FGeometryCollectionUvsRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 892 · function

```
void UE::Dataflow::Private::FGeometryCollectionUvsRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 892–902

```
894 Объявляет — const UDataflowUVsRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowUVsRenderSettings>();
896 Объявляет — const FManagedArrayCollection& Collection = GetCollection(Instance);
898 Объявляет — const int32 UVChannel = Settings ? Settings->GetUVChannel(Rendering::GetUVChannelFromInstance(Instance)) : 0;
901 Вызывает Rendering::AddUvDynamicMeshComponent(Collection, UVChannel, OutComponents)
```

<a id="sym-133457"></a>

## UE::Dataflow::Private::FGeometryCollectionAssetRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 909 · prototype

```
UE::Dataflow::Private::FGeometryCollectionAssetRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TObjectPtr<UGeometryCollection>,GeometryCollectionAsset)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133458"></a>

## UE::Dataflow::Private::FGeometryCollectionAssetRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 910 · prototype

```
UE::Dataflow::Private::FGeometryCollectionAssetRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Asset)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133459"></a>

## UE::Dataflow::Private::FGeometryCollectionAssetRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 911 · prototype

```
UE::Dataflow::Private::FGeometryCollectionAssetRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133460"></a>

## UE::Dataflow::Private::FGeometryCollectionAssetRenderableType::CanRender

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 913 · function

```
bool UE::Dataflow::Private::FGeometryCollectionAssetRenderableType::CanRender(const FRenderableTypeInstance & Instance) const
```

AST · строки 913–917

```
915 Объявляет — const TObjectPtr<UGeometryCollection> AssetPtr = GetGeometryCollectionAsset(Instance);
916 Возвращает AssetPtr && !AssetPtr->IsEmpty()
```

<a id="sym-133461"></a>

## UE::Dataflow::Private::FGeometryCollectionAssetRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 919 · function

```
void UE::Dataflow::Private::FGeometryCollectionAssetRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 919–932

```
921 Если (const TObjectPtr<UGeometryCollection> AssetPtr = GetGeometryCollectionAsset(Instance))
923   Объявляет — const FName ComponentName = Instance.GetComponentName(TEXT("Geometry Collection Asset"));
925   Если (UGeometryCollectionComponent* Component = OutComponents.AddNewComponent<UGeometryCollectionComponent>(ComponentName))
927     Вызывает Component->SetCastShadow(false)
928     Вызывает Component->SetSimulatePhysics(false)
929     Вызывает Component->SetRestCollection(AssetPtr.Get())
```

<a id="sym-133462"></a>

## UE::Dataflow::Private::RegisterGeometryCollectionRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.cpp, строка 937 · function

```
void UE::Dataflow::Private::RegisterGeometryCollectionRenderableTypes()
```

AST · строки 937–950

```
939 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FGeometryCollectionSurfaceRenderableType)
940 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FGeometryCollectionUvsRenderableType)
941 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FGeometryCollectionAssetRenderableType)
943 Объявляет — static const FName SurfaceCategoryName(TEXT("Surface"));
945 Вызывает UDataflowRenderableTypeSettings::RegisterSection( UDataflowGeometryCollectionSurfaceRenderSettings::StaticClass(), "Collection", LOCTEXT("Collection", "Collection"), { SurfaceCategoryName } )
```

<a id="sym-133463"></a>

## UDataflowGeometryCollectionSurfaceRenderSettings::UDataflowGeometryCollectionSurfaceRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.h, строка 20 · prototype

```
UDataflowGeometryCollectionSurfaceRenderSettings::UDataflowGeometryCollectionSurfaceRenderSettings(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0134.md#sym-133430)

<a id="sym-133464"></a>

## UDataflowGeometryCollectionSurfaceRenderSettings::GetHashFromProperties

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.h, строка 56 · prototype

```
const int32 UDataflowGeometryCollectionSurfaceRenderSettings::GetHashFromProperties() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133432)

<a id="sym-133465"></a>

## UDataflowExplodedViewRenderSettings::ComputeExplodedVector

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.h, строка 77 · prototype

```
FVector UDataflowExplodedViewRenderSettings::ComputeExplodedVector(const FVector & Point,const FVector & Center) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133433)

<a id="sym-133466"></a>

## UDataflowExplodedViewRenderSettings::ComputePerTransformExplodedVectors

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.h, строка 78 · prototype

```
void UDataflowExplodedViewRenderSettings::ComputePerTransformExplodedVectors(const FManagedArrayCollection & Collection,TArray<FVector> & OutExplodedVectors) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133435)

<a id="sym-133467"></a>

## UDataflowExplodedViewRenderSettings::ComputePerTransformExplodedVectors

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.h, строка 79 · prototype

```
void UDataflowExplodedViewRenderSettings::ComputePerTransformExplodedVectors(const GeometryCollection::Facades::FBoundsFacade & BoundsFacade,TArray<FVector> & OutExplodedVectors) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133434)

<a id="sym-133468"></a>

## UE::Dataflow::Private::RegisterGeometryCollectionRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowGeometryCollectionRenderableType.h, строка 85 · prototype

```
void UE::Dataflow::Private::RegisterGeometryCollectionRenderableTypes()
```

[Разбор связанной реализации](symbols-0134.md#sym-133462)

<a id="sym-133469"></a>

## UE::Dataflow::Private::LoadMaterialPreviewMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowMaterialRenderableType.cpp, строка 26 · function

```
UStaticMesh * UE::Dataflow::Private::LoadMaterialPreviewMesh()
```

AST · строки 26–29

```
28 Возвращает LoadObject<UStaticMesh>(nullptr, TEXT("/Script/Engine.StaticMesh'/Engine/EngineMeshes/SM_MatPreviewMesh_01.SM_MatPreviewMesh_01'"))
```

<a id="sym-133470"></a>

## UE::Dataflow::Private::FMaterialSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowMaterialRenderableType.cpp, строка 33 · prototype

```
UE::Dataflow::Private::FMaterialSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TObjectPtr<UMaterialInterface>,Material)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133471"></a>

## UE::Dataflow::Private::FMaterialSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowMaterialRenderableType.cpp, строка 34 · prototype

```
UE::Dataflow::Private::FMaterialSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Material)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133472"></a>

## UE::Dataflow::Private::FMaterialSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowMaterialRenderableType.cpp, строка 35 · prototype

```
UE::Dataflow::Private::FMaterialSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstructionMaterialViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133473"></a>

## UE::Dataflow::Private::FMaterialSurfaceRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowMaterialRenderableType.cpp, строка 37 · function

```
void UE::Dataflow::Private::FMaterialSurfaceRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 37–49

```
39 Объявляет — const TObjectPtr<UMaterialInterface> Material = GetMaterial(Instance, {});
41 Объявляет — const FName MaterialComponentName = Instance.GetComponentName(TEXT("Material"));
43 Если (UStaticMeshComponent* Component = OutComponents.AddNewComponent<UStaticMeshComponent>(MaterialComponentName))
46   Вызывает Component->SetStaticMesh(LoadMaterialPreviewMesh())
47   Вызывает Component->SetMaterial(0, Material)
```

<a id="sym-133474"></a>

## UE::Dataflow::Private::FMaterialArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowMaterialRenderableType.cpp, строка 56 · prototype

```
UE::Dataflow::Private::FMaterialArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TArray<TObjectPtr<UMaterialInterface>>,MaterialArray)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133475"></a>

## UE::Dataflow::Private::FMaterialArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowMaterialRenderableType.cpp, строка 57 · prototype

```
UE::Dataflow::Private::FMaterialArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Material)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133476"></a>

## UE::Dataflow::Private::FMaterialArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowMaterialRenderableType.cpp, строка 58 · prototype

```
UE::Dataflow::Private::FMaterialArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstructionMaterialViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133477"></a>

## UE::Dataflow::Private::FMaterialArraySurfaceRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowMaterialRenderableType.cpp, строка 60 · function

```
void UE::Dataflow::Private::FMaterialArraySurfaceRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 60–96

```
62 Объявляет — const TArray<TObjectPtr<UMaterialInterface>>& MaterialArray = GetMaterialArray(Instance, {});
63 Объявляет — const int32 NumMaterials = MaterialArray.Num();
64 Если (NumMaterials > 0)
66   Объявляет — UStaticMesh* MaterialPreviewMesh = LoadMaterialPreviewMesh();
67   Объявляет — const FVector PreviewBoundsSize = MaterialPreviewMesh->GetBoundingBox().GetSize();
69   Объявляет — const int32 NumMaterialPerDimension = FMath::Max(0, FMath::CeilToInt32(FMath::Sqrt((float)NumMaterials)));
70   Цикл — for (int32 Y = 0; Y < NumMaterialPerDimension; ++Y)
72     Цикл — for (int32 X = 0; X < NumMaterialPerDimension; ++X)
74       Объявляет — const int32 MaterialIndex = X + (Y * NumMaterialPerDimension);
75       Если (MaterialArray.IsValidIndex(MaterialIndex))
77         Объявляет — const FName ComponentName = FName(FString::Printf(TEXT("Material [%01d]"), MaterialIndex));
78         Если (UStaticMeshComponent* Component = OutComponents.AddNewComponent<UStaticMeshComponent>(ComponentName))
80           Вызывает Component->SetStaticMesh(MaterialPreviewMesh)
81           Вызывает Component->SetMaterial(0, MaterialArray[MaterialIndex])
83           Объявляет — const double SpacingFactor = 1.1f;
84           Объявляет — const FVector Position { PreviewBoundsSize.X * SpacingFactor * (double)X, PreviewBoundsSize.Y * SpacingFactor * (double)Y, 0 };
90           Вызывает Component->SetWorldTransform(FTransform(FQuat::Identity, Position))
```

<a id="sym-133478"></a>

## UE::Dataflow::Private::RegisterMaterialRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowMaterialRenderableType.cpp, строка 101 · function

```
void UE::Dataflow::Private::RegisterMaterialRenderableTypes()
```

AST · строки 101–105

```
103 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FMaterialSurfaceRenderableType)
104 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FMaterialArraySurfaceRenderableType)
```

<a id="sym-133479"></a>

## UE::Dataflow::Private::RegisterMaterialRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowMaterialRenderableType.h, строка 7 · prototype

```
void UE::Dataflow::Private::RegisterMaterialRenderableTypes()
```

[Разбор связанной реализации](symbols-0134.md#sym-133478)

<a id="sym-133480"></a>

## UDataflowPhysicsAssetRenderSettings::UDataflowPhysicsAssetRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPhysicsAssetRenderableType.cpp, строка 22 · function

```
UDataflowPhysicsAssetRenderSettings::UDataflowPhysicsAssetRenderSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–26

```
24 Записывает в ColorSettings.Color значение FLinearColor(0.5f, 1.0f, 1.0f)
25 Записывает в ColorSettings.Transparency значение 0.5
```

<a id="sym-133481"></a>

## UE::Dataflow::Private::__anonb3d78b440111::ComputeReferencePoseCS

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPhysicsAssetRenderableType.cpp, строка 35 · function

```
TArray<FTransform> UE::Dataflow::Private::__anonb3d78b440111::ComputeReferencePoseCS(const USkeletalMesh * Mesh)
```

AST · строки 35–44

```
37 Объявляет — TArray<FTransform> Out;
38 Если (Mesh)
40   Объявляет — const FReferenceSkeleton& RefSkel = Mesh->GetRefSkeleton();
41   Вызывает FAnimationRuntime::FillUpComponentSpaceTransforms(RefSkel, RefSkel.GetRefBonePose(), Out)
43 Возвращает Out
```

<a id="sym-133482"></a>

## UE::Dataflow::Private::__anonb3d78b440111::CreateMaterialInstance

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPhysicsAssetRenderableType.cpp, строка 47 · function

```
UMaterialInstanceDynamic * UE::Dataflow::Private::__anonb3d78b440111::CreateMaterialInstance(UObject * Owner,const UDataflowPhysicsAssetRenderSettings * Settings)
```

AST · строки 47–67

```
49 Объявляет — UMaterialInstanceDynamic* MaterialInstance = nullptr;
51 Объявляет — UMaterialInterface* Material = Settings && Settings->ColorSettings.bWireframe ? UE::Dataflow::RenderMaterial::GetDataflowColorWireframeMaterial() : UE::Dataflow::RenderMaterial::GetDataflowColorMaterial() ;
55 Если (Material)
57   Записывает в MaterialInstance значение UMaterialInstanceDynamic::Create(Material, Owner)
58   Если (MaterialInstance)
60     Объявляет — static const FName ColorParameterName("Color");
61     Объявляет — static const FName TransparencyParameterName("Transparency");
62     Вызывает MaterialInstance->SetVectorParameterValue(ColorParameterName, Settings? Settings->ColorSettings.Color: FLinearColor::White)
63     Вызывает MaterialInstance->SetScalarParameterValue(TransparencyParameterName, Settings ? Settings->ColorSettings.Transparency: 0.f)
66 Возвращает MaterialInstance
```

<a id="sym-133483"></a>

## UE::Dataflow::Private::FPhysicsAssetSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPhysicsAssetRenderableType.cpp, строка 75 · prototype

```
UE::Dataflow::Private::FPhysicsAssetSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TObjectPtr<UPhysicsAsset>,PhysicsAsset)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133484"></a>

## UE::Dataflow::Private::FPhysicsAssetSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPhysicsAssetRenderableType.cpp, строка 76 · prototype

```
UE::Dataflow::Private::FPhysicsAssetSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Surface)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133485"></a>

## UE::Dataflow::Private::FPhysicsAssetSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPhysicsAssetRenderableType.cpp, строка 77 · prototype

```
UE::Dataflow::Private::FPhysicsAssetSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133486"></a>

## UE::Dataflow::Private::FPhysicsAssetSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPhysicsAssetRenderableType.cpp, строка 78 · prototype

```
UE::Dataflow::Private::FPhysicsAssetSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS(UDataflowPhysicsAssetRenderSettings)
```

[Одноимённые определения макроса](macros.md#macro-1914)

<a id="sym-133487"></a>

## UE::Dataflow::Private::FPhysicsAssetSurfaceRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPhysicsAssetRenderableType.cpp, строка 80 · function

```
void UE::Dataflow::Private::FPhysicsAssetSurfaceRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 80–131

```
82 Объявляет — const UDataflowPhysicsAssetRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowPhysicsAssetRenderSettings>();
84 Объявляет — const TObjectPtr<const UPhysicsAsset> PhysicsAsset = GetPhysicsAsset(Instance, nullptr);
85 Если (!PhysicsAsset)
87   Завершает вызов без значения
90 Объявляет — static FName BaseParentName = TEXT("PhysicsAsset");
91 Объявляет — UPrimitiveComponent* ParentComponent = OutComponents.AddNewComponent<UStaticMeshComponent>(BaseParentName);
92 Если (!ParentComponent)
94   Завершает вызов без значения
97 Объявляет — UMaterialInstanceDynamic* MaterialInstance = CreateMaterialInstance(ParentComponent, Settings);
101 Объявляет — const USkeletalMesh* PreviewMesh = PhysicsAsset->PreviewSkeletalMesh.Get();
102 Объявляет — const TArray<FTransform> CSTransforms = ComputeReferencePoseCS(PreviewMesh);
104 Объявляет — int32 ShapeCounter = 0;
106 Цикл — for (int32 BodyIdx = 0; BodyIdx < PhysicsAsset->SkeletalBodySetups.Num(); ++BodyIdx)
108   Объявляет — const USkeletalBodySetup* BodySetup = PhysicsAsset->SkeletalBodySetups[BodyIdx];
109   Если (!BodySetup)
111     Переходит к следующей итерации — continue;
115   Объявляет — const int32 BoneIdx = PreviewMesh ? PreviewMesh->GetRefSkeleton().FindBoneIndex(BodySetup->BoneName) : INDEX_NONE;
118   Объявляет — const FTransform BoneCS = (BoneIdx != INDEX_NONE) ? CSTransforms[BoneIdx] : FTransform::Identity;
122   Объявляет — static const FName UnknownBoneName(TEXT("[Unknown]"));
123   Объявляет — const FName BoneName = (BoneIdx != INDEX_NONE) ? PreviewMesh->GetRefSkeleton().GetBoneName(BoneIdx) : UnknownBoneName;
127   Вызывает UE::Dataflow::RenderGeometry::AddAggGeomComponents( BodySetup->AggGeom, BoneCS, BoneName, OutComponents, ParentComponent, MaterialInstance, ShapeCounter)
```

<a id="sym-133488"></a>

## UE::Dataflow::Private::RegisterPhysicsAssetRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPhysicsAssetRenderableType.cpp, строка 136 · function

```
void UE::Dataflow::Private::RegisterPhysicsAssetRenderableTypes()
```

Передаёт управление UE_DATAFLOW_REGISTER_RENDERABLE_TYPE с аргументами FPhysicsAssetSurfaceRenderableType. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FPhysicsAssetSurfaceRenderableType)
```

<a id="sym-133489"></a>

## UDataflowPhysicsAssetRenderSettings::UDataflowPhysicsAssetRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPhysicsAssetRenderableType.h, строка 15 · prototype

```
UDataflowPhysicsAssetRenderSettings::UDataflowPhysicsAssetRenderSettings(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0134.md#sym-133480)

<a id="sym-133490"></a>

## UE::Dataflow::Private::RegisterPhysicsAssetRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPhysicsAssetRenderableType.h, строка 24 · prototype

```
void UE::Dataflow::Private::RegisterPhysicsAssetRenderableTypes()
```

[Разбор связанной реализации](symbols-0134.md#sym-133488)

<a id="sym-133491"></a>

## UE::Dataflow::Private::FPlaneSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPlaneRenderableType.cpp, строка 33 · prototype

```
UE::Dataflow::Private::FPlaneSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FDataflowPlane,Plane)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133492"></a>

## UE::Dataflow::Private::FPlaneSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPlaneRenderableType.cpp, строка 34 · prototype

```
UE::Dataflow::Private::FPlaneSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Surface)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133493"></a>

## UE::Dataflow::Private::FPlaneSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPlaneRenderableType.cpp, строка 35 · prototype

```
UE::Dataflow::Private::FPlaneSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133494"></a>

## UE::Dataflow::Private::FPlaneSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPlaneRenderableType.cpp, строка 36 · prototype

```
UE::Dataflow::Private::FPlaneSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS(UDataflowPlaneRenderSettings)
```

[Одноимённые определения макроса](macros.md#macro-1914)

<a id="sym-133495"></a>

## UE::Dataflow::Private::FPlaneSurfaceRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPlaneRenderableType.cpp, строка 39 · function

```
void UE::Dataflow::Private::FPlaneSurfaceRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 39–93

```
41 Объявляет — const FDataflowPlane Plane = GetPlane(Instance, {});
43 Объявляет — const FName PlaneComponentName = Instance.GetComponentName(TEXT("Plane"));
44 Объявляет — const FName ArrowComponentName = Instance.GetComponentName(TEXT("PlaneNormal"));
46 Объявляет — UStaticMesh* PlaneMesh = UE::Dataflow::RenderGeometry::GetDataflowPlane();
47 Если (PlaneMesh)
49   Объявляет — const UDataflowPlaneRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowPlaneRenderSettings>();
50   Если (Settings)
52     Если (UStaticMeshComponent* Component = OutComponents.AddNewComponent<UStaticMeshComponent>(PlaneComponentName))
54       Вызывает Component->SetStaticMesh(PlaneMesh)
56       Объявляет — FTransform PlaneTransform = Plane.AsTransform();
57       Вызывает PlaneTransform.SetScale3D(FVector(Settings->PlaneScale))
59       Вызывает Component->SetWorldTransform(PlaneTransform)
60       Вызывает Component->SetCollisionEnabled(ECollisionEnabled::NoCollision)
62       Объявляет — UMaterialInterface* Material = Settings->ColorSettings.bWireframe ? UE::Dataflow::RenderMaterial::GetDataflowColorWireframeMaterial(true) : UE::Dataflow::RenderMaterial::GetDataflowColorMaterial(true);
66       Объявляет — UMaterialInstanceDynamic* MaterialInstance = nullptr;
68       Если (Material)
70         Записывает в MaterialInstance значение UMaterialInstanceDynamic::Create(Material, Component)
71         Если (MaterialInstance)
73           Вызывает MaterialInstance->SetVectorParameterValue(FName("Color"), Settings->ColorSettings.Color)
74           Вызывает MaterialInstance->SetScalarParameterValue(FName("Transparency"), Settings->ColorSettings.Transparency)
78       Вызывает Component->SetMaterial(0, MaterialInstance)
80       Если (UArrowComponent* ArrowComponent = OutComponents.AddNewComponent<UArrowComponent>(ArrowComponentName))
82         Записывает в ArrowComponent->ArrowColor значение Settings->ColorSettings.Color.ToFColor(true)
83         Записывает в ArrowComponent->ArrowSize значение Settings->NormalScale
85         Объявляет — FTransform XToZTransform = FTransform(FRotator(90.f, 0.f, 0.f));
86         Вызывает ArrowComponent->SetWorldTransform(XToZTransform * Plane.AsTransform())
88         Вызывает ArrowComponent->SetMaterial(0, MaterialInstance)
```

<a id="sym-133496"></a>

## UE::Dataflow::Private::RegisterPlaneRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPlaneRenderableType.cpp, строка 101 · function

```
void UE::Dataflow::Private::RegisterPlaneRenderableTypes()
```

Передаёт управление UE_DATAFLOW_REGISTER_RENDERABLE_TYPE с аргументами FPlaneSurfaceRenderableType. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FPlaneSurfaceRenderableType)
```

<a id="sym-133497"></a>

## UE::Dataflow::Private::RegisterPlaneRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPlaneRenderableType.h, строка 30 · prototype

```
void UE::Dataflow::Private::RegisterPlaneRenderableTypes()
```

[Разбор связанной реализации](symbols-0134.md#sym-133496)

<a id="sym-133498"></a>

## UE::Dataflow::Private::FPointArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPointArrayRenderableType.cpp, строка 29 · prototype

```
UE::Dataflow::Private::FPointArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TArray<FVector>,PointArray)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133499"></a>

## UE::Dataflow::Private::FPointArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPointArrayRenderableType.cpp, строка 30 · prototype

```
UE::Dataflow::Private::FPointArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Points)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133500"></a>

## UE::Dataflow::Private::FPointArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPointArrayRenderableType.cpp, строка 31 · prototype

```
UE::Dataflow::Private::FPointArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133501"></a>

## UE::Dataflow::Private::FPointArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPointArrayRenderableType.cpp, строка 32 · prototype

```
UE::Dataflow::Private::FPointArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS(UDataflowPointArrayRenderSettings)
```

[Одноимённые определения макроса](macros.md#macro-1914)

<a id="sym-133502"></a>

## UE::Dataflow::Private::FPointArraySurfaceRenderableType::FPointArraySurfaceRenderableType

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPointArrayRenderableType.cpp, строка 35 · function

```
UE::Dataflow::Private::FPointArraySurfaceRenderableType::FPointArraySurfaceRenderableType()
```

AST · строки 35–41

```
37 Объявляет — constexpr bool bDepthTested = false;
38 Записывает в Material значение (bDepthTested) ? LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/PointSetComponentMaterial")) : LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/PointSetOverlaidComponentMaterial"))
```

<a id="sym-133503"></a>

## UE::Dataflow::Private::FPointArraySurfaceRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPointArrayRenderableType.cpp, строка 43 · function

```
void UE::Dataflow::Private::FPointArraySurfaceRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 43–62

```
45 Объявляет — const UDataflowPointArrayRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowPointArrayRenderSettings>();
46 Если (Settings)
48   Объявляет — const TArray<FVector>& PointArray = GetPointArray(Instance, {});
50   Объявляет — const FName PointComponentName = Instance.GetComponentName(TEXT("Points"));
52   Объявляет — const int32 NumPoints = PointArray.Num();
54   Если (UPointSetComponent* PointComponent = OutComponents.AddNewComponent<UPointSetComponent>(PointComponentName))
56     Вызывает PointComponent->ReservePoints(NumPoints)
57     Вызывает PointComponent->AddPoints(PointArray, Settings->Color, Settings->Size)
59     Вызывает PointComponent->SetPointMaterial(Material)
```

<a id="sym-133504"></a>

## UE::Dataflow::Private::RegisterPointArrayRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPointArrayRenderableType.cpp, строка 69 · function

```
void UE::Dataflow::Private::RegisterPointArrayRenderableTypes()
```

Передаёт управление UE_DATAFLOW_REGISTER_RENDERABLE_TYPE с аргументами FPointArraySurfaceRenderableType. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FPointArraySurfaceRenderableType)
```

<a id="sym-133505"></a>

## UE::Dataflow::Private::RegisterPointArrayRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPointArrayRenderableType.h, строка 24 · prototype

```
void UE::Dataflow::Private::RegisterPointArrayRenderableTypes()
```

[Разбор связанной реализации](symbols-0134.md#sym-133504)

<a id="sym-133506"></a>

## UDataflowPointRenderSettings::UDataflowPointRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPointRenderableType.cpp, строка 26 · function

```
UDataflowPointRenderSettings::UDataflowPointRenderSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–34

```
26 Инициализирует — : Super(ObjectInitializer)
28 Объявляет — constexpr bool bOnlyRGB = true;
29 Вызывает ColorRamp.SetColorAtTime(0.0f, FLinearColor::Blue, bOnlyRGB)
30 Вызывает ColorRamp.SetColorAtTime(1.0f, FLinearColor::Red, bOnlyRGB)
32 Вызывает LengthColorRamp.SetColorAtTime(0.0f, FLinearColor::Green, bOnlyRGB)
33 Вызывает LengthColorRamp.SetColorAtTime(1.0f, FLinearColor::Red, bOnlyRGB)
```

<a id="sym-133507"></a>

## UE::Dataflow::Private::FPointSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPointRenderableType.cpp, строка 42 · prototype

```
UE::Dataflow::Private::FPointSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FDataflowPoints,PointArray)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133508"></a>

## UE::Dataflow::Private::FPointSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPointRenderableType.cpp, строка 43 · prototype

```
UE::Dataflow::Private::FPointSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Points)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133509"></a>

## UE::Dataflow::Private::FPointSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPointRenderableType.cpp, строка 44 · prototype

```
UE::Dataflow::Private::FPointSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133510"></a>

## UE::Dataflow::Private::FPointSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPointRenderableType.cpp, строка 45 · prototype

```
UE::Dataflow::Private::FPointSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS(UDataflowPointRenderSettings)
```

[Одноимённые определения макроса](macros.md#macro-1914)

<a id="sym-133511"></a>

## UE::Dataflow::Private::FPointSurfaceRenderableType::FPointSurfaceRenderableType

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPointRenderableType.cpp, строка 48 · function

```
UE::Dataflow::Private::FPointSurfaceRenderableType::FPointSurfaceRenderableType()
```

AST · строки 48–54

```
50 Объявляет — constexpr bool bDepthTested = false;
51 Записывает в Material значение (bDepthTested) ? LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/PointSetComponentMaterial")) : LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/PointSetOverlaidComponentMaterial"))
```

<a id="sym-133512"></a>

## UE::Dataflow::Private::FPointSurfaceRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPointRenderableType.cpp, строка 56 · function

```
void UE::Dataflow::Private::FPointSurfaceRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 56–330

```
58 Объявляет — const UDataflowPointRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowPointRenderSettings>();
59 Если (Settings)
61   Объявляет — const FDataflowPoints& Points = GetPointArray(Instance, {});
63   Объявляет — const FName PointComponentName = Instance.GetComponentName(TEXT("Points"));
65   Объявляет — GeometryCollection::Facades::FPointsFacade PointFacadeOutPoints = Points.GetPointsFacade();
67   Объявляет — const TArray<FVector>& PointArray = PointFacadeOutPoints.GetPointsAsArray();
69   Объявляет — const int32 NumPoints = PointArray.Num();
71   Объявляет — TArray<FRenderablePoint> RenderablePoints;
72   Вызывает RenderablePoints.SetNumUninitialized(NumPoints)
74   Объявляет — GeometryCollection::Facades::FPointsFacade PointFacade = Points.GetPointsFacade();
77   Объявляет — FName AttributeName = FName(*Settings->Attribute);
79   Если (AttributeName == NAME_None)
81     Объявляет — FDataflowNode::FAttributeKey AttributeKey = Instance.GetVertexAttributeToVisualize();
83     Записывает в AttributeName значение AttributeKey.AttributeName
86   Если (Settings->bRenderPoints)
88     Если (PointFacade.HasAttribute(AttributeName))
90       Если (PointFacade.GetAttributeType(AttributeName) == EManagedArrayType::FFloatType)
92         Объявляет — TArray<float> AttrValues = PointFacade.GetFloatAttributeValues(AttributeName);
94         Цикл — for (int32 Idx = 0; Idx < NumPoints; ++Idx)
96           Объявляет — float AttrValue = AttrValues[Idx];
98           Если (AttrValue < Settings->Min)
100             Записывает в AttrValue значение Settings->Min
102           Иначе
102             Если (AttrValue > Settings->Max)
104               Записывает в AttrValue значение Settings->Max
107           Объявляет — FLinearColor LinearColor = Settings->Color;
108           Объявляет — FColor Color = LinearColor.ToFColor(true).WithAlpha(255);
110           Если (Settings->Max - Settings->Min > UE_SMALL_NUMBER)
112             Объявляет — float NormAttrValue = (AttrValue - Settings->Min) / (Settings->Max - Settings->Min);
114             Записывает в LinearColor значение Settings->ColorRamp.GetLinearColorValue(NormAttrValue)
115             Записывает в Color значение LinearColor.ToFColor(true).WithAlpha(255)
118           Записывает в RenderablePoints[Idx] значение FRenderablePoint(PointArray[Idx], Color, Settings->Size)
122       Иначе
122         Если (PointFacade.GetAttributeType(AttributeName) == EManagedArrayType::FInt32Type)
124           Объявляет — TArray<int32> AttrValues = PointFacade.GetIntAttributeValues(AttributeName);
126           Цикл — for (int32 Idx = 0; Idx < NumPoints; ++Idx)
128             Объявляет — float AttrValue = float(AttrValues[Idx]);
130             Если (AttrValue < Settings->Min)
132               Записывает в AttrValue значение Settings->Min
134             Иначе
134               Если (AttrValue > Settings->Max)
136                 Записывает в AttrValue значение Settings->Max
139             Объявляет — FLinearColor LinearColor = Settings->Color;
140             Объявляет — FColor Color = LinearColor.ToFColor(true).WithAlpha(255);
142             Если (Settings->Max - Settings->Min > UE_SMALL_NUMBER)
144               Объявляет — float NormAttrValue = (AttrValue - Settings->Min) / (Settings->Max - Settings->Min);
146               Записывает в LinearColor значение Settings->ColorRamp.GetLinearColorValue(NormAttrValue)
147               Записывает в Color значение LinearColor.ToFColor(true).WithAlpha(255)
150             Записывает в RenderablePoints[Idx] значение FRenderablePoint(PointArray[Idx], Color, Settings->Size)
154         Иначе
154           Если (PointFacade.GetAttributeType(AttributeName) == EManagedArrayType::FBoolType)
156             Объявляет — TBitArray<> AttrValues = PointFacade.GetBoolAttributeValues(AttributeName);
158             Цикл — for (int32 Idx = 0; Idx < NumPoints; ++Idx)
160               Объявляет — float AttrValue = AttrValues[Idx] ? 1.f : 0.f;
162               Если (AttrValue < Settings->Min)
164                 Записывает в AttrValue значение Settings->Min
166               Иначе
166                 Если (AttrValue > Settings->Max)
168                   Записывает в AttrValue значение Settings->Max
171               Объявляет — FLinearColor LinearColor = Settings->Color;
172               Объявляет — FColor Color = LinearColor.ToFColor(true).WithAlpha(255);
174               Если (Settings->Max - Settings->Min > UE_SMALL_NUMBER)
176                 Объявляет — float NormAttrValue = (AttrValue - Settings->Min) / (Settings->Max - Settings->Min);
178                 Записывает в LinearColor значение Settings->ColorRamp.GetLinearColorValue(NormAttrValue)
179                 Записывает в Color значение LinearColor.ToFColor(true).WithAlpha(255)
182               Записывает в RenderablePoints[Idx] значение FRenderablePoint(PointArray[Idx], Color, Settings->Size)
186           Иначе
186             Если (PointFacade.GetAttributeType(AttributeName) == EManagedArrayType::FVectorType)
188               Объявляет — TArray<FVector3f> AttrValues = PointFacade.GetVector3AttributeValues(AttributeName);
190               Если (Settings->bRenderAsRGB)
192                 Цикл — for (int32 Idx = 0; Idx < NumPoints; ++Idx)
194                   Объявляет — FLinearColor LinearColor = FLinearColor(AttrValues[Idx].X, AttrValues[Idx].Y, AttrValues[Idx].Z);
195                   Объявляет — FColor Color = LinearColor.ToFColor(true).WithAlpha(255);
197                   Записывает в RenderablePoints[Idx] значение FRenderablePoint(PointArray[Idx], Color, Settings->Size)
200               Иначе
202                 Если (Settings->bRenderPoints)
204                   Цикл — for (int32 Idx = 0; Idx < NumPoints; ++Idx)
206                     Объявляет — float AttrValue = AttrValues[Idx].Length();
208                     Если (AttrValue < Settings->Min)
210                       Записывает в AttrValue значение Settings->Min
212                     Иначе
212                       Если (AttrValue > Settings->Max)
214                         Записывает в AttrValue значение Settings->Max
217                     Объявляет — FLinearColor LinearColor = Settings->Color;
218                     Объявляет — FColor Color = LinearColor.ToFColor(true).WithAlpha(255);
220                     Если (Settings->Max - Settings->Min > UE_SMALL_NUMBER)
222                       Объявляет — float NormAttrValue = (AttrValue - Settings->Min) / (Settings->Max - Settings->Min);
224                       Записывает в LinearColor значение Settings->ColorRamp.GetLinearColorValue(NormAttrValue)
225                       Записывает в Color значение LinearColor.ToFColor(true).WithAlpha(255)
228                     Записывает в RenderablePoints[Idx] значение FRenderablePoint(PointArray[Idx], Color, Settings->Size)
233                 Объявляет — static const FName LineComponentName = TEXT("Vectors");
235                 Если (ULineSetComponent* LineComponent = OutComponents.AddNewComponent<ULineSetComponent>(LineComponentName))
237                   Объявляет — TArray<FRenderableLine> RenderableLines;
238                   Вызывает RenderableLines.SetNumUninitialized(NumPoints)
240                   Цикл — for (int32 Idx = 0; Idx < NumPoints; ++Idx)
242                     Объявляет — float Length = AttrValues[Idx].Length();
244                     Если (Length < Settings->LengthMin)
246                       Записывает в Length значение Settings->LengthMin
248                     Иначе
248                       Если (Length > Settings->LengthMax)
250                         Записывает в Length значение Settings->LengthMax
253                     Объявляет — FLinearColor LinearColor = Settings->Color;
254                     Объявляет — FColor Color = LinearColor.ToFColor(true).WithAlpha(255);
256                     Если (Settings->LengthMax - Settings->LengthMin > UE_SMALL_NUMBER)
258                       Объявляет — float NormAttrValue = (Length - Settings->LengthMin) / (Settings->LengthMax - Settings->LengthMin);
260                       Записывает в LinearColor значение Settings->LengthColorRamp.GetLinearColorValue(NormAttrValue)
261                       Записывает в Color значение LinearColor.ToFColor(true).WithAlpha(255)
264                     Записывает в RenderableLines[Idx] значение FRenderableLine(PointArray[Idx], PointArray[Idx] + Settings->LengthScalar * FVector(AttrValues[Idx]), Color, Settings->LineThickness)
267                   Вызывает LineComponent->AddLines(RenderableLines)
268                   Вызывает LineComponent->SetLineMaterial(Material)
274     Иначе
276       Цикл — for (int32 Idx = 0; Idx < NumPoints; ++Idx)
278         Записывает в RenderablePoints[Idx] значение FRenderablePoint(PointArray[Idx], Settings->Color, Settings->Size)
282   Иначе
284     Вызывает RenderablePoints.SetNumUninitialized(0)
288   Если (NumPoints > 0 && RenderablePoints.Num() > 0)
290     Если (UPointSetComponent* PointComponent = OutComponents.AddNewComponent<UPointSetComponent>(PointComponentName))
292       Вызывает PointComponent->ReservePoints(NumPoints)
293       Вызывает PointComponent->AddPoints(RenderablePoints)
295       Вызывает PointComponent->SetPointMaterial(Material)
298       Объявляет — static FName DebugMeshComponentBaseName = TEXT("DebugInfo");
299       Если (UDataflowDebugMeshComponent* DebugDrawComponent = OutComponents.AddNewComponent<UDataflowDebugMeshComponent>(DebugMeshComponentBaseName, PointComponent))
301         Если (Settings->bShowPointIDs)
303           Вызывает DebugDrawComponent->IDs.Reserve(NumPoints)
304           Цикл — for (int32 Idx = 0; Idx < NumPoints; ++Idx)
306             Объявляет — UDataflowDebugMeshComponent::FText3d Text;
307             Записывает в Text.Color значение Settings->IDsColor
308             Записывает в Text.Location значение RenderablePoints[Idx].Position + FVector(4.0, 0.0, -4.0)
309             Записывает в Text.Text значение FString::FromInt(Idx)
310             Вызывает DebugDrawComponent->IDs.Add(MoveTemp(Text))
314         Если (Settings->bShowPositions)
316           Вызывает DebugDrawComponent->IDs.Reserve(DebugDrawComponent->IDs.Num() + NumPoints)
317           Цикл — for (int32 Idx = 0; Idx < NumPoints; ++Idx)
319             Объявляет — UDataflowDebugMeshComponent::FText3d Text;
320             Записывает в Text.Color значение Settings->PositionsColor
321             Записывает в Text.Location значение RenderablePoints[Idx].Position + FVector(4.0, 0.0, -4.0)
322             Записывает в Text.Text значение FString::Printf(TEXT("(%.2f, %.2f, %.2f)"), RenderablePoints[Idx].Position.X, RenderablePoints[Idx].Position.Y, RenderablePoints[Idx].Position.Z)
323             Вызывает DebugDrawComponent->IDs.Add(MoveTemp(Text))
```

<a id="sym-133513"></a>

## UE::Dataflow::Private::RegisterPointRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPointRenderableType.cpp, строка 337 · function

```
void UE::Dataflow::Private::RegisterPointRenderableTypes()
```

Передаёт управление UE_DATAFLOW_REGISTER_RENDERABLE_TYPE с аргументами FPointSurfaceRenderableType. Сам вызов записан как отдельная инструкция.

AST · строки 337–340

```
339 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FPointSurfaceRenderableType)
```

<a id="sym-133514"></a>

## UDataflowPointRenderSettings::UDataflowPointRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPointRenderableType.h, строка 17 · prototype

```
UDataflowPointRenderSettings::UDataflowPointRenderSettings(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0134.md#sym-133506)

<a id="sym-133515"></a>

## UE::Dataflow::Private::RegisterPointRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowPointRenderableType.h, строка 89 · prototype

```
void UE::Dataflow::Private::RegisterPointRenderableTypes()
```

[Разбор связанной реализации](symbols-0134.md#sym-133513)

<a id="sym-133516"></a>

## UE::Dataflow::Private::IsVisibleRenderGroup

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeInstance.cpp, строка 16 · function

```
bool UE::Dataflow::Private::IsVisibleRenderGroup(FName RenderGroup,const FDataflowOutput & Output)
```

AST · строки 16–37

```
18 Если (const FProperty* Property = Output.GetProperty())
20   Объявляет — static const FName RenderGroupsMetaDataName = TEXT("DataflowRenderGroups");
21   Объявляет — const FString RenderGroupsMetaData = Property->GetMetaData(RenderGroupsMetaDataName);
22   Если (!RenderGroupsMetaData.IsEmpty())
24     Объявляет — TArray<FString> RenderGroups;
25     Вызывает RenderGroupsMetaData.ParseIntoArray(RenderGroups, TEXT(","))
26     Если (RenderGroups.Num() > 0)
28       Перебор — for (FString& ParsedRenderGroup : RenderGroups)
30         Вызывает ParsedRenderGroup.TrimStartAndEndInline()
32       Возвращает RenderGroups.Contains(RenderGroup)
36 Возвращает true
```

<a id="sym-133517"></a>

## UE::Dataflow::FRenderableTypeInstance::GetRenderableInstancesForNode

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeInstance.cpp, строка 40 · function

```
void UE::Dataflow::FRenderableTypeInstance::GetRenderableInstancesForNode(FContext & Context,const IDataflowConstructionViewMode & ViewMode,const FDataflowNode & Node,bool bEvaluateOutputs,TArray<FRenderableTypeInstance> & OutRenderableTypeInstances)
```

AST · строки 40–72

```
42 Вызывает OutRenderableTypeInstances.Reset()
45 Если (Node.AsType<FDataflowReRouteNode>())
47   Завершает вызов без значения
50 Объявляет — TArray<FDataflowOutput*> Outputs = Node.GetOutputs();
51 Перебор — for (const FDataflowOutput* Output : Outputs)
53   Если (Output)
55     Объявляет — const FRenderableTypeRegistry::FRenderableTypes& RenderableTypes = FRenderableTypeRegistry::GetInstance().GetRenderableTypes(Output->GetType());
56     Перебор — for (const IRenderableType* RenderableType : RenderableTypes)
58       Если (RenderableType && RenderableType->IsViewModeSupported(ViewMode))
60         Объявляет — FRenderableTypeInstance RenderableTypeInstance(Context, Node.AsShared(), Output->GetName(), RenderableType, bEvaluateOutputs);
61         Если (RenderableTypeInstance.CanRender())
63           Если (Private::IsVisibleRenderGroup(RenderableType->GetRenderGroup(), *Output))
65             Вызывает OutRenderableTypeInstances.Emplace(RenderableTypeInstance)
```

<a id="sym-133518"></a>

## UE::Dataflow::FRenderableTypeInstance::CanRender

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeInstance.cpp, строка 74 · function

```
bool UE::Dataflow::FRenderableTypeInstance::CanRender() const
```

AST · строки 74–77

```
76 Возвращает RenderableType ? RenderableType->CanRender(*this) : false
```

<a id="sym-133519"></a>

## UE::Dataflow::FRenderableTypeInstance::GetDisplayName

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeInstance.cpp, строка 79 · function

```
FString UE::Dataflow::FRenderableTypeInstance::GetDisplayName() const
```

AST · строки 79–86

```
81 Если (RenderableType)
83   Возвращает FString::Format(TEXT("{0}.{1}"), { RenderableType->GetOutputType().ToString(), RenderableType->GetRenderGroup().ToString() })
85 Возвращает { TEXT("-- Unknown --") }
```

<a id="sym-133520"></a>

## UE::Dataflow::FRenderableTypeInstance::GetComponentName

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeInstance.cpp, строка 91 · function

```
FName UE::Dataflow::FRenderableTypeInstance::GetComponentName(const FName & InComponentName) const
```

AST · строки 91–109

```
93 Если (RenderableType)
95   Если (Node)
97     Если (const FDataflowOutput* Output = Node->FindOutput(OutputName))
99       Объявляет — const FString NodeNamestr = Node->GetName().ToString();
100       Объявляет — const FString OutputNameStr = OutputName.ToString();
101       Объявляет — const FString ComponentNameStr = InComponentName.ToString();
103       Возвращает FName(FString::Format(TEXT("{0}_{1}_{2}"), { ComponentNameStr, OutputName.ToString(), NodeNamestr }))
108 Возвращает FName(TEXT("-- Unknown --"))
```

<a id="sym-133521"></a>

## UE::Dataflow::FRenderableTypeInstance::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeInstance.cpp, строка 111 · function

```
void UE::Dataflow::FRenderableTypeInstance::GetPrimitiveComponents(FRenderableComponents & OutComponents) const
```

AST · строки 111–121

```
113 Если (RenderableType)
115   Вызывает RenderableType->GetPrimitiveComponents(*this, OutComponents)
116   Если (Node)
118     Вызывает Node->OnRenderOutput(EvaluationContext, OutputName, RenderableType->GetRenderGroup(), OutComponents.GetComponents())
```

<a id="sym-133522"></a>

## UE::Dataflow::FRenderableTypeInstance::ComputeCacheKey

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeInstance.cpp, строка 123 · function

```
FContextCacheKey UE::Dataflow::FRenderableTypeInstance::ComputeCacheKey() const
```

AST · строки 123–135

```
125 Объявляет — FContextCacheKey OutputCacheKey = 0;
126 Если (Node)
128   Если (const FDataflowOutput* Output = Node->FindOutput(OutputName))
130     Записывает в OutputCacheKey значение Output->CacheKey()
133 Объявляет — const uint32 RenderGroupHash = GetTypeHash(RenderableType? RenderableType->GetRenderGroup(): NAME_None);
134 Возвращает ::HashCombine(OutputCacheKey, RenderGroupHash)
```

<a id="sym-133523"></a>

## UE::Dataflow::FRenderableTypeInstance::HasMetadata

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeInstance.cpp, строка 137 · function

```
bool UE::Dataflow::FRenderableTypeInstance::HasMetadata(const FDataflowOutput & Output,FName Metadata)
```

AST · строки 137–144

```
139 Если (const FProperty* Property = Output.GetProperty())
141   Возвращает Property->HasMetaData(Metadata)
143 Возвращает false
```

<a id="sym-133524"></a>

## UE::Dataflow::FRenderableTypeInstance::GetAllRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeInstance.cpp, строка 146 · function

```
TArray<UDataflowRenderableTypeSettings * > UE::Dataflow::FRenderableTypeInstance::GetAllRenderSettings() const
```

AST · строки 146–162

```
148 Объявляет — TArray<UDataflowRenderableTypeSettings*> OutSettings;
149 Если (RenderableType)
151   Объявляет — TArray<const UClass*> SettingsClasses;
152   Вызывает RenderableType->GetSettingsClasses(SettingsClasses)
153   Перебор — for (const UClass* SettingsClass : SettingsClasses)
155     Если (UDataflowRenderableTypeSettings* Settings = GetRenderSettings(SettingsClass))
157       Вызывает OutSettings.AddUnique(Settings)
161 Возвращает OutSettings
```

<a id="sym-133525"></a>

## UE::Dataflow::FRenderableTypeInstance::GetRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeInstance.cpp, строка 164 · function

```
UDataflowRenderableTypeSettings * UE::Dataflow::FRenderableTypeInstance::GetRenderSettings(const UClass * SettingsClass) const
```

AST · строки 164–180

```
166 Если (SettingsClass)
168   Если (SettingsClass->IsChildOf<UDataflowRenderableTypeSettings>())
170     Объявляет — const FContextCacheKey RenderSettingsKey = ::GetTypeHash(SettingsClass);
171     Если (!EvaluationContext.HasData(RenderSettingsKey))
173       Объявляет — TObjectPtr<UDataflowRenderableTypeSettings> NewRenderSettings = NewObject<UDataflowRenderableTypeSettings>(GetTransientPackageAsObject(), SettingsClass);
174       Вызывает EvaluationContext.SetData(RenderSettingsKey, nullptr, NewRenderSettings, FGuid(), /*ValueHash*/0, UE::Dataflow::FTimestamp::Current())
176     Возвращает EvaluationContext.GetData<TObjectPtr<UDataflowRenderableTypeSettings>>(RenderSettingsKey, nullptr, {}).Get()
179 Возвращает nullptr
```

<a id="sym-133526"></a>

## UE::Dataflow::FRenderableTypeInstance::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeInstance.cpp, строка 182 · function

```
const FDataflowNode::FAttributeKey UE::Dataflow::FRenderableTypeInstance::GetVertexAttributeToVisualize() const
```

AST · строки 182–189

```
184 Если (RenderableType && Node)
186   Возвращает Node->GetVertexAttributeToVisualize(EvaluationContext, OutputName, RenderableType->GetRenderGroup())
188 Возвращает {}
```

<a id="sym-133527"></a>

## UE::Dataflow::FRenderableTypeInstance::GetSelectionToVisualize

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeInstance.cpp, строка 191 · function

```
const void UE::Dataflow::FRenderableTypeInstance::GetSelectionToVisualize(FDataflowSelection & OutSelection) const
```

AST · строки 191–197

```
193 Если (RenderableType && Node)
195   Возвращает Node->GetSelectionToVisualize(EvaluationContext, OutputName, RenderableType->GetRenderGroup(), OutSelection)
```

<a id="sym-133528"></a>

## UE::Dataflow::FRenderableTypeRegistry::GetInstance

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeRegistry.cpp, строка 10 · function

```
FRenderableTypeRegistry & UE::Dataflow::FRenderableTypeRegistry::GetInstance()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FRenderableTypeRegistry Instance;
13 Возвращает Instance
```

<a id="sym-133529"></a>

## UE::Dataflow::FRenderableTypeRegistry::Register

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeRegistry.cpp, строка 16 · function

```
void UE::Dataflow::FRenderableTypeRegistry::Register(const IRenderableType * RenderableType)
```

AST · строки 16–29

```
18 Если (RenderableType)
20   Объявляет — const FName OutputType = RenderableType->GetOutputType();
21   Если (FAnyTypesRegistry::IsAnyTypeStatic(OutputType))
23     Вызывает RegisteredAnyTypes.Add(OutputType)
25   Вызывает RenderableTypesByPrimaryType .FindOrAdd(OutputType) .Add(RenderableType)
```

<a id="sym-133530"></a>

## UE::Dataflow::FRenderableTypeRegistry::GetRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeRegistry.cpp, строка 31 · function

```
const FRenderableTypeRegistry::FRenderableTypes & UE::Dataflow::FRenderableTypeRegistry::GetRenderableTypes(FName PrimaryType) const
```

Границы Ctags · строки 31–51

```
33 Объявляет — static const FRenderableTypes EmptyTypes;
35 Если (const FRenderableTypes* RenderableTypes = RenderableTypesByPrimaryType.Find(PrimaryType))
37   Возвращает *RenderableTypes
40 Перебор — for (FName RegisteredAnyType : RegisteredAnyTypes)
42   Если (FAnyTypesRegistry::AreTypesCompatibleStatic(PrimaryType, RegisteredAnyType))
44     Если (const FRenderableTypes* RenderableTypes = RenderableTypesByPrimaryType.Find(RegisteredAnyType))
46       Возвращает *RenderableTypes
50 Возвращает EmptyTypes
```

<a id="sym-133531"></a>

## UDataflowRenderableTypeSettings::RegisterSection

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeSettings.cpp, строка 7 · function

```
void UDataflowRenderableTypeSettings::RegisterSection(UClass * Class,FName Name,const FText & DisplayName,TConstArrayView<FName> Categories)
```

AST · строки 7–20

```
9 Если (Class)
11   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
12   Объявляет — TSharedRef<FPropertySection> Section = PropertyModule.FindOrCreateSection(Class->GetFName(), Name, DisplayName);
15   Перебор — for (const FName& Category : Categories)
17     Вызывает Section->AddCategory(Category)
```

<a id="sym-133532"></a>

## FDataflowColorCommonRenderSettings::FDataflowColorCommonRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeUtils.cpp, строка 33 · function

```
FDataflowColorCommonRenderSettings::FDataflowColorCommonRenderSettings()
```

AST · строки 33–41

```
35 Объявляет — constexpr bool bOnlyRGB = true;
36 Вызывает ColorRamp.SetColorAtTime(0.0f, FLinearColor::Red, bOnlyRGB)
37 Вызывает ColorRamp.SetColorAtTime(0.25f, FLinearColor::Yellow, bOnlyRGB)
38 Вызывает ColorRamp.SetColorAtTime(0.5f, FLinearColor::Green, bOnlyRGB)
39 Вызывает ColorRamp.SetColorAtTime(0.75f, FLinearColor(FColor::Purple), bOnlyRGB)
40 Вызывает ColorRamp.SetColorAtTime(1.0f, FLinearColor::Blue, bOnlyRGB)
```

<a id="sym-133533"></a>

## UE::Dataflow::Rendering::Private::ConvertUvToPosition

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeUtils.cpp, строка 49 · function

```
FVector3d UE::Dataflow::Rendering::Private::ConvertUvToPosition(const FVector2f & Uv)
```

AST · строки 49–52

```
51 Возвращает FVector3d((1 - Uv.Y) * UvScaleFactor, (Uv.X * UvScaleFactor), 0)
```

<a id="sym-133534"></a>

## UE::Dataflow::Rendering::GetVertexMaterial

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeUtils.cpp, строка 57 · function

```
UMaterial * UE::Dataflow::Rendering::GetVertexMaterial()
```

AST · строки 57–60

```
59 Возвращает FDataflowEditorStyle::Get().VertexMaterial
```

<a id="sym-133535"></a>

## UE::Dataflow::Rendering::GenerateUvMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeUtils.cpp, строка 64 · function

```
TSharedPtr<UE::Geometry::FDynamicMesh3> UE::Dataflow::Rendering::GenerateUvMesh(const FMeshDescription & MeshDescription,int32 UvChannel)
```

AST · строки 64–74

```
66 Если (UvChannel < MeshDescription.GetNumUVElementChannels())
68   Объявляет — UE::Geometry::FMeshDescriptionUVsToDynamicMesh Converter;
69   Записывает в Converter.UVLayerIndex значение UvChannel
70   Записывает в Converter.ScaleFactor значение Private::UvScaleFactor
71   Возвращает Converter.GetUVMesh(&MeshDescription)
73 Возвращает {}
```

<a id="sym-133536"></a>

## UE::Dataflow::Rendering::GenerateUvMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeUtils.cpp, строка 78 · function

```
TSharedPtr<UE::Geometry::FDynamicMesh3> UE::Dataflow::Rendering::GenerateUvMesh(const UStaticMesh & StaticMesh,int32 UvChannel)
```

AST · строки 78–85

```
80 Если (const FMeshDescription* MeshDescription = StaticMesh.GetMeshDescription(0))
82   Возвращает GenerateUvMesh(*MeshDescription, UvChannel)
84 Возвращает {}
```

<a id="sym-133537"></a>

## UE::Dataflow::Rendering::GenerateUvMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeUtils.cpp, строка 89 · function

```
TSharedPtr<UE::Geometry::FDynamicMesh3> UE::Dataflow::Rendering::GenerateUvMesh(const USkeletalMesh & SkeletalMesh,int32 UvChannel)
```

AST · строки 89–96

```
91 Если (const FMeshDescription* MeshDescription = SkeletalMesh.GetMeshDescription(0))
93   Возвращает GenerateUvMesh(*MeshDescription, UvChannel)
95 Возвращает {}
```

<a id="sym-133538"></a>

## UE::Dataflow::Rendering::GenerateUvMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeUtils.cpp, строка 100 · function

```
TSharedPtr<UE::Geometry::FDynamicMesh3> UE::Dataflow::Rendering::GenerateUvMesh(const UE::Geometry::FDynamicMesh3 & DynamicMesh,int32 UvChannel)
```

AST · строки 100–114

```
103 Объявляет — FMeshDescription MeshDescription;
105 Объявляет — FStaticMeshAttributes Attributes(MeshDescription);
106 Вызывает Attributes.Register()
107 Объявляет — FConversionToMeshDescriptionOptions ConverterOptions;
108 Объявляет — FDynamicMeshToMeshDescription Converter(ConverterOptions);
109 Вызывает Converter.Convert(&DynamicMesh, MeshDescription)
113 Возвращает GenerateUvMesh(MeshDescription, UvChannel)
```

<a id="sym-133539"></a>

## UE::Dataflow::Rendering::GenerateUvMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeUtils.cpp, строка 118 · function

```
TSharedPtr<UE::Geometry::FDynamicMesh3> UE::Dataflow::Rendering::GenerateUvMesh(const FManagedArrayCollection & Collection,int32 UvChannel)
```

AST · строки 118–157

```
120 Объявляет — const GeometryCollection::Facades::FCollectionUVFacade UVFacade(Collection);
121 Объявляет — const GeometryCollection::Facades::FCollectionMeshFacade MeshFacade(Collection);
122 Если (!UVFacade.IsValid() || !MeshFacade.IndicesAttribute.IsValid())
124   Возвращает {}
127 Если (!UVFacade.FindUVLayer(UvChannel))
129   Возвращает {}
132 Объявляет — TSharedPtr<FDynamicMesh3> MeshOut = MakeShared<FDynamicMesh3>();
135 Вызывает MeshOut->BeginUnsafeVerticesInsert()
136 Объявляет — const TManagedArray<FVector2f>& UVs = UVFacade.GetUVLayer(UvChannel);
137 Цикл — for (int32 UvIndex = 0; UvIndex < UVs.Num(); ++UvIndex)
139   Вызывает MeshOut->InsertVertex(UvIndex, Private::ConvertUvToPosition(UVs[UvIndex]), true)
141 Вызывает MeshOut->EndUnsafeVerticesInsert()
144 Вызывает MeshOut->BeginUnsafeTrianglesInsert()
145 Цикл — for (int32 TriIndex = 0; TriIndex < MeshFacade.IndicesAttribute.Num(); ++TriIndex)
147   Объявляет — const bool bIsVisible = (MeshFacade.VisibleAttribute.IsValid()) ? MeshFacade.VisibleAttribute.Get()[TriIndex] : true;
148   Если (bIsVisible)
150     Объявляет — const FIntVector& Triangle = MeshFacade.IndicesAttribute[TriIndex];
151     Вызывает MeshOut->InsertTriangle(TriIndex, { Triangle.X, Triangle.Y, Triangle.Z }, 0, true)
154 Вызывает MeshOut->EndUnsafeTrianglesInsert()
156 Возвращает MeshOut
```

<a id="sym-133540"></a>

## UE::Dataflow::Rendering::SetUvMaterial

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeUtils.cpp, строка 161 · function

```
void UE::Dataflow::Rendering::SetUvMaterial(UDynamicMeshComponent & Component,int32 MaterialIndex)
```

AST · строки 161–166

```
163 Объявляет — UMaterialInterface* UvMaterial = LoadObject<UMaterialInterface>(nullptr, TEXT("/UVEditor/Materials/UVEditor_UnwrapMaterial"));
164 Вызывает Component.SetMaterial(MaterialIndex, UvMaterial)
165 Вызывает Component.SetTwoSided(true)
```

<a id="sym-133541"></a>

## UE::Dataflow::Rendering::AddDynamicMeshComponent

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeUtils.cpp, строка 170 · function

```
UDynamicMeshComponent * UE::Dataflow::Rendering::AddDynamicMeshComponent(UE::Geometry::FDynamicMesh3 && DynamicMesh,FRenderableComponents & OutComponents)
```

AST · строки 170–178

```
172 Если (UDynamicMeshComponent* Component = OutComponents.AddNewComponent<UDynamicMeshComponent>())
174   Вызывает Component->SetMesh(MoveTemp(DynamicMesh))
175   Возвращает Component
177 Возвращает nullptr
```

<a id="sym-133542"></a>

## UE::Dataflow::Rendering::GetUVChannelFromInstance

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeUtils.cpp, строка 182 · function

```
int32 UE::Dataflow::Rendering::GetUVChannelFromInstance(const FRenderableTypeInstance & Instance,int32 DefaultValue)
```

AST · строки 182–186

```
184 Объявляет — const static FName DataflowUVChannelName(TEXT("DataflowUVChannel"));
185 Возвращает Instance.GetOutputValueByType<int32>(DefaultValue, DataflowUVChannelName)
```

<a id="sym-133543"></a>

## UE::Dataflow::Rendering::GetColor

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeUtils.cpp, строка 190 · function

```
FLinearColor UE::Dataflow::Rendering::GetColor(const int32 InIdx,const FBox & InComponentBoundingBox,const FVector & InCenter,float InSize,const FDataflowColorCommonRenderSettings & InSettings)
```

AST · строки 190–313

```
193 Объявляет — FLinearColor Color = FLinearColor::White;
195 Если (InSettings.ColorMethod == EDataflowColorMethodType::Constant)
197   Записывает в Color значение InSettings.Color
199 Иначе
199   Если (InSettings.ColorMethod == EDataflowColorMethodType::Random)
201     Записывает в Color значение UE::Dataflow::Color::GetRandomColor(InSettings.RandomSeed, InIdx)
203   Иначе
203     Если (InSettings.ColorMethod == EDataflowColorMethodType::BySize)
205       Если (InSize < InSettings.SizeMin)
207         Записывает в InSize значение InSettings.SizeMin
209       Иначе
209         Если (InSize > InSettings.SizeMax)
211           Записывает в InSize значение InSettings.SizeMax
214       Если (InSettings.SizeMax - InSettings.SizeMin > UE_SMALL_NUMBER)
216         Объявляет — float NormSize = (InSize - InSettings.SizeMin) / (InSettings.SizeMax - InSettings.SizeMin);
218         Записывает в Color значение InSettings.ColorRamp.GetLinearColorValue(NormSize)
221     Иначе
221       Если (InSettings.ColorMethod == EDataflowColorMethodType::BoundingBox)
223         Если (InComponentBoundingBox.GetExtent().X > UE_SMALL_NUMBER && InComponentBoundingBox.GetExtent().Y > UE_SMALL_NUMBER && InComponentBoundingBox.GetExtent().Z > UE_SMALL_NUMBER)
227           Объявляет — float DeltaX = (InCenter.X - InComponentBoundingBox.Min.X) / (InComponentBoundingBox.Max.X - InComponentBoundingBox.Min.X);
228           Объявляет — float DeltaY = (InCenter.Y - InComponentBoundingBox.Min.Y) / (InComponentBoundingBox.Max.Y - InComponentBoundingBox.Min.Y);
229           Объявляет — float DeltaZ = (InCenter.Z - InComponentBoundingBox.Min.Z) / (InComponentBoundingBox.Max.Z - InComponentBoundingBox.Min.Z);
231           Выбор ветви — switch (InSettings.PermutationIndex)
233             Ветка 0
234               Записывает в Color значение FLinearColor(DeltaX, DeltaY, DeltaZ)
235               Выходит из ближайшего цикла или switch — break;
236             Ветка 1
237               Записывает в Color значение FLinearColor(DeltaX, 1.f - DeltaY, DeltaZ)
238               Выходит из ближайшего цикла или switch — break;
239             Ветка 2
240               Записывает в Color значение FLinearColor(DeltaX, DeltaY, 1.f - DeltaZ)
241               Выходит из ближайшего цикла или switch — break;
242             Ветка 3
243               Записывает в Color значение FLinearColor(DeltaX, 1.f - DeltaY, 1.f - DeltaZ)
244               Выходит из ближайшего цикла или switch — break;
245             Ветка 4
246               Записывает в Color значение FLinearColor(DeltaX, DeltaZ, DeltaY)
247               Выходит из ближайшего цикла или switch — break;
248             Ветка 5
249               Записывает в Color значение FLinearColor(DeltaX, 1.f - DeltaZ, DeltaY)
250               Выходит из ближайшего цикла или switch — break;
251             Ветка 6
252               Записывает в Color значение FLinearColor(DeltaX, DeltaZ, 1.f - DeltaY)
253               Выходит из ближайшего цикла или switch — break;
254             Ветка 7
255               Записывает в Color значение FLinearColor(DeltaX, 1.f - DeltaZ, 1.f - DeltaY)
256               Выходит из ближайшего цикла или switch — break;
257             Ветка 8
258               Записывает в Color значение FLinearColor(DeltaY, DeltaX, DeltaZ)
259               Выходит из ближайшего цикла или switch — break;
260             Ветка 9
261               Записывает в Color значение FLinearColor(DeltaY, 1.f - DeltaX, DeltaZ)
262               Выходит из ближайшего цикла или switch — break;
263             Ветка 10
264               Записывает в Color значение FLinearColor(DeltaY, DeltaX, 1.f - DeltaZ)
265               Выходит из ближайшего цикла или switch — break;
266             Ветка 11
267               Записывает в Color значение FLinearColor(DeltaY, 1.f - DeltaX, 1.f - DeltaZ)
268               Выходит из ближайшего цикла или switch — break;
269             Ветка 12
270               Записывает в Color значение FLinearColor(DeltaY, DeltaZ, DeltaX)
271               Выходит из ближайшего цикла или switch — break;
272             Ветка 13
273               Записывает в Color значение FLinearColor(DeltaY, 1.f - DeltaZ, DeltaX)
274               Выходит из ближайшего цикла или switch — break;
275             Ветка 14
276               Записывает в Color значение FLinearColor(DeltaY, DeltaZ, 1.f - DeltaX)
277               Выходит из ближайшего цикла или switch — break;
278             Ветка 15
279               Записывает в Color значение FLinearColor(DeltaY, 1.f - DeltaZ, 1.f - DeltaX)
280               Выходит из ближайшего цикла или switch — break;
281             Ветка 16
282               Записывает в Color значение FLinearColor(DeltaZ, DeltaX, DeltaY)
283               Выходит из ближайшего цикла или switch — break;
284             Ветка 17
285               Записывает в Color значение FLinearColor(DeltaZ, 1.f - DeltaX, DeltaY)
286               Выходит из ближайшего цикла или switch — break;
287             Ветка 18
288               Записывает в Color значение FLinearColor(DeltaZ, DeltaX, 1.f - DeltaY)
289               Выходит из ближайшего цикла или switch — break;
290             Ветка 19
291               Записывает в Color значение FLinearColor(DeltaZ, 1.f - DeltaX, 1.f - DeltaY)
292               Выходит из ближайшего цикла или switch — break;
293             Ветка 20
294               Записывает в Color значение FLinearColor(DeltaZ, DeltaY, DeltaX)
295               Выходит из ближайшего цикла или switch — break;
296             Ветка 21
297               Записывает в Color значение FLinearColor(DeltaZ, 1.f - DeltaY, DeltaX)
298               Выходит из ближайшего цикла или switch — break;
299             Ветка 22
300               Записывает в Color значение FLinearColor(DeltaZ, DeltaY, 1.f - DeltaX)
301               Выходит из ближайшего цикла или switch — break;
302             Ветка 23
303               Записывает в Color значение FLinearColor(DeltaZ, 1.f - DeltaY, 1.f - DeltaX)
304               Выходит из ближайшего цикла или switch — break;
305             Ветка default
306               Записывает в Color значение FLinearColor(DeltaX, DeltaY, DeltaZ)
307               Выходит из ближайшего цикла или switch — break;
312 Возвращает Color
```

<a id="sym-133544"></a>

## UE::Dataflow::RenderGeometry::BuildCapsuleMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeUtils.cpp, строка 321 · function

```
UE::Geometry::FDynamicMesh3 UE::Dataflow::RenderGeometry::BuildCapsuleMesh(float Radius,float Length)
```

AST · строки 321–341

```
323 Объявляет — UE::Geometry::FCapsuleGenerator Generator;
324 Записывает в Generator.Radius значение Radius
325 Записывает в Generator.SegmentLength значение Length
326 Записывает в Generator.NumHemisphereArcSteps значение 6
327 Записывает в Generator.NumCircleSteps значение 12
328 Вызывает Generator.Generate()
330 Объявляет — UE::Geometry::FDynamicMesh3 Mesh(&Generator);
333 Объявляет — const double OffsetZ = -(double)Length * 0.5;
334 Перебор — for (int32 VID : Mesh.VertexIndicesItr())
336   Объявляет — FVector3d V = Mesh.GetVertex(VID);
337   Обновляет V.Z операцией += с OffsetZ
338   Вызывает Mesh.SetVertex(VID, V)
340 Возвращает Mesh
```

<a id="sym-133545"></a>

## UE::Dataflow::RenderGeometry::BuildTaperedCapsuleMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeUtils.cpp, строка 345 · function

```
UE::Geometry::FDynamicMesh3 UE::Dataflow::RenderGeometry::BuildTaperedCapsuleMesh(float Radius0,float Radius1,float Length,int32 ArcSteps,int32 CircleSteps)
```

AST · строки 345–428

```
347 Объявляет — UE::Geometry::FDynamicMesh3 Mesh;
348 Объявляет — const double HalfLength = (double)Length * 0.5;
349 Объявляет — const double DTheta = 2.0 * UE_DOUBLE_PI / CircleSteps;
352 Объявляет — TArray<TTuple<double, double>> Profile;
355 Вызывает Profile.Add(MakeTuple(0.0, -HalfLength - (double)Radius0))
357 Цикл — for (int32 i = 1; i <= ArcSteps; ++i)
359   Объявляет — const double Phi = (UE_DOUBLE_PI * 0.5) * (double)i / (double)ArcSteps;
360   Вызывает Profile.Add(MakeTuple((double)Radius0 * FMath::Sin(Phi), -HalfLength - (double)Radius0 * FMath::Cos(Phi)))
363 Вызывает Profile.Add(MakeTuple((double)Radius1, HalfLength))
365 Цикл — for (int32 i = ArcSteps - 1; i >= 0; --i)
367   Объявляет — const double Phi = (UE_DOUBLE_PI * 0.5) * (double)i / (double)ArcSteps;
368   Вызывает Profile.Add(MakeTuple((double)Radius1 * FMath::Sin(Phi), HalfLength + (double)Radius1 * FMath::Cos(Phi)))
372 Объявляет — const int32 N = Profile.Num();
373 Объявляет — TArray<TArray<int32>> Rings;
374 Вызывает Rings.SetNum(N)
376 Цикл — for (int32 PIdx = 0; PIdx < N; ++PIdx)
378   Объявляет — const double R = Profile[PIdx].Get<0>();
379   Объявляет — const double Z = Profile[PIdx].Get<1>();
380   Если (FMath::IsNearlyZero(R))
382     Вызывает Rings[PIdx].Add(Mesh.AppendVertex(FVector3d(0.0, 0.0, Z)))
384   Иначе
386     Цикл — for (int32 CIdx = 0; CIdx < CircleSteps; ++CIdx)
388       Объявляет — const double Theta = CIdx * DTheta;
389       Вызывает Rings[PIdx].Add(Mesh.AppendVertex(FVector3d(R * FMath::Cos(Theta), R * FMath::Sin(Theta), Z)))
395 Цикл — for (int32 PIdx = 0; PIdx + 1 < N; ++PIdx)
397   Объявляет — const TArray<int32>& RingA = Rings[PIdx];
398   Объявляет — const TArray<int32>& RingB = Rings[PIdx + 1];
400   Если (RingA.Num() == 1)
402     Объявляет — const int32 Pole = RingA[0];
403     Цикл — for (int32 CIdx = 0; CIdx < CircleSteps; ++CIdx)
405       Вызывает Mesh.AppendTriangle(Pole, RingB[CIdx], RingB[(CIdx + 1) % CircleSteps])
408   Иначе
408     Если (RingB.Num() == 1)
410       Объявляет — const int32 Pole = RingB[0];
411       Цикл — for (int32 CIdx = 0; CIdx < CircleSteps; ++CIdx)
413         Вызывает Mesh.AppendTriangle(RingA[CIdx], Pole, RingA[(CIdx + 1) % CircleSteps])
416     Иначе
418       Цикл — for (int32 CIdx = 0; CIdx < CircleSteps; ++CIdx)
420         Объявляет — const int32 Next = (CIdx + 1) % CircleSteps;
421         Вызывает Mesh.AppendTriangle(RingA[CIdx], RingB[CIdx], RingB[Next])
422         Вызывает Mesh.AppendTriangle(RingA[CIdx], RingB[Next], RingA[Next])
427 Возвращает Mesh
```

<a id="sym-133546"></a>

## UE::Dataflow::RenderGeometry::BuildConvexMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeUtils.cpp, строка 432 · function

```
UE::Geometry::FDynamicMesh3 UE::Dataflow::RenderGeometry::BuildConvexMesh(const FKConvexElem & Elem)
```

AST · строки 432–452

```
434 Объявляет — UE::Geometry::FDynamicMesh3 Mesh;
436 Если (Elem.VertexData.IsEmpty() || Elem.IndexData.Num() < 3)
438   Возвращает Mesh
441 Перебор — for (const FVector& V : Elem.VertexData)
443   Вызывает Mesh.AppendVertex(FVector3d(V))
446 Цикл — for (int32 Tri = 0; Tri + 2 < Elem.IndexData.Num(); Tri += 3)
448   Вызывает Mesh.AppendTriangle(Elem.IndexData[Tri], Elem.IndexData[Tri + 1], Elem.IndexData[Tri + 2])
451 Возвращает Mesh
```

<a id="sym-133547"></a>

## UE::Dataflow::RenderGeometry::AddAggGeomComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeUtils.cpp, строка 456 · function

```
void UE::Dataflow::RenderGeometry::AddAggGeomComponents(const FKAggregateGeom & AggGeom,const FTransform & BoneTransform,FName BoneName,FRenderableComponents & OutComponents,UObject * ComponentParent,UMaterialInstanceDynamic * MaterialInstance,int32 & InOutShapeCounter)
```

AST · строки 456–550

```
465 Объявляет — auto MakeName = [&](const TCHAR* ShapeType) -> FName { return BoneName.IsNone() ? FName(FString::Printf(TEXT("[%d]_(%s)"), InOutShapeCounter, ShapeType)) : FName(FString::Printf(TEXT("[%d]_%s_(%s)"), InOutShapeCounter, *BoneName.ToString(), ShapeType)); };
473 Перебор — for (const FKSphereElem& Elem : AggGeom.SphereElems)
475   Если (UStaticMesh* SphereMesh = GetDataflowSphere())
477     Если (UStaticMeshComponent* Comp = OutComponents.AddNewComponent<UStaticMeshComponent>(MakeName(TEXT("Sphere")), ComponentParent))
479       Вызывает Comp->SetStaticMesh(SphereMesh)
480       Вызывает Comp->SetCollisionEnabled(ECollisionEnabled::NoCollision)
481       Объявляет — FTransform T(FQuat::Identity, BoneTransform.TransformPosition(FVector(Elem.Center)));
482       Вызывает T.SetScale3D(FVector(Elem.Radius / 50.f))
483       Вызывает Comp->SetWorldTransform(T)
484       Вызывает Comp->SetMaterial(0, MaterialInstance)
487   Операция — ++InOutShapeCounter
491 Перебор — for (const FKBoxElem& Elem : AggGeom.BoxElems)
493   Если (UStaticMesh* BoxMesh = GetDataflowBox())
495     Если (UStaticMeshComponent* Comp = OutComponents.AddNewComponent<UStaticMeshComponent>(MakeName(TEXT("Box")), ComponentParent))
497       Вызывает Comp->SetStaticMesh(BoxMesh)
498       Вызывает Comp->SetCollisionEnabled(ECollisionEnabled::NoCollision)
499       Объявляет — FTransform T = Elem.GetTransform() * BoneTransform;
500       Вызывает T.SetScale3D(FVector(Elem.X, Elem.Y, Elem.Z) / 100.f)
501       Вызывает Comp->SetWorldTransform(T)
502       Вызывает Comp->SetMaterial(0, MaterialInstance)
505   Операция — ++InOutShapeCounter
509 Перебор — for (const FKSphylElem& Elem : AggGeom.SphylElems)
511   Если (UDynamicMeshComponent* Comp = OutComponents.AddNewComponent<UDynamicMeshComponent>(MakeName(TEXT("Capsule")), ComponentParent))
513     Вызывает Comp->SetMesh(BuildCapsuleMesh(Elem.Radius, Elem.Length))
514     Вызывает Comp->SetCollisionEnabled(ECollisionEnabled::NoCollision)
515     Вызывает Comp->SetWorldTransform(Elem.GetTransform() * BoneTransform)
516     Вызывает Comp->SetOverrideRenderMaterial(MaterialInstance)
518   Операция — ++InOutShapeCounter
522 Перебор — for (const FKTaperedCapsuleElem& Elem : AggGeom.TaperedCapsuleElems)
524   Если (UDynamicMeshComponent* Comp = OutComponents.AddNewComponent<UDynamicMeshComponent>(MakeName(TEXT("TaperedCapsule")), ComponentParent))
526     Вызывает Comp->SetMesh(BuildTaperedCapsuleMesh(Elem.Radius0, Elem.Radius1, Elem.Length))
527     Вызывает Comp->SetCollisionEnabled(ECollisionEnabled::NoCollision)
528     Вызывает Comp->SetWorldTransform(Elem.GetTransform() * BoneTransform)
529     Вызывает Comp->SetOverrideRenderMaterial(MaterialInstance)
531   Операция — ++InOutShapeCounter
535 Перебор — for (const FKConvexElem& Elem : AggGeom.ConvexElems)
537   Объявляет — UE::Geometry::FDynamicMesh3 ConvexMesh = BuildConvexMesh(Elem);
538   Если (ConvexMesh.TriangleCount() > 0)
540     Если (UDynamicMeshComponent* Comp = OutComponents.AddNewComponent<UDynamicMeshComponent>(MakeName(TEXT("Convex")), ComponentParent))
542       Вызывает Comp->SetMesh(MoveTemp(ConvexMesh))
543       Вызывает Comp->SetCollisionEnabled(ECollisionEnabled::NoCollision)
544       Вызывает Comp->SetWorldTransform(Elem.GetTransform() * BoneTransform)
545       Вызывает Comp->SetOverrideRenderMaterial(MaterialInstance)
548   Операция — ++InOutShapeCounter
```

<a id="sym-133548"></a>

## UE::Dataflow::RenderGeometry::AddAggGeomComponents::__anon471cecd20102

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowRenderableTypeUtils.cpp, строка 466 · function

```
FName UE::Dataflow::RenderGeometry::AddAggGeomComponents::__anon471cecd20102(const TCHAR* ShapeType)
```

Лямбда AST · строки 466–470

```
465 Захват лямбды — [&]
467 Возвращает BoneName.IsNone() ? FName(FString::Printf(TEXT("[%d]_(%s)"), InOutShapeCounter, ShapeType)) : FName(FString::Printf(TEXT("[%d]_%s_(%s)"), InOutShapeCounter, *BoneName.ToString(), ShapeType))
```

<a id="sym-133549"></a>

## UDataflowFloatSamplerRenderSettings::UDataflowFloatSamplerRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSamplerRenderableType.cpp, строка 26 · function

```
UDataflowFloatSamplerRenderSettings::UDataflowFloatSamplerRenderSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–31

```
26 Инициализирует — : Super(ObjectInitializer)
28 Объявляет — constexpr bool bOnlyRGB = true;
29 Вызывает ColorRamp.SetColorAtTime(0.0f, FLinearColor::Green, bOnlyRGB)
30 Вызывает ColorRamp.SetColorAtTime(1.0f, FLinearColor::Blue, bOnlyRGB)
```

<a id="sym-133550"></a>

## UE::Dataflow::Private::GetPointsOnSlice

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSamplerRenderableType.cpp, строка 35 · function

```
TArray<FVector> UE::Dataflow::Private::GetPointsOnSlice(const FVector & InCenter,const FVector & InExtent,const EDataflowSlicePlane & InPlane,float InPointSeparation,const float InOffset)
```

AST · строки 35–102

```
37 Объявляет — TArray<FVector> OutPoints;
39 Объявляет — FVector NewExtent;
41 Если (InPointSeparation < SMALL_NUMBER)
43   Записывает в InPointSeparation значение 2.f
46 Записывает в NewExtent.X значение (FMath::CeilToDouble(InExtent.X / InPointSeparation) + 1.f) * InPointSeparation
47 Записывает в NewExtent.Y значение (FMath::CeilToDouble(InExtent.Y / InPointSeparation) + 1.f) * InPointSeparation
48 Записывает в NewExtent.Z значение (FMath::CeilToDouble(InExtent.Z / InPointSeparation) + 1.f) * InPointSeparation
50 Объявляет — FVector Min = InCenter - 0.5 * NewExtent;
51 Объявляет — FVector Max = InCenter + 0.5 * NewExtent;
53 Объявляет — const int32 NumX = FMath::Min(1000, int32(NewExtent.X / InPointSeparation)) + 1;
54 Объявляет — const int32 NumY = FMath::Min(1000, int32(NewExtent.Y / InPointSeparation)) + 1;
55 Объявляет — const int32 NumZ = FMath::Min(1000, int32(NewExtent.Z / InPointSeparation)) + 1;
57 Объявляет — float X, Y, Z;
58 Если (InPlane == EDataflowSlicePlane::XYPlane)
60   Цикл — for (int32 IdxX = 0; IdxX < NumX; ++IdxX)
62     Цикл — for (int32 IdxY = 0; IdxY < NumY; ++IdxY)
64       Записывает в X значение Min.X + float(IdxX) * InPointSeparation
65       Записывает в Y значение Min.Y + float(IdxY) * InPointSeparation
66       Записывает в Z значение InCenter.Z + InOffset * 0.5 * InExtent.Z
68       Вызывает OutPoints.Add(FVector(X, Y, Z))
72 Иначе
72   Если (InPlane == EDataflowSlicePlane::YZPlane)
74     Цикл — for (int32 IdxY = 0; IdxY < NumY; ++IdxY)
76       Цикл — for (int32 IdxZ = 0; IdxZ < NumZ; ++IdxZ)
78         Записывает в X значение InCenter.X + InOffset * 0.5 * InExtent.X
79         Записывает в Y значение Min.Y + float(IdxY) * InPointSeparation
80         Записывает в Z значение Min.Z + float(IdxZ) * InPointSeparation
82         Вызывает OutPoints.Add(FVector(X, Y, Z))
86   Иначе
86     Если (InPlane == EDataflowSlicePlane::ZXPlane)
88       Цикл — for (int32 IdxZ = 0; IdxZ < NumZ; ++IdxZ)
90         Цикл — for (int32 IdxX = 0; IdxX < NumX; ++IdxX)
92           Записывает в X значение Min.X + float(IdxX) * InPointSeparation
93           Записывает в Y значение InCenter.Y + InOffset * 0.5 * InExtent.Y
94           Записывает в Z значение Min.Z + float(IdxZ) * InPointSeparation
96           Вызывает OutPoints.Add(FVector(X, Y, Z))
101 Возвращает OutPoints
```

<a id="sym-133551"></a>

## UE::Dataflow::Private::FFloatSamplerSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSamplerRenderableType.cpp, строка 108 · prototype

```
UE::Dataflow::Private::FFloatSamplerSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FDataflowFloatSampler,Sampler)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133552"></a>

## UE::Dataflow::Private::FFloatSamplerSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSamplerRenderableType.cpp, строка 109 · prototype

```
UE::Dataflow::Private::FFloatSamplerSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Sampler)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133553"></a>

## UE::Dataflow::Private::FFloatSamplerSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSamplerRenderableType.cpp, строка 110 · prototype

```
UE::Dataflow::Private::FFloatSamplerSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133554"></a>

## UE::Dataflow::Private::FFloatSamplerSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSamplerRenderableType.cpp, строка 111 · prototype

```
UE::Dataflow::Private::FFloatSamplerSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS(UDataflowFloatSamplerRenderSettings)
```

[Одноимённые определения макроса](macros.md#macro-1914)

<a id="sym-133555"></a>

## UE::Dataflow::Private::FFloatSamplerSurfaceRenderableType::FFloatSamplerSurfaceRenderableType

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSamplerRenderableType.cpp, строка 114 · function

```
UE::Dataflow::Private::FFloatSamplerSurfaceRenderableType::FFloatSamplerSurfaceRenderableType()
```

AST · строки 114–120

```
116 Объявляет — constexpr bool bDepthTested = false;
117 Записывает в Material значение (bDepthTested) ? LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/PointSetComponentMaterial")) : LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/PointSetOverlaidComponentMaterial"))
```

<a id="sym-133556"></a>

## UE::Dataflow::Private::FFloatSamplerSurfaceRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSamplerRenderableType.cpp, строка 122 · function

```
void UE::Dataflow::Private::FFloatSamplerSurfaceRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 122–188

```
124 Объявляет — const UDataflowFloatSamplerRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowFloatSamplerRenderSettings>();
125 Если (Settings)
127   Объявляет — const FDataflowFloatSampler& InSampler = GetSampler(Instance);
129   Объявляет — FBox RenderBounds = InSampler.GetRenderBounds();
130   Если (Settings->bOverrideBounds)
132     Записывает в RenderBounds.Min значение Settings->Center - Settings->Extent
133     Записывает в RenderBounds.Max значение Settings->Center + Settings->Extent
136   Объявляет — TArray<FVector> Points = GetPointsOnSlice(RenderBounds.GetCenter(), 2.f * RenderBounds.GetExtent(), Settings->Plane, Settings->PointSeparation, Settings->Offset);
138   Объявляет — const int32 NumPoints = Points.Num();
140   Объявляет — TArray<float> Values;
140   Вызывает Values.SetNumUninitialized(NumPoints)
141   Вызывает InSampler.Sample(TArray<FVector3f>(Points), Values)
143   Объявляет — const FName PointComponentName = Instance.GetComponentName(TEXT("FloatSampler"));
145   Объявляет — TArray<FRenderablePoint> RenderablePoints;
146   Вызывает RenderablePoints.SetNumUninitialized(NumPoints)
148   Цикл — for (int32 Idx = 0; Idx < NumPoints; ++Idx)
150     Объявляет — const float AttrValue = FMath::Clamp(Values[Idx], Settings->Min, Settings->Max);
152     Объявляет — FLinearColor LinearColor = FLinearColor::Green;
153     Объявляет — FColor Color = LinearColor.ToFColor(true).WithAlpha(255);
155     Если (Settings->Max - Settings->Min > UE_SMALL_NUMBER)
157       Объявляет — float NormAttrValue = (AttrValue - Settings->Min) / (Settings->Max - Settings->Min);
159       Записывает в LinearColor значение Settings->ColorRamp.GetLinearColorValue(NormAttrValue)
160       Записывает в Color значение LinearColor.ToFColor(true).WithAlpha(255)
163     Записывает в RenderablePoints[Idx] значение FRenderablePoint(Points[Idx], Color, Settings->Size)
167   Объявляет — static const FName BoxComponentName = TEXT("RenderBounds");
169   Если (UBoxComponent* BoxComponent = OutComponents.AddNewComponent<UBoxComponent>(BoxComponentName))
171     Вызывает BoxComponent->SetBoxExtent(RenderBounds.GetExtent())
173     Объявляет — FTransform Transform = FTransform::Identity;
174     Вызывает Transform.SetTranslation(RenderBounds.GetCenter())
176     Вызывает BoxComponent->SetWorldTransform(Transform)
180   Если (UPointSetComponent* PointComponent = OutComponents.AddNewComponent<UPointSetComponent>(PointComponentName))
182     Вызывает PointComponent->ReservePoints(NumPoints)
183     Вызывает PointComponent->AddPoints(RenderablePoints)
185     Вызывает PointComponent->SetPointMaterial(Material)
```

<a id="sym-133557"></a>

## UDataflowVectorSamplerRenderSettings::UDataflowVectorSamplerRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSamplerRenderableType.cpp, строка 196 · function

```
UDataflowVectorSamplerRenderSettings::UDataflowVectorSamplerRenderSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 196–201

```
196 Инициализирует — : Super(ObjectInitializer)
198 Объявляет — constexpr bool bOnlyRGB = true;
199 Вызывает ColorRamp.SetColorAtTime(0.0f, FLinearColor::Green, bOnlyRGB)
200 Вызывает ColorRamp.SetColorAtTime(1.0f, FLinearColor::Blue, bOnlyRGB)
```

<a id="sym-133558"></a>

## UE::Dataflow::Private::FVectorSamplerSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSamplerRenderableType.cpp, строка 207 · prototype

```
UE::Dataflow::Private::FVectorSamplerSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FDataflowVectorSampler,Sampler)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133559"></a>

## UE::Dataflow::Private::FVectorSamplerSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSamplerRenderableType.cpp, строка 208 · prototype

```
UE::Dataflow::Private::FVectorSamplerSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Sampler)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133560"></a>

## UE::Dataflow::Private::FVectorSamplerSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSamplerRenderableType.cpp, строка 209 · prototype

```
UE::Dataflow::Private::FVectorSamplerSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133561"></a>

## UE::Dataflow::Private::FVectorSamplerSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSamplerRenderableType.cpp, строка 210 · prototype

```
UE::Dataflow::Private::FVectorSamplerSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS(UDataflowVectorSamplerRenderSettings)
```

[Одноимённые определения макроса](macros.md#macro-1914)

<a id="sym-133562"></a>

## UE::Dataflow::Private::FVectorSamplerSurfaceRenderableType::FVectorSamplerSurfaceRenderableType

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSamplerRenderableType.cpp, строка 213 · function

```
UE::Dataflow::Private::FVectorSamplerSurfaceRenderableType::FVectorSamplerSurfaceRenderableType()
```

AST · строки 213–219

```
215 Объявляет — constexpr bool bDepthTested = false;
216 Записывает в Material значение (bDepthTested) ? LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/PointSetComponentMaterial")) : LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/PointSetOverlaidComponentMaterial"))
```

<a id="sym-133563"></a>

## UE::Dataflow::Private::FVectorSamplerSurfaceRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSamplerRenderableType.cpp, строка 221 · function

```
void UE::Dataflow::Private::FVectorSamplerSurfaceRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 221–298

```
223 Объявляет — const UDataflowVectorSamplerRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowVectorSamplerRenderSettings>();
224 Если (Settings)
226   Объявляет — const FDataflowVectorSampler& InSampler = GetSampler(Instance);
228   Объявляет — FBox RenderBounds = InSampler.GetRenderBounds();
229   Если (Settings->bOverrideBounds)
231     Записывает в RenderBounds.Min значение Settings->Center - Settings->Extent
232     Записывает в RenderBounds.Max значение Settings->Center + Settings->Extent
235   Объявляет — TArray<FVector> Points = GetPointsOnSlice(RenderBounds.GetCenter(), 2.f * RenderBounds.GetExtent(), Settings->Plane, Settings->Delta, Settings->Offset);
237   Объявляет — const int32 NumPoints = Points.Num();
239   Объявляет — TArray<FVector3f> Values;
239   Вызывает Values.SetNumUninitialized(NumPoints)
240   Вызывает InSampler.Sample(TArray<FVector3f>(Points), Values)
242   Объявляет — const FName PointComponentName = Instance.GetComponentName(TEXT("VectorSamplerPoints"));
243   Объявляет — const FName LineComponentName = Instance.GetComponentName(TEXT("VectorSampler"));
245   Объявляет — TArray<FRenderablePoint> RenderablePoints;
246   Вызывает RenderablePoints.SetNumUninitialized(NumPoints)
248   Объявляет — TArray<FRenderableLine> RenderableLines;
249   Вызывает RenderableLines.SetNumUninitialized(NumPoints)
251   Цикл — for (int32 Idx = 0; Idx < NumPoints; ++Idx)
253     Объявляет — const float AttrValue = FMath::Clamp(Values[Idx].Length(), Settings->Min, Settings->Max);
255     Объявляет — FLinearColor LinearColor = FLinearColor::Green;
256     Объявляет — FColor Color = LinearColor.ToFColor(true).WithAlpha(255);
258     Если (Settings->Max - Settings->Min > UE_SMALL_NUMBER)
260       Объявляет — float NormAttrValue = (AttrValue - Settings->Min) / (Settings->Max - Settings->Min);
262       Записывает в LinearColor значение Settings->ColorRamp.GetLinearColorValue(NormAttrValue)
263       Записывает в Color значение LinearColor.ToFColor(true).WithAlpha(255)
266     Записывает в RenderablePoints[Idx] значение FRenderablePoint(Points[Idx], Color, Settings->Size)
267     Записывает в RenderableLines[Idx] значение FRenderableLine(Points[Idx], Points[Idx] + FVector(Values[Idx]) * Settings->LengthScalar, Color, Settings->LineThickness)
270   Если (ULineSetComponent* LineComponent = OutComponents.AddNewComponent<ULineSetComponent>(LineComponentName))
272     Вызывает LineComponent->AddLines(RenderableLines)
273     Вызывает LineComponent->SetLineMaterial(Material)
277   Объявляет — static const FName BoxComponentName = TEXT("RenderBounds");
279   Если (UBoxComponent* BoxComponent = OutComponents.AddNewComponent<UBoxComponent>(BoxComponentName))
281     Вызывает BoxComponent->SetBoxExtent(RenderBounds.GetExtent())
283     Объявляет — FTransform Transform = FTransform::Identity;
284     Вызывает Transform.SetTranslation(RenderBounds.GetCenter())
286     Вызывает BoxComponent->SetWorldTransform(Transform)
290   Если (UPointSetComponent* PointComponent = OutComponents.AddNewComponent<UPointSetComponent>(PointComponentName))
292     Вызывает PointComponent->ReservePoints(NumPoints)
293     Вызывает PointComponent->AddPoints(RenderablePoints)
295     Вызывает PointComponent->SetPointMaterial(Material)
```

<a id="sym-133564"></a>

## UE::Dataflow::Private::RegisterSamplerRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSamplerRenderableType.cpp, строка 305 · function

```
void UE::Dataflow::Private::RegisterSamplerRenderableTypes()
```

AST · строки 305–309

```
307 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FFloatSamplerSurfaceRenderableType)
308 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FVectorSamplerSurfaceRenderableType)
```

<a id="sym-133565"></a>

## UDataflowFloatSamplerRenderSettings::UDataflowFloatSamplerRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSamplerRenderableType.h, строка 25 · prototype

```
UDataflowFloatSamplerRenderSettings::UDataflowFloatSamplerRenderSettings(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0134.md#sym-133549)

<a id="sym-133566"></a>

## UDataflowVectorSamplerRenderSettings::UDataflowVectorSamplerRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSamplerRenderableType.h, строка 75 · prototype

```
UDataflowVectorSamplerRenderSettings::UDataflowVectorSamplerRenderSettings(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0134.md#sym-133557)

<a id="sym-133567"></a>

## UE::Dataflow::Private::RegisterSamplerRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSamplerRenderableType.h, строка 131 · prototype

```
void UE::Dataflow::Private::RegisterSamplerRenderableTypes()
```

[Разбор связанной реализации](symbols-0134.md#sym-133564)

<a id="sym-133568"></a>

## UE::Dataflow::Private::FSkeletalMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSkeletalMeshRenderableType.cpp, строка 26 · prototype

```
UE::Dataflow::Private::FSkeletalMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TObjectPtr<USkeletalMesh>,SkeletalMesh)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133569"></a>

## UE::Dataflow::Private::FSkeletalMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSkeletalMeshRenderableType.cpp, строка 27 · prototype

```
UE::Dataflow::Private::FSkeletalMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Surface)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133570"></a>

## UE::Dataflow::Private::FSkeletalMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSkeletalMeshRenderableType.cpp, строка 28 · prototype

```
UE::Dataflow::Private::FSkeletalMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133571"></a>

## UE::Dataflow::Private::FSkeletalMeshSurfaceRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSkeletalMeshRenderableType.cpp, строка 30 · function

```
void UE::Dataflow::Private::FSkeletalMeshSurfaceRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 30–41

```
32 Если (const TObjectPtr<USkeletalMesh> SkeletalMesh = GetSkeletalMesh(Instance, nullptr))
34   Объявляет — const FName ComponentName = Instance.GetComponentName(SkeletalMesh->GetFName());
36   Если (USkeletalMeshComponent* Component = OutComponents.AddNewComponent<USkeletalMeshComponent>(ComponentName))
38     Вызывает Component->SetSkeletalMesh(SkeletalMesh)
```

<a id="sym-133572"></a>

## UE::Dataflow::Private::FSkeletalMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSkeletalMeshRenderableType.cpp, строка 48 · prototype

```
UE::Dataflow::Private::FSkeletalMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TObjectPtr<USkeletalMesh>,SkeletalMesh)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133573"></a>

## UE::Dataflow::Private::FSkeletalMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSkeletalMeshRenderableType.cpp, строка 49 · prototype

```
UE::Dataflow::Private::FSkeletalMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Uvs)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133574"></a>

## UE::Dataflow::Private::FSkeletalMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSkeletalMeshRenderableType.cpp, строка 50 · prototype

```
UE::Dataflow::Private::FSkeletalMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstructionUVViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133575"></a>

## UE::Dataflow::Private::FSkeletalMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSkeletalMeshRenderableType.cpp, строка 51 · prototype

```
UE::Dataflow::Private::FSkeletalMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS(UDataflowUVsRenderSettings)
```

[Одноимённые определения макроса](macros.md#macro-1914)

<a id="sym-133576"></a>

## UE::Dataflow::Private::FSkeletalMeshUvsRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSkeletalMeshRenderableType.cpp, строка 53 · function

```
void UE::Dataflow::Private::FSkeletalMeshUvsRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 53–64

```
55 Объявляет — const UDataflowUVsRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowUVsRenderSettings>();
57 Если (const TObjectPtr<USkeletalMesh> SkeletalMesh = GetSkeletalMesh(Instance, nullptr))
59   Объявляет — const int32 UVChannel = Settings ? Settings->GetUVChannel(Rendering::GetUVChannelFromInstance(Instance)) : 0;
62   Вызывает Rendering::AddUvDynamicMeshComponent(*SkeletalMesh, UVChannel, OutComponents)
```

<a id="sym-133577"></a>

## UE::Dataflow::Private::RegisterSkeletalMeshRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSkeletalMeshRenderableType.cpp, строка 69 · function

```
void UE::Dataflow::Private::RegisterSkeletalMeshRenderableTypes()
```

AST · строки 69–73

```
71 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FSkeletalMeshSurfaceRenderableType)
72 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FSkeletalMeshUvsRenderableType)
```

<a id="sym-133578"></a>

## UE::Dataflow::Private::RegisterSkeletalMeshRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSkeletalMeshRenderableType.h, строка 7 · prototype

```
void UE::Dataflow::Private::RegisterSkeletalMeshRenderableTypes()
```

[Разбор связанной реализации](symbols-0134.md#sym-133577)

<a id="sym-133579"></a>

## UE::Dataflow::Private::FSphereSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSphereRenderableType.cpp, строка 29 · prototype

```
UE::Dataflow::Private::FSphereSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FSphere,Sphere)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133580"></a>

## UE::Dataflow::Private::FSphereSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSphereRenderableType.cpp, строка 30 · prototype

```
UE::Dataflow::Private::FSphereSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Surface)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133581"></a>

## UE::Dataflow::Private::FSphereSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSphereRenderableType.cpp, строка 31 · prototype

```
UE::Dataflow::Private::FSphereSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133582"></a>

## UE::Dataflow::Private::FSphereSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSphereRenderableType.cpp, строка 32 · prototype

```
UE::Dataflow::Private::FSphereSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS(UDataflowSphereRenderSettings)
```

[Одноимённые определения макроса](macros.md#macro-1914)

<a id="sym-133583"></a>

## UE::Dataflow::Private::FSphereSurfaceRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSphereRenderableType.cpp, строка 34 · function

```
void UE::Dataflow::Private::FSphereSurfaceRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 34–74

```
36 Объявляет — const FSphere Sphere = GetSphere(Instance, {});
38 Объявляет — const FName SphereComponentName = Instance.GetComponentName(TEXT("Sphere"));
40 Объявляет — UStaticMesh* SphereMesh = UE::Dataflow::RenderGeometry::GetDataflowSphere();
41 Если (SphereMesh)
43   Если (UStaticMeshComponent* Component = OutComponents.AddNewComponent<UStaticMeshComponent>(SphereComponentName))
45     Вызывает Component->SetStaticMesh(SphereMesh)
47     Объявляет — FTransform SphereTransform;
48     Вызывает SphereTransform.SetTranslation(Sphere.Center)
49     Вызывает SphereTransform.SetScale3D(FVector(Sphere.W) / 50.f)
51     Вызывает Component->SetWorldTransform(SphereTransform)
52     Вызывает Component->SetCollisionEnabled(ECollisionEnabled::NoCollision)
54     Объявляет — const UDataflowSphereRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowSphereRenderSettings>();
55     Если (Settings)
57       Объявляет — UMaterialInterface* Material = Settings->ColorSettings.bWireframe ? UE::Dataflow::RenderMaterial::GetDataflowColorWireframeMaterial() : UE::Dataflow::RenderMaterial::GetDataflowColorMaterial();
60       Если (Material)
62         Объявляет — UMaterialInstanceDynamic* MaterialInstance = UMaterialInstanceDynamic::Create(Material, Component);
63         Если (MaterialInstance)
65           Вызывает Component->SetMaterial(0, MaterialInstance)
67           Вызывает MaterialInstance->SetVectorParameterValue(FName("Color"), Settings->ColorSettings.Color)
68           Вызывает MaterialInstance->SetScalarParameterValue(FName("Transparency"), Settings->ColorSettings.Transparency)
```

<a id="sym-133584"></a>

## UE::Dataflow::Private::FSphereArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSphereRenderableType.cpp, строка 81 · prototype

```
UE::Dataflow::Private::FSphereArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TArray<FSphere>,SphereArray)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133585"></a>

## UE::Dataflow::Private::FSphereArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSphereRenderableType.cpp, строка 82 · prototype

```
UE::Dataflow::Private::FSphereArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Surface)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133586"></a>

## UE::Dataflow::Private::FSphereArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSphereRenderableType.cpp, строка 83 · prototype

```
UE::Dataflow::Private::FSphereArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133587"></a>

## UE::Dataflow::Private::FSphereArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSphereRenderableType.cpp, строка 84 · prototype

```
UE::Dataflow::Private::FSphereArraySurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS(UDataflowSphereArrayRenderSettings)
```

[Одноимённые определения макроса](macros.md#macro-1914)

<a id="sym-133588"></a>

## UE::Dataflow::Private::FSphereArraySurfaceRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSphereRenderableType.cpp, строка 86 · function

```
void UE::Dataflow::Private::FSphereArraySurfaceRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 86–162

```
88 Объявляет — UStaticMesh* SphereMesh = UE::Dataflow::RenderGeometry::GetDataflowSphere();
89 Если (SphereMesh)
91   Объявляет — const TArray<FSphere>& SphereArray = GetSphereArray(Instance, {});
93   Если (SphereArray.Num())
95     Объявляет — const FName SphereArrayComponentName = Instance.GetComponentName(TEXT("SphereArray"));
97     Объявляет — const int32 NumSpheres = SphereArray.Num();
99     Объявляет — UInstancedStaticMeshComponent* ISMComponent = OutComponents.AddNewComponent<UInstancedStaticMeshComponent>(SphereArrayComponentName);
100     Если (ISMComponent)
102       Вызывает ISMComponent->PreAllocateInstancesMemory(NumSpheres)
103       Вызывает ISMComponent->SetStaticMesh(SphereMesh)
105       Вызывает ISMComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
107       Объявляет — FBox ComponentBoundingBox;
108       Перебор — for (const FSphere& Sphere : SphereArray)
110         Обновляет ComponentBoundingBox операцией += с FBox(Sphere.Center - FVector(Sphere.W), Sphere.Center + FVector(Sphere.W))
112         Объявляет — FTransform SphereTransform;
113         Вызывает SphereTransform.SetTranslation(Sphere.Center)
114         Вызывает SphereTransform.SetScale3D(FVector(Sphere.W) / 50.f)
116         Вызывает ISMComponent->AddInstance(SphereTransform)
119       Вызывает ISMComponent->SetNumCustomDataFloats(3)
121       Объявляет — const UDataflowSphereArrayRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowSphereArrayRenderSettings>();
122       Если (Settings)
124         Объявляет — UMaterialInterface* Material = Settings->ColorSettings.bWireframe ? UE::Dataflow::RenderMaterial::GetDataflowColorWireframeMaterial() : UE::Dataflow::RenderMaterial::GetDataflowColorMaterial();
127         Если (Material)
129           Объявляет — UMaterialInstanceDynamic* MaterialInstance = UMaterialInstanceDynamic::Create(Material, ISMComponent);
130           Если (MaterialInstance)
132             Вызывает ISMComponent->SetMaterial(0, MaterialInstance)
134             Вызывает MaterialInstance->SetScalarParameterValue(FName("Transparency"), Settings->ColorSettings.Transparency)
136             Объявляет — TArray<float> Colors;
137             Вызывает Colors.Init(1.0, SphereArray.Num() * 3)
139             Объявляет — int32 Idx = 0;
140             Перебор — for (const FSphere& Sphere : SphereArray)
142               Объявляет — FLinearColor Color = UE::Dataflow::Rendering::GetColor(Idx, ComponentBoundingBox, Sphere.Center, 2.0 * Sphere.W, Settings->ColorSettings);
148               Записывает в Colors[3 * Idx + 0] значение Color.R
149               Записывает в Colors[3 * Idx + 1] значение Color.G
150               Записывает в Colors[3 * Idx + 2] значение Color.B
152               Операция — Idx++
155             Вызывает ISMComponent->SetCustomData(0, SphereArray.Num() - 1, Colors)
```

<a id="sym-133589"></a>

## UE::Dataflow::Private::RegisterSphereRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSphereRenderableType.cpp, строка 170 · function

```
void UE::Dataflow::Private::RegisterSphereRenderableTypes()
```

AST · строки 170–174

```
172 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FSphereSurfaceRenderableType)
173 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FSphereArraySurfaceRenderableType)
```

<a id="sym-133590"></a>

## UE::Dataflow::Private::RegisterSphereRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowSphereRenderableType.h, строка 32 · prototype

```
void UE::Dataflow::Private::RegisterSphereRenderableTypes()
```

[Разбор связанной реализации](symbols-0134.md#sym-133589)

<a id="sym-133591"></a>

## UE::Dataflow::Private::FStaticMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowStaticMeshRenderableType.cpp, строка 25 · prototype

```
UE::Dataflow::Private::FStaticMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TObjectPtr<UStaticMesh>,StaticMesh)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133592"></a>

## UE::Dataflow::Private::FStaticMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowStaticMeshRenderableType.cpp, строка 26 · prototype

```
UE::Dataflow::Private::FStaticMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Surface)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133593"></a>

## UE::Dataflow::Private::FStaticMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowStaticMeshRenderableType.cpp, строка 27 · prototype

```
UE::Dataflow::Private::FStaticMeshSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133594"></a>

## UE::Dataflow::Private::FStaticMeshSurfaceRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowStaticMeshRenderableType.cpp, строка 29 · function

```
void UE::Dataflow::Private::FStaticMeshSurfaceRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 29–40

```
31 Если (const TObjectPtr<UStaticMesh> StaticMesh = GetStaticMesh(Instance, nullptr))
33   Объявляет — const FName ComponentName = Instance.GetComponentName(StaticMesh->GetFName());
35   Если (UStaticMeshComponent* Component = OutComponents.AddNewComponent<UStaticMeshComponent>(ComponentName))
37     Вызывает Component->SetStaticMesh(StaticMesh)
```

<a id="sym-133595"></a>

## UE::Dataflow::Private::FStaticMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowStaticMeshRenderableType.cpp, строка 47 · prototype

```
UE::Dataflow::Private::FStaticMeshUvsRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TObjectPtr<UStaticMesh>,StaticMesh)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133596"></a>

## UE::Dataflow::Private::FStaticMeshUvsRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowStaticMeshRenderableType.cpp, строка 51 · function

```
void UE::Dataflow::Private::FStaticMeshUvsRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 51–57

```
53 Если (const TObjectPtr<UStaticMesh> StaticMesh = GetStaticMesh(Instance, nullptr))
55   Вызывает Rendering::AddUvDynamicMeshComponent(*StaticMesh, 0, OutComponents)
```

<a id="sym-133597"></a>

## UE::Dataflow::Private::RegisterStaticMeshRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowStaticMeshRenderableType.cpp, строка 62 · function

```
void UE::Dataflow::Private::RegisterStaticMeshRenderableTypes()
```

AST · строки 62–66

```
64 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FStaticMeshSurfaceRenderableType)
65 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FStaticMeshUvsRenderableType)
```

<a id="sym-133598"></a>

## UE::Dataflow::Private::RegisterStaticMeshRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowStaticMeshRenderableType.h, строка 7 · prototype

```
void UE::Dataflow::Private::RegisterStaticMeshRenderableTypes()
```

[Разбор связанной реализации](symbols-0134.md#sym-133597)

<a id="sym-133599"></a>

## UE::Dataflow::Private::LoadTexturePreviewMesh

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowTextureRenderableType.cpp, строка 27 · function

```
UStaticMesh * UE::Dataflow::Private::LoadTexturePreviewMesh()
```

AST · строки 27–30

```
29 Возвращает LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/BasicShapes/Plane.Plane"))
```

<a id="sym-133600"></a>

## UE::Dataflow::Private::LoadTexturePreviewMaterial

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowTextureRenderableType.cpp, строка 32 · function

```
UMaterialInterface * UE::Dataflow::Private::LoadTexturePreviewMaterial()
```

AST · строки 32–35

```
34 Возвращает LoadObject<UMaterialInterface>(nullptr, TEXT("/Engine/EditorMaterials/Dataflow/M_Dataflow_TexturePreview.M_Dataflow_TexturePreview"))
```

<a id="sym-133601"></a>

## UE::Dataflow::Private::MakeMaterialPreviewInstance

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowTextureRenderableType.cpp, строка 37 · function

```
UMaterialInterface * UE::Dataflow::Private::MakeMaterialPreviewInstance(UObject * Owner,UTexture2D * InTexture,bool bRed,bool bGreen,bool bBlue,bool bAlpha,bool bGreyscale)
```

AST · строки 37–63

```
39 Объявляет — UMaterialInstanceDynamic* PreviewMaterialInstance = nullptr;
40 Если (UMaterialInterface* PreviewMaterial = LoadTexturePreviewMaterial())
42   Записывает в PreviewMaterialInstance значение UMaterialInstanceDynamic::Create(PreviewMaterial, Owner)
43   Если (PreviewMaterialInstance)
45     Объявляет — static FName TextureParameterName = TEXT("Texture");
46     Вызывает PreviewMaterialInstance->SetTextureParameterValue(TextureParameterName, InTexture)
48     Объявляет — static FName ColorMaskParameterName = TEXT("ColorMask");
50     Объявляет — const FVector4 ColorMask( bRed ? 1 : 0, bGreen ? 1 : 0, bBlue ? 1 : 0, bAlpha ? 1 : 0 );
56     Вызывает PreviewMaterialInstance->SetVectorParameterValue(ColorMaskParameterName, ColorMask)
58     Объявляет — static FName GreyScaleFactorParameterName = TEXT("GreyScaleFactor");
59     Вызывает PreviewMaterialInstance->SetScalarParameterValue(GreyScaleFactorParameterName, bGreyscale? 1: 0)
62 Возвращает PreviewMaterialInstance
```

<a id="sym-133602"></a>

## UE::Dataflow::Private::CreateTexture2DFromImage

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowTextureRenderableType.cpp, строка 65 · function

```
UTexture2D * UE::Dataflow::Private::CreateTexture2DFromImage(const FImage & InImage,FRenderableComponents & Components)
```

AST · строки 65–91

```
67 Объявляет — UTexture2D* NewTexture = Components.MakeNewObject<UTexture2D>();
68 Если (NewTexture)
71   Объявляет — FImage ConvertedImage(InImage);
72   Если (ConvertedImage.GetNumPixels() > 0)
76     Ветка препроцессора — #if WITH_EDITOR
77       Вызывает NewTexture->PreEditChange(nullptr)
80     Ветка препроцессора — #if WITH_EDITORONLY_DATA
81       Вызывает NewTexture->Source.Init(ConvertedImage)
83     Вызывает NewTexture->UpdateResource()
85     Ветка препроцессора — #if WITH_EDITOR
86       Вызывает NewTexture->PostEditChange()
90 Возвращает NewTexture
```

<a id="sym-133603"></a>

## UE::Dataflow::Private::FTexture2DRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowTextureRenderableType.cpp, строка 95 · prototype

```
UE::Dataflow::Private::FTexture2DRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TObjectPtr<UTexture2D>,Texture)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133604"></a>

## UE::Dataflow::Private::FTexture2DRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowTextureRenderableType.cpp, строка 96 · prototype

```
UE::Dataflow::Private::FTexture2DRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Texture)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133605"></a>

## UE::Dataflow::Private::FTexture2DRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowTextureRenderableType.cpp, строка 97 · prototype

```
UE::Dataflow::Private::FTexture2DRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction2DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133606"></a>

## UE::Dataflow::Private::FTexture2DRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowTextureRenderableType.cpp, строка 99 · function

```
void UE::Dataflow::Private::FTexture2DRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 99–128

```
101 Объявляет — const TObjectPtr<UTexture2D> Texture = GetTexture(Instance, {});
105 Объявляет — const int32 NumComponents = OutComponents.GetComponents().Num();
107 Объявляет — const FName ComponentName = Instance.GetComponentName(TEXT("Texture"));
109 Если (UStaticMeshComponent* Component = OutComponents.AddNewComponent<UStaticMeshComponent>(ComponentName))
111   Если (Texture)
113     Объявляет — UMaterialInterface* PreviewMaterialInstance = MakeMaterialPreviewInstance(Component, Texture, /*bRed*/true, /*bGreen*/true, /*bBlue*/true, /*bAlpha*/true, /*bGreyscale*/false);
114     Вызывает Component->SetMaterial(0, PreviewMaterialInstance)
116   Объявляет — UStaticMesh* PreviewMesh = LoadTexturePreviewMesh();
117   Если (PreviewMesh)
119     Вызывает Component->SetStaticMesh(PreviewMesh)
121     Объявляет — const FVector PreviewMeshExtent = PreviewMesh->GetBoundingBox().GetExtent();
122     Объявляет — const FVector Translation(NumComponents * PreviewMeshExtent.X * 2.2, 0, 0);
125     Вызывает Component->SetWorldTransform(FTransform(FRotator(0, 0, 180), Translation))
```

<a id="sym-133607"></a>

## UE::Dataflow::Private::FImageRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowTextureRenderableType.cpp, строка 133 · prototype

```
UE::Dataflow::Private::FImageRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FDataflowImage,Image)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-133608"></a>

## UE::Dataflow::Private::FImageRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowTextureRenderableType.cpp, строка 134 · prototype

```
UE::Dataflow::Private::FImageRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Texture)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-133609"></a>

## UE::Dataflow::Private::FImageRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowTextureRenderableType.cpp, строка 135 · prototype

```
UE::Dataflow::Private::FImageRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction2DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-133610"></a>

## UE::Dataflow::Private::FImageRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowTextureRenderableType.cpp, строка 137 · function

```
void UE::Dataflow::Private::FImageRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 137–178

```
139 Объявляет — const FDataflowImage& Image = GetImage(Instance, {});
141 Объявляет — TObjectPtr<UTexture2D> TextureObject = nullptr;
142 Если (Instance.HasUptoDateCachedValue())
144   Записывает в TextureObject значение Instance.GetCachedValue<TObjectPtr<UTexture2D>>()
146 Иначе
148   Записывает в TextureObject значение CreateTexture2DFromImage(Image.GetImage(), OutComponents)
150 Вызывает Instance.CacheValue(TextureObject)
154 Объявляет — const int32 NumComponents = OutComponents.GetComponents().Num();
156 Объявляет — static const FName ComponentName = TEXT("Image");
157 Если (UStaticMeshComponent* Component = OutComponents.AddNewComponent<UStaticMeshComponent>(ComponentName))
159   Если (TextureObject)
161     Объявляет — const bool bGreyscale = Image.GetImage().Format == ERawImageFormat::R32F;
162     Объявляет — UMaterialInterface* PreviewMaterialInstance = MakeMaterialPreviewInstance(Component, TextureObject, /*bRed*/true, /*bGreen*/true, /*bBlue*/true, /*bAlpha*/true, bGreyscale);
163     Вызывает Component->SetMaterial(0, PreviewMaterialInstance)
166   Объявляет — UStaticMesh* PreviewMesh = LoadTexturePreviewMesh();
167   Если (PreviewMesh)
169     Вызывает Component->SetStaticMesh(PreviewMesh)
171     Объявляет — const FVector PreviewMeshExtent = PreviewMesh->GetBoundingBox().GetExtent();
172     Объявляет — const FVector Translation(NumComponents * PreviewMeshExtent.X * 2.2, 0, 0);
175     Вызывает Component->SetWorldTransform(FTransform(FRotator(0, 0, 180), Translation))
```

<a id="sym-133611"></a>

## UE::Dataflow::Private::RegisterTextureRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowTextureRenderableType.cpp, строка 183 · function

```
void UE::Dataflow::Private::RegisterTextureRenderableTypes()
```

AST · строки 183–187

```
185 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FTexture2DRenderableType)
186 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FImageRenderableType)
```

<a id="sym-133612"></a>

## UE::Dataflow::Private::RegisterTextureRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Private/DataflowRendering/DataflowTextureRenderableType.h, строка 7 · prototype

```
void UE::Dataflow::Private::RegisterTextureRenderableTypes()
```

[Разбор связанной реализации](symbols-0134.md#sym-133611)

<a id="sym-133613"></a>

## FDataflowSimulationBinding::FDataflowSimulationBinding

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 10 · function

```
FDataflowSimulationBinding::FDataflowSimulationBinding(const TWeakPtr<FDataflowSimulationScene> & InSimulationScene)
```

AST · строки 10–18

```
11 Инициализирует — : SimulationScene(InSimulationScene)
13 Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
15   Вызывает OnSceneTimeRangeUpdated(*PreviewScene)
16   Вызывает PreviewScene->OnTimeRangeUpdated.AddRaw(this, &FDataflowSimulationBinding::OnSceneTimeRangeUpdated)
```

<a id="sym-133614"></a>

## FDataflowSimulationBinding::~FDataflowSimulationBinding

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 20 · function

```
FDataflowSimulationBinding::~FDataflowSimulationBinding()
```

AST · строки 20–26

```
22 Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
24   Вызывает PreviewScene->OnTimeRangeUpdated.RemoveAll(this)
```

<a id="sym-133615"></a>

## FDataflowSimulationBinding::OnSceneTimeRangeUpdated

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 28 · function

```
void FDataflowSimulationBinding::OnSceneTimeRangeUpdated(const FDataflowSimulationScene & Scene)
```

AST · строки 28–33

```
30 Объявляет — const FAnimatedRange NewRange(Scene.GetTimeRange()[0], Scene.GetTimeRange()[1]);
31 Записывает в ViewRange значение NewRange
32 Записывает в WorkingRange значение NewRange
```

<a id="sym-133616"></a>

## FDataflowSimulationBinding::GetFrameRate

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 35 · function

```
FFrameRate FDataflowSimulationBinding::GetFrameRate() const
```

AST · строки 35–42

```
37 Если (const TSharedPtr<const FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
39   Возвращает FFrameRate(PreviewScene->GetFrameRate(), 1)
41 Возвращает FFrameRate()
```

<a id="sym-133617"></a>

## FDataflowSimulationBinding::GetTickResolution

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 44 · function

```
int32 FDataflowSimulationBinding::GetTickResolution() const
```

Возвращает результат int32 с аргументами 1000. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает int32(1000)
```

<a id="sym-133618"></a>

## FDataflowSimulationBinding::GetViewRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 49 · function

```
FAnimatedRange FDataflowSimulationBinding::GetViewRange() const
```

AST · строки 49–52

```
51 Возвращает ViewRange
```

<a id="sym-133619"></a>

## FDataflowSimulationBinding::SetViewRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 54 · function

```
void FDataflowSimulationBinding::SetViewRange(TRange<double> InRange)
```

AST · строки 54–66

```
56 Записывает в ViewRange значение InRange
58 Если (WorkingRange.HasLowerBound() && WorkingRange.HasUpperBound())
60   Записывает в WorkingRange значение TRange<double>::Hull(WorkingRange, ViewRange)
62 Иначе
64   Записывает в WorkingRange значение ViewRange
```

<a id="sym-133620"></a>

## FDataflowSimulationBinding::GetWorkingRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 68 · function

```
FAnimatedRange FDataflowSimulationBinding::GetWorkingRange() const
```

AST · строки 68–71

```
70 Возвращает WorkingRange
```

<a id="sym-133621"></a>

## FDataflowSimulationBinding::GetPlaybackRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 73 · function

```
TRange<FFrameNumber> FDataflowSimulationBinding::GetPlaybackRange() const
```

AST · строки 73–86

```
75 Если (const TSharedPtr<const FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
77   Объявляет — const float TickResolution = static_cast<float>(GetTickResolution());
78   Объявляет — const float StartRange = PreviewScene->GetTimeRange()[0];
79   Объявляет — const float EndRange = PreviewScene->GetTimeRange()[1];
80   Возвращает TRange<FFrameNumber>( FFrameNumber(FMath::RoundToInt32(StartRange * TickResolution)), FFrameNumber(FMath::RoundToInt32(EndRange * TickResolution)) )
85 Возвращает TRange<FFrameNumber>(FFrameNumber(0), FFrameNumber(150))
```

<a id="sym-133622"></a>

## FDataflowSimulationBinding::SetPlaybackRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 89 · function

```
void FDataflowSimulationBinding::SetPlaybackRange(const TRange<FFrameNumber> & NewRange)
```

AST · строки 89–103

```
91 Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
93   Объявляет — const float TickResolution = static_cast<double>(GetTickResolution());
94   Если (TickResolution > 0)
96     Объявляет — FVector2f TimeRange = { ((float)NewRange.GetLowerBoundValue().Value / TickResolution), ((float)NewRange.GetUpperBoundValue().Value / TickResolution), };
100     Вызывает PreviewScene->SetTimeRange(TimeRange)
```

<a id="sym-133623"></a>

## FDataflowSimulationBinding::GetScrubPosition

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 106 · function

```
FFrameNumber FDataflowSimulationBinding::GetScrubPosition() const
```

AST · строки 106–114

```
108 Если (const TSharedPtr<const FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
110   Возвращает FFrameNumber(FMath::RoundToInt32(GetScrubTime() * (double)GetTickResolution()))
113 Возвращает FFrameNumber(0)
```

<a id="sym-133624"></a>

## FDataflowSimulationBinding::GetScrubTime

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 116 · function

```
float FDataflowSimulationBinding::GetScrubTime() const
```

AST · строки 116–124

```
118 Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
120   Возвращает PreviewScene->SimulationTime-PreviewScene->GetTimeRange()[0]
123 Возвращает 0.0f
```

<a id="sym-133625"></a>

## FDataflowSimulationBinding::SetScrubPosition

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 126 · function

```
void FDataflowSimulationBinding::SetScrubPosition(FFrameTime ScrubPosition) const
```

AST · строки 126–134

```
128 Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
130   Объявляет — const float TickResolution = static_cast<float>(GetTickResolution());
131   Объявляет — const float ScrubTime = ScrubPosition.AsDecimal() / TickResolution;
132   Записывает в PreviewScene->SimulationTime значение ScrubTime + PreviewScene->GetTimeRange()[0]
```

<a id="sym-133626"></a>

## FDataflowSimulationBinding::SetScrubTime

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 136 · function

```
void FDataflowSimulationBinding::SetScrubTime(const float ScrubTime)
```

AST · строки 136–142

```
138 Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
140   Записывает в PreviewScene->SimulationTime значение ScrubTime + PreviewScene->GetTimeRange()[0]
```

<a id="sym-133627"></a>

## FDataflowSimulationBinding::GetDeltaTime

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 144 · function

```
float FDataflowSimulationBinding::GetDeltaTime() const
```

AST · строки 144–151

```
146 Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
148   Возвращает PreviewScene->GetDeltaTime()
150 Возвращает 0.0f
```

<a id="sym-133628"></a>

## FDataflowSimulationBinding::GetSequenceLength

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 153 · function

```
float FDataflowSimulationBinding::GetSequenceLength() const
```

AST · строки 153–160

```
155 Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
157   Возвращает PreviewScene->GetTimeRange()[1] - PreviewScene->GetTimeRange()[0]
159 Возвращает 0.0f
```

<a id="sym-133629"></a>

## FDataflowSimulationBinding::RecordSimulationCache

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 162 · function

```
void FDataflowSimulationBinding::RecordSimulationCache()
```

AST · строки 162–168

```
164 Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
166   Возвращает PreviewScene->RecordSimulationCache()
```

<a id="sym-133630"></a>

## FDataflowSimulationBinding::ResetSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 170 · function

```
void FDataflowSimulationBinding::ResetSimulationScene()
```

AST · строки 170–178

```
172 Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
174   Объявляет — const bool bSimulationWasEnabled = PreviewScene->IsSimulationEnabled();
175   Вызывает PreviewScene->RebuildSimulationScene()
176   Вызывает PreviewScene->SetSimulationEnabled(bSimulationWasEnabled)
```

<a id="sym-133631"></a>

## FDataflowSimulationBinding::IsSimulationLocked

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 180 · function

```
bool FDataflowSimulationBinding::IsSimulationLocked() const
```

AST · строки 180–187

```
182 Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
184   Возвращает PreviewScene->IsSimulationLocked()
186 Возвращает false
```

<a id="sym-133632"></a>

## FDataflowSimulationBinding::SetSimulationLocked

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 189 · function

```
void FDataflowSimulationBinding::SetSimulationLocked(const bool bIsSimulaitonLocked)
```

AST · строки 189–195

```
191 Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
193   Вызывает PreviewScene->SetSimulationLocked(bIsSimulaitonLocked, false)
```

<a id="sym-133633"></a>

## FDataflowSimulationBinding::FillCacheNames

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 197 · function

```
void FDataflowSimulationBinding::FillCacheNames(TArray<FString> & CacheNames) const
```

AST · строки 197–213

```
199 Вызывает CacheNames.Reset()
200 Если (const TSharedPtr<FDataflowSimulationScene> PreviewScene = SimulationScene.Pin())
202   Если (UDataflowSimulationSceneDescription* SceneDescription = PreviewScene->GetPreviewSceneDescription())
204     Если (SceneDescription->CacheAsset)
206       Перебор — for(UChaosCache* Cache : SceneDescription->CacheAsset->Caches)
208         Вызывает CacheNames.Add(Cache->GetName())
```

<a id="sym-133634"></a>

## FDataflowSimulationBinding::HandleViewRangeChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 215 · function

```
void FDataflowSimulationBinding::HandleViewRangeChanged(TRange<double> InRange,EViewRangeInterpolation InInterpolation)
```

Передаёт управление SetViewRange с аргументами InRange. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает SetViewRange(InRange)
```

<a id="sym-133635"></a>

## FDataflowSimulationBinding::HandleWorkingRangeChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.cpp, строка 220 · function

```
void FDataflowSimulationBinding::HandleWorkingRangeChanged(TRange<double> InRange)
```

Выполняет присваивание WorkingRange из InRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–223

```
222 Записывает в WorkingRange значение InRange
```

<a id="sym-133636"></a>

## FDataflowSimulationBinding::FDataflowSimulationBinding

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 16 · prototype

```
FDataflowSimulationBinding::FDataflowSimulationBinding(const TWeakPtr<FDataflowSimulationScene> & InSimulationScene)
```

[Разбор связанной реализации](symbols-0134.md#sym-133613)

<a id="sym-133637"></a>

## FDataflowSimulationBinding::~FDataflowSimulationBinding

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 17 · prototype

```
FDataflowSimulationBinding::~FDataflowSimulationBinding()
```

[Разбор связанной реализации](symbols-0134.md#sym-133614)

<a id="sym-133638"></a>

## FDataflowSimulationBinding::GetSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 20 · function

```
TWeakPtr<FDataflowSimulationScene> FDataflowSimulationBinding::GetSimulationScene() const
```

AST · строки 20–20

```
20 Возвращает SimulationScene
```

<a id="sym-133639"></a>

## FDataflowSimulationBinding::GetFrameRate

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 23 · prototype

```
FFrameRate FDataflowSimulationBinding::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133616)

Комментарий исходника

```
Get the framerate specified by the anim sequence
```

<a id="sym-133640"></a>

## FDataflowSimulationBinding::GetTickResolution

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 26 · prototype

```
int32 FDataflowSimulationBinding::GetTickResolution() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133617)

Комментарий исходника

```
Get the tick resolution we are displaying at
```

<a id="sym-133641"></a>

## FDataflowSimulationBinding::GetViewRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 29 · prototype

```
FAnimatedRange FDataflowSimulationBinding::GetViewRange() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133618)

Комментарий исходника

```
Get the current view range
```

<a id="sym-133642"></a>

## FDataflowSimulationBinding::SetViewRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 32 · prototype

```
void FDataflowSimulationBinding::SetViewRange(TRange<double> InRange)
```

[Разбор связанной реализации](symbols-0134.md#sym-133619)

Комментарий исходника

```
Set the current view range
```

<a id="sym-133643"></a>

## FDataflowSimulationBinding::GetWorkingRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 35 · prototype

```
FAnimatedRange FDataflowSimulationBinding::GetWorkingRange() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133620)

Комментарий исходника

```
Get the working range of the model's data
```

<a id="sym-133644"></a>

## FDataflowSimulationBinding::GetPlaybackRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 38 · prototype

```
TRange<FFrameNumber> FDataflowSimulationBinding::GetPlaybackRange() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133621)

Комментарий исходника

```
Get the playback range of the model's data
```

<a id="sym-133645"></a>

## FDataflowSimulationBinding::SetPlaybackRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 41 · prototype

```
void FDataflowSimulationBinding::SetPlaybackRange(const TRange<FFrameNumber> & NewRange)
```

[Разбор связанной реализации](symbols-0134.md#sym-133622)

Комментарий исходника

```
Set the playback range
```

<a id="sym-133646"></a>

## FDataflowSimulationBinding::GetScrubPosition

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 44 · prototype

```
FFrameNumber FDataflowSimulationBinding::GetScrubPosition() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133623)

Комментарий исходника

```
Get the current scrub position
```

<a id="sym-133647"></a>

## FDataflowSimulationBinding::GetScrubTime

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 47 · prototype

```
float FDataflowSimulationBinding::GetScrubTime() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133624)

Комментарий исходника

```
Get the current scrub time
```

<a id="sym-133648"></a>

## FDataflowSimulationBinding::SetScrubTime

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 50 · prototype

```
void FDataflowSimulationBinding::SetScrubTime(const float NewScrubTime)
```

[Разбор связанной реализации](symbols-0134.md#sym-133626)

Комментарий исходника

```
Set the current scrub time
```

<a id="sym-133649"></a>

## FDataflowSimulationBinding::GetDeltaTime

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 53 · prototype

```
float FDataflowSimulationBinding::GetDeltaTime() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133627)

Комментарий исходника

```
Get the simulation delta time
```

<a id="sym-133650"></a>

## FDataflowSimulationBinding::GetSequenceLength

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 56 · prototype

```
float FDataflowSimulationBinding::GetSequenceLength() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133628)

Комментарий исходника

```
Get the simulation sequence length
```

<a id="sym-133651"></a>

## FDataflowSimulationBinding::SetScrubPosition

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 59 · prototype

```
void FDataflowSimulationBinding::SetScrubPosition(FFrameTime NewScrubPostion) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133625)

Комментарий исходника

```
Set the current scrub position
```

<a id="sym-133652"></a>

## FDataflowSimulationBinding::HandleViewRangeChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 62 · prototype

```
void FDataflowSimulationBinding::HandleViewRangeChanged(TRange<double> InRange,EViewRangeInterpolation InInterpolation)
```

[Разбор связанной реализации](symbols-0134.md#sym-133634)

Комментарий исходника

```
Handle the view range being changed
```

<a id="sym-133653"></a>

## FDataflowSimulationBinding::HandleWorkingRangeChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 65 · prototype

```
void FDataflowSimulationBinding::HandleWorkingRangeChanged(TRange<double> InRange)
```

[Разбор связанной реализации](symbols-0134.md#sym-133635)

Комментарий исходника

```
Handle the working range being changed
```

<a id="sym-133654"></a>

## FDataflowSimulationBinding::RecordSimulationCache

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 68 · prototype

```
void FDataflowSimulationBinding::RecordSimulationCache()
```

[Разбор связанной реализации](symbols-0134.md#sym-133629)

Комментарий исходника

```
Handle the recording of the simulation cache
```

<a id="sym-133655"></a>

## FDataflowSimulationBinding::ResetSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 71 · prototype

```
void FDataflowSimulationBinding::ResetSimulationScene()
```

[Разбор связанной реализации](symbols-0134.md#sym-133630)

Комментарий исходника

```
Handle the reset of the simulation scene
```

<a id="sym-133656"></a>

## FDataflowSimulationBinding::IsSimulationLocked

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 74 · prototype

```
bool FDataflowSimulationBinding::IsSimulationLocked() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133631)

Комментарий исходника

```
Get the locked simulation flag
```

<a id="sym-133657"></a>

## FDataflowSimulationBinding::SetSimulationLocked

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 77 · prototype

```
void FDataflowSimulationBinding::SetSimulationLocked(const bool bIsSimulaitonLocked)
```

[Разбор связанной реализации](symbols-0134.md#sym-133632)

Комментарий исходника

```
Set the locked simulation flag
```

<a id="sym-133658"></a>

## FDataflowSimulationBinding::FillCacheNames

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 80 · prototype

```
void FDataflowSimulationBinding::FillCacheNames(TArray<FString> & CacheNames) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133633)

Комментарий исходника

```
Retrieve all the cache names
```

<a id="sym-133659"></a>

## FDataflowSimulationBinding::OnSceneTimeRangeUpdated

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowSimulationBinding.h, строка 84 · prototype

```
void FDataflowSimulationBinding::OnSceneTimeRangeUpdated(const FDataflowSimulationScene & Scene)
```

[Разбор связанной реализации](symbols-0134.md#sym-133615)

<a id="sym-133660"></a>

## FDataflowTimeSliderController::FScrubRangeToScreen::FScrubRangeToScreen

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 24 · function

```
FDataflowTimeSliderController::FScrubRangeToScreen::FScrubRangeToScreen(const TRange<double> & InViewInput,const FVector2D & InWidgetSize)
```

AST · строки 24–30

```
26 Объявляет — const double ViewInputRange = InViewInput.Size<double>();
28 Записывает в ViewStart значение InViewInput.GetLowerBoundValue()
29 Записывает в PixelsPerInput значение ViewInputRange > 0 ? static_cast<float>(InWidgetSize.X / ViewInputRange) : 0
```

<a id="sym-133661"></a>

## FDataflowTimeSliderController::FScrubRangeToScreen::LocalXToInput

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 33 · function

```
double FDataflowTimeSliderController::FScrubRangeToScreen::LocalXToInput(float ScreenX) const
```

AST · строки 33–36

```
35 Возвращает PixelsPerInput > 0 ? (ScreenX / PixelsPerInput) + ViewStart : ViewStart
```

<a id="sym-133662"></a>

## FDataflowTimeSliderController::FScrubRangeToScreen::InputToLocalX

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 39 · function

```
float FDataflowTimeSliderController::FScrubRangeToScreen::InputToLocalX(double Input) const
```

AST · строки 39–42

```
41 Возвращает static_cast<float>((Input - ViewStart) * PixelsPerInput)
```

<a id="sym-133663"></a>

## FDataflowTimeSliderController::FDataflowTimeSliderController

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 76 · function

```
FDataflowTimeSliderController::FDataflowTimeSliderController(const FTimeSliderArgs & InArgs,TWeakPtr<SDataflowSimulationTimeline> InSimulationTimeline)
```

AST · строки 76–84

```
77 Инициализирует — : TimeSliderArgs(InArgs) , SimulationTimeline(InSimulationTimeline)
80 Записывает в ScrubFillBrush значение FAppStyle::GetBrush(TEXT("Sequencer.Timeline.ScrubFill"))
81 Записывает в ScrubHandleUpBrush значение FAppStyle::GetBrush(TEXT("Sequencer.Timeline.VanillaScrubHandleUp"))
82 Записывает в ScrubHandleDownBrush значение FAppStyle::GetBrush(TEXT("Sequencer.Timeline.VanillaScrubHandleDown"))
83 Записывает в EditableTimeBrush значение FAppStyle::GetBrush(TEXT("AnimTimeline.SectionMarker"))
```

<a id="sym-133664"></a>

## FDataflowTimeSliderController::~FDataflowTimeSliderController

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 86 · function

```
FDataflowTimeSliderController::~FDataflowTimeSliderController()
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-133665"></a>

## FDataflowTimeSliderController::OnPaintTimeSlider

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 90 · function

```
int32 FDataflowTimeSliderController::OnPaintTimeSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 90–189

```
92 Объявляет — const bool bEnabled = bParentEnabled;
93 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
95 Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
96 Объявляет — const float LocalViewRangeMin = static_cast<float>(LocalViewRange.GetLowerBoundValue());
97 Объявляет — const float LocalViewRangeMax = static_cast<float>(LocalViewRange.GetUpperBoundValue());
98 Объявляет — const float LocalSequenceLength = LocalViewRangeMax - LocalViewRangeMin;
99 Объявляет — const TRange<FFrameNumber> LocalPlaybackRange = TimeSliderArgs.PlaybackRange.Get();
101 Если (LocalSequenceLength > 0)
103   Объявляет — FScrubRangeToScreen RangeToScreen(LocalViewRange, AllottedGeometry.Size);
106   Объявляет — constexpr float MajorTickHeight = 9.0f;
108   Объявляет — FDrawTickArgs Args;
110   Записывает в Args.AllottedGeometry значение AllottedGeometry
111   Записывает в Args.bMirrorLabels значение bMirrorLabels
112   Записывает в Args.bOnlyDrawMajorTicks значение false
113   Записывает в Args.TickColor значение FLinearColor::White
114   Записывает в Args.CullingRect значение MyCullingRect
115   Записывает в Args.DrawEffects значение DrawEffects
116   Записывает в Args.StartLayer значение LayerId
117   Записывает в Args.TickOffset значение bMirrorLabels ? 0.0f : FMath::Abs(static_cast<float>(AllottedGeometry.Size.Y) - MajorTickHeight)
118   Записывает в Args.MajorTickHeight значение MajorTickHeight
121   Вызывает DrawTicks(OutDrawElements, LocalViewRange, RangeToScreen, Args)
124   Объявляет — FPaintPlaybackRangeArgs PlaybackRangeArgs( bMirrorLabels ? FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Bottom_L") : FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Top_L"), bMirrorLabels ? FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Bottom_R") : FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_Top_R"), 6.f );
130   Записывает в LayerId значение DrawPlaybackRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PlaybackRangeArgs)
132   Записывает в PlaybackRangeArgs.SolidFillOpacity значение 0.05f
133   Записывает в LayerId значение DrawSelectionRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PlaybackRangeArgs)
136   Объявляет — const float HandleStart = RangeToScreen.InputToLocalX(TimeSliderArgs.ScrubPosition.Get().AsDecimal() / GetTickResolution().AsDecimal()) - 7.0f;
137   Объявляет — const float HandleEnd = HandleStart + 13.0f;
139   Объявляет — const int32 ArrowLayer = LayerId + 2;
140   Объявляет — FPaintGeometry MyGeometry = AllottedGeometry.ToPaintGeometry(FVector2f(HandleEnd - HandleStart, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2f(HandleStart, 0.f)));
141   Объявляет — FLinearColor ScrubColor = InWidgetStyle.GetColorAndOpacityTint();
143   Записывает в ScrubColor.A значение ScrubColor.A * 0.75f
144   Обновляет ScrubColor.B операцией *= с 0.1f
145   Обновляет ScrubColor.G операцией *= с 0.2f
148   Объявляет — const FSlateBrush* Brush = (bMirrorLabels ? ScrubHandleUpBrush : ScrubHandleDownBrush);
150   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ArrowLayer, MyGeometry, Brush, DrawEffects, ScrubColor )
161   Объявляет — FString FrameString = TimeSliderArgs.NumericTypeInterface->ToString(TimeSliderArgs.ScrubPosition.Get().GetFrame().Value);
162   Объявляет — FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 10);
164   Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
165   Объявляет — const FVector2D TextSize = FontMeasureService->Measure(FrameString, SmallLayoutFont);
168   Объявляет — constexpr float TextOffsetPx = 2.f;
169   Объявляет — const bool bDrawLeft = (static_cast<float>(AllottedGeometry.Size.X) - HandleEnd) < (TextSize.X + 14.f) - TextOffsetPx;
170   Объявляет — const float TextPosition = bDrawLeft ? HandleStart - static_cast<float>(TextSize.X) - TextOffsetPx : HandleEnd + TextOffsetPx;
172   Объявляет — FVector2D TextOffset(TextPosition, Args.bMirrorLabels ? TextSize.Y - 6.f : Args.AllottedGeometry.Size.Y - (Args.MajorTickHeight + TextSize.Y));
174   Вызывает FSlateDrawElement::MakeText( OutDrawElements, Args.StartLayer + 1, Args.AllottedGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextOffset)), FrameString, SmallLayoutFont, Args.DrawEffects, Args.TickColor )
185   Возвращает ArrowLayer
188 Возвращает LayerId
```

<a id="sym-133666"></a>

## FDataflowTimeSliderController::OnPaintViewArea

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 191 · function

```
int32 FDataflowTimeSliderController::OnPaintViewArea(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bEnabled,const FPaintViewAreaArgs & Args) const
```

AST · строки 191–253

```
193 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
195 Объявляет — TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
196 Объявляет — FScrubRangeToScreen RangeToScreen(LocalViewRange, AllottedGeometry.Size);
198 Если (Args.PlaybackRangeArgs.IsSet())
200   Объявляет — FPaintPlaybackRangeArgs PaintArgs = Args.PlaybackRangeArgs.GetValue();
201   Записывает в LayerId значение DrawPlaybackRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PaintArgs)
202   Записывает в PaintArgs.SolidFillOpacity значение 0.2f
203   Записывает в LayerId значение DrawSelectionRange(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, RangeToScreen, PaintArgs)
206 Если (Args.bDisplayTickLines)
208   Объявляет — static FLinearColor TickColor(0.1f, 0.1f, 0.1f, 0.3f);
211   Объявляет — FDrawTickArgs DrawTickArgs;
213   Записывает в DrawTickArgs.AllottedGeometry значение AllottedGeometry
214   Записывает в DrawTickArgs.bMirrorLabels значение false
215   Записывает в DrawTickArgs.bOnlyDrawMajorTicks значение true
216   Записывает в DrawTickArgs.TickColor значение TickColor
217   Записывает в DrawTickArgs.CullingRect значение MyCullingRect
218   Записывает в DrawTickArgs.DrawEffects значение DrawEffects
220   Записывает в DrawTickArgs.StartLayer значение LayerId - 1
222   Записывает в DrawTickArgs.TickOffset значение 0.0f
223   Записывает в DrawTickArgs.MajorTickHeight значение static_cast<float>(AllottedGeometry.Size.Y)
226   Вызывает DrawTicks(OutDrawElements, LocalViewRange, RangeToScreen, DrawTickArgs)
229 Если (Args.bDisplayScrubPosition)
232   Объявляет — const float LinePos = RangeToScreen.InputToLocalX(TimeSliderArgs.ScrubPosition.Get().AsDecimal() / GetTickResolution().AsDecimal());
234   Объявляет — TArray<FVector2D> LinePoints;
236   Вызывает LinePoints.AddUninitialized(2)
237   Записывает в LinePoints[0] значение FVector2D(0.0f, 0.0f)
238   Записывает в LinePoints[1] значение FVector2D(0.0f, FMath::FloorToFloat(AllottedGeometry.Size.Y))
241   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(1.0f, 1.0f), FSlateLayoutTransform(FVector2f(LinePos, 0.0f))), LinePoints, DrawEffects, FLinearColor(1.f, 1.f, 1.f, .5f), false )
252 Возвращает LayerId
```

<a id="sym-133667"></a>

## FDataflowTimeSliderController::OnMouseButtonDown

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 255 · function

```
FReply FDataflowTimeSliderController::OnMouseButtonDown(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 255–261

```
257 Записывает в DistanceDragged значение 0
258 Записывает в MouseDownPosition[0] значение MouseDownPosition[1] = MouseEvent.GetScreenSpacePosition()
259 Записывает в MouseDownGeometry значение MyGeometry
260 Возвращает FReply::Unhandled()
```

<a id="sym-133668"></a>

## FDataflowTimeSliderController::OnMouseButtonUp

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 263 · function

```
FReply FDataflowTimeSliderController::OnMouseButtonUp(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 263–346

```
265 Объявляет — bool bHandleLeftMouseButton = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && WidgetOwner.HasMouseCapture();
266 Объявляет — bool bHandleRightMouseButton = MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && WidgetOwner.HasMouseCapture() && TimeSliderArgs.AllowZoom;
268 Объявляет — FScrubRangeToScreen RangeToScreen = FScrubRangeToScreen(TimeSliderArgs.ViewRange.Get(), MyGeometry.Size);
269 Объявляет — FFrameTime MouseTime = ComputeFrameTimeFromMouse(MyGeometry, MouseEvent.GetScreenSpacePosition(), RangeToScreen);
271 Если (bHandleRightMouseButton)
273   Если (!bPanning && DistanceDragged == 0.0f)
275     Возвращает SimulationTimeline.Pin()->OnMouseButtonUp(MyGeometry, MouseEvent).ReleaseMouseCapture()
278   Записывает в bPanning значение false
279   Записывает в DistanceDragged значение 0.f
281   Возвращает FReply::Handled().ReleaseMouseCapture()
283 Иначе
283   Если (bHandleLeftMouseButton)
285     Если (MouseDragType == DRAG_PLAYBACK_START)
287       Вызывает TimeSliderArgs.OnPlaybackRangeEndDrag.ExecuteIfBound()
289     Иначе
289       Если (MouseDragType == DRAG_PLAYBACK_END)
291         Вызывает TimeSliderArgs.OnPlaybackRangeEndDrag.ExecuteIfBound()
293       Иначе
293         Если (MouseDragType == DRAG_SELECTION_START)
295           Вызывает TimeSliderArgs.OnSelectionRangeEndDrag.ExecuteIfBound()
297         Иначе
297           Если (MouseDragType == DRAG_SELECTION_END)
299             Вызывает TimeSliderArgs.OnSelectionRangeEndDrag.ExecuteIfBound()
301           Иначе
301             Если (MouseDragType == DRAG_SETTING_RANGE)
304               Объявляет — FFrameTime MouseDownStart = ComputeFrameTimeFromMouse(MyGeometry, MouseDownPosition[0], RangeToScreen);
306               Объявляет — const bool bCanZoomIn = MouseTime > MouseDownStart;
307               Объявляет — const bool bCanZoomOut = ViewRangeStack.Num() > 0;
308               Если (bCanZoomIn || bCanZoomOut)
310                 Объявляет — TRange<double> ViewRange = TimeSliderArgs.ViewRange.Get();
311                 Если (!bCanZoomIn)
313                   Записывает в ViewRange значение ViewRangeStack.Pop()
316                 Если (bCanZoomIn)
319                   Вызывает ViewRangeStack.Add(ViewRange)
321                   Записывает в ViewRange значение TRange<double>(MouseDownStart.FrameNumber / GetTickResolution(), MouseTime.FrameNumber / GetTickResolution())
324                 Вызывает TimeSliderArgs.OnViewRangeChanged.ExecuteIfBound(ViewRange, EViewRangeInterpolation::Immediate)
325                 Если (!TimeSliderArgs.ViewRange.IsBound())
328                   Вызывает TimeSliderArgs.ViewRange.Set(ViewRange)
332             Иначе
334               Вызывает TimeSliderArgs.OnEndScrubberMovement.ExecuteIfBound()
336               Вызывает CommitScrubPosition(MouseTime, /*bIsScrubbing=*/false)
339     Записывает в MouseDragType значение DRAG_NONE
340     Записывает в DistanceDragged значение 0.f
342     Возвращает FReply::Handled().ReleaseMouseCapture()
345 Возвращает FReply::Unhandled()
```

<a id="sym-133669"></a>

## FDataflowTimeSliderController::OnMouseButtonDoubleClick

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 348 · function

```
FReply FDataflowTimeSliderController::OnMouseButtonDoubleClick(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает FReply::Unhandled()
```

<a id="sym-133670"></a>

## FDataflowTimeSliderController::OnMouseMove

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 353 · function

```
FReply FDataflowTimeSliderController::OnMouseMove(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 353–488

```
355 Объявляет — const bool bHandleLeftMouseButton = MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
356 Объявляет — const bool bHandleRightMouseButton = MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton) && TimeSliderArgs.AllowZoom;
358 Если (bHandleRightMouseButton)
360   Если (!bPanning)
362     Обновляет DistanceDragged операцией += с static_cast<float>(FMath::Abs(MouseEvent.GetCursorDelta().X))
363     Если (DistanceDragged > FSlateApplication::Get().GetDragTriggerDistance())
365       Записывает в bPanning значение true
368   Иначе
370     Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
371     Объявляет — const double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
372     Объявляет — const double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
374     Объявляет — const FScrubRangeToScreen ScaleInfo(LocalViewRange, MyGeometry.Size);
375     Объявляет — const FVector2D ScreenDelta = MouseEvent.GetCursorDelta();
376     Объявляет — FVector2D InputDelta;
377     Записывает в InputDelta.X значение ScreenDelta.X / ScaleInfo.PixelsPerInput
379     Объявляет — double NewViewOutputMin = LocalViewRangeMin - InputDelta.X;
380     Объявляет — double NewViewOutputMax = LocalViewRangeMax - InputDelta.X;
382     Вызывает ClampViewRange(NewViewOutputMin, NewViewOutputMax)
383     Вызывает SetViewRange(NewViewOutputMin, NewViewOutputMax, EViewRangeInterpolation::Immediate)
386 Иначе
386   Если (bHandleLeftMouseButton)
388     Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get();
389     Объявляет — const FScrubRangeToScreen RangeToScreen(LocalViewRange, MyGeometry.Size);
390     Обновляет DistanceDragged операцией += с static_cast<float>(FMath::Abs(MouseEvent.GetCursorDelta().X))
392     Если (MouseDragType == DRAG_NONE)
394       Если (DistanceDragged > FSlateApplication::Get().GetDragTriggerDistance())
396         Объявляет — const FFrameTime MouseDownFree = ComputeFrameTimeFromMouse(MyGeometry, MouseDownPosition[0], RangeToScreen, false);
398         Объявляет — const FFrameRate FrameResolution = GetTickResolution();
399         Объявляет — const bool bLockedPlayRange = TimeSliderArgs.IsPlaybackRangeLocked.Get();
400         Объявляет — const float MouseDownPixel = RangeToScreen.InputToLocalX(MouseDownFree / FrameResolution);
401         Объявляет — const bool bHitScrubber = GetHitTestScrubberPixelRange(TimeSliderArgs.ScrubPosition.Get(), RangeToScreen).HandleRange.Contains(MouseDownPixel);
403         Объявляет — const TRange<double> SelectionRange = TimeSliderArgs.SelectionRange.Get() / FrameResolution;
404         Объявляет — const TRange<double> PlaybackRange = TimeSliderArgs.PlaybackRange.Get() / FrameResolution;
407         Если (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeEnd(RangeToScreen, SelectionRange, MouseDownPixel))
410           Записывает в MouseDragType значение DRAG_SELECTION_END
411           Вызывает TimeSliderArgs.OnSelectionRangeBeginDrag.ExecuteIfBound()
413         Иначе
413           Если (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeStart(RangeToScreen, SelectionRange, MouseDownPixel))
416             Записывает в MouseDragType значение DRAG_SELECTION_START
417             Вызывает TimeSliderArgs.OnSelectionRangeBeginDrag.ExecuteIfBound()
419           Иначе
419             Если (!bLockedPlayRange && !bHitScrubber && HitTestRangeEnd(RangeToScreen, PlaybackRange, MouseDownPixel))
422               Записывает в MouseDragType значение DRAG_PLAYBACK_END
423               Вызывает TimeSliderArgs.OnPlaybackRangeBeginDrag.ExecuteIfBound()
425             Иначе
425               Если (!bLockedPlayRange && !bHitScrubber && HitTestRangeStart(RangeToScreen, PlaybackRange, MouseDownPixel))
428                 Записывает в MouseDragType значение DRAG_PLAYBACK_START
429                 Вызывает TimeSliderArgs.OnPlaybackRangeBeginDrag.ExecuteIfBound()
431               Иначе
431                 Если (FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Control))
433                   Записывает в MouseDragType значение DRAG_SETTING_RANGE
435                 Иначе
437                   Записывает в MouseDragType значение DRAG_SCRUBBING_TIME
438                   Вызывает TimeSliderArgs.OnBeginScrubberMovement.ExecuteIfBound()
442     Иначе
444       Объявляет — FFrameTime MouseTime = ComputeFrameTimeFromMouse(MyGeometry, MouseEvent.GetScreenSpacePosition(), RangeToScreen);
447       Если (MouseDragType == DRAG_PLAYBACK_START)
449         Вызывает SetPlaybackRangeStart(MouseTime.FrameNumber)
452       Иначе
452         Если (MouseDragType == DRAG_PLAYBACK_END)
454           Вызывает SetPlaybackRangeEnd(MouseTime.FrameNumber - 1)
456         Иначе
456           Если (MouseDragType == DRAG_SELECTION_START)
458             Вызывает SetSelectionRangeStart(MouseTime.FrameNumber)
461           Иначе
461             Если (MouseDragType == DRAG_SELECTION_END)
463               Вызывает SetSelectionRangeEnd(MouseTime.FrameNumber)
465             Иначе
465               Если (MouseDragType == DRAG_SCRUBBING_TIME)
468                 Вызывает CommitScrubPosition(MouseTime, /*bIsScrubbing=*/true)
470               Иначе
470                 Если (MouseDragType == DRAG_SETTING_RANGE)
472                   Записывает в MouseDownPosition[1] значение MouseEvent.GetScreenSpacePosition()
474                 Иначе
474                   Если (MouseDragType == DRAG_TIME)
476                     Возвращает FReply::Unhandled()
481 Если (DistanceDragged != 0.f && (bHandleLeftMouseButton || bHandleRightMouseButton))
483   Возвращает FReply::Handled().CaptureMouse(WidgetOwner.AsShared())
486 Возвращает FReply::Handled()
```

<a id="sym-133671"></a>

## FDataflowTimeSliderController::OnMouseWheel

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 490 · function

```
FReply FDataflowTimeSliderController::OnMouseWheel(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 490–511

```
492 Объявляет — TOptional<TRange<float>> NewTargetRange;
494 Если (TimeSliderArgs.AllowZoom && MouseEvent.IsControlDown())
496   Объявляет — const float MouseFractionX = static_cast<float>(MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()).X / MyGeometry.GetLocalSize().X);
498   Объявляет — const float ZoomDelta = -0.2f * MouseEvent.GetWheelDelta();
499   Если (ZoomByDelta(ZoomDelta, MouseFractionX))
501     Возвращает FReply::Handled()
504 Иначе
504   Если (MouseEvent.IsShiftDown())
506     Вызывает PanByDelta(-MouseEvent.GetWheelDelta())
507     Возвращает FReply::Handled()
510 Возвращает FReply::Unhandled()
```

<a id="sym-133672"></a>

## FDataflowTimeSliderController::OnCursorQuery

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 513 · function

```
FCursorReply FDataflowTimeSliderController::OnCursorQuery(const SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 513–544

```
515 Объявляет — const FScrubRangeToScreen RangeToScreen(TimeSliderArgs.ViewRange.Get(), MyGeometry.Size);
517 Объявляет — const FFrameRate FrameResolution = GetTickResolution();
518 Объявляет — const bool bLockedPlayRange = TimeSliderArgs.IsPlaybackRangeLocked.Get();
519 Объявляет — const float HitTestPixel = static_cast<float>(MyGeometry.AbsoluteToLocal(CursorEvent.GetScreenSpacePosition()).X);
520 Объявляет — const bool bHitScrubber = GetHitTestScrubberPixelRange(TimeSliderArgs.ScrubPosition.Get(), RangeToScreen).HandleRange.Contains(HitTestPixel);
522 Объявляет — const TRange<double> SelectionRange = TimeSliderArgs.SelectionRange.Get() / FrameResolution;
523 Объявляет — const TRange<double> PlaybackRange = TimeSliderArgs.PlaybackRange.Get() / FrameResolution;
525 Если (MouseDragType == DRAG_SCRUBBING_TIME)
527   Возвращает FCursorReply::Unhandled()
531 Если ((MouseDragType == DRAG_PLAYBACK_END) || (MouseDragType == DRAG_PLAYBACK_START) || (MouseDragType == DRAG_SELECTION_START) || (MouseDragType == DRAG_SELECTION_END) || (!bLockedPlayRange && !bHitScrubber && HitTestRangeStart(RangeToScreen, PlaybackRange, HitTestPixel)) || (!bLockedPlayRange && !bHitScrubber && HitTestRangeEnd(RangeToScreen, PlaybackRange, HitTestPixel)) || (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeStart(RangeToScreen, SelectionRange, HitTestPixel)) || (!SelectionRange.IsEmpty() && !bHitScrubber && HitTestRangeEnd(RangeToScreen, SelectionRange, HitTestPixel)))
540   Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
543 Возвращает FCursorReply::Unhandled()
```

<a id="sym-133673"></a>

## FDataflowTimeSliderController::SetViewRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 546 · function

```
void FDataflowTimeSliderController::SetViewRange(double NewRangeMin,double NewRangeMax,EViewRangeInterpolation Interpolation)
```

AST · строки 546–573

```
549 Объявляет — double MinVisibleTimeRange = FFrameNumber(1) / GetTickResolution();
550 Объявляет — TRange<double> ExistingViewRange = TimeSliderArgs.ViewRange.Get();
552 Если (NewRangeMax == ExistingViewRange.GetUpperBoundValue())
554   Если (NewRangeMin > NewRangeMax - MinVisibleTimeRange)
556     Записывает в NewRangeMin значение NewRangeMax - MinVisibleTimeRange
559 Иначе
559   Если (NewRangeMax < NewRangeMin + MinVisibleTimeRange)
561     Записывает в NewRangeMax значение NewRangeMin + MinVisibleTimeRange
565 Объявляет — const TRange<double> NewRange = TRange<double>(NewRangeMin, NewRangeMax);
566 Вызывает TimeSliderArgs.OnViewRangeChanged.ExecuteIfBound(NewRange, Interpolation)
568 Если (!TimeSliderArgs.ViewRange.IsBound())
571   Вызывает TimeSliderArgs.ViewRange.Set(NewRange)
```

<a id="sym-133674"></a>

## FDataflowTimeSliderController::SetClampRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 575 · function

```
void FDataflowTimeSliderController::SetClampRange(double NewRangeMin,double NewRangeMax)
```

AST · строки 575–586

```
577 Объявляет — const TRange<double> NewRange(NewRangeMin, NewRangeMax);
579 Вызывает TimeSliderArgs.OnClampRangeChanged.ExecuteIfBound(NewRange)
581 Если (!TimeSliderArgs.ClampRange.IsBound())
584   Вызывает TimeSliderArgs.ClampRange.Set(NewRange)
```

<a id="sym-133675"></a>

## FDataflowTimeSliderController::SetPlayRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 588 · function

```
void FDataflowTimeSliderController::SetPlayRange(FFrameNumber RangeStart,int32 RangeDuration)
```

AST · строки 588–601

```
590 Вызывает check(RangeDuration >= 0)
592 Объявляет — const TRange<FFrameNumber> NewRange(RangeStart, RangeStart + RangeDuration);
594 Вызывает TimeSliderArgs.OnPlaybackRangeChanged.ExecuteIfBound(NewRange)
596 Если (!TimeSliderArgs.PlaybackRange.IsBound())
599   Вызывает TimeSliderArgs.PlaybackRange.Set(NewRange)
```

<a id="sym-133676"></a>

## FDataflowTimeSliderController::ClampViewRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 603 · function

```
void FDataflowTimeSliderController::ClampViewRange(double & NewRangeMin,double & NewRangeMax)
```

AST · строки 603–624

```
605 Объявляет — bool bNeedsClampSet = false;
606 Объявляет — double NewClampRangeMin = TimeSliderArgs.ClampRange.Get().GetLowerBoundValue();
607 Если (NewRangeMin < TimeSliderArgs.ClampRange.Get().GetLowerBoundValue())
609   Записывает в NewClampRangeMin значение NewRangeMin
610   Записывает в bNeedsClampSet значение true
613 Объявляет — double NewClampRangeMax = TimeSliderArgs.ClampRange.Get().GetUpperBoundValue();
614 Если (NewRangeMax > TimeSliderArgs.ClampRange.Get().GetUpperBoundValue())
616   Записывает в NewClampRangeMax значение NewRangeMax
617   Записывает в bNeedsClampSet значение true
620 Если (bNeedsClampSet)
622   Вызывает SetClampRange(NewClampRangeMin, NewClampRangeMax)
```

<a id="sym-133677"></a>

## FDataflowTimeSliderController::ZoomByDelta

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 626 · function

```
bool FDataflowTimeSliderController::ZoomByDelta(float InDelta,float MousePositionFraction)
```

AST · строки 626–645

```
628 Объявляет — TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get().GetAnimationTarget();
629 Объявляет — double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
630 Объявляет — double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
631 Объявляет — const double OutputViewSize = LocalViewRangeMax - LocalViewRangeMin;
632 Объявляет — const double OutputChange = OutputViewSize * InDelta;
634 Объявляет — double NewViewOutputMin = LocalViewRangeMin - (OutputChange * MousePositionFraction);
635 Объявляет — double NewViewOutputMax = LocalViewRangeMax + (OutputChange * (1.f - MousePositionFraction));
637 Если (NewViewOutputMin < NewViewOutputMax)
639   Вызывает ClampViewRange(NewViewOutputMin, NewViewOutputMax)
640   Вызывает SetViewRange(NewViewOutputMin, NewViewOutputMax, EViewRangeInterpolation::Animated)
641   Возвращает true
644 Возвращает false
```

<a id="sym-133678"></a>

## FDataflowTimeSliderController::PanByDelta

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 647 · function

```
void FDataflowTimeSliderController::PanByDelta(float InDelta)
```

AST · строки 647–662

```
649 Объявляет — const TRange<double> LocalViewRange = TimeSliderArgs.ViewRange.Get().GetAnimationTarget();
651 Объявляет — const double CurrentMin = LocalViewRange.GetLowerBoundValue();
652 Объявляет — const double CurrentMax = LocalViewRange.GetUpperBoundValue();
655 Обновляет InDelta операцией *= с ScrubConstants::ScrollPanFraction * static_cast<float>(CurrentMax - CurrentMin)
657 Объявляет — double NewViewOutputMin = CurrentMin + InDelta;
658 Объявляет — double NewViewOutputMax = CurrentMax + InDelta;
660 Вызывает ClampViewRange(NewViewOutputMin, NewViewOutputMax)
661 Вызывает SetViewRange(NewViewOutputMin, NewViewOutputMax, EViewRangeInterpolation::Animated)
```

<a id="sym-133679"></a>

## FDataflowTimeSliderController::GetFrameTimeFromMouse

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 664 · function

```
FFrameTime FDataflowTimeSliderController::GetFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition) const
```

AST · строки 664–668

```
666 Объявляет — FScrubRangeToScreen ScrubRangeToScreen(TimeSliderArgs.ViewRange.Get(), Geometry.Size);
667 Возвращает ComputeFrameTimeFromMouse(Geometry, ScreenSpacePosition, ScrubRangeToScreen)
```

<a id="sym-133680"></a>

## FDataflowTimeSliderController::CommitScrubPosition

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 670 · function

```
void FDataflowTimeSliderController::CommitScrubPosition(FFrameTime NewValue,bool bIsScrubbing)
```

AST · строки 670–689

```
673 Объявляет — const TRange<double> ViewRange = TimeSliderArgs.ViewRange.Get();
674 Если (ViewRange.HasLowerBound() && ViewRange.HasUpperBound())
676   Объявляет — const FFrameRate TickResolution = GetTickResolution();
677   Объявляет — const FFrameTime LowerBound = ViewRange.GetLowerBoundValue() * TickResolution;
678   Объявляет — const FFrameTime UpperBound = ViewRange.GetUpperBoundValue() * TickResolution;
679   Записывает в NewValue значение FMath::Clamp(NewValue, LowerBound, UpperBound)
683 Если (!TimeSliderArgs.ScrubPosition.IsBound())
685   Вызывает TimeSliderArgs.ScrubPosition.Set(NewValue)
688 Вызывает TimeSliderArgs.OnScrubPositionChanged.ExecuteIfBound(NewValue, bIsScrubbing, /*bEvaluate*/ true)
```

<a id="sym-133681"></a>

## FDataflowTimeSliderController::DrawTicks

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 691 · function

```
void FDataflowTimeSliderController::DrawTicks(FSlateWindowElementList & OutDrawElements,const TRange<double> & ViewRange,const FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

AST · строки 691–784

```
693 Объявляет — TSharedPtr<SDataflowSimulationTimeline> Timeline = SimulationTimeline.Pin();
694 Если (!Timeline.IsValid())
696   Завершает вызов без значения
699 Если (!FMath::IsFinite(ViewRange.GetLowerBoundValue()) || !FMath::IsFinite(ViewRange.GetUpperBoundValue()))
701   Завершает вызов без значения
704 Объявляет — FFrameRate FrameResolution = GetTickResolution();
705 Объявляет — FPaintGeometry PaintGeometry = InArgs.AllottedGeometry.ToPaintGeometry();
706 Объявляет — FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 8);
708 Объявляет — double MajorGridStep = 0.0;
709 Объявляет — int32 MinorDivisions = 0;
710 Если (!Timeline->GetGridMetrics(static_cast<float>(InArgs.AllottedGeometry.Size.X), MajorGridStep, MinorDivisions))
712   Завершает вызов без значения
715 Если (InArgs.bOnlyDrawMajorTicks)
717   Записывает в MinorDivisions значение 0
720 Объявляет — TArray<FVector2D> LinePoints;
721 Вызывает LinePoints.SetNumUninitialized(2)
723 Объявляет — const bool bAntiAliasLines = false;
725 Объявляет — const double FirstMajorLine = FMath::FloorToDouble(ViewRange.GetLowerBoundValue() / MajorGridStep) * MajorGridStep;
726 Объявляет — const double LastMajorLine = FMath::CeilToDouble(ViewRange.GetUpperBoundValue() / MajorGridStep) * MajorGridStep;
728 Цикл — for (double CurrentMajorLine = FirstMajorLine; CurrentMajorLine < LastMajorLine; CurrentMajorLine += MajorGridStep)
730   Объявляет — float MajorLinePx = RangeToScreen.InputToLocalX(CurrentMajorLine);
732   Записывает в LinePoints[0] значение FVector2D(MajorLinePx, InArgs.TickOffset)
733   Записывает в LinePoints[1] значение FVector2D(MajorLinePx, InArgs.TickOffset + InArgs.MajorTickHeight)
736   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, PaintGeometry, LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines )
746   Если (!InArgs.bOnlyDrawMajorTicks)
748     Объявляет — FString FrameString = TimeSliderArgs.NumericTypeInterface->ToString((CurrentMajorLine * FrameResolution).RoundToFrame().Value);
751     Объявляет — FVector2D TextOffset(MajorLinePx + 5.f, InArgs.bMirrorLabels ? 3.f : FMath::Abs(InArgs.AllottedGeometry.Size.Y - (InArgs.MajorTickHeight + 3.f)));
752     Вызывает FSlateDrawElement::MakeText( OutDrawElements, InArgs.StartLayer + 1, InArgs.AllottedGeometry.ToPaintGeometry(InArgs.AllottedGeometry.Size, FSlateLayoutTransform(TextOffset)), FrameString, SmallLayoutFont, InArgs.DrawEffects, InArgs.TickColor * 0.65f )
763   Цикл — for (int32 Step = 1; Step < MinorDivisions; ++Step)
766     Объявляет — const float MinorTickHeight = ((MinorDivisions % 2 == 0) && (Step % (MinorDivisions / 2)) == 0) ? 6.0f : 2.0f;
767     Объявляет — const float MinorLinePx = RangeToScreen.InputToLocalX(CurrentMajorLine + Step * MajorGridStep / MinorDivisions);
769     Записывает в LinePoints[0] значение FVector2D(MinorLinePx, InArgs.bMirrorLabels ? 0.0f : FMath::Abs(InArgs.AllottedGeometry.Size.Y - MinorTickHeight))
770     Записывает в LinePoints[1] значение FVector2D(MinorLinePx, LinePoints[0].Y + MinorTickHeight)
773     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, PaintGeometry, LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines )
```

<a id="sym-133682"></a>

## FDataflowTimeSliderController::DrawSelectionRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 786 · function

```
int32 FDataflowTimeSliderController::DrawSelectionRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

AST · строки 786–828

```
788 Объявляет — TRange<double> SelectionRange = TimeSliderArgs.SelectionRange.Get() / GetTickResolution();
790 Если (!SelectionRange.IsEmpty() && SelectionRange.HasLowerBound() && SelectionRange.HasUpperBound())
792   Объявляет — const float SelectionRangeL = RangeToScreen.InputToLocalX(SelectionRange.GetLowerBoundValue()) - 1;
793   Объявляет — const float SelectionRangeR = RangeToScreen.InputToLocalX(SelectionRange.GetUpperBoundValue()) + 1;
794   Объявляет — const FLinearColor DrawColor = FAppStyle::GetSlateColor("SelectionColor").GetColor(FWidgetStyle());
796   Если (Args.SolidFillOpacity > 0.f)
798     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(SelectionRangeR - SelectionRangeL, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(SelectionRangeL, 0.f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, DrawColor.CopyWithNewOpacity(Args.SolidFillOpacity) )
808   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(SelectionRangeL, 0.f))), Args.StartBrush, ESlateDrawEffect::None, DrawColor )
817   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(SelectionRangeR - Args.BrushWidth, 0.f))), Args.EndBrush, ESlateDrawEffect::None, DrawColor )
827 Возвращает LayerId + 1
```

<a id="sym-133683"></a>

## FDataflowTimeSliderController::DrawPlaybackRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 830 · function

```
int32 FDataflowTimeSliderController::DrawPlaybackRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

AST · строки 830–882

```
832 Если (!TimeSliderArgs.PlaybackRange.IsSet())
834   Возвращает LayerId
837 Объявляет — const uint8 OpacityBlend = TimeSliderArgs.SubSequenceRange.Get().IsSet() ? 128 : 255;
839 Объявляет — TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
840 Объявляет — FFrameRate TickResolution = GetTickResolution();
841 Объявляет — const float PlaybackRangeL = RangeToScreen.InputToLocalX(PlaybackRange.GetLowerBoundValue() / TickResolution);
842 Объявляет — const float PlaybackRangeR = RangeToScreen.InputToLocalX(PlaybackRange.GetUpperBoundValue() / TickResolution) - 1;
844 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(PlaybackRangeL, 0.f))), Args.StartBrush, ESlateDrawEffect::None, FColor(32, 128, 32, OpacityBlend) // 120, 75, 50 (HSV) )
853 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(Args.BrushWidth, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(PlaybackRangeR - Args.BrushWidth, 0.f))), Args.EndBrush, ESlateDrawEffect::None, FColor(128, 32, 32, OpacityBlend) // 0, 75, 50 (HSV) )
863 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(PlaybackRangeL, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(0.f, 0.f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.3f * OpacityBlend / 255.f) )
872 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2f(AllottedGeometry.Size.X - PlaybackRangeR, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(PlaybackRangeR, 0.f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.3f * OpacityBlend / 255.f) )
881 Возвращает LayerId + 1
```

<a id="sym-133684"></a>

## FDataflowTimeSliderController::HitTestRangeStart

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 884 · function

```
bool FDataflowTimeSliderController::HitTestRangeStart(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

AST · строки 884–897

```
886 Если (Range.HasLowerBound())
888   Объявляет — static float BrushSizeInStateUnits = 6.f, DragToleranceSlateUnits = 2.f, MouseTolerance = 2.f;
889   Объявляет — const float RangeStartPixel = RangeToScreen.InputToLocalX(Range.GetLowerBoundValue());
892   Возвращает HitPixel >= RangeStartPixel - MouseTolerance - DragToleranceSlateUnits && HitPixel <= RangeStartPixel + MouseTolerance + BrushSizeInStateUnits + DragToleranceSlateUnits
896 Возвращает false
```

<a id="sym-133685"></a>

## FDataflowTimeSliderController::HitTestRangeEnd

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 899 · function

```
bool FDataflowTimeSliderController::HitTestRangeEnd(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

AST · строки 899–912

```
901 Если (Range.HasUpperBound())
903   Объявляет — static float BrushSizeInStateUnits = 6.f, DragToleranceSlateUnits = 2.f, MouseTolerance = 2.f;
904   Объявляет — const float RangeEndPixel = RangeToScreen.InputToLocalX(Range.GetUpperBoundValue());
907   Возвращает HitPixel >= RangeEndPixel - MouseTolerance - BrushSizeInStateUnits - DragToleranceSlateUnits && HitPixel <= RangeEndPixel + MouseTolerance + DragToleranceSlateUnits
911 Возвращает false
```

<a id="sym-133686"></a>

## FDataflowTimeSliderController::SetPlaybackRangeStart

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 914 · function

```
void FDataflowTimeSliderController::SetPlaybackRangeStart(FFrameNumber NewStart)
```

AST · строки 914–922

```
916 Объявляет — TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
918 Если (NewStart <= UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange))
920   Вызывает TimeSliderArgs.OnPlaybackRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewStart, PlaybackRange.GetUpperBound()))
```

<a id="sym-133687"></a>

## FDataflowTimeSliderController::SetPlaybackRangeEnd

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 924 · function

```
void FDataflowTimeSliderController::SetPlaybackRangeEnd(FFrameNumber NewEnd)
```

AST · строки 924–932

```
926 Объявляет — TRange<FFrameNumber> PlaybackRange = TimeSliderArgs.PlaybackRange.Get();
928 Если (NewEnd >= UE::MovieScene::DiscreteInclusiveLower(PlaybackRange))
930   Вызывает TimeSliderArgs.OnPlaybackRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(PlaybackRange.GetLowerBound(), NewEnd))
```

<a id="sym-133688"></a>

## FDataflowTimeSliderController::SetSelectionRangeStart

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 934 · function

```
void FDataflowTimeSliderController::SetSelectionRangeStart(FFrameNumber NewStart)
```

AST · строки 934–946

```
936 Объявляет — TRange<FFrameNumber> SelectionRange = TimeSliderArgs.SelectionRange.Get();
938 Если (SelectionRange.IsEmpty())
940   Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewStart, NewStart + 1))
942 Иначе
942   Если (NewStart <= UE::MovieScene::DiscreteExclusiveUpper(SelectionRange))
944     Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewStart, SelectionRange.GetUpperBound()))
```

<a id="sym-133689"></a>

## FDataflowTimeSliderController::SetSelectionRangeEnd

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 948 · function

```
void FDataflowTimeSliderController::SetSelectionRangeEnd(FFrameNumber NewEnd)
```

AST · строки 948–960

```
950 Объявляет — TRange<FFrameNumber> SelectionRange = TimeSliderArgs.SelectionRange.Get();
952 Если (SelectionRange.IsEmpty())
954   Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(NewEnd - 1, NewEnd))
956 Иначе
956   Если (NewEnd >= UE::MovieScene::DiscreteInclusiveLower(SelectionRange))
958     Вызывает TimeSliderArgs.OnSelectionRangeChanged.ExecuteIfBound(TRange<FFrameNumber>(SelectionRange.GetLowerBound(), NewEnd))
```

<a id="sym-133690"></a>

## FDataflowTimeSliderController::ComputeFrameTimeFromMouse

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 962 · function

```
FFrameTime FDataflowTimeSliderController::ComputeFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition,FScrubRangeToScreen RangeToScreen,bool CheckSnapping) const
```

AST · строки 962–968

```
964 Объявляет — const FVector2D CursorPos = Geometry.AbsoluteToLocal(ScreenSpacePosition);
965 Объявляет — const double MouseValue = RangeToScreen.LocalXToInput(static_cast<float>(CursorPos.X));
967 Возвращает MouseValue * GetTickResolution()
```

<a id="sym-133691"></a>

## FDataflowTimeSliderController::GetHitTestScrubberPixelRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 970 · function

```
FDataflowTimeSliderController::FScrubPixelRange FDataflowTimeSliderController::GetHitTestScrubberPixelRange(FFrameTime ScrubTime,const FScrubRangeToScreen & RangeToScreen) const
```

AST · строки 970–974

```
972 Объявляет — constexpr float DragToleranceSlateUnits = 2.f, MouseTolerance = 2.f;
973 Возвращает GetScrubberPixelRange(ScrubTime, GetTickResolution(), GetDisplayRate(), RangeToScreen, DragToleranceSlateUnits + MouseTolerance)
```

<a id="sym-133692"></a>

## FDataflowTimeSliderController::GetScrubberPixelRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 976 · function

```
FDataflowTimeSliderController::FScrubPixelRange FDataflowTimeSliderController::GetScrubberPixelRange(FFrameTime ScrubTime,const FScrubRangeToScreen & RangeToScreen) const
```

AST · строки 976–979

```
978 Возвращает GetScrubberPixelRange(ScrubTime, GetTickResolution(), GetDisplayRate(), RangeToScreen)
```

<a id="sym-133693"></a>

## FDataflowTimeSliderController::GetScrubberPixelRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.cpp, строка 981 · function

```
FDataflowTimeSliderController::FScrubPixelRange FDataflowTimeSliderController::GetScrubberPixelRange(FFrameTime ScrubTime,FFrameRate Resolution,FFrameRate PlayRate,const FScrubRangeToScreen & RangeToScreen,float DilationPixels) const
```

AST · строки 981–1013

```
983 Объявляет — const FFrameNumber Frame = ScrubTime.FloorToFrame();
985 Объявляет — float StartPixel = RangeToScreen.InputToLocalX(Frame / Resolution);
986 Объявляет — float EndPixel = RangeToScreen.InputToLocalX((Frame + 1) / Resolution);
989 Объявляет — const float RoundedStartPixel = static_cast<float>(FMath::RoundToInt(StartPixel));
990 Обновляет EndPixel операцией -= с (StartPixel - RoundedStartPixel)
992 Записывает в StartPixel значение RoundedStartPixel
993 Записывает в EndPixel значение FMath::Max(EndPixel, StartPixel + 1)
996 Объявляет — FScrubPixelRange Range;
998 Объявляет — float MinScrubSize = 14.f;
999 Записывает в Range.bClamped значение EndPixel - StartPixel < MinScrubSize
1000 Записывает в Range.Range значение TRange<float>(StartPixel, EndPixel)
1001 Если (Range.bClamped)
1003   Записывает в Range.HandleRange значение TRange<float>( (StartPixel + EndPixel - MinScrubSize) * .5f, (StartPixel + EndPixel + MinScrubSize) * .5f)
1007 Иначе
1009   Записывает в Range.HandleRange значение Range.Range
1012 Возвращает Range
```

<a id="sym-133694"></a>

## FDataflowTimeSliderController::FDataflowTimeSliderController

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 21 · prototype

```
FDataflowTimeSliderController::FDataflowTimeSliderController(const FTimeSliderArgs & InArgs,TWeakPtr<SDataflowSimulationTimeline> DataflowSimulationTimeline)
```

[Разбор связанной реализации](symbols-0134.md#sym-133663)

<a id="sym-133695"></a>

## FDataflowTimeSliderController::~FDataflowTimeSliderController

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 22 · prototype

```
FDataflowTimeSliderController::~FDataflowTimeSliderController()
```

[Разбор связанной реализации](symbols-0134.md#sym-133664)

<a id="sym-133696"></a>

## FDataflowTimeSliderController::OnPaintTimeSlider

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 25 · prototype

```
int32 FDataflowTimeSliderController::OnPaintTimeSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133665)

Комментарий исходника

```
~ Begin ITimeSliderController Interface
```

<a id="sym-133697"></a>

## FDataflowTimeSliderController::OnPaintViewArea

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 26 · prototype

```
int32 FDataflowTimeSliderController::OnPaintViewArea(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,bool bEnabled,const FPaintViewAreaArgs & Args) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133666)

<a id="sym-133698"></a>

## FDataflowTimeSliderController::OnMouseButtonDown

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 27 · prototype

```
FReply FDataflowTimeSliderController::OnMouseButtonDown(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0134.md#sym-133667)

<a id="sym-133699"></a>

## FDataflowTimeSliderController::OnMouseButtonUp

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 28 · prototype

```
FReply FDataflowTimeSliderController::OnMouseButtonUp(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0134.md#sym-133668)

<a id="sym-133700"></a>

## FDataflowTimeSliderController::OnMouseButtonDoubleClick

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 29 · prototype

```
FReply FDataflowTimeSliderController::OnMouseButtonDoubleClick(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0134.md#sym-133669)

<a id="sym-133701"></a>

## FDataflowTimeSliderController::OnMouseMove

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 30 · prototype

```
FReply FDataflowTimeSliderController::OnMouseMove(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0134.md#sym-133670)

<a id="sym-133702"></a>

## FDataflowTimeSliderController::OnMouseWheel

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 31 · prototype

```
FReply FDataflowTimeSliderController::OnMouseWheel(SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0134.md#sym-133671)

<a id="sym-133703"></a>

## FDataflowTimeSliderController::OnCursorQuery

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 32 · prototype

```
FCursorReply FDataflowTimeSliderController::OnCursorQuery(const SWidget & WidgetOwner,const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133672)

<a id="sym-133704"></a>

## FDataflowTimeSliderController::SetViewRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 33 · prototype

```
void FDataflowTimeSliderController::SetViewRange(double NewRangeMin,double NewRangeMax,EViewRangeInterpolation Interpolation)
```

[Разбор связанной реализации](symbols-0134.md#sym-133673)

<a id="sym-133705"></a>

## FDataflowTimeSliderController::SetClampRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 34 · prototype

```
void FDataflowTimeSliderController::SetClampRange(double NewRangeMin,double NewRangeMax)
```

[Разбор связанной реализации](symbols-0134.md#sym-133674)

<a id="sym-133706"></a>

## FDataflowTimeSliderController::SetPlayRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 35 · prototype

```
void FDataflowTimeSliderController::SetPlayRange(FFrameNumber RangeStart,int32 RangeDuration)
```

[Разбор связанной реализации](symbols-0134.md#sym-133675)

<a id="sym-133707"></a>

## FDataflowTimeSliderController::GetDisplayRate

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 36 · function

```
FFrameRate FDataflowTimeSliderController::GetDisplayRate() const
```

Возвращает результат TimeSliderArgs.DisplayRate.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает TimeSliderArgs.DisplayRate.Get()
```

<a id="sym-133708"></a>

## FDataflowTimeSliderController::GetTickResolution

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 37 · function

```
FFrameRate FDataflowTimeSliderController::GetTickResolution() const
```

Возвращает результат TimeSliderArgs.TickResolution.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает TimeSliderArgs.TickResolution.Get()
```

<a id="sym-133709"></a>

## FDataflowTimeSliderController::GetViewRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 38 · function

```
FAnimatedRange FDataflowTimeSliderController::GetViewRange() const
```

Возвращает результат TimeSliderArgs.ViewRange.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает TimeSliderArgs.ViewRange.Get()
```

<a id="sym-133710"></a>

## FDataflowTimeSliderController::GetClampRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 39 · function

```
FAnimatedRange FDataflowTimeSliderController::GetClampRange() const
```

Возвращает результат TimeSliderArgs.ClampRange.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает TimeSliderArgs.ClampRange.Get()
```

<a id="sym-133711"></a>

## FDataflowTimeSliderController::GetPlayRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 40 · function

```
TRange<FFrameNumber> FDataflowTimeSliderController::GetPlayRange() const
```

AST · строки 40–40

```
40 Возвращает TimeSliderArgs.PlaybackRange.Get(TRange<FFrameNumber>())
```

<a id="sym-133712"></a>

## FDataflowTimeSliderController::GetScrubPosition

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 41 · function

```
FFrameTime FDataflowTimeSliderController::GetScrubPosition() const
```

Возвращает результат TimeSliderArgs.ScrubPosition.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает TimeSliderArgs.ScrubPosition.Get()
```

<a id="sym-133713"></a>

## FDataflowTimeSliderController::SetScrubPosition

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 42 · function

```
void FDataflowTimeSliderController::SetScrubPosition(FFrameTime InTime,bool bEvaluate)
```

Передаёт управление TimeSliderArgs.OnScrubPositionChanged.ExecuteIfBound с аргументами InTime, false, bEvaluate. Сам вызов записан как отдельная инструкция.

AST · строки 42–42

```
42 Вызывает TimeSliderArgs.OnScrubPositionChanged.ExecuteIfBound(InTime, false, bEvaluate)
```

<a id="sym-133714"></a>

## FDataflowTimeSliderController::ClampViewRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 51 · prototype

```
void FDataflowTimeSliderController::ClampViewRange(double & NewRangeMin,double & NewRangeMax)
```

[Разбор связанной реализации](symbols-0134.md#sym-133676)

Комментарий исходника

```
Clamp the given range to the clamp range

@param NewRangeMin		The new lower bound of the range
@param NewRangeMax		The new upper bound of the range
```

<a id="sym-133715"></a>

## FDataflowTimeSliderController::ZoomByDelta

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 59 · prototype

```
bool FDataflowTimeSliderController::ZoomByDelta(float InDelta,float MousePositionFraction=0.5f)
```

[Разбор связанной реализации](symbols-0134.md#sym-133677)

Комментарий исходника

```
Zoom the range by a given delta.

@param InDelta					The total amount to zoom by (+ve = zoom out, -ve = zoom in)
@param MousePositionFraction		Bias to apply to lower/upper extents of the range. (0 = lower, 0.5 = equal, 1 = upper)
```

<a id="sym-133716"></a>

## FDataflowTimeSliderController::PanByDelta

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 66 · prototype

```
void FDataflowTimeSliderController::PanByDelta(float InDelta)
```

[Разбор связанной реализации](symbols-0134.md#sym-133678)

Комментарий исходника

```
Pan the range by a given delta

@param InDelta		The total amount to pan by (+ve = pan forwards in time, -ve = pan backwards in time)
```

<a id="sym-133717"></a>

## FDataflowTimeSliderController::GetFrameTimeFromMouse

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 69 · prototype

```
FFrameTime FDataflowTimeSliderController::GetFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133679)

Комментарий исходника

```
Determine frame time from a mouse position
```

<a id="sym-133718"></a>

## FDataflowTimeSliderController::CommitScrubPosition

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 78 · prototype

```
void FDataflowTimeSliderController::CommitScrubPosition(FFrameTime NewValue,bool bIsScrubbing)
```

[Разбор связанной реализации](symbols-0134.md#sym-133680)

Комментарий исходника

```
Call this method when the user's interaction has changed the scrub position

@param NewValue				Value resulting from the user's interaction
@param bIsScrubbing			True if done via scrubbing, false if just releasing scrubbing
```

<a id="sym-133719"></a>

## FDataflowTimeSliderController::DrawTicks

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 88 · prototype

```
void FDataflowTimeSliderController::DrawTicks(FSlateWindowElementList & OutDrawElements,const TRange<double> & ViewRange,const FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133681)

Комментарий исходника

```
Draw time tick marks

@param OutDrawElements	List to add draw elements to
@param ViewRange			The currently visible time range in seconds
@param RangeToScreen		Time range to screen space converter
@param InArgs			Parameters for drawing the tick lines
```

<a id="sym-133720"></a>

## FDataflowTimeSliderController::DrawSelectionRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 95 · prototype

```
int32 FDataflowTimeSliderController::DrawSelectionRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133682)

Комментарий исходника

```
Draw the selection range.

@return The new layer ID.
```

<a id="sym-133721"></a>

## FDataflowTimeSliderController::DrawPlaybackRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 102 · prototype

```
int32 FDataflowTimeSliderController::DrawPlaybackRange(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FScrubRangeToScreen & RangeToScreen,const FPaintPlaybackRangeArgs & Args) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133683)

Комментарий исходника

```
Draw the playback range.

@return the new layer ID
```

<a id="sym-133722"></a>

## FDataflowTimeSliderController::HitTestRangeStart

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 105 · prototype

```
bool FDataflowTimeSliderController::HitTestRangeStart(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133684)

Комментарий исходника

```
Hit test the lower bound of a range
```

<a id="sym-133723"></a>

## FDataflowTimeSliderController::HitTestRangeEnd

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 108 · prototype

```
bool FDataflowTimeSliderController::HitTestRangeEnd(const FScrubRangeToScreen & RangeToScreen,const TRange<double> & Range,float HitPixel) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133685)

Комментарий исходника

```
Hit test the upper bound of a range
```

<a id="sym-133724"></a>

## FDataflowTimeSliderController::SetPlaybackRangeStart

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 111 · prototype

```
void FDataflowTimeSliderController::SetPlaybackRangeStart(FFrameNumber NewStart)
```

[Разбор связанной реализации](symbols-0134.md#sym-133686)

Комментарий исходника

```
Set the playback range start
```

<a id="sym-133725"></a>

## FDataflowTimeSliderController::SetPlaybackRangeEnd

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 114 · prototype

```
void FDataflowTimeSliderController::SetPlaybackRangeEnd(FFrameNumber NewEnd)
```

[Разбор связанной реализации](symbols-0134.md#sym-133687)

Комментарий исходника

```
Set the playback range end
```

<a id="sym-133726"></a>

## FDataflowTimeSliderController::SetSelectionRangeStart

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 117 · prototype

```
void FDataflowTimeSliderController::SetSelectionRangeStart(FFrameNumber NewStart)
```

[Разбор связанной реализации](symbols-0134.md#sym-133688)

Комментарий исходника

```
Set the selection range start
```

<a id="sym-133727"></a>

## FDataflowTimeSliderController::SetSelectionRangeEnd

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 120 · prototype

```
void FDataflowTimeSliderController::SetSelectionRangeEnd(FFrameNumber NewEnd)
```

[Разбор связанной реализации](symbols-0134.md#sym-133689)

Комментарий исходника

```
Set the selection range end
```

<a id="sym-133728"></a>

## FDataflowTimeSliderController::ComputeFrameTimeFromMouse

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 122 · prototype

```
FFrameTime FDataflowTimeSliderController::ComputeFrameTimeFromMouse(const FGeometry & Geometry,FVector2D ScreenSpacePosition,FScrubRangeToScreen RangeToScreen,bool CheckSnapping=true) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133690)

<a id="sym-133729"></a>

## FDataflowTimeSliderController::GetHitTestScrubberPixelRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 132 · prototype

```
FScrubPixelRange FDataflowTimeSliderController::GetHitTestScrubberPixelRange(FFrameTime ScrubTime,const FScrubRangeToScreen & RangeToScreen) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133691)

<a id="sym-133730"></a>

## FDataflowTimeSliderController::GetScrubberPixelRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 133 · prototype

```
FScrubPixelRange FDataflowTimeSliderController::GetScrubberPixelRange(FFrameTime ScrubTime,const FScrubRangeToScreen & RangeToScreen) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133692)

<a id="sym-133731"></a>

## FDataflowTimeSliderController::GetScrubberPixelRange

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/DataflowTimeSliderController.h, строка 134 · prototype

```
FScrubPixelRange FDataflowTimeSliderController::GetScrubberPixelRange(FFrameTime ScrubTime,FFrameRate Resolution,FFrameRate PlayRate,const FScrubRangeToScreen & RangeToScreen,float DilationPixels=0.f) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133693)

<a id="sym-133732"></a>

## SDataflowSimulationTimeline::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 28 · function

```
void SDataflowSimulationTimeline::Construct(const FArguments & InArgs,const TSharedRef<FDataflowSimulationBinding> & InSimulationBinding)
```

AST · строки 28–340

```
30 Объявляет — TWeakPtr<FDataflowSimulationBinding> WeakSimulationBinding = InSimulationBinding;
31 Записывает в SimulationBinding значение InSimulationBinding
33 Объявляет — const EFrameNumberDisplayFormats DisplayFormat = EFrameNumberDisplayFormats::Frames;
34 Объявляет — const TAttribute<FFrameRate> TickResolution = MakeAttributeLambda([WeakSimulationBinding]() { return FFrameRate(WeakSimulationBinding.Pin()->GetTickResolution(), 1); });
39 Записывает в ViewRange значение MakeAttributeLambda([WeakSimulationBinding]() { return WeakSimulationBinding.IsValid() ? WeakSimulationBinding.Pin()->GetViewRange() : FAnimatedRange(0.0, 0.0); })
41 Объявляет — const TAttribute<FFrameRate> DisplayRate = MakeAttributeLambda([WeakSimulationBinding]() { return WeakSimulationBinding.Pin()->GetFrameRate(); });
46 Записывает в ColumnFillCoefficients[0] значение 0.3f
47 Записывает в ColumnFillCoefficients[1] значение 0.7f
49 Объявляет — TAttribute<float> FillCoefficient_0, FillCoefficient_1;
51 Вызывает FillCoefficient_0.Bind(TAttribute<float>::FGetter::CreateSP(this, &SDataflowSimulationTimeline::GetColumnFillCoefficient, 0))
52 Вызывает FillCoefficient_1.Bind(TAttribute<float>::FGetter::CreateSP(this, &SDataflowSimulationTimeline::GetColumnFillCoefficient, 1))
53 Операция — ;
55 Записывает в NumericTypeInterface значение MakeShareable(new FFrameNumberInterface(DisplayFormat, 0, TickResolution, DisplayRate))
57 Объявляет — FTimeSliderArgs TimeSliderArgs;
59 Записывает в TimeSliderArgs.ScrubPosition значение MakeAttributeLambda([WeakSimulationBinding]() { return WeakSimulationBinding.IsValid() ? WeakSimulationBinding.Pin()->GetScrubPosition() : FFrameTime(0); })
60 Записывает в TimeSliderArgs.ViewRange значение ViewRange
61 Записывает в TimeSliderArgs.PlaybackRange значение MakeAttributeLambda([WeakSimulationBinding]() { return WeakSimulationBinding.IsValid() ? WeakSimulationBinding.Pin()->GetPlaybackRange() : TRange<FFrameNumber>(0, 0); })
62 Записывает в TimeSliderArgs.ClampRange значение MakeAttributeLambda([WeakSimulationBinding]() { return WeakSimulationBinding.IsValid() ? WeakSimulationBinding.Pin()->GetWorkingRange() : FAnimatedRange(0.0, 0.0); })
63 Записывает в TimeSliderArgs.DisplayRate значение DisplayRate
64 Записывает в TimeSliderArgs.TickResolution значение TickResolution
65 Записывает в TimeSliderArgs.OnViewRangeChanged значение FOnViewRangeChanged::CreateSP(&InSimulationBinding.Get(), &FDataflowSimulationBinding::HandleViewRangeChanged)
66 Записывает в TimeSliderArgs.OnClampRangeChanged значение FOnTimeRangeChanged::CreateSP(&InSimulationBinding.Get(), &FDataflowSimulationBinding::HandleWorkingRangeChanged)
67 Записывает в TimeSliderArgs.IsPlaybackRangeLocked значение true
68 Записывает в TimeSliderArgs.PlaybackStatus значение EMovieScenePlayerStatus::Stopped
69 Записывает в TimeSliderArgs.NumericTypeInterface значение NumericTypeInterface
70 Записывает в TimeSliderArgs.OnScrubPositionChanged значение FOnScrubPositionChanged::CreateSP(this, &SDataflowSimulationTimeline::HandleScrubPositionChanged)
71 Записывает в TimeSliderArgs.OnPlaybackRangeChanged значение FOnFrameRangeChanged::CreateSP(this, &SDataflowSimulationTimeline::HandlePlaybackRangeChanged)
74 Записывает в TimeSliderController значение MakeShareable(new FDataflowTimeSliderController(TimeSliderArgs, SharedThis(this)))
76 Объявляет — TSharedRef<FDataflowTimeSliderController> TimeSliderControllerRef = TimeSliderController.ToSharedRef();
79 Объявляет — constexpr bool bMirrorLabels = false;
80 Объявляет — ISequencerWidgetsModule& SequencerWidgets = FModuleManager::Get().LoadModuleChecked<ISequencerWidgetsModule>("SequencerWidgets");
81 Записывает в TimeSlider значение SequencerWidgets.CreateTimeSlider(TimeSliderControllerRef, bMirrorLabels)
84 Объявляет — TSharedRef<ITimeSlider> BottomTimeRange = SequencerWidgets.CreateTimeRange( FTimeRangeArgs( EShowRange::ViewRange | EShowRange::WorkingRange | EShowRange::PlaybackRange, EShowRange::ViewRange | EShowRange::WorkingRange, TimeSliderControllerRef, EVisibility::Visible, NumericTypeInterface.ToSharedRef() ), SequencerWidgets.CreateTimeRangeSlider(TimeSliderControllerRef) );
95 Объявляет — TSharedRef<SScrollBar> ScrollBar = SNew(SScrollBar) .Thickness(FVector2D(5.0f, 5.0f));
98 Вызывает InitTrackNames()
100 Записывает в TracksListView значение SNew(SListView< TSharedPtr<FString> >) .ExternalScrollbar(ScrollBar) .ListItemsSource(&TrackNames) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SDataflowSimulationTimeline::HandleTimelineListViewGenerateRow)
107 Объявляет — static constexpr int32 Column0 = 0, Column1 = 1;
108 Объявляет — static constexpr int32 Row0 = 0, Row1 = 1, Row2 = 2;
110 Объявляет — const FMargin ResizeBarPadding(4.f, 0, 0, 0);
112 Объявляет — auto GetCacheStatusBarColor = [WeakSimulationBinding]() -> FLinearColor { bool bCacheActive = false; if (TSharedPtr<FDataflowSimulationBinding> SimulationBinding = WeakSimulationBinding.Pin()) { bCacheActive = SimulationBinding->IsSimulationLocked(); } return bCacheActive ? FLinearColor(0.0f, 4.0f, 0.0f, 1.0f) : FLinearColor(.50f, .50f, .50f, 1.0f); };
124 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SGridPanel) .FillRow(1, 1.0f) .FillColumn(0, FillCoefficient_0) .FillColumn(1, FillCoefficient_1) + SGridPanel::Slot(Column1, Row0, SGridPanel::Layer(10)) .Padding(ResizeBarPadding) [ SNew(SVerticalBox) + SVerticalBox::Slot() .MinHeight(4) .MaxHeight(4) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) //.BorderBackgroundColor(FLinearColor(.50f, .50f, .50f, 1.0f)) //FLinearColor(0.0f, 4.0f, 0.0f, 1.0f) .BorderBackgroundColor_Lambda(GetCacheStatusBarColor) .Padding(0.f) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor(.50f, .50f, .50f, 1.0f)) .Padding(0.f) .Clipping(EWidgetClipping::ClipToBounds) [ TimeSlider.ToSharedRef() ] ] ] + SGridPanel::Slot(Column1, Row1, SGridPanel::Layer(10)) .Padding(ResizeBarPadding) [ SNew(SDataflowTimelineOverlay, TimeSliderControllerRef) .Visibility(EVisibility::HitTestInvisible) .DisplayScrubPosition(false) .DisplayTickLines(true) .Clipping(EWidgetClipping::ClipToBounds) .PaintPlaybackRangeArgs(FPaintPlaybackRangeArgs(FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_L"), FAppStyle::GetBrush("Sequencer.Timeline.PlayRange_R"), 6.f)) ] // Overlay that draws the scrub position + SGridPanel::Slot(Column1, Row1, SGridPanel::Layer(20)) .Padding(ResizeBarPadding) [ SNew(SDataflowTimelineOverlay, TimeSliderControllerRef) .Visibility(EVisibility::HitTestInvisible) .DisplayScrubPosition(true) .DisplayTickLines(false) .Clipping(EWidgetClipping::ClipToBounds) ] + SGridPanel::Slot(Column1, Row2, SGridPanel::Layer(10)) .Padding(ResizeBarPadding) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)) .Clipping(EWidgetClipping::ClipToBounds) .Padding(0) [ BottomTimeRange ] ] +SGridPanel::Slot(Column0, Row0, SGridPanel::Layer(10)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SSearchBox) .HintText(LOCTEXT("FilterTracksHint", "Filter")) .OnTextChanged_Lambda([this](const FText& FilterText) { const FString& FilterString = FilterText.ToString(); FilteredTracks.Empty(); for (TSharedPtr<FString> TrackName : TrackNames) { if (FilterString.IsEmpty() || TrackName->Contains(FilterString)) { FilteredTracks.Add(TrackName); } } TracksListView->RequestListRefresh(); }) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() .Padding(2.0f, 0.0f, 2.0f, 0.0f) [ SNew(SBox) .MinDesiredWidth(30.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ // Current play time. SNew(SSpinBox<double>) .Style(&FAppStyle::GetWidgetStyle<FSpinBoxStyle>("Sequencer.PlayTimeSpinBox")) .Value_Lambda([this]() -> double { if (SimulationBinding.IsValid()) { return SimulationBinding.Pin()->GetScrubPosition().Value; } return 0.0; }) .OnValueChanged_Lambda( [this](double FrameTime) { if (SimulationBinding.IsValid()) { SimulationBinding.Pin()->SetScrubPosition(FFrameTime::FromDecimal(FrameTime)); } }) .OnValueCommitted_Lambda([this](double FrameTime, ETextCommit::Type) { if (SimulationBinding.IsValid()) { SimulationBinding.Pin()->SetScrubPosition(FFrameTime::FromDecimal(FrameTime)); } }) .MinValue(TOptional<double>()) .MaxValue(TOptional<double>()) .TypeInterface(NumericTypeInterface) .Delta_Lambda([this]() -> double { if (SimulationBinding.IsValid()) { return FFrameRate(SimulationBinding.Pin()->GetTickResolution(), 1).AsDecimal() * SimulationBinding.Pin()->GetFrameRate().AsInterval(); } return 0.0; }) .LinearDeltaSensitivity(25) ] ] ] + SGridPanel::Slot(Column0, Row2, SGridPanel::Layer(10)) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SDataflowTransportControl, InSimulationBinding) ] + SGridPanel::Slot(Column0, Row1, SGridPanel::Layer(5)) .ColumnSpan(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SScrollBorder, TracksListView.ToSharedRef()) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(FillCoefficient_0) [ SNew(SBox) [ TracksListView.ToSharedRef() ] ] + SHorizontalBox::Slot() .FillWidth(FillCoefficient_1) [ SNew(SBox) .Padding(ResizeBarPadding) .Clipping(EWidgetClipping::ClipToBounds) ] ] ] ] + SOverlay::Slot() .HAlign(HAlign_Right) [ ScrollBar ] ] ] ] + SOverlay::Slot() [ // track area virtual splitter overlay SNew(SDataflowSplitterOverlay) .Style(FAppStyle::Get(), "AnimTimeline.Outliner.Splitter") .Visibility(EVisibility::SelfHitTestInvisible) + SSplitter::Slot() .Value(FillCoefficient_0) .OnSlotResized(SSplitter::FOnSlotResized::CreateSP(this, &SDataflowSimulationTimeline::OnColumnFillCoefficientChanged, 0)) [ SNew(SSpacer) ] + SSplitter::Slot() .Value(FillCoefficient_1) .OnSlotResized(SSplitter::FOnSlotResized::CreateSP(this, &SDataflowSimulationTimeline::OnColumnFillCoefficientChanged, 1)) [ SNew(SSpacer) ] ] ]
```

<a id="sym-133733"></a>

## SDataflowSimulationTimeline::Construct::__anon29bdf4610102

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 35 · function

```
SDataflowSimulationTimeline::Construct::__anon29bdf4610102()
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [WeakSimulationBinding]
36 Возвращает FFrameRate(WeakSimulationBinding.Pin()->GetTickResolution(), 1)
```

<a id="sym-133734"></a>

## SDataflowSimulationTimeline::Construct::__anon29bdf4610202

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 39 · function

```
SDataflowSimulationTimeline::Construct::__anon29bdf4610202()
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — [WeakSimulationBinding]
39 Возвращает WeakSimulationBinding.IsValid() ? WeakSimulationBinding.Pin()->GetViewRange() : FAnimatedRange(0.0, 0.0)
```

<a id="sym-133735"></a>

## SDataflowSimulationTimeline::Construct::__anon29bdf4610302

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 42 · function

```
SDataflowSimulationTimeline::Construct::__anon29bdf4610302()
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [WeakSimulationBinding]
43 Возвращает WeakSimulationBinding.Pin()->GetFrameRate()
```

<a id="sym-133736"></a>

## SDataflowSimulationTimeline::Construct::__anon29bdf4610402

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 59 · function

```
SDataflowSimulationTimeline::Construct::__anon29bdf4610402()
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [WeakSimulationBinding]
59 Возвращает WeakSimulationBinding.IsValid() ? WeakSimulationBinding.Pin()->GetScrubPosition() : FFrameTime(0)
```

<a id="sym-133737"></a>

## SDataflowSimulationTimeline::Construct::__anon29bdf4610502

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 61 · function

```
SDataflowSimulationTimeline::Construct::__anon29bdf4610502()
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [WeakSimulationBinding]
61 Возвращает WeakSimulationBinding.IsValid() ? WeakSimulationBinding.Pin()->GetPlaybackRange() : TRange<FFrameNumber>(0, 0)
```

<a id="sym-133738"></a>

## SDataflowSimulationTimeline::Construct::__anon29bdf4610602

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 62 · function

```
SDataflowSimulationTimeline::Construct::__anon29bdf4610602()
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [WeakSimulationBinding]
62 Возвращает WeakSimulationBinding.IsValid() ? WeakSimulationBinding.Pin()->GetWorkingRange() : FAnimatedRange(0.0, 0.0)
```

<a id="sym-133739"></a>

## SDataflowSimulationTimeline::Construct::__anon29bdf4610702

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 113 · function

```
FLinearColor SDataflowSimulationTimeline::Construct::__anon29bdf4610702()
```

Лямбда AST · строки 113–122

```
112 Захват лямбды — [WeakSimulationBinding]
114 Объявляет — bool bCacheActive = false;
115 Если (TSharedPtr<FDataflowSimulationBinding> SimulationBinding = WeakSimulationBinding.Pin())
117   Записывает в bCacheActive значение SimulationBinding->IsSimulationLocked()
119 Возвращает bCacheActive ? FLinearColor(0.0f, 4.0f, 0.0f, 1.0f) : FLinearColor(.50f, .50f, .50f, 1.0f)
```

<a id="sym-133740"></a>

## SDataflowSimulationTimeline::Construct::__anon29bdf4610802

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 204 · function

```
SDataflowSimulationTimeline::Construct::__anon29bdf4610802(const FText& FilterText)
```

Лямбда AST · строки 204–216

```
203 Захват лямбды — [this]
205 Объявляет — const FString& FilterString = FilterText.ToString();
206 Вызывает FilteredTracks.Empty()
208 Перебор — for (TSharedPtr<FString> TrackName : TrackNames)
210   Если (FilterString.IsEmpty() || TrackName->Contains(FilterString))
212     Вызывает FilteredTracks.Add(TrackName)
215 Вызывает TracksListView->RequestListRefresh()
```

<a id="sym-133741"></a>

## SDataflowSimulationTimeline::Construct::__anon29bdf4610902

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 233 · function

```
double SDataflowSimulationTimeline::Construct::__anon29bdf4610902()
```

Лямбда AST · строки 233–239

```
232 Захват лямбды — [this]
234 Если (SimulationBinding.IsValid())
236   Возвращает SimulationBinding.Pin()->GetScrubPosition().Value
238 Возвращает 0.0
```

<a id="sym-133742"></a>

## SDataflowSimulationTimeline::Construct::__anon29bdf4610a02

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 241 · function

```
SDataflowSimulationTimeline::Construct::__anon29bdf4610a02(double FrameTime)
```

Лямбда AST · строки 241–246

```
240 Захват лямбды — [this]
242 Если (SimulationBinding.IsValid())
244   Вызывает SimulationBinding.Pin()->SetScrubPosition(FFrameTime::FromDecimal(FrameTime))
```

<a id="sym-133743"></a>

## SDataflowSimulationTimeline::Construct::__anon29bdf4610b02

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 248 · function

```
SDataflowSimulationTimeline::Construct::__anon29bdf4610b02(double FrameTime, ETextCommit::Type)
```

Лямбда AST · строки 248–253

```
247 Захват лямбды — [this]
249 Если (SimulationBinding.IsValid())
251   Вызывает SimulationBinding.Pin()->SetScrubPosition(FFrameTime::FromDecimal(FrameTime))
```

<a id="sym-133744"></a>

## SDataflowSimulationTimeline::Construct::__anon29bdf4610c02

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 258 · function

```
double SDataflowSimulationTimeline::Construct::__anon29bdf4610c02()
```

Лямбда AST · строки 258–264

```
257 Захват лямбды — [this]
259 Если (SimulationBinding.IsValid())
261   Возвращает FFrameRate(SimulationBinding.Pin()->GetTickResolution(), 1).AsDecimal() * SimulationBinding.Pin()->GetFrameRate().AsInterval()
263 Возвращает 0.0
```

<a id="sym-133745"></a>

## SDataflowSimulationTimeline::HandleScrubPositionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 342 · function

```
void SDataflowSimulationTimeline::HandleScrubPositionChanged(FFrameTime NewScrubPosition,bool bIsScrubbing,bool bEvaluate) const
```

AST · строки 342–348

```
344 Если (const TSharedPtr<FDataflowSimulationBinding> SharedBinding = SimulationBinding.Pin())
346   Вызывает SharedBinding->SetScrubPosition(NewScrubPosition)
```

<a id="sym-133746"></a>

## SDataflowSimulationTimeline::HandlePlaybackRangeChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 350 · function

```
void SDataflowSimulationTimeline::HandlePlaybackRangeChanged(TRange<FFrameNumber> NewRange)
```

AST · строки 350–356

```
352 Если (const TSharedPtr<FDataflowSimulationBinding> SharedBinding = SimulationBinding.Pin())
354   Вызывает SharedBinding->SetPlaybackRange(NewRange)
```

<a id="sym-133747"></a>

## SDataflowSimulationTimeline::InitTrackNames

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 358 · function

```
void SDataflowSimulationTimeline::InitTrackNames()
```

AST · строки 358–371

```
360 Вызывает TrackNames.Empty()
361 Если (const TSharedPtr<FDataflowSimulationBinding> SharedBinding = SimulationBinding.Pin())
363   Объявляет — TArray<FString> CacheNames;
364   Вызывает SharedBinding->FillCacheNames(CacheNames)
366   Перебор — for(const FString& CacheName : CacheNames)
368     Вызывает TrackNames.Add(MakeShareable(new FString(CacheName)))
```

<a id="sym-133748"></a>

## SDataflowSimulationTimeline::OnColumnFillCoefficientChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 373 · function

```
void SDataflowSimulationTimeline::OnColumnFillCoefficientChanged(float FillCoefficient,int32 ColumnIndex)
```

AST · строки 373–376

```
375 Записывает в ColumnFillCoefficients[ColumnIndex] значение FillCoefficient
```

<a id="sym-133749"></a>

## SDataflowSimulationTimeline::HandleTimelineListViewGenerateRow

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 378 · function

```
TSharedRef<ITableRow> SDataflowSimulationTimeline::HandleTimelineListViewGenerateRow(TSharedPtr<FString> Text,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 378–389

```
380 Возвращает SNew(STableRow<TSharedPtr<FString> >, OwnerTable) [ SNew(SBox) [ SNew(STextBlock) .Margin(FMargin{10,5}) .Text(FText::FromString(*Text)) ] ]
```

<a id="sym-133750"></a>

## ComputeGridSpacing

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 392 · function

```
bool ComputeGridSpacing(const FFrameRate & InFrameRate,float PixelsPerSecond,double & OutMajorInterval,int32 & OutMinorDivisions,float MinTickPx,float DesiredMajorTickPx)
```

AST · строки 392–473

```
395 Объявляет — const bool bResult = InFrameRate.ComputeGridSpacing(PixelsPerSecond, OutMajorInterval, OutMinorDivisions, MinTickPx, DesiredMajorTickPx);
396 Если (!bResult || OutMajorInterval == 1.0)
398   Если (PixelsPerSecond <= 0.f)
400     Возвращает false
403   Объявляет — const int32 RoundedFPS = static_cast<int32>(FMath::RoundToInt(InFrameRate.AsDecimal()));
405   Если (RoundedFPS > 0)
408     Объявляет — TArray<int32, TInlineAllocator<10>> CommonBases;
412     Объявляет — const int32 Denominators[] = { 2, 3, 5 };
414     Объявляет — int32 LowestBase = RoundedFPS;
415     Цикл — for (;;)
417       Вызывает CommonBases.Add(LowestBase)
419       Если (LowestBase % 2 == 0)
419         Записывает в LowestBase значение LowestBase / 2
420       Иначе
420         Если (LowestBase % 3 == 0)
420           Записывает в LowestBase значение LowestBase / 3
421         Иначе
421           Если (LowestBase % 5 == 0)
421             Записывает в LowestBase значение LowestBase / 5
422           Иначе
424             Объявляет — int32 LowestResult = LowestBase;
425             Перебор — for (int32 Denominator : Denominators)
427               Объявляет — int32 Result = LowestBase / Denominator;
428               Если (Result > 0 && Result < LowestResult)
430                 Записывает в LowestResult значение Result
434             Если (LowestResult < LowestBase)
436               Записывает в LowestBase значение LowestResult
438             Иначе
440               Выходит из ближайшего цикла или switch — break;
446     Вызывает Algo::Reverse(CommonBases)
448     Объявляет — const int32 Scale = static_cast<int32>(FMath::CeilToInt(DesiredMajorTickPx / PixelsPerSecond * InFrameRate.AsDecimal()));
449     Объявляет — const int32 BaseIndex = FMath::Min(Algo::LowerBound(CommonBases, Scale), CommonBases.Num() - 1);
450     Объявляет — const int32 Base = CommonBases[BaseIndex];
452     Объявляет — const int32 MajorIntervalFrames = FMath::CeilToInt((float)Scale / static_cast<float>(Base)) * Base;
453     Записывает в OutMajorInterval значение MajorIntervalFrames * InFrameRate.AsInterval()
456     Записывает в OutMinorDivisions значение 0
457     Цикл — for (int32 DivIndex = 0; DivIndex < BaseIndex; ++DivIndex)
459       Если (Base % CommonBases[DivIndex] == 0)
461         Объявляет — const int32 MinorDivisions = MajorIntervalFrames / CommonBases[DivIndex];
462         Если (OutMajorInterval / MinorDivisions * PixelsPerSecond >= MinTickPx)
464           Записывает в OutMinorDivisions значение MinorDivisions
465           Выходит из ближайшего цикла или switch — break;
472 Возвращает OutMajorInterval != 0
```

<a id="sym-133751"></a>

## SDataflowSimulationTimeline::GetGridMetrics

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.cpp, строка 475 · function

```
bool SDataflowSimulationTimeline::GetGridMetrics(float PhysicalWidth,double & OutMajorInterval,int32 & OutMinorDivisions) const
```

AST · строки 475–502

```
477 Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 8);
478 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
480 Объявляет — const FFrameRate DisplayRate = SimulationBinding.Pin()->GetFrameRate();
481 Объявляет — const double BiggestTime = ViewRange.Get().GetUpperBoundValue();
482 Объявляет — const FString TickString = NumericTypeInterface->ToString((BiggestTime * DisplayRate).FrameNumber.Value);
483 Объявляет — const FVector2D MaxTextSize = FontMeasureService->Measure(TickString, SmallLayoutFont);
485 Объявляет — constexpr float MajorTickMultiplier = 2.f;
487 Объявляет — const float MinTickPx = static_cast<float>(MaxTextSize.X) + 5.f;
488 Объявляет — const float DesiredMajorTickPx = static_cast<float>(MaxTextSize.X) * MajorTickMultiplier;
490 Если (PhysicalWidth > 0 && DisplayRate.AsDecimal() > 0)
492   Возвращает ComputeGridSpacing( DisplayRate, static_cast<float>(PhysicalWidth / ViewRange.Get().Size<double>()), OutMajorInterval, OutMinorDivisions, MinTickPx, DesiredMajorTickPx)
501 Возвращает false
```

<a id="sym-133752"></a>

## SDataflowSimulationTimeline::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.h, строка 20 · function

```
SDataflowSimulationTimeline::SLATE_BEGIN_ARGS(SDataflowSimulationTimeline)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-133753"></a>

## SDataflowSimulationTimeline::SLATE_END_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.h, строка 21 · prototype

```
SDataflowSimulationTimeline::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-133754"></a>

## SDataflowSimulationTimeline::GetNumericTypeInterface

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.h, строка 26 · function

```
TSharedRef<INumericTypeInterface<double>> SDataflowSimulationTimeline::GetNumericTypeInterface() const
```

Возвращает результат NumericTypeInterface.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает NumericTypeInterface.ToSharedRef()
```

<a id="sym-133755"></a>

## SDataflowSimulationTimeline::GetGridMetrics

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.h, строка 29 · prototype

```
bool SDataflowSimulationTimeline::GetGridMetrics(float PhysicalWidth,double & OutMajorInterval,int32 & OutMinorDivisions) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133751)

Комментарий исходника

```
Compute a major grid interval and number of minor divisions to display
```

<a id="sym-133756"></a>

## SDataflowSimulationTimeline::HandleScrubPositionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.h, строка 33 · prototype

```
void SDataflowSimulationTimeline::HandleScrubPositionChanged(FFrameTime NewScrubPosition,bool bIsScrubbing,bool bEvaluate) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133745)

Комментарий исходника

```
Handle any changes to the scrub position
```

<a id="sym-133757"></a>

## SDataflowSimulationTimeline::HandlePlaybackRangeChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.h, строка 35 · prototype

```
void SDataflowSimulationTimeline::HandlePlaybackRangeChanged(TRange<FFrameNumber> NewRange)
```

[Разбор связанной реализации](symbols-0134.md#sym-133746)

<a id="sym-133758"></a>

## SDataflowSimulationTimeline::InitTrackNames

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.h, строка 38 · prototype

```
void SDataflowSimulationTimeline::InitTrackNames()
```

[Разбор связанной реализации](symbols-0134.md#sym-133747)

Комментарий исходника

```
Init track names from the simulation binding
```

<a id="sym-133759"></a>

## SDataflowSimulationTimeline::GetColumnFillCoefficient

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.h, строка 41 · function

```
float SDataflowSimulationTimeline::GetColumnFillCoefficient(int32 ColumnIndex) const
```

Возвращает результат индексирования ColumnFillCoefficients значением ColumnIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ColumnFillCoefficients.

AST · строки 41–44

```
43 Возвращает ColumnFillCoefficients[ColumnIndex]
```

<a id="sym-133760"></a>

## SDataflowSimulationTimeline::OnColumnFillCoefficientChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.h, строка 46 · prototype

```
void SDataflowSimulationTimeline::OnColumnFillCoefficientChanged(float FillCoefficient,int32 ColumnIndex)
```

[Разбор связанной реализации](symbols-0134.md#sym-133748)

Комментарий исходника

```
callback when the column coefficient is changing
```

<a id="sym-133761"></a>

## SDataflowSimulationTimeline::HandleTimelineListViewGenerateRow

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSimulationTimeline.h, строка 49 · prototype

```
TSharedRef<ITableRow> SDataflowSimulationTimeline::HandleTimelineListViewGenerateRow(TSharedPtr<FString> Text,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0134.md#sym-133749)

Комментарий исходника

```
Add a track row in the list viiew
```

<a id="sym-133762"></a>

## SDataflowSplitterOverlay::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSplitterOverlay.cpp, строка 22 · function

```
void SDataflowSplitterOverlay::Construct(const FArguments & InArgs)
```

AST · строки 22–42

```
24 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
26 Записывает в SplitterWidget значение SArgumentNew(InArgs, SSplitter)
27 Вызывает SplitterWidget->SetVisibility(EVisibility::HitTestInvisible)
28 Операция — AddSlot() [ SplitterWidget.ToSharedRef() ]
33 Цикл — for (int32 Index = 0; Index < SplitterWidget->GetChildren()->Num() - 1; ++Index)
35   Операция — AddSlot() .Padding(TAttribute<FMargin>::Create(TAttribute<FMargin>::FGetter::CreateSP(this, &SDataflowSplitterOverlay::GetSplitterHandlePadding, Index))) [ SNew(SBox) .Visibility(EVisibility::Visible) ]
```

<a id="sym-133763"></a>

## SDataflowSplitterOverlay::OnArrangeChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSplitterOverlay.cpp, строка 44 · function

```
void SDataflowSplitterOverlay::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 44–77

```
46 Объявляет — FArrangedChildren SplitterChildren(ArrangedChildren.GetFilter());
47 Вызывает SplitterWidget->ArrangeChildren(AllottedGeometry, SplitterChildren)
49 Вызывает SlotPadding.Reset()
51 Цикл — for (int32 Index = 0; Index < SplitterChildren.Num() - 1; ++Index)
53   Объявляет — const FGeometry& ThisGeometry = SplitterChildren[Index].Geometry;
54   Объявляет — const FGeometry& NextGeometry = SplitterChildren[Index + 1].Geometry;
56   Если (SplitterWidget->GetOrientation() == EOrientation::Orient_Horizontal)
58     Вызывает SlotPadding.Add(FMargin( ThisGeometry.Position.X + static_cast<float>(ThisGeometry.GetLocalSize().X), 0, static_cast<float>(AllottedGeometry.Size.X) - NextGeometry.Position.X, 0) )
65   Иначе
67     Вызывает SlotPadding.Add(FMargin( 0, ThisGeometry.Position.Y + static_cast<float>(ThisGeometry.GetLocalSize().Y), 0, static_cast<float>(AllottedGeometry.Size.Y) - NextGeometry.Position.Y) )
76 Вызывает SOverlay::OnArrangeChildren(AllottedGeometry, ArrangedChildren)
```

<a id="sym-133764"></a>

## SDataflowSplitterOverlay::GetSplitterHandlePadding

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSplitterOverlay.cpp, строка 79 · function

```
FMargin SDataflowSplitterOverlay::GetSplitterHandlePadding(int32 Index) const
```

AST · строки 79–87

```
81 Если (SlotPadding.IsValidIndex(Index))
83   Возвращает SlotPadding[Index]
86 Возвращает 0.f
```

<a id="sym-133765"></a>

## SDataflowSplitterOverlay::OnCursorQuery

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSplitterOverlay.cpp, строка 89 · function

```
FCursorReply SDataflowSplitterOverlay::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат SplitterWidget->OnCursorQuery с аргументами MyGeometry, CursorEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает SplitterWidget->OnCursorQuery(MyGeometry, CursorEvent)
```

<a id="sym-133766"></a>

## SDataflowSplitterOverlay::OnMouseButtonDown

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSplitterOverlay.cpp, строка 94 · function

```
FReply SDataflowSplitterOverlay::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 94–104

```
96 Объявляет — FReply Reply = SplitterWidget->OnMouseButtonDown(MyGeometry, MouseEvent);
97 Если (Reply.GetMouseCaptor().IsValid())
100   Вызывает Reply.CaptureMouse( SharedThis(this) )
101   Вызывает SetVisibility(EVisibility::Visible)
103 Возвращает Reply
```

<a id="sym-133767"></a>

## SDataflowSplitterOverlay::OnMouseCaptureLost

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSplitterOverlay.cpp, строка 106 · function

```
void SDataflowSplitterOverlay::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 106–110

```
108 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
109 Вызывает SOverlay::OnMouseCaptureLost(CaptureLostEvent)
```

<a id="sym-133768"></a>

## SDataflowSplitterOverlay::OnMouseButtonUp

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSplitterOverlay.cpp, строка 112 · function

```
FReply SDataflowSplitterOverlay::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 112–120

```
114 Объявляет — FReply Reply = SplitterWidget->OnMouseButtonUp(MyGeometry, MouseEvent);
115 Если (Reply.ShouldReleaseMouse())
117   Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
119 Возвращает Reply
```

<a id="sym-133769"></a>

## SDataflowSplitterOverlay::OnMouseMove

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSplitterOverlay.cpp, строка 122 · function

```
FReply SDataflowSplitterOverlay::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат SplitterWidget->OnMouseMove с аргументами MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает SplitterWidget->OnMouseMove(MyGeometry, MouseEvent)
```

<a id="sym-133770"></a>

## SDataflowSplitterOverlay::OnMouseLeave

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSplitterOverlay.cpp, строка 127 · function

```
void SDataflowSplitterOverlay::OnMouseLeave(const FPointerEvent & MouseEvent)
```

Возвращает результат SplitterWidget->OnMouseLeave с аргументами MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает SplitterWidget->OnMouseLeave(MouseEvent)
```

<a id="sym-133771"></a>

## SDataflowSplitterOverlay::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSplitterOverlay.h, строка 25 · prototype

```
void SDataflowSplitterOverlay::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0134.md#sym-133762)

<a id="sym-133772"></a>

## SDataflowSplitterOverlay::OnArrangeChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSplitterOverlay.h, строка 28 · prototype

```
void SDataflowSplitterOverlay::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133763)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-133773"></a>

## SDataflowSplitterOverlay::OnCursorQuery

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSplitterOverlay.h, строка 29 · prototype

```
FCursorReply SDataflowSplitterOverlay::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133765)

<a id="sym-133774"></a>

## SDataflowSplitterOverlay::OnMouseButtonDown

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSplitterOverlay.h, строка 30 · prototype

```
FReply SDataflowSplitterOverlay::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0134.md#sym-133766)

<a id="sym-133775"></a>

## SDataflowSplitterOverlay::OnMouseCaptureLost

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSplitterOverlay.h, строка 31 · prototype

```
void SDataflowSplitterOverlay::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-0134.md#sym-133767)

<a id="sym-133776"></a>

## SDataflowSplitterOverlay::OnMouseButtonUp

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSplitterOverlay.h, строка 32 · prototype

```
FReply SDataflowSplitterOverlay::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0134.md#sym-133768)

<a id="sym-133777"></a>

## SDataflowSplitterOverlay::OnMouseMove

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSplitterOverlay.h, строка 33 · prototype

```
FReply SDataflowSplitterOverlay::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0134.md#sym-133769)

<a id="sym-133778"></a>

## SDataflowSplitterOverlay::OnMouseLeave

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSplitterOverlay.h, строка 34 · prototype

```
void SDataflowSplitterOverlay::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0134.md#sym-133770)

<a id="sym-133779"></a>

## SDataflowSplitterOverlay::GetSplitterHandlePadding

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowSplitterOverlay.h, строка 39 · prototype

```
FMargin SDataflowSplitterOverlay::GetSplitterHandlePadding(int32 Index) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133764)

Комментарий исходника

```
Get the padding in between several tracks
```

<a id="sym-133780"></a>

## SDataflowTimelineOverlay::OnPaint

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTimelineOverlay.cpp, строка 6 · function

```
int32 SDataflowTimelineOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & CullingRect,FSlateWindowElementList & DrawElements,int32 LayerId,const FWidgetStyle & WidgetStyle,bool bParentEnabled) const
```

AST · строки 6–24

```
9 Объявляет — FPaintViewAreaArgs PaintArgs;
10 Записывает в PaintArgs.bDisplayTickLines значение bDisplayTickLines.Get()
11 Записывает в PaintArgs.bDisplayScrubPosition значение bDisplayScrubPosition.Get()
13 Если (PaintPlaybackRangeArgs.IsSet())
15   Записывает в PaintArgs.PlaybackRangeArgs значение PaintPlaybackRangeArgs.Get()
18 Если (TimeSliderController)
20   Вызывает TimeSliderController->OnPaintViewArea(AllottedGeometry, CullingRect, DrawElements, LayerId, ShouldBeEnabled(bParentEnabled), PaintArgs)
23 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, CullingRect, DrawElements, LayerId, WidgetStyle, bParentEnabled)
```

<a id="sym-133781"></a>

## SDataflowTimelineOverlay::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTimelineOverlay.h, строка 23 · function

```
SDataflowTimelineOverlay::SLATE_BEGIN_ARGS(SDataflowTimelineOverlay)
```

AST · строки 23–26

```
24 Инициализирует — : _DisplayTickLines(true) , _DisplayScrubPosition(false)
26 Пустое тело функции.
```

<a id="sym-133782"></a>

## SDataflowTimelineOverlay::SLATE_ATTRIBUTE

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTimelineOverlay.h, строка 28 · function

```
SDataflowTimelineOverlay::SLATE_ATTRIBUTE(bool,DisplayTickLines)
```

Границы Ctags · строки 28–40

```
36 Записывает в bDisplayScrubPosition значение InArgs._DisplayScrubPosition
37 Записывает в bDisplayTickLines значение InArgs._DisplayTickLines
38 Записывает в PaintPlaybackRangeArgs значение InArgs._PaintPlaybackRangeArgs
39 Записывает в TimeSliderController значение InTimeSliderController
```

<a id="sym-133783"></a>

## SDataflowTimelineOverlay::OnPaint

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTimelineOverlay.h, строка 44 · prototype

```
int32 SDataflowTimelineOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133780)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-133784"></a>

## SDataflowTransportControl::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.cpp, строка 20 · function

```
void SDataflowTransportControl::Construct(const FArguments & InArgs,const TSharedRef<FDataflowSimulationBinding> & InBindingAsset)
```

AST · строки 20–61

```
22 Записывает в SimulationBinding значение InBindingAsset
25 Объявляет — TArray<FTransportControlWidget> TransportControlWidgets;
26 Перебор — for (const ETransportControlWidgetType Type : TEnumRange<ETransportControlWidgetType>())
28   Если ((Type != ETransportControlWidgetType::Custom) && (Type != ETransportControlWidgetType::Loop))
30     Вызывает TransportControlWidgets.Add(FTransportControlWidget(Type))
33 Объявляет — const FTransportControlWidget PreviewModeWidget(FOnMakeTransportWidget::CreateSP(this, &SDataflowTransportControl::OnCreateModeButton));
34 Вызывает TransportControlWidgets.Add(PreviewModeWidget)
36 Объявляет — FTransportControlArgs TransportControlArgs;
37 Записывает в TransportControlArgs.OnForwardPlay значение FOnClicked::CreateSP(this, &SDataflowTransportControl::OnForwardPlay)
38 Записывает в TransportControlArgs.OnBackwardPlay значение FOnClicked::CreateSP(this, &SDataflowTransportControl::OnBackwardPlay)
39 Записывает в TransportControlArgs.OnForwardStep значение FOnClicked::CreateSP(this, &SDataflowTransportControl::OnForwardStep)
40 Записывает в TransportControlArgs.OnBackwardStep значение FOnClicked::CreateSP(this, &SDataflowTransportControl::OnBackwardStep)
41 Записывает в TransportControlArgs.OnForwardEnd значение FOnClicked::CreateSP(this, &SDataflowTransportControl::OnForwardEnd)
42 Записывает в TransportControlArgs.OnBackwardEnd значение FOnClicked::CreateSP(this, &SDataflowTransportControl::OnBackwardEnd)
43 Записывает в TransportControlArgs.OnRecord значение FOnClicked::CreateSP(this, &SDataflowTransportControl::OnRecord)
44 Записывает в TransportControlArgs.OnTickPlayback значение FOnTickPlayback::CreateSP(this, &SDataflowTransportControl::OnTickPlayback)
45 Записывает в TransportControlArgs.OnGetPlaybackMode значение FOnGetPlaybackMode::CreateSP(this, &SDataflowTransportControl::GetPlaybackMode)
46 Записывает в TransportControlArgs.WidgetsToCreate значение TransportControlWidgets
48 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
50 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
51 Операция — ChildSlot [ SAssignNew(HorizontalBox, SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .FillWidth(1.0) [ EditorWidgetsModule.CreateTransportControl(TransportControlArgs) ] ]
```

<a id="sym-133785"></a>

## SDataflowTransportControl::OnForwardStep

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.cpp, строка 63 · function

```
FReply SDataflowTransportControl::OnForwardStep()
```

AST · строки 63–70

```
65 Если (const TSharedPtr<FDataflowSimulationBinding> SharedBinding = SimulationBinding.Pin())
67   Вызывает SharedBinding->SetScrubTime(SharedBinding->GetScrubTime() + SharedBinding->GetDeltaTime())
69 Возвращает FReply::Handled()
```

<a id="sym-133786"></a>

## SDataflowTransportControl::OnForwardEnd

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.cpp, строка 72 · function

```
FReply SDataflowTransportControl::OnForwardEnd()
```

AST · строки 72–79

```
74 Если (const TSharedPtr<FDataflowSimulationBinding> SharedBinding = SimulationBinding.Pin())
76   Вызывает SharedBinding->SetScrubTime(SharedBinding->GetSequenceLength())
78 Возвращает FReply::Handled()
```

<a id="sym-133787"></a>

## SDataflowTransportControl::OnBackwardStep

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.cpp, строка 81 · function

```
FReply SDataflowTransportControl::OnBackwardStep()
```

AST · строки 81–88

```
83 Если (const TSharedPtr<FDataflowSimulationBinding> SharedBinding = SimulationBinding.Pin())
85   Вызывает SharedBinding->SetScrubTime(SharedBinding->GetScrubTime() - SharedBinding->GetDeltaTime())
87 Возвращает FReply::Handled()
```

<a id="sym-133788"></a>

## SDataflowTransportControl::OnBackwardEnd

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.cpp, строка 90 · function

```
FReply SDataflowTransportControl::OnBackwardEnd()
```

AST · строки 90–97

```
92 Если (const TSharedPtr<FDataflowSimulationBinding> SharedBinding = SimulationBinding.Pin())
94   Вызывает SharedBinding->SetScrubTime(0)
96 Возвращает FReply::Handled()
```

<a id="sym-133789"></a>

## SDataflowTransportControl::OnForwardPlay

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.cpp, строка 99 · function

```
FReply SDataflowTransportControl::OnForwardPlay()
```

AST · строки 99–110

```
101 Если (PlaybackMode == EPlaybackMode::PlayingForward)
103   Записывает в PlaybackMode значение EPlaybackMode::Stopped
105 Иначе
107   Записывает в PlaybackMode значение EPlaybackMode::PlayingForward
109 Возвращает FReply::Handled()
```

<a id="sym-133790"></a>

## SDataflowTransportControl::OnBackwardPlay

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.cpp, строка 112 · function

```
FReply SDataflowTransportControl::OnBackwardPlay()
```

AST · строки 112–124

```
114 Если (PlaybackMode == EPlaybackMode::PlayingReverse)
116   Записывает в PlaybackMode значение EPlaybackMode::Stopped
118 Иначе
120   Записывает в PlaybackMode значение EPlaybackMode::PlayingReverse
123 Возвращает FReply::Handled()
```

<a id="sym-133791"></a>

## SDataflowTransportControl::OnPlaybackMode

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.cpp, строка 126 · function

```
FReply SDataflowTransportControl::OnPlaybackMode()
```

AST · строки 126–142

```
128 Если (PreviewMode == EPreviewMode::Default)
130   Записывает в PreviewMode значение EPreviewMode::Looping
132 Иначе
132   Если (PreviewMode == EPreviewMode::Looping)
134     Записывает в PreviewMode значение EPreviewMode::PingPong
136   Иначе
138     Записывает в PreviewMode значение EPreviewMode::Default
141 Возвращает FReply::Handled()
```

<a id="sym-133792"></a>

## SDataflowTransportControl::OnTickPlayback

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.cpp, строка 144 · function

```
void SDataflowTransportControl::OnTickPlayback(double InCurrentTime,float InDeltaTime)
```

AST · строки 144–173

```
146 Если (const TSharedPtr<FDataflowSimulationBinding> SharedBinding = SimulationBinding.Pin())
148   Объявляет — const float SequenceLength = SharedBinding->GetSequenceLength();
149   Объявляет — const float ScrubTime = (PlaybackMode == EPlaybackMode::PlayingForward) ? SharedBinding->GetScrubTime() + InDeltaTime : SharedBinding->GetScrubTime() - InDeltaTime;
152   Если (PreviewMode == EPreviewMode::Looping)
154     Вызывает SharedBinding->SetScrubTime(ScrubTime - SequenceLength * FMath::Floor(ScrubTime / SequenceLength))
156   Иначе
158     Если (PreviewMode == EPreviewMode::PingPong)
160       Если ((PlaybackMode == EPlaybackMode::PlayingForward) && (ScrubTime >= SequenceLength))
162         Записывает в PlaybackMode значение EPlaybackMode::PlayingReverse
165       Если ((PlaybackMode == EPlaybackMode::PlayingReverse) && (ScrubTime <= 0))
167         Записывает в PlaybackMode значение EPlaybackMode::PlayingForward
170     Вызывает SharedBinding->SetScrubTime(FMath::Clamp(ScrubTime, 0.f, SequenceLength))
```

<a id="sym-133793"></a>

## SDataflowTransportControl::OnRecord

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.cpp, строка 175 · function

```
FReply SDataflowTransportControl::OnRecord()
```

AST · строки 175–184

```
177 Если (const TSharedPtr<FDataflowSimulationBinding> SharedBinding = SimulationBinding.Pin())
179   Вызывает SharedBinding->ResetSimulationScene()
181   Вызывает SharedBinding->RecordSimulationCache()
183 Возвращает FReply::Handled()
```

<a id="sym-133794"></a>

## SDataflowTransportControl::OnCreateResetButton

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.cpp, строка 186 · function

```
TSharedRef<SWidget> SDataflowTransportControl::OnCreateResetButton()
```

AST · строки 186–217

```
188 Если (const TSharedPtr<FDataflowSimulationBinding> SharedBinding = SimulationBinding.Pin())
190   Записывает в ResetSimulationButton значение SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Animation.PlayControlsButton") .ToolTipText(FText::FromString("The button reset the dataflow simulation.")) .OnClicked_Lambda([this, SharedBinding]() { SharedBinding->ResetSimulationScene(); return FReply::Handled(); }) .ContentPadding(0.0f) .IsFocusable(true) .HAlign(HAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FDataflowEditorStyle::Get().GetBrush("Dataflow.ResetSimulation")) ]
209 Объявляет — TSharedRef<SHorizontalBox> ResetSimulationWidget = SNew(SHorizontalBox);
210 Операция — ResetSimulationWidget->AddSlot() .AutoWidth() [ ResetSimulationButton.ToSharedRef() ]
216 Возвращает ResetSimulationWidget
```

<a id="sym-133795"></a>

## SDataflowTransportControl::OnCreateResetButton::__anon4932b4d30102

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.cpp, строка 194 · function

```
SDataflowTransportControl::OnCreateResetButton::__anon4932b4d30102()
```

Лямбда AST · строки 194–198

```
193 Захват лямбды — [this, SharedBinding]
195 Вызывает SharedBinding->ResetSimulationScene()
197 Возвращает FReply::Handled()
```

<a id="sym-133796"></a>

## SDataflowTransportControl::OnCreateLockButton

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.cpp, строка 219 · function

```
TSharedRef<SWidget> SDataflowTransportControl::OnCreateLockButton()
```

AST · строки 219–262

```
221 Если (const TSharedPtr<FDataflowSimulationBinding> SharedBinding = SimulationBinding.Pin())
223   Записывает в LockSimulationBox значение SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .ToolTipText(FText::FromString("The button locks the refresh of the values in the panel.")) .IsChecked_Lambda([this, SharedBinding]()-> ECheckBoxState { if (SharedBinding->IsSimulationLocked()) { return ECheckBoxState::Checked; } return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, SharedBinding](ECheckBoxState State) { //const bool bIsPlaying = PlaybackMode != EPlaybackMode::Stopped; if(State == ECheckBoxState::Checked) { SharedBinding->SetSimulationLocked(true); } else { SharedBinding->SetSimulationLocked(false); } }) .Padding(0.0f) .HAlign(HAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SDataflowTransportControl::GetLockButtonImage) ]
254 Объявляет — TSharedRef<SHorizontalBox> LockSimulationWidget = SNew(SHorizontalBox);
255 Операция — LockSimulationWidget->AddSlot() .AutoWidth() [ LockSimulationBox.ToSharedRef() ]
261 Возвращает LockSimulationWidget
```

<a id="sym-133797"></a>

## SDataflowTransportControl::OnCreateLockButton::__anon4932b4d30202

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.cpp, строка 227 · function

```
ECheckBoxState SDataflowTransportControl::OnCreateLockButton::__anon4932b4d30202()
```

Лямбда AST · строки 227–233

```
226 Захват лямбды — [this, SharedBinding]
228 Если (SharedBinding->IsSimulationLocked())
230   Возвращает ECheckBoxState::Checked
232 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-133798"></a>

## SDataflowTransportControl::OnCreateLockButton::__anon4932b4d30302

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.cpp, строка 235 · function

```
SDataflowTransportControl::OnCreateLockButton::__anon4932b4d30302(ECheckBoxState State)
```

Лямбда AST · строки 235–245

```
234 Захват лямбды — [this, SharedBinding]
237 Если (State == ECheckBoxState::Checked)
239   Вызывает SharedBinding->SetSimulationLocked(true)
241 Иначе
243   Вызывает SharedBinding->SetSimulationLocked(false)
```

<a id="sym-133799"></a>

## SDataflowTransportControl::OnCreateModeButton

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.cpp, строка 264 · function

```
TSharedRef<SWidget> SDataflowTransportControl::OnCreateModeButton()
```

AST · строки 264–316

```
266 Записывает в PreviewModeButton значение SNew(SButton) .OnClicked(this, &SDataflowTransportControl::OnPlaybackMode) .ButtonStyle( FAppStyle::Get(), "Animation.PlayControlsButton" ) .IsFocusable(false) .ToolTipText_Lambda([&]() { if (PreviewMode == EPreviewMode::Default) { return LOCTEXT("PlaybackModeDefaultTooltip", "Linear playback"); } else if (PreviewMode == EPreviewMode::Looping) { return LOCTEXT("PlaybackModeLoopingTooltip", "Looping playback"); } else { return LOCTEXT("PlaybackModePingPongTooltip", "Ping pong playback"); } }) .ContentPadding(0.0f)
287 Объявляет — TWeakPtr<SButton> WeakButton = PreviewModeButton;
289 Вызывает PreviewModeButton->SetContent(SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image_Lambda([&, WeakButton]() { if (PreviewMode == EPreviewMode::Default) { return FAppStyle::Get().GetBrush("Animation.Loop.Disabled"); } else if (PreviewMode == EPreviewMode::Looping) { return FAppStyle::Get().GetBrush("Animation.Loop.Enabled"); } else { return FAppStyle::Get().GetBrush("Animation.Loop.SelectionRange"); // TODO: Replace with a back and forth type icon } }) )
308 Объявляет — TSharedRef<SHorizontalBox> PreviewPlaybackModeBox = SNew(SHorizontalBox);
309 Операция — PreviewPlaybackModeBox->AddSlot() .AutoWidth() [ PreviewModeButton.ToSharedRef() ]
315 Возвращает PreviewPlaybackModeBox
```

<a id="sym-133800"></a>

## SDataflowTransportControl::OnCreateModeButton::__anon4932b4d30402

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.cpp, строка 271 · function

```
SDataflowTransportControl::OnCreateModeButton::__anon4932b4d30402()
```

Лямбда AST · строки 271–284

```
270 Захват лямбды — [&]
272 Если (PreviewMode == EPreviewMode::Default)
274   Возвращает LOCTEXT("PlaybackModeDefaultTooltip", "Linear playback")
276 Иначе
276   Если (PreviewMode == EPreviewMode::Looping)
278     Возвращает LOCTEXT("PlaybackModeLoopingTooltip", "Looping playback")
280   Иначе
282     Возвращает LOCTEXT("PlaybackModePingPongTooltip", "Ping pong playback")
```

<a id="sym-133801"></a>

## SDataflowTransportControl::OnCreateModeButton::__anon4932b4d30502

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.cpp, строка 292 · function

```
SDataflowTransportControl::OnCreateModeButton::__anon4932b4d30502()
```

Лямбда AST · строки 292–305

```
291 Захват лямбды — [&, WeakButton]
293 Если (PreviewMode == EPreviewMode::Default)
295   Возвращает FAppStyle::Get().GetBrush("Animation.Loop.Disabled")
297 Иначе
297   Если (PreviewMode == EPreviewMode::Looping)
299     Возвращает FAppStyle::Get().GetBrush("Animation.Loop.Enabled")
301   Иначе
303     Возвращает FAppStyle::Get().GetBrush("Animation.Loop.SelectionRange")
```

<a id="sym-133802"></a>

## SDataflowTransportControl::GetLockButtonImage

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.cpp, строка 318 · function

```
const FSlateBrush * SDataflowTransportControl::GetLockButtonImage() const
```

AST · строки 318–332

```
320 Если (const TSharedPtr<FDataflowSimulationBinding> SharedBinding = SimulationBinding.Pin())
322   Если (SharedBinding->IsSimulationLocked())
324     Возвращает FDataflowEditorStyle::Get().GetBrush("Dataflow.LockSimulation")
326   Иначе
328     Возвращает FDataflowEditorStyle::Get().GetBrush("Dataflow.UnlockSimulation")
331 Возвращает nullptr
```

<a id="sym-133803"></a>

## SDataflowTransportControl::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.h, строка 20 · function

```
SDataflowTransportControl::SLATE_BEGIN_ARGS(SDataflowTransportControl)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-133804"></a>

## SDataflowTransportControl::SLATE_END_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.h, строка 21 · prototype

```
SDataflowTransportControl::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-133805"></a>

## SDataflowTransportControl::OnForwardPlay

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.h, строка 37 · prototype

```
FReply SDataflowTransportControl::OnForwardPlay()
```

[Разбор связанной реализации](symbols-0134.md#sym-133789)

Комментарий исходника

```
Delegate when the simulation controls are pressed
```

<a id="sym-133806"></a>

## SDataflowTransportControl::OnBackwardPlay

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.h, строка 38 · prototype

```
FReply SDataflowTransportControl::OnBackwardPlay()
```

[Разбор связанной реализации](symbols-0134.md#sym-133790)

<a id="sym-133807"></a>

## SDataflowTransportControl::OnForwardStep

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.h, строка 39 · prototype

```
FReply SDataflowTransportControl::OnForwardStep()
```

[Разбор связанной реализации](symbols-0134.md#sym-133785)

<a id="sym-133808"></a>

## SDataflowTransportControl::OnBackwardStep

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.h, строка 40 · prototype

```
FReply SDataflowTransportControl::OnBackwardStep()
```

[Разбор связанной реализации](symbols-0134.md#sym-133787)

<a id="sym-133809"></a>

## SDataflowTransportControl::OnForwardEnd

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.h, строка 41 · prototype

```
FReply SDataflowTransportControl::OnForwardEnd()
```

[Разбор связанной реализации](symbols-0134.md#sym-133786)

<a id="sym-133810"></a>

## SDataflowTransportControl::OnBackwardEnd

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.h, строка 42 · prototype

```
FReply SDataflowTransportControl::OnBackwardEnd()
```

[Разбор связанной реализации](symbols-0134.md#sym-133788)

<a id="sym-133811"></a>

## SDataflowTransportControl::OnPlaybackMode

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.h, строка 43 · prototype

```
FReply SDataflowTransportControl::OnPlaybackMode()
```

[Разбор связанной реализации](symbols-0134.md#sym-133791)

<a id="sym-133812"></a>

## SDataflowTransportControl::OnRecord

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.h, строка 44 · prototype

```
FReply SDataflowTransportControl::OnRecord()
```

[Разбор связанной реализации](symbols-0134.md#sym-133793)

<a id="sym-133813"></a>

## SDataflowTransportControl::OnTickPlayback

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.h, строка 45 · prototype

```
void SDataflowTransportControl::OnTickPlayback(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0134.md#sym-133792)

<a id="sym-133814"></a>

## SDataflowTransportControl::OnCreateModeButton

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.h, строка 48 · prototype

```
TSharedRef<SWidget> SDataflowTransportControl::OnCreateModeButton()
```

[Разбор связанной реализации](symbols-0134.md#sym-133799)

Комментарий исходника

```
Create preview mode widget
```

<a id="sym-133815"></a>

## SDataflowTransportControl::OnCreateLockButton

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.h, строка 51 · prototype

```
TSharedRef<SWidget> SDataflowTransportControl::OnCreateLockButton()
```

[Разбор связанной реализации](symbols-0134.md#sym-133796)

Комментарий исходника

```
Create lock widget
```

<a id="sym-133816"></a>

## SDataflowTransportControl::OnCreateResetButton

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.h, строка 54 · prototype

```
TSharedRef<SWidget> SDataflowTransportControl::OnCreateResetButton()
```

[Разбор связанной реализации](symbols-0134.md#sym-133794)

Комментарий исходника

```
Create reset widget
```

<a id="sym-133817"></a>

## SDataflowTransportControl::GetLockButtonImage

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.h, строка 57 · prototype

```
const FSlateBrush * SDataflowTransportControl::GetLockButtonImage() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133802)

Комментарий исходника

```
Get the lock button image
```

<a id="sym-133818"></a>

## SDataflowTransportControl::GetPlaybackMode

Plugins/Dataflow/Source/DataflowEditor/Private/Widgets/SDataflowTransportControl.h, строка 60 · function

```
EPlaybackMode::Type SDataflowTransportControl::GetPlaybackMode() const
```

AST · строки 60–60

```
60 Возвращает PlaybackMode
```

<a id="sym-133819"></a>

## UE::DataflowAssetDefinitionHelpers::CreateNewDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 18 · prototype

```
bool UE::DataflowAssetDefinitionHelpers::CreateNewDataflowAsset(const UObject * BoundAsset,UObject * & OutDataflowAsset)
```

[Разбор связанной реализации](symbols-0131.md#sym-130673)

Комментарий исходника

```
Create a brand new empty dataflow asset
@return true is the asset is successfully created ( in that case OutDataflowAsset will containt the pointer to this asset )
```

<a id="sym-133820"></a>

## UE::DataflowAssetDefinitionHelpers::MakeShareableDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 23 · prototype

```
bool UE::DataflowAssetDefinitionHelpers::MakeShareableDataflowAsset(UObject * BoundAsset,UDataflow * & OutDataflowAsset)
```

[Разбор связанной реализации](symbols-0131.md#sym-130675)

Комментарий исходника

```
Take an embedded dataflow asset from BoundAsset and make it shareable by being its own separate asset
If the Dataflow asset was already shareable , do nothing
@return true if the operation was a success ( in that case OutDataflowAsset will containt the pointer to the shareable Dataflow asset )
```

<a id="sym-133821"></a>

## UE::DataflowAssetDefinitionHelpers::EmbedDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 28 · prototype

```
bool UE::DataflowAssetDefinitionHelpers::EmbedDataflowAsset(UObject * BoundAsset,UDataflow * & OutDataflowAsset)
```

[Разбор связанной реализации](symbols-0131.md#sym-130677)

Комментарий исходника

```
Take an shared dataflow asset from BoundAsset and embded it in BoundAsset
If the Dataflow asset was already embedded, do nothing
@return true if the operation was a success ( in that case OutDataflowAsset will containt the pointer to the Embdedded Dataflow asset )
```

<a id="sym-133822"></a>

## UE::DataflowAssetDefinitionHelpers::OpenDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 31 · prototype

```
bool UE::DataflowAssetDefinitionHelpers::OpenDataflowAsset(const UObject * Asset,UObject * & OutDataflowAsset)
```

[Разбор связанной реализации](symbols-0131.md#sym-130678)

Комментарий исходника

```
Return true if we should proceed, false if we should re-open the dialog
```

<a id="sym-133823"></a>

## UE::DataflowAssetDefinitionHelpers::NewOrOpenDialog

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 34 · prototype

```
bool UE::DataflowAssetDefinitionHelpers::NewOrOpenDialog(const UObject * Asset,UObject * & OutDataflowAsset)
```

[Разбор связанной реализации](symbols-0131.md#sym-130679)

Комментарий исходника

```
Return true if we should proceed, false if we should re-open the dialog
```

<a id="sym-133824"></a>

## UE::DataflowAssetDefinitionHelpers::NewOrOpenDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 37 · prototype

```
UObject * UE::DataflowAssetDefinitionHelpers::NewOrOpenDataflowAsset(const UObject * Asset)
```

[Разбор связанной реализации](symbols-0131.md#sym-130681)

Комментарий исходника

```
Create a new UDataflow if one doesn't already exist for the Cloth Asset
```

<a id="sym-133825"></a>

## UE::DataflowAssetDefinitionHelpers::SetDataflowFromTemplatePicker

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 40 · prototype

```
bool UE::DataflowAssetDefinitionHelpers::SetDataflowFromTemplatePicker(UObject * Asset,bool bShowDefaultBlankOption=true)
```

[Разбор связанной реализации](symbols-0131.md#sym-130680)

Комментарий исходника

```
Set dataflow from a template picked by the user
```

<a id="sym-133826"></a>

## UE::DataflowAssetDefinitionHelpers::CanOpenDataflowAssetInEditor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 43 · prototype

```
bool UE::DataflowAssetDefinitionHelpers::CanOpenDataflowAssetInEditor(const UObject * DataflowAsset)
```

[Разбор связанной реализации](symbols-0131.md#sym-130682)

Комментарий исходника

```
Determine whether or not a UDataflow can be opened directly in the Dataflow Editor
```

<a id="sym-133827"></a>

## UE::DataflowAssetDefinitionHelpers::RegisterDataflowAssetMenus

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 46 · prototype

```
FDelegateHandle UE::DataflowAssetDefinitionHelpers::RegisterDataflowAssetMenus(UClass * AssetClass)
```

[Разбор связанной реализации](symbols-0131.md#sym-130695)

Комментарий исходника

```
Register Dataflow related menus
```

<a id="sym-133828"></a>

## UE::DataflowAssetDefinitionHelpers::UnregisterDataflowAssetMenus

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 48 · prototype

```
void UE::DataflowAssetDefinitionHelpers::UnregisterDataflowAssetMenus(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0131.md#sym-130696)

<a id="sym-133829"></a>

## UE::DataflowAssetDefinitionHelpers::FactoryCreateNew

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 53 · prototype

```
UObject * UE::DataflowAssetDefinitionHelpers::FactoryCreateNew(UClass * AssetClass,UObject * Parent,FName Name,EObjectFlags Flags,const FString * DataflowTemplatePath,bool bEmbedDataflow,const TCHAR * AssetPrefix)
```

[Разбор связанной реализации](symbols-0131.md#sym-130698)

Комментарий исходника

```
Create a new Dataflow based asset using the specified Dataflow template, an asset with an empty Dataflow if an empty path is provided, or an unbound asset if the path is nullptr.
@note The Dataflow template is always duplicated to use with the new asset, even when not embedded.
@return A new asset of type AssetClass that references a new Dataflow asset of the specified template.
```

<a id="sym-133830"></a>

## FDataflowConnectionData::Set

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 119 · prototype

```
UE_API void FDataflowConnectionData::Set(const FDataflowOutput & Output,const FDataflowInput & Input)
```

[Разбор связанной реализации](symbols-0131.md#sym-130706)

<a id="sym-133831"></a>

## FDataflowConnectionData::GetNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 121 · prototype

```
UE_API FString FDataflowConnectionData::GetNode(const FString InConnection)
```

[Разбор связанной реализации](symbols-0131.md#sym-130707)

<a id="sym-133832"></a>

## FDataflowConnectionData::GetProperty

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 122 · prototype

```
UE_API FString FDataflowConnectionData::GetProperty(const FString InConnection)
```

[Разбор связанной реализации](symbols-0131.md#sym-130708)

<a id="sym-133833"></a>

## FDataflowConnectionData::GetNodePropertyAndType

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 123 · prototype

```
UE_API void FDataflowConnectionData::GetNodePropertyAndType(const FString InConnection,FString & OutNode,FString & OutProperty,FString & OutType)
```

[Разбор связанной реализации](symbols-0131.md#sym-130709)

<a id="sym-133834"></a>

## UAssetDefinition_DataflowAsset::GetAssetDisplayName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 176 · prototype

```
FText UAssetDefinition_DataflowAsset::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130699)

<a id="sym-133835"></a>

## UAssetDefinition_DataflowAsset::GetAssetClass

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 177 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_DataflowAsset::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130700)

<a id="sym-133836"></a>

## UAssetDefinition_DataflowAsset::GetAssetColor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 178 · prototype

```
FLinearColor UAssetDefinition_DataflowAsset::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130701)

<a id="sym-133837"></a>

## UAssetDefinition_DataflowAsset::GetAssetCategories

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 179 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DataflowAsset::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130702)

<a id="sym-133838"></a>

## UAssetDefinition_DataflowAsset::LoadThumbnailInfo

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 180 · prototype

```
UThumbnailInfo * UAssetDefinition_DataflowAsset::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0131.md#sym-130703)

<a id="sym-133839"></a>

## UAssetDefinition_DataflowAsset::GetAssetOpenSupport

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 182 · prototype

```
FAssetOpenSupport UAssetDefinition_DataflowAsset::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0131.md#sym-130704)

<a id="sym-133840"></a>

## UAssetDefinition_DataflowAsset::OpenAssets

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/AssetDefinition_DataflowAsset.h, строка 183 · prototype

```
EAssetCommandResult UAssetDefinition_DataflowAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0131.md#sym-130705)

<a id="sym-133841"></a>

## UE::Dataflow::FEditAssetUtils::IsUniqueDataflowSubObjectName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 37 · prototype

```
UE_INTERNAL bool UE::Dataflow::FEditAssetUtils::IsUniqueDataflowSubObjectName(UDataflow * DataflowAsset,FName Name)
```

Комментарий исходника

```
Test if a dataflow sub-object ( Node, subgraph ... ) name is unique
```

<a id="sym-133842"></a>

## UE::Dataflow::FEditAssetUtils::MakeAssetReferenceFilter

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 39 · prototype

```
UE_INTERNAL TSharedPtr<IAssetReferenceFilter> UE::Dataflow::FEditAssetUtils::MakeAssetReferenceFilter(const UEdGraph * Graph)
```

Реализация для этой записи пока не установлена.

<a id="sym-133843"></a>

## UE::Dataflow::FEditAssetUtils::AddNewNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 55 · prototype

```
UE_INTERNAL UDataflowEdNode * UE::Dataflow::FEditAssetUtils::AddNewNode(UEdGraph * EdGraph,const FVector2D & Location,const FName NodeName,const FName NodeTypeName,UEdGraphPin * FromPin)
```

Комментарий исходника

```
Add a new node to the graph
@param EdGraph	Main Graph or Subgraph to add the node to
@param Location	Location on the graph where to place the node
@param NodeName	Name to give to the node ( if the name is not unique a unique name will be created out of the parameter one)
@param TypeName	Name of the type of the node to add
@param FromPin	Pin to connect automatically to the node
@return the newly created EdGraphNode
```

<a id="sym-133844"></a>

## UE::Dataflow::FEditAssetUtils::AddNewComment

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 64 · prototype

```
UE_INTERNAL UEdGraphNode * UE::Dataflow::FEditAssetUtils::AddNewComment(UEdGraph * EdGraph,const FVector2D & Location,const FVector2D & Size)
```

Комментарий исходника

```
Add a new comment node to the graph
@param EdGraph	Main Graph or Subgraph to add the node to
@param Location	Location on the graph where to place the comment
@param Location	Size of the comment box
@return the newly created EdGraphNode
```

<a id="sym-133845"></a>

## UE::Dataflow::FEditAssetUtils::DeleteNodes

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 71 · prototype

```
UE_INTERNAL void UE::Dataflow::FEditAssetUtils::DeleteNodes(UEdGraph * EdGraph,const TArray<UEdGraphNode * > & NodesToDelete)
```

Комментарий исходника

```
Delete some nodes from a graph
@param EdGraph			Main Graph or Subgraph to duplicate the node in
@param NodesToDelete		List of node to delete
```

<a id="sym-133846"></a>

## UE::Dataflow::FEditAssetUtils::DuplicateNodes

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 81 · prototype

```
UE_INTERNAL void UE::Dataflow::FEditAssetUtils::DuplicateNodes(UEdGraph * EdGraph,const TArray<UEdGraphNode * > & NodesToDuplicate,const FVector2D & Location,TArray<UEdGraphNode * > & OutDuplicatedNodes)
```

Комментарий исходника

```
Duplicate nodes within the same graph
@param EdGraph			Main Graph or Subgraph to duplicate the node in
@param NodeToDuplicate	List of nodes to duplicate
@param Location			Location on the graph where to place the node
@param OutDuplicatedNodes	List of newly created nodes
@return the newly created EdGraphNode
```

<a id="sym-133847"></a>

## UE::Dataflow::FEditAssetUtils::DuplicateNodes

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 93 · prototype

```
UE_INTERNAL void UE::Dataflow::FEditAssetUtils::DuplicateNodes(UEdGraph * SourceEdGraph,const TArray<UEdGraphNode * > & NodesToDuplicate,UEdGraph * TargetEdGraph,const FVector2D & Location,TArray<UEdGraphNode * > & OutDuplicatedNodes,TMap<FGuid,FGuid> & OutNodeGuidMap)
```

Комментарий исходника

```
Duplicate nodes from one graph to another ( assuming same dataflow asset )
@param SourceEdGraph		Main Graph or Subgraph to duplicate the node from
@param NodeToDuplicate	List of nodes to duplicate
@param TargetEdGraph		Main Graph or Subgraph to duplicate the node to
@param Location			Location on the graph where to place the node
@param OutDuplicatedNodes	List of newly created nodes
@param OutNodeGuidMap		Mapping of dup[licated -> new node guids
@return the newly created EdGraphNode
```

<a id="sym-133848"></a>

## UE::Dataflow::FEditAssetUtils::CopyNodesToClipboard

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 98 · prototype

```
UE_INTERNAL void UE::Dataflow::FEditAssetUtils::CopyNodesToClipboard(const TArray<const UEdGraphNode * > & NodesToCopy,int32 & OutNumCopiedNodes)
```

Комментарий исходника

```
Copy a list of nodes and their connection to the clipboard
```

<a id="sym-133849"></a>

## UE::Dataflow::FEditAssetUtils::PasteNodesFromClipboard

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 103 · prototype

```
UE_INTERNAL void UE::Dataflow::FEditAssetUtils::PasteNodesFromClipboard(UEdGraph * EdGraph,const FVector2D & Location,TArray<UEdGraphNode * > & OutPastedNodes)
```

Комментарий исходника

```
Attempt to paste nodes from the clipboard
```

<a id="sym-133850"></a>

## UE::Dataflow::FEditAssetUtils::AddNewVariable

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 115 · prototype

```
UE_INTERNAL FName UE::Dataflow::FEditAssetUtils::AddNewVariable(UDataflow * DataflowAsset,FName BaseName=DefaultNewVariableBaseName)
```

Комментарий исходника

```
Add a new Dataflow asset variable
If BaseName already exists, use it to generate a unique name by adding an increment to it in the form of BaseName_##
```

<a id="sym-133851"></a>

## UE::Dataflow::FEditAssetUtils::AddNewVariable

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 121 · prototype

```
UE_INTERNAL FName UE::Dataflow::FEditAssetUtils::AddNewVariable(UDataflow * DataflowAsset,FName BaseName,const FPropertyBagPropertyDesc & TemplateDesc)
```

Комментарий исходника

```
Add a new Dataflow asset variable from a property bag description template
If BaseName already exists, use it to generate a unique name by adding an increment to it in the form of BaseName_##
```

<a id="sym-133852"></a>

## UE::Dataflow::FEditAssetUtils::DeleteVariable

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 126 · prototype

```
UE_INTERNAL void UE::Dataflow::FEditAssetUtils::DeleteVariable(UDataflow * DataflowAsset,FName VariableName)
```

Комментарий исходника

```
Remove a Dataflow asset variable
```

<a id="sym-133853"></a>

## UE::Dataflow::FEditAssetUtils::RenameVariable

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 131 · prototype

```
UE_INTERNAL void UE::Dataflow::FEditAssetUtils::RenameVariable(UDataflow * DataflowAsset,FName OldVariableName,FName NewVariableName)
```

Комментарий исходника

```
Rename a Dataflow asset variable
```

<a id="sym-133854"></a>

## UE::Dataflow::FEditAssetUtils::DuplicateVariable

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 137 · prototype

```
UE_INTERNAL FName UE::Dataflow::FEditAssetUtils::DuplicateVariable(UDataflow * DataflowAsset,FName VariableName)
```

Комментарий исходника

```
Duplicate a Dataflow asset variable
the new variable name will be generate uniquely based on the name of the original variable
```

<a id="sym-133855"></a>

## UE::Dataflow::FEditAssetUtils::SetVariableType

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 142 · prototype

```
UE_INTERNAL void UE::Dataflow::FEditAssetUtils::SetVariableType(UDataflow * DataflowAsset,FName VariableName,const FEdGraphPinType & PinType)
```

Комментарий исходника

```
Set the type of a Dataflow asset variable
```

<a id="sym-133856"></a>

## UE::Dataflow::FEditAssetUtils::SetVariableValue

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 148 · prototype

```
UE_INTERNAL void UE::Dataflow::FEditAssetUtils::SetVariableValue(UDataflow * DataflowAsset,FName VariableName,const FInstancedPropertyBag & SourceBag)
```

Комментарий исходника

```
Set value of a Dataflow asset variable from an property in a propertybag
Name and type must match for the operation to be successful
```

<a id="sym-133857"></a>

## UE::Dataflow::FEditAssetUtils::CopyVariableToClipboard

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 153 · prototype

```
UE_INTERNAL void UE::Dataflow::FEditAssetUtils::CopyVariableToClipboard(UDataflow * DataflowAsset,FName VariableName)
```

Комментарий исходника

```
Copy a variable to clipboard
```

<a id="sym-133858"></a>

## UE::Dataflow::FEditAssetUtils::PasteVariableFromClipboard

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 158 · prototype

```
UE_INTERNAL FName UE::Dataflow::FEditAssetUtils::PasteVariableFromClipboard(UDataflow * DataflowAsset)
```

Комментарий исходника

```
Paste a variable from clipboard and return its name
```

<a id="sym-133859"></a>

## UE::Dataflow::FEditAssetUtils::AddNewSubGraph

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 169 · prototype

```
UE_INTERNAL FName UE::Dataflow::FEditAssetUtils::AddNewSubGraph(UDataflow * DataflowAsset,FName BaseName=DefaultNewSubGraphBaseName)
```

Комментарий исходника

```
Add a new SubGraph to the Dataflow Asset and return its name
```

<a id="sym-133860"></a>

## UE::Dataflow::FEditAssetUtils::RenameSubGraph

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 174 · prototype

```
UE_INTERNAL void UE::Dataflow::FEditAssetUtils::RenameSubGraph(UDataflow * DataflowAsset,FName OldSubGraphName,FName NewSubGraphName)
```

Комментарий исходника

```
Rename a Dataflow SubGraph
```

<a id="sym-133861"></a>

## UE::Dataflow::FEditAssetUtils::DeleteSubGraph

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 179 · prototype

```
UE_INTERNAL void UE::Dataflow::FEditAssetUtils::DeleteSubGraph(UDataflow * DataflowAsset,FGuid SubGraphGuid)
```

Комментарий исходника

```
Delete a Dataflow SubGraph
```

<a id="sym-133862"></a>

## UE::Dataflow::FEditAssetUtils::CreateSubGraphWithGuid

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetEditUtils.h, строка 187 · prototype

```
UDataflowSubGraph * UE::Dataflow::FEditAssetUtils::CreateSubGraphWithGuid(UDataflow & DataflowAsset,FName UniqueName,const FGuid & Guid,bool bIsForEach)
```

[Разбор связанной реализации](symbols-0131.md#sym-130832)

Комментарий исходника

```
Create a UDataflowSubGraph that preserves a specific GUID and ForEach state.
Restricted to FEditAssetUtils via UDataflowSubGraph friend access so only the
paste-from-clipboard path can recreate a subgraph with a non-fresh GUID.
```

<a id="sym-133863"></a>

## UDataflowAssetFactory::UDataflowAssetFactory

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetFactory.h, строка 15 · prototype

```
UDataflowAssetFactory::UDataflowAssetFactory()
```

[Разбор связанной реализации](symbols-0131.md#sym-130874)

<a id="sym-133864"></a>

## UDataflowAssetFactory::CanCreateNew

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetFactory.h, строка 18 · prototype

```
bool UDataflowAssetFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130875)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-133865"></a>

## UDataflowAssetFactory::FactoryCanImport

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetFactory.h, строка 19 · prototype

```
bool UDataflowAssetFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0131.md#sym-130876)

<a id="sym-133866"></a>

## UDataflowAssetFactory::FactoryCreateNew

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetFactory.h, строка 20 · prototype

```
UObject * UDataflowAssetFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0131.md#sym-130877)

<a id="sym-133867"></a>

## UDataflowAssetFactory::ShouldShowInNewMenu

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetFactory.h, строка 27 · prototype

```
bool UDataflowAssetFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130878)

<a id="sym-133868"></a>

## UDataflowAssetFactory::ConfigureProperties

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowAssetFactory.h, строка 28 · prototype

```
bool UDataflowAssetFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0131.md#sym-130879)

<a id="sym-133869"></a>

## SCollectionSpreadSheetRow::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 58 · function

```
SCollectionSpreadSheetRow::SLATE_BEGIN_ARGS(SCollectionSpreadSheetRow)
```

AST · строки 58–59

```
59 Пустое тело функции.
```

<a id="sym-133870"></a>

## SCollectionSpreadSheetRow::SLATE_ARGUMENT

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 60 · prototype

```
SCollectionSpreadSheetRow::SLATE_ARGUMENT(TSharedPtr<const FCollectionSpreadSheetHeader>,Header)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-133871"></a>

## SCollectionSpreadSheetRow::GenerateWidgetForColumn

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 66 · prototype

```
TSharedRef<SWidget> SCollectionSpreadSheetRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0131.md#sym-130723)

<a id="sym-133872"></a>

## SCollectionSpreadSheet::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 79 · function

```
SCollectionSpreadSheet::SLATE_BEGIN_ARGS(SCollectionSpreadSheet)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-133873"></a>

## SCollectionSpreadSheet::SLATE_ARGUMENT

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 80 · prototype

```
SCollectionSpreadSheet::SLATE_ARGUMENT(FName,SelectedOutput)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-133874"></a>

## SCollectionSpreadSheet::GetCollectionInfoMap

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 86 · function

```
TMap<FString,SCollectionInfo> & SCollectionSpreadSheet::GetCollectionInfoMap()
```

Границы Ctags · строки 86–86

```
86 Возвращает CollectionInfoMap
```

<a id="sym-133875"></a>

## SCollectionSpreadSheet::GetSelectedOutput

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 88 · prototype

```
const FName & SCollectionSpreadSheet::GetSelectedOutput() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130726)

<a id="sym-133876"></a>

## SCollectionSpreadSheet::GetSelectedOutputStr

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 89 · prototype

```
const FString SCollectionSpreadSheet::GetSelectedOutputStr() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130727)

<a id="sym-133877"></a>

## SCollectionSpreadSheet::SetSelectedOutput

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 90 · prototype

```
void SCollectionSpreadSheet::SetSelectedOutput(const FName & InSelectedOutput)
```

[Разбор связанной реализации](symbols-0131.md#sym-130725)

<a id="sym-133878"></a>

## SCollectionSpreadSheet::GetSelectedGroup

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 92 · prototype

```
const FName & SCollectionSpreadSheet::GetSelectedGroup() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130729)

<a id="sym-133879"></a>

## SCollectionSpreadSheet::SetSelectedGroup

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 93 · prototype

```
void SCollectionSpreadSheet::SetSelectedGroup(const FName & InSelectedGroup)
```

[Разбор связанной реализации](symbols-0131.md#sym-130728)

<a id="sym-133880"></a>

## SCollectionSpreadSheet::GetNumItems

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 95 · function

```
int32 SCollectionSpreadSheet::GetNumItems() const
```

AST · строки 95–95

```
95 Возвращает NumItems
```

<a id="sym-133881"></a>

## SCollectionSpreadSheet::SetNumItems

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 96 · function

```
void SCollectionSpreadSheet::SetNumItems(int32 InNumItems)
```

Выполняет присваивание NumItems из InNumItems. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–96

```
96 Записывает в NumItems значение InNumItems
```

<a id="sym-133882"></a>

## SCollectionSpreadSheet::GenerateRow

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 98 · prototype

```
TSharedRef<ITableRow> SCollectionSpreadSheet::GenerateRow(TSharedPtr<const FCollectionSpreadSheetItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0131.md#sym-130733)

<a id="sym-133883"></a>

## SCollectionSpreadSheet::RegenerateHeader

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 112 · prototype

```
void SCollectionSpreadSheet::RegenerateHeader()
```

[Разбор связанной реализации](symbols-0131.md#sym-130730)

<a id="sym-133884"></a>

## SCollectionSpreadSheet::RepopulateListView

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 113 · prototype

```
void SCollectionSpreadSheet::RepopulateListView()
```

[Разбор связанной реализации](symbols-0131.md#sym-130731)

<a id="sym-133885"></a>

## SCollectionSpreadSheetWidget::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 126 · function

```
SCollectionSpreadSheetWidget::SLATE_BEGIN_ARGS(SCollectionSpreadSheetWidget)
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-133886"></a>

## SCollectionSpreadSheetWidget::SLATE_END_ARGS

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 127 · prototype

```
SCollectionSpreadSheetWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-133887"></a>

## SCollectionSpreadSheetWidget::SetData

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 137 · prototype

```
void SCollectionSpreadSheetWidget::SetData(const FString & InNodeName)
```

[Разбор связанной реализации](symbols-0131.md#sym-130750)

<a id="sym-133888"></a>

## SCollectionSpreadSheetWidget::RefreshWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 138 · prototype

```
void SCollectionSpreadSheetWidget::RefreshWidget()
```

[Разбор связанной реализации](symbols-0131.md#sym-130751)

<a id="sym-133889"></a>

## SCollectionSpreadSheetWidget::GetCollectionTable

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 139 · function

```
TSharedPtr<SCollectionSpreadSheet> SCollectionSpreadSheetWidget::GetCollectionTable()
```

AST · строки 139–139

```
139 Возвращает CollectionTable
```

<a id="sym-133890"></a>

## SCollectionSpreadSheetWidget::SetStatusText

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 140 · prototype

```
void SCollectionSpreadSheetWidget::SetStatusText()
```

[Разбор связанной реализации](symbols-0131.md#sym-130752)

<a id="sym-133891"></a>

## SCollectionSpreadSheetWidget::UpdateCollectionGroups

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 142 · prototype

```
void SCollectionSpreadSheetWidget::UpdateCollectionGroups(const FName & InOutputName)
```

[Разбор связанной реализации](symbols-0131.md#sym-130753)

<a id="sym-133892"></a>

## SCollectionSpreadSheetWidget::GetPinButtonImage

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 144 · prototype

```
const FSlateBrush * SCollectionSpreadSheetWidget::GetPinButtonImage() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130741)

<a id="sym-133893"></a>

## SCollectionSpreadSheetWidget::GetLockButtonImage

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 145 · prototype

```
const FSlateBrush * SCollectionSpreadSheetWidget::GetLockButtonImage() const
```

[Разбор связанной реализации](symbols-0131.md#sym-130742)

<a id="sym-133894"></a>

## SCollectionSpreadSheetWidget::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 148 · prototype

```
SCollectionSpreadSheetWidget::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPinnedDownChanged,const bool)
```

Явное объявление · строки 148–148

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPinnedDownChanged,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-133895"></a>

## SCollectionSpreadSheetWidget::GetOnPinnedDownChangedDelegate

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 149 · function

```
FOnPinnedDownChanged & SCollectionSpreadSheetWidget::GetOnPinnedDownChangedDelegate()
```

Границы Ctags · строки 149–149

```
149 Возвращает OnPinnedDownChangedDelegate
```

<a id="sym-133896"></a>

## SCollectionSpreadSheetWidget::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 152 · prototype

```
SCollectionSpreadSheetWidget::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRefreshLockedChanged,const bool)
```

Явное объявление · строки 152–152

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRefreshLockedChanged,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-133897"></a>

## SCollectionSpreadSheetWidget::GetOnRefreshLockedChangedDelegate

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 153 · function

```
FOnRefreshLockedChanged & SCollectionSpreadSheetWidget::GetOnRefreshLockedChangedDelegate()
```

Границы Ctags · строки 153–153

```
153 Возвращает OnRefreshLockedChangedDelegate
```

<a id="sym-133898"></a>

## SCollectionSpreadSheetWidget::GetCollectionSpreadSheetVisibility

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 157 · function

```
EVisibility SCollectionSpreadSheetWidget::GetCollectionSpreadSheetVisibility() const
```

AST · строки 157–160

```
159 Возвращает NonListViewGroups.Contains(CollectionTable->GetSelectedGroup()) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-133899"></a>

## SCollectionSpreadSheetWidget::GetTransformOutlinerVisibility

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 162 · function

```
EVisibility SCollectionSpreadSheetWidget::GetTransformOutlinerVisibility() const
```

AST · строки 162–165

```
164 Возвращает CollectionTable->GetSelectedGroup() == FName(TEXT("Transform")) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-133900"></a>

## SCollectionSpreadSheetWidget::GetVerticesOutlinerVisibility

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 167 · function

```
EVisibility SCollectionSpreadSheetWidget::GetVerticesOutlinerVisibility() const
```

AST · строки 167–170

```
169 Возвращает CollectionTable->GetSelectedGroup() == FName(TEXT("Vertices")) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-133901"></a>

## SCollectionSpreadSheetWidget::GetFacesOutlinerVisibility

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 172 · function

```
EVisibility SCollectionSpreadSheetWidget::GetFacesOutlinerVisibility() const
```

AST · строки 172–175

```
174 Возвращает CollectionTable->GetSelectedGroup() == FName(TEXT("Faces")) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-133902"></a>

## SCollectionSpreadSheetWidget::NodeOutputsComboBoxSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 178 · prototype

```
void SCollectionSpreadSheetWidget::NodeOutputsComboBoxSelectionChanged(FName InSelectedOutput,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0131.md#sym-130737)

Комментарий исходника

```
UI callbacks
```

<a id="sym-133903"></a>

## SCollectionSpreadSheetWidget::CollectionGroupsComboBoxSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 179 · prototype

```
void SCollectionSpreadSheetWidget::CollectionGroupsComboBoxSelectionChanged(FName InSelectedOutput,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0131.md#sym-130738)

<a id="sym-133904"></a>

## SCollectionSpreadSheetWidget::GetNoOutputText

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 180 · prototype

```
FText SCollectionSpreadSheetWidget::GetNoOutputText()
```

[Разбор связанной реализации](symbols-0131.md#sym-130739)

<a id="sym-133905"></a>

## SCollectionSpreadSheetWidget::GetNoGroupText

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 181 · prototype

```
FText SCollectionSpreadSheetWidget::GetNoGroupText()
```

[Разбор связанной реализации](symbols-0131.md#sym-130740)

<a id="sym-133906"></a>

## SCollectionSpreadSheetWidget::UpdateTransformOutliner

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 184 · prototype

```
void SCollectionSpreadSheetWidget::UpdateTransformOutliner()
```

[Разбор связанной реализации](symbols-0131.md#sym-130734)

<a id="sym-133907"></a>

## SCollectionSpreadSheetWidget::UpdateVertexOutliner

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 185 · prototype

```
void SCollectionSpreadSheetWidget::UpdateVertexOutliner()
```

[Разбор связанной реализации](symbols-0131.md#sym-130735)

<a id="sym-133908"></a>

## SCollectionSpreadSheetWidget::UpdateFaceOutliner

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowCollectionSpreadSheetWidget.h, строка 186 · prototype

```
void SCollectionSpreadSheetWidget::UpdateFaceOutliner()
```

[Разбор связанной реализации](symbols-0131.md#sym-130736)

<a id="sym-133909"></a>

## UE::Dataflow::FDataflowColorRampCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowColorRampCustomization.h, строка 14 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FDataflowColorRampCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0131.md#sym-130972)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-133910"></a>

## UE::Dataflow::FDataflowColorRampCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowColorRampCustomization.h, строка 17 · prototype

```
void UE::Dataflow::FDataflowColorRampCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0131.md#sym-130973)

Комментарий исходника

```
~ Begin - IPropertyTypeCustomization interface
```

<a id="sym-133911"></a>

## UE::Dataflow::FDataflowColorRampCustomization::CustomizeChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowColorRampCustomization.h, строка 18 · function

```
void UE::Dataflow::FDataflowColorRampCustomization::CustomizeChildren(TSharedRef<IPropertyHandle>,IDetailChildrenBuilder &,IPropertyTypeCustomizationUtils &)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-133912"></a>

## UE::Dataflow::FDataflowLinearColorRampCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowColorRampCustomization.h, строка 27 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FDataflowLinearColorRampCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0131.md#sym-130974)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-133913"></a>

## UE::Dataflow::FDataflowLinearColorRampCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowColorRampCustomization.h, строка 30 · prototype

```
void UE::Dataflow::FDataflowLinearColorRampCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0131.md#sym-130975)

Комментарий исходника

```
~ Begin - IPropertyTypeCustomization interface
```

<a id="sym-133914"></a>

## UE::Dataflow::FDataflowLinearColorRampCustomization::CustomizeChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowColorRampCustomization.h, строка 31 · function

```
void UE::Dataflow::FDataflowLinearColorRampCustomization::CustomizeChildren(TSharedRef<IPropertyHandle>,IDetailChildrenBuilder &,IPropertyTypeCustomizationUtils &)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-133915"></a>

## FDataflowConstructionScene::FDataflowConstructionScene

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 47 · prototype

```
UE_API FDataflowConstructionScene::FDataflowConstructionScene(FPreviewScene::ConstructionValues ConstructionValues,UDataflowEditor * Editor)
```

[Разбор связанной реализации](symbols-0132.md#sym-131006)

<a id="sym-133916"></a>

## FDataflowConstructionScene::~FDataflowConstructionScene

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 48 · prototype

```
UE_API FDataflowConstructionScene::~FDataflowConstructionScene()
```

[Разбор связанной реализации](symbols-0132.md#sym-131007)

<a id="sym-133917"></a>

## FDataflowConstructionScene::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 51 · prototype

```
UE_API void FDataflowConstructionScene::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0132.md#sym-131013)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-133918"></a>

## FDataflowConstructionScene::TickDataflowScene

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 54 · prototype

```
UE_API void FDataflowConstructionScene::TickDataflowScene(const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0132.md#sym-131014)

Комментарий исходника

```
Tick data flow scene
```

<a id="sym-133919"></a>

## FDataflowConstructionScene::CanRunSimulation

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 57 · function

```
bool FDataflowConstructionScene::CanRunSimulation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-133920"></a>

## FDataflowConstructionScene::HasRenderableGeometry

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 60 · prototype

```
UE_API bool FDataflowConstructionScene::HasRenderableGeometry()
```

[Разбор связанной реализации](symbols-0132.md#sym-131025)

Комментарий исходника

```
Is there ANYTHING to render
```

<a id="sym-133921"></a>

## FDataflowConstructionScene::ResetConstructionScene

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 63 · prototype

```
UE_API void FDataflowConstructionScene::ResetConstructionScene()
```

[Разбор связанной реализации](symbols-0132.md#sym-131027)

Комментарий исходника

```
Close the construction scene
```

<a id="sym-133922"></a>

## FDataflowConstructionScene::UpdateConstructionScene

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 66 · prototype

```
UE_API void FDataflowConstructionScene::UpdateConstructionScene()
```

[Разбор связанной реализации](symbols-0132.md#sym-131028)

Комментарий исходника

```
Update the construction scene
```

<a id="sym-133923"></a>

## FDataflowConstructionScene::SetVisibility

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 69 · prototype

```
UE_API void FDataflowConstructionScene::SetVisibility(bool bVisible,UActorComponent * Component=nullptr)
```

[Разбор связанной реализации](symbols-0132.md#sym-131011)

Комментарий исходника

```
Hide all or a single component
```

<a id="sym-133924"></a>

## FDataflowConstructionScene::GetDynamicMeshComponents

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 72 · prototype

```
UE_API TArray<TObjectPtr<UDynamicMeshComponent>> FDataflowConstructionScene::GetDynamicMeshComponents() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131008)

Комментарий исходника

```
Array of all DynamicMeshComponents in the scene
```

<a id="sym-133925"></a>

## FDataflowConstructionScene::GetDebugDrawComponents

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 75 · prototype

```
UE_API TArray<TObjectPtr<UDebugDrawComponent>> FDataflowConstructionScene::GetDebugDrawComponents() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131009)

Комментарий исходника

```
Get all Debug draw components
```

<a id="sym-133926"></a>

## FDataflowConstructionScene::GetRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 78 · prototype

```
UE_API TArray<UObject * > FDataflowConstructionScene::GetRenderSettings() const
```

Комментарий исходника

```
Get the render settings for the selected nodes
```

<a id="sym-133927"></a>

## FDataflowConstructionScene::SelectNodeComponents

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 81 · prototype

```
UE_API void FDataflowConstructionScene::SelectNodeComponents(const UDataflowEdNode * EdNode)
```

[Разбор связанной реализации](symbols-0132.md#sym-131029)

Комментарий исходника

```
select only the components that are relates to a specific node
```

<a id="sym-133928"></a>

## FDataflowConstructionScene::GetRenderableTypeSettings

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 84 · prototype

```
UE_API TArray<UDataflowRenderableTypeSettings * > FDataflowConstructionScene::GetRenderableTypeSettings() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131010)

Комментарий исходника

```
Get the render settings for matching the selected nodes
```

<a id="sym-133929"></a>

## FDataflowConstructionScene::DECLARE_MULTICAST_DELEGATE

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 86 · prototype

```
FDataflowConstructionScene::DECLARE_MULTICAST_DELEGATE(FOnConstructionSceneUpdated)
```

Явное объявление · строки 86–86

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConstructionSceneUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-133930"></a>

## FDataflowConstructionScene::ResetWireframeMeshElementsVisualizer

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 92 · prototype

```
UE_API void FDataflowConstructionScene::ResetWireframeMeshElementsVisualizer()
```

[Разбор связанной реализации](symbols-0132.md#sym-131023)

Комментарий исходника

```
Reset the scene mesh visualizer
```

<a id="sym-133931"></a>

## FDataflowConstructionScene::UpdateWireframeMeshElementsVisualizer

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 95 · prototype

```
UE_API void FDataflowConstructionScene::UpdateWireframeMeshElementsVisualizer()
```

[Разбор связанной реализации](symbols-0132.md#sym-131024)

Комментарий исходника

```
Update the scene mesh visualizer
```

<a id="sym-133932"></a>

## FDataflowConstructionScene::AddWireframeMeshElementsVisualizer

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 98 · prototype

```
UE_API void FDataflowConstructionScene::AddWireframeMeshElementsVisualizer()
```

[Разбор связанной реализации](symbols-0132.md#sym-131020)

Комментарий исходника

```
Add a mesh visualizer to the scene
```

<a id="sym-133933"></a>

## FDataflowConstructionScene::ResetSceneComponents

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 101 · prototype

```
UE_API void FDataflowConstructionScene::ResetSceneComponents()
```

[Разбор связанной реализации](symbols-0132.md#sym-131018)

Комментарий исходника

```
Reset all the scene components (dynamic mesh / primitive)
```

<a id="sym-133934"></a>

## FDataflowConstructionScene::UpdateDynamicMeshComponents

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 104 · prototype

```
UE_API void FDataflowConstructionScene::UpdateDynamicMeshComponents()
```

[Разбор связанной реализации](symbols-0132.md#sym-131015)

Комментарий исходника

```
Build the dynamic mesh components from the dataflow graph render targets
```

<a id="sym-133935"></a>

## FDataflowConstructionScene::UpdatePrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 107 · prototype

```
UE_API void FDataflowConstructionScene::UpdatePrimitiveComponents()
```

[Разбор связанной реализации](symbols-0132.md#sym-131016)

Комментарий исходника

```
Build the primitive components from the dataflow graph selected node
```

<a id="sym-133936"></a>

## FDataflowConstructionScene::GetMaterialsFromRenderingFacade

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 110 · prototype

```
TArray<UMaterialInterface * > FDataflowConstructionScene::GetMaterialsFromRenderingFacade(const GeometryCollection::Facades::FRenderingFacade & RenderingFacade,int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0132.md#sym-131030)

Комментарий исходника

```
Get the materials stored in the rendering facade for a speicfic mesh
```

<a id="sym-133937"></a>

## FDataflowConstructionScene::UpdateComponentsFromNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 113 · prototype

```
void FDataflowConstructionScene::UpdateComponentsFromNode(const UDataflowEdNode * Node,bool bWireframe)
```

[Разбор связанной реализации](symbols-0132.md#sym-131031)

Комментарий исходника

```
Build the primitive components from the dataflow graph selected node
```

<a id="sym-133938"></a>

## FDataflowConstructionScene::AddDynamicMeshComponent

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 116 · prototype

```
UE_API TObjectPtr<UDynamicMeshComponent> & FDataflowConstructionScene::AddDynamicMeshComponent(FDataflowRenderKey InKey,const FString & MeshName,UE::Geometry::FDynamicMesh3 && DynamicMesh,const TArray<UMaterialInterface * > & MaterialSet,const FTransform & InMeshTransform=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0132.md#sym-131019)

Комментарий исходника

```
Add a dynamic mesh component to the scene
```

<a id="sym-133939"></a>

## FDataflowConstructionScene::RemoveSceneComponent

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 120 · prototype

```
UE_API void FDataflowConstructionScene::RemoveSceneComponent(USelection * SelectedComponents,UPrimitiveComponent * PrimitiveComponent)
```

[Разбор связанной реализации](symbols-0132.md#sym-131017)

Комментарий исходника

```
Remove the scene component from selection and destroy it
```

<a id="sym-133940"></a>

## FDataflowConstructionScene::UpdateFloorVisibility

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionScene.h, строка 123 · prototype

```
void FDataflowConstructionScene::UpdateFloorVisibility()
```

[Разбор связанной реализации](symbols-0132.md#sym-131026)

Комментарий исходника

```
update floor visibility based on the view type
```

<a id="sym-133941"></a>

## FDataflowConstructionViewportClient::FDataflowConstructionViewportClient

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 26 · prototype

```
UE_API FDataflowConstructionViewportClient::FDataflowConstructionViewportClient(FEditorModeTools * InModeTools,TWeakPtr<FDataflowConstructionScene> InConstructionScenePtr,const bool bCouldTickScene,const TWeakPtr<SEditorViewport> InEditorViewportWidget=nullptr)
```

[Разбор связанной реализации](symbols-0132.md#sym-131084)

<a id="sym-133942"></a>

## FDataflowConstructionViewportClient::~FDataflowConstructionViewportClient

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 29 · prototype

```
UE_API FDataflowConstructionViewportClient::~FDataflowConstructionViewportClient()
```

[Разбор связанной реализации](symbols-0132.md#sym-131088)

<a id="sym-133943"></a>

## FDataflowConstructionViewportClient::SetConstructionViewMode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 31 · prototype

```
UE_API void FDataflowConstructionViewportClient::SetConstructionViewMode(const UE::Dataflow::IDataflowConstructionViewMode * InViewMode)
```

[Разбор связанной реализации](symbols-0132.md#sym-131105)

<a id="sym-133944"></a>

## FDataflowConstructionViewportClient::GetSelectedComponents

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 33 · prototype

```
UE_API USelection * FDataflowConstructionViewportClient::GetSelectedComponents() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131096)

<a id="sym-133945"></a>

## FDataflowConstructionViewportClient::SetDataflowEditorToolkit

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 36 · prototype

```
UE_API void FDataflowConstructionViewportClient::SetDataflowEditorToolkit(TWeakPtr<FDataflowEditorToolkit> DataflowToolkit)
```

[Разбор связанной реализации](symbols-0132.md#sym-131092)

Комментарий исходника

```
Set the data flow toolkit used to create the client
```

<a id="sym-133946"></a>

## FDataflowConstructionViewportClient::GetDataflowEditorToolkit

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 39 · function

```
const TWeakPtr<FDataflowEditorToolkit> & FDataflowConstructionViewportClient::GetDataflowEditorToolkit() const
```

Границы Ctags · строки 39–39

```
39 Возвращает DataflowEditorToolkitPtr
```

<a id="sym-133947"></a>

## FDataflowConstructionViewportClient::SetToolCommandList

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 42 · prototype

```
UE_API void FDataflowConstructionViewportClient::SetToolCommandList(TWeakPtr<FUICommandList> ToolCommandList)
```

[Разбор связанной реализации](symbols-0132.md#sym-131093)

Комментарий исходника

```
Set the tool command list
```

<a id="sym-133948"></a>

## FDataflowConstructionViewportClient::GetReferencerName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 45 · function

```
FString FDataflowConstructionViewportClient::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDataflowConstructionViewportClient". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает TEXT("FDataflowConstructionViewportClient")
```

<a id="sym-133949"></a>

## FDataflowConstructionViewportClient::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 47 · prototype

```
FDataflowConstructionViewportClient::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSelectionChangedMulticast,const TArray<UPrimitiveComponent * > &,const TArray<FDataflowBaseElement * > &)
```

Явное объявление · строки 47–47

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChangedMulticast,const TArray<UPrimitiveComponent * > &,const TArray<FDataflowBaseElement * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-133950"></a>

## FDataflowConstructionViewportClient::GetOverlayString

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 50 · prototype

```
UE_API FString FDataflowConstructionViewportClient::GetOverlayString() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131110)

<a id="sym-133951"></a>

## FDataflowConstructionViewportClient::GetToolWidgetMode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 53 · function

```
UE::Widget::EWidgetMode FDataflowConstructionViewportClient::GetToolWidgetMode() const
```

AST · строки 53–53

```
53 Возвращает WidgetMode
```

<a id="sym-133952"></a>

## FDataflowConstructionViewportClient::ShowMeshEdges

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 55 · prototype

```
UE_API void FDataflowConstructionViewportClient::ShowMeshEdges(bool bShow)
```

[Разбор связанной реализации](symbols-0132.md#sym-131095)

<a id="sym-133953"></a>

## FDataflowConstructionViewportClient::FocusViewportOnBoundingBox

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 57 · prototype

```
UE_API void FDataflowConstructionViewportClient::FocusViewportOnBoundingBox(const FBox & BoundingBox,bool bInstant)
```

[Разбор связанной реализации](symbols-0132.md#sym-131104)

<a id="sym-133954"></a>

## FDataflowConstructionViewportClient::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 62 · prototype

```
UE_API void FDataflowConstructionViewportClient::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0132.md#sym-131109)

Комментарий исходника

```
FGCObject
```

<a id="sym-133955"></a>

## FDataflowConstructionViewportClient::OnViewportClicked

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 67 · prototype

```
UE_API void FDataflowConstructionViewportClient::OnViewportClicked(HHitProxy * HitProxy)
```

[Разбор связанной реализации](symbols-0132.md#sym-131099)

Комментарий исходника

```
FDataflowEditorViewportClientBase
```

<a id="sym-133956"></a>

## FDataflowConstructionViewportClient::Tick

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 70 · prototype

```
UE_API void FDataflowConstructionViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0132.md#sym-131094)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-133957"></a>

## FDataflowConstructionViewportClient::InputKey

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 71 · prototype

```
UE_API bool FDataflowConstructionViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0132.md#sym-131097)

<a id="sym-133958"></a>

## FDataflowConstructionViewportClient::ProcessClick

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 72 · prototype

```
UE_API void FDataflowConstructionViewportClient::ProcessClick(FSceneView & View,HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

[Разбор связанной реализации](symbols-0132.md#sym-131098)

<a id="sym-133959"></a>

## FDataflowConstructionViewportClient::Draw

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 73 · prototype

```
UE_API void FDataflowConstructionViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0132.md#sym-131106)

<a id="sym-133960"></a>

## FDataflowConstructionViewportClient::DrawCanvas

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 74 · prototype

```
UE_API void FDataflowConstructionViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0132.md#sym-131107)

<a id="sym-133961"></a>

## FDataflowConstructionViewportClient::GetMinimumOrthoZoom

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 75 · prototype

```
UE_API float FDataflowConstructionViewportClient::GetMinimumOrthoZoom() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131108)

<a id="sym-133962"></a>

## FDataflowConstructionViewportClient::CanSetWidgetMode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 76 · prototype

```
UE_API bool FDataflowConstructionViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131090)

<a id="sym-133963"></a>

## FDataflowConstructionViewportClient::GetWidgetMode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 77 · prototype

```
UE_API UE::Widget::EWidgetMode FDataflowConstructionViewportClient::GetWidgetMode() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131089)

<a id="sym-133964"></a>

## FDataflowConstructionViewportClient::SetWidgetMode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 78 · prototype

```
UE_API void FDataflowConstructionViewportClient::SetWidgetMode(UE::Widget::EWidgetMode NewMode)
```

[Разбор связанной реализации](symbols-0132.md#sym-131091)

<a id="sym-133965"></a>

## FDataflowConstructionViewportClient::ShouldOrbitCamera

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 79 · prototype

```
UE_API bool FDataflowConstructionViewportClient::ShouldOrbitCamera() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131086)

<a id="sym-133966"></a>

## FDataflowConstructionViewportClient::UpdateFromSettings

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionViewportClient.h, строка 81 · prototype

```
UE_API void FDataflowConstructionViewportClient::UpdateFromSettings()
```

[Разбор связанной реализации](symbols-0132.md#sym-131087)

<a id="sym-133967"></a>

## UE::Dataflow::IDataflowConstructionVisualization::~IDataflowConstructionVisualization

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionVisualization.h, строка 21 · prototype

```
UE::Dataflow::IDataflowConstructionVisualization::~IDataflowConstructionVisualization()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-133968"></a>

## UE::Dataflow::IDataflowConstructionVisualization::GetName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionVisualization.h, строка 23 · prototype

```
FName UE::Dataflow::IDataflowConstructionVisualization::GetName() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-133969"></a>

## UE::Dataflow::IDataflowConstructionVisualization::ExtendViewportShowMenu

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionVisualization.h, строка 24 · function

```
void UE::Dataflow::IDataflowConstructionVisualization::ExtendViewportShowMenu(const TSharedPtr<FDataflowConstructionViewportClient> & ViewportClient,FMenuBuilder & MenuBuilder)
```

Границы Ctags · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-133970"></a>

## UE::Dataflow::IDataflowConstructionVisualization::Draw

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionVisualization.h, строка 25 · function

```
void UE::Dataflow::IDataflowConstructionVisualization::Draw(const FDataflowConstructionScene * ConstructionScene,FPrimitiveDrawInterface * PDI,const FSceneView * View=nullptr)
```

Границы Ctags · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-133971"></a>

## UE::Dataflow::IDataflowConstructionVisualization::DrawCanvas

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionVisualization.h, строка 26 · function

```
void UE::Dataflow::IDataflowConstructionVisualization::DrawCanvas(const FDataflowConstructionScene * ConstructionScene,FCanvas * Canvas,const FSceneView * SceneView)
```

Границы Ctags · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-133972"></a>

## UE::Dataflow::FDataflowConstructionVisualizationRegistry::GetInstance

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionVisualization.h, строка 34 · prototype

```
FDataflowConstructionVisualizationRegistry & UE::Dataflow::FDataflowConstructionVisualizationRegistry::GetInstance()
```

[Разбор связанной реализации](symbols-0132.md#sym-131111)

Комментарий исходника

```
FLazySingleton
```

<a id="sym-133973"></a>

## UE::Dataflow::FDataflowConstructionVisualizationRegistry::TearDown

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionVisualization.h, строка 35 · prototype

```
void UE::Dataflow::FDataflowConstructionVisualizationRegistry::TearDown()
```

[Разбор связанной реализации](symbols-0132.md#sym-131112)

<a id="sym-133974"></a>

## UE::Dataflow::FDataflowConstructionVisualizationRegistry::RegisterVisualization

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionVisualization.h, строка 37 · prototype

```
void UE::Dataflow::FDataflowConstructionVisualizationRegistry::RegisterVisualization(TUniquePtr<IDataflowConstructionVisualization> && Visualization)
```

[Разбор связанной реализации](symbols-0132.md#sym-131113)

<a id="sym-133975"></a>

## UE::Dataflow::FDataflowConstructionVisualizationRegistry::DeregisterVisualization

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionVisualization.h, строка 38 · prototype

```
void UE::Dataflow::FDataflowConstructionVisualizationRegistry::DeregisterVisualization(const FName & VisualizationName)
```

[Разбор связанной реализации](symbols-0132.md#sym-131114)

<a id="sym-133976"></a>

## UE::Dataflow::FDataflowConstructionVisualizationRegistry::GetVisualizations

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionVisualization.h, строка 40 · prototype

```
const TMap<FName,TUniquePtr<IDataflowConstructionVisualization>> & UE::Dataflow::FDataflowConstructionVisualizationRegistry::GetVisualizations() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131115)

<a id="sym-133977"></a>

## UE::Dataflow::FDataflowConstructionVisualizationRegistry::GetVisualization

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowConstructionVisualization.h, строка 41 · prototype

```
const IDataflowConstructionVisualization * UE::Dataflow::FDataflowConstructionVisualizationRegistry::GetVisualization(const FName & VisualizationOption) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131116)

<a id="sym-133978"></a>

## UDataflowEditor::UDataflowEditor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditor.h, строка 70 · prototype

```
UE_API UDataflowEditor::UDataflowEditor()
```

[Разбор связанной реализации](symbols-0132.md#sym-131118)

<a id="sym-133979"></a>

## UDataflowEditor::CreateToolkit

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditor.h, строка 73 · prototype

```
UE_API TSharedPtr<FBaseAssetToolkit> UDataflowEditor::CreateToolkit()
```

[Разбор связанной реализации](symbols-0132.md#sym-131119)

Комментарий исходника

```
UBaseCharacterFXEditor interface
```

<a id="sym-133980"></a>

## UDataflowEditor::Initialize

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditor.h, строка 76 · prototype

```
UE_API void UDataflowEditor::Initialize(const TArray<TObjectPtr<UObject>> & InObjects,const TSubclassOf<AActor> & InPreviewClass={})
```

[Разбор связанной реализации](symbols-0132.md#sym-131121)

Комментарий исходника

```
Initialize editor contents given a list of objects
```

<a id="sym-133981"></a>

## UDataflowEditor::UpdateTerminalContents

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditor.h, строка 79 · prototype

```
UE_API void UDataflowEditor::UpdateTerminalContents(const UE::Dataflow::FTimestamp TimeStamp)
```

[Разбор связанной реализации](symbols-0132.md#sym-131125)

Комментарий исходника

```
Update the terminal contents
```

<a id="sym-133982"></a>

## UDataflowEditor::UpdateEditorContent

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditor.h, строка 82 · prototype

```
UE_API void UDataflowEditor::UpdateEditorContent()
```

[Разбор связанной реализации](symbols-0132.md#sym-131122)

Комментарий исходника

```
Update the editor content
```

<a id="sym-133983"></a>

## UDataflowEditor::GetEditorContent

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditor.h, строка 85 · function

```
TObjectPtr<UDataflowBaseContent> & UDataflowEditor::GetEditorContent()
```

Границы Ctags · строки 85–85

```
85 Возвращает EditorContent
```

<a id="sym-133984"></a>

## UDataflowEditor::GetEditorContent

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditor.h, строка 86 · function

```
const TObjectPtr<UDataflowBaseContent> & UDataflowEditor::GetEditorContent() const
```

Границы Ctags · строки 86–86

```
86 Возвращает EditorContent
```

<a id="sym-133985"></a>

## UDataflowEditor::GetTerminalContents

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditor.h, строка 89 · function

```
TArray<TObjectPtr<UDataflowBaseContent>> & UDataflowEditor::GetTerminalContents()
```

Границы Ctags · строки 89–89

```
89 Возвращает TerminalContents
```

<a id="sym-133986"></a>

## UDataflowEditor::GetTerminalContents

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditor.h, строка 90 · function

```
const TArray<TObjectPtr<UDataflowBaseContent>> & UDataflowEditor::GetTerminalContents() const
```

Границы Ctags · строки 90–90

```
90 Возвращает TerminalContents
```

<a id="sym-133987"></a>

## UDataflowEditor::GetToolCategories

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditor.h, строка 93 · function

```
const TArray<FName> & UDataflowEditor::GetToolCategories() const
```

Границы Ctags · строки 93–93

```
93 Возвращает ToolCategories
```

<a id="sym-133988"></a>

## UDataflowEditor::FindEditorSettings

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditor.h, строка 97 · function

```
const T * UDataflowEditor::FindEditorSettings() const
```

AST · строки 97–107

```
99 Перебор — for (const UDataflowEditorSettings* Settings : EditorSettings)
101   Если (const T* TypedSettings = Cast<T>(Settings))
103     Возвращает TypedSettings
106 Возвращает nullptr
```

<a id="sym-133989"></a>

## UDataflowEditor::RegisterToolCategories

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditor.h, строка 110 · function

```
void UDataflowEditor::RegisterToolCategories(const TArray<FName> & InToolCategrories)
```

Выполняет присваивание ToolCategories из InToolCategrories. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–110

```
110 Записывает в ToolCategories значение InToolCategrories
```

<a id="sym-133990"></a>

## UDataflowEditor::AddEditorSettings

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditor.h, строка 113 · prototype

```
UE_API void UDataflowEditor::AddEditorSettings(const UDataflowEditorSettings * Settings)
```

[Разбор связанной реализации](symbols-0132.md#sym-131120)

Комментарий исходника

```
set the settings for this editor - this needs to be called before initialize for it to be applied
```

<a id="sym-133991"></a>

## UDataflowEditor::RemoveTerminalContents

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditor.h, строка 122 · prototype

```
UE_API void UDataflowEditor::RemoveTerminalContents(const TSharedPtr<UE::Dataflow::FGraph> & DataflowGraph,ValidTerminalsType & ValidTerminals)
```

[Разбор связанной реализации](symbols-0132.md#sym-131123)

Комментарий исходника

```
Remove invalid terminal contents from the container
```

<a id="sym-133992"></a>

## UDataflowEditor::AddTerminalContents

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditor.h, строка 125 · prototype

```
UE_API void UDataflowEditor::AddTerminalContents(const TSharedPtr<UE::Dataflow::FGraph> & DataflowGraph,ValidTerminalsType & ValidTerminals)
```

[Разбор связанной реализации](symbols-0132.md#sym-131124)

Комментарий исходника

```
Add valid terminal nodes to the container
```

<a id="sym-133993"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditor.h, строка 146 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataflowEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-133994"></a>

## FDataflowEditorCommandsImpl::FDataflowEditorCommandsImpl

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 35 · prototype

```
FDataflowEditorCommandsImpl::FDataflowEditorCommandsImpl()
```

[Разбор связанной реализации](symbols-0132.md#sym-131136)

<a id="sym-133995"></a>

## FDataflowEditorCommandsImpl::~FDataflowEditorCommandsImpl

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 40 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDataflowEditorCommandsImpl::~FDataflowEditorCommandsImpl()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-133996"></a>

## FDataflowEditorCommandsImpl::FDataflowEditorCommandsImpl

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 41 · prototype

```
FDataflowEditorCommandsImpl::FDataflowEditorCommandsImpl(const FDataflowEditorCommandsImpl &)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-133997"></a>

## FDataflowEditorCommandsImpl::FDataflowEditorCommandsImpl

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 42 · prototype

```
FDataflowEditorCommandsImpl::FDataflowEditorCommandsImpl(FDataflowEditorCommandsImpl &&)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-133998"></a>

## FDataflowEditorCommandsImpl::operator =

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 43 · prototype

```
FDataflowEditorCommandsImpl & FDataflowEditorCommandsImpl::operator =(const FDataflowEditorCommandsImpl &)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-133999"></a>

## FDataflowEditorCommandsImpl::operator =

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 44 · prototype

```
FDataflowEditorCommandsImpl & FDataflowEditorCommandsImpl::operator =(FDataflowEditorCommandsImpl &&)
```

Явное объявление · строки 44–44

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-134000"></a>

## FDataflowEditorCommandsImpl::RegisterCommands

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 48 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FDataflowEditorCommandsImpl::RegisterCommands()
```

[Разбор связанной реализации](symbols-0132.md#sym-131137)

Комментарий исходника

```
TBaseCharacterFXEditorCommands<> interface
```


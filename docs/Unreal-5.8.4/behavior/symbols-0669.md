# Записи 668001–669000

[По модулям](README.md) · [Предыдущий том](symbols-0668.md) · [Следующий том](symbols-0670.md)

<a id="sym-668001"></a>

## UUVLayoutToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 36 · function

```
UMultiSelectionMeshEditingTool * UUVLayoutToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 36–39

```
38 Возвращает NewObject<UUVLayoutTool>(SceneState.ToolManager)
```

<a id="sym-668002"></a>

## UUVLayoutToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 41 · function

```
bool UUVLayoutToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 41–46

```
43 Возвращает UMultiSelectionMeshEditingToolBuilder::CanBuildTool(SceneState) && SceneState.TargetManager->CountSelectedAndTargetableWithPredicate(SceneState, GetTargetRequirements(), [](UActorComponent& Component) { return ToolBuilderUtil::ComponentTypeCouldHaveUVs(Component); }) > 0
```

<a id="sym-668003"></a>

## UUVLayoutToolBuilder::CanBuildTool::__anon4c3e93dc0102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 45 · function

```
UUVLayoutToolBuilder::CanBuildTool::__anon4c3e93dc0102(UActorComponent& Component)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — []
45 Возвращает ToolBuilderUtil::ComponentTypeCouldHaveUVs(Component)
```

<a id="sym-668004"></a>

## UUVLayoutToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 48 · function

```
const FToolTargetTypeRequirements & UUVLayoutToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 48–57

```
50 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UMeshDescriptionProvider::StaticClass(), UMeshDescriptionCommitter::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass() });
56 Возвращает TypeRequirements
```

<a id="sym-668005"></a>

## UUVLayoutTool::UUVLayoutTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 63 · function

```
UUVLayoutTool::UUVLayoutTool()
```

AST · строки 63–65

```
64 Пустое тело функции.
```

<a id="sym-668006"></a>

## UUVLayoutTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 67 · function

```
void UUVLayoutTool::Setup()
```

AST · строки 67–126

```
69 Вызывает UInteractiveTool::Setup()
72 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
74   Вызывает UE::ToolTarget::HideSourceObject(Targets[ComponentIdx])
78 Если (Targets.Num() == 1)
80   Записывает в UVChannelProperties значение NewObject<UMeshUVChannelProperties>(this)
81   Вызывает UVChannelProperties->RestoreProperties(this)
82   Вызывает UVChannelProperties->Initialize(UE::ToolTarget::GetMeshDescription(Targets[0]), false)
83   Вызывает UVChannelProperties->ValidateSelection(true)
84   Вызывает AddToolPropertySource(UVChannelProperties)
85   Вызывает UVChannelProperties->WatchProperty(UVChannelProperties->UVChannel, [this](const FString& NewValue) { MaterialSettings->UpdateUVChannels(UVChannelProperties->UVChannelNamesList.IndexOfByKey(UVChannelProperties->UVChannel), UVChannelProperties->UVChannelNamesList); UpdateVisualization(); })
93 Записывает в BasicProperties значение NewObject<UUVLayoutProperties>(this)
94 Вызывает BasicProperties->RestoreProperties(this)
95 Записывает в BasicProperties->bUDIMCVAREnabled значение false
96 Записывает в BasicProperties->bEnableUDIMLayout значение false
97 Вызывает AddToolPropertySource(BasicProperties)
99 Записывает в MaterialSettings значение NewObject<UExistingMeshMaterialProperties>(this)
100 Вызывает MaterialSettings->RestoreProperties(this)
101 Вызывает AddToolPropertySource(MaterialSettings)
104 Если (Targets.Num() == 1)
106   Записывает в UVLayoutView значение NewObject<UUVLayoutPreview>(this)
107   Вызывает UVLayoutView->CreateInWorld(GetTargetWorld())
109   Объявляет — const FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Targets[0]);
110   Вызывает UVLayoutView->SetSourceMaterials(MaterialSet)
112   Объявляет — const AActor* Actor = UE::ToolTarget::GetTargetActor(Targets[0]);
113   Вызывает UVLayoutView->SetSourceWorldPosition( Actor->GetTransform(), Actor->GetComponentsBoundingBox())
117   Вызывает UVLayoutView->Settings->RestoreProperties(this)
118   Вызывает AddToolPropertySource(UVLayoutView->Settings)
121 Вызывает UpdateVisualization()
123 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "UV Layout"))
124 Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnStartUVLayoutTool", "Transform/Rotate/Scale existing UV Charts using various strategies"), EToolMessageLevel::UserNotification)
```

<a id="sym-668007"></a>

## UUVLayoutTool::Setup::__anon4c3e93dc0202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 86 · function

```
UUVLayoutTool::Setup::__anon4c3e93dc0202(const FString& NewValue)
```

Лямбда AST · строки 86–90

```
85 Захват лямбды — [this]
87 Вызывает MaterialSettings->UpdateUVChannels(UVChannelProperties->UVChannelNamesList.IndexOfByKey(UVChannelProperties->UVChannel), UVChannelProperties->UVChannelNamesList)
89 Вызывает UpdateVisualization()
```

<a id="sym-668008"></a>

## UUVLayoutTool::UpdateNumPreviews

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 129 · function

```
void UUVLayoutTool::UpdateNumPreviews()
```

AST · строки 129–177

```
131 Объявляет — const int32 CurrentNumPreview = Previews.Num();
132 Объявляет — const int32 TargetNumPreview = Targets.Num();
133 Если (TargetNumPreview < CurrentNumPreview)
135   Цикл — for (int32 PreviewIdx = CurrentNumPreview - 1; PreviewIdx >= TargetNumPreview; PreviewIdx--)
137     Вызывает Previews[PreviewIdx]->Cancel()
139   Вызывает Previews.SetNum(TargetNumPreview)
140   Вызывает OriginalDynamicMeshes.SetNum(TargetNumPreview)
141   Вызывает Factories.SetNum(TargetNumPreview)
143 Иначе
145   Вызывает OriginalDynamicMeshes.SetNum(TargetNumPreview)
146   Вызывает Factories.SetNum(TargetNumPreview)
147   Цикл — for (int32 PreviewIdx = CurrentNumPreview; PreviewIdx < TargetNumPreview; PreviewIdx++)
149     Записывает в OriginalDynamicMeshes[PreviewIdx] значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>()
150     Записывает в *OriginalDynamicMeshes[PreviewIdx] значение UE::ToolTarget::GetDynamicMeshCopy(Targets[PreviewIdx])
152     Записывает в Factories[PreviewIdx] значение NewObject<UUVLayoutOperatorFactory>()
153     Записывает в Factories[PreviewIdx]->OriginalMesh значение OriginalDynamicMeshes[PreviewIdx]
154     Записывает в Factories[PreviewIdx]->Settings значение BasicProperties
155     Записывает в Factories[PreviewIdx]->TargetTransform значение (FTransform) UE::ToolTarget::GetLocalToWorldTransform(Targets[PreviewIdx])
156     Записывает в Factories[PreviewIdx]->GetSelectedUVChannel значение [this]() { return GetSelectedUVChannel(); }
158     Объявляет — UMeshOpPreviewWithBackgroundCompute* Preview = Previews.Add_GetRef(NewObject<UMeshOpPreviewWithBackgroundCompute>(Factories[PreviewIdx], "Preview"));
159     Вызывает Preview->Setup(GetTargetWorld(), Factories[PreviewIdx])
160     Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Preview->PreviewMesh, Targets[PreviewIdx])
162     Объявляет — const FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Targets[PreviewIdx]);
163     Вызывает Preview->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()) )
166     Вызывает Preview->PreviewMesh->UpdatePreview(OriginalDynamicMeshes[PreviewIdx].Get())
167     Вызывает Preview->PreviewMesh->SetTransform((FTransform) UE::ToolTarget::GetLocalToWorldTransform(Targets[PreviewIdx]))
169     Вызывает Preview->OnMeshUpdated.AddLambda([this](UMeshOpPreviewWithBackgroundCompute* Compute) { OnPreviewMeshUpdated(Compute); })
174     Вызывает Preview->SetVisibility(true)
```

<a id="sym-668009"></a>

## UUVLayoutTool::UpdateNumPreviews::__anon4c3e93dc0302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 156 · function

```
UUVLayoutTool::UpdateNumPreviews::__anon4c3e93dc0302()
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — [this]
156 Возвращает GetSelectedUVChannel()
```

<a id="sym-668010"></a>

## UUVLayoutTool::UpdateNumPreviews::__anon4c3e93dc0402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 170 · function

```
UUVLayoutTool::UpdateNumPreviews::__anon4c3e93dc0402(UMeshOpPreviewWithBackgroundCompute* Compute)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [this]
171 Вызывает OnPreviewMeshUpdated(Compute)
```

<a id="sym-668011"></a>

## UUVLayoutTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 180 · function

```
void UUVLayoutTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 180–210

```
182 Если (UVLayoutView)
184   Вызывает UVLayoutView->Settings->SaveProperties(this)
185   Вызывает UVLayoutView->Disconnect()
188 Вызывает BasicProperties->SaveProperties(this)
189 Вызывает MaterialSettings->SaveProperties(this)
192 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
194   Вызывает UE::ToolTarget::ShowSourceObject(Targets[ComponentIdx])
197 Объявляет — TArray<FDynamicMeshOpResult> Results;
198 Перебор — for (UMeshOpPreviewWithBackgroundCompute* Preview : Previews)
200   Вызывает Results.Emplace(Preview->Shutdown())
202 Если (ShutdownType == EToolShutdownType::Accept)
204   Вызывает GenerateAsset(Results)
206 Цикл — for (int32 TargetIndex = 0; TargetIndex < Targets.Num(); ++TargetIndex)
208   Записывает в Factories[TargetIndex] значение nullptr
```

<a id="sym-668012"></a>

## UUVLayoutTool::GetSelectedUVChannel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 212 · function

```
int32 UUVLayoutTool::GetSelectedUVChannel() const
```

AST · строки 212–215

```
214 Возвращает UVChannelProperties ? UVChannelProperties->GetSelectedChannelIndex(true) : 0
```

<a id="sym-668013"></a>

## UUVLayoutTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 218 · function

```
void UUVLayoutTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 218–227

```
220 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
222 Если (UVLayoutView)
224   Вызывает UVLayoutView->Render(RenderAPI)
```

<a id="sym-668014"></a>

## UUVLayoutTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 229 · function

```
void UUVLayoutTool::OnTick(float DeltaTime)
```

AST · строки 229–242

```
231 Перебор — for (UMeshOpPreviewWithBackgroundCompute* Preview : Previews)
233   Вызывает Preview->Tick(DeltaTime)
236 Если (UVLayoutView)
238   Вызывает UVLayoutView->OnTick(DeltaTime)
```

<a id="sym-668015"></a>

## UUVLayoutTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 246 · function

```
void UUVLayoutTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 246–261

```
248 Если (PropertySet == BasicProperties || PropertySet == UVChannelProperties)
250   Вызывает UpdateNumPreviews()
251   Перебор — for (UMeshOpPreviewWithBackgroundCompute* Preview : Previews)
253     Вызывает Preview->InvalidateResult()
256 Иначе
256   Если (PropertySet == MaterialSettings)
259     Вызывает UpdatePreviewMaterial()
```

<a id="sym-668016"></a>

## UUVLayoutTool::OnPreviewMeshUpdated

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 264 · function

```
void UUVLayoutTool::OnPreviewMeshUpdated(UMeshOpPreviewWithBackgroundCompute * Compute)
```

AST · строки 264–276

```
266 Если (UVLayoutView)
268   Объявляет — FDynamicMesh3 ResultMesh;
269   Если (Compute->GetCurrentResultCopy(ResultMesh, false) == false)
271     Завершает вызов без значения
273   Вызывает UVLayoutView->UpdateUVMesh(&ResultMesh, GetSelectedUVChannel())
```

<a id="sym-668017"></a>

## UUVLayoutTool::UpdatePreviewMaterial

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 278 · function

```
void UUVLayoutTool::UpdatePreviewMaterial()
```

AST · строки 278–287

```
280 Вызывает MaterialSettings->UpdateMaterials()
281 Вызывает UpdateNumPreviews()
282 Цикл — for (int PreviewIdx = 0; PreviewIdx < Previews.Num(); PreviewIdx++)
284   Объявляет — UMeshOpPreviewWithBackgroundCompute* Preview = Previews[PreviewIdx];
285   Записывает в Preview->OverrideMaterial значение MaterialSettings->GetActiveOverrideMaterial()
```

<a id="sym-668018"></a>

## UUVLayoutTool::UpdateVisualization

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 289 · function

```
void UUVLayoutTool::UpdateVisualization()
```

AST · строки 289–297

```
291 Вызывает UpdatePreviewMaterial()
293 Перебор — for (UMeshOpPreviewWithBackgroundCompute* Preview : Previews)
295   Вызывает Preview->InvalidateResult()
```

<a id="sym-668019"></a>

## UUVLayoutTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 299 · function

```
bool UUVLayoutTool::CanAccept() const
```

AST · строки 299–309

```
301 Перебор — for (const UMeshOpPreviewWithBackgroundCompute* Preview : Previews)
303   Если (!Preview->HaveValidResult())
305     Возвращает false
308 Возвращает Super::CanAccept()
```

<a id="sym-668020"></a>

## UUVLayoutTool::GenerateAsset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVLayoutTool.cpp, строка 312 · function

```
void UUVLayoutTool::GenerateAsset(const TArray<FDynamicMeshOpResult> & Results)
```

AST · строки 312–326

```
314 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("UVLayoutToolTransactionName", "UV Layout Tool"))
316 Вызывает check(Results.Num() == Targets.Num())
318 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
320   Объявляет — const FDynamicMesh3* DynamicMesh = Results[ComponentIdx].Mesh.Get();
321   Вызывает check(DynamicMesh != nullptr)
322   Вызывает UE::ToolTarget::CommitDynamicMeshUVUpdate(Targets[ComponentIdx], DynamicMesh)
325 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-668021"></a>

## UUVProjectionToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 38 · function

```
USingleTargetWithSelectionTool * UUVProjectionToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 38–41

```
40 Возвращает NewObject<UUVProjectionTool>(SceneState.ToolManager)
```

<a id="sym-668022"></a>

## UUVProjectionToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 43 · function

```
bool UUVProjectionToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 43–48

```
45 Возвращает USingleTargetWithSelectionToolBuilder::CanBuildTool(SceneState) && SceneState.TargetManager->CountSelectedAndTargetableWithPredicate(SceneState, GetTargetRequirements(), [](UActorComponent& Component) { return ToolBuilderUtil::ComponentTypeCouldHaveUVs(Component); }) > 0
```

<a id="sym-668023"></a>

## UUVProjectionToolBuilder::CanBuildTool::__anon1617f51b0102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 47 · function

```
UUVProjectionToolBuilder::CanBuildTool::__anon1617f51b0102(UActorComponent& Component)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — []
47 Возвращает ToolBuilderUtil::ComponentTypeCouldHaveUVs(Component)
```

<a id="sym-668024"></a>

## UUVProjectionToolEditActions::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 54 · function

```
void UUVProjectionToolEditActions::PostAction(EUVProjectionToolActions Action)
```

AST · строки 54–60

```
56 Если (ParentTool.IsValid())
58   Вызывает ParentTool->RequestAction(Action)
```

<a id="sym-668025"></a>

## UUVProjectionTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 69 · function

```
void UUVProjectionTool::Setup()
```

AST · строки 69–225

```
71 Вызывает UInteractiveTool::Setup()
73 Вызывает UE::ToolTarget::HideSourceObject(Target)
75 Записывает в BasicProperties значение NewObject<UUVProjectionToolProperties>(this)
76 Вызывает BasicProperties->RestoreProperties(this)
77 Вызывает BasicProperties->GetOnModified().AddLambda([this](UObject*, FProperty*) { Preview->InvalidateResult(); })
80 Вызывает InitializeMesh()
83 Вызывает UpdateNumPreviews()
85 Записывает в UVChannelProperties значение NewObject<UMeshUVChannelProperties>(this)
86 Вызывает UVChannelProperties->RestoreProperties(this)
87 Вызывает UVChannelProperties->Initialize(InputMesh.Get(), false)
88 Вызывает UVChannelProperties->ValidateSelection(true)
89 Вызывает UVChannelProperties->WatchProperty(UVChannelProperties->UVChannel, [this](const FString& NewValue) { MaterialSettings->UpdateUVChannels(UVChannelProperties->UVChannelNamesList.IndexOfByKey(UVChannelProperties->UVChannel), UVChannelProperties->UVChannelNamesList); Preview->InvalidateResult(); OnMaterialSettingsChanged(); })
97 Записывает в MaterialSettings значение NewObject<UExistingMeshMaterialProperties>(this)
98 Вызывает MaterialSettings->RestoreProperties(this)
99 Вызывает MaterialSettings->GetOnModified().AddLambda([this](UObject*, FProperty*) { OnMaterialSettingsChanged(); })
104 Записывает в EditActions значение NewObject<UUVProjectionToolEditActions>(this)
105 Вызывает EditActions->Initialize(this)
107 Вызывает AddToolPropertySource(UVChannelProperties)
108 Вызывает AddToolPropertySource(BasicProperties)
109 Вызывает AddToolPropertySource(EditActions)
110 Вызывает AddToolPropertySource(MaterialSettings)
112 Вызывает OnMaterialSettingsChanged()
115 Записывает в ProjectionShapeVisualizer.LineColor значение FLinearColor::Red
116 Записывает в ProjectionShapeVisualizer.LineThickness значение 2.0
119 Объявляет — FTransform3d GizmoPositionWorld(WorldBounds.Center());
120 Записывает в TransformProxy значение NewObject<UTransformProxy>(this)
121 Вызывает TransformProxy->SetTransform((FTransform)GizmoPositionWorld)
122 Вызывает TransformProxy->OnTransformChanged.AddUObject(this, &UUVProjectionTool::TransformChanged)
124 Записывает в TransformGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo( GetToolManager(), ETransformGizmoSubElements::StandardTranslateRotate, this)
126 Вызывает TransformGizmo->SetActiveTarget(TransformProxy, GetToolManager())
128 Записывает в InitialDimensions значение BasicProperties->Dimensions
129 Записывает в bInitialProportionalDimensions значение BasicProperties->bProportionalDimensions
130 Записывает в InitialTransform значение TransformGizmo->GetGizmoTransform()
132 Вызывает ApplyInitializationMode()
135 Объявляет — auto OnProportionalDimensionsChanged = [this](bool bNewValue) { if (bNewValue) { CachedDimensions = BasicProperties->Dimensions; } bTransformModified = true; };
141 Объявляет — auto ApplyProportionalDimensions = [this](FVector& NewVector, FVector& CachedVector) { // Determines which component of the vector is being changed by looking at which component is // most different from the previous values const FVector Difference = NewVector - CachedVector; const int32 DifferenceMaxElementIndex = MaxAbsElementIndex(Difference); // Readability aliases const double& NewComponent = NewVector[DifferenceMaxElementIndex]; const double& ChangedComponent = CachedVector[DifferenceMaxElementIndex]; // If the component we are changing is 0 (or very close to it), then just set all components to new component, // effectively setting the vector's direction to (1, 1, 1) and scaling according to the new value const double ScaleFactor = NewComponent / ChangedComponent; NewVector = FMath::Abs(ChangedComponent) < UE_KINDA_SMALL_NUMBER ? FVector(NewComponent) : CachedVector * ScaleFactor; CachedVector = NewVector; };
160 Записывает в DimensionsWatcher значение BasicProperties->WatchProperty(BasicProperties->Dimensions, [this, &ApplyProportionalDimensions](FVector) { if (BasicProperties->bProportionalDimensions) { ApplyProportionalDimensions(BasicProperties->Dimensions, CachedDimensions); BasicProperties->SilentUpdateWatcherAtIndex(DimensionsWatcher); } bTransformModified = true; })
170 Записывает в DimensionsModeWatcher значение BasicProperties->WatchProperty(BasicProperties->bProportionalDimensions, OnProportionalDimensionsChanged)
171 Вызывает BasicProperties->WatchProperty(BasicProperties->Initialization, [this](EUVProjectionToolInitializationMode NewMode) { OnInitializationModeChanged(); })
172 Вызывает BasicProperties->SilentUpdateWatched()
174 Вызывает OnProportionalDimensionsChanged(true)
177 Записывает в bTransformModified значение false
181 Записывает в SetPlaneCtrlClickBehaviorTarget значение MakeUnique<FSelectClickedAction>()
182 Записывает в SetPlaneCtrlClickBehaviorTarget->SnapManager значение USceneSnappingManager::Find(GetToolManager())
183 Записывает в SetPlaneCtrlClickBehaviorTarget->OnClickedPositionFunc значение [this](const FHitResult& Hit) { UpdatePlaneFromClick(FVector3d(Hit.ImpactPoint), FVector3d(Hit.ImpactNormal), SetPlaneCtrlClickBehaviorTarget->bShiftModifierToggle); }
187 Вызывает SetPlaneCtrlClickBehaviorTarget->InvisibleComponentsToHitTest.Add(UE::ToolTarget::GetTargetComponent(Target))
188 Записывает в ClickToSetPlaneBehavior значение NewObject<USingleClickInputBehavior>()
189 Записывает в ClickToSetPlaneBehavior->ModifierCheckFunc значение FInputDeviceState::IsCtrlKeyDown
191 Вызывает ClickToSetPlaneBehavior->Modifiers.RegisterModifier(-1, FInputDeviceState::IsCtrlKeyDown)
192 Вызывает ClickToSetPlaneBehavior->Modifiers.RegisterModifier(FSelectClickedAction::ShiftModifier, FInputDeviceState::IsShiftKeyDown)
193 Вызывает ClickToSetPlaneBehavior->Initialize(SetPlaneCtrlClickBehaviorTarget.Get())
194 Вызывает AddInputBehavior(ClickToSetPlaneBehavior)
196 Если (HasGeometrySelection())
198   Записывает в GeometrySelectionVizProperties значение NewObject<UGeometrySelectionVisualizationProperties>(this)
199   Вызывает GeometrySelectionVizProperties->RestoreProperties(this)
200   Вызывает AddToolPropertySource(GeometrySelectionVizProperties)
201   Вызывает GeometrySelectionVizProperties->Initialize(this)
202   Записывает в GeometrySelectionVizProperties->bEnableShowTriangleROIBorder значение true
203   Записывает в GeometrySelectionVizProperties->SelectionElementType значение static_cast<EGeometrySelectionElementType>(GeometrySelection.ElementType)
204   Записывает в GeometrySelectionVizProperties->SelectionTopologyType значение static_cast<EGeometrySelectionTopologyType>(GeometrySelection.TopologyType)
206   Записывает в GeometrySelectionViz значение NewObject<UPreviewGeometry>(this)
207   Вызывает GeometrySelectionViz->CreateInWorld(GetTargetWorld(), WorldTransform)
208   Вызывает UE::Geometry::InitializeGeometrySelectionVisualization( GeometrySelectionViz, GeometrySelectionVizProperties, *InputMesh, GeometrySelection, nullptr, nullptr, TriangleROI.Get())
219 Вызывает Preview->InvalidateResult()
221 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "UV Projection"))
222 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("UVProjectionToolDescription", "Generate UVs for a Mesh by projecting onto simple geometric shapes. Ctrl+click to reposition shape. Shift+Ctrl+click to reposition shape without reorienting. Face selections can be made in the PolyEdit and TriEdit Tools. "), EToolMessageLevel::UserNotification)
```

<a id="sym-668026"></a>

## UUVProjectionTool::Setup::__anon1617f51b0202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 77 · function

```
UUVProjectionTool::Setup::__anon1617f51b0202(UObject*, FProperty*)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [this]
77 Вызывает Preview->InvalidateResult()
```

<a id="sym-668027"></a>

## UUVProjectionTool::Setup::__anon1617f51b0302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 90 · function

```
UUVProjectionTool::Setup::__anon1617f51b0302(const FString& NewValue)
```

Лямбда AST · строки 90–95

```
89 Захват лямбды — [this]
91 Вызывает MaterialSettings->UpdateUVChannels(UVChannelProperties->UVChannelNamesList.IndexOfByKey(UVChannelProperties->UVChannel), UVChannelProperties->UVChannelNamesList)
93 Вызывает Preview->InvalidateResult()
94 Вызывает OnMaterialSettingsChanged()
```

<a id="sym-668028"></a>

## UUVProjectionTool::Setup::__anon1617f51b0402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 100 · function

```
UUVProjectionTool::Setup::__anon1617f51b0402(UObject*, FProperty*)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [this]
101 Вызывает OnMaterialSettingsChanged()
```

<a id="sym-668029"></a>

## UUVProjectionTool::Setup::__anon1617f51b0502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 136 · function

```
UUVProjectionTool::Setup::__anon1617f51b0502(bool bNewValue)
```

Лямбда AST · строки 136–139

```
135 Захват лямбды — [this]
137 Если (bNewValue)
137   Записывает в CachedDimensions значение BasicProperties->Dimensions
138 Записывает в bTransformModified значение true
```

<a id="sym-668030"></a>

## UUVProjectionTool::Setup::__anon1617f51b0602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 142 · function

```
UUVProjectionTool::Setup::__anon1617f51b0602(FVector& NewVector, FVector& CachedVector)
```

Лямбда AST · строки 142–157

```
141 Захват лямбды — [this]
145 Объявляет — const FVector Difference = NewVector - CachedVector;
146 Объявляет — const int32 DifferenceMaxElementIndex = MaxAbsElementIndex(Difference);
149 Объявляет — const double& NewComponent = NewVector[DifferenceMaxElementIndex];
150 Объявляет — const double& ChangedComponent = CachedVector[DifferenceMaxElementIndex];
154 Объявляет — const double ScaleFactor = NewComponent / ChangedComponent;
155 Записывает в NewVector значение FMath::Abs(ChangedComponent) < UE_KINDA_SMALL_NUMBER ? FVector(NewComponent) : CachedVector * ScaleFactor
156 Записывает в CachedVector значение NewVector
```

<a id="sym-668031"></a>

## UUVProjectionTool::Setup::__anon1617f51b0702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 161 · function

```
UUVProjectionTool::Setup::__anon1617f51b0702(FVector)
```

Лямбда AST · строки 161–169

```
160 Захват лямбды — [this, &ApplyProportionalDimensions]
162 Если (BasicProperties->bProportionalDimensions)
164   Вызывает ApplyProportionalDimensions(BasicProperties->Dimensions, CachedDimensions)
165   Вызывает BasicProperties->SilentUpdateWatcherAtIndex(DimensionsWatcher)
168 Записывает в bTransformModified значение true
```

<a id="sym-668032"></a>

## UUVProjectionTool::Setup::__anon1617f51b0802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 171 · function

```
UUVProjectionTool::Setup::__anon1617f51b0802(EUVProjectionToolInitializationMode NewMode)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — [this]
171 Вызывает OnInitializationModeChanged()
```

<a id="sym-668033"></a>

## UUVProjectionTool::Setup::__anon1617f51b0902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 184 · function

```
UUVProjectionTool::Setup::__anon1617f51b0902(const FHitResult& Hit)
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — [this]
185 Вызывает UpdatePlaneFromClick(FVector3d(Hit.ImpactPoint), FVector3d(Hit.ImpactNormal), SetPlaneCtrlClickBehaviorTarget->bShiftModifierToggle)
```

<a id="sym-668034"></a>

## UUVProjectionTool::UpdateNumPreviews

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 228 · function

```
void UUVProjectionTool::UpdateNumPreviews()
```

AST · строки 228–250

```
230 Записывает в OperatorFactory значение NewObject<UUVProjectionOperatorFactory>()
231 Записывает в OperatorFactory->Tool значение this
233 Записывает в Preview значение NewObject<UMeshOpPreviewWithBackgroundCompute>(OperatorFactory)
234 Вызывает Preview->Setup(GetTargetWorld(), OperatorFactory)
235 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Preview->PreviewMesh, Target)
236 Вызывает Preview->OnMeshUpdated.AddUObject(this, &UUVProjectionTool::OnMeshUpdated)
237 Вызывает Preview->PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
239 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target, false);
240 Вызывает Preview->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()) )
243 Вызывает Preview->PreviewMesh->UpdatePreview(InputMesh.Get())
244 Вызывает Preview->PreviewMesh->SetTransform((FTransform)WorldTransform)
246 Вызывает Preview->SetVisibility(true)
248 Записывает в EdgeRenderer значение NewObject<UPreviewGeometry>(this)
249 Вызывает EdgeRenderer->CreateInWorld(GetTargetWorld(), (FTransform)WorldTransform)
```

<a id="sym-668035"></a>

## UUVProjectionTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 253 · function

```
void UUVProjectionTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 253–290

```
255 Вызывает UVChannelProperties->SaveProperties(this)
256 Записывает в BasicProperties->SavedDimensions значение BasicProperties->Dimensions
257 Записывает в BasicProperties->bSavedProportionalDimensions значение BasicProperties->bProportionalDimensions
258 Записывает в BasicProperties->SavedTransform значение TransformGizmo->GetGizmoTransform()
259 Вызывает BasicProperties->SaveProperties(this)
260 Вызывает MaterialSettings->SaveProperties(this)
262 Вызывает EdgeRenderer->Disconnect()
265 Вызывает UE::ToolTarget::ShowSourceObject(Target)
267 Объявляет — FDynamicMeshOpResult Result = Preview->Shutdown();
268 Если (ShutdownType == EToolShutdownType::Accept)
270   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("UVProjectionToolTransactionName", "Project UVs"))
271   Объявляет — FDynamicMesh3* NewDynamicMesh = Result.Mesh.Get();
272   Если (ensure(NewDynamicMesh))
274     Вызывает UE::ToolTarget::CommitDynamicMeshUVUpdate(Target, NewDynamicMesh)
277   Если (HasGeometrySelection())
279     Вызывает UE::Geometry::SetToolOutputGeometrySelectionForTarget(this, Target, GetGeometrySelection())
282   Вызывает GetToolManager()->EndUndoTransaction()
285 Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyAllGizmosByOwner(this)
286 Записывает в TransformGizmo значение nullptr
287 Записывает в TransformProxy значение nullptr
289 Вызывает Super::OnShutdown(ShutdownType)
```

<a id="sym-668036"></a>

## UUVProjectionTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 293 · function

```
void UUVProjectionTool::RequestAction(EUVProjectionToolActions ActionType)
```

AST · строки 293–301

```
295 Если (bHavePendingAction)
297   Завершает вызов без значения
299 Записывает в PendingAction значение ActionType
300 Записывает в bHavePendingAction значение true
```

<a id="sym-668037"></a>

## UUVProjectionOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 305 · function

```
TUniquePtr<FDynamicMeshOperator> UUVProjectionOperatorFactory::MakeNewOperator()
```

AST · строки 305–328

```
307 Объявляет — TUniquePtr<FUVProjectionOp> Op = MakeUnique<FUVProjectionOp>();
308 Записывает в Op->ProjectionMethod значение Tool->BasicProperties->ProjectionType
310 Записывает в Op->MeshToProjectionSpace значение Tool->WorldTransform
311 Записывает в Op->ProjectionBox значение Tool->GetProjectionBox()
312 Записывает в Op->CylinderSplitAngle значение Tool->BasicProperties->CylinderSplitAngle
313 Записывает в Op->BlendWeight значение Tool->BasicProperties->ExpMapNormalBlending
314 Записывает в Op->SmoothingRounds значение Tool->BasicProperties->ExpMapSmoothingSteps
315 Записывает в Op->SmoothingAlpha значение Tool->BasicProperties->ExpMapSmoothingAlpha
317 Записывает в Op->UVRotationAngleDeg значение Tool->BasicProperties->Rotation
318 Записывает в Op->UVScale значение (FVector2f)Tool->BasicProperties->Scale
319 Записывает в Op->UVTranslate значение (FVector2f)Tool->BasicProperties->Translation
321 Записывает в Op->OriginalMesh значение Tool->InputMesh
322 Записывает в Op->TriangleROI значение Tool->TriangleROI
323 Записывает в Op->UseUVLayer значение Tool->UVChannelProperties->GetSelectedChannelIndex(true)
325 Вызывает Op->SetResultTransform(Tool->WorldTransform)
327 Возвращает Op
```

<a id="sym-668038"></a>

## UUVProjectionTool::InitializeMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 333 · function

```
void UUVProjectionTool::InitializeMesh()
```

AST · строки 333–366

```
335 Записывает в InputMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>()
336 Записывает в *InputMesh значение UE::ToolTarget::GetDynamicMeshCopy(Target)
337 Записывает в WorldTransform значение UE::ToolTarget::GetLocalToWorldTransform(Target)
340 Записывает в TriangleROI значение MakeShared<TArray<int32>, ESPMode::ThreadSafe>()
341 Если (HasGeometrySelection())
343   Объявляет — const FGeometrySelection& InputSelection = GetGeometrySelection();
344   Вызывает UE::Geometry::EnumerateSelectionTriangles(InputSelection, *InputMesh, [&](int32 TriangleID) { TriangleROI->Add(TriangleID); })
346   Вызывает TriangleROISet.Append(*TriangleROI)
348 Записывает в VertexROI значение MakeShared<TArray<int32>, ESPMode::ThreadSafe>()
349 Вызывает UE::Geometry::TriangleToVertexIDs(InputMesh.Get(), *TriangleROI, *VertexROI)
351 Записывает в InputMeshROISpatial значение MakeShared<FDynamicMeshAABBTree3, ESPMode::ThreadSafe>(InputMesh.Get(), false)
352 Если (TriangleROI->Num() > 0)
354   Вызывает InputMeshROISpatial->Build(*TriangleROI)
356 Иначе
358   Вызывает InputMeshROISpatial->Build()
361 Записывает в WorldBounds значение (VertexROI->Num() > 0) ? FAxisAlignedBox3d::MakeBoundsFromIndices(*VertexROI, [this](int32 Index) { return WorldTransform.TransformPosition(InputMesh->GetVertex(Index)); }) : FAxisAlignedBox3d::MakeBoundsFromIndices(InputMesh->VertexIndicesItr(), [this](int32 Index) { return WorldTransform.TransformPosition(InputMesh->GetVertex(Index)); })
365 Записывает в BasicProperties->Dimensions значение (FVector)WorldBounds.Diagonal()
```

<a id="sym-668039"></a>

## UUVProjectionTool::InitializeMesh::__anon1617f51b0a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 345 · function

```
UUVProjectionTool::InitializeMesh::__anon1617f51b0a02(int32 TriangleID)
```

Лямбда AST · строки 345–345

```
345 Захват лямбды — [&]
345 Вызывает TriangleROI->Add(TriangleID)
```

<a id="sym-668040"></a>

## UUVProjectionTool::InitializeMesh::__anon1617f51b0b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 362 · function

```
UUVProjectionTool::InitializeMesh::__anon1617f51b0b02(int32 Index)
```

Лямбда AST · строки 362–362

```
362 Захват лямбды — [this]
362 Возвращает WorldTransform.TransformPosition(InputMesh->GetVertex(Index))
```

<a id="sym-668041"></a>

## UUVProjectionTool::InitializeMesh::__anon1617f51b0c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 363 · function

```
UUVProjectionTool::InitializeMesh::__anon1617f51b0c02(int32 Index)
```

Лямбда AST · строки 363–363

```
363 Захват лямбды — [this]
363 Возвращает WorldTransform.TransformPosition(InputMesh->GetVertex(Index))
```

<a id="sym-668042"></a>

## UUVProjectionTool::GetProjectionBox

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 370 · function

```
FOrientedBox3d UUVProjectionTool::GetProjectionBox() const
```

AST · строки 370–375

```
372 Объявляет — const FFrame3d BoxFrame(TransformProxy->GetTransform());
373 Объявляет — const FVector3d BoxDimensions = 0.5 * BasicProperties->Dimensions;
374 Возвращает FOrientedBox3d(BoxFrame, BoxDimensions)
```

<a id="sym-668043"></a>

## UUVProjectionTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 379 · function

```
void UUVProjectionTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 379–415

```
381 Записывает в ProjectionShapeVisualizer.bDepthTested значение false
382 Вызывает ProjectionShapeVisualizer.BeginFrame(RenderAPI, CameraState)
384 Объявляет — UE::Geometry::FOrientedBox3d PrimBox = GetProjectionBox();
385 Объявляет — FVector MinCorner = (FVector)-PrimBox.Extents;
386 Объявляет — FVector MaxCorner = (FVector)PrimBox.Extents;
387 Объявляет — float Width = MaxCorner.X - MinCorner.X;
388 Объявляет — float Depth = MaxCorner.Y - MinCorner.Y;
389 Объявляет — float Height = MaxCorner.Z - MinCorner.Z;
391 Объявляет — FTransform UseTransform = PrimBox.Frame.ToFTransform();
392 Если (BasicProperties->ProjectionType == EUVProjectionMethod::Cylinder)
394   Вызывает UseTransform.SetScale3D(FVector(Width, Depth, 1.0f))
396 Вызывает ProjectionShapeVisualizer.SetTransform(UseTransform)
398 Выбор ветви — switch (BasicProperties->ProjectionType)
400   Ветка EUVProjectionMethod::Box
401     Вызывает ProjectionShapeVisualizer.DrawWireBox(FBox(MinCorner, MaxCorner))
402     Выходит из ближайшего цикла или switch — break;
403   Ветка EUVProjectionMethod::Cylinder
404     Вызывает ProjectionShapeVisualizer.DrawWireCylinder(FVector(0, 0, -Height*0.5f), FVector(0, 0, 1), 0.5f, Height, 16)
405     Выходит из ближайшего цикла или switch — break;
406   Ветка EUVProjectionMethod::Plane
407     Вызывает ProjectionShapeVisualizer.DrawSquare(FVector(0, 0, 0), FVector(Width, 0, 0), FVector(0, Depth, 0))
408     Выходит из ближайшего цикла или switch — break;
409   Ветка EUVProjectionMethod::ExpMap
410     Вызывает ProjectionShapeVisualizer.DrawSquare(FVector(0, 0, 0), FVector(Width, 0, 0), FVector(0, Depth, 0))
411     Выходит из ближайшего цикла или switch — break;
414 Вызывает ProjectionShapeVisualizer.EndFrame()
```

<a id="sym-668044"></a>

## UUVProjectionTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 417 · function

```
void UUVProjectionTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 417–432

```
419 Если (PropertySet == BasicProperties && BasicProperties->bProportionalDimensions)
425   Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
426   Если (StructProperty != nullptr && StructProperty->Struct->GetName() == FString("Vector"))
428     Записывает в CachedDimensions значение BasicProperties->Dimensions
429     Вызывает BasicProperties->SilentUpdateWatcherAtIndex(DimensionsWatcher)
```

<a id="sym-668045"></a>

## UUVProjectionTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 434 · function

```
void UUVProjectionTool::OnTick(float DeltaTime)
```

AST · строки 434–446

```
436 Вызывает Super::OnTick(DeltaTime)
438 Если (bHavePendingAction)
440   Вызывает ApplyAction(PendingAction)
441   Записывает в bHavePendingAction значение false
442   Записывает в PendingAction значение EUVProjectionToolActions::NoAction
445 Вызывает Preview->Tick(DeltaTime)
```

<a id="sym-668046"></a>

## UUVProjectionTool::OnMaterialSettingsChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 450 · function

```
void UUVProjectionTool::OnMaterialSettingsChanged()
```

AST · строки 450–463

```
452 Вызывает MaterialSettings->UpdateMaterials()
454 Объявляет — UMaterialInterface* OverrideMaterial = MaterialSettings->GetActiveOverrideMaterial();
455 Если (OverrideMaterial != nullptr)
457   Записывает в Preview->OverrideMaterial значение OverrideMaterial
459 Иначе
461   Записывает в Preview->OverrideMaterial значение nullptr
```

<a id="sym-668047"></a>

## UUVProjectionTool::OnMeshUpdated

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 466 · function

```
void UUVProjectionTool::OnMeshUpdated(UMeshOpPreviewWithBackgroundCompute * PreviewCompute)
```

AST · строки 466–498

```
468 Объявляет — const FColor UVSeamColor(15, 240, 15);
469 Объявляет — const float UVSeamThickness = 2.0f;
470 Объявляет — const float UVSeamDepthBias = 0.1f * (float)(WorldBounds.DiagonalLength() * 0.01);
472 Объявляет — const FDynamicMesh3* UseMesh = Preview->PreviewMesh->GetMesh();
473 Объявляет — const FDynamicMeshUVOverlay* UVOverlay = UseMesh->Attributes()->GetUVLayer(UVChannelProperties->GetSelectedChannelIndex(true));
474 Объявляет — auto AppendSeamEdge = [UseMesh, UVSeamColor, UVSeamThickness, UVSeamDepthBias](int32 eid, TArray<FRenderableLine>& LinesOut) { FVector3d A, B; UseMesh->GetEdgeV(eid, A, B); LinesOut.Add(FRenderableLine((FVector)A, (FVector)B, UVSeamColor, UVSeamThickness, UVSeamDepthBias)); };
479 Если (TriangleROI->Num() > 0)
481   Вызывает EdgeRenderer->CreateOrUpdateLineSet(TEXT("UVSeams"), UseMesh->MaxEdgeID(), [&](int32 eid, TArray<FRenderableLine>& LinesOut) { FIndex2i EdgeT = UseMesh->GetEdgeT(eid); if (UseMesh->IsEdge(eid) && TriangleROISet.Contains(EdgeT.A) && TriangleROISet.Contains(EdgeT.B) && UVOverlay->IsSeamEdge(eid)) { AppendSeamEdge(eid, LinesOut); } }, 1)
489 Иначе
491   Вызывает EdgeRenderer->CreateOrUpdateLineSet(TEXT("UVSeams"), UseMesh->MaxEdgeID(), [&](int32 eid, TArray<FRenderableLine>& LinesOut) { if (UseMesh->IsEdge(eid) && UVOverlay->IsSeamEdge(eid)) { AppendSeamEdge(eid, LinesOut); } }, 1)
```

<a id="sym-668048"></a>

## UUVProjectionTool::OnMeshUpdated::__anon1617f51b0d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 474 · function

```
UUVProjectionTool::OnMeshUpdated::__anon1617f51b0d02(int32 eid, TArray<FRenderableLine>& LinesOut)
```

Лямбда AST · строки 474–478

```
474 Захват лямбды — [UseMesh, UVSeamColor, UVSeamThickness, UVSeamDepthBias]
475 Объявляет — FVector3d A, B;
476 Вызывает UseMesh->GetEdgeV(eid, A, B)
477 Вызывает LinesOut.Add(FRenderableLine((FVector)A, (FVector)B, UVSeamColor, UVSeamThickness, UVSeamDepthBias))
```

<a id="sym-668049"></a>

## UUVProjectionTool::OnMeshUpdated::__anon1617f51b0e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 481 · function

```
UUVProjectionTool::OnMeshUpdated::__anon1617f51b0e02(int32 eid, TArray<FRenderableLine>& LinesOut)
```

Лямбда AST · строки 481–487

```
481 Захват лямбды — [&]
482 Объявляет — FIndex2i EdgeT = UseMesh->GetEdgeT(eid);
483 Если (UseMesh->IsEdge(eid) && TriangleROISet.Contains(EdgeT.A) && TriangleROISet.Contains(EdgeT.B) && UVOverlay->IsSeamEdge(eid))
485   Вызывает AppendSeamEdge(eid, LinesOut)
```

<a id="sym-668050"></a>

## UUVProjectionTool::OnMeshUpdated::__anon1617f51b0f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 491 · function

```
UUVProjectionTool::OnMeshUpdated::__anon1617f51b0f02(int32 eid, TArray<FRenderableLine>& LinesOut)
```

Лямбда AST · строки 491–496

```
491 Захват лямбды — [&]
492 Если (UseMesh->IsEdge(eid) && UVOverlay->IsSeamEdge(eid))
494   Вызывает AppendSeamEdge(eid, LinesOut)
```

<a id="sym-668051"></a>

## UUVProjectionTool::UpdatePlaneFromClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 501 · function

```
void UUVProjectionTool::UpdatePlaneFromClick(const FVector3d & Position,const FVector3d & Normal,bool bTransitionOnly)
```

AST · строки 501–512

```
503 Объявляет — FFrame3d CurrentFrame(TransformProxy->GetTransform());
504 Записывает в CurrentFrame.Origin значение Position
505 Если (bTransitionOnly == false)
507   Вызывает CurrentFrame.AlignAxis(2, Normal)
509 Вызывает TransformGizmo->SetNewGizmoTransform(CurrentFrame.ToFTransform())
510 Вызывает Preview->InvalidateResult()
511 Записывает в bTransformModified значение true
```

<a id="sym-668052"></a>

## UUVProjectionTool::TransformChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 515 · function

```
void UUVProjectionTool::TransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

AST · строки 515–519

```
517 Вызывает Preview->InvalidateResult()
518 Записывает в bTransformModified значение true
```

<a id="sym-668053"></a>

## UUVProjectionTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 522 · function

```
bool UUVProjectionTool::CanAccept() const
```

AST · строки 522–529

```
524 Если (!Preview->HaveValidResult())
526   Возвращает false
528 Возвращает Super::CanAccept()
```

<a id="sym-668054"></a>

## UUVProjectionTool::OnInitializationModeChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 533 · function

```
void UUVProjectionTool::OnInitializationModeChanged()
```

AST · строки 533–541

```
535 Объявляет — bool bWasTransformModified = bTransformModified;
536 Если (!bTransformModified)
538   Вызывает ApplyInitializationMode()
539   Записывает в bTransformModified значение bWasTransformModified
```

<a id="sym-668055"></a>

## UUVProjectionTool::ApplyInitializationMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 544 · function

```
void UUVProjectionTool::ApplyInitializationMode()
```

AST · строки 544–570

```
547 Выбор ветви — switch (BasicProperties->Initialization)
549   Ветка EUVProjectionToolInitializationMode::Default
550     Записывает в BasicProperties->Dimensions значение InitialDimensions
551     Вызывает TransformGizmo->SetNewGizmoTransform(InitialTransform)
552     Выходит из ближайшего цикла или switch — break;
554   Ветка EUVProjectionToolInitializationMode::UsePrevious
556     Объявляет — bool bHavePrevious = (BasicProperties->SavedDimensions != FVector::ZeroVector);
557     Записывает в BasicProperties->Dimensions значение (bHavePrevious) ? BasicProperties->SavedDimensions : InitialDimensions
558     Вызывает TransformGizmo->SetNewGizmoTransform( (bHavePrevious) ? BasicProperties->SavedTransform : InitialTransform)
560     Выходит из ближайшего цикла или switch — break;
562   Ветка EUVProjectionToolInitializationMode::AutoFit
563     Вызывает ApplyAction_AutoFit(false)
564     Выходит из ближайшего цикла или switch — break;
566   Ветка EUVProjectionToolInitializationMode::AutoFitAlign
567     Вызывает ApplyAction_AutoFit(true)
568     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-668056"></a>

## UUVProjectionTool::ApplyAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 574 · function

```
void UUVProjectionTool::ApplyAction(EUVProjectionToolActions ActionType)
```

AST · строки 574–590

```
576 Выбор ветви — switch (ActionType)
578   Ветка EUVProjectionToolActions::AutoFit
579     Вызывает ApplyAction_AutoFit(false)
580     Выходит из ближайшего цикла или switch — break;
581   Ветка EUVProjectionToolActions::AutoFitAlign
582     Вызывает ApplyAction_AutoFit(true)
583     Выходит из ближайшего цикла или switch — break;
584   Ветка EUVProjectionToolActions::Reset
585     Вызывает ApplyAction_Reset()
586     Выходит из ближайшего цикла или switch — break;
587   Ветка EUVProjectionToolActions::NoAction
588     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-668057"></a>

## UUVProjectionTool::ApplyAction_AutoFit

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 593 · function

```
void UUVProjectionTool::ApplyAction_AutoFit(bool bAlign)
```

AST · строки 593–667

```
596 Объявляет — FFrame3d AlignFrame(TransformGizmo->GetGizmoTransform());
598 Объявляет — TArray<FVector3d> Points;
599 Если (VertexROI->Num() > 0)
601   Вызывает CollectVertexPositions(*InputMesh, *VertexROI, Points)
603 Иначе
605   Вызывает CollectVertexPositions(*InputMesh, InputMesh->VertexIndicesItr(), Points)
609 Если (bAlign)
611   Если (BasicProperties->ProjectionType == EUVProjectionMethod::Plane || BasicProperties->ProjectionType == EUVProjectionMethod::Box || BasicProperties->ProjectionType == EUVProjectionMethod::Cylinder)
614     Объявляет — UE::Geometry::FOrientedBox3d MinBoundingBox;
615     Объявляет — FMinVolumeBox3d MinBoxCalc;
616     Объявляет — bool bMinBoxOK = MinBoxCalc.SolveSubsample(Points.Num(), 1000, [&](int32 Index) { return WorldTransform.TransformPosition(Points[Index]); }, false, nullptr);
618     Если (bMinBoxOK && MinBoxCalc.IsSolutionAvailable())
620       Вызывает MinBoxCalc.GetResult(MinBoundingBox)
622     Иначе
624       Записывает в MinBoundingBox значение UE::Geometry::FOrientedBox3d(WorldBounds)
627     Записывает в AlignFrame значение MinBoundingBox.Frame
629   Иначе
629     Если (BasicProperties->ProjectionType == EUVProjectionMethod::ExpMap)
631       Объявляет — int32 VertexID;
632       Если (TriangleROI->Num() > 0)
634         Вызывает FDynamicMeshUVEditor::EstimateGeodesicCenterFrameVertex(*InputMesh, *TriangleROI, AlignFrame, VertexID)
635         Вызывает AlignFrame.Transform(WorldTransform)
637       Иначе
639         Вызывает FDynamicMeshUVEditor::EstimateGeodesicCenterFrameVertex(*InputMesh, AlignFrame, VertexID)
640         Вызывает AlignFrame.Transform(WorldTransform)
646 Объявляет — FAxisAlignedBox3d FitBounds = FAxisAlignedBox3d::MakeBoundsFromIndices(Points.Num(), [this, &Points, &AlignFrame](int32 Index) { return AlignFrame.ToFramePoint(WorldTransform.TransformPosition(Points[Index])); } );
650 Если (BasicProperties->ProjectionType == EUVProjectionMethod::Plane || BasicProperties->ProjectionType == EUVProjectionMethod::Box || BasicProperties->ProjectionType == EUVProjectionMethod::Cylinder)
652   Объявляет — FVector3d ShiftCenter = AlignFrame.FromFramePoint(FitBounds.Center());
653   Записывает в AlignFrame.Origin значение ShiftCenter
655 Записывает в BasicProperties->Dimensions значение 2.0f * (FVector)FitBounds.Extents()
656 Если (DimensionsWatcher >= 0)
658   Вызывает BasicProperties->SilentUpdateWatcherAtIndex(DimensionsWatcher)
660 Если (DimensionsModeWatcher >= 0)
662   Вызывает BasicProperties->SilentUpdateWatcherAtIndex(DimensionsModeWatcher)
666 Вызывает TransformGizmo->SetNewGizmoTransform(AlignFrame.ToFTransform())
```

<a id="sym-668058"></a>

## UUVProjectionTool::ApplyAction_AutoFit::__anon1617f51b1002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 617 · function

```
UUVProjectionTool::ApplyAction_AutoFit::__anon1617f51b1002(int32 Index)
```

Лямбда AST · строки 617–617

```
617 Захват лямбды — [&]
617 Возвращает WorldTransform.TransformPosition(Points[Index])
```

<a id="sym-668059"></a>

## UUVProjectionTool::ApplyAction_AutoFit::__anon1617f51b1102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 647 · function

```
UUVProjectionTool::ApplyAction_AutoFit::__anon1617f51b1102(int32 Index)
```

Лямбда AST · строки 647–648

```
646 Захват лямбды — [this, &Points, &AlignFrame]
648 Возвращает AlignFrame.ToFramePoint(WorldTransform.TransformPosition(Points[Index]))
```

<a id="sym-668060"></a>

## UUVProjectionTool::ApplyAction_Reset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/UVProjectionTool.cpp, строка 671 · function

```
void UUVProjectionTool::ApplyAction_Reset()
```

AST · строки 671–676

```
673 Объявляет — bool bWasTransformModified = bTransformModified;
674 Вызывает ApplyInitializationMode()
675 Записывает в bTransformModified значение bWasTransformModified
```

<a id="sym-668061"></a>

## UWeldMeshEdgesToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 29 · function

```
USingleTargetWithSelectionTool * UWeldMeshEdgesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 29–32

```
31 Возвращает NewObject<UWeldMeshEdgesTool>(SceneState.ToolManager)
```

<a id="sym-668062"></a>

## FWeldMeshEdgesOp::FWeldMeshEdgesOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 68 · function

```
FWeldMeshEdgesOp::FWeldMeshEdgesOp()
```

AST · строки 68–68

```
68 Инициализирует — : FDynamicMeshOperator()
68 Пустое тело функции.
```

<a id="sym-668063"></a>

## FWeldMeshEdgesOp::CalculateResult

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 70 · function

```
void FWeldMeshEdgesOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 70–180

```
73 Объявляет — auto SetAttributeWeldOptions = [this](FSplitAttributeWelder& SplitAttributeWelder) { constexpr float DegToRad = static_cast<float>(UE_PI / 180.f); SplitAttributeWelder.UVDistSqrdThreshold = SplitUVThreshold * SplitUVThreshold; SplitAttributeWelder.NormalVecDotThreshold = FMath::Abs(1.f - FMath::Cos( DegToRad * SplitNormalThreshold)); SplitAttributeWelder.TangentVecDotThreshold = FMath::Abs(1.f - FMath::Cos( DegToRad * SplitTangentsThreshold)); SplitAttributeWelder.ColorDistSqrdThreshold = SplitColorThreshold * SplitColorThreshold; };
83 Если ((Progress && Progress->Cancelled()) || !SourceMesh)
85   Завершает вызов без значения
88 Если (SourceMesh->TriangleCount() == 0 || SourceMesh->VertexCount() == 0)
90   Завершает вызов без значения
93 Вызывает ResultMesh->Copy(*SourceMesh, true, true, true, true)
95 Если (bSplitBowties)
97   Объявляет — FDynamicMeshEditor Editor(ResultMesh.Get());
98   Объявляет — FDynamicMeshEditResult EditResult;
99   Если (SelectedEdges.IsEmpty())
101     Вызывает Editor.SplitBowties(EditResult)
103   Иначе
106     Перебор — for (int32 EID : SelectedEdges)
108       Объявляет — FIndex2i EdgeV = ResultMesh->GetEdgeV(EID);
109       Цикл — for (int32 SubIdx = 0; SubIdx < 2; ++SubIdx)
111         Вызывает Editor.SplitBowties(EdgeV[SubIdx], EditResult)
118 Объявляет — bool bWasCleanMesh = ResultMesh->CheckValidity(FDynamicMesh3::FValidityOptions(), EValidityCheckFailMode::ReturnOnly);
120 Записывает в InitialNumBoundaryEdges значение 0
121 Перебор — for (int eid : SourceMesh->BoundaryEdgeIndicesItr())
123   Операция — InitialNumBoundaryEdges++
125 Записывает в FinalNumBoundaryEdges значение InitialNumBoundaryEdges
127 Объявляет — FMergeCoincidentMeshEdges Merger(ResultMesh.Get());
128 Если (!SelectedEdges.IsEmpty())
130   Записывает в Merger.EdgesToMerge значение &SelectedEdges
132 Записывает в Merger.MergeVertexTolerance значение Tolerance
133 Записывает в Merger.MergeSearchTolerance значение 2 * Merger.MergeVertexTolerance
134 Записывает в Merger.OnlyUniquePairs значение bOnlyUnique
135 Записывает в Merger.bWeldAttrsOnMergedEdges значение (WeldAttributeMode == EWeldAttributeMode::OnWeldedMeshEdgesOnly)
136 Вызывает SetAttributeWeldOptions(Merger.SplitAttributeWelder)
138 Объявляет — bool bOK = Merger.Apply();
139 Записывает в FinalNumBoundaryEdges значение Merger.FinalNumBoundaryEdges
141 Если (bOK && Merger.FinalNumBoundaryEdges > 0 && bResolveTJunctions)
143   Объявляет — FMeshResolveTJunctions Resolver(ResultMesh.Get());
144   Записывает в Resolver.DistanceTolerance значение 2 * Tolerance
145   Объявляет — bool bResolveOK = Resolver.Apply();
147   Если (bResolveOK && Resolver.NumSplitEdges > 0)
149     Объявляет — FMergeCoincidentMeshEdges SecondPassMerger(ResultMesh.Get());
150     Записывает в SecondPassMerger.MergeVertexTolerance значение Tolerance
151     Записывает в SecondPassMerger.MergeSearchTolerance значение 2 * SecondPassMerger.MergeVertexTolerance
152     Записывает в SecondPassMerger.OnlyUniquePairs значение bOnlyUnique
153     Записывает в SecondPassMerger.bWeldAttrsOnMergedEdges значение (WeldAttributeMode == EWeldAttributeMode::OnWeldedMeshEdgesOnly)
154     Вызывает SetAttributeWeldOptions(SecondPassMerger.SplitAttributeWelder)
156     Записывает в bOK значение SecondPassMerger.Apply()
157     Записывает в FinalNumBoundaryEdges значение SecondPassMerger.FinalNumBoundaryEdges
161 Если (WeldAttributeMode == EWeldAttributeMode::OnFullMesh)
163   Объявляет — FSplitAttributeWelder AttributeWelder;
164   Вызывает SetAttributeWeldOptions(AttributeWelder)
165   Вызывает AttributeWelder.WeldSplitElements(*ResultMesh.Get())
168 Объявляет — FDynamicMesh3::FValidityOptions UseValidityCheck = (bWasCleanMesh) ? FDynamicMesh3::FValidityOptions() : FDynamicMesh3::FValidityOptions::Permissive();
170 Если (bOK == false)
172   Вызывает ResultMesh->Copy(*SourceMesh, true, true, true, true)
173   Записывает в FinalNumBoundaryEdges значение InitialNumBoundaryEdges
175 Иначе
175   Если (ResultMesh->CheckValidity(UseValidityCheck, EValidityCheckFailMode::ReturnOnly) == false)
177     Вызывает ResultMesh->Copy(*SourceMesh, true, true, true, true)
178     Записывает в FinalNumBoundaryEdges значение InitialNumBoundaryEdges
```

<a id="sym-668064"></a>

## FWeldMeshEdgesOp::CalculateResult::__anon8144fd740102

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 74 · function

```
FWeldMeshEdgesOp::CalculateResult::__anon8144fd740102(FSplitAttributeWelder& SplitAttributeWelder)
```

Лямбда AST · строки 74–81

```
73 Захват лямбды — [this]
75 Объявляет — constexpr float DegToRad = static_cast<float>(UE_PI / 180.f);
77 Записывает в SplitAttributeWelder.UVDistSqrdThreshold значение SplitUVThreshold * SplitUVThreshold
78 Записывает в SplitAttributeWelder.NormalVecDotThreshold значение FMath::Abs(1.f - FMath::Cos( DegToRad * SplitNormalThreshold))
79 Записывает в SplitAttributeWelder.TangentVecDotThreshold значение FMath::Abs(1.f - FMath::Cos( DegToRad * SplitTangentsThreshold))
80 Записывает в SplitAttributeWelder.ColorDistSqrdThreshold значение SplitColorThreshold * SplitColorThreshold
```

<a id="sym-668065"></a>

## FWeldMeshEdgesOp::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 182 · function

```
void FWeldMeshEdgesOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–185

```
184 Записывает в ResultTransform значение Transform
```

<a id="sym-668066"></a>

## UWeldMeshEdgesOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 190 · function

```
TUniquePtr<FDynamicMeshOperator> UWeldMeshEdgesOperatorFactory::MakeNewOperator()
```

AST · строки 190–196

```
192 Вызывает check(WeldMeshEdgesTool)
193 Объявляет — TUniquePtr<FWeldMeshEdgesOp> MeshOp = MakeUnique<FWeldMeshEdgesOp>();
194 Вызывает WeldMeshEdgesTool->UpdateOpParameters(*MeshOp)
195 Возвращает MeshOp
```

<a id="sym-668067"></a>

## UWeldMeshEdgesTool::UWeldMeshEdgesTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 206 · function

```
UWeldMeshEdgesTool::UWeldMeshEdgesTool()
```

AST · строки 206–209

```
208 Вызывает SetToolDisplayName(LOCTEXT("WeldMeshEdgesToolName", "Weld Edges"))
```

<a id="sym-668068"></a>

## UWeldMeshEdgesTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 213 · function

```
void UWeldMeshEdgesTool::Setup()
```

AST · строки 213–303

```
215 Вызывает UInteractiveTool::Setup()
217 Объявляет — static FGetMeshParameters GetMeshParams;
218 Записывает в GetMeshParams.bWantMeshTangents значение true
219 Записывает в SourceMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(UE::ToolTarget::GetDynamicMeshCopy(Target, GetMeshParams))
222 Если (HasGeometrySelection())
224   Объявляет — const FGeometrySelection& InputSelection = GetGeometrySelection();
226   Вызывает UE::Geometry::EnumerateSelectionEdges(InputSelection, *SourceMesh, [&](const int32 EdgeID) { SelectedEdges.Add(EdgeID); })
230 Объявляет — FTransform MeshTransform = (FTransform)UE::ToolTarget::GetLocalToWorldTransform(Target);
232 Записывает в OperatorFactory значение NewObject<UWeldMeshEdgesOperatorFactory>(this)
233 Записывает в OperatorFactory->WeldMeshEdgesTool значение this
235 Записывает в PreviewCompute значение NewObject<UMeshOpPreviewWithBackgroundCompute>(OperatorFactory)
236 Вызывает PreviewCompute->Setup(GetTargetWorld(), OperatorFactory)
237 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewCompute->PreviewMesh, Target)
240 Вызывает PreviewCompute->PreviewMesh->SetTransform(MeshTransform)
241 Вызывает PreviewCompute->PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::ExternallyProvided)
242 Вызывает PreviewCompute->PreviewMesh->UpdatePreview(SourceMesh.Get())
244 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
245 Вызывает PreviewCompute->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()) )
248 Вызывает PreviewCompute->SetVisibility(true)
249 Вызывает UE::ToolTarget::HideSourceObject(Target)
252 Записывает в Settings значение NewObject<UWeldMeshEdgesToolProperties>(this)
253 Вызывает Settings->RestoreProperties(this)
254 Вызывает AddToolPropertySource(Settings)
255 Вызывает Settings->WatchProperty(Settings->Tolerance, [this](float) { PreviewCompute->InvalidateResult(); })
256 Вызывает Settings->WatchProperty(Settings->bOnlyUnique, [this](bool) { PreviewCompute->InvalidateResult(); })
257 Вызывает Settings->WatchProperty(Settings->bResolveTJunctions, [this](bool) { PreviewCompute->InvalidateResult(); })
258 Вызывает Settings->WatchProperty(Settings->bSplitBowties, [this](bool) { PreviewCompute->InvalidateResult(); })
259 Вызывает Settings->WatchProperty(Settings->AttrWeldingMode, [this](EWeldMeshEdgesAttributeUIMode) { PreviewCompute->InvalidateResult(); })
260 Вызывает Settings->WatchProperty(Settings->SplitUVThreshold, [this](float) { PreviewCompute->InvalidateResult(); })
261 Вызывает Settings->WatchProperty(Settings->SplitColorThreshold, [this](float) { PreviewCompute->InvalidateResult(); })
262 Вызывает Settings->WatchProperty(Settings->SplitNormalThreshold, [this](float) { PreviewCompute->InvalidateResult(); })
263 Вызывает Settings->WatchProperty(Settings->SplitTangentsThreshold, [this](float) { PreviewCompute->InvalidateResult(); })
266 Записывает в MeshElementsDisplay значение NewObject<UMeshElementsVisualizer>(this)
267 Вызывает MeshElementsDisplay->CreateInWorld(PreviewCompute->PreviewMesh->GetWorld(), PreviewCompute->PreviewMesh->GetTransform())
268 Если (ensure(MeshElementsDisplay->Settings))
270   Записывает в MeshElementsDisplay->Settings->bShowUVSeams значение false
271   Записывает в MeshElementsDisplay->Settings->bShowNormalSeams значение false
272   Записывает в MeshElementsDisplay->Settings->bShowColorSeams значение false
273   Вызывает MeshElementsDisplay->Settings->RestoreProperties(this, TEXT("WeldEdges"))
274   Вызывает AddToolPropertySource(MeshElementsDisplay->Settings)
276 Вызывает MeshElementsDisplay->SetMeshAccessFunction([this](UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc) { PreviewCompute->ProcessCurrentMesh(ProcessFunc); })
281 Вызывает PreviewCompute->OnMeshUpdated.AddLambda([this](UMeshOpPreviewWithBackgroundCompute* Compute) { Compute->ProcessCurrentMesh([&](const FDynamicMesh3& ReadMesh) { MeshElementsDisplay->NotifyMeshChanged(); }); })
289 Вызывает PreviewCompute->OnOpCompleted.AddLambda([this](const FDynamicMeshOperator* Op) { Settings->InitialEdges = ((FWeldMeshEdgesOp*)(Op))->InitialNumBoundaryEdges; Settings->RemainingEdges = ((FWeldMeshEdgesOp*)(Op))->FinalNumBoundaryEdges; })
295 Вызывает PreviewCompute->InvalidateResult()
298 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Weld Edges"))
299 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("WeldMeshEdgesToolDescription", "Weld overlapping/identical border edges of the selected Mesh, by merging the vertices."), EToolMessageLevel::UserNotification)
```

<a id="sym-668069"></a>

## UWeldMeshEdgesTool::Setup::__anon8144fd740202

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 227 · function

```
UWeldMeshEdgesTool::Setup::__anon8144fd740202(const int32 EdgeID)
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — [&]
227 Вызывает SelectedEdges.Add(EdgeID)
```

<a id="sym-668070"></a>

## UWeldMeshEdgesTool::Setup::__anon8144fd740302

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 255 · function

```
UWeldMeshEdgesTool::Setup::__anon8144fd740302(float)
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — [this]
255 Вызывает PreviewCompute->InvalidateResult()
```

<a id="sym-668071"></a>

## UWeldMeshEdgesTool::Setup::__anon8144fd740402

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 256 · function

```
UWeldMeshEdgesTool::Setup::__anon8144fd740402(bool)
```

Лямбда AST · строки 256–256

```
256 Захват лямбды — [this]
256 Вызывает PreviewCompute->InvalidateResult()
```

<a id="sym-668072"></a>

## UWeldMeshEdgesTool::Setup::__anon8144fd740502

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 257 · function

```
UWeldMeshEdgesTool::Setup::__anon8144fd740502(bool)
```

Лямбда AST · строки 257–257

```
257 Захват лямбды — [this]
257 Вызывает PreviewCompute->InvalidateResult()
```

<a id="sym-668073"></a>

## UWeldMeshEdgesTool::Setup::__anon8144fd740602

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 258 · function

```
UWeldMeshEdgesTool::Setup::__anon8144fd740602(bool)
```

Лямбда AST · строки 258–258

```
258 Захват лямбды — [this]
258 Вызывает PreviewCompute->InvalidateResult()
```

<a id="sym-668074"></a>

## UWeldMeshEdgesTool::Setup::__anon8144fd740702

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 259 · function

```
UWeldMeshEdgesTool::Setup::__anon8144fd740702(EWeldMeshEdgesAttributeUIMode)
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — [this]
259 Вызывает PreviewCompute->InvalidateResult()
```

<a id="sym-668075"></a>

## UWeldMeshEdgesTool::Setup::__anon8144fd740802

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 260 · function

```
UWeldMeshEdgesTool::Setup::__anon8144fd740802(float)
```

Лямбда AST · строки 260–260

```
260 Захват лямбды — [this]
260 Вызывает PreviewCompute->InvalidateResult()
```

<a id="sym-668076"></a>

## UWeldMeshEdgesTool::Setup::__anon8144fd740902

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 261 · function

```
UWeldMeshEdgesTool::Setup::__anon8144fd740902(float)
```

Лямбда AST · строки 261–261

```
261 Захват лямбды — [this]
261 Вызывает PreviewCompute->InvalidateResult()
```

<a id="sym-668077"></a>

## UWeldMeshEdgesTool::Setup::__anon8144fd740a02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 262 · function

```
UWeldMeshEdgesTool::Setup::__anon8144fd740a02(float)
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — [this]
262 Вызывает PreviewCompute->InvalidateResult()
```

<a id="sym-668078"></a>

## UWeldMeshEdgesTool::Setup::__anon8144fd740b02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 263 · function

```
UWeldMeshEdgesTool::Setup::__anon8144fd740b02(float)
```

Лямбда AST · строки 263–263

```
263 Захват лямбды — [this]
263 Вызывает PreviewCompute->InvalidateResult()
```

<a id="sym-668079"></a>

## UWeldMeshEdgesTool::Setup::__anon8144fd740c02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 276 · function

```
UWeldMeshEdgesTool::Setup::__anon8144fd740c02(UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc)
```

Лямбда AST · строки 276–278

```
276 Захват лямбды — [this]
277 Вызывает PreviewCompute->ProcessCurrentMesh(ProcessFunc)
```

<a id="sym-668080"></a>

## UWeldMeshEdgesTool::Setup::__anon8144fd740d02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 282 · function

```
UWeldMeshEdgesTool::Setup::__anon8144fd740d02(UMeshOpPreviewWithBackgroundCompute* Compute)
```

Лямбда AST · строки 282–287

```
281 Захват лямбды — [this]
283 Вызывает Compute->ProcessCurrentMesh([&](const FDynamicMesh3& ReadMesh) { MeshElementsDisplay->NotifyMeshChanged(); })
```

<a id="sym-668081"></a>

## UWeldMeshEdgesTool::Setup::__anon8144fd740d02::__anon8144fd740e02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 284 · function

```
UWeldMeshEdgesTool::Setup::__anon8144fd740d02::__anon8144fd740e02(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — [&]
285 Вызывает MeshElementsDisplay->NotifyMeshChanged()
```

<a id="sym-668082"></a>

## UWeldMeshEdgesTool::Setup::__anon8144fd740f02

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 290 · function

```
UWeldMeshEdgesTool::Setup::__anon8144fd740f02(const FDynamicMeshOperator* Op)
```

Лямбда AST · строки 290–293

```
289 Захват лямбды — [this]
291 Записывает в Settings->InitialEdges значение ((FWeldMeshEdgesOp*)(Op))->InitialNumBoundaryEdges
292 Записывает в Settings->RemainingEdges значение ((FWeldMeshEdgesOp*)(Op))->FinalNumBoundaryEdges
```

<a id="sym-668083"></a>

## UWeldMeshEdgesTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 306 · function

```
void UWeldMeshEdgesTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 306–332

```
308 Вызывает Settings->SaveProperties(this)
309 Вызывает UE::ToolTarget::ShowSourceObject(Target)
311 Если (ensure(MeshElementsDisplay->Settings))
313   Вызывает MeshElementsDisplay->Settings->SaveProperties(this, TEXT("WeldEdges"))
315 Вызывает MeshElementsDisplay->Disconnect()
317 Если (PreviewCompute)
319   Объявляет — FDynamicMeshOpResult Result = PreviewCompute->Shutdown();
320   Если (ShutdownType == EToolShutdownType::Accept)
322     Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("WeldMeshEdgesToolTransactionName", "Weld Edges"))
323     Объявляет — FDynamicMesh3* DynamicMeshResult = Result.Mesh.Get();
324     Если (ensure(DynamicMeshResult != nullptr))
327       Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, *DynamicMeshResult, true)
329     Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-668084"></a>

## UWeldMeshEdgesTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 336 · function

```
bool UWeldMeshEdgesTool::CanAccept() const
```

AST · строки 336–339

```
338 Возвращает Super::CanAccept() && (PreviewCompute == nullptr || PreviewCompute->HaveValidResult())
```

<a id="sym-668085"></a>

## UWeldMeshEdgesTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 343 · function

```
void UWeldMeshEdgesTool::OnTick(float DeltaTime)
```

AST · строки 343–347

```
345 Вызывает PreviewCompute->Tick(DeltaTime)
346 Вызывает MeshElementsDisplay->OnTick(DeltaTime)
```

<a id="sym-668086"></a>

## UWeldMeshEdgesTool::UpdateOpParameters

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 351 · function

```
void UWeldMeshEdgesTool::UpdateOpParameters(FWeldMeshEdgesOp & Op) const
```

AST · строки 351–380

```
353 Объявляет — auto GetAttrMergeMode = [](const EWeldMeshEdgesAttributeUIMode& m) { switch (m) { case EWeldMeshEdgesAttributeUIMode::None : return FWeldMeshEdgesOp::EWeldAttributeMode::None; case EWeldMeshEdgesAttributeUIMode::OnWeldedMeshEdgesOnly: return FWeldMeshEdgesOp::EWeldAttributeMode::OnWeldedMeshEdgesOnly; case EWeldMeshEdgesAttributeUIMode::OnFullMesh : return FWeldMeshEdgesOp::EWeldAttributeMode::OnFullMesh; default : return FWeldMeshEdgesOp::EWeldAttributeMode::None; } };
364 Записывает в Op.bOnlyUnique значение Settings->bOnlyUnique
365 Записывает в Op.bResolveTJunctions значение Settings->bResolveTJunctions
366 Записывает в Op.bSplitBowties значение Settings->bSplitBowties
367 Записывает в Op.Tolerance значение Settings->Tolerance
369 Записывает в Op.WeldAttributeMode значение GetAttrMergeMode(Settings->AttrWeldingMode)
370 Записывает в Op.SplitUVThreshold значение Settings->SplitUVThreshold
371 Записывает в Op.SplitColorThreshold значение Settings->SplitColorThreshold
372 Записывает в Op.SplitNormalThreshold значение Settings->SplitNormalThreshold
373 Записывает в Op.SplitTangentsThreshold значение Settings->SplitTangentsThreshold
375 Записывает в Op.SourceMesh значение SourceMesh
376 Записывает в Op.SelectedEdges значение SelectedEdges
378 Объявляет — FTransform LocalToWorld = (FTransform)UE::ToolTarget::GetLocalToWorldTransform(Target);
379 Вызывает Op.SetTransform(LocalToWorld)
```

<a id="sym-668087"></a>

## UWeldMeshEdgesTool::UpdateOpParameters::__anon8144fd741002

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Private/WeldMeshEdgesTool.cpp, строка 354 · function

```
UWeldMeshEdgesTool::UpdateOpParameters::__anon8144fd741002(const EWeldMeshEdgesAttributeUIMode& m)
```

Лямбда AST · строки 354–362

```
353 Захват лямбды — []
355 Выбор ветви — switch (m)
357   Ветка EWeldMeshEdgesAttributeUIMode::None
357     Возвращает FWeldMeshEdgesOp::EWeldAttributeMode::None
358   Ветка EWeldMeshEdgesAttributeUIMode::OnWeldedMeshEdgesOnly
358     Возвращает FWeldMeshEdgesOp::EWeldAttributeMode::OnWeldedMeshEdgesOnly
359   Ветка EWeldMeshEdgesAttributeUIMode::OnFullMesh
359     Возвращает FWeldMeshEdgesOp::EWeldAttributeMode::OnFullMesh
360   Ветка default
360     Возвращает FWeldMeshEdgesOp::EWeldAttributeMode::None
```

<a id="sym-668088"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 18 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-668089"></a>

## UAddPrimitiveToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 45 · prototype

```
UE_API bool UAddPrimitiveToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666219)

<a id="sym-668090"></a>

## UAddPrimitiveToolBuilder::BuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 46 · prototype

```
UE_API UInteractiveTool * UAddPrimitiveToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666220)

<a id="sym-668091"></a>

## UAddPrimitiveTool::UAddPrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 475 · prototype

```
UE_API UAddPrimitiveTool::UAddPrimitiveTool(const FObjectInitializer &)
```

[Разбор связанной реализации](symbols-0667.md#sym-666222)

<a id="sym-668092"></a>

## UAddPrimitiveTool::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 477 · prototype

```
UE_API void UAddPrimitiveTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0667.md#sym-666221)

<a id="sym-668093"></a>

## UAddPrimitiveTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 479 · prototype

```
UE_API void UAddPrimitiveTool::Setup()
```

[Разбор связанной реализации](symbols-0667.md#sym-666224)

<a id="sym-668094"></a>

## UAddPrimitiveTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 480 · prototype

```
UE_API void UAddPrimitiveTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666229)

<a id="sym-668095"></a>

## UAddPrimitiveTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 482 · prototype

```
UE_API void UAddPrimitiveTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0667.md#sym-666230)

<a id="sym-668096"></a>

## UAddPrimitiveTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 484 · function

```
bool UAddPrimitiveTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 484–484

```
484 Возвращает true
```

<a id="sym-668097"></a>

## UAddPrimitiveTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 485 · function

```
bool UAddPrimitiveTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 485–485

```
485 Возвращает true
```

<a id="sym-668098"></a>

## UAddPrimitiveTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 486 · prototype

```
UE_API bool UAddPrimitiveTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666223)

<a id="sym-668099"></a>

## UAddPrimitiveTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 488 · prototype

```
UE_API void UAddPrimitiveTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0667.md#sym-666231)

<a id="sym-668100"></a>

## UAddPrimitiveTool::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 491 · prototype

```
UE_API void UAddPrimitiveTool::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0667.md#sym-666245)

Комментарий исходника

```
USingleClickTool
```

<a id="sym-668101"></a>

## UAddPrimitiveTool::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 492 · prototype

```
UE_API FInputRayHit UAddPrimitiveTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0667.md#sym-666244)

<a id="sym-668102"></a>

## UAddPrimitiveTool::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 495 · prototype

```
UE_API FInputRayHit UAddPrimitiveTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0667.md#sym-666232)

Комментарий исходника

```
IHoverBehaviorTarget interface
```

<a id="sym-668103"></a>

## UAddPrimitiveTool::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 496 · prototype

```
UE_API void UAddPrimitiveTool::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0667.md#sym-666233)

<a id="sym-668104"></a>

## UAddPrimitiveTool::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 497 · prototype

```
UE_API bool UAddPrimitiveTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0667.md#sym-666234)

<a id="sym-668105"></a>

## UAddPrimitiveTool::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 498 · prototype

```
UE_API void UAddPrimitiveTool::OnEndHover()
```

[Разбор связанной реализации](symbols-0667.md#sym-666235)

<a id="sym-668106"></a>

## UAddPrimitiveTool::SupportsWorldSpaceFocusBox

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 501 · prototype

```
UE_API bool UAddPrimitiveTool::SupportsWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-0667.md#sym-666240)

Комментарий исходника

```
IInteractiveToolCameraFocusAPI implementation
```

<a id="sym-668107"></a>

## UAddPrimitiveTool::GetWorldSpaceFocusBox

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 502 · prototype

```
UE_API FBox UAddPrimitiveTool::GetWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-0667.md#sym-666241)

<a id="sym-668108"></a>

## UAddPrimitiveTool::SupportsWorldSpaceFocusPoint

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 503 · prototype

```
UE_API bool UAddPrimitiveTool::SupportsWorldSpaceFocusPoint()
```

[Разбор связанной реализации](symbols-0667.md#sym-666242)

<a id="sym-668109"></a>

## UAddPrimitiveTool::GetWorldSpaceFocusPoint

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 504 · prototype

```
UE_API bool UAddPrimitiveTool::GetWorldSpaceFocusPoint(const FRay & WorldRay,FVector & PointOut)
```

[Разбор связанной реализации](symbols-0667.md#sym-666243)

<a id="sym-668110"></a>

## UAddPrimitiveTool::GetDefaultPolygroupMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 508 · function

```
EMakeMeshPolygroupMode UAddPrimitiveTool::GetDefaultPolygroupMode() const
```

AST · строки 508–508

```
508 Возвращает EMakeMeshPolygroupMode::PerQuad
```

<a id="sym-668111"></a>

## UAddPrimitiveTool::SetState

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 517 · prototype

```
UE_API void UAddPrimitiveTool::SetState(EState NewState)
```

[Разбор связанной реализации](symbols-0667.md#sym-666228)

<a id="sym-668112"></a>

## UAddPrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 519 · function

```
void UAddPrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

AST · строки 519–519

```
519 Пустое тело функции.
```

<a id="sym-668113"></a>

## UAddPrimitiveTool::CreateShapeSettings

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 520 · function

```
UProceduralShapeToolProperties * UAddPrimitiveTool::CreateShapeSettings()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 520–520

```
520 Возвращает nullptr
```

<a id="sym-668114"></a>

## UAddPrimitiveTool::GenerateAsset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 522 · prototype

```
UE_API void UAddPrimitiveTool::GenerateAsset()
```

[Разбор связанной реализации](symbols-0667.md#sym-666246)

<a id="sym-668115"></a>

## UAddPrimitiveTool::UpdatePreviewPosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 548 · prototype

```
UE_API void UAddPrimitiveTool::UpdatePreviewPosition(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0667.md#sym-666236)

<a id="sym-668116"></a>

## UAddPrimitiveTool::UpdatePreviewMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 551 · prototype

```
UE_API void UAddPrimitiveTool::UpdatePreviewMesh() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666238)

<a id="sym-668117"></a>

## UAddPrimitiveTool::UpdateTargetSurface

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 553 · prototype

```
UE_API void UAddPrimitiveTool::UpdateTargetSurface()
```

[Разбор связанной реализации](symbols-0667.md#sym-666239)

<a id="sym-668118"></a>

## UAddPrimitiveTool::ShouldCenterXY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 556 · function

```
bool UAddPrimitiveTool::ShouldCenterXY() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 556–560

```
559 Возвращает false
```

<a id="sym-668119"></a>

## UAddPrimitiveTool::FStateChange::FStateChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 566 · function

```
UAddPrimitiveTool::FStateChange::FStateChange(const FTransform & MeshTransformIn)
```

AST · строки 566–569

```
567 Инициализирует — : MeshTransform(MeshTransformIn)
568 Пустое тело функции.
```

<a id="sym-668120"></a>

## UAddPrimitiveTool::FStateChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 571 · prototype

```
void UAddPrimitiveTool::FStateChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0667.md#sym-666247)

<a id="sym-668121"></a>

## UAddPrimitiveTool::FStateChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 572 · prototype

```
void UAddPrimitiveTool::FStateChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0667.md#sym-666248)

<a id="sym-668122"></a>

## UAddPrimitiveTool::FStateChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 573 · function

```
FString UAddPrimitiveTool::FStateChange::ToString() const
```

Возвращает результат TEXT с аргументами "UAddPrimitiveTool::FStateChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–576

```
575 Возвращает TEXT("UAddPrimitiveTool::FStateChange")
```

<a id="sym-668123"></a>

## UAddBoxPrimitiveTool::UAddBoxPrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 589 · prototype

```
UAddBoxPrimitiveTool::UAddBoxPrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0667.md#sym-666249)

<a id="sym-668124"></a>

## UAddBoxPrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 591 · prototype

```
void UAddBoxPrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666250)

<a id="sym-668125"></a>

## UAddCylinderPrimitiveTool::UAddCylinderPrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 599 · prototype

```
UAddCylinderPrimitiveTool::UAddCylinderPrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0667.md#sym-666260)

<a id="sym-668126"></a>

## UAddCylinderPrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 601 · prototype

```
void UAddCylinderPrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666261)

<a id="sym-668127"></a>

## UAddCapsulePrimitiveTool::UAddCapsulePrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 609 · prototype

```
UAddCapsulePrimitiveTool::UAddCapsulePrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0667.md#sym-666262)

<a id="sym-668128"></a>

## UAddCapsulePrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 611 · prototype

```
void UAddCapsulePrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666263)

<a id="sym-668129"></a>

## UAddConePrimitiveTool::UAddConePrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 619 · prototype

```
UAddConePrimitiveTool::UAddConePrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0667.md#sym-666264)

<a id="sym-668130"></a>

## UAddConePrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 621 · prototype

```
void UAddConePrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666265)

<a id="sym-668131"></a>

## UAddRectanglePrimitiveTool::UAddRectanglePrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 629 · prototype

```
UAddRectanglePrimitiveTool::UAddRectanglePrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0667.md#sym-666251)

<a id="sym-668132"></a>

## UAddRectanglePrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 631 · prototype

```
void UAddRectanglePrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666252)

<a id="sym-668133"></a>

## UAddDiscPrimitiveTool::UAddDiscPrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 639 · prototype

```
UAddDiscPrimitiveTool::UAddDiscPrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0667.md#sym-666253)

<a id="sym-668134"></a>

## UAddDiscPrimitiveTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 640 · prototype

```
void UAddDiscPrimitiveTool::Setup()
```

[Разбор связанной реализации](symbols-0667.md#sym-666254)

<a id="sym-668135"></a>

## UAddDiscPrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 642 · prototype

```
void UAddDiscPrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666257)

<a id="sym-668136"></a>

## UAddTorusPrimitiveTool::UAddTorusPrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 650 · prototype

```
UAddTorusPrimitiveTool::UAddTorusPrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0667.md#sym-666258)

<a id="sym-668137"></a>

## UAddTorusPrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 652 · prototype

```
void UAddTorusPrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666259)

<a id="sym-668138"></a>

## UAddArrowPrimitiveTool::UAddArrowPrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 660 · prototype

```
UAddArrowPrimitiveTool::UAddArrowPrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0667.md#sym-666266)

<a id="sym-668139"></a>

## UAddArrowPrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 662 · prototype

```
void UAddArrowPrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666267)

<a id="sym-668140"></a>

## UAddSpherePrimitiveTool::UAddSpherePrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 670 · prototype

```
UAddSpherePrimitiveTool::UAddSpherePrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0667.md#sym-666268)

<a id="sym-668141"></a>

## UAddSpherePrimitiveTool::GetDefaultPolygroupMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 672 · function

```
EMakeMeshPolygroupMode UAddSpherePrimitiveTool::GetDefaultPolygroupMode() const
```

AST · строки 672–675

```
674 Возвращает EMakeMeshPolygroupMode::PerFace
```

<a id="sym-668142"></a>

## UAddSpherePrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 676 · prototype

```
void UAddSpherePrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666269)

<a id="sym-668143"></a>

## UAddStairsPrimitiveTool::UAddStairsPrimitiveTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 684 · prototype

```
UAddStairsPrimitiveTool::UAddStairsPrimitiveTool(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0667.md#sym-666270)

<a id="sym-668144"></a>

## UAddStairsPrimitiveTool::GenerateMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 686 · prototype

```
void UAddStairsPrimitiveTool::GenerateMesh(FDynamicMesh3 * OutMesh) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666271)

<a id="sym-668145"></a>

## UAddStairsPrimitiveTool::ShouldCenterXY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/AddPrimitiveTool.h, строка 687 · function

```
bool UAddStairsPrimitiveTool::ShouldCenterXY() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 687–690

```
689 Возвращает true
```

<a id="sym-668146"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 16 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

Комментарий исходника

```
Forward declarations
```

<a id="sym-668147"></a>

## UCSGMeshesTool::UCSGMeshesTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 112 · function

```
UCSGMeshesTool::UCSGMeshesTool()
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-668148"></a>

## UCSGMeshesTool::EnableTrimMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 114 · prototype

```
UE_API void UCSGMeshesTool::EnableTrimMode()
```

[Разбор связанной реализации](symbols-0667.md#sym-666272)

<a id="sym-668149"></a>

## UCSGMeshesTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 118 · prototype

```
UE_API void UCSGMeshesTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666295)

<a id="sym-668150"></a>

## UCSGMeshesTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 120 · prototype

```
UE_API void UCSGMeshesTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0667.md#sym-666292)

<a id="sym-668151"></a>

## UCSGMeshesTool::ConvertInputsAndSetPreviewMaterials

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 122 · prototype

```
UE_API void UCSGMeshesTool::ConvertInputsAndSetPreviewMaterials(bool bSetPreviewMesh=true)
```

[Разбор связанной реализации](symbols-0667.md#sym-666286)

<a id="sym-668152"></a>

## UCSGMeshesTool::SetupProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 124 · prototype

```
UE_API void UCSGMeshesTool::SetupProperties()
```

[Разбор связанной реализации](symbols-0667.md#sym-666273)

<a id="sym-668153"></a>

## UCSGMeshesTool::SaveProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 125 · prototype

```
UE_API void UCSGMeshesTool::SaveProperties()
```

[Разбор связанной реализации](symbols-0667.md#sym-666285)

<a id="sym-668154"></a>

## UCSGMeshesTool::SetPreviewCallbacks

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 126 · prototype

```
UE_API void UCSGMeshesTool::SetPreviewCallbacks()
```

[Разбор связанной реализации](symbols-0667.md#sym-666287)

<a id="sym-668155"></a>

## UCSGMeshesTool::GetCreatedAssetName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 128 · prototype

```
UE_API FString UCSGMeshesTool::GetCreatedAssetName() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666293)

<a id="sym-668156"></a>

## UCSGMeshesTool::GetActionName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 129 · prototype

```
UE_API FText UCSGMeshesTool::GetActionName() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666294)

<a id="sym-668157"></a>

## UCSGMeshesTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 132 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UCSGMeshesTool::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-668158"></a>

## UCSGMeshesTool::UpdateVisualization

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 134 · prototype

```
UE_API void UCSGMeshesTool::UpdateVisualization()
```

[Разбор связанной реализации](symbols-0667.md#sym-666290)

<a id="sym-668159"></a>

## UCSGMeshesTool::GetHiddenGizmoIndex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 159 · prototype

```
UE_API int32 UCSGMeshesTool::GetHiddenGizmoIndex() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666284)

<a id="sym-668160"></a>

## UCSGMeshesTool::UpdatePreviewsVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 162 · prototype

```
UE_API void UCSGMeshesTool::UpdatePreviewsVisibility()
```

[Разбор связанной реализации](symbols-0667.md#sym-666283)

Комментарий исходника

```
Update visibility of ghostly preview meshes (used to show trimming or subtracting surface)
```

<a id="sym-668161"></a>

## UCSGMeshesTool::UpdatePreviewsMaterial

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 165 · prototype

```
UE_API void UCSGMeshesTool::UpdatePreviewsMaterial()
```

[Разбор связанной реализации](symbols-0667.md#sym-666282)

Комментарий исходника

```
update the material of ghostly preview meshes (used to show trimming or subtracting surface)
```

<a id="sym-668162"></a>

## UCSGMeshesTool::KeepCollisionFrom

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 167 · function

```
bool UCSGMeshesTool::KeepCollisionFrom(int32 TargetIdx) const
```

AST · строки 167–182

```
169 Если (bTrimMode)
171   Возвращает static_cast<int32>(TrimProperties->WhichMesh) == TargetIdx
173 Иначе
173   Если (CSGProperties->Operation == ECSGOperation::DifferenceAB)
175     Возвращает TargetIdx == 0
177   Иначе
177     Если (CSGProperties->Operation == ECSGOperation::DifferenceBA)
179       Возвращает TargetIdx == 1
181 Возвращает true
```

<a id="sym-668163"></a>

## UCSGMeshesToolBuilder::MaxComponentsSupported

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 195 · function

```
TOptional<int32> UCSGMeshesToolBuilder::MaxComponentsSupported() const
```

AST · строки 195–198

```
197 Возвращает TOptional<int32>(2)
```

<a id="sym-668164"></a>

## UCSGMeshesToolBuilder::MinComponentsSupported

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 200 · function

```
int32 UCSGMeshesToolBuilder::MinComponentsSupported() const
```

AST · строки 200–203

```
202 Возвращает 2
```

<a id="sym-668165"></a>

## UCSGMeshesToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CSGMeshesTool.h, строка 205 · function

```
UMultiSelectionMeshEditingTool * UCSGMeshesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 205–213

```
207 Объявляет — UCSGMeshesTool* Tool = NewObject<UCSGMeshesTool>(SceneState.ToolManager);
208 Если (bTrimMode)
210   Вызывает Tool->EnableTrimMode()
212 Возвращает Tool
```

<a id="sym-668166"></a>

## UCombineMeshesToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CombineMeshesTool.h, строка 32 · prototype

```
UE_API bool UCombineMeshesToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666297)

<a id="sym-668167"></a>

## UCombineMeshesToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CombineMeshesTool.h, строка 33 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UCombineMeshesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666298)

<a id="sym-668168"></a>

## UCombineMeshesToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CombineMeshesTool.h, строка 36 · prototype

```
UE_API const FToolTargetTypeRequirements & UCombineMeshesToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666299)

<a id="sym-668169"></a>

## UCombineMeshesTool::SetDuplicateMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CombineMeshesTool.h, строка 82 · prototype

```
UE_API void UCombineMeshesTool::SetDuplicateMode(bool bDuplicateMode)
```

[Разбор связанной реализации](symbols-0667.md#sym-666300)

<a id="sym-668170"></a>

## UCombineMeshesTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CombineMeshesTool.h, строка 84 · prototype

```
UE_API void UCombineMeshesTool::Setup()
```

[Разбор связанной реализации](symbols-0667.md#sym-666301)

<a id="sym-668171"></a>

## UCombineMeshesTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CombineMeshesTool.h, строка 85 · prototype

```
UE_API void UCombineMeshesTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666304)

<a id="sym-668172"></a>

## UCombineMeshesTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CombineMeshesTool.h, строка 87 · function

```
bool UCombineMeshesTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–87

```
87 Возвращает true
```

<a id="sym-668173"></a>

## UCombineMeshesTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CombineMeshesTool.h, строка 88 · function

```
bool UCombineMeshesTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–88

```
88 Возвращает true
```

<a id="sym-668174"></a>

## UCombineMeshesTool::CreateNewAsset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CombineMeshesTool.h, строка 103 · prototype

```
UE_API void UCombineMeshesTool::CreateNewAsset()
```

[Разбор связанной реализации](symbols-0667.md#sym-666305)

<a id="sym-668175"></a>

## UCombineMeshesTool::UpdateExistingAsset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CombineMeshesTool.h, строка 104 · prototype

```
UE_API void UCombineMeshesTool::UpdateExistingAsset()
```

[Разбор связанной реализации](symbols-0667.md#sym-666308)

<a id="sym-668176"></a>

## UCombineMeshesTool::BuildCombinedMaterialSet

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CombineMeshesTool.h, строка 106 · prototype

```
UE_API void UCombineMeshesTool::BuildCombinedMaterialSet(TArray<UMaterialInterface * > & NewMaterialsOut,TArray<TArray<int32>> & MaterialIDRemapsOut)
```

[Разбор связанной реализации](symbols-0667.md#sym-666309)

<a id="sym-668177"></a>

## UDeleteGeometrySelectionCommand::GetCommandShortString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/DeleteGeometrySelectionCommand.h, строка 22 · prototype

```
UE_API FText UDeleteGeometrySelectionCommand::GetCommandShortString() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666310)

<a id="sym-668178"></a>

## UDeleteGeometrySelectionCommand::CanExecuteCommandForSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/DeleteGeometrySelectionCommand.h, строка 24 · prototype

```
UE_API bool UDeleteGeometrySelectionCommand::CanExecuteCommandForSelection(UGeometrySelectionEditCommandArguments * Arguments)
```

[Разбор связанной реализации](symbols-0667.md#sym-666311)

<a id="sym-668179"></a>

## UDeleteGeometrySelectionCommand::ExecuteCommandForSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/DeleteGeometrySelectionCommand.h, строка 25 · prototype

```
UE_API void UDeleteGeometrySelectionCommand::ExecuteCommandForSelection(UGeometrySelectionEditCommandArguments * Arguments,UInteractiveCommandResult ** Result)
```

[Разбор связанной реализации](symbols-0667.md#sym-666312)

<a id="sym-668180"></a>

## UDisconnectGeometrySelectionCommand::GetCommandShortString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/DisconnectGeometrySelectionCommand.h, строка 22 · prototype

```
UE_API FText UDisconnectGeometrySelectionCommand::GetCommandShortString() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666317)

<a id="sym-668181"></a>

## UDisconnectGeometrySelectionCommand::CanExecuteCommandForSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/DisconnectGeometrySelectionCommand.h, строка 24 · prototype

```
UE_API bool UDisconnectGeometrySelectionCommand::CanExecuteCommandForSelection(UGeometrySelectionEditCommandArguments * Arguments)
```

[Разбор связанной реализации](symbols-0667.md#sym-666318)

<a id="sym-668182"></a>

## UDisconnectGeometrySelectionCommand::ExecuteCommandForSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/DisconnectGeometrySelectionCommand.h, строка 25 · prototype

```
UE_API void UDisconnectGeometrySelectionCommand::ExecuteCommandForSelection(UGeometrySelectionEditCommandArguments * Arguments,UInteractiveCommandResult ** Result)
```

[Разбор связанной реализации](symbols-0667.md#sym-666319)

<a id="sym-668183"></a>

## UModifyGeometrySelectionCommand::GetModificationType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/ModifyGeometrySelectionCommand.h, строка 33 · function

```
EModificationType UModifyGeometrySelectionCommand::GetModificationType() const
```

AST · строки 33–33

```
33 Возвращает EModificationType::SelectAll
```

<a id="sym-668184"></a>

## UModifyGeometrySelectionCommand::AllowEmptySelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/ModifyGeometrySelectionCommand.h, строка 35 · function

```
bool UModifyGeometrySelectionCommand::AllowEmptySelection() const
```

AST · строки 35–35

```
35 Возвращает GetModificationType() == EModificationType::SelectAll || GetModificationType() == EModificationType::Invert
```

<a id="sym-668185"></a>

## UModifyGeometrySelectionCommand::IsModifySelectionCommand

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/ModifyGeometrySelectionCommand.h, строка 37 · function

```
bool UModifyGeometrySelectionCommand::IsModifySelectionCommand() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-668186"></a>

## UModifyGeometrySelectionCommand::GetCommandShortString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/ModifyGeometrySelectionCommand.h, строка 38 · prototype

```
UE_API FText UModifyGeometrySelectionCommand::GetCommandShortString() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666322)

<a id="sym-668187"></a>

## UModifyGeometrySelectionCommand::CanExecuteCommandForSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/ModifyGeometrySelectionCommand.h, строка 40 · prototype

```
UE_API bool UModifyGeometrySelectionCommand::CanExecuteCommandForSelection(UGeometrySelectionEditCommandArguments * Arguments)
```

[Разбор связанной реализации](symbols-0667.md#sym-666323)

<a id="sym-668188"></a>

## UModifyGeometrySelectionCommand::ExecuteCommandForSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/ModifyGeometrySelectionCommand.h, строка 41 · prototype

```
UE_API void UModifyGeometrySelectionCommand::ExecuteCommandForSelection(UGeometrySelectionEditCommandArguments * Arguments,UInteractiveCommandResult ** Result)
```

[Разбор связанной реализации](symbols-0667.md#sym-666324)

<a id="sym-668189"></a>

## UModifyGeometrySelectionCommand_Invert::GetModificationType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/ModifyGeometrySelectionCommand.h, строка 53 · function

```
EModificationType UModifyGeometrySelectionCommand_Invert::GetModificationType() const
```

AST · строки 53–53

```
53 Возвращает EModificationType::Invert
```

<a id="sym-668190"></a>

## UModifyGeometrySelectionCommand_ExpandToConnected::GetModificationType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/ModifyGeometrySelectionCommand.h, строка 65 · function

```
EModificationType UModifyGeometrySelectionCommand_ExpandToConnected::GetModificationType() const
```

AST · строки 65–65

```
65 Возвращает EModificationType::ExpandToConnected
```

<a id="sym-668191"></a>

## UModifyGeometrySelectionCommand_InvertConnected::GetModificationType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/ModifyGeometrySelectionCommand.h, строка 77 · function

```
EModificationType UModifyGeometrySelectionCommand_InvertConnected::GetModificationType() const
```

AST · строки 77–77

```
77 Возвращает EModificationType::InvertConnected
```

<a id="sym-668192"></a>

## UModifyGeometrySelectionCommand_Expand::GetModificationType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/ModifyGeometrySelectionCommand.h, строка 88 · function

```
EModificationType UModifyGeometrySelectionCommand_Expand::GetModificationType() const
```

AST · строки 88–88

```
88 Возвращает EModificationType::Expand
```

<a id="sym-668193"></a>

## UModifyGeometrySelectionCommand_Contract::GetModificationType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/ModifyGeometrySelectionCommand.h, строка 99 · function

```
EModificationType UModifyGeometrySelectionCommand_Contract::GetModificationType() const
```

AST · строки 99–99

```
99 Возвращает EModificationType::Contract
```

<a id="sym-668194"></a>

## URetriangulateGeometrySelectionCommand::AllowEmptySelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/RetriangulateGeometrySelectionCommand.h, строка 20 · function

```
bool URetriangulateGeometrySelectionCommand::AllowEmptySelection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-668195"></a>

## URetriangulateGeometrySelectionCommand::GetCommandShortString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/RetriangulateGeometrySelectionCommand.h, строка 21 · prototype

```
UE_API FText URetriangulateGeometrySelectionCommand::GetCommandShortString() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666331)

<a id="sym-668196"></a>

## URetriangulateGeometrySelectionCommand::CanExecuteCommandForSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/RetriangulateGeometrySelectionCommand.h, строка 23 · prototype

```
UE_API bool URetriangulateGeometrySelectionCommand::CanExecuteCommandForSelection(UGeometrySelectionEditCommandArguments * Arguments)
```

[Разбор связанной реализации](symbols-0667.md#sym-666332)

<a id="sym-668197"></a>

## URetriangulateGeometrySelectionCommand::ExecuteCommandForSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/Commands/RetriangulateGeometrySelectionCommand.h, строка 24 · prototype

```
UE_API void URetriangulateGeometrySelectionCommand::ExecuteCommandForSelection(UGeometrySelectionEditCommandArguments * Arguments,UInteractiveCommandResult ** Result)
```

[Разбор связанной реализации](symbols-0667.md#sym-666333)

<a id="sym-668198"></a>

## UConvertToPolygonsToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ConvertToPolygonsTool.h, строка 35 · prototype

```
UE_API USingleTargetWithSelectionTool * UConvertToPolygonsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666336)

<a id="sym-668199"></a>

## UConvertToPolygonsToolBuilder::RequiresInputSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ConvertToPolygonsTool.h, строка 36 · function

```
bool UConvertToPolygonsToolBuilder::RequiresInputSelection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-668200"></a>

## UConvertToPolygonsToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ConvertToPolygonsTool.h, строка 37 · prototype

```
UE_API bool UConvertToPolygonsToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666337)

<a id="sym-668201"></a>

## UConvertToPolygonsToolProperties::GetGroupOptionsList

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ConvertToPolygonsTool.h, строка 149 · function

```
TArray<FString> UConvertToPolygonsToolProperties::GetGroupOptionsList()
```

AST · строки 149–149

```
149 Возвращает OptionsList
```

<a id="sym-668202"></a>

## UConvertToPolygonsOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ConvertToPolygonsTool.h, строка 179 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UConvertToPolygonsOperatorFactory::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-668203"></a>

## UConvertToPolygonsTool::UConvertToPolygonsTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ConvertToPolygonsTool.h, строка 194 · prototype

```
UE_API UConvertToPolygonsTool::UConvertToPolygonsTool()
```

[Разбор связанной реализации](symbols-0667.md#sym-666344)

<a id="sym-668204"></a>

## UConvertToPolygonsTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ConvertToPolygonsTool.h, строка 196 · prototype

```
UE_API void UConvertToPolygonsTool::Setup()
```

[Разбор связанной реализации](symbols-0667.md#sym-666346)

<a id="sym-668205"></a>

## UConvertToPolygonsTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ConvertToPolygonsTool.h, строка 197 · prototype

```
UE_API void UConvertToPolygonsTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666367)

<a id="sym-668206"></a>

## UConvertToPolygonsTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ConvertToPolygonsTool.h, строка 199 · prototype

```
UE_API void UConvertToPolygonsTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0667.md#sym-666369)

<a id="sym-668207"></a>

## UConvertToPolygonsTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ConvertToPolygonsTool.h, строка 201 · function

```
bool UConvertToPolygonsTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 201–201

```
201 Возвращает true
```

<a id="sym-668208"></a>

## UConvertToPolygonsTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ConvertToPolygonsTool.h, строка 202 · function

```
bool UConvertToPolygonsTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 202–202

```
202 Возвращает true
```

<a id="sym-668209"></a>

## UConvertToPolygonsTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ConvertToPolygonsTool.h, строка 203 · prototype

```
UE_API bool UConvertToPolygonsTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666345)

<a id="sym-668210"></a>

## UConvertToPolygonsTool::UpdateOpParameters

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ConvertToPolygonsTool.h, строка 206 · prototype

```
UE_API void UConvertToPolygonsTool::UpdateOpParameters(FConvertToPolygonsOp & ConvertToPolygonsOp) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666366)

Комментарий исходника

```
update parameters in ConvertToPolygonsOp based on current Settings
```

<a id="sym-668211"></a>

## UConvertToPolygonsTool::OnSettingsModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ConvertToPolygonsTool.h, строка 210 · prototype

```
UE_API void UConvertToPolygonsTool::OnSettingsModified()
```

[Разбор связанной реализации](symbols-0667.md#sym-666368)

<a id="sym-668212"></a>

## UConvertToPolygonsTool::UpdateVisualization

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ConvertToPolygonsTool.h, строка 246 · prototype

```
UE_API void UConvertToPolygonsTool::UpdateVisualization()
```

[Разбор связанной реализации](symbols-0667.md#sym-666373)

<a id="sym-668213"></a>

## UConvertToPolygonsTool::OnSelectedFromGroupLayerChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ConvertToPolygonsTool.h, строка 250 · prototype

```
UE_API void UConvertToPolygonsTool::OnSelectedFromGroupLayerChanged()
```

[Разбор связанной реализации](symbols-0667.md#sym-666370)

<a id="sym-668214"></a>

## UConvertToPolygonsTool::UpdateFromGroupLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ConvertToPolygonsTool.h, строка 251 · prototype

```
UE_API void UConvertToPolygonsTool::UpdateFromGroupLayer()
```

[Разбор связанной реализации](symbols-0667.md#sym-666371)

<a id="sym-668215"></a>

## UConvertToPolygonsTool::DoUpdateMeshAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/ConvertToPolygonsTool.h, строка 254 · prototype

```
void UConvertToPolygonsTool::DoUpdateMeshAttribute(const FDynamicMesh3 & InMesh) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666377)

Комментарий исходника

```
updates the group layer data to the mesh
```

<a id="sym-668216"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CutMeshWithMeshTool.h, строка 16 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-668217"></a>

## UCutMeshWithMeshTool::UCutMeshWithMeshTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CutMeshWithMeshTool.h, строка 62 · function

```
UCutMeshWithMeshTool::UCutMeshWithMeshTool()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-668218"></a>

## UCutMeshWithMeshTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CutMeshWithMeshTool.h, строка 66 · prototype

```
UE_API void UCutMeshWithMeshTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0667.md#sym-666391)

<a id="sym-668219"></a>

## UCutMeshWithMeshTool::ConvertInputsAndSetPreviewMaterials

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CutMeshWithMeshTool.h, строка 68 · prototype

```
UE_API void UCutMeshWithMeshTool::ConvertInputsAndSetPreviewMaterials(bool bSetPreviewMesh=true)
```

[Разбор связанной реализации](symbols-0667.md#sym-666381)

<a id="sym-668220"></a>

## UCutMeshWithMeshTool::SetupProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CutMeshWithMeshTool.h, строка 70 · prototype

```
UE_API void UCutMeshWithMeshTool::SetupProperties()
```

[Разбор связанной реализации](symbols-0667.md#sym-666379)

<a id="sym-668221"></a>

## UCutMeshWithMeshTool::SaveProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CutMeshWithMeshTool.h, строка 71 · prototype

```
UE_API void UCutMeshWithMeshTool::SaveProperties()
```

[Разбор связанной реализации](symbols-0667.md#sym-666380)

<a id="sym-668222"></a>

## UCutMeshWithMeshTool::SetPreviewCallbacks

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CutMeshWithMeshTool.h, строка 72 · prototype

```
UE_API void UCutMeshWithMeshTool::SetPreviewCallbacks()
```

[Разбор связанной реализации](symbols-0667.md#sym-666386)

<a id="sym-668223"></a>

## UCutMeshWithMeshTool::GetCreatedAssetName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CutMeshWithMeshTool.h, строка 74 · prototype

```
UE_API FString UCutMeshWithMeshTool::GetCreatedAssetName() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666392)

<a id="sym-668224"></a>

## UCutMeshWithMeshTool::GetActionName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CutMeshWithMeshTool.h, строка 75 · prototype

```
UE_API FText UCutMeshWithMeshTool::GetActionName() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666393)

<a id="sym-668225"></a>

## UCutMeshWithMeshTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CutMeshWithMeshTool.h, строка 78 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UCutMeshWithMeshTool::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-668226"></a>

## UCutMeshWithMeshTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CutMeshWithMeshTool.h, строка 80 · prototype

```
UE_API void UCutMeshWithMeshTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666394)

<a id="sym-668227"></a>

## UCutMeshWithMeshTool::UpdateVisualization

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CutMeshWithMeshTool.h, строка 82 · prototype

```
UE_API void UCutMeshWithMeshTool::UpdateVisualization()
```

[Разбор связанной реализации](symbols-0667.md#sym-666389)

<a id="sym-668228"></a>

## UCutMeshWithMeshToolBuilder::MaxComponentsSupported

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CutMeshWithMeshTool.h, строка 112 · function

```
TOptional<int32> UCutMeshWithMeshToolBuilder::MaxComponentsSupported() const
```

AST · строки 112–115

```
114 Возвращает TOptional<int32>(2)
```

<a id="sym-668229"></a>

## UCutMeshWithMeshToolBuilder::MinComponentsSupported

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CutMeshWithMeshTool.h, строка 117 · function

```
int32 UCutMeshWithMeshToolBuilder::MinComponentsSupported() const
```

AST · строки 117–120

```
119 Возвращает 2
```

<a id="sym-668230"></a>

## UCutMeshWithMeshToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/CutMeshWithMeshTool.h, строка 122 · function

```
UMultiSelectionMeshEditingTool * UCutMeshWithMeshToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 122–125

```
124 Возвращает NewObject<UCutMeshWithMeshTool>(SceneState.ToolManager)
```

<a id="sym-668231"></a>

## UDeformMeshPolygonsToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 40 · prototype

```
UE_API UMeshSurfacePointTool * UDeformMeshPolygonsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666424)

<a id="sym-668232"></a>

## ConvertToLaplacianWeightScheme

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 68 · function

```
ELaplacianWeightScheme ConvertToLaplacianWeightScheme(const EWeightScheme WeightScheme)
```

AST · строки 68–71

```
70 Возвращает static_cast<ELaplacianWeightScheme>(WeightScheme)
```

<a id="sym-668233"></a>

## UDeformMeshPolygonsTransformProperties::UDeformMeshPolygonsTransformProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 94 · prototype

```
UE_API UDeformMeshPolygonsTransformProperties::UDeformMeshPolygonsTransformProperties()
```

[Разбор связанной реализации](symbols-0667.md#sym-666425)

<a id="sym-668234"></a>

## UDeformMeshPolygonsTool::UDeformMeshPolygonsTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 157 · prototype

```
UE_API UDeformMeshPolygonsTool::UDeformMeshPolygonsTool()
```

[Разбор связанной реализации](symbols-0667.md#sym-666445)

<a id="sym-668235"></a>

## UDeformMeshPolygonsTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 159 · prototype

```
UE_API void UDeformMeshPolygonsTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0667.md#sym-666452)

<a id="sym-668236"></a>

## UDeformMeshPolygonsTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 161 · prototype

```
UE_API void UDeformMeshPolygonsTool::Setup()
```

[Разбор связанной реализации](symbols-0667.md#sym-666446)

<a id="sym-668237"></a>

## UDeformMeshPolygonsTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 162 · prototype

```
UE_API void UDeformMeshPolygonsTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666449)

<a id="sym-668238"></a>

## UDeformMeshPolygonsTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 164 · prototype

```
UE_API void UDeformMeshPolygonsTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0667.md#sym-666472)

<a id="sym-668239"></a>

## UDeformMeshPolygonsTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 165 · prototype

```
UE_API void UDeformMeshPolygonsTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0667.md#sym-666474)

<a id="sym-668240"></a>

## UDeformMeshPolygonsTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 167 · function

```
bool UDeformMeshPolygonsTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 167–167

```
167 Возвращает true
```

<a id="sym-668241"></a>

## UDeformMeshPolygonsTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 168 · function

```
bool UDeformMeshPolygonsTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 168–168

```
168 Возвращает true
```

<a id="sym-668242"></a>

## UDeformMeshPolygonsTool::HitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 170 · prototype

```
UE_API bool UDeformMeshPolygonsTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-0667.md#sym-666456)

<a id="sym-668243"></a>

## UDeformMeshPolygonsTool::OnBeginDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 172 · prototype

```
UE_API void UDeformMeshPolygonsTool::OnBeginDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0667.md#sym-666457)

<a id="sym-668244"></a>

## UDeformMeshPolygonsTool::OnUpdateDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 173 · prototype

```
UE_API void UDeformMeshPolygonsTool::OnUpdateDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0667.md#sym-666462)

<a id="sym-668245"></a>

## UDeformMeshPolygonsTool::OnEndDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 174 · prototype

```
UE_API void UDeformMeshPolygonsTool::OnEndDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0667.md#sym-666463)

<a id="sym-668246"></a>

## UDeformMeshPolygonsTool::OnCancelDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 175 · prototype

```
UE_API void UDeformMeshPolygonsTool::OnCancelDrag()
```

[Разбор связанной реализации](symbols-0667.md#sym-666464)

<a id="sym-668247"></a>

## UDeformMeshPolygonsTool::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 176 · prototype

```
UE_API bool UDeformMeshPolygonsTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0667.md#sym-666465)

<a id="sym-668248"></a>

## UDeformMeshPolygonsTool::IsInputSelectionValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 179 · function

```
bool UDeformMeshPolygonsTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 179–182

```
181 Возвращает true
```

<a id="sym-668249"></a>

## UDeformMeshPolygonsTool::NextTransformTypeAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 185 · prototype

```
UE_API void UDeformMeshPolygonsTool::NextTransformTypeAction()
```

[Разбор связанной реализации](symbols-0667.md#sym-666451)

<a id="sym-668250"></a>

## UDeformMeshPolygonsTool::OnDynamicMeshComponentChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 202 · prototype

```
UE_API void UDeformMeshPolygonsTool::OnDynamicMeshComponentChanged()
```

[Разбор связанной реализации](symbols-0667.md#sym-666454)

Комментарий исходника

```
realtime visualization
```

<a id="sym-668251"></a>

## UDeformMeshPolygonsTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 205 · prototype

```
UE_API void UDeformMeshPolygonsTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0667.md#sym-666475)

<a id="sym-668252"></a>

## UDeformMeshPolygonsTool::GetActiveQuickTransformer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 224 · prototype

```
UE_API UE::Geometry::FQuickTransformer * UDeformMeshPolygonsTool::GetActiveQuickTransformer()
```

[Разбор связанной реализации](symbols-0667.md#sym-666459)

<a id="sym-668253"></a>

## UDeformMeshPolygonsTool::UpdateActiveSurfaceFrame

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 225 · prototype

```
UE_API void UDeformMeshPolygonsTool::UpdateActiveSurfaceFrame(FGroupTopologySelection & Selection)
```

[Разбор связанной реализации](symbols-0667.md#sym-666458)

<a id="sym-668254"></a>

## UDeformMeshPolygonsTool::UpdateQuickTransformer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 226 · prototype

```
UE_API void UDeformMeshPolygonsTool::UpdateQuickTransformer()
```

[Разбор связанной реализации](symbols-0667.md#sym-666460)

<a id="sym-668255"></a>

## UDeformMeshPolygonsTool::ComputeUpdate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 230 · prototype

```
UE_API void UDeformMeshPolygonsTool::ComputeUpdate()
```

[Разбор связанной реализации](symbols-0667.md#sym-666466)

<a id="sym-668256"></a>

## UDeformMeshPolygonsTool::ComputeUpdate_Translate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 234 · prototype

```
UE_API void UDeformMeshPolygonsTool::ComputeUpdate_Translate()
```

[Разбор связанной реализации](symbols-0667.md#sym-666469)

<a id="sym-668257"></a>

## UDeformMeshPolygonsTool::ComputeUpdate_Rotate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 239 · prototype

```
UE_API void UDeformMeshPolygonsTool::ComputeUpdate_Rotate()
```

[Разбор связанной реализации](symbols-0667.md#sym-666467)

<a id="sym-668258"></a>

## UDeformMeshPolygonsTool::PrecomputeTopology

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 242 · prototype

```
UE_API void UDeformMeshPolygonsTool::PrecomputeTopology()
```

[Разбор связанной реализации](symbols-0667.md#sym-666473)

<a id="sym-668259"></a>

## UDeformMeshPolygonsTool::GetTopoSelectorSettings

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 245 · prototype

```
UE_API FGroupTopologySelector::FSelectionSettings UDeformMeshPolygonsTool::GetTopoSelectorSettings()
```

[Разбор связанной реализации](symbols-0667.md#sym-666476)

<a id="sym-668260"></a>

## UDeformMeshPolygonsTool::GetSpatial

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 255 · prototype

```
UE_API UE::Geometry::FDynamicMeshAABBTree3 & UDeformMeshPolygonsTool::GetSpatial()
```

[Разбор связанной реализации](symbols-0667.md#sym-666455)

<a id="sym-668261"></a>

## UDeformMeshPolygonsTool::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 270 · prototype

```
UE_API void UDeformMeshPolygonsTool::BeginChange()
```

[Разбор связанной реализации](symbols-0667.md#sym-666477)

<a id="sym-668262"></a>

## UDeformMeshPolygonsTool::EndChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 271 · prototype

```
UE_API void UDeformMeshPolygonsTool::EndChange()
```

[Разбор связанной реализации](symbols-0667.md#sym-666478)

<a id="sym-668263"></a>

## UDeformMeshPolygonsTool::UpdateChangeFromROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DeformMeshPolygonsTool.h, строка 272 · prototype

```
UE_API void UDeformMeshPolygonsTool::UpdateChangeFromROI(bool bFinal)
```

[Разбор связанной реализации](symbols-0667.md#sym-666461)

<a id="sym-668264"></a>

## UDisplaceMeshCommonProperties::GetWeightMapsFunc

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DisplaceMeshTool.h, строка 117 · prototype

```
UE_API TArray<FString> UDisplaceMeshCommonProperties::GetWeightMapsFunc()
```

[Разбор связанной реализации](symbols-0667.md#sym-666561)

<a id="sym-668265"></a>

## USelectiveTessellationProperties::GetMaterialIDsFunc

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DisplaceMeshTool.h, строка 149 · function

```
TArray<FString> USelectiveTessellationProperties::GetMaterialIDsFunc()
```

AST · строки 149–149

```
149 Возвращает MaterialIDList
```

<a id="sym-668266"></a>

## FPerlinLayerProperties::FPerlinLayerProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DisplaceMeshTool.h, строка 238 · prototype

```
FPerlinLayerProperties::FPerlinLayerProperties()
```

Явное объявление · строки 238–238

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-668267"></a>

## FPerlinLayerProperties::FPerlinLayerProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DisplaceMeshTool.h, строка 240 · function

```
FPerlinLayerProperties::FPerlinLayerProperties(float FrequencyIn,float IntensityIn)
```

AST · строки 240–243

```
240 Инициализирует — : Frequency(FrequencyIn), Intensity(IntensityIn)
243 Пустое тело функции.
```

<a id="sym-668268"></a>

## UDisplaceMeshToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DisplaceMeshTool.h, строка 299 · prototype

```
UE_API USingleTargetWithSelectionTool * UDisplaceMeshToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666559)

<a id="sym-668269"></a>

## UDisplaceMeshToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DisplaceMeshTool.h, строка 302 · prototype

```
UE_API const FToolTargetTypeRequirements & UDisplaceMeshToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666560)

<a id="sym-668270"></a>

## UDisplaceMeshTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DisplaceMeshTool.h, строка 313 · prototype

```
UE_API void UDisplaceMeshTool::Setup()
```

[Разбор связанной реализации](symbols-0667.md#sym-666562)

<a id="sym-668271"></a>

## UDisplaceMeshTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DisplaceMeshTool.h, строка 314 · prototype

```
UE_API void UDisplaceMeshTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666567)

<a id="sym-668272"></a>

## UDisplaceMeshTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DisplaceMeshTool.h, строка 315 · prototype

```
UE_API void UDisplaceMeshTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0667.md#sym-666574)

<a id="sym-668273"></a>

## UDisplaceMeshTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DisplaceMeshTool.h, строка 317 · function

```
bool UDisplaceMeshTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 317–317

```
317 Возвращает true
```

<a id="sym-668274"></a>

## UDisplaceMeshTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DisplaceMeshTool.h, строка 318 · function

```
bool UDisplaceMeshTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 318–318

```
318 Возвращает true
```

<a id="sym-668275"></a>

## UDisplaceMeshTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DisplaceMeshTool.h, строка 321 · prototype

```
UE_API void UDisplaceMeshTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0667.md#sym-666570)

<a id="sym-668276"></a>

## UDisplaceMeshTool::StartComputation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DisplaceMeshTool.h, строка 357 · prototype

```
UE_API void UDisplaceMeshTool::StartComputation()
```

[Разбор связанной реализации](symbols-0667.md#sym-666575)

<a id="sym-668277"></a>

## UDisplaceMeshTool::AdvanceComputation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DisplaceMeshTool.h, строка 358 · prototype

```
UE_API void UDisplaceMeshTool::AdvanceComputation()
```

[Разбор связанной реализации](symbols-0667.md#sym-666576)

<a id="sym-668278"></a>

## UDisplaceMeshTool::ValidateSubdivisions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DisplaceMeshTool.h, строка 359 · prototype

```
UE_API void UDisplaceMeshTool::ValidateSubdivisions()
```

[Разбор связанной реализации](symbols-0667.md#sym-666569)

<a id="sym-668279"></a>

## UDisplaceMeshTool::UpdateActiveWeightMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DisplaceMeshTool.h, строка 371 · prototype

```
UE_API void UDisplaceMeshTool::UpdateActiveWeightMap()
```

[Разбор связанной реализации](symbols-0667.md#sym-666577)

<a id="sym-668280"></a>

## UDisplaceMeshTool::WeightMapQuery

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DisplaceMeshTool.h, строка 372 · prototype

```
UE_API float UDisplaceMeshTool::WeightMapQuery(const FVector3d & Position,const UE::Geometry::FIndexedWeightMap & WeightMap) const
```

Реализация для этой записи пока не установлена.

<a id="sym-668281"></a>

## UDisplaceMeshTool::UpdateActiveContrastCurveTarget

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DisplaceMeshTool.h, строка 389 · prototype

```
UE_API void UDisplaceMeshTool::UpdateActiveContrastCurveTarget()
```

[Разбор связанной реализации](symbols-0667.md#sym-666571)

<a id="sym-668282"></a>

## UDisplaceMeshTool::DisconnectActiveContrastCurveTarget

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DisplaceMeshTool.h, строка 390 · prototype

```
UE_API void UDisplaceMeshTool::DisconnectActiveContrastCurveTarget()
```

[Разбор связанной реализации](symbols-0667.md#sym-666573)

<a id="sym-668283"></a>

## UDrawAndRevolveToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 29 · prototype

```
UE_API bool UDrawAndRevolveToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666579)

<a id="sym-668284"></a>

## UDrawAndRevolveToolBuilder::BuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 30 · prototype

```
UE_API UInteractiveTool * UDrawAndRevolveToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666580)

<a id="sym-668285"></a>

## URevolveToolProperties::GetCapFillMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 69 · function

```
ERevolvePropertiesCapFillMode URevolveToolProperties::GetCapFillMode() const
```

AST · строки 69–72

```
71 Возвращает CapFillMode
```

<a id="sym-668286"></a>

## URevolveOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 82 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> URevolveOperatorFactory::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-668287"></a>

## UDrawAndRevolveTool::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 96 · function

```
void UDrawAndRevolveTool::SetWorld(UWorld * World)
```

Выполняет присваивание TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–96

```
96 Записывает в TargetWorld значение World
```

<a id="sym-668288"></a>

## UDrawAndRevolveTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 98 · prototype

```
UE_API void UDrawAndRevolveTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0667.md#sym-666582)

<a id="sym-668289"></a>

## UDrawAndRevolveTool::OnPointDeletionKeyPress

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 99 · prototype

```
UE_API void UDrawAndRevolveTool::OnPointDeletionKeyPress()
```

[Разбор связанной реализации](symbols-0667.md#sym-666585)

<a id="sym-668290"></a>

## UDrawAndRevolveTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 101 · function

```
bool UDrawAndRevolveTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–101

```
101 Возвращает true
```

<a id="sym-668291"></a>

## UDrawAndRevolveTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 102 · function

```
bool UDrawAndRevolveTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–102

```
102 Возвращает true
```

<a id="sym-668292"></a>

## UDrawAndRevolveTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 103 · prototype

```
UE_API bool UDrawAndRevolveTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666586)

<a id="sym-668293"></a>

## UDrawAndRevolveTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 105 · prototype

```
UE_API void UDrawAndRevolveTool::Setup()
```

[Разбор связанной реализации](symbols-0667.md#sym-666587)

<a id="sym-668294"></a>

## UDrawAndRevolveTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 106 · prototype

```
UE_API void UDrawAndRevolveTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666594)

<a id="sym-668295"></a>

## UDrawAndRevolveTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 108 · prototype

```
UE_API void UDrawAndRevolveTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0667.md#sym-666599)

<a id="sym-668296"></a>

## UDrawAndRevolveTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 109 · prototype

```
UE_API void UDrawAndRevolveTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0667.md#sym-666600)

<a id="sym-668297"></a>

## UDrawAndRevolveTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 111 · prototype

```
UE_API void UDrawAndRevolveTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0667.md#sym-666598)

<a id="sym-668298"></a>

## UDrawAndRevolveTool::SetInitialDrawFrame

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 113 · function

```
void UDrawAndRevolveTool::SetInitialDrawFrame(UE::Geometry::FFrame3d InFrame)
```

Выполняет присваивание InitialDrawFrame из InFrame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–116

```
115 Записывает в InitialDrawFrame значение InFrame
```

<a id="sym-668299"></a>

## UDrawAndRevolveTool::CanGenerateAsset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 118 · prototype

```
UE_API bool UDrawAndRevolveTool::CanGenerateAsset() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666601)

<a id="sym-668300"></a>

## UDrawAndRevolveTool::UpdateRevolutionAxis

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 136 · prototype

```
UE_API void UDrawAndRevolveTool::UpdateRevolutionAxis()
```

[Разбор связанной реализации](symbols-0667.md#sym-666593)

<a id="sym-668301"></a>

## UDrawAndRevolveTool::StartPreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 157 · prototype

```
UE_API void UDrawAndRevolveTool::StartPreview()
```

[Разбор связанной реализации](symbols-0667.md#sym-666596)

<a id="sym-668302"></a>

## UDrawAndRevolveTool::GenerateAsset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawAndRevolveTool.h, строка 159 · prototype

```
UE_API void UDrawAndRevolveTool::GenerateAsset(const FDynamicMeshOpResult & Result)
```

[Разбор связанной реализации](symbols-0667.md#sym-666595)

<a id="sym-668303"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 27 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-668304"></a>

## UDrawPolygonToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 38 · prototype

```
UE_API bool UDrawPolygonToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666602)

<a id="sym-668305"></a>

## UDrawPolygonToolBuilder::BuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 39 · prototype

```
UE_API UInteractiveTool * UDrawPolygonToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666603)

<a id="sym-668306"></a>

## UDrawPolygonToolStandardProperties::UDrawPolygonToolStandardProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 92 · prototype

```
UE_API UDrawPolygonToolStandardProperties::UDrawPolygonToolStandardProperties()
```

[Разбор связанной реализации](symbols-0667.md#sym-666604)

<a id="sym-668307"></a>

## UDrawPolygonTool::UDrawPolygonTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 183 · prototype

```
UE_API UDrawPolygonTool::UDrawPolygonTool()
```

[Разбор связанной реализации](symbols-0667.md#sym-666605)

<a id="sym-668308"></a>

## UDrawPolygonTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 185 · prototype

```
UE_API void UDrawPolygonTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0667.md#sym-666614)

<a id="sym-668309"></a>

## UDrawPolygonTool::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 187 · prototype

```
UE_API void UDrawPolygonTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0667.md#sym-666606)

<a id="sym-668310"></a>

## UDrawPolygonTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 189 · prototype

```
UE_API void UDrawPolygonTool::Setup()
```

[Разбор связанной реализации](symbols-0667.md#sym-666607)

<a id="sym-668311"></a>

## UDrawPolygonTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 190 · prototype

```
UE_API void UDrawPolygonTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666613)

<a id="sym-668312"></a>

## UDrawPolygonTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 192 · prototype

```
UE_API void UDrawPolygonTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0667.md#sym-666618)

<a id="sym-668313"></a>

## UDrawPolygonTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 193 · prototype

```
UE_API void UDrawPolygonTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0667.md#sym-666620)

<a id="sym-668314"></a>

## UDrawPolygonTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 195 · function

```
bool UDrawPolygonTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 195–195

```
195 Возвращает false
```

<a id="sym-668315"></a>

## UDrawPolygonTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 196 · function

```
bool UDrawPolygonTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 196–196

```
196 Возвращает false
```

<a id="sym-668316"></a>

## UDrawPolygonTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 197 · function

```
bool UDrawPolygonTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 197–197

```
197 Возвращает false
```

<a id="sym-668317"></a>

## UDrawPolygonTool::OnBeginSequencePreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 201 · prototype

```
UE_API void UDrawPolygonTool::OnBeginSequencePreview(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0667.md#sym-666626)

<a id="sym-668318"></a>

## UDrawPolygonTool::CanBeginClickSequence

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 202 · prototype

```
UE_API bool UDrawPolygonTool::CanBeginClickSequence(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0667.md#sym-666627)

<a id="sym-668319"></a>

## UDrawPolygonTool::OnBeginClickSequence

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 203 · prototype

```
UE_API void UDrawPolygonTool::OnBeginClickSequence(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0667.md#sym-666628)

<a id="sym-668320"></a>

## UDrawPolygonTool::OnNextSequencePreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 204 · prototype

```
UE_API void UDrawPolygonTool::OnNextSequencePreview(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0667.md#sym-666629)

<a id="sym-668321"></a>

## UDrawPolygonTool::OnNextSequenceClick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 205 · prototype

```
UE_API bool UDrawPolygonTool::OnNextSequenceClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0667.md#sym-666630)

<a id="sym-668322"></a>

## UDrawPolygonTool::OnTerminateClickSequence

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 206 · prototype

```
UE_API void UDrawPolygonTool::OnTerminateClickSequence()
```

[Разбор связанной реализации](symbols-0667.md#sym-666631)

<a id="sym-668323"></a>

## UDrawPolygonTool::RequestAbortClickSequence

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 207 · prototype

```
UE_API bool UDrawPolygonTool::RequestAbortClickSequence()
```

[Разбор связанной реализации](symbols-0667.md#sym-666632)

<a id="sym-668324"></a>

## UDrawPolygonTool::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 208 · prototype

```
UE_API void UDrawPolygonTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0667.md#sym-666633)

<a id="sym-668325"></a>

## UDrawPolygonTool::ResetPolygon

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 211 · prototype

```
UE_API void UDrawPolygonTool::ResetPolygon()
```

[Разбор связанной реализации](symbols-0667.md#sym-666622)

Комментарий исходника

```
polygon drawing functions
```

<a id="sym-668326"></a>

## UDrawPolygonTool::UpdatePreviewVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 212 · prototype

```
UE_API void UDrawPolygonTool::UpdatePreviewVertex(const FVector3d & PreviewVertex)
```

[Разбор связанной реализации](symbols-0667.md#sym-666623)

<a id="sym-668327"></a>

## UDrawPolygonTool::AppendVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 213 · prototype

```
UE_API void UDrawPolygonTool::AppendVertex(const FVector3d & Vertex)
```

[Разбор связанной реализации](symbols-0667.md#sym-666624)

<a id="sym-668328"></a>

## UDrawPolygonTool::FindDrawPlaneHitPoint

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 214 · prototype

```
UE_API bool UDrawPolygonTool::FindDrawPlaneHitPoint(const FInputDeviceRay & ClickPos,FVector3d & HitPosOut)
```

[Разбор связанной реализации](symbols-0667.md#sym-666625)

<a id="sym-668329"></a>

## UDrawPolygonTool::EmitCurrentPolygon

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 215 · prototype

```
UE_API void UDrawPolygonTool::EmitCurrentPolygon()
```

[Разбор связанной реализации](symbols-0667.md#sym-666644)

<a id="sym-668330"></a>

## UDrawPolygonTool::BeginInteractiveExtrude

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 217 · prototype

```
UE_API void UDrawPolygonTool::BeginInteractiveExtrude()
```

[Разбор связанной реализации](symbols-0667.md#sym-666639)

<a id="sym-668331"></a>

## UDrawPolygonTool::EndInteractiveExtrude

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 218 · prototype

```
UE_API void UDrawPolygonTool::EndInteractiveExtrude()
```

[Разбор связанной реализации](symbols-0667.md#sym-666642)

<a id="sym-668332"></a>

## UDrawPolygonTool::ApplyUndoPoints

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 220 · prototype

```
UE_API void UDrawPolygonTool::ApplyUndoPoints(const TArray<FVector3d> & ClickPointsIn,const TArray<FVector3d> & PolygonVerticesIn)
```

[Разбор связанной реализации](symbols-0667.md#sym-666616)

<a id="sym-668333"></a>

## UDrawPolygonTool::SetInitialDrawFrame

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 222 · function

```
void UDrawPolygonTool::SetInitialDrawFrame(UE::Geometry::FFrame3d Frame)
```

Выполняет присваивание InitialDrawFrame из Frame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–225

```
224 Записывает в InitialDrawFrame значение Frame
```

<a id="sym-668334"></a>

## UDrawPolygonTool::IsInputSelectionValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 228 · prototype

```
UE_API bool UDrawPolygonTool::IsInputSelectionValidOnOutput()
```

[Разбор связанной реализации](symbols-0667.md#sym-666617)

Комментарий исходника

```
IInteractiveToolManageGeometrySelectionAPI - enables restoration of previous selection when applicable
```

<a id="sym-668335"></a>

## UDrawPolygonTool::PlaneTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 267 · prototype

```
UE_API void UDrawPolygonTool::PlaneTransformChanged()
```

Комментарий исходника

```
called on PlaneMechanic.OnPlaneChanged
```

<a id="sym-668336"></a>

## UDrawPolygonTool::AllowDrawPlaneUpdates

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 270 · prototype

```
UE_API bool UDrawPolygonTool::AllowDrawPlaneUpdates()
```

[Разбор связанной реализации](symbols-0667.md#sym-666643)

Комментарий исходника

```
whether to allow the draw plane to be updated in the UI -- returns false if there is an in-progress shape relying on the current draw plane
```

<a id="sym-668337"></a>

## UDrawPolygonTool::UpdateSelfIntersection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 282 · prototype

```
UE_API bool UDrawPolygonTool::UpdateSelfIntersection()
```

[Разбор связанной реализации](symbols-0667.md#sym-666634)

Комментарий исходника

```
can close poly if current segment intersects existing segment
```

<a id="sym-668338"></a>

## UDrawPolygonTool::GetPolygonParametersFromFixedPoints

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 297 · prototype

```
UE_API void UDrawPolygonTool::GetPolygonParametersFromFixedPoints(const TArray<FVector3d> & FixedPoints,FVector2d & FirstReferencePt,FVector2d & BoxSize,double & YSign,double & AngleRad)
```

[Разбор связанной реализации](symbols-0667.md#sym-666635)

<a id="sym-668339"></a>

## UDrawPolygonTool::GenerateFixedPolygon

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 298 · prototype

```
UE_API void UDrawPolygonTool::GenerateFixedPolygon(const TArray<FVector3d> & FixedPoints,TArray<FVector3d> & VerticesOut,TArray<TArray<FVector3d>> & HolesVerticesOut)
```

[Разбор связанной реализации](symbols-0667.md#sym-666636)

<a id="sym-668340"></a>

## UDrawPolygonTool::UpdateLivePreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 307 · prototype

```
UE_API void UDrawPolygonTool::UpdateLivePreview()
```

[Разбор связанной реализации](symbols-0667.md#sym-666645)

<a id="sym-668341"></a>

## UDrawPolygonTool::GeneratePolygonMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 320 · prototype

```
UE_API bool UDrawPolygonTool::GeneratePolygonMesh(const TArray<FVector3d> & Polygon,const TArray<TArray<FVector3d>> & PolygonHoles,FDynamicMesh3 * ResultMeshOut,UE::Geometry::FFrame3d & WorldFrameOut,bool bIncludePreviewVtx,double ExtrudeDistance,bool bExtrudeSymmetric)
```

Комментарий исходника

```
Generate extruded meshes.  Returns true on success.
```

<a id="sym-668342"></a>

## UDrawPolygonTool::ShowStartupMessage

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 324 · prototype

```
UE_API void UDrawPolygonTool::ShowStartupMessage()
```

[Разбор связанной реализации](symbols-0667.md#sym-666650)

Комментарий исходника

```
user feedback messages
```

<a id="sym-668343"></a>

## UDrawPolygonTool::ShowExtrudeMessage

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 325 · prototype

```
UE_API void UDrawPolygonTool::ShowExtrudeMessage()
```

[Разбор связанной реализации](symbols-0667.md#sym-666651)

<a id="sym-668344"></a>

## UDrawPolygonTool::UndoCurrentOperation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 330 · prototype

```
UE_API void UDrawPolygonTool::UndoCurrentOperation(const TArray<FVector3d> & ClickPointsIn,const TArray<FVector3d> & PolygonVerticesIn)
```

[Разбор связанной реализации](symbols-0667.md#sym-666652)

<a id="sym-668345"></a>

## UDrawPolygonTool::CheckInCurve

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 331 · function

```
bool UDrawPolygonTool::CheckInCurve(int32 Timestamp) const
```

Результат определяет оператор == для левого операнда CurrentCurveTimestamp и правого операнда Timestamp.

AST · строки 331–331

```
331 Возвращает CurrentCurveTimestamp == Timestamp
```

<a id="sym-668346"></a>

## FDrawPolygonStateChange::FDrawPolygonStateChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 350 · function

```
FDrawPolygonStateChange::FDrawPolygonStateChange(int32 CurveTimestampIn,const TArray<FVector3d> & FixedVertexPointsIn,const TArray<FVector3d> & PolyPointsIn)
```

AST · строки 350–357

```
353 Инициализирует — : CurveTimestamp(CurveTimestampIn), FixedVertexPoints(FixedVertexPointsIn), PolyPoints(PolyPointsIn)
356 Пустое тело функции.
```

<a id="sym-668347"></a>

## FDrawPolygonStateChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 358 · function

```
void FDrawPolygonStateChange::Apply(UObject * Object)
```

AST · строки 358–358

```
358 Пустое тело функции.
```

<a id="sym-668348"></a>

## FDrawPolygonStateChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 359 · prototype

```
UE_API void FDrawPolygonStateChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0667.md#sym-666653)

<a id="sym-668349"></a>

## FDrawPolygonStateChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 360 · prototype

```
UE_API bool FDrawPolygonStateChange::HasExpired(UObject * Object) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666654)

<a id="sym-668350"></a>

## FDrawPolygonStateChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DrawPolygonTool.h, строка 361 · prototype

```
UE_API FString FDrawPolygonStateChange::ToString() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666655)

<a id="sym-668351"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshBrushTool.h, строка 17 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-668352"></a>

## UDynamicMeshBrushTool::UDynamicMeshBrushTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshBrushTool.h, строка 32 · prototype

```
UE_API UDynamicMeshBrushTool::UDynamicMeshBrushTool()
```

[Разбор связанной реализации](symbols-0667.md#sym-666656)

<a id="sym-668353"></a>

## UDynamicMeshBrushTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshBrushTool.h, строка 36 · prototype

```
UE_API void UDynamicMeshBrushTool::Setup()
```

[Разбор связанной реализации](symbols-0667.md#sym-666657)

<a id="sym-668354"></a>

## UDynamicMeshBrushTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshBrushTool.h, строка 37 · prototype

```
UE_API void UDynamicMeshBrushTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666659)

<a id="sym-668355"></a>

## UDynamicMeshBrushTool::HitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshBrushTool.h, строка 39 · prototype

```
UE_API bool UDynamicMeshBrushTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-0667.md#sym-666660)

<a id="sym-668356"></a>

## UDynamicMeshBrushTool::GetPreviewMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshBrushTool.h, строка 41 · function

```
TObjectPtr<UPreviewMesh> UDynamicMeshBrushTool::GetPreviewMesh()
```

AST · строки 41–41

```
41 Возвращает PreviewMesh
```

<a id="sym-668357"></a>

## UDynamicMeshBrushTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshBrushTool.h, строка 45 · function

```
void UDynamicMeshBrushTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-668358"></a>

## UDynamicMeshBrushTool::OnBaseMeshComponentChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshBrushTool.h, строка 53 · function

```
void UDynamicMeshBrushTool::OnBaseMeshComponentChanged()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-668359"></a>

## UDynamicMeshBrushTool::EstimateMaximumTargetDimension

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshBrushTool.h, строка 68 · prototype

```
UE_API double UDynamicMeshBrushTool::EstimateMaximumTargetDimension()
```

[Разбор связанной реализации](symbols-0667.md#sym-666658)

Комментарий исходника

```

UBaseBrushTool private interface
```

<a id="sym-668360"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 36 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMeshChangeTracker)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-668361"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 37 · prototype

```
PREDECLARE_GEOMETRY(class FSubRegionRemesher)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-668362"></a>

## PREDECLARE_USE_GEOMETRY_CLASS

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 38 · prototype

```
PREDECLARE_USE_GEOMETRY_CLASS(FDynamicMesh3)
```

[Одноимённые определения макроса](macros.md#macro-1654)

<a id="sym-668363"></a>

## UDynamicMeshSculptToolBuilder::UDynamicMeshSculptToolBuilder

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 109 · function

```
UDynamicMeshSculptToolBuilder::UDynamicMeshSculptToolBuilder()
```

Выполняет присваивание bEnableRemeshing из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–112

```
111 Записывает в bEnableRemeshing значение false
```

<a id="sym-668364"></a>

## UDynamicMeshSculptToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 114 · prototype

```
UE_API UMeshSurfacePointTool * UDynamicMeshSculptToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666661)

<a id="sym-668365"></a>

## UDynamicMeshSculptToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 116 · prototype

```
UE_API const FToolTargetTypeRequirements & UDynamicMeshSculptToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666662)

<a id="sym-668366"></a>

## UDynamicSculptToolActions::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 191 · function

```
void UDynamicSculptToolActions::Initialize(UDynamicMeshSculptTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 191–191

```
191 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-668367"></a>

## UDynamicSculptToolActions::DiscardAttributes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 194 · prototype

```
UE_API void UDynamicSculptToolActions::DiscardAttributes()
```

[Разбор связанной реализации](symbols-0667.md#sym-666663)

<a id="sym-668368"></a>

## UFixedPlaneBrushProperties::RecenterGizmoIfFar

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 245 · function

```
void UFixedPlaneBrushProperties::RecenterGizmoIfFar(FVector CenterPosition,double BoundsMaxDim,double TooFarDistance=1000)
```

AST · строки 245–253

```
247 Объявляет — double DistanceTolSq = (BoundsMaxDim + TooFarDistance) * (BoundsMaxDim + TooFarDistance);
248 Если (FVector::DistSquared(CenterPosition, Position) > DistanceTolSq)
250   Объявляет — FVector Normal = Rotation.GetAxisZ();
251   Записывает в Position значение CenterPosition - (CenterPosition - Position).ProjectOnToNormal(Normal)
```

<a id="sym-668369"></a>

## UDynamicMeshSculptTool::UDynamicMeshSculptTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 270 · prototype

```
UE_API UDynamicMeshSculptTool::UDynamicMeshSculptTool()
```

[Разбор связанной реализации](symbols-0667.md#sym-666664)

<a id="sym-668370"></a>

## UDynamicMeshSculptTool::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 272 · prototype

```
UE_API void UDynamicMeshSculptTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0667.md#sym-666665)

<a id="sym-668371"></a>

## UDynamicMeshSculptTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 273 · prototype

```
UE_API void UDynamicMeshSculptTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0667.md#sym-666789)

<a id="sym-668372"></a>

## UDynamicMeshSculptTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 275 · prototype

```
UE_API void UDynamicMeshSculptTool::Setup()
```

[Разбор связанной реализации](symbols-0667.md#sym-666666)

<a id="sym-668373"></a>

## UDynamicMeshSculptTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 276 · prototype

```
UE_API void UDynamicMeshSculptTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666697)

<a id="sym-668374"></a>

## UDynamicMeshSculptTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 278 · prototype

```
UE_API void UDynamicMeshSculptTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0667.md#sym-666755)

<a id="sym-668375"></a>

## UDynamicMeshSculptTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 279 · prototype

```
UE_API void UDynamicMeshSculptTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0667.md#sym-666753)

<a id="sym-668376"></a>

## UDynamicMeshSculptTool::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 280 · prototype

```
UE_API void UDynamicMeshSculptTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0667.md#sym-666754)

<a id="sym-668377"></a>

## UDynamicMeshSculptTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 282 · function

```
bool UDynamicMeshSculptTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 282–282

```
282 Возвращает true
```

<a id="sym-668378"></a>

## UDynamicMeshSculptTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 283 · function

```
bool UDynamicMeshSculptTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 283–283

```
283 Возвращает true
```

<a id="sym-668379"></a>

## UDynamicMeshSculptTool::HitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 285 · prototype

```
UE_API bool UDynamicMeshSculptTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-0667.md#sym-666702)

<a id="sym-668380"></a>

## UDynamicMeshSculptTool::OnBeginDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 287 · prototype

```
UE_API void UDynamicMeshSculptTool::OnBeginDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0667.md#sym-666703)

<a id="sym-668381"></a>

## UDynamicMeshSculptTool::OnUpdateDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 288 · prototype

```
UE_API void UDynamicMeshSculptTool::OnUpdateDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0667.md#sym-666706)

<a id="sym-668382"></a>

## UDynamicMeshSculptTool::OnEndDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 289 · prototype

```
UE_API void UDynamicMeshSculptTool::OnEndDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0667.md#sym-666749)

<a id="sym-668383"></a>

## UDynamicMeshSculptTool::OnCancelDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 290 · prototype

```
UE_API void UDynamicMeshSculptTool::OnCancelDrag()
```

[Разбор связанной реализации](symbols-0667.md#sym-666750)

<a id="sym-668384"></a>

## UDynamicMeshSculptTool::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 292 · prototype

```
UE_API FInputRayHit UDynamicMeshSculptTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0667.md#sym-666751)

<a id="sym-668385"></a>

## UDynamicMeshSculptTool::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 293 · prototype

```
UE_API bool UDynamicMeshSculptTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0667.md#sym-666752)

<a id="sym-668386"></a>

## UDynamicMeshSculptTool::SetEnableRemeshing

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 295 · function

```
void UDynamicMeshSculptTool::SetEnableRemeshing(bool bEnable)
```

Выполняет присваивание bEnableRemeshing из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 295–295

```
295 Записывает в bEnableRemeshing значение bEnable
```

<a id="sym-668387"></a>

## UDynamicMeshSculptTool::GetEnableRemeshing

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 296 · function

```
bool UDynamicMeshSculptTool::GetEnableRemeshing() const
```

AST · строки 296–296

```
296 Возвращает bEnableRemeshing
```

<a id="sym-668388"></a>

## UDynamicMeshSculptTool::DiscardAttributes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 298 · prototype

```
UE_API void UDynamicMeshSculptTool::DiscardAttributes()
```

[Разбор связанной реализации](symbols-0667.md#sym-666820)

<a id="sym-668389"></a>

## UDynamicMeshSculptTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 300 · prototype

```
UE_API void UDynamicMeshSculptTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0667.md#sym-666700)

<a id="sym-668390"></a>

## UDynamicMeshSculptTool::GetWorldSpaceFocusBox

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 303 · prototype

```
UE_API FBox UDynamicMeshSculptTool::GetWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-0667.md#sym-666701)

Комментарий исходника

```
IInteractiveToolCameraFocusAPI override to focus on brush w/ 'F'
```

<a id="sym-668391"></a>

## UDynamicMeshSculptTool::IncreaseBrushRadiusAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 334 · prototype

```
UE_API void UDynamicMeshSculptTool::IncreaseBrushRadiusAction()
```

[Разбор связанной реализации](symbols-0667.md#sym-666781)

<a id="sym-668392"></a>

## UDynamicMeshSculptTool::DecreaseBrushRadiusAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 335 · prototype

```
UE_API void UDynamicMeshSculptTool::DecreaseBrushRadiusAction()
```

[Разбор связанной реализации](symbols-0667.md#sym-666782)

<a id="sym-668393"></a>

## UDynamicMeshSculptTool::IncreaseBrushRadiusSmallStepAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 336 · prototype

```
UE_API void UDynamicMeshSculptTool::IncreaseBrushRadiusSmallStepAction()
```

[Разбор связанной реализации](symbols-0667.md#sym-666783)

<a id="sym-668394"></a>

## UDynamicMeshSculptTool::DecreaseBrushRadiusSmallStepAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 337 · prototype

```
UE_API void UDynamicMeshSculptTool::DecreaseBrushRadiusSmallStepAction()
```

[Разбор связанной реализации](symbols-0667.md#sym-666784)

<a id="sym-668395"></a>

## UDynamicMeshSculptTool::IncreaseBrushSpeedAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 339 · prototype

```
UE_API void UDynamicMeshSculptTool::IncreaseBrushSpeedAction()
```

[Разбор связанной реализации](symbols-0667.md#sym-666785)

<a id="sym-668396"></a>

## UDynamicMeshSculptTool::DecreaseBrushSpeedAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 340 · prototype

```
UE_API void UDynamicMeshSculptTool::DecreaseBrushSpeedAction()
```

[Разбор связанной реализации](symbols-0667.md#sym-666786)

<a id="sym-668397"></a>

## UDynamicMeshSculptTool::NextHistoryBrushModeAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 342 · prototype

```
UE_API void UDynamicMeshSculptTool::NextHistoryBrushModeAction()
```

[Разбор связанной реализации](symbols-0667.md#sym-666787)

<a id="sym-668398"></a>

## UDynamicMeshSculptTool::PreviousHistoryBrushModeAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 343 · prototype

```
UE_API void UDynamicMeshSculptTool::PreviousHistoryBrushModeAction()
```

[Разбор связанной реализации](symbols-0667.md#sym-666788)

<a id="sym-668399"></a>

## UDynamicMeshSculptTool::OnDynamicMeshComponentChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 373 · prototype

```
UE_API void UDynamicMeshSculptTool::OnDynamicMeshComponentChanged()
```

[Разбор связанной реализации](symbols-0667.md#sym-666699)

Комментарий исходника

```
realtime visualization
```

<a id="sym-668400"></a>

## UDynamicMeshSculptTool::UpdateMaterialMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 388 · prototype

```
UE_API void UDynamicMeshSculptTool::UpdateMaterialMode(EMeshEditingMaterialModes NewMode)
```

[Разбор связанной реализации](symbols-0667.md#sym-666806)

<a id="sym-668401"></a>

## UDynamicMeshSculptTool::UpdateFlatShadingSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 389 · prototype

```
UE_API void UDynamicMeshSculptTool::UpdateFlatShadingSetting(bool bNewValue)
```

[Разбор связанной реализации](symbols-0667.md#sym-666807)

<a id="sym-668402"></a>

## UDynamicMeshSculptTool::UpdateColorSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 390 · prototype

```
UE_API void UDynamicMeshSculptTool::UpdateColorSetting(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-0667.md#sym-666808)

<a id="sym-668403"></a>

## UDynamicMeshSculptTool::UpdateOpacitySetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 391 · prototype

```
UE_API void UDynamicMeshSculptTool::UpdateOpacitySetting(double Opacity)
```

[Разбор связанной реализации](symbols-0667.md#sym-666809)

<a id="sym-668404"></a>

## UDynamicMeshSculptTool::UpdateTwoSidedSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 392 · prototype

```
UE_API void UDynamicMeshSculptTool::UpdateTwoSidedSetting(bool bOn)
```

[Разбор связанной реализации](symbols-0667.md#sym-666810)

<a id="sym-668405"></a>

## UDynamicMeshSculptTool::UpdateCustomMaterial

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 393 · prototype

```
UE_API void UDynamicMeshSculptTool::UpdateCustomMaterial(TWeakObjectPtr<UMaterialInterface> NewMaterial)
```

[Разбор связанной реализации](symbols-0667.md#sym-666811)

<a id="sym-668406"></a>

## UDynamicMeshSculptTool::UpdateImageSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 394 · prototype

```
UE_API void UDynamicMeshSculptTool::UpdateImageSetting(UTexture2D * NewImage)
```

[Разбор связанной реализации](symbols-0667.md#sym-666812)

<a id="sym-668407"></a>

## UDynamicMeshSculptTool::UpdateBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 395 · prototype

```
UE_API void UDynamicMeshSculptTool::UpdateBrushType(EDynamicMeshSculptBrushType BrushType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666813)

<a id="sym-668408"></a>

## UDynamicMeshSculptTool::UpdateGizmoFromProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 396 · prototype

```
UE_API void UDynamicMeshSculptTool::UpdateGizmoFromProperties()
```

[Разбор связанной реализации](symbols-0667.md#sym-666818)

<a id="sym-668409"></a>

## UDynamicMeshSculptTool::CalculateBrushRadius

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 400 · prototype

```
UE_API void UDynamicMeshSculptTool::CalculateBrushRadius()
```

[Разбор связанной реализации](symbols-0667.md#sym-666707)

<a id="sym-668410"></a>

## UDynamicMeshSculptTool::ScheduleRemeshPass

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 404 · prototype

```
UE_API void UDynamicMeshSculptTool::ScheduleRemeshPass()
```

[Разбор связанной реализации](symbols-0667.md#sym-666760)

<a id="sym-668411"></a>

## UDynamicMeshSculptTool::ConfigureRemesher

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 405 · prototype

```
UE_API void UDynamicMeshSculptTool::ConfigureRemesher(UE::Geometry::FSubRegionRemesher & Remesher)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2016](symbols-0667.md#sym-666766) · [строка 2113](symbols-0667.md#sym-666769)

<a id="sym-668412"></a>

## UDynamicMeshSculptTool::InitializeRemesherROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 406 · prototype

```
UE_API void UDynamicMeshSculptTool::InitializeRemesherROI(UE::Geometry::FSubRegionRemesher & Remesher)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2023](symbols-0667.md#sym-666767) · [строка 2114](symbols-0667.md#sym-666769)

<a id="sym-668413"></a>

## UDynamicMeshSculptTool::InitializeActiveRemesher

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 409 · prototype

```
UE_API void UDynamicMeshSculptTool::InitializeActiveRemesher()
```

[Разбор связанной реализации](symbols-0667.md#sym-666766)

<a id="sym-668414"></a>

## UDynamicMeshSculptTool::PrecomputeRemesherROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 410 · prototype

```
UE_API void UDynamicMeshSculptTool::PrecomputeRemesherROI()
```

[Разбор связанной реализации](symbols-0667.md#sym-666767)

<a id="sym-668415"></a>

## UDynamicMeshSculptTool::RemeshROIPass_ActiveRemesher

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 411 · prototype

```
UE_API void UDynamicMeshSculptTool::RemeshROIPass_ActiveRemesher(bool bHasPrecomputedROI)
```

[Разбор связанной реализации](symbols-0667.md#sym-666768)

<a id="sym-668416"></a>

## UDynamicMeshSculptTool::UpdateROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 432 · prototype

```
UE_API void UDynamicMeshSculptTool::UpdateROI(const FVector3d & BrushPos)
```

[Разбор связанной реализации](symbols-0667.md#sym-666704)

Комментарий исходника

```
TSet<int> TriangleROI;
```

<a id="sym-668417"></a>

## UDynamicMeshSculptTool::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 451 · prototype

```
UE_API void UDynamicMeshSculptTool::ApplyStamp(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0667.md#sym-666708)

<a id="sym-668418"></a>

## UDynamicMeshSculptTool::UpdateTarget

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 457 · prototype

```
UE_API void UDynamicMeshSculptTool::UpdateTarget()
```

[Разбор связанной реализации](symbols-0667.md#sym-666774)

<a id="sym-668419"></a>

## UDynamicMeshSculptTool::GetTargetMeshNearest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 458 · prototype

```
UE_API bool UDynamicMeshSculptTool::GetTargetMeshNearest(const FVector3d & Position,double SearchRadius,FVector3d & TargetPosOut,FVector3d & TargetNormalOut)
```

[Разбор связанной реализации](symbols-0667.md#sym-666778)

<a id="sym-668420"></a>

## UDynamicMeshSculptTool::FindHitSculptMeshTriangle

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 460 · prototype

```
UE_API int UDynamicMeshSculptTool::FindHitSculptMeshTriangle(const FRay3d & LocalRay)
```

[Разбор связанной реализации](symbols-0667.md#sym-666742)

<a id="sym-668421"></a>

## UDynamicMeshSculptTool::FindHitTargetMeshTriangle

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 461 · prototype

```
UE_API int UDynamicMeshSculptTool::FindHitTargetMeshTriangle(const FRay3d & LocalRay)
```

[Разбор связанной реализации](symbols-0667.md#sym-666743)

<a id="sym-668422"></a>

## UDynamicMeshSculptTool::IsHitTriangleBackFacing

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 462 · prototype

```
UE_API bool UDynamicMeshSculptTool::IsHitTriangleBackFacing(int32 TriangleID,const FDynamicMesh3 * QueryMesh)
```

[Разбор связанной реализации](symbols-0667.md#sym-666741)

<a id="sym-668423"></a>

## UDynamicMeshSculptTool::UpdateBrushPosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 464 · prototype

```
UE_API bool UDynamicMeshSculptTool::UpdateBrushPosition(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0667.md#sym-666748)

<a id="sym-668424"></a>

## UDynamicMeshSculptTool::UpdateBrushPositionOnActivePlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 465 · prototype

```
UE_API bool UDynamicMeshSculptTool::UpdateBrushPositionOnActivePlane(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0667.md#sym-666744)

<a id="sym-668425"></a>

## UDynamicMeshSculptTool::UpdateBrushPositionOnTargetMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 466 · prototype

```
UE_API bool UDynamicMeshSculptTool::UpdateBrushPositionOnTargetMesh(const FRay & WorldRay,bool bFallbackToViewPlane)
```

[Разбор связанной реализации](symbols-0667.md#sym-666745)

<a id="sym-668426"></a>

## UDynamicMeshSculptTool::UpdateBrushPositionOnSculptMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 467 · prototype

```
UE_API bool UDynamicMeshSculptTool::UpdateBrushPositionOnSculptMesh(const FRay & WorldRay,bool bFallbackToViewPlane)
```

[Разбор связанной реализации](symbols-0667.md#sym-666746)

<a id="sym-668427"></a>

## UDynamicMeshSculptTool::AlignBrushToView

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 468 · prototype

```
UE_API void UDynamicMeshSculptTool::AlignBrushToView()
```

[Разбор связанной реализации](symbols-0667.md#sym-666747)

<a id="sym-668428"></a>

## UDynamicMeshSculptTool::ApplySmoothBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 470 · prototype

```
UE_API bool UDynamicMeshSculptTool::ApplySmoothBrush(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0667.md#sym-666715)

<a id="sym-668429"></a>

## UDynamicMeshSculptTool::ApplyMoveBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 471 · prototype

```
UE_API bool UDynamicMeshSculptTool::ApplyMoveBrush(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0667.md#sym-666717)

<a id="sym-668430"></a>

## UDynamicMeshSculptTool::ApplyOffsetBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 472 · prototype

```
UE_API bool UDynamicMeshSculptTool::ApplyOffsetBrush(const FRay & WorldRay,bool bUseViewDirection)
```

[Разбор связанной реализации](symbols-0667.md#sym-666719)

<a id="sym-668431"></a>

## UDynamicMeshSculptTool::ApplySculptMaxBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 473 · prototype

```
UE_API bool UDynamicMeshSculptTool::ApplySculptMaxBrush(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0667.md#sym-666721)

<a id="sym-668432"></a>

## UDynamicMeshSculptTool::ApplyPinchBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 474 · prototype

```
UE_API bool UDynamicMeshSculptTool::ApplyPinchBrush(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0667.md#sym-666723)

<a id="sym-668433"></a>

## UDynamicMeshSculptTool::ApplyInflateBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 475 · prototype

```
UE_API bool UDynamicMeshSculptTool::ApplyInflateBrush(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0667.md#sym-666732)

<a id="sym-668434"></a>

## UDynamicMeshSculptTool::ApplyPlaneBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 476 · prototype

```
UE_API bool UDynamicMeshSculptTool::ApplyPlaneBrush(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0667.md#sym-666726)

<a id="sym-668435"></a>

## UDynamicMeshSculptTool::ApplyFixedPlaneBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 477 · prototype

```
UE_API bool UDynamicMeshSculptTool::ApplyFixedPlaneBrush(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0667.md#sym-666728)

<a id="sym-668436"></a>

## UDynamicMeshSculptTool::ApplyFlattenBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 478 · prototype

```
UE_API bool UDynamicMeshSculptTool::ApplyFlattenBrush(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0667.md#sym-666730)

<a id="sym-668437"></a>

## UDynamicMeshSculptTool::ApplyResampleBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 479 · prototype

```
UE_API bool UDynamicMeshSculptTool::ApplyResampleBrush(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0667.md#sym-666735)

<a id="sym-668438"></a>

## UDynamicMeshSculptTool::ApplyPullKelvinBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 480 · prototype

```
UE_API bool UDynamicMeshSculptTool::ApplyPullKelvinBrush(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0667.md#sym-666737)

<a id="sym-668439"></a>

## UDynamicMeshSculptTool::ApplyPullSharpKelvinBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 481 · prototype

```
UE_API bool UDynamicMeshSculptTool::ApplyPullSharpKelvinBrush(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0667.md#sym-666738)

<a id="sym-668440"></a>

## UDynamicMeshSculptTool::ApplyTwistKelvinBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 482 · prototype

```
UE_API bool UDynamicMeshSculptTool::ApplyTwistKelvinBrush(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0667.md#sym-666739)

<a id="sym-668441"></a>

## UDynamicMeshSculptTool::ApplyScaleKelvinBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 483 · prototype

```
UE_API bool UDynamicMeshSculptTool::ApplyScaleKelvinBrush(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0667.md#sym-666740)

<a id="sym-668442"></a>

## UDynamicMeshSculptTool::CalculateBrushFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 487 · prototype

```
UE_API double UDynamicMeshSculptTool::CalculateBrushFalloff(double Distance)
```

[Разбор связанной реализации](symbols-0667.md#sym-666712)

<a id="sym-668443"></a>

## UDynamicMeshSculptTool::SyncMeshWithPositionBuffer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 489 · prototype

```
UE_API void UDynamicMeshSculptTool::SyncMeshWithPositionBuffer(FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-0667.md#sym-666713)

<a id="sym-668444"></a>

## UDynamicMeshSculptTool::ComputeROIBrushPlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 492 · prototype

```
UE_API UE::Geometry::FFrame3d UDynamicMeshSculptTool::ComputeROIBrushPlane(const FVector3d & BrushCenter,bool bIgnoreDepth,bool bViewAligned)
```

[Разбор связанной реализации](symbols-0667.md#sym-666725)

<a id="sym-668445"></a>

## UDynamicMeshSculptTool::RecalculateNormals_PerVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 496 · prototype

```
UE_API void UDynamicMeshSculptTool::RecalculateNormals_PerVertex(const TSet<int32> & Triangles)
```

[Разбор связанной реализации](symbols-0667.md#sym-666770)

<a id="sym-668446"></a>

## UDynamicMeshSculptTool::RecalculateNormals_Overlay

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 497 · prototype

```
UE_API void UDynamicMeshSculptTool::RecalculateNormals_Overlay(const TSet<int32> & Triangles)
```

[Разбор связанной реализации](symbols-0667.md#sym-666772)

<a id="sym-668447"></a>

## UDynamicMeshSculptTool::PrecomputeRemeshInfo

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 504 · prototype

```
UE_API void UDynamicMeshSculptTool::PrecomputeRemeshInfo()
```

[Разбор связанной реализации](symbols-0667.md#sym-666759)

<a id="sym-668448"></a>

## UDynamicMeshSculptTool::RemeshROIPass

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 505 · prototype

```
UE_API void UDynamicMeshSculptTool::RemeshROIPass()
```

[Разбор связанной реализации](symbols-0667.md#sym-666769)

<a id="sym-668449"></a>

## UDynamicMeshSculptTool::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 511 · prototype

```
UE_API void UDynamicMeshSculptTool::BeginChange(bool bIsVertexChange)
```

[Разбор связанной реализации](symbols-0667.md#sym-666802)

<a id="sym-668450"></a>

## UDynamicMeshSculptTool::EndChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 512 · prototype

```
UE_API void UDynamicMeshSculptTool::EndChange()
```

[Разбор связанной реализации](symbols-0667.md#sym-666803)

<a id="sym-668451"></a>

## UDynamicMeshSculptTool::CancelChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 513 · prototype

```
UE_API void UDynamicMeshSculptTool::CancelChange()
```

[Разбор связанной реализации](symbols-0667.md#sym-666804)

<a id="sym-668452"></a>

## UDynamicMeshSculptTool::SaveActiveROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 514 · prototype

```
UE_API void UDynamicMeshSculptTool::SaveActiveROI()
```

[Разбор связанной реализации](symbols-0667.md#sym-666805)

<a id="sym-668453"></a>

## UDynamicMeshSculptTool::EstimateIntialSafeTargetLength

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 516 · prototype

```
UE_API double UDynamicMeshSculptTool::EstimateIntialSafeTargetLength(const FDynamicMesh3 & Mesh,int MinTargetTriCount)
```

[Разбор связанной реализации](symbols-0667.md#sym-666779)

<a id="sym-668454"></a>

## UDynamicMeshSculptTool::MakeDefaultSphereMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 521 · prototype

```
UE_API UPreviewMesh * UDynamicMeshSculptTool::MakeDefaultSphereMesh(UObject * Parent,UWorld * World,int Resolution=32)
```

[Разбор связанной реализации](symbols-0667.md#sym-666780)

<a id="sym-668455"></a>

## UDynamicMeshSculptTool::PlaneTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 534 · prototype

```
UE_API void UDynamicMeshSculptTool::PlaneTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0667.md#sym-666815)

<a id="sym-668456"></a>

## UDynamicMeshSculptTool::SetFixedSculptPlaneFromWorldPos

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 544 · prototype

```
UE_API void UDynamicMeshSculptTool::SetFixedSculptPlaneFromWorldPos(const FVector & Position,const FVector & Normal,EPendingWorkPlaneUpdate UpdateType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666814)

<a id="sym-668457"></a>

## UDynamicMeshSculptTool::UpdateFixedSculptPlanePosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 545 · prototype

```
UE_API void UDynamicMeshSculptTool::UpdateFixedSculptPlanePosition(const FVector & Position)
```

[Разбор связанной реализации](symbols-0667.md#sym-666816)

<a id="sym-668458"></a>

## UDynamicMeshSculptTool::UpdateFixedSculptPlaneRotation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 546 · prototype

```
UE_API void UDynamicMeshSculptTool::UpdateFixedSculptPlaneRotation(const FQuat & Rotation)
```

[Разбор связанной реализации](symbols-0667.md#sym-666817)

<a id="sym-668459"></a>

## UDynamicMeshSculptTool::UpdateFixedPlaneGizmoVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/DynamicMeshSculptTool.h, строка 547 · prototype

```
UE_API void UDynamicMeshSculptTool::UpdateFixedPlaneGizmoVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-0667.md#sym-666819)

<a id="sym-668460"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 23 · prototype

```
PREDECLARE_GEOMETRY(class FGroupTopology)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-668461"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 24 · prototype

```
PREDECLARE_GEOMETRY(struct FGroupTopologySelection)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-668462"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 25 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMeshChangeTracker)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-668463"></a>

## UEditMeshPolygonsToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 56 · prototype

```
UE_API USingleTargetWithSelectionTool * UEditMeshPolygonsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666835)

<a id="sym-668464"></a>

## UEditMeshPolygonsToolBuilder::InitializeNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 57 · prototype

```
UE_API void UEditMeshPolygonsToolBuilder::InitializeNewTool(USingleTargetWithSelectionTool * Tool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666836)

<a id="sym-668465"></a>

## UEditMeshPolygonsToolBuilder::RequiresInputSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 59 · function

```
bool UEditMeshPolygonsToolBuilder::RequiresInputSelection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–59

```
59 Возвращает false
```

<a id="sym-668466"></a>

## UEditMeshPolygonsActionModeToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 165 · prototype

```
UE_API bool UEditMeshPolygonsActionModeToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666837)

<a id="sym-668467"></a>

## UEditMeshPolygonsActionModeToolBuilder::InitializeNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 166 · prototype

```
UE_API void UEditMeshPolygonsActionModeToolBuilder::InitializeNewTool(USingleTargetWithSelectionTool * Tool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666838)

<a id="sym-668468"></a>

## UEditMeshPolygonsSelectionModeToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 187 · prototype

```
UE_API bool UEditMeshPolygonsSelectionModeToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666840)

<a id="sym-668469"></a>

## UEditMeshPolygonsSelectionModeToolBuilder::InitializeNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 188 · prototype

```
UE_API void UEditMeshPolygonsSelectionModeToolBuilder::InitializeNewTool(USingleTargetWithSelectionTool * Tool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666841)

<a id="sym-668470"></a>

## UEditMeshPolygonsToolActionPropertySet::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 201 · function

```
void UEditMeshPolygonsToolActionPropertySet::Initialize(UEditMeshPolygonsTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 201–201

```
201 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-668471"></a>

## UEditMeshPolygonsToolActionPropertySet::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 203 · prototype

```
UE_API void UEditMeshPolygonsToolActionPropertySet::PostAction(EEditMeshPolygonsToolActions Action)
```

[Разбор связанной реализации](symbols-0667.md#sym-666844)

<a id="sym-668472"></a>

## UPolyEditTopologyProperties::RegenerateExtraCorners

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 224 · function

```
void UPolyEditTopologyProperties::RegenerateExtraCorners()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::RegenerateExtraCorners. Сам вызов записан как отдельная инструкция.

AST · строки 224–224

```
224 Вызывает PostAction(EEditMeshPolygonsToolActions::RegenerateExtraCorners)
```

<a id="sym-668473"></a>

## UEditMeshPolygonsToolActions::Extrude

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 245 · function

```
void UEditMeshPolygonsToolActions::Extrude()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::Extrude. Сам вызов записан как отдельная инструкция.

AST · строки 245–245

```
245 Вызывает PostAction(EEditMeshPolygonsToolActions::Extrude)
```

<a id="sym-668474"></a>

## UEditMeshPolygonsToolActions::PushPull

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 249 · function

```
void UEditMeshPolygonsToolActions::PushPull()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::PushPull. Сам вызов записан как отдельная инструкция.

AST · строки 249–249

```
249 Вызывает PostAction(EEditMeshPolygonsToolActions::PushPull)
```

<a id="sym-668475"></a>

## UEditMeshPolygonsToolActions::Offset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 253 · function

```
void UEditMeshPolygonsToolActions::Offset()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::Offset. Сам вызов записан как отдельная инструкция.

AST · строки 253–253

```
253 Вызывает PostAction(EEditMeshPolygonsToolActions::Offset)
```

<a id="sym-668476"></a>

## UEditMeshPolygonsToolActions::Inset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 261 · function

```
void UEditMeshPolygonsToolActions::Inset()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::Inset. Сам вызов записан как отдельная инструкция.

AST · строки 261–261

```
261 Вызывает PostAction(EEditMeshPolygonsToolActions::Inset)
```

<a id="sym-668477"></a>

## UEditMeshPolygonsToolActions::Outset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 269 · function

```
void UEditMeshPolygonsToolActions::Outset()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::Outset. Сам вызов записан как отдельная инструкция.

AST · строки 269–269

```
269 Вызывает PostAction(EEditMeshPolygonsToolActions::Outset)
```

<a id="sym-668478"></a>

## UEditMeshPolygonsToolActions::Bevel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 273 · function

```
void UEditMeshPolygonsToolActions::Bevel()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::BevelFaces. Сам вызов записан как отдельная инструкция.

AST · строки 273–273

```
273 Вызывает PostAction(EEditMeshPolygonsToolActions::BevelFaces)
```

<a id="sym-668479"></a>

## UEditMeshPolygonsToolActions::Merge

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 277 · function

```
void UEditMeshPolygonsToolActions::Merge()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::Merge. Сам вызов записан как отдельная инструкция.

AST · строки 277–277

```
277 Вызывает PostAction(EEditMeshPolygonsToolActions::Merge)
```

<a id="sym-668480"></a>

## UEditMeshPolygonsToolActions::Delete

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 281 · function

```
void UEditMeshPolygonsToolActions::Delete()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::Delete. Сам вызов записан как отдельная инструкция.

AST · строки 281–281

```
281 Вызывает PostAction(EEditMeshPolygonsToolActions::Delete)
```

<a id="sym-668481"></a>

## UEditMeshPolygonsToolActions::CutFaces

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 285 · function

```
void UEditMeshPolygonsToolActions::CutFaces()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::CutFaces. Сам вызов записан как отдельная инструкция.

AST · строки 285–285

```
285 Вызывает PostAction(EEditMeshPolygonsToolActions::CutFaces)
```

<a id="sym-668482"></a>

## UEditMeshPolygonsToolActions::RecalcNormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 289 · function

```
void UEditMeshPolygonsToolActions::RecalcNormals()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::RecalculateNormals. Сам вызов записан как отдельная инструкция.

AST · строки 289–289

```
289 Вызывает PostAction(EEditMeshPolygonsToolActions::RecalculateNormals)
```

<a id="sym-668483"></a>

## UEditMeshPolygonsToolActions::Flip

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 293 · function

```
void UEditMeshPolygonsToolActions::Flip()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::FlipNormals. Сам вызов записан как отдельная инструкция.

AST · строки 293–293

```
293 Вызывает PostAction(EEditMeshPolygonsToolActions::FlipNormals)
```

<a id="sym-668484"></a>

## UEditMeshPolygonsToolActions::Retriangulate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 297 · function

```
void UEditMeshPolygonsToolActions::Retriangulate()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::Retriangulate. Сам вызов записан как отдельная инструкция.

AST · строки 297–297

```
297 Вызывает PostAction(EEditMeshPolygonsToolActions::Retriangulate)
```

<a id="sym-668485"></a>

## UEditMeshPolygonsToolActions::Decompose

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 301 · function

```
void UEditMeshPolygonsToolActions::Decompose()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::Decompose. Сам вызов записан как отдельная инструкция.

AST · строки 301–301

```
301 Вызывает PostAction(EEditMeshPolygonsToolActions::Decompose)
```

<a id="sym-668486"></a>

## UEditMeshPolygonsToolActions::Disconnect

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 305 · function

```
void UEditMeshPolygonsToolActions::Disconnect()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::Disconnect. Сам вызов записан как отдельная инструкция.

AST · строки 305–305

```
305 Вызывает PostAction(EEditMeshPolygonsToolActions::Disconnect)
```

<a id="sym-668487"></a>

## UEditMeshPolygonsToolActions::Duplicate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 309 · function

```
void UEditMeshPolygonsToolActions::Duplicate()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::Duplicate. Сам вызов записан как отдельная инструкция.

AST · строки 309–309

```
309 Вызывает PostAction(EEditMeshPolygonsToolActions::Duplicate)
```

<a id="sym-668488"></a>

## UEditMeshPolygonsToolActions::InsertEdgeLoop

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 313 · function

```
void UEditMeshPolygonsToolActions::InsertEdgeLoop()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::InsertEdgeLoop. Сам вызов записан как отдельная инструкция.

AST · строки 313–313

```
313 Вызывает PostAction(EEditMeshPolygonsToolActions::InsertEdgeLoop)
```

<a id="sym-668489"></a>

## UEditMeshPolygonsToolActions::InsertEdge

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 317 · function

```
void UEditMeshPolygonsToolActions::InsertEdge()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::InsertEdge. Сам вызов записан как отдельная инструкция.

AST · строки 317–317

```
317 Вызывает PostAction(EEditMeshPolygonsToolActions::InsertEdge)
```

<a id="sym-668490"></a>

## UEditMeshPolygonsToolActions::SimplifyByGroups

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 321 · function

```
void UEditMeshPolygonsToolActions::SimplifyByGroups()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::SimplifyByGroups. Сам вызов записан как отдельная инструкция.

AST · строки 321–321

```
321 Вызывает PostAction(EEditMeshPolygonsToolActions::SimplifyByGroups)
```

<a id="sym-668491"></a>

## UEditMeshPolygonsToolActions_Triangles::Extrude

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 334 · function

```
void UEditMeshPolygonsToolActions_Triangles::Extrude()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::Extrude. Сам вызов записан как отдельная инструкция.

AST · строки 334–334

```
334 Вызывает PostAction(EEditMeshPolygonsToolActions::Extrude)
```

<a id="sym-668492"></a>

## UEditMeshPolygonsToolActions_Triangles::PushPull

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 338 · function

```
void UEditMeshPolygonsToolActions_Triangles::PushPull()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::PushPull. Сам вызов записан как отдельная инструкция.

AST · строки 338–338

```
338 Вызывает PostAction(EEditMeshPolygonsToolActions::PushPull)
```

<a id="sym-668493"></a>

## UEditMeshPolygonsToolActions_Triangles::Offset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 342 · function

```
void UEditMeshPolygonsToolActions_Triangles::Offset()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::Offset. Сам вызов записан как отдельная инструкция.

AST · строки 342–342

```
342 Вызывает PostAction(EEditMeshPolygonsToolActions::Offset)
```

<a id="sym-668494"></a>

## UEditMeshPolygonsToolActions_Triangles::Inset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 346 · function

```
void UEditMeshPolygonsToolActions_Triangles::Inset()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::Inset. Сам вызов записан как отдельная инструкция.

AST · строки 346–346

```
346 Вызывает PostAction(EEditMeshPolygonsToolActions::Inset)
```

<a id="sym-668495"></a>

## UEditMeshPolygonsToolActions_Triangles::Outset

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 350 · function

```
void UEditMeshPolygonsToolActions_Triangles::Outset()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::Outset. Сам вызов записан как отдельная инструкция.

AST · строки 350–350

```
350 Вызывает PostAction(EEditMeshPolygonsToolActions::Outset)
```

<a id="sym-668496"></a>

## UEditMeshPolygonsToolActions_Triangles::Delete

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 354 · function

```
void UEditMeshPolygonsToolActions_Triangles::Delete()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::Delete. Сам вызов записан как отдельная инструкция.

AST · строки 354–354

```
354 Вызывает PostAction(EEditMeshPolygonsToolActions::Delete)
```

<a id="sym-668497"></a>

## UEditMeshPolygonsToolActions_Triangles::CutFaces

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 358 · function

```
void UEditMeshPolygonsToolActions_Triangles::CutFaces()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::CutFaces. Сам вызов записан как отдельная инструкция.

AST · строки 358–358

```
358 Вызывает PostAction(EEditMeshPolygonsToolActions::CutFaces)
```

<a id="sym-668498"></a>

## UEditMeshPolygonsToolActions_Triangles::RecalcNormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 362 · function

```
void UEditMeshPolygonsToolActions_Triangles::RecalcNormals()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::RecalculateNormals. Сам вызов записан как отдельная инструкция.

AST · строки 362–362

```
362 Вызывает PostAction(EEditMeshPolygonsToolActions::RecalculateNormals)
```

<a id="sym-668499"></a>

## UEditMeshPolygonsToolActions_Triangles::Flip

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 366 · function

```
void UEditMeshPolygonsToolActions_Triangles::Flip()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::FlipNormals. Сам вызов записан как отдельная инструкция.

AST · строки 366–366

```
366 Вызывает PostAction(EEditMeshPolygonsToolActions::FlipNormals)
```

<a id="sym-668500"></a>

## UEditMeshPolygonsToolActions_Triangles::Disconnect

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 370 · function

```
void UEditMeshPolygonsToolActions_Triangles::Disconnect()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::Disconnect. Сам вызов записан как отдельная инструкция.

AST · строки 370–370

```
370 Вызывает PostAction(EEditMeshPolygonsToolActions::Disconnect)
```

<a id="sym-668501"></a>

## UEditMeshPolygonsToolActions_Triangles::Duplicate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 374 · function

```
void UEditMeshPolygonsToolActions_Triangles::Duplicate()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::Duplicate. Сам вызов записан как отдельная инструкция.

AST · строки 374–374

```
374 Вызывает PostAction(EEditMeshPolygonsToolActions::Duplicate)
```

<a id="sym-668502"></a>

## UEditMeshPolygonsToolActions_Triangles::Poke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 378 · function

```
void UEditMeshPolygonsToolActions_Triangles::Poke()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::PokeSingleFace. Сам вызов записан как отдельная инструкция.

AST · строки 378–378

```
378 Вызывает PostAction(EEditMeshPolygonsToolActions::PokeSingleFace)
```

<a id="sym-668503"></a>

## UEditMeshPolygonsToolUVActions::PlanarProjection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 394 · function

```
void UEditMeshPolygonsToolUVActions::PlanarProjection()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::PlanarProjectionUV. Сам вызов записан как отдельная инструкция.

AST · строки 394–397

```
396 Вызывает PostAction(EEditMeshPolygonsToolActions::PlanarProjectionUV)
```

<a id="sym-668504"></a>

## UEditMeshPolygonsToolEdgeActions::WeldCentered

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 411 · function

```
void UEditMeshPolygonsToolEdgeActions::WeldCentered()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::WeldEdgesCentered. Сам вызов записан как отдельная инструкция.

AST · строки 411–411

```
411 Вызывает PostAction(EEditMeshPolygonsToolActions::WeldEdgesCentered)
```

<a id="sym-668505"></a>

## UEditMeshPolygonsToolEdgeActions::Weld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 415 · function

```
void UEditMeshPolygonsToolEdgeActions::Weld()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::WeldEdges. Сам вызов записан как отдельная инструкция.

AST · строки 415–415

```
415 Вызывает PostAction(EEditMeshPolygonsToolActions::WeldEdges)
```

<a id="sym-668506"></a>

## UEditMeshPolygonsToolEdgeActions::Straighten

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 419 · function

```
void UEditMeshPolygonsToolEdgeActions::Straighten()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::StraightenEdge. Сам вызов записан как отдельная инструкция.

AST · строки 419–419

```
419 Вызывает PostAction(EEditMeshPolygonsToolActions::StraightenEdge)
```

<a id="sym-668507"></a>

## UEditMeshPolygonsToolEdgeActions::FillHole

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 423 · function

```
void UEditMeshPolygonsToolEdgeActions::FillHole()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::FillHole. Сам вызов записан как отдельная инструкция.

AST · строки 423–423

```
423 Вызывает PostAction(EEditMeshPolygonsToolActions::FillHole)
```

<a id="sym-668508"></a>

## UEditMeshPolygonsToolEdgeActions::Bevel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 427 · function

```
void UEditMeshPolygonsToolEdgeActions::Bevel()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::BevelEdges. Сам вызов записан как отдельная инструкция.

AST · строки 427–427

```
427 Вызывает PostAction(EEditMeshPolygonsToolActions::BevelEdges)
```

<a id="sym-668509"></a>

## UEditMeshPolygonsToolEdgeActions::Bridge

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 431 · function

```
void UEditMeshPolygonsToolEdgeActions::Bridge()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::BridgeEdges. Сам вызов записан как отдельная инструкция.

AST · строки 431–431

```
431 Вызывает PostAction(EEditMeshPolygonsToolActions::BridgeEdges)
```

<a id="sym-668510"></a>

## UEditMeshPolygonsToolEdgeActions::Extrude

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 435 · function

```
void UEditMeshPolygonsToolEdgeActions::Extrude()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::ExtrudeEdges. Сам вызов записан как отдельная инструкция.

AST · строки 435–435

```
435 Вызывает PostAction(EEditMeshPolygonsToolActions::ExtrudeEdges)
```

<a id="sym-668511"></a>

## UEditMeshPolygonsToolEdgeActions::Simplify

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 439 · function

```
void UEditMeshPolygonsToolEdgeActions::Simplify()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::SimplifyAlongEdges. Сам вызов записан как отдельная инструкция.

AST · строки 439–439

```
439 Вызывает PostAction(EEditMeshPolygonsToolActions::SimplifyAlongEdges)
```

<a id="sym-668512"></a>

## UEditMeshPolygonsToolEdgeActions::DeleteEdge

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 443 · function

```
void UEditMeshPolygonsToolEdgeActions::DeleteEdge()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::Delete. Сам вызов записан как отдельная инструкция.

AST · строки 443–443

```
443 Вызывает PostAction(EEditMeshPolygonsToolActions::Delete)
```

<a id="sym-668513"></a>

## UEditMeshPolygonsToolEdgeActions::Collapse

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 447 · function

```
void UEditMeshPolygonsToolEdgeActions::Collapse()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::CollapseEdge. Сам вызов записан как отдельная инструкция.

AST · строки 447–447

```
447 Вызывает PostAction(EEditMeshPolygonsToolActions::CollapseEdge)
```

<a id="sym-668514"></a>

## UEditMeshPolygonsToolEdgeActions_Triangles::WeldCentered

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 458 · function

```
void UEditMeshPolygonsToolEdgeActions_Triangles::WeldCentered()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::WeldEdgesCentered. Сам вызов записан как отдельная инструкция.

AST · строки 458–458

```
458 Вызывает PostAction(EEditMeshPolygonsToolActions::WeldEdgesCentered)
```

<a id="sym-668515"></a>

## UEditMeshPolygonsToolEdgeActions_Triangles::Weld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 462 · function

```
void UEditMeshPolygonsToolEdgeActions_Triangles::Weld()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::WeldEdges. Сам вызов записан как отдельная инструкция.

AST · строки 462–462

```
462 Вызывает PostAction(EEditMeshPolygonsToolActions::WeldEdges)
```

<a id="sym-668516"></a>

## UEditMeshPolygonsToolEdgeActions_Triangles::FillHole

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 466 · function

```
void UEditMeshPolygonsToolEdgeActions_Triangles::FillHole()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::FillHole. Сам вызов записан как отдельная инструкция.

AST · строки 466–466

```
466 Вызывает PostAction(EEditMeshPolygonsToolActions::FillHole)
```

<a id="sym-668517"></a>

## UEditMeshPolygonsToolEdgeActions_Triangles::Bridge

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 470 · function

```
void UEditMeshPolygonsToolEdgeActions_Triangles::Bridge()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::BridgeEdges. Сам вызов записан как отдельная инструкция.

AST · строки 470–470

```
470 Вызывает PostAction(EEditMeshPolygonsToolActions::BridgeEdges)
```

<a id="sym-668518"></a>

## UEditMeshPolygonsToolEdgeActions_Triangles::Extrude

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 474 · function

```
void UEditMeshPolygonsToolEdgeActions_Triangles::Extrude()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::ExtrudeEdges. Сам вызов записан как отдельная инструкция.

AST · строки 474–474

```
474 Вызывает PostAction(EEditMeshPolygonsToolActions::ExtrudeEdges)
```

<a id="sym-668519"></a>

## UEditMeshPolygonsToolEdgeActions_Triangles::Collapse

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 478 · function

```
void UEditMeshPolygonsToolEdgeActions_Triangles::Collapse()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::CollapseEdge. Сам вызов записан как отдельная инструкция.

AST · строки 478–478

```
478 Вызывает PostAction(EEditMeshPolygonsToolActions::CollapseEdge)
```

<a id="sym-668520"></a>

## UEditMeshPolygonsToolEdgeActions_Triangles::Flip

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 482 · function

```
void UEditMeshPolygonsToolEdgeActions_Triangles::Flip()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::FlipSingleEdge. Сам вызов записан как отдельная инструкция.

AST · строки 482–482

```
482 Вызывает PostAction(EEditMeshPolygonsToolActions::FlipSingleEdge)
```

<a id="sym-668521"></a>

## UEditMeshPolygonsToolEdgeActions_Triangles::Split

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 486 · function

```
void UEditMeshPolygonsToolEdgeActions_Triangles::Split()
```

Передаёт управление PostAction с аргументами EEditMeshPolygonsToolActions::SplitSingleEdge. Сам вызов записан как отдельная инструкция.

AST · строки 486–486

```
486 Вызывает PostAction(EEditMeshPolygonsToolActions::SplitSingleEdge)
```

<a id="sym-668522"></a>

## UEditMeshPolygonsTool::UEditMeshPolygonsTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 504 · prototype

```
UE_API UEditMeshPolygonsTool::UEditMeshPolygonsTool()
```

[Разбор связанной реализации](symbols-0667.md#sym-666845)

<a id="sym-668523"></a>

## UEditMeshPolygonsTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 506 · prototype

```
UE_API void UEditMeshPolygonsTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0667.md#sym-666864)

<a id="sym-668524"></a>

## UEditMeshPolygonsTool::EnableTriangleMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 507 · prototype

```
UE_API void UEditMeshPolygonsTool::EnableTriangleMode()
```

[Разбор связанной реализации](symbols-0667.md#sym-666846)

<a id="sym-668525"></a>

## UEditMeshPolygonsTool::RebuildTopologyWithGivenExtraCorners

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 510 · prototype

```
UE_API void UEditMeshPolygonsTool::RebuildTopologyWithGivenExtraCorners(const TSet<int32> & Vids)
```

[Разбор связанной реализации](symbols-0667.md#sym-666906)

Комментарий исходника

```
used by undo/redo
```

<a id="sym-668526"></a>

## UEditMeshPolygonsTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 512 · prototype

```
UE_API void UEditMeshPolygonsTool::Setup()
```

[Разбор связанной реализации](symbols-0667.md#sym-666847)

<a id="sym-668527"></a>

## UEditMeshPolygonsTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 513 · prototype

```
UE_API void UEditMeshPolygonsTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666863)

<a id="sym-668528"></a>

## UEditMeshPolygonsTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 515 · prototype

```
UE_API void UEditMeshPolygonsTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0667.md#sym-666882)

<a id="sym-668529"></a>

## UEditMeshPolygonsTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 516 · prototype

```
UE_API void UEditMeshPolygonsTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0667.md#sym-666890)

<a id="sym-668530"></a>

## UEditMeshPolygonsTool::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 517 · prototype

```
UE_API void UEditMeshPolygonsTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0667.md#sym-666891)

<a id="sym-668531"></a>

## UEditMeshPolygonsTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 519 · function

```
bool UEditMeshPolygonsTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 519–519

```
519 Возвращает true
```

<a id="sym-668532"></a>

## UEditMeshPolygonsTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 520 · function

```
bool UEditMeshPolygonsTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 520–520

```
520 Возвращает true
```

<a id="sym-668533"></a>

## UEditMeshPolygonsTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 522 · prototype

```
UE_API void UEditMeshPolygonsTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0667.md#sym-666892)

<a id="sym-668534"></a>

## UEditMeshPolygonsTool::GetWorldSpaceFocusBox

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 525 · prototype

```
UE_API FBox UEditMeshPolygonsTool::GetWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-0667.md#sym-666872)

Комментарий исходника

```
IInteractiveToolCameraFocusAPI implementation
```

<a id="sym-668535"></a>

## UEditMeshPolygonsTool::GetWorldSpaceFocusPoint

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 526 · prototype

```
UE_API bool UEditMeshPolygonsTool::GetWorldSpaceFocusPoint(const FRay & WorldRay,FVector & PointOut)
```

[Разбор связанной реализации](symbols-0667.md#sym-666873)

<a id="sym-668536"></a>

## UEditMeshPolygonsTool::NotifyActivitySelfEnded

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 529 · prototype

```
UE_API void UEditMeshPolygonsTool::NotifyActivitySelfEnded(UInteractiveToolActivity * Activity)
```

[Разбор связанной реализации](symbols-0667.md#sym-666888)

Комментарий исходника

```
IToolActivityHost
```

<a id="sym-668537"></a>

## UEditMeshPolygonsTool::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 532 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyChange(const FMeshVertexChange * Change,bool bRevert)
```

[Разбор связанной реализации](symbols-0667.md#sym-666896)

Комментарий исходника

```
IMeshVertexCommandChangeTarget
```

<a id="sym-668538"></a>

## UEditMeshPolygonsTool::SupportsNestedCancelCommand

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 535 · function

```
bool UEditMeshPolygonsTool::SupportsNestedCancelCommand()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 535–535

```
535 Возвращает true
```

<a id="sym-668539"></a>

## UEditMeshPolygonsTool::CanCurrentlyNestedCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 536 · prototype

```
UE_API bool UEditMeshPolygonsTool::CanCurrentlyNestedCancel()
```

[Разбор связанной реализации](symbols-0667.md#sym-666945)

<a id="sym-668540"></a>

## UEditMeshPolygonsTool::ExecuteNestedCancelCommand

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 537 · prototype

```
UE_API bool UEditMeshPolygonsTool::ExecuteNestedCancelCommand()
```

[Разбор связанной реализации](symbols-0667.md#sym-666946)

<a id="sym-668541"></a>

## UEditMeshPolygonsTool::SupportsNestedAcceptCommand

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 538 · function

```
bool UEditMeshPolygonsTool::SupportsNestedAcceptCommand()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 538–538

```
538 Возвращает true
```

<a id="sym-668542"></a>

## UEditMeshPolygonsTool::CanCurrentlyNestedAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 539 · prototype

```
UE_API bool UEditMeshPolygonsTool::CanCurrentlyNestedAccept()
```

[Разбор связанной реализации](symbols-0667.md#sym-666947)

<a id="sym-668543"></a>

## UEditMeshPolygonsTool::ExecuteNestedAcceptCommand

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 540 · prototype

```
UE_API bool UEditMeshPolygonsTool::ExecuteNestedAcceptCommand()
```

[Разбор связанной реализации](symbols-0667.md#sym-666948)

<a id="sym-668544"></a>

## UEditMeshPolygonsTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 544 · prototype

```
UE_API void UEditMeshPolygonsTool::RequestAction(EEditMeshPolygonsToolActions ActionType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666868)

<a id="sym-668545"></a>

## UEditMeshPolygonsTool::RequestSingleShotAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 546 · prototype

```
UE_API void UEditMeshPolygonsTool::RequestSingleShotAction(EEditMeshPolygonsToolActions ActionType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666869)

<a id="sym-668546"></a>

## UEditMeshPolygonsTool::SetActionButtonsVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 548 · prototype

```
UE_API void UEditMeshPolygonsTool::SetActionButtonsVisibility(bool bVisible)
```

Реализация для этой записи пока не установлена.

<a id="sym-668547"></a>

## UEditMeshPolygonsTool::ResetUserMessage

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 632 · prototype

```
UE_API void UEditMeshPolygonsTool::ResetUserMessage()
```

[Разбор связанной реализации](symbols-0667.md#sym-666862)

<a id="sym-668548"></a>

## UEditMeshPolygonsTool::OnSelectionModifiedEvent

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 635 · prototype

```
UE_API void UEditMeshPolygonsTool::OnSelectionModifiedEvent()
```

[Разбор связанной реализации](symbols-0667.md#sym-666874)

<a id="sym-668549"></a>

## UEditMeshPolygonsTool::OnBeginGizmoTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 637 · prototype

```
UE_API void UEditMeshPolygonsTool::OnBeginGizmoTransform(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0667.md#sym-666875)

<a id="sym-668550"></a>

## UEditMeshPolygonsTool::OnEndGizmoTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 638 · prototype

```
UE_API void UEditMeshPolygonsTool::OnEndGizmoTransform(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0667.md#sym-666877)

<a id="sym-668551"></a>

## UEditMeshPolygonsTool::OnGizmoTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 639 · prototype

```
UE_API void UEditMeshPolygonsTool::OnGizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0667.md#sym-666876)

<a id="sym-668552"></a>

## UEditMeshPolygonsTool::UpdateGizmoFrame

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 640 · prototype

```
UE_API void UEditMeshPolygonsTool::UpdateGizmoFrame(const FFrame3d * UseFrame=nullptr)
```

[Разбор связанной реализации](symbols-0667.md#sym-666871)

<a id="sym-668553"></a>

## UEditMeshPolygonsTool::ComputeUpdate_Gizmo

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 655 · prototype

```
UE_API void UEditMeshPolygonsTool::ComputeUpdate_Gizmo()
```

[Разбор связанной реализации](symbols-0667.md#sym-666879)

<a id="sym-668554"></a>

## UEditMeshPolygonsTool::GetSpatial

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 657 · prototype

```
UE_API UE::Geometry::FDynamicMeshAABBTree3 & UEditMeshPolygonsTool::GetSpatial()
```

[Разбор связанной реализации](symbols-0667.md#sym-666870)

<a id="sym-668555"></a>

## UEditMeshPolygonsTool::StartActivity

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 668 · prototype

```
UE_API void UEditMeshPolygonsTool::StartActivity(TObjectPtr<UInteractiveToolActivity> Activity)
```

[Разбор связанной реализации](symbols-0667.md#sym-666883)

<a id="sym-668556"></a>

## UEditMeshPolygonsTool::EndCurrentActivity

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 669 · prototype

```
UE_API void UEditMeshPolygonsTool::EndCurrentActivity(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666887)

<a id="sym-668557"></a>

## UEditMeshPolygonsTool::SetActionButtonPanelsVisible

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 670 · prototype

```
UE_API void UEditMeshPolygonsTool::SetActionButtonPanelsVisible(bool bVisible)
```

[Разбор связанной реализации](symbols-0667.md#sym-666944)

<a id="sym-668558"></a>

## UEditMeshPolygonsTool::EmitCurrentMeshChangeAndUpdate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 673 · prototype

```
UE_API void UEditMeshPolygonsTool::EmitCurrentMeshChangeAndUpdate(const FText & TransactionLabel,TUniquePtr<UE::Geometry::FDynamicMeshChange> MeshChangeIn,const UE::Geometry::FGroupTopologySelection & OutputSelection)
```

Комментарий исходника

```
Emit an undoable change to CurrentMesh and update related structures (preview, spatial, etc)
```

<a id="sym-668559"></a>

## UEditMeshPolygonsTool::EmitActivityStart

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 678 · prototype

```
UE_API void UEditMeshPolygonsTool::EmitActivityStart(const FText & TransactionLabel)
```

[Разбор связанной реализации](symbols-0667.md#sym-666937)

Комментарий исходника

```
Emit an undoable start of an activity
```

<a id="sym-668560"></a>

## UEditMeshPolygonsTool::UpdateGizmoVisibility

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 680 · prototype

```
UE_API void UEditMeshPolygonsTool::UpdateGizmoVisibility()
```

[Разбор связанной реализации](symbols-0667.md#sym-666889)

<a id="sym-668561"></a>

## UEditMeshPolygonsTool::ApplyDelete

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 682 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyDelete()
```

[Разбор связанной реализации](symbols-0667.md#sym-666898)

<a id="sym-668562"></a>

## UEditMeshPolygonsTool::ApplyMerge

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 684 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyMerge()
```

[Разбор связанной реализации](symbols-0667.md#sym-666899)

<a id="sym-668563"></a>

## UEditMeshPolygonsTool::ApplyDeleteFaces

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 685 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyDeleteFaces()
```

[Разбор связанной реализации](symbols-0667.md#sym-666900)

<a id="sym-668564"></a>

## UEditMeshPolygonsTool::ApplyRecalcNormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 686 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyRecalcNormals()
```

[Разбор связанной реализации](symbols-0667.md#sym-666901)

<a id="sym-668565"></a>

## UEditMeshPolygonsTool::ApplyFlipNormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 687 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyFlipNormals()
```

[Разбор связанной реализации](symbols-0667.md#sym-666902)

<a id="sym-668566"></a>

## UEditMeshPolygonsTool::ApplyRetriangulate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 688 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyRetriangulate()
```

[Разбор связанной реализации](symbols-0667.md#sym-666903)

<a id="sym-668567"></a>

## UEditMeshPolygonsTool::ApplyDecompose

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 689 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyDecompose()
```

[Разбор связанной реализации](symbols-0667.md#sym-666907)

<a id="sym-668568"></a>

## UEditMeshPolygonsTool::ApplyDisconnect

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 690 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyDisconnect()
```

[Разбор связанной реализации](symbols-0667.md#sym-666908)

<a id="sym-668569"></a>

## UEditMeshPolygonsTool::ApplyDuplicate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 691 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyDuplicate()
```

[Разбор связанной реализации](symbols-0667.md#sym-666909)

<a id="sym-668570"></a>

## UEditMeshPolygonsTool::ApplyPokeSingleFace

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 692 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyPokeSingleFace()
```

[Разбор связанной реализации](symbols-0667.md#sym-666927)

<a id="sym-668571"></a>

## UEditMeshPolygonsTool::ApplyCollapseEdge

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 694 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyCollapseEdge()
```

[Разбор связанной реализации](symbols-0667.md#sym-666930)

<a id="sym-668572"></a>

## UEditMeshPolygonsTool::ApplyWeldEdges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 695 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyWeldEdges()
```

[Разбор связанной реализации](symbols-0667.md#sym-666911)

<a id="sym-668573"></a>

## UEditMeshPolygonsTool::ApplyStraightenEdges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 696 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyStraightenEdges()
```

[Разбор связанной реализации](symbols-0667.md#sym-666920)

<a id="sym-668574"></a>

## UEditMeshPolygonsTool::ApplyDeleteEdges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 697 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyDeleteEdges()
```

[Разбор связанной реализации](symbols-0667.md#sym-666921)

<a id="sym-668575"></a>

## UEditMeshPolygonsTool::ApplyFillHole

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 698 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyFillHole()
```

[Разбор связанной реализации](symbols-0667.md#sym-666924)

<a id="sym-668576"></a>

## UEditMeshPolygonsTool::ApplyBridgeEdges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 699 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyBridgeEdges()
```

[Разбор связанной реализации](symbols-0667.md#sym-666925)

<a id="sym-668577"></a>

## UEditMeshPolygonsTool::ApplySimplifyAlongEdges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 700 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplySimplifyAlongEdges()
```

[Разбор связанной реализации](symbols-0667.md#sym-666923)

<a id="sym-668578"></a>

## UEditMeshPolygonsTool::ApplyFlipSingleEdge

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 702 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyFlipSingleEdge()
```

[Разбор связанной реализации](symbols-0667.md#sym-666928)

<a id="sym-668579"></a>

## UEditMeshPolygonsTool::ApplyCollapseSingleEdge

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 704 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyCollapseSingleEdge()
```

[Разбор связанной реализации](symbols-0667.md#sym-666910)

<a id="sym-668580"></a>

## UEditMeshPolygonsTool::ApplySplitSingleEdge

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 705 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplySplitSingleEdge()
```

[Разбор связанной реализации](symbols-0667.md#sym-666934)

<a id="sym-668581"></a>

## UEditMeshPolygonsTool::SimplifyByGroups

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 707 · prototype

```
UE_API void UEditMeshPolygonsTool::SimplifyByGroups()
```

[Разбор связанной реализации](symbols-0667.md#sym-666904)

<a id="sym-668582"></a>

## UEditMeshPolygonsTool::ApplyRegenerateExtraCorners

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 709 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyRegenerateExtraCorners()
```

[Разбор связанной реализации](symbols-0667.md#sym-666905)

<a id="sym-668583"></a>

## UEditMeshPolygonsTool::UpdateEditPreviewMaterials

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 728 · prototype

```
UE_API void UEditMeshPolygonsTool::UpdateEditPreviewMaterials(EPreviewMaterialType MaterialType)
```

Реализация для этой записи пока не установлена.

<a id="sym-668584"></a>

## UEditMeshPolygonsTool::UpdateDeformerFromSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 736 · prototype

```
UE_API void UEditMeshPolygonsTool::UpdateDeformerFromSelection(const UE::Geometry::FGroupTopologySelection & Selection)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1388](symbols-0667.md#sym-666875)

<a id="sym-668585"></a>

## UEditMeshPolygonsTool::UpdateDeformerChangeFromROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 739 · prototype

```
UE_API void UEditMeshPolygonsTool::UpdateDeformerChangeFromROI(bool bFinal)
```

[Разбор связанной реализации](symbols-0667.md#sym-666893)

<a id="sym-668586"></a>

## UEditMeshPolygonsTool::BeginDeformerChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 740 · prototype

```
UE_API void UEditMeshPolygonsTool::BeginDeformerChange()
```

[Разбор связанной реализации](symbols-0667.md#sym-666894)

<a id="sym-668587"></a>

## UEditMeshPolygonsTool::EndDeformerChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 741 · prototype

```
UE_API void UEditMeshPolygonsTool::EndDeformerChange()
```

[Разбор связанной реализации](symbols-0667.md#sym-666895)

<a id="sym-668588"></a>

## UEditMeshPolygonsTool::BeginMeshFaceEditChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 743 · prototype

```
UE_API bool UEditMeshPolygonsTool::BeginMeshFaceEditChange()
```

[Разбор связанной реализации](symbols-0667.md#sym-666935)

<a id="sym-668589"></a>

## UEditMeshPolygonsTool::BeginMeshEdgeEditChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 745 · prototype

```
UE_API bool UEditMeshPolygonsTool::BeginMeshEdgeEditChange()
```

[Разбор связанной реализации](symbols-0667.md#sym-666938)

<a id="sym-668590"></a>

## UEditMeshPolygonsTool::BeginMeshBoundaryEdgeEditChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 746 · prototype

```
UE_API bool UEditMeshPolygonsTool::BeginMeshBoundaryEdgeEditChange(bool bOnlySimple)
```

[Разбор связанной реализации](symbols-0667.md#sym-666940)

<a id="sym-668591"></a>

## UEditMeshPolygonsTool::BeginMeshEdgeEditChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 747 · prototype

```
UE_API bool UEditMeshPolygonsTool::BeginMeshEdgeEditChange(TFunctionRef<bool (int32)> GroupEdgeIDFilterFunc)
```

[Разбор связанной реализации](symbols-0667.md#sym-666943)

<a id="sym-668592"></a>

## UEditMeshPolygonsTool::UpdateFromCurrentMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 749 · prototype

```
UE_API void UEditMeshPolygonsTool::UpdateFromCurrentMesh(bool bRebuildTopology)
```

[Разбор связанной реализации](symbols-0667.md#sym-666897)

<a id="sym-668593"></a>

## UEditMeshPolygonsTool::SetToSelectionModeInterface

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 760 · prototype

```
UE_API void UEditMeshPolygonsTool::SetToSelectionModeInterface()
```

[Разбор связанной реализации](symbols-0667.md#sym-666843)

<a id="sym-668594"></a>

## UEditMeshPolygonsTool::ApplyWeldEdges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 763 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyWeldEdges(double InterpolationT)
```

[Разбор связанной реализации](symbols-0667.md#sym-666912)

<a id="sym-668595"></a>

## UEditMeshPolygonsTool::ApplyWeldVertices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 764 · prototype

```
UE_API void UEditMeshPolygonsTool::ApplyWeldVertices(double InterpolationT)
```

[Разбор связанной реализации](symbols-0667.md#sym-666916)

<a id="sym-668596"></a>

## UEditMeshPolygonsTool::CollapseGroupEdges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 765 · prototype

```
UE_API void UEditMeshPolygonsTool::CollapseGroupEdges(TSet<int32> & GroupEdgesToCollapse,UE::Geometry::FDynamicMeshChangeTracker & ChangeTracker)
```

[Разбор связанной реализации](symbols-0667.md#sym-666932)

<a id="sym-668597"></a>

## FEditMeshPolygonsToolMeshChange::FEditMeshPolygonsToolMeshChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 778 · function

```
FEditMeshPolygonsToolMeshChange::FEditMeshPolygonsToolMeshChange(TUniquePtr<UE::Geometry::FDynamicMeshChange> MeshChangeIn)
```

AST · строки 778–780

```
779 Инициализирует — : MeshChange(MoveTemp(MeshChangeIn))
780 Пустое тело функции.
```

<a id="sym-668598"></a>

## FEditMeshPolygonsToolMeshChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 782 · prototype

```
UE_API void FEditMeshPolygonsToolMeshChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0667.md#sym-666949)

<a id="sym-668599"></a>

## FEditMeshPolygonsToolMeshChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 783 · prototype

```
UE_API void FEditMeshPolygonsToolMeshChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0667.md#sym-666950)

<a id="sym-668600"></a>

## FEditMeshPolygonsToolMeshChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 784 · prototype

```
UE_API FString FEditMeshPolygonsToolMeshChange::ToString() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666951)

<a id="sym-668601"></a>

## FPolyEditActivityStartChange::FPolyEditActivityStartChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 801 · function

```
FPolyEditActivityStartChange::FPolyEditActivityStartChange(int32 ActivityTimestampIn)
```

Выполняет присваивание ActivityTimestamp из ActivityTimestampIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 801–804

```
803 Записывает в ActivityTimestamp значение ActivityTimestampIn
```

<a id="sym-668602"></a>

## FPolyEditActivityStartChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 805 · function

```
void FPolyEditActivityStartChange::Apply(UObject * Object)
```

AST · строки 805–805

```
805 Пустое тело функции.
```

<a id="sym-668603"></a>

## FPolyEditActivityStartChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 806 · prototype

```
UE_API void FPolyEditActivityStartChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0667.md#sym-666952)

<a id="sym-668604"></a>

## FPolyEditActivityStartChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 807 · prototype

```
UE_API bool FPolyEditActivityStartChange::HasExpired(UObject * Object) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666953)

<a id="sym-668605"></a>

## FPolyEditActivityStartChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/EditMeshPolygonsTool.h, строка 808 · prototype

```
UE_API FString FPolyEditActivityStartChange::ToString() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666954)

<a id="sym-668606"></a>

## UHoleFillToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 37 · prototype

```
UE_API USingleSelectionMeshEditingTool * UHoleFillToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666955)

<a id="sym-668607"></a>

## UHoleFillToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 38 · prototype

```
UE_API bool UHoleFillToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666956)

<a id="sym-668608"></a>

## USmoothHoleFillProperties::USmoothHoleFillProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 86 · function

```
USmoothHoleFillProperties::USmoothHoleFillProperties()
```

AST · строки 86–97

```
89 Объявляет — UE::Geometry::FSmoothFillOptions DefaultOptionsObject;
90 Записывает в bConstrainToHoleInterior значение DefaultOptionsObject.bConstrainToHoleInterior
91 Записывает в RemeshingExteriorRegionWidth значение DefaultOptionsObject.RemeshingExteriorRegionWidth
92 Записывает в SmoothingExteriorRegionWidth значение DefaultOptionsObject.SmoothingExteriorRegionWidth
93 Записывает в SmoothingInteriorRegionWidth значение DefaultOptionsObject.SmoothingInteriorRegionWidth
94 Записывает в FillDensityScalar значение DefaultOptionsObject.FillDensityScalar
95 Записывает в InteriorSmoothness значение DefaultOptionsObject.InteriorSmoothness
96 Записывает в bProjectDuringRemesh значение DefaultOptionsObject.bProjectDuringRemesh
```

<a id="sym-668609"></a>

## USmoothHoleFillProperties::ToSmoothFillOptions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 99 · function

```
UE::Geometry::FSmoothFillOptions USmoothHoleFillProperties::ToSmoothFillOptions() const
```

AST · строки 99–110

```
101 Объявляет — UE::Geometry::FSmoothFillOptions Options;
102 Записывает в Options.bConstrainToHoleInterior значение bConstrainToHoleInterior
103 Записывает в Options.RemeshingExteriorRegionWidth значение RemeshingExteriorRegionWidth
104 Записывает в Options.SmoothingExteriorRegionWidth значение SmoothingExteriorRegionWidth
105 Записывает в Options.SmoothingInteriorRegionWidth значение SmoothingInteriorRegionWidth
106 Записывает в Options.InteriorSmoothness значение InteriorSmoothness
107 Записывает в Options.FillDensityScalar значение FillDensityScalar
108 Записывает в Options.bProjectDuringRemesh значение bProjectDuringRemesh
109 Возвращает Options
```

<a id="sym-668610"></a>

## UHoleFillToolActions::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 150 · function

```
void UHoleFillToolActions::Initialize(UHoleFillTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–153

```
152 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-668611"></a>

## UHoleFillToolActions::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 155 · prototype

```
UE_API void UHoleFillToolActions::PostAction(EHoleFillToolActions Action)
```

[Разбор связанной реализации](symbols-0667.md#sym-666958)

<a id="sym-668612"></a>

## UHoleFillToolActions::SelectAll

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 158 · function

```
void UHoleFillToolActions::SelectAll()
```

Передаёт управление PostAction с аргументами EHoleFillToolActions::SelectAll. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает PostAction(EHoleFillToolActions::SelectAll)
```

<a id="sym-668613"></a>

## UHoleFillToolActions::Clear

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 164 · function

```
void UHoleFillToolActions::Clear()
```

Передаёт управление PostAction с аргументами EHoleFillToolActions::ClearSelection. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает PostAction(EHoleFillToolActions::ClearSelection)
```

<a id="sym-668614"></a>

## UHoleFillStatisticsProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 192 · prototype

```
UE_API void UHoleFillStatisticsProperties::Initialize(const UHoleFillTool & HoleFillTool)
```

[Разбор связанной реализации](symbols-0667.md#sym-666959)

<a id="sym-668615"></a>

## UHoleFillStatisticsProperties::Update

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 194 · prototype

```
UE_API void UHoleFillStatisticsProperties::Update(const UHoleFillTool & HoleFillTool,const UE::Geometry::FHoleFillOp & HoleFillOp)
```

Реализация для этой записи пока не установлена.

<a id="sym-668616"></a>

## UHoleFillOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 209 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UHoleFillOperatorFactory::MakeNewOperator()
```

Реализация для этой записи пока не установлена.

<a id="sym-668617"></a>

## UHoleFillTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 228 · prototype

```
UE_API void UHoleFillTool::Setup()
```

[Разбор связанной реализации](symbols-0667.md#sym-666962)

Комментарий исходника

```
UMeshSurfacePointTool
```

<a id="sym-668618"></a>

## UHoleFillTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 229 · prototype

```
UE_API void UHoleFillTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0667.md#sym-666967)

<a id="sym-668619"></a>

## UHoleFillTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 230 · prototype

```
UE_API void UHoleFillTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0667.md#sym-666968)

<a id="sym-668620"></a>

## UHoleFillTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 231 · function

```
bool UHoleFillTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 231–231

```
231 Возвращает true
```

<a id="sym-668621"></a>

## UHoleFillTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 232 · function

```
bool UHoleFillTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 232–232

```
232 Возвращает true
```

<a id="sym-668622"></a>

## UHoleFillTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 233 · prototype

```
UE_API bool UHoleFillTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666969)

<a id="sym-668623"></a>

## UHoleFillTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 234 · prototype

```
UE_API void UHoleFillTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666970)

<a id="sym-668624"></a>

## UHoleFillTool::OnSelectionModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 236 · prototype

```
UE_API void UHoleFillTool::OnSelectionModified()
```

[Разбор связанной реализации](symbols-0667.md#sym-666971)

<a id="sym-668625"></a>

## UHoleFillTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 238 · prototype

```
UE_API void UHoleFillTool::RequestAction(EHoleFillToolActions Action)
```

[Разбор связанной реализации](symbols-0667.md#sym-666972)

<a id="sym-668626"></a>

## UHoleFillTool::SetupPreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 276 · prototype

```
UE_API void UHoleFillTool::SetupPreview()
```

[Разбор связанной реализации](symbols-0667.md#sym-666974)

Комментарий исходника

```
Create the Preview object
```

<a id="sym-668627"></a>

## UHoleFillTool::InvalidatePreviewResult

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 279 · prototype

```
UE_API void UHoleFillTool::InvalidatePreviewResult()
```

[Разбор связанной реализации](symbols-0667.md#sym-666973)

Комментарий исходника

```
Invalidate background compute result (some input changed)
```

<a id="sym-668628"></a>

## UHoleFillTool::ApplyAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 283 · prototype

```
UE_API void UHoleFillTool::ApplyAction(EHoleFillToolActions ActionType)
```

[Разбор связанной реализации](symbols-0667.md#sym-666977)

<a id="sym-668629"></a>

## UHoleFillTool::SelectAll

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 284 · prototype

```
UE_API void UHoleFillTool::SelectAll()
```

[Разбор связанной реализации](symbols-0667.md#sym-666978)

<a id="sym-668630"></a>

## UHoleFillTool::ClearSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 285 · prototype

```
UE_API void UHoleFillTool::ClearSelection()
```

[Разбор связанной реализации](symbols-0667.md#sym-666979)

<a id="sym-668631"></a>

## UHoleFillTool::UpdateActiveBoundaryLoopSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 295 · prototype

```
UE_API void UHoleFillTool::UpdateActiveBoundaryLoopSelection()
```

[Разбор связанной реализации](symbols-0667.md#sym-666980)

<a id="sym-668632"></a>

## UHoleFillTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 298 · prototype

```
UE_API void UHoleFillTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0667.md#sym-666981)

Комментарий исходника

```
Just call the SelectionMechanism's Render function
```

<a id="sym-668633"></a>

## UHoleFillTool::GetLoopsToFill

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/HoleFillTool.h, строка 302 · prototype

```
UE_API void UHoleFillTool::GetLoopsToFill(TArray<UE::Geometry::FEdgeLoop> & OutLoops) const
```

Комментарий исходника

```
Populate an array of Edge Loops to be processed by an FHoleFillOp. Returns the edge loops currently selected
by this tool.
```

<a id="sym-668634"></a>

## ULatticeDeformerToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 36 · prototype

```
UE_API UMultiTargetWithSelectionTool * ULatticeDeformerToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666985)

<a id="sym-668635"></a>

## ULatticeDeformerToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 37 · prototype

```
UE_API bool ULatticeDeformerToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0667.md#sym-666987)

<a id="sym-668636"></a>

## ULatticeDeformerToolBuilder::RequiresInputSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 39 · function

```
bool ULatticeDeformerToolBuilder::RequiresInputSelection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-668637"></a>

## ULatticeDeformerToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 42 · prototype

```
UE_API const FToolTargetTypeRequirements & ULatticeDeformerToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666988)

<a id="sym-668638"></a>

## ULatticeDeformerToolProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 61 · function

```
void ULatticeDeformerToolProperties::Initialize(ULatticeDeformerTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-668639"></a>

## ULatticeDeformerToolProperties::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 62 · prototype

```
UE_API void ULatticeDeformerToolProperties::PostAction(ELatticeDeformerToolAction Action)
```

[Разбор связанной реализации](symbols-0667.md#sym-666984)

<a id="sym-668640"></a>

## ULatticeDeformerToolProperties::Constrain

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 106 · function

```
void ULatticeDeformerToolProperties::Constrain()
```

Передаёт управление PostAction с аргументами ELatticeDeformerToolAction::Constrain. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает PostAction(ELatticeDeformerToolAction::Constrain)
```

<a id="sym-668641"></a>

## ULatticeDeformerToolProperties::ClearConstraints

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 113 · function

```
void ULatticeDeformerToolProperties::ClearConstraints()
```

Передаёт управление PostAction с аргументами ELatticeDeformerToolAction::ClearConstraints. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает PostAction(ELatticeDeformerToolAction::ClearConstraints)
```

<a id="sym-668642"></a>

## ULatticeDeformerOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 128 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> ULatticeDeformerOperatorFactory::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-668643"></a>

## ULatticeDeformerTool::~ULatticeDeformerTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 143 · prototype

```
ULatticeDeformerTool::~ULatticeDeformerTool()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-668644"></a>

## ULatticeDeformerTool::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 145 · prototype

```
UE_API void ULatticeDeformerTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0667.md#sym-666991)

<a id="sym-668645"></a>

## ULatticeDeformerTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 147 · function

```
bool ULatticeDeformerTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 147–147

```
147 Возвращает true
```

<a id="sym-668646"></a>

## ULatticeDeformerTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 148 · function

```
bool ULatticeDeformerTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 148–148

```
148 Возвращает true
```

<a id="sym-668647"></a>

## ULatticeDeformerTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 149 · prototype

```
UE_API bool ULatticeDeformerTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666992)

<a id="sym-668648"></a>

## ULatticeDeformerTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 151 · prototype

```
UE_API void ULatticeDeformerTool::Setup()
```

[Разбор связанной реализации](symbols-0667.md#sym-666995)

<a id="sym-668649"></a>

## ULatticeDeformerTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 152 · prototype

```
UE_API void ULatticeDeformerTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667012)

<a id="sym-668650"></a>

## ULatticeDeformerTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 154 · prototype

```
UE_API void ULatticeDeformerTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0668.md#sym-667015)

<a id="sym-668651"></a>

## ULatticeDeformerTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 155 · prototype

```
UE_API void ULatticeDeformerTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0668.md#sym-667016)

<a id="sym-668652"></a>

## ULatticeDeformerTool::GetLatticeResolution

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 157 · prototype

```
UE_API UE::Geometry::FVector3i ULatticeDeformerTool::GetLatticeResolution() const
```

[Разбор связанной реализации](symbols-0667.md#sym-666990)

<a id="sym-668653"></a>

## ULatticeDeformerTool::SetLatticeStorage

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 158 · prototype

```
UE_API void ULatticeDeformerTool::SetLatticeStorage(const TScriptInterface<ILatticeStateStorage> & InLatticeStorage)
```

[Разбор связанной реализации](symbols-0668.md#sym-667017)

<a id="sym-668654"></a>

## ULatticeDeformerTool::IsInputSelectionValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 161 · function

```
bool ULatticeDeformerTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 161–164

```
163 Возвращает true
```

<a id="sym-668655"></a>

## ULatticeDeformerTool::AllowToolMeshUpdates

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 200 · prototype

```
UE_API bool ULatticeDeformerTool::AllowToolMeshUpdates() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667022)

Комментарий исходника

```
IInteractiveToolExternalDynamicMeshUpdateAPI methods
```

<a id="sym-668656"></a>

## ULatticeDeformerTool::UpdateToolMeshes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 201 · prototype

```
UE_API void ULatticeDeformerTool::UpdateToolMeshes(TFunctionRef<TUniquePtr<FMeshRegionChangeBase> (UE::Geometry::FDynamicMesh3 &,int32 MeshIdx)> UpdateMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-668657"></a>

## ULatticeDeformerTool::ProcessToolMeshes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 202 · prototype

```
UE_API void ULatticeDeformerTool::ProcessToolMeshes(TFunctionRef<void (const UE::Geometry::FDynamicMesh3 &,int32 MeshIdx)> ProcessMesh) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667024)

<a id="sym-668658"></a>

## ULatticeDeformerTool::NumToolMeshes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 203 · prototype

```
UE_API int32 ULatticeDeformerTool::NumToolMeshes() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667025)

<a id="sym-668659"></a>

## ULatticeDeformerTool::InitializeLattice

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 206 · prototype

```
UE_API void ULatticeDeformerTool::InitializeLattice(TArray<FVector3d> & OutLatticePoints,TArray<UE::Geometry::FVector2i> & OutLatticeEdges)
```

Комментарий исходника

```
Create and store an FFFDLattice. Pass out the lattice's positions and edges.
```

<a id="sym-668660"></a>

## ULatticeDeformerTool::StartPreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 208 · prototype

```
UE_API void ULatticeDeformerTool::StartPreview()
```

[Разбор связанной реализации](symbols-0668.md#sym-667013)

<a id="sym-668661"></a>

## ULatticeDeformerTool::ConstrainSelectedPoints

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 214 · prototype

```
UE_API void ULatticeDeformerTool::ConstrainSelectedPoints()
```

[Разбор связанной реализации](symbols-0668.md#sym-667019)

<a id="sym-668662"></a>

## ULatticeDeformerTool::ClearConstrainedPoints

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 215 · prototype

```
UE_API void ULatticeDeformerTool::ClearConstrainedPoints()
```

[Разбор связанной реализации](symbols-0668.md#sym-667020)

<a id="sym-668663"></a>

## ULatticeDeformerTool::UpdateMechanicColorOverrides

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 216 · prototype

```
UE_API void ULatticeDeformerTool::UpdateMechanicColorOverrides()
```

[Разбор связанной реализации](symbols-0668.md#sym-667021)

<a id="sym-668664"></a>

## ULatticeDeformerTool::ResetConstrainedPoints

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 217 · prototype

```
UE_API void ULatticeDeformerTool::ResetConstrainedPoints()
```

[Разбор связанной реализации](symbols-0668.md#sym-667010)

<a id="sym-668665"></a>

## ULatticeDeformerTool::RebuildDeformer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 219 · prototype

```
UE_API void ULatticeDeformerTool::RebuildDeformer()
```

[Разбор связанной реализации](symbols-0668.md#sym-667009)

<a id="sym-668666"></a>

## ULatticeDeformerTool::SoftDeformLattice

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 220 · prototype

```
UE_API void ULatticeDeformerTool::SoftDeformLattice()
```

[Разбор связанной реализации](symbols-0668.md#sym-667011)

<a id="sym-668667"></a>

## ULatticeDeformerTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 225 · prototype

```
UE_API void ULatticeDeformerTool::RequestAction(ELatticeDeformerToolAction Action)
```

[Разбор связанной реализации](symbols-0668.md#sym-667018)

<a id="sym-668668"></a>

## ULatticeDeformerTool::ApplyAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 226 · prototype

```
UE_API void ULatticeDeformerTool::ApplyAction(ELatticeDeformerToolAction Action)
```

[Разбор связанной реализации](symbols-0668.md#sym-667014)

<a id="sym-668669"></a>

## FLatticeDeformerToolConstrainedPointsChange::FLatticeDeformerToolConstrainedPointsChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 239 · function

```
FLatticeDeformerToolConstrainedPointsChange::FLatticeDeformerToolConstrainedPointsChange(const TMap<int,FVector3d> & PrevConstrainedLatticePointsIn,const TMap<int,FVector3d> & NewConstrainedLatticePointsIn,int32 ChangeStampIn)
```

AST · строки 239–245

```
241 Инициализирует — : PrevConstrainedLatticePoints(PrevConstrainedLatticePointsIn), NewConstrainedLatticePoints(NewConstrainedLatticePointsIn), ChangeStamp(ChangeStampIn)
245 Пустое тело функции.
```

<a id="sym-668670"></a>

## FLatticeDeformerToolConstrainedPointsChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 247 · prototype

```
UE_API void FLatticeDeformerToolConstrainedPointsChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0668.md#sym-667026)

<a id="sym-668671"></a>

## FLatticeDeformerToolConstrainedPointsChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 248 · prototype

```
UE_API void FLatticeDeformerToolConstrainedPointsChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0668.md#sym-667027)

<a id="sym-668672"></a>

## FLatticeDeformerToolConstrainedPointsChange::HasExpired

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 250 · function

```
bool FLatticeDeformerToolConstrainedPointsChange::HasExpired(UObject * Object) const
```

AST · строки 250–253

```
252 Возвращает Cast<ULatticeDeformerTool>(Object)->CurrentChangeStamp != ChangeStamp
```

<a id="sym-668673"></a>

## FLatticeDeformerToolConstrainedPointsChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/LatticeDeformerTool.h, строка 255 · prototype

```
UE_API FString FLatticeDeformerToolConstrainedPointsChange::ToString() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667028)

<a id="sym-668674"></a>

## FFloatAttributeColorMapper::~FFloatAttributeColorMapper

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 26 · prototype

```
FFloatAttributeColorMapper::~FFloatAttributeColorMapper()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-668675"></a>

## FFloatAttributeColorMapper::ToColor

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 31 · function

```
FLinearColor FFloatAttributeColorMapper::ToColor(float Value)
```

AST · строки 31–39

```
33 Объявляет — float t = FMath::Clamp(Value, 0.0f, 1.0f);
34 Возвращает FLinearColor( FMathf::Lerp(LowColor.R, HighColor.R, t), FMathf::Lerp(LowColor.G, HighColor.G, t), FMathf::Lerp(LowColor.B, HighColor.B, t), 1.0f)
```

<a id="sym-668676"></a>

## FFloatAttributeColorMapper::ToColor

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 42 · function

```
VectorType FFloatAttributeColorMapper::ToColor(float Value)
```

AST · строки 42–46

```
44 Объявляет — FLinearColor Color = ToColor(Value);
45 Возвращает VectorType(Color.R, Color.G, Color.B)
```

<a id="sym-668677"></a>

## IMeshVertexAttributeAdapter::~IMeshVertexAttributeAdapter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 56 · prototype

```
IMeshVertexAttributeAdapter::~IMeshVertexAttributeAdapter()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-668678"></a>

## IMeshVertexAttributeAdapter::ElementNum

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 58 · prototype

```
int IMeshVertexAttributeAdapter::ElementNum() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-668679"></a>

## IMeshVertexAttributeAdapter::GetValue

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 59 · prototype

```
float IMeshVertexAttributeAdapter::GetValue(int32 Index) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-668680"></a>

## IMeshVertexAttributeAdapter::SetValue

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 60 · prototype

```
void IMeshVertexAttributeAdapter::SetValue(int32 Index,float Value)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-668681"></a>

## IMeshVertexAttributeAdapter::GetValueRange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 61 · prototype

```
UE::Geometry::FInterval1f IMeshVertexAttributeAdapter::GetValueRange()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-668682"></a>

## IMeshVertexAttributeSource::~IMeshVertexAttributeSource

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 72 · prototype

```
IMeshVertexAttributeSource::~IMeshVertexAttributeSource()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-668683"></a>

## IMeshVertexAttributeSource::GetAttributeList

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 74 · prototype

```
TArray<FName> IMeshVertexAttributeSource::GetAttributeList()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-668684"></a>

## IMeshVertexAttributeSource::GetAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 75 · prototype

```
TUniquePtr<IMeshVertexAttributeAdapter> IMeshVertexAttributeSource::GetAttribute(FName AttributeName)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-668685"></a>

## IMeshVertexAttributeSource::GetAttributeElementNum

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 77 · prototype

```
int32 IMeshVertexAttributeSource::GetAttributeElementNum()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-668686"></a>

## UMeshAttributePaintToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 97 · prototype

```
UE_API UMeshSurfacePointTool * UMeshAttributePaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667052)

<a id="sym-668687"></a>

## UMeshAttributePaintToolBuilder::InitializeNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 98 · prototype

```
UE_API void UMeshAttributePaintToolBuilder::InitializeNewTool(UMeshSurfacePointTool * NewTool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667053)

<a id="sym-668688"></a>

## UMeshAttributePaintToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 99 · prototype

```
UE_API bool UMeshAttributePaintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667054)

<a id="sym-668689"></a>

## UMeshAttributePaintToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 102 · prototype

```
UE_API const FToolTargetTypeRequirements & UMeshAttributePaintToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667056)

<a id="sym-668690"></a>

## UMeshAttributePaintToolProperties::GetAttributeNames

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 184 · function

```
const TArray<FString> & UMeshAttributePaintToolProperties::GetAttributeNames()
```

Границы Ctags · строки 184–184

```
184 Возвращает Attributes
```

<a id="sym-668691"></a>

## UMeshAttributePaintToolProperties::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 193 · prototype

```
UE_API void UMeshAttributePaintToolProperties::Initialize(const TArray<FName> & AttributeNames,bool bInitialize=false)
```

[Разбор связанной реализации](symbols-0668.md#sym-667048)

Комментарий исходника

```
Initialize the internal array of attribute names
@param bInitialize if set, selected Attribute will be reset to the first attribute or empty if there are none.
```

<a id="sym-668692"></a>

## UMeshAttributePaintToolProperties::ValidateSelectedAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 200 · prototype

```
UE_API bool UMeshAttributePaintToolProperties::ValidateSelectedAttribute(bool bUpdateIfInvalid)
```

[Разбор связанной реализации](symbols-0668.md#sym-667049)

Комментарий исходника

```
Verify that the attribute selection is valid
@param bUpdateIfInvalid if selection is not valid, use attribute at index 0 or empty if there are no attributes
@return true if selection is in the Attributes array
```

<a id="sym-668693"></a>

## UMeshAttributePaintToolProperties::GetSelectedAttributeIndex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 205 · prototype

```
UE_API int32 UMeshAttributePaintToolProperties::GetSelectedAttributeIndex()
```

[Разбор связанной реализации](symbols-0668.md#sym-667050)

Комментарий исходника

```
@return selected attribute index, or -1 if invalid selection
```

<a id="sym-668694"></a>

## UMeshAttributePaintEditActions::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 228 · function

```
void UMeshAttributePaintEditActions::Initialize(UMeshAttributePaintTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 228–228

```
228 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-668695"></a>

## UMeshAttributePaintEditActions::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 230 · prototype

```
UE_API void UMeshAttributePaintEditActions::PostAction(EMeshAttributePaintToolActions Action)
```

[Разбор связанной реализации](symbols-0668.md#sym-667051)

<a id="sym-668696"></a>

## FMeshAttributePaintChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 241 · function

```
FString FMeshAttributePaintChange::ToString() const
```

AST · строки 241–244

```
243 Возвращает FString(TEXT("Paint Attribute"))
```

<a id="sym-668697"></a>

## UMeshAttributePaintTool::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 259 · prototype

```
UE_API void UMeshAttributePaintTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0668.md#sym-667057)

<a id="sym-668698"></a>

## UMeshAttributePaintTool::SetGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 260 · prototype

```
UE_API void UMeshAttributePaintTool::SetGeometrySelection(const UE::Geometry::FGeometrySelection & SelectionIn)
```

[Разбор связанной реализации](symbols-0668.md#sym-667058)

<a id="sym-668699"></a>

## UMeshAttributePaintTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 262 · prototype

```
UE_API void UMeshAttributePaintTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0668.md#sym-667068)

<a id="sym-668700"></a>

## UMeshAttributePaintTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 264 · prototype

```
UE_API void UMeshAttributePaintTool::Setup()
```

[Разбор связанной реализации](symbols-0668.md#sym-667059)

<a id="sym-668701"></a>

## UMeshAttributePaintTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 265 · prototype

```
UE_API void UMeshAttributePaintTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0668.md#sym-667071)

<a id="sym-668702"></a>

## UMeshAttributePaintTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 267 · function

```
bool UMeshAttributePaintTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 267–267

```
267 Возвращает true
```

<a id="sym-668703"></a>

## UMeshAttributePaintTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 268 · function

```
bool UMeshAttributePaintTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 268–268

```
268 Возвращает true
```

<a id="sym-668704"></a>

## UMeshAttributePaintTool::OnBeginDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 271 · prototype

```
UE_API void UMeshAttributePaintTool::OnBeginDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0668.md#sym-667072)

Комментарий исходника

```
UBaseBrushTool overrides
```

<a id="sym-668705"></a>

## UMeshAttributePaintTool::OnUpdateDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 272 · prototype

```
UE_API void UMeshAttributePaintTool::OnUpdateDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0668.md#sym-667073)

<a id="sym-668706"></a>

## UMeshAttributePaintTool::OnEndDrag

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 273 · prototype

```
UE_API void UMeshAttributePaintTool::OnEndDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0668.md#sym-667074)

<a id="sym-668707"></a>

## UMeshAttributePaintTool::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 274 · prototype

```
UE_API bool UMeshAttributePaintTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667075)

<a id="sym-668708"></a>

## UMeshAttributePaintTool::HitTest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 277 · prototype

```
UE_API bool UMeshAttributePaintTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-0668.md#sym-667076)

Комментарий исходника

```
UMeshSurfacePointTool
```

<a id="sym-668709"></a>

## UMeshAttributePaintTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 279 · prototype

```
UE_API void UMeshAttributePaintTool::RequestAction(EMeshAttributePaintToolActions ActionType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667069)

<a id="sym-668710"></a>

## UMeshAttributePaintTool::SetColorMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 281 · prototype

```
UE_API void UMeshAttributePaintTool::SetColorMap(TUniquePtr<FFloatAttributeColorMapper> ColorMap)
```

[Разбор связанной реализации](symbols-0668.md#sym-667070)

<a id="sym-668711"></a>

## UMeshAttributePaintTool::IsInputSelectionValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 284 · function

```
bool UMeshAttributePaintTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 284–287

```
286 Возвращает true
```

<a id="sym-668712"></a>

## UMeshAttributePaintTool::GetVerticesOctree

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 289 · function

```
UE::Geometry::TDynamicVerticesOctree3<FDynamicMesh3> & UMeshAttributePaintTool::GetVerticesOctree()
```

Границы Ctags · строки 289–289

```
289 Возвращает VerticesOctree
```

<a id="sym-668713"></a>

## UMeshAttributePaintTool::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 292 · prototype

```
UE_API void UMeshAttributePaintTool::ApplyStamp(const FBrushStampData & Stamp)
```

[Разбор связанной реализации](symbols-0668.md#sym-667087)

<a id="sym-668714"></a>

## UMeshAttributePaintTool::ApplyStamp_Paint

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 303 · prototype

```
UE_API void UMeshAttributePaintTool::ApplyStamp_Paint(const FBrushStampData & Stamp,FStampActionData & ActionData)
```

[Разбор связанной реализации](symbols-0668.md#sym-667092)

<a id="sym-668715"></a>

## UMeshAttributePaintTool::ApplyStamp_FloodFill

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 304 · prototype

```
UE_API void UMeshAttributePaintTool::ApplyStamp_FloodFill(const FBrushStampData & Stamp,FStampActionData & ActionData)
```

[Разбор связанной реализации](symbols-0668.md#sym-667094)

<a id="sym-668716"></a>

## UMeshAttributePaintTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 306 · prototype

```
UE_API void UMeshAttributePaintTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667101)

<a id="sym-668717"></a>

## UMeshAttributePaintTool::GetPropertyCacheIdentifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 310 · prototype

```
UE_API FString UMeshAttributePaintTool::GetPropertyCacheIdentifier() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667102)

Комментарий исходника

```
Should be overriden by subclasses so that settings are not shared across
this tool and subclasses.
```

<a id="sym-668718"></a>

## UMeshAttributePaintTool::CalculateBrushFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 347 · prototype

```
UE_API double UMeshAttributePaintTool::CalculateBrushFalloff(double Distance)
```

[Разбор связанной реализации](symbols-0668.md#sym-667086)

<a id="sym-668719"></a>

## UMeshAttributePaintTool::CalculateVertexROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 350 · prototype

```
UE_API void UMeshAttributePaintTool::CalculateVertexROI(const FBrushStampData & Stamp,TArray<int> & VertexROI)
```

[Разбор связанной реализации](symbols-0668.md#sym-667078)

<a id="sym-668720"></a>

## UMeshAttributePaintTool::ApplyAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 371 · prototype

```
UE_API void UMeshAttributePaintTool::ApplyAction(EMeshAttributePaintToolActions ActionType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667099)

<a id="sym-668721"></a>

## UMeshAttributePaintTool::InitializeAttributes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 376 · prototype

```
UE_API void UMeshAttributePaintTool::InitializeAttributes()
```

[Разбор связанной реализации](symbols-0668.md#sym-667082)

<a id="sym-668722"></a>

## UMeshAttributePaintTool::StoreCurrentAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 377 · prototype

```
UE_API void UMeshAttributePaintTool::StoreCurrentAttribute()
```

[Разбор связанной реализации](symbols-0668.md#sym-667083)

<a id="sym-668723"></a>

## UMeshAttributePaintTool::UpdateVisibleAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 378 · prototype

```
UE_API void UMeshAttributePaintTool::UpdateVisibleAttribute()
```

[Разбор связанной реализации](symbols-0668.md#sym-667084)

<a id="sym-668724"></a>

## UMeshAttributePaintTool::UpdateSelectedAttribute

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 379 · prototype

```
UE_API void UMeshAttributePaintTool::UpdateSelectedAttribute(int32 NewSelectedIndex)
```

[Разбор связанной реализации](symbols-0668.md#sym-667100)

<a id="sym-668725"></a>

## UMeshAttributePaintTool::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 382 · prototype

```
UE_API void UMeshAttributePaintTool::BeginChange()
```

[Разбор связанной реализации](symbols-0668.md#sym-667103)

<a id="sym-668726"></a>

## UMeshAttributePaintTool::EndChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 383 · prototype

```
UE_API TUniquePtr<FMeshAttributePaintChange> UMeshAttributePaintTool::EndChange()
```

[Разбор связанной реализации](symbols-0668.md#sym-667104)

<a id="sym-668727"></a>

## UMeshAttributePaintTool::ExternalUpdateValues

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 384 · prototype

```
UE_API void UMeshAttributePaintTool::ExternalUpdateValues(int32 AttribIndex,const TArray<int32> & VertexIndices,const TArray<float> & NewValues)
```

[Разбор связанной реализации](symbols-0668.md#sym-667107)

<a id="sym-668728"></a>

## UMeshAttributePaintTool::IsFilteringTrianglesBySelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 397 · prototype

```
bool UMeshAttributePaintTool::IsFilteringTrianglesBySelection() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667109)

<a id="sym-668729"></a>

## UMeshAttributePaintTool::IsFilteringTrianglesByFrontFacing

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 398 · prototype

```
bool UMeshAttributePaintTool::IsFilteringTrianglesByFrontFacing() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667110)

<a id="sym-668730"></a>

## UMeshAttributePaintTool::ApplyStamp_Paint

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 400 · prototype

```
void UMeshAttributePaintTool::ApplyStamp_Paint(const FBrushStampData & Stamp,FStampActionData & ActionData,const FBrushActionData & BrushData)
```

[Разбор связанной реализации](symbols-0668.md#sym-667093)

<a id="sym-668731"></a>

## UMeshAttributePaintTool::UpdateMaterialMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 402 · prototype

```
void UMeshAttributePaintTool::UpdateMaterialMode(EMeshAttributePaintMaterialMode MaterialMode)
```

[Разбор связанной реализации](symbols-0668.md#sym-667090)

<a id="sym-668732"></a>

## UMeshAttributePaintTool::UpdateFlatShadingSetting

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 403 · prototype

```
void UMeshAttributePaintTool::UpdateFlatShadingSetting(bool bNewValue)
```

[Разбор связанной реализации](symbols-0668.md#sym-667091)

<a id="sym-668733"></a>

## UMeshAttributePaintTool::IsTriangleBackFacing

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshAttributePaintTool.h, строка 405 · prototype

```
bool UMeshAttributePaintTool::IsTriangleBackFacing(int32 TriangleID,const FDynamicMesh3 * QueryMesh) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667111)

<a id="sym-668734"></a>

## UMeshGroupPaintToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 64 · prototype

```
UE_API UMeshSurfacePointTool * UMeshGroupPaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667112)

<a id="sym-668735"></a>

## UMeshGroupPaintToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 65 · prototype

```
UE_API bool UMeshGroupPaintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667113)

<a id="sym-668736"></a>

## UMeshGroupPaintToolActionPropertySet::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 242 · function

```
void UMeshGroupPaintToolActionPropertySet::Initialize(UMeshGroupPaintTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 242–242

```
242 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-668737"></a>

## UMeshGroupPaintToolActionPropertySet::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 244 · prototype

```
UE_API void UMeshGroupPaintToolActionPropertySet::PostAction(EMeshGroupPaintToolActions Action)
```

[Разбор связанной реализации](symbols-0668.md#sym-667115)

<a id="sym-668738"></a>

## UMeshGroupPaintToolFreezeActions::UnfreezeAll

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 256 · function

```
void UMeshGroupPaintToolFreezeActions::UnfreezeAll()
```

Передаёт управление PostAction с аргументами EMeshGroupPaintToolActions::ClearFrozen. Сам вызов записан как отдельная инструкция.

AST · строки 256–259

```
258 Вызывает PostAction(EMeshGroupPaintToolActions::ClearFrozen)
```

<a id="sym-668739"></a>

## UMeshGroupPaintToolFreezeActions::FreezeCurrent

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 262 · function

```
void UMeshGroupPaintToolFreezeActions::FreezeCurrent()
```

Передаёт управление PostAction с аргументами EMeshGroupPaintToolActions::FreezeCurrent. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает PostAction(EMeshGroupPaintToolActions::FreezeCurrent)
```

<a id="sym-668740"></a>

## UMeshGroupPaintToolFreezeActions::FreezeOthers

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 268 · function

```
void UMeshGroupPaintToolFreezeActions::FreezeOthers()
```

Передаёт управление PostAction с аргументами EMeshGroupPaintToolActions::FreezeOthers. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает PostAction(EMeshGroupPaintToolActions::FreezeOthers)
```

<a id="sym-668741"></a>

## UMeshGroupPaintToolFreezeActions::ClearAll

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 274 · function

```
void UMeshGroupPaintToolFreezeActions::ClearAll()
```

Передаёт управление PostAction с аргументами EMeshGroupPaintToolActions::ClearAll. Сам вызов записан как отдельная инструкция.

AST · строки 274–277

```
276 Вызывает PostAction(EMeshGroupPaintToolActions::ClearAll)
```

<a id="sym-668742"></a>

## UMeshGroupPaintToolFreezeActions::ClearCurrent

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 280 · function

```
void UMeshGroupPaintToolFreezeActions::ClearCurrent()
```

Передаёт управление PostAction с аргументами EMeshGroupPaintToolActions::ClearCurrent. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает PostAction(EMeshGroupPaintToolActions::ClearCurrent)
```

<a id="sym-668743"></a>

## UMeshGroupPaintToolFreezeActions::FloodFillCurrent

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 286 · function

```
void UMeshGroupPaintToolFreezeActions::FloodFillCurrent()
```

Передаёт управление PostAction с аргументами EMeshGroupPaintToolActions::FloodFillCurrent. Сам вызов записан как отдельная инструкция.

AST · строки 286–289

```
288 Вызывает PostAction(EMeshGroupPaintToolActions::FloodFillCurrent)
```

<a id="sym-668744"></a>

## UMeshGroupPaintToolFreezeActions::GrowCurrent

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 293 · function

```
void UMeshGroupPaintToolFreezeActions::GrowCurrent()
```

Передаёт управление PostAction с аргументами EMeshGroupPaintToolActions::GrowCurrent. Сам вызов записан как отдельная инструкция.

AST · строки 293–296

```
295 Вызывает PostAction(EMeshGroupPaintToolActions::GrowCurrent)
```

<a id="sym-668745"></a>

## UMeshGroupPaintToolFreezeActions::ShrinkCurrent

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 299 · function

```
void UMeshGroupPaintToolFreezeActions::ShrinkCurrent()
```

Передаёт управление PostAction с аргументами EMeshGroupPaintToolActions::ShrinkCurrent. Сам вызов записан как отдельная инструкция.

AST · строки 299–302

```
301 Вызывает PostAction(EMeshGroupPaintToolActions::ShrinkCurrent)
```

<a id="sym-668746"></a>

## UMeshGroupPaintTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 319 · prototype

```
UE_API void UMeshGroupPaintTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0668.md#sym-667131)

<a id="sym-668747"></a>

## UMeshGroupPaintTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 321 · prototype

```
UE_API void UMeshGroupPaintTool::Setup()
```

[Разбор связанной реализации](symbols-0668.md#sym-667116)

<a id="sym-668748"></a>

## UMeshGroupPaintTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 322 · prototype

```
UE_API void UMeshGroupPaintTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667128)

<a id="sym-668749"></a>

## UMeshGroupPaintTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 324 · prototype

```
UE_API void UMeshGroupPaintTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0668.md#sym-667168)

<a id="sym-668750"></a>

## UMeshGroupPaintTool::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 325 · prototype

```
UE_API void UMeshGroupPaintTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0668.md#sym-667166)

<a id="sym-668751"></a>

## UMeshGroupPaintTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 327 · function

```
bool UMeshGroupPaintTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 327–327

```
327 Возвращает true
```

<a id="sym-668752"></a>

## UMeshGroupPaintTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 328 · function

```
bool UMeshGroupPaintTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 328–328

```
328 Возвращает true
```

<a id="sym-668753"></a>

## UMeshGroupPaintTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 329 · function

```
bool UMeshGroupPaintTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 329–329

```
329 Возвращает true
```

<a id="sym-668754"></a>

## UMeshGroupPaintTool::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 331 · prototype

```
UE_API bool UMeshGroupPaintTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667165)

<a id="sym-668755"></a>

## UMeshGroupPaintTool::IsInBrushSubMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 333 · prototype

```
UE_API bool UMeshGroupPaintTool::IsInBrushSubMode() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667140)

<a id="sym-668756"></a>

## UMeshGroupPaintTool::CommitResult

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 335 · prototype

```
UE_API void UMeshGroupPaintTool::CommitResult(UBaseDynamicMeshComponent * Component,bool bModifiedTopology)
```

[Разбор связанной реализации](symbols-0668.md#sym-667129)

<a id="sym-668757"></a>

## UMeshGroupPaintTool::AllocateNewGroupAndSetAsCurrentAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 357 · prototype

```
UE_API void UMeshGroupPaintTool::AllocateNewGroupAndSetAsCurrentAction()
```

[Разбор связанной реализации](symbols-0668.md#sym-667172)

<a id="sym-668758"></a>

## UMeshGroupPaintTool::GrowCurrentGroupAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 358 · prototype

```
UE_API void UMeshGroupPaintTool::GrowCurrentGroupAction()
```

[Разбор связанной реализации](symbols-0668.md#sym-667179)

<a id="sym-668759"></a>

## UMeshGroupPaintTool::ShrinkCurrentGroupAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 359 · prototype

```
UE_API void UMeshGroupPaintTool::ShrinkCurrentGroupAction()
```

[Разбор связанной реализации](symbols-0668.md#sym-667182)

<a id="sym-668760"></a>

## UMeshGroupPaintTool::ClearCurrentGroupAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 360 · prototype

```
UE_API void UMeshGroupPaintTool::ClearCurrentGroupAction()
```

[Разбор связанной реализации](symbols-0668.md#sym-667184)

<a id="sym-668761"></a>

## UMeshGroupPaintTool::FloodFillCurrentGroupAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 361 · prototype

```
UE_API void UMeshGroupPaintTool::FloodFillCurrentGroupAction()
```

[Разбор связанной реализации](symbols-0668.md#sym-667185)

<a id="sym-668762"></a>

## UMeshGroupPaintTool::ClearAllGroupsAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 362 · prototype

```
UE_API void UMeshGroupPaintTool::ClearAllGroupsAction()
```

[Разбор связанной реализации](symbols-0668.md#sym-667186)

<a id="sym-668763"></a>

## UMeshGroupPaintTool::SetTrianglesToGroupID

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 364 · prototype

```
UE_API void UMeshGroupPaintTool::SetTrianglesToGroupID(const TSet<int32> & Triangles,int32 ToGroupID,bool bIsErase)
```

[Разбор связанной реализации](symbols-0668.md#sym-667156)

<a id="sym-668764"></a>

## UMeshGroupPaintTool::HaveVisibilityFilter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 366 · prototype

```
UE_API bool UMeshGroupPaintTool::HaveVisibilityFilter() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667157)

<a id="sym-668765"></a>

## UMeshGroupPaintTool::ApplyVisibilityFilter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 367 · prototype

```
UE_API void UMeshGroupPaintTool::ApplyVisibilityFilter(const TArray<int32> & Triangles,TArray<int32> & VisibleTriangles)
```

[Разбор связанной реализации](symbols-0668.md#sym-667159)

<a id="sym-668766"></a>

## UMeshGroupPaintTool::ApplyVisibilityFilter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 368 · prototype

```
UE_API void UMeshGroupPaintTool::ApplyVisibilityFilter(TSet<int32> & Triangles,TArray<int32> & ROIBuffer,TArray<int32> & OutputBuffer)
```

[Разбор связанной реализации](symbols-0668.md#sym-667158)

<a id="sym-668767"></a>

## UMeshGroupPaintTool::IncreaseBrushRadiusAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 371 · prototype

```
UE_API void UMeshGroupPaintTool::IncreaseBrushRadiusAction()
```

[Разбор связанной реализации](symbols-0668.md#sym-667136)

Комментарий исходника

```
we override these so we can update the separate BrushSize property added for this tool
```

<a id="sym-668768"></a>

## UMeshGroupPaintTool::DecreaseBrushRadiusAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 372 · prototype

```
UE_API void UMeshGroupPaintTool::DecreaseBrushRadiusAction()
```

[Разбор связанной реализации](symbols-0668.md#sym-667137)

<a id="sym-668769"></a>

## UMeshGroupPaintTool::IncreaseBrushRadiusSmallStepAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 373 · prototype

```
UE_API void UMeshGroupPaintTool::IncreaseBrushRadiusSmallStepAction()
```

[Разбор связанной реализации](symbols-0668.md#sym-667138)

<a id="sym-668770"></a>

## UMeshGroupPaintTool::DecreaseBrushRadiusSmallStepAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 374 · prototype

```
UE_API void UMeshGroupPaintTool::DecreaseBrushRadiusSmallStepAction()
```

[Разбор связанной реализации](symbols-0668.md#sym-667139)

<a id="sym-668771"></a>

## UMeshGroupPaintTool::GetSculptMeshComponent

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 378 · function

```
UBaseDynamicMeshComponent * UMeshGroupPaintTool::GetSculptMeshComponent()
```

AST · строки 378–378

```
378 Возвращает DynamicMeshComponent
```

<a id="sym-668772"></a>

## UMeshGroupPaintTool::GetBaseMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 379 · function

```
FDynamicMesh3 * UMeshGroupPaintTool::GetBaseMesh()
```

AST · строки 379–379

```
379 Вызывает check(false)
379 Возвращает nullptr
```

<a id="sym-668773"></a>

## UMeshGroupPaintTool::GetBaseMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 380 · function

```
const FDynamicMesh3 * UMeshGroupPaintTool::GetBaseMesh() const
```

AST · строки 380–380

```
380 Вызывает check(false)
380 Возвращает nullptr
```

<a id="sym-668774"></a>

## UMeshGroupPaintTool::FindHitSculptMeshTriangleConst

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 382 · prototype

```
UE_API int32 UMeshGroupPaintTool::FindHitSculptMeshTriangleConst(const FRay3d & LocalRay) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667161)

<a id="sym-668775"></a>

## UMeshGroupPaintTool::FindHitTargetMeshTriangleConst

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 383 · prototype

```
UE_API int32 UMeshGroupPaintTool::FindHitTargetMeshTriangleConst(const FRay3d & LocalRay) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667163)

<a id="sym-668776"></a>

## UMeshGroupPaintTool::OnBeginStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 385 · prototype

```
UE_API void UMeshGroupPaintTool::OnBeginStroke(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0668.md#sym-667141)

<a id="sym-668777"></a>

## UMeshGroupPaintTool::OnEndStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 386 · prototype

```
UE_API void UMeshGroupPaintTool::OnEndStroke()
```

[Разбор связанной реализации](symbols-0668.md#sym-667142)

<a id="sym-668778"></a>

## UMeshGroupPaintTool::OnCancelStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 387 · prototype

```
UE_API void UMeshGroupPaintTool::OnCancelStroke()
```

[Разбор связанной реализации](symbols-0668.md#sym-667143)

<a id="sym-668779"></a>

## UMeshGroupPaintTool::SharesBrushPropertiesChanges

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 389 · function

```
bool UMeshGroupPaintTool::SharesBrushPropertiesChanges() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 389–389

```
389 Возвращает false
```

<a id="sym-668780"></a>

## UMeshGroupPaintTool::GetActiveBrushOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 391 · prototype

```
UE_API TUniquePtr<FMeshSculptBrushOp> & UMeshGroupPaintTool::GetActiveBrushOp()
```

[Разбор связанной реализации](symbols-0668.md#sym-667135)

<a id="sym-668781"></a>

## UMeshGroupPaintTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 401 · prototype

```
UE_API void UMeshGroupPaintTool::RequestAction(EMeshGroupPaintToolActions ActionType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667206)

<a id="sym-668782"></a>

## UMeshGroupPaintTool::ApplyAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 409 · prototype

```
UE_API void UMeshGroupPaintTool::ApplyAction(EMeshGroupPaintToolActions ActionType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667207)

<a id="sym-668783"></a>

## UMeshGroupPaintTool::OnPolyLassoFinished

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 421 · prototype

```
UE_API void UMeshGroupPaintTool::OnPolyLassoFinished(const FCameraPolyLasso & Lasso,bool bCanceled)
```

[Разбор связанной реализации](symbols-0668.md#sym-667153)

<a id="sym-668784"></a>

## UMeshGroupPaintTool::OnDynamicMeshComponentChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 440 · prototype

```
UE_API void UMeshGroupPaintTool::OnDynamicMeshComponentChanged()
```

[Разбор связанной реализации](symbols-0668.md#sym-667193)

Комментарий исходника

```
realtime visualization
```

<a id="sym-668785"></a>

## UMeshGroupPaintTool::GetGroup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 443 · prototype

```
int32 UMeshGroupPaintTool::GetGroup(const int32 TriangleID) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667197)

<a id="sym-668786"></a>

## UMeshGroupPaintTool::SetGroup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 444 · prototype

```
void UMeshGroupPaintTool::SetGroup(const int32 TriangleID,const int32 GroupID,FDynamicMesh3 & Mesh) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667198)

<a id="sym-668787"></a>

## UMeshGroupPaintTool::GetGroupToSet

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 446 · prototype

```
int32 UMeshGroupPaintTool::GetGroupToSet() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667199)

<a id="sym-668788"></a>

## UMeshGroupPaintTool::GetGroupToErase

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 447 · prototype

```
int32 UMeshGroupPaintTool::GetGroupToErase() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667200)

<a id="sym-668789"></a>

## UMeshGroupPaintTool::IsPaintingLabel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 452 · function

```
bool UMeshGroupPaintTool::IsPaintingLabel() const
```

Возвращает результат LabelAdapter.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает LabelAdapter.IsValid()
```

<a id="sym-668790"></a>

## UMeshGroupPaintTool::OnSelectedGroupLayerChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 457 · prototype

```
UE_API void UMeshGroupPaintTool::OnSelectedGroupLayerChanged()
```

[Разбор связанной реализации](symbols-0668.md#sym-667201)

<a id="sym-668791"></a>

## UMeshGroupPaintTool::UpdateActiveGroupLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 458 · prototype

```
UE_API void UMeshGroupPaintTool::UpdateActiveGroupLayer()
```

[Разбор связанной реализации](symbols-0668.md#sym-667203)

<a id="sym-668792"></a>

## UMeshGroupPaintTool::UpdateSubToolType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 460 · prototype

```
UE_API void UMeshGroupPaintTool::UpdateSubToolType(EMeshGroupPaintInteractionType NewType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667204)

<a id="sym-668793"></a>

## UMeshGroupPaintTool::UpdateBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 462 · prototype

```
UE_API void UMeshGroupPaintTool::UpdateBrushType(EMeshGroupPaintBrushType BrushType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667205)

<a id="sym-668794"></a>

## UMeshGroupPaintTool::WaitForPendingUndoRedoUpdate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 467 · prototype

```
UE_API void UMeshGroupPaintTool::WaitForPendingUndoRedoUpdate()
```

[Разбор связанной реализации](symbols-0668.md#sym-667192)

<a id="sym-668795"></a>

## UMeshGroupPaintTool::UpdateROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 474 · prototype

```
UE_API void UMeshGroupPaintTool::UpdateROI(const FSculptBrushStamp & CurrentStamp)
```

[Разбор связанной реализации](symbols-0668.md#sym-667144)

<a id="sym-668796"></a>

## UMeshGroupPaintTool::UpdateStampPosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 478 · prototype

```
UE_API bool UMeshGroupPaintTool::UpdateStampPosition(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0668.md#sym-667150)

<a id="sym-668797"></a>

## UMeshGroupPaintTool::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 479 · prototype

```
UE_API bool UMeshGroupPaintTool::ApplyStamp()
```

[Разбор связанной реализации](symbols-0668.md#sym-667151)

<a id="sym-668798"></a>

## UMeshGroupPaintTool::UpdateBrushPosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 483 · prototype

```
UE_API bool UMeshGroupPaintTool::UpdateBrushPosition(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0668.md#sym-667164)

<a id="sym-668799"></a>

## UMeshGroupPaintTool::GetInEraseStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 485 · function

```
bool UMeshGroupPaintTool::GetInEraseStroke()
```

Возвращает результат GetInSmoothingStroke без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–489

```
488 Возвращает GetInSmoothingStroke()
```

<a id="sym-668800"></a>

## UMeshGroupPaintTool::SyncMeshWithGroupBuffer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 498 · prototype

```
UE_API bool UMeshGroupPaintTool::SyncMeshWithGroupBuffer(FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-0668.md#sym-667152)

<a id="sym-668801"></a>

## UMeshGroupPaintTool::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 502 · prototype

```
UE_API void UMeshGroupPaintTool::BeginChange()
```

[Разбор связанной реализации](symbols-0668.md#sym-667187)

<a id="sym-668802"></a>

## UMeshGroupPaintTool::EndChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 503 · prototype

```
UE_API void UMeshGroupPaintTool::EndChange()
```

[Разбор связанной реализации](symbols-0668.md#sym-667188)

<a id="sym-668803"></a>

## UMeshGroupPaintTool::SaveTriangleEdits

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 504 · prototype

```
UE_API void UMeshGroupPaintTool::SaveTriangleEdits() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667191)

<a id="sym-668804"></a>

## UMeshGroupPaintTool::ToggleFrozenGroup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 507 · prototype

```
UE_API void UMeshGroupPaintTool::ToggleFrozenGroup(int32 GroupID)
```

[Разбор связанной реализации](symbols-0668.md#sym-667174)

<a id="sym-668805"></a>

## UMeshGroupPaintTool::FreezeOtherGroups

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 508 · prototype

```
UE_API void UMeshGroupPaintTool::FreezeOtherGroups(int32 GroupID)
```

[Разбор связанной реализации](symbols-0668.md#sym-667175)

<a id="sym-668806"></a>

## UMeshGroupPaintTool::ClearAllFrozenGroups

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 509 · prototype

```
UE_API void UMeshGroupPaintTool::ClearAllFrozenGroups()
```

[Разбор связанной реализации](symbols-0668.md#sym-667176)

<a id="sym-668807"></a>

## UMeshGroupPaintTool::EmitFrozenGroupsChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 510 · prototype

```
UE_API void UMeshGroupPaintTool::EmitFrozenGroupsChange(const TArray<int32> & FromGroups,const TArray<int32> & ToGroups,const FText & ChangeText)
```

[Разбор связанной реализации](symbols-0668.md#sym-667177)

<a id="sym-668808"></a>

## UMeshGroupPaintTool::GetColorForGroup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 512 · prototype

```
UE_API FColor UMeshGroupPaintTool::GetColorForGroup(int32 GroupID)
```

[Разбор связанной реализации](symbols-0668.md#sym-667173)

<a id="sym-668809"></a>

## UMeshGroupPaintTool::PrecomputeFilterData

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 517 · prototype

```
UE_API void UMeshGroupPaintTool::PrecomputeFilterData()
```

[Разбор связанной реализации](symbols-0668.md#sym-667194)

<a id="sym-668810"></a>

## UMeshGroupPaintTool::ShowWorkPlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshGroupPaintTool.h, строка 524 · function

```
bool UMeshGroupPaintTool::ShowWorkPlane() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 524–524

```
524 Возвращает false
```

<a id="sym-668811"></a>

## FMeshModelingToolsModule::StartupModule

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshModelingTools.h, строка 13 · prototype

```
void FMeshModelingToolsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0668.md#sym-667208)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-668812"></a>

## FMeshModelingToolsModule::ShutdownModule

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshModelingTools.h, строка 14 · prototype

```
void FMeshModelingToolsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0668.md#sym-667209)

<a id="sym-668813"></a>

## UMeshSpaceDeformerToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 43 · prototype

```
UE_API USingleSelectionMeshEditingTool * UMeshSpaceDeformerToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667210)

<a id="sym-668814"></a>

## UMeshSpaceDeformerToolActionPropertySet::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 174 · function

```
void UMeshSpaceDeformerToolActionPropertySet::Initialize(UMeshSpaceDeformerTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–174

```
174 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-668815"></a>

## UMeshSpaceDeformerToolActionPropertySet::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 175 · prototype

```
UE_API void UMeshSpaceDeformerToolActionPropertySet::PostAction(EMeshSpaceDeformerToolAction Action)
```

[Разбор связанной реализации](symbols-0668.md#sym-667212)

<a id="sym-668816"></a>

## UMeshSpaceDeformerToolActionPropertySet::ShiftToCenter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 179 · function

```
void UMeshSpaceDeformerToolActionPropertySet::ShiftToCenter()
```

Передаёт управление PostAction с аргументами EMeshSpaceDeformerToolAction::ShiftToCenter. Сам вызов записан как отдельная инструкция.

AST · строки 179–179

```
179 Вызывает PostAction(EMeshSpaceDeformerToolAction::ShiftToCenter)
```

<a id="sym-668817"></a>

## USpaceDeformerOperatorFactory::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 190 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> USpaceDeformerOperatorFactory::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-668818"></a>

## UMeshSpaceDeformerTool::UMeshSpaceDeformerTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 205 · prototype

```
UE_API UMeshSpaceDeformerTool::UMeshSpaceDeformerTool()
```

[Разбор связанной реализации](symbols-0668.md#sym-667213)

<a id="sym-668819"></a>

## UMeshSpaceDeformerTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 207 · prototype

```
UE_API void UMeshSpaceDeformerTool::Setup()
```

[Разбор связанной реализации](symbols-0668.md#sym-667215)

<a id="sym-668820"></a>

## UMeshSpaceDeformerTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 208 · prototype

```
UE_API void UMeshSpaceDeformerTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667220)

<a id="sym-668821"></a>

## UMeshSpaceDeformerTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 210 · prototype

```
UE_API void UMeshSpaceDeformerTool::RequestAction(EMeshSpaceDeformerToolAction ActionType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667224)

<a id="sym-668822"></a>

## UMeshSpaceDeformerTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 212 · prototype

```
UE_API void UMeshSpaceDeformerTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0668.md#sym-667226)

<a id="sym-668823"></a>

## UMeshSpaceDeformerTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 213 · prototype

```
UE_API void UMeshSpaceDeformerTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0668.md#sym-667227)

<a id="sym-668824"></a>

## UMeshSpaceDeformerTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 215 · function

```
bool UMeshSpaceDeformerTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 215–215

```
215 Возвращает true
```

<a id="sym-668825"></a>

## UMeshSpaceDeformerTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 216 · function

```
bool UMeshSpaceDeformerTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 216–216

```
216 Возвращает true
```

<a id="sym-668826"></a>

## UMeshSpaceDeformerTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 217 · prototype

```
UE_API bool UMeshSpaceDeformerTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667214)

<a id="sym-668827"></a>

## UMeshSpaceDeformerTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 219 · prototype

```
UE_API void UMeshSpaceDeformerTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0668.md#sym-667222)

<a id="sym-668828"></a>

## UMeshSpaceDeformerTool::UpdateOpParameters

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 222 · prototype

```
UE_API void UMeshSpaceDeformerTool::UpdateOpParameters(UE::Geometry::FMeshSpaceDeformerOp & MeshSpaceDeformerOp) const
```

Комментарий исходника

```
sync the parameters owned by the MeshSpaceDeformerOp
```

<a id="sym-668829"></a>

## UMeshSpaceDeformerTool::IsInputSelectionValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 225 · function

```
bool UMeshSpaceDeformerTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 225–228

```
227 Возвращает true
```

<a id="sym-668830"></a>

## UMeshSpaceDeformerTool::TransformProxyChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 291 · prototype

```
UE_API void UMeshSpaceDeformerTool::TransformProxyChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0668.md#sym-667221)

<a id="sym-668831"></a>

## UMeshSpaceDeformerTool::SetGizmoFrameFromWorldPos

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 292 · prototype

```
UE_API void UMeshSpaceDeformerTool::SetGizmoFrameFromWorldPos(const FVector & Position,const FVector & Normal=FVector (),bool bAlignNormal=false)
```

[Разбор связанной реализации](symbols-0668.md#sym-667229)

<a id="sym-668832"></a>

## UMeshSpaceDeformerTool::GetModifierGizmoValue

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 294 · prototype

```
UE_API double UMeshSpaceDeformerTool::GetModifierGizmoValue() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667230)

<a id="sym-668833"></a>

## UMeshSpaceDeformerTool::ApplyModifierGizmoValue

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 295 · prototype

```
UE_API void UMeshSpaceDeformerTool::ApplyModifierGizmoValue(double Value)
```

[Разбор связанной реализации](symbols-0668.md#sym-667231)

<a id="sym-668834"></a>

## UMeshSpaceDeformerTool::ApplyAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 298 · prototype

```
UE_API void UMeshSpaceDeformerTool::ApplyAction(EMeshSpaceDeformerToolAction Action)
```

[Разбор связанной реализации](symbols-0668.md#sym-667225)

Комментарий исходника

```
Apply clicked action
```

<a id="sym-668835"></a>

## UMeshSpaceDeformerTool::UpdatePreview

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshSpaceDeformerTool.h, строка 300 · prototype

```
UE_API void UMeshSpaceDeformerTool::UpdatePreview()
```

[Разбор связанной реализации](symbols-0668.md#sym-667228)

<a id="sym-668836"></a>

## UMeshVertexPaintToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 50 · prototype

```
UE_API UMeshSurfacePointTool * UMeshVertexPaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667232)

<a id="sym-668837"></a>

## UMeshVertexPaintToolBuilder::InitializeNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 51 · prototype

```
UE_API void UMeshVertexPaintToolBuilder::InitializeNewTool(UMeshSurfacePointTool * NewTool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667233)

<a id="sym-668838"></a>

## UMeshVertexPaintToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 52 · prototype

```
UE_API bool UMeshVertexPaintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667234)

<a id="sym-668839"></a>

## UMeshVertexPaintToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 55 · prototype

```
UE_API const FToolTargetTypeRequirements & UMeshVertexPaintToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667236)

<a id="sym-668840"></a>

## UMeshVertexPaintToolActionPropertySet::Initialize

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 319 · function

```
void UMeshVertexPaintToolActionPropertySet::Initialize(UMeshVertexPaintTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 319–319

```
319 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-668841"></a>

## UMeshVertexPaintToolActionPropertySet::PostAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 321 · prototype

```
UE_API void UMeshVertexPaintToolActionPropertySet::PostAction(EMeshVertexPaintToolActions Action)
```

[Разбор связанной реализации](symbols-0668.md#sym-667237)

<a id="sym-668842"></a>

## UMeshVertexPaintToolQuickActions::PaintAll

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 337 · function

```
void UMeshVertexPaintToolQuickActions::PaintAll()
```

Передаёт управление PostAction с аргументами EMeshVertexPaintToolActions::PaintAll. Сам вызов записан как отдельная инструкция.

AST · строки 337–340

```
339 Вызывает PostAction(EMeshVertexPaintToolActions::PaintAll)
```

<a id="sym-668843"></a>

## UMeshVertexPaintToolQuickActions::EraseAll

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 346 · function

```
void UMeshVertexPaintToolQuickActions::EraseAll()
```

Передаёт управление PostAction с аргументами EMeshVertexPaintToolActions::EraseAll. Сам вызов записан как отдельная инструкция.

AST · строки 346–349

```
348 Вызывает PostAction(EMeshVertexPaintToolActions::EraseAll)
```

<a id="sym-668844"></a>

## UMeshVertexPaintToolQuickActions::FillBlack

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 355 · function

```
void UMeshVertexPaintToolQuickActions::FillBlack()
```

Передаёт управление PostAction с аргументами EMeshVertexPaintToolActions::FillBlack. Сам вызов записан как отдельная инструкция.

AST · строки 355–358

```
357 Вызывает PostAction(EMeshVertexPaintToolActions::FillBlack)
```

<a id="sym-668845"></a>

## UMeshVertexPaintToolQuickActions::FillWhite

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 364 · function

```
void UMeshVertexPaintToolQuickActions::FillWhite()
```

Передаёт управление PostAction с аргументами EMeshVertexPaintToolActions::FillWhite. Сам вызов записан как отдельная инструкция.

AST · строки 364–367

```
366 Вызывает PostAction(EMeshVertexPaintToolActions::FillWhite)
```

<a id="sym-668846"></a>

## UMeshVertexPaintToolUtilityActions::GetWeightMapsFunc

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 436 · function

```
TArray<FString> UMeshVertexPaintToolUtilityActions::GetWeightMapsFunc()
```

AST · строки 436–436

```
436 Возвращает WeightMapsList
```

<a id="sym-668847"></a>

## UMeshVertexPaintToolUtilityActions::GetLODNamesFunc

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 457 · function

```
const TArray<FString> & UMeshVertexPaintToolUtilityActions::GetLODNamesFunc() const
```

Границы Ctags · строки 457–457

```
457 Возвращает LODNamesList
```

<a id="sym-668848"></a>

## UMeshVertexPaintToolUtilityActions::ApplySelectedOperation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 467 · function

```
void UMeshVertexPaintToolUtilityActions::ApplySelectedOperation()
```

Передаёт управление PostAction с аргументами EMeshVertexPaintToolActions::ApplyCurrentUtility. Сам вызов записан как отдельная инструкция.

AST · строки 467–470

```
469 Вызывает PostAction(EMeshVertexPaintToolActions::ApplyCurrentUtility)
```

<a id="sym-668849"></a>

## FMeshVertexColorPaintChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 482 · function

```
FString FMeshVertexColorPaintChange::ToString() const
```

AST · строки 482–485

```
484 Возвращает FString(TEXT("Paint Vertices"))
```

<a id="sym-668850"></a>

## UMeshVertexPaintTool::SetGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 500 · prototype

```
UE_API void UMeshVertexPaintTool::SetGeometrySelection(const UE::Geometry::FGeometrySelection & SelectionIn)
```

[Разбор связанной реализации](symbols-0668.md#sym-667262)

<a id="sym-668851"></a>

## UMeshVertexPaintTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 502 · prototype

```
UE_API void UMeshVertexPaintTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0668.md#sym-667263)

<a id="sym-668852"></a>

## UMeshVertexPaintTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 504 · prototype

```
UE_API void UMeshVertexPaintTool::Setup()
```

[Разбор связанной реализации](symbols-0668.md#sym-667238)

<a id="sym-668853"></a>

## UMeshVertexPaintTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 505 · prototype

```
UE_API void UMeshVertexPaintTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667259)

<a id="sym-668854"></a>

## UMeshVertexPaintTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 507 · prototype

```
UE_API void UMeshVertexPaintTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0668.md#sym-667305)

<a id="sym-668855"></a>

## UMeshVertexPaintTool::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 508 · prototype

```
UE_API void UMeshVertexPaintTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0668.md#sym-667302)

<a id="sym-668856"></a>

## UMeshVertexPaintTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 509 · prototype

```
UE_API void UMeshVertexPaintTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0668.md#sym-667304)

<a id="sym-668857"></a>

## UMeshVertexPaintTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 511 · function

```
bool UMeshVertexPaintTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 511–511

```
511 Возвращает true
```

<a id="sym-668858"></a>

## UMeshVertexPaintTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 512 · function

```
bool UMeshVertexPaintTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 512–512

```
512 Возвращает true
```

<a id="sym-668859"></a>

## UMeshVertexPaintTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 513 · function

```
bool UMeshVertexPaintTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 513–513

```
513 Возвращает true
```

<a id="sym-668860"></a>

## UMeshVertexPaintTool::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 515 · prototype

```
UE_API bool UMeshVertexPaintTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667301)

<a id="sym-668861"></a>

## UMeshVertexPaintTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 517 · prototype

```
UE_API void UMeshVertexPaintTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0668.md#sym-667267)

<a id="sym-668862"></a>

## UMeshVertexPaintTool::IsInBrushSubMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 519 · prototype

```
UE_API bool UMeshVertexPaintTool::IsInBrushSubMode() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667268)

<a id="sym-668863"></a>

## UMeshVertexPaintTool::CommitResult

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 521 · prototype

```
UE_API void UMeshVertexPaintTool::CommitResult(UBaseDynamicMeshComponent * Component,bool bModifiedTopology)
```

[Разбор связанной реализации](symbols-0668.md#sym-667260)

<a id="sym-668864"></a>

## UMeshVertexPaintTool::IsInputSelectionValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 524 · function

```
bool UMeshVertexPaintTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 524–527

```
526 Возвращает true
```

<a id="sym-668865"></a>

## UMeshVertexPaintTool::FloodFillColorAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 554 · prototype

```
UE_API void UMeshVertexPaintTool::FloodFillColorAction(FLinearColor Color)
```

[Разбор связанной реализации](symbols-0668.md#sym-667315)

<a id="sym-668866"></a>

## UMeshVertexPaintTool::SetTrianglesToVertexColor

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 558 · prototype

```
UE_API void UMeshVertexPaintTool::SetTrianglesToVertexColor(const TArray<int32> & Triangles,const FLinearColor & ToColor)
```

[Разбор связанной реализации](symbols-0668.md#sym-667290)

<a id="sym-668867"></a>

## UMeshVertexPaintTool::SetTrianglesToVertexColor

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 559 · prototype

```
UE_API void UMeshVertexPaintTool::SetTrianglesToVertexColor(const TSet<int32> & Triangles,const FLinearColor & ToColor)
```

[Разбор связанной реализации](symbols-0668.md#sym-667289)

<a id="sym-668868"></a>

## UMeshVertexPaintTool::HaveVisibilityFilter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 561 · prototype

```
UE_API bool UMeshVertexPaintTool::HaveVisibilityFilter() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667292)

<a id="sym-668869"></a>

## UMeshVertexPaintTool::ApplyVisibilityFilter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 562 · prototype

```
UE_API void UMeshVertexPaintTool::ApplyVisibilityFilter(const TArray<int32> & Triangles,TArray<int32> & VisibleTriangles)
```

[Разбор связанной реализации](symbols-0668.md#sym-667294)

<a id="sym-668870"></a>

## UMeshVertexPaintTool::ApplyVisibilityFilter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 563 · prototype

```
UE_API void UMeshVertexPaintTool::ApplyVisibilityFilter(TSet<int32> & Triangles,TArray<int32> & ROIBuffer,TArray<int32> & OutputBuffer)
```

[Разбор связанной реализации](symbols-0668.md#sym-667293)

<a id="sym-668871"></a>

## UMeshVertexPaintTool::GetSculptMeshComponent

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 567 · function

```
UBaseDynamicMeshComponent * UMeshVertexPaintTool::GetSculptMeshComponent()
```

AST · строки 567–567

```
567 Возвращает DynamicMeshComponent
```

<a id="sym-668872"></a>

## UMeshVertexPaintTool::GetBaseMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 568 · function

```
FDynamicMesh3 * UMeshVertexPaintTool::GetBaseMesh()
```

AST · строки 568–568

```
568 Вызывает check(false)
568 Возвращает nullptr
```

<a id="sym-668873"></a>

## UMeshVertexPaintTool::GetBaseMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 569 · function

```
const FDynamicMesh3 * UMeshVertexPaintTool::GetBaseMesh() const
```

AST · строки 569–569

```
569 Вызывает check(false)
569 Возвращает nullptr
```

<a id="sym-668874"></a>

## UMeshVertexPaintTool::FindHitSculptMeshTriangleConst

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 571 · prototype

```
UE_API int32 UMeshVertexPaintTool::FindHitSculptMeshTriangleConst(const FRay3d & LocalRay) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667296)

<a id="sym-668875"></a>

## UMeshVertexPaintTool::FindHitTargetMeshTriangleConst

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 572 · prototype

```
UE_API int32 UMeshVertexPaintTool::FindHitTargetMeshTriangleConst(const FRay3d & LocalRay) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667299)

<a id="sym-668876"></a>

## UMeshVertexPaintTool::OnBeginStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 574 · prototype

```
UE_API void UMeshVertexPaintTool::OnBeginStroke(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0668.md#sym-667269)

<a id="sym-668877"></a>

## UMeshVertexPaintTool::OnEndStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 575 · prototype

```
UE_API void UMeshVertexPaintTool::OnEndStroke()
```

[Разбор связанной реализации](symbols-0668.md#sym-667270)

<a id="sym-668878"></a>

## UMeshVertexPaintTool::OnCancelStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 576 · prototype

```
UE_API void UMeshVertexPaintTool::OnCancelStroke()
```

[Разбор связанной реализации](symbols-0668.md#sym-667271)

<a id="sym-668879"></a>

## UMeshVertexPaintTool::GetActiveBrushOp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 578 · prototype

```
UE_API TUniquePtr<FMeshSculptBrushOp> & UMeshVertexPaintTool::GetActiveBrushOp()
```

[Разбор связанной реализации](symbols-0668.md#sym-667266)

<a id="sym-668880"></a>

## UMeshVertexPaintTool::GetPropertyCacheIdentifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 581 · prototype

```
UE_API FString UMeshVertexPaintTool::GetPropertyCacheIdentifier() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667350)

<a id="sym-668881"></a>

## UMeshVertexPaintTool::RequestAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 588 · prototype

```
UE_API void UMeshVertexPaintTool::RequestAction(EMeshVertexPaintToolActions ActionType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667348)

<a id="sym-668882"></a>

## UMeshVertexPaintTool::ApplyCurrentUtilityAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 598 · prototype

```
UE_API void UMeshVertexPaintTool::ApplyCurrentUtilityAction()
```

[Разбор связанной реализации](symbols-0668.md#sym-667316)

<a id="sym-668883"></a>

## UMeshVertexPaintTool::BlendAllSeams

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 599 · prototype

```
UE_API void UMeshVertexPaintTool::BlendAllSeams()
```

[Разбор связанной реализации](symbols-0668.md#sym-667317)

<a id="sym-668884"></a>

## UMeshVertexPaintTool::FillChannels

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 600 · prototype

```
UE_API void UMeshVertexPaintTool::FillChannels()
```

[Разбор связанной реализации](symbols-0668.md#sym-667318)

<a id="sym-668885"></a>

## UMeshVertexPaintTool::InvertChannels

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 601 · prototype

```
UE_API void UMeshVertexPaintTool::InvertChannels()
```

[Разбор связанной реализации](symbols-0668.md#sym-667319)

<a id="sym-668886"></a>

## UMeshVertexPaintTool::CopyChannelToChannel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 602 · prototype

```
UE_API void UMeshVertexPaintTool::CopyChannelToChannel()
```

[Разбор связанной реализации](symbols-0668.md#sym-667320)

<a id="sym-668887"></a>

## UMeshVertexPaintTool::SwapChannels

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 603 · prototype

```
UE_API void UMeshVertexPaintTool::SwapChannels()
```

[Разбор связанной реализации](symbols-0668.md#sym-667321)

<a id="sym-668888"></a>

## UMeshVertexPaintTool::CopyFromWeightMap

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 604 · prototype

```
UE_API void UMeshVertexPaintTool::CopyFromWeightMap()
```

[Разбор связанной реализации](symbols-0668.md#sym-667322)

<a id="sym-668889"></a>

## UMeshVertexPaintTool::CopyToOtherLODs

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 605 · prototype

```
UE_API void UMeshVertexPaintTool::CopyToOtherLODs()
```

[Разбор связанной реализации](symbols-0668.md#sym-667325)

<a id="sym-668890"></a>

## UMeshVertexPaintTool::CopyToSpecificLOD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 606 · prototype

```
UE_API void UMeshVertexPaintTool::CopyToSpecificLOD()
```

[Разбор связанной реализации](symbols-0668.md#sym-667326)

<a id="sym-668891"></a>

## UMeshVertexPaintTool::ApplyAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 611 · prototype

```
UE_API void UMeshVertexPaintTool::ApplyAction(EMeshVertexPaintToolActions ActionType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667349)

<a id="sym-668892"></a>

## UMeshVertexPaintTool::OnPolyLassoFinished

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 623 · prototype

```
UE_API void UMeshVertexPaintTool::OnPolyLassoFinished(const FCameraPolyLasso & Lasso,bool bCanceled)
```

[Разбор связанной реализации](symbols-0668.md#sym-667286)

<a id="sym-668893"></a>

## UMeshVertexPaintTool::OnDynamicMeshComponentChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 642 · prototype

```
UE_API void UMeshVertexPaintTool::OnDynamicMeshComponentChanged()
```

[Разбор связанной реализации](symbols-0668.md#sym-667335)

Комментарий исходника

```
realtime visualization
```

<a id="sym-668894"></a>

## UMeshVertexPaintTool::GetActiveColorOverlay

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 650 · function

```
UE::Geometry::FDynamicMeshColorOverlay * UMeshVertexPaintTool::GetActiveColorOverlay() const
```

AST · строки 650–650

```
650 Возвращает ActiveColorOverlay
```

<a id="sym-668895"></a>

## UMeshVertexPaintTool::OnSelectedGroupLayerChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 653 · prototype

```
UE_API void UMeshVertexPaintTool::OnSelectedGroupLayerChanged()
```

[Разбор связанной реализации](symbols-0668.md#sym-667342)

<a id="sym-668896"></a>

## UMeshVertexPaintTool::UpdateActiveGroupLayer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 654 · prototype

```
UE_API void UMeshVertexPaintTool::UpdateActiveGroupLayer()
```

[Разбор связанной реализации](symbols-0668.md#sym-667344)

<a id="sym-668897"></a>

## UMeshVertexPaintTool::UpdateSubToolType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 656 · prototype

```
UE_API void UMeshVertexPaintTool::UpdateSubToolType(EMeshVertexPaintInteractionType NewType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667345)

<a id="sym-668898"></a>

## UMeshVertexPaintTool::UpdateBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 657 · prototype

```
UE_API void UMeshVertexPaintTool::UpdateBrushType(EMeshVertexPaintBrushType BrushType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667346)

<a id="sym-668899"></a>

## UMeshVertexPaintTool::UpdateSecondaryBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 658 · prototype

```
UE_API void UMeshVertexPaintTool::UpdateSecondaryBrushType(EMeshVertexPaintSecondaryActionType NewType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667347)

<a id="sym-668900"></a>

## UMeshVertexPaintTool::UpdateVertexPaintMaterialMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 659 · prototype

```
UE_API void UMeshVertexPaintTool::UpdateVertexPaintMaterialMode()
```

[Разбор связанной реализации](symbols-0668.md#sym-667314)

<a id="sym-668901"></a>

## UMeshVertexPaintTool::WaitForPendingUndoRedoUpdate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 664 · prototype

```
UE_API void UMeshVertexPaintTool::WaitForPendingUndoRedoUpdate()
```

[Разбор связанной реализации](symbols-0668.md#sym-667334)

<a id="sym-668902"></a>

## UMeshVertexPaintTool::UpdateROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 671 · prototype

```
UE_API void UMeshVertexPaintTool::UpdateROI(const FSculptBrushStamp & CurrentStamp)
```

[Разбор связанной реализации](symbols-0668.md#sym-667272)

<a id="sym-668903"></a>

## UMeshVertexPaintTool::UpdateStampPosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 680 · prototype

```
UE_API bool UMeshVertexPaintTool::UpdateStampPosition(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0668.md#sym-667283)

<a id="sym-668904"></a>

## UMeshVertexPaintTool::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 681 · prototype

```
UE_API bool UMeshVertexPaintTool::ApplyStamp()
```

[Разбор связанной реализации](symbols-0668.md#sym-667284)

<a id="sym-668905"></a>

## UMeshVertexPaintTool::UpdateBrushPosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 689 · prototype

```
UE_API bool UMeshVertexPaintTool::UpdateBrushPosition(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0668.md#sym-667300)

<a id="sym-668906"></a>

## UMeshVertexPaintTool::GetInEraseStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 691 · function

```
bool UMeshVertexPaintTool::GetInEraseStroke()
```

Возвращает результат GetInSmoothingStroke без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–695

```
694 Возвращает GetInSmoothingStroke()
```

<a id="sym-668907"></a>

## UMeshVertexPaintTool::InitializeElementROIFromTriangleROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 706 · prototype

```
UE_API void UMeshVertexPaintTool::InitializeElementROIFromTriangleROI(const TArray<int32> & TriangleROI,bool bInitializeFlatBuffers)
```

[Разбор связанной реализации](symbols-0668.md#sym-667291)

<a id="sym-668908"></a>

## UMeshVertexPaintTool::SyncMeshWithColorBuffer

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 707 · prototype

```
UE_API bool UMeshVertexPaintTool::SyncMeshWithColorBuffer(FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-0668.md#sym-667285)

<a id="sym-668909"></a>

## UMeshVertexPaintTool::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 710 · prototype

```
UE_API void UMeshVertexPaintTool::BeginChange()
```

[Разбор связанной реализации](symbols-0668.md#sym-667327)

<a id="sym-668910"></a>

## UMeshVertexPaintTool::EndChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 711 · prototype

```
UE_API void UMeshVertexPaintTool::EndChange()
```

[Разбор связанной реализации](symbols-0668.md#sym-667328)

<a id="sym-668911"></a>

## UMeshVertexPaintTool::ExternalUpdateValues

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 712 · prototype

```
UE_API void UMeshVertexPaintTool::ExternalUpdateValues(const TArray<int32> & ElementIDs,const TArray<FVector4f> & NewValues)
```

[Разбор связанной реализации](symbols-0668.md#sym-667332)

<a id="sym-668912"></a>

## UMeshVertexPaintTool::GetColorForGroup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 714 · prototype

```
UE_API FColor UMeshVertexPaintTool::GetColorForGroup(int32 GroupID)
```

[Разбор связанной реализации](symbols-0668.md#sym-667313)

<a id="sym-668913"></a>

## UMeshVertexPaintTool::ApplyChannelFilter

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 715 · prototype

```
UE_API void UMeshVertexPaintTool::ApplyChannelFilter(const FVector4f & CurColor,FVector4f & NewColor)
```

[Разбор связанной реализации](symbols-0668.md#sym-667309)

<a id="sym-668914"></a>

## UMeshVertexPaintTool::OnChannelFilterModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 716 · prototype

```
UE_API void UMeshVertexPaintTool::OnChannelFilterModified()
```

[Разбор связанной реализации](symbols-0668.md#sym-667310)

<a id="sym-668915"></a>

## UMeshVertexPaintTool::PrecomputeFilterData

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 721 · prototype

```
UE_API void UMeshVertexPaintTool::PrecomputeFilterData()
```

[Разбор связанной реализации](symbols-0668.md#sym-667336)

<a id="sym-668916"></a>

## UMeshVertexPaintTool::ShowWorkPlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 725 · function

```
bool UMeshVertexPaintTool::ShowWorkPlane() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 725–725

```
725 Возвращает false
```

<a id="sym-668917"></a>

## UMeshVertexPaintTool::GetStampTemporalFlowRate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 728 · function

```
float UMeshVertexPaintTool::GetStampTemporalFlowRate() const
```

AST · строки 728–728

```
728 Возвращает 1.0f
```

<a id="sym-668918"></a>

## UMeshVertexPaintTool::ShouldFilterTrianglesBySelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 733 · prototype

```
UE_API bool UMeshVertexPaintTool::ShouldFilterTrianglesBySelection() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667341)

<a id="sym-668919"></a>

## UMeshVertexPaintTool::TryToInitializeSymmetry

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexPaintTool.h, строка 737 · prototype

```
UE_API void UMeshVertexPaintTool::TryToInitializeSymmetry()
```

[Разбор связанной реализации](symbols-0668.md#sym-667351)

<a id="sym-668920"></a>

## PREDECLARE_GEOMETRY

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 31 · prototype

```
PREDECLARE_GEOMETRY(class FMeshPlanarSymmetry)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-668921"></a>

## UMeshVertexSculptToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 44 · prototype

```
UE_API UMeshSurfacePointTool * UMeshVertexSculptToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667352)

<a id="sym-668922"></a>

## UMeshVertexSculptToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 48 · prototype

```
UE_API const FToolTargetTypeRequirements & UMeshVertexSculptToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667353)

<a id="sym-668923"></a>

## UMeshVertexSculptTool::DoesTargetHaveSculptLayers

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 243 · prototype

```
UE_API bool UMeshVertexSculptTool::DoesTargetHaveSculptLayers() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667461)

<a id="sym-668924"></a>

## UMeshVertexSculptTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 245 · prototype

```
UE_API void UMeshVertexSculptTool::Setup()
```

[Разбор связанной реализации](symbols-0668.md#sym-667357)

<a id="sym-668925"></a>

## UMeshVertexSculptTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 246 · prototype

```
UE_API void UMeshVertexSculptTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667379)

<a id="sym-668926"></a>

## UMeshVertexSculptTool::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 247 · prototype

```
UE_API void UMeshVertexSculptTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0668.md#sym-667419)

<a id="sym-668927"></a>

## UMeshVertexSculptTool::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 248 · prototype

```
UE_API void UMeshVertexSculptTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0668.md#sym-667420)

<a id="sym-668928"></a>

## UMeshVertexSculptTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 250 · prototype

```
UE_API void UMeshVertexSculptTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0668.md#sym-667422)

<a id="sym-668929"></a>

## UMeshVertexSculptTool::HasCancel

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 252 · function

```
bool UMeshVertexSculptTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 252–252

```
252 Возвращает true
```

<a id="sym-668930"></a>

## UMeshVertexSculptTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 253 · function

```
bool UMeshVertexSculptTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 253–253

```
253 Возвращает true
```

<a id="sym-668931"></a>

## UMeshVertexSculptTool::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 255 · prototype

```
UE_API bool UMeshVertexSculptTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667418)

<a id="sym-668932"></a>

## UMeshVertexSculptTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 257 · prototype

```
UE_API void UMeshVertexSculptTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0668.md#sym-667380)

<a id="sym-668933"></a>

## UMeshVertexSculptTool::IsInputSelectionValidOnOutput

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 260 · function

```
bool UMeshVertexSculptTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 260–263

```
262 Возвращает true
```

<a id="sym-668934"></a>

## UMeshVertexSculptTool::AllowToolMeshUpdates

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 266 · function

```
bool UMeshVertexSculptTool::AllowToolMeshUpdates() const
```

Возвращает результат применения оператора ! к ActiveVertexChange.

AST · строки 266–266

```
266 Возвращает !ActiveVertexChange
```

<a id="sym-668935"></a>

## UMeshVertexSculptTool::UpdateToolMeshes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 267 · prototype

```
UE_API void UMeshVertexSculptTool::UpdateToolMeshes(TFunctionRef<TUniquePtr<FMeshRegionChangeBase> (FDynamicMesh3 &,int32 MeshIdx)> UpdateMesh)
```

[Разбор связанной реализации](symbols-0668.md#sym-667381)

<a id="sym-668936"></a>

## UMeshVertexSculptTool::ProcessToolMeshes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 268 · function

```
void UMeshVertexSculptTool::ProcessToolMeshes(TFunctionRef<void (const FDynamicMesh3 &,int32 MeshIdx)> ProcessMesh) const
```

AST · строки 268–271

```
270 Вызывает ProcessMesh(*GetSculptMesh(), 0)
```

<a id="sym-668937"></a>

## UMeshVertexSculptTool::NumToolMeshes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 272 · function

```
int32 UMeshVertexSculptTool::NumToolMeshes() const
```

AST · строки 272–275

```
274 Возвращает 1
```

<a id="sym-668938"></a>

## UMeshVertexSculptTool::RefreshSculptLayerProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 298 · prototype

```
void UMeshVertexSculptTool::RefreshSculptLayerProperties()
```

[Разбор связанной реализации](symbols-0668.md#sym-667453)

Комментарий исходника

```
Call to sync sculpt layer properties to the current mesh state
```

<a id="sym-668939"></a>

## UMeshVertexSculptTool::IncreaseBrushSpeedAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 301 · prototype

```
UE_API void UMeshVertexSculptTool::IncreaseBrushSpeedAction()
```

[Разбор связанной реализации](symbols-0668.md#sym-667437)

<a id="sym-668940"></a>

## UMeshVertexSculptTool::DecreaseBrushSpeedAction

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 302 · prototype

```
UE_API void UMeshVertexSculptTool::DecreaseBrushSpeedAction()
```

[Разбор связанной реализации](symbols-0668.md#sym-667438)

<a id="sym-668941"></a>

## UMeshVertexSculptTool::UpdateBrushAlpha

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 304 · prototype

```
UE_API void UMeshVertexSculptTool::UpdateBrushAlpha(UTexture2D * NewAlpha)
```

[Разбор связанной реализации](symbols-0668.md#sym-667439)

<a id="sym-668942"></a>

## UMeshVertexSculptTool::SetActiveBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 306 · prototype

```
UE_API void UMeshVertexSculptTool::SetActiveBrushType(int32 Identifier)
```

[Разбор связанной реализации](symbols-0668.md#sym-667386)

<a id="sym-668943"></a>

## UMeshVertexSculptTool::SetActiveFalloffType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 307 · prototype

```
UE_API void UMeshVertexSculptTool::SetActiveFalloffType(int32 Identifier)
```

[Разбор связанной реализации](symbols-0668.md#sym-667387)

<a id="sym-668944"></a>

## UMeshVertexSculptTool::SetRegionFilterType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 308 · prototype

```
UE_API void UMeshVertexSculptTool::SetRegionFilterType(int32 Identifier)
```

[Разбор связанной реализации](symbols-0668.md#sym-667388)

<a id="sym-668945"></a>

## UMeshVertexSculptTool::GetAvailableBrushTypes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 311 · function

```
TSet<UMeshSculptToolBase::FBrushTypeInfo> UMeshVertexSculptTool::GetAvailableBrushTypes()
```

Возвращает результат GetRegisteredPrimaryBrushTypes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–311

```
311 Возвращает GetRegisteredPrimaryBrushTypes()
```

<a id="sym-668946"></a>

## UMeshVertexSculptTool::SetDefaultPrimaryBrushID

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 313 · prototype

```
UE_API void UMeshVertexSculptTool::SetDefaultPrimaryBrushID(int32 InPrimaryBrushID)
```

[Разбор связанной реализации](symbols-0668.md#sym-667445)

<a id="sym-668947"></a>

## UMeshVertexSculptTool::CanUpdateBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 315 · prototype

```
UE_API bool UMeshVertexSculptTool::CanUpdateBrushType() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667406)

<a id="sym-668948"></a>

## UMeshVertexSculptTool::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 325 · prototype

```
UMeshVertexSculptTool::DECLARE_MULTICAST_DELEGATE(OnInteractiveToolDetailsPanelRequestRebuild)
```

Явное объявление · строки 325–325

```
Объявляет многоадресный делегат. Аргументы объявления — (OnInteractiveToolDetailsPanelRequestRebuild). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-668949"></a>

## UMeshVertexSculptTool::RegisterBrushes

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 330 · prototype

```
UE_API void UMeshVertexSculptTool::RegisterBrushes()
```

[Разбор связанной реализации](symbols-0668.md#sym-667373)

Комментарий исходника

```
Overriden by subclasses to choose the brushes they use
```

<a id="sym-668950"></a>

## UMeshVertexSculptTool::GetPropertyCacheIdentifier

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 333 · prototype

```
UE_API FString UMeshVertexSculptTool::GetPropertyCacheIdentifier() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667378)

Комментарий исходника

```
Should be overriden by subclasses so that settings are not shared across
this tool and subclasses.
```

<a id="sym-668951"></a>

## UMeshVertexSculptTool::SaveActiveStrokeModifiers

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 336 · prototype

```
UE_API void UMeshVertexSculptTool::SaveActiveStrokeModifiers()
```

[Разбор связанной реализации](symbols-0668.md#sym-667356)

Комментарий исходника

```
UMeshSculptToolBase API
```

<a id="sym-668952"></a>

## UMeshVertexSculptTool::InitializeIndicator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 337 · prototype

```
UE_API void UMeshVertexSculptTool::InitializeIndicator()
```

[Разбор связанной реализации](symbols-0668.md#sym-667385)

<a id="sym-668953"></a>

## UMeshVertexSculptTool::MakeBrushIndicatorMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 338 · prototype

```
UE_API UPreviewMesh * UMeshVertexSculptTool::MakeBrushIndicatorMesh(UObject * Parent,UWorld * World)
```

[Разбор связанной реализации](symbols-0668.md#sym-667384)

<a id="sym-668954"></a>

## UMeshVertexSculptTool::GetSculptMeshComponent

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 340 · function

```
UBaseDynamicMeshComponent * UMeshVertexSculptTool::GetSculptMeshComponent()
```

AST · строки 340–340

```
340 Возвращает DynamicMeshComponent
```

<a id="sym-668955"></a>

## UMeshVertexSculptTool::GetBaseMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 341 · function

```
FDynamicMesh3 * UMeshVertexSculptTool::GetBaseMesh()
```

Применяет унарный оператор & к BaseMesh и возвращает результат.

AST · строки 341–341

```
341 Возвращает &BaseMesh
```

<a id="sym-668956"></a>

## UMeshVertexSculptTool::GetBaseMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 342 · function

```
const FDynamicMesh3 * UMeshVertexSculptTool::GetBaseMesh() const
```

Применяет унарный оператор & к BaseMesh и возвращает результат.

AST · строки 342–342

```
342 Возвращает &BaseMesh
```

<a id="sym-668957"></a>

## UMeshVertexSculptTool::FindHitSculptMeshTriangleConst

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 344 · prototype

```
UE_API int32 UMeshVertexSculptTool::FindHitSculptMeshTriangleConst(const FRay3d & LocalRay) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667414)

<a id="sym-668958"></a>

## UMeshVertexSculptTool::FindHitTargetMeshTriangleConst

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 345 · prototype

```
UE_API int32 UMeshVertexSculptTool::FindHitTargetMeshTriangleConst(const FRay3d & LocalRay) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667415)

<a id="sym-668959"></a>

## UMeshVertexSculptTool::IsHitTriangleBackFacing

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 346 · prototype

```
UE_API bool UMeshVertexSculptTool::IsHitTriangleBackFacing(int32 TriangleID,const FDynamicMesh3 * QueryMesh) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667413)

<a id="sym-668960"></a>

## UMeshVertexSculptTool::UpdateHoverStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 348 · prototype

```
UE_API void UMeshVertexSculptTool::UpdateHoverStamp(const FFrame3d & StampFrameWorld)
```

[Разбор связанной реализации](symbols-0668.md#sym-667417)

<a id="sym-668961"></a>

## UMeshVertexSculptTool::OnBeginStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 350 · prototype

```
UE_API void UMeshVertexSculptTool::OnBeginStroke(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0668.md#sym-667389)

<a id="sym-668962"></a>

## UMeshVertexSculptTool::OnEndStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 351 · prototype

```
UE_API void UMeshVertexSculptTool::OnEndStroke()
```

[Разбор связанной реализации](symbols-0668.md#sym-667390)

<a id="sym-668963"></a>

## UMeshVertexSculptTool::OnCancelStroke

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 352 · prototype

```
UE_API void UMeshVertexSculptTool::OnCancelStroke()
```

[Разбор связанной реализации](symbols-0668.md#sym-667391)

<a id="sym-668964"></a>

## UMeshVertexSculptTool::OnDynamicMeshComponentChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 364 · prototype

```
UE_API void UMeshVertexSculptTool::OnDynamicMeshComponentChanged(UDynamicMeshComponent * Component,const FMeshRegionChangeBase * Change,bool bRevert)
```

[Разбор связанной реализации](symbols-0668.md#sym-667447)

Комментарий исходника

```
realtime visualization
```

<a id="sym-668965"></a>

## UMeshVertexSculptTool::UpdateBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 368 · prototype

```
UE_API void UMeshVertexSculptTool::UpdateBrushType(EMeshVertexSculptBrushType BrushType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667454)

<a id="sym-668966"></a>

## UMeshVertexSculptTool::UpdateBrushType

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 370 · prototype

```
UE_API void UMeshVertexSculptTool::UpdateBrushType(int32 BrushID)
```

[Разбор связанной реализации](symbols-0668.md#sym-667455)

<a id="sym-668967"></a>

## UMeshVertexSculptTool::GetSymmetricBrushFrameWorld

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 379 · prototype

```
FFrame3d UMeshVertexSculptTool::GetSymmetricBrushFrameWorld() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667459)

Комментарий исходника

```
Fetch the BrushFrame in World space with considerations for symmetry. When symmetry is enabled,
the frame will always be in the positive side of the symmetry plane to simplify the mirror ROI
computation. This should be used wherever we use the BrushFrame to compute an ROI to properly
support symmetry.
@return The brush frame in world space.
```

<a id="sym-668968"></a>

## UMeshVertexSculptTool::GetSymmetricBrushFrameLocal

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 389 · prototype

```
FFrame3d UMeshVertexSculptTool::GetSymmetricBrushFrameLocal() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667460)

Комментарий исходника

```
Fetch the BrushFrame in Local space with considerations for symmetry. When symmetry is enabled,
the frame will always be in the positive side of the symmetry plane to simplify the mirror ROI
computation. This should be used wherever we use the BrushFrame to compute an ROI to properly
support symmetry.

@return The brush frame in local space.
```

<a id="sym-668969"></a>

## UMeshVertexSculptTool::WaitForPendingUndoRedo

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 408 · function

```
void UMeshVertexSculptTool::WaitForPendingUndoRedo()
```

Границы Ctags · строки 408–408

```
408 Пустое тело функции.
```

<a id="sym-668970"></a>

## UMeshVertexSculptTool::WaitForPendingUndoRedoUpdate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 409 · prototype

```
UE_API void UMeshVertexSculptTool::WaitForPendingUndoRedoUpdate() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667446)

<a id="sym-668971"></a>

## UMeshVertexSculptTool::WaitForPendingStampUpdate

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 418 · function

```
void UMeshVertexSculptTool::WaitForPendingStampUpdate()
```

Границы Ctags · строки 418–418

```
418 Пустое тело функции.
```

<a id="sym-668972"></a>

## UMeshVertexSculptTool::WaitForPendingStampUpdateConst

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 419 · prototype

```
UE_API void UMeshVertexSculptTool::WaitForPendingStampUpdateConst() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667432)

<a id="sym-668973"></a>

## UMeshVertexSculptTool::UpdateROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 429 · prototype

```
UE_API void UMeshVertexSculptTool::UpdateROI(const FFrame3d & LocalFrame)
```

[Разбор связанной реализации](symbols-0668.md#sym-667403)

<a id="sym-668974"></a>

## UMeshVertexSculptTool::UpdateROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 431 · prototype

```
UE_API void UMeshVertexSculptTool::UpdateROI(const FVector3d & BrushPos)
```

[Разбор связанной реализации](symbols-0668.md#sym-667402)

<a id="sym-668975"></a>

## UMeshVertexSculptTool::ComputeVertexAndTriangleROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 433 · prototype

```
UE_API void UMeshVertexSculptTool::ComputeVertexAndTriangleROI(const FFrame3d & LocalFrame)
```

[Разбор связанной реализации](symbols-0668.md#sym-667392)

<a id="sym-668976"></a>

## UMeshVertexSculptTool::PrepROIVertPositionBuffers

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 434 · prototype

```
UE_API void UMeshVertexSculptTool::PrepROIVertPositionBuffers()
```

[Разбор связанной реализации](symbols-0668.md#sym-667399)

<a id="sym-668977"></a>

## UMeshVertexSculptTool::RequireConnectivityToHitPointInStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 436 · function

```
bool UMeshVertexSculptTool::RequireConnectivityToHitPointInStamp() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 436–436

```
436 Возвращает false
```

<a id="sym-668978"></a>

## UMeshVertexSculptTool::UpdateStampPosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 451 · prototype

```
UE_API bool UMeshVertexSculptTool::UpdateStampPosition(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0668.md#sym-667404)

<a id="sym-668979"></a>

## UMeshVertexSculptTool::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 452 · prototype

```
UE_API TFuture<void> UMeshVertexSculptTool::ApplyStamp()
```

[Разбор связанной реализации](symbols-0668.md#sym-667407)

<a id="sym-668980"></a>

## UMeshVertexSculptTool::UpdateBaseMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 470 · prototype

```
UE_API void UMeshVertexSculptTool::UpdateBaseMesh(const TSet<int32> * TriangleROI=nullptr)
```

[Разбор связанной реализации](symbols-0668.md#sym-667433)

<a id="sym-668981"></a>

## UMeshVertexSculptTool::GetBaseMeshNearest

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 471 · prototype

```
UE_API bool UMeshVertexSculptTool::GetBaseMeshNearest(int32 VertexID,const FVector3d & Position,double SearchRadius,FVector3d & TargetPosOut,FVector3d & TargetNormalOut)
```

[Разбор связанной реализации](symbols-0668.md#sym-667436)

<a id="sym-668982"></a>

## UMeshVertexSculptTool::UpdateBrushPosition

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 481 · prototype

```
UE_API bool UMeshVertexSculptTool::UpdateBrushPosition(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0668.md#sym-667416)

<a id="sym-668983"></a>

## UMeshVertexSculptTool::SampleBrushAlpha

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 488 · prototype

```
UE_API double UMeshVertexSculptTool::SampleBrushAlpha(const FSculptBrushStamp & Stamp,const FVector3d & Position) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667440)

<a id="sym-668984"></a>

## UMeshVertexSculptTool::TryToInitializeSymmetry

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 495 · prototype

```
UE_API void UMeshVertexSculptTool::TryToInitializeSymmetry()
```

[Разбор связанной реализации](symbols-0668.md#sym-667441)

<a id="sym-668985"></a>

## UMeshVertexSculptTool::UndoRedo_RestoreSymmetryPossibleState

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 497 · prototype

```
UE_API void UMeshVertexSculptTool::UndoRedo_RestoreSymmetryPossibleState(bool bSetToValue)
```

[Разбор связанной реализации](symbols-0668.md#sym-667462)

<a id="sym-668986"></a>

## UMeshVertexSculptTool::BeginChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 505 · prototype

```
UE_API void UMeshVertexSculptTool::BeginChange()
```

[Разбор связанной реализации](symbols-0668.md#sym-667442)

<a id="sym-668987"></a>

## UMeshVertexSculptTool::EndChange

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 506 · prototype

```
UE_API void UMeshVertexSculptTool::EndChange()
```

[Разбор связанной реализации](symbols-0668.md#sym-667443)

<a id="sym-668988"></a>

## UMeshVertexSculptTool::ShowWorkPlane

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 512 · function

```
bool UMeshVertexSculptTool::ShowWorkPlane() const
```

AST · строки 512–512

```
512 Возвращает GizmoProperties->bShowPlane && SculptProperties->PrimaryBrushID == (int32)EMeshVertexSculptBrushType::FixedPlane
```

<a id="sym-668989"></a>

## UMeshVertexSculptTool::RealignBrush

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 516 · prototype

```
UE_API void UMeshVertexSculptTool::RealignBrush(FMeshSculptBrushOp::EStampAlignmentType AlignmentType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667405)

Комментарий исходника

```
Assumes that brush is currently aligned to hit normal
```

<a id="sym-668990"></a>

## UMeshVertexSculptTool::OnDynamicMeshComponentChanged_Internal

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/MeshVertexSculptTool.h, строка 519 · prototype

```
void UMeshVertexSculptTool::OnDynamicMeshComponentChanged_Internal(UDynamicMeshComponent * Component,const FMeshRegionChangeBase * Change,bool bRevert,bool bUpdateRender=false)
```

[Разбор связанной реализации](symbols-0668.md#sym-667448)

Комментарий исходника

```
internal implementation of OnDynamicMeshComponentChanged, exposing option to update component rendering as well
```

<a id="sym-668991"></a>

## UOffsetMeshTool::UOffsetMeshTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/OffsetMeshTool.h, строка 114 · prototype

```
UE_API UOffsetMeshTool::UOffsetMeshTool()
```

[Разбор связанной реализации](symbols-0668.md#sym-667466)

<a id="sym-668992"></a>

## UOffsetMeshTool::InitializeProperties

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/OffsetMeshTool.h, строка 116 · prototype

```
UE_API void UOffsetMeshTool::InitializeProperties()
```

[Разбор связанной реализации](symbols-0668.md#sym-667467)

<a id="sym-668993"></a>

## UOffsetMeshTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/OffsetMeshTool.h, строка 117 · prototype

```
UE_API void UOffsetMeshTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0668.md#sym-667474)

<a id="sym-668994"></a>

## UOffsetMeshTool::MakeNewOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/OffsetMeshTool.h, строка 119 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UOffsetMeshTool::MakeNewOperator()
```

Реализация для этой записи пока не установлена.

<a id="sym-668995"></a>

## UOffsetMeshTool::RequiresInitialVtxNormals

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/OffsetMeshTool.h, строка 121 · function

```
bool UOffsetMeshTool::RequiresInitialVtxNormals() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 121–121

```
121 Возвращает true
```

<a id="sym-668996"></a>

## UOffsetMeshTool::RequiresInitialBoundaryLoops

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/OffsetMeshTool.h, строка 122 · function

```
bool UOffsetMeshTool::RequiresInitialBoundaryLoops() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–122

```
122 Возвращает true
```

<a id="sym-668997"></a>

## UOffsetMeshTool::HasMeshTopologyChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/OffsetMeshTool.h, строка 123 · prototype

```
UE_API bool UOffsetMeshTool::HasMeshTopologyChanged() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667477)

<a id="sym-668998"></a>

## UOffsetMeshTool::GetToolMessageString

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/OffsetMeshTool.h, строка 125 · prototype

```
UE_API FText UOffsetMeshTool::GetToolMessageString() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667475)

<a id="sym-668999"></a>

## UOffsetMeshTool::GetAcceptTransactionName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/OffsetMeshTool.h, строка 126 · prototype

```
UE_API FText UOffsetMeshTool::GetAcceptTransactionName() const
```

[Разбор связанной реализации](symbols-0668.md#sym-667476)

<a id="sym-669000"></a>

## UOffsetMeshToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/Public/OffsetMeshTool.h, строка 153 · prototype

```
UE_API USingleTargetWithSelectionTool * UOffsetMeshToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0668.md#sym-667465)


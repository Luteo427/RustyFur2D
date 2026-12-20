# Записи 258001–259000

[По модулям](README.md) · [Предыдущий том](symbols-0258.md) · [Следующий том](symbols-0260.md)

<a id="sym-258001"></a>

## UHarvestInstancesTool::OnParametersUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 343 · function

```
void UHarvestInstancesTool::OnParametersUpdated()
```

AST · строки 343–346

```
344 Пустое тело функции.
```

<a id="sym-258002"></a>

## UHarvestInstancesTool::EmitResults

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 351 · function

```
void UHarvestInstancesTool::EmitResults()
```

AST · строки 351–501

```
353 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("HarvestInstances", "Harvest Instances"))
355 Объявляет — bool bCreateHISMs = (OutputSettings->ComponentType == EHarvestInstancesToolOutputType::HISMC);
356 Объявляет — int32 NumInstanceSets = InstanceSets.Num();
358 Объявляет — TArray<AActor*> NewActors;
362 Объявляет — auto ComputeComponentOriginFunc = [](FInstanceSet& Element) -> FVector { FVector ComponentPosition = FVector::Zero(); for (const FTransform& WorldTransform : Element.WorldInstanceTransforms) { ComponentPosition += WorldTransform.GetLocation(); } ComponentPosition /= Element.WorldInstanceTransforms.Num(); return ComponentPosition; };
373 Объявляет — auto CreateNewComponentFunc = [bCreateHISMs](FInstanceSet& Element, AActor* ParentActor, FString BaseName) -> UInstancedStaticMeshComponent* { TSubclassOf<UInstancedStaticMeshComponent> ComponentClass = (bCreateHISMs) ? UHierarchicalInstancedStaticMeshComponent::StaticClass() : UInstancedStaticMeshComponent::StaticClass(); FString Suffix = (bCreateHISMs) ? TEXT("_HISM") : TEXT("_ISM"); FName UseName = (BaseName.Len() > 0) ? FName(BaseName + Suffix) : FName(); UInstancedStaticMeshComponent* ISMComponent = NewObject<UInstancedStaticMeshComponent>(ParentActor, ComponentClass, MakeUniqueObjectName(ParentActor, ComponentClass, UseName)); ISMComponent->SetFlags(RF_Transactional); ISMComponent->bHasPerInstanceHitProxies = true; ISMComponent->SetStaticMesh(Element.StaticMesh); for (int32 j = 0; j < Element.InstanceMaterials.Num(); ++j) { ISMComponent->SetMaterial(j, Element.InstanceMaterials[j]); } return ISMComponent; };
396 Объявляет — AActor* SingleActor = nullptr;
397 Если (OutputSettings->bSingleActor || NumInstanceSets == 1)
399   Объявляет — FActorSpawnParameters SpawnInfo;
400   Записывает в SingleActor значение GetTargetWorld()->SpawnActor<AActor>(SpawnInfo)
401   Если ( SingleActor == nullptr )
403     Завершает вызов без значения
406   Объявляет — FString UseBaseName = (OutputSettings->ActorName.Len() > 0) ? OutputSettings->ActorName : TEXT("Instances");
407   Вызывает FActorLabelUtilities::SetActorLabelUnique(SingleActor, UseBaseName)
409   Вызывает NewActors.Add(SingleActor)
410   Объявляет — bool bFirst = true;
412   Цикл — for (int32 ElemIdx = 0; ElemIdx < NumInstanceSets; ++ElemIdx)
414     Объявляет — FInstanceSet& Element = InstanceSets[ElemIdx];
415     Объявляет — FString AssetBaseName = FPaths::GetBaseFilename(Element.StaticMesh->GetName());
416     Записывает в AssetBaseName значение UE::Modeling::StripGeneratedAssetSuffixFromName(AssetBaseName)
418     Объявляет — FVector ComponentPosition = ComputeComponentOriginFunc(Element);
419     Объявляет — UInstancedStaticMeshComponent* ISMComponent = CreateNewComponentFunc(Element, SingleActor, AssetBaseName);
421     Если (bFirst)
423       Вызывает SingleActor->SetRootComponent(ISMComponent)
424       Вызывает ISMComponent->OnComponentCreated()
425       Вызывает SingleActor->AddInstanceComponent(ISMComponent)
426       Вызывает SingleActor->SetActorTransform(FTransform(ComponentPosition))
428       Записывает в bFirst значение false
430     Иначе
432       Вызывает ISMComponent->OnComponentCreated()
433       Вызывает ISMComponent->SetWorldTransform(FTransform(ComponentPosition))
434       Вызывает ISMComponent->AttachToComponent(SingleActor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
435       Вызывает SingleActor->AddInstanceComponent(ISMComponent)
438     Перебор — for (FTransform WorldTransform : Element.WorldInstanceTransforms)
440       Вызывает ISMComponent->AddInstance(WorldTransform, /*bTransformInWorldSpace=*/true)
443     Вызывает ISMComponent->RegisterComponent()
446 Иначе
448   Цикл — for (int32 ElemIdx = 0; ElemIdx < NumInstanceSets; ++ElemIdx)
450     Объявляет — FInstanceSet& Element = InstanceSets[ElemIdx];
451     Объявляет — FVector ComponentPosition = ComputeComponentOriginFunc(Element);
453     Объявляет — FActorSpawnParameters SpawnInfo;
454     Объявляет — AActor* NewActor = GetTargetWorld()->SpawnActor<AActor>(SpawnInfo);
455     Если (NewActor != nullptr)
457       Объявляет — FString AssetName = FPaths::GetBaseFilename(Element.StaticMesh->GetName());
458       Объявляет — FString UseBaseName = UE::Modeling::StripGeneratedAssetSuffixFromName(AssetName);
459       Обновляет UseBaseName операцией += с TEXT("Instances")
460       Вызывает FActorLabelUtilities::SetActorLabelUnique(NewActor, UseBaseName)
462       Вызывает NewActors.Add(NewActor)
464       Объявляет — FString AssetBaseName = FPaths::GetBaseFilename(Element.StaticMesh->GetName());
465       Записывает в AssetBaseName значение UE::Modeling::StripGeneratedAssetSuffixFromName(AssetBaseName)
466       Объявляет — UInstancedStaticMeshComponent* ISMComponent = CreateNewComponentFunc(Element, NewActor, AssetBaseName);
468       Вызывает NewActor->SetRootComponent(ISMComponent)
469       Вызывает ISMComponent->OnComponentCreated()
470       Вызывает NewActor->AddInstanceComponent(ISMComponent)
472       Вызывает NewActor->SetActorTransform(FTransform(ComponentPosition))
474       Перебор — for (FTransform WorldTransform : Element.WorldInstanceTransforms)
476         Вызывает ISMComponent->AddInstance(WorldTransform, /*bTransformInWorldSpace=*/true)
479       Вызывает ISMComponent->RegisterComponent()
485 Если (OutputSettings->bCanDeleteInputs && OutputSettings->bDeleteInputs)
488   Перебор — for (AActor* Actor : SourceActors)
490     Вызывает Actor->Modify()
491     Вызывает Actor->Destroy()
495 Если (NewActors.Num() > 0)
497   Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), NewActors)
500 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-258003"></a>

## UHarvestInstancesTool::EmitResults::__anonba5314e50502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 363 · function

```
FVector UHarvestInstancesTool::EmitResults::__anonba5314e50502(FInstanceSet& Element)
```

Лямбда AST · строки 363–371

```
362 Захват лямбды — []
364 Объявляет — FVector ComponentPosition = FVector::Zero();
365 Перебор — for (const FTransform& WorldTransform : Element.WorldInstanceTransforms)
367   Обновляет ComponentPosition операцией += с WorldTransform.GetLocation()
369 Обновляет ComponentPosition операцией /= с Element.WorldInstanceTransforms.Num()
370 Возвращает ComponentPosition
```

<a id="sym-258004"></a>

## UHarvestInstancesTool::EmitResults::__anonba5314e50602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/HarvestInstancesTool.cpp, строка 374 · function

```
UInstancedStaticMeshComponent * UHarvestInstancesTool::EmitResults::__anonba5314e50602(FInstanceSet& Element, AActor* ParentActor, FString BaseName)
```

Лямбда AST · строки 374–393

```
373 Захват лямбды — [bCreateHISMs]
375 Объявляет — TSubclassOf<UInstancedStaticMeshComponent> ComponentClass = (bCreateHISMs) ? UHierarchicalInstancedStaticMeshComponent::StaticClass() : UInstancedStaticMeshComponent::StaticClass();
377 Объявляет — FString Suffix = (bCreateHISMs) ? TEXT("_HISM") : TEXT("_ISM");
379 Объявляет — FName UseName = (BaseName.Len() > 0) ? FName(BaseName + Suffix) : FName();
381 Объявляет — UInstancedStaticMeshComponent* ISMComponent = NewObject<UInstancedStaticMeshComponent>(ParentActor, ComponentClass, MakeUniqueObjectName(ParentActor, ComponentClass, UseName));
384 Вызывает ISMComponent->SetFlags(RF_Transactional)
385 Записывает в ISMComponent->bHasPerInstanceHitProxies значение true
387 Вызывает ISMComponent->SetStaticMesh(Element.StaticMesh)
388 Цикл — for (int32 j = 0; j < Element.InstanceMaterials.Num(); ++j)
390   Вызывает ISMComponent->SetMaterial(j, Element.InstanceMaterials[j])
392 Возвращает ISMComponent
```

<a id="sym-258005"></a>

## ComponentsIteration

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 44 · function

```
void ComponentsIteration(const FToolBuilderState & SceneState,IterFunc Func)
```

AST · строки 44–71

```
46 Если (SceneState.SelectedComponents.Num() > 0)
48   Перебор — for (UActorComponent* Component : SceneState.SelectedComponents)
50     Если (Func(Component) == false)
52       Завершает вызов без значения
56 Иначе
56   Если (SceneState.SelectedActors.Num() > 0)
58     Перебор — for (AActor* Actor : SceneState.SelectedActors)
60       Перебор — for (UActorComponent* Component : Actor->GetComponents())
62         Если (Func(Component) == false)
64           Завершает вызов без значения
```

<a id="sym-258006"></a>

## UISMEditorToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 74 · function

```
bool UISMEditorToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 74–87

```
76 Объявляет — bool bFoundISM = false;
77 Вызывает ComponentsIteration(SceneState, [&bFoundISM](UActorComponent* Component) { if (Cast<UInstancedStaticMeshComponent>(Component) != nullptr) { bFoundISM = true; return false; } return true; })
86 Возвращает bFoundISM
```

<a id="sym-258007"></a>

## UISMEditorToolBuilder::CanBuildTool::__anon6f92a5500102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 78 · function

```
UISMEditorToolBuilder::CanBuildTool::__anon6f92a5500102(UActorComponent* Component)
```

Лямбда AST · строки 78–85

```
77 Захват лямбды — [&bFoundISM]
79 Если (Cast<UInstancedStaticMeshComponent>(Component) != nullptr)
81   Записывает в bFoundISM значение true
82   Возвращает false
84 Возвращает true
```

<a id="sym-258008"></a>

## UISMEditorToolBuilder::BuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 89 · function

```
UInteractiveTool * UISMEditorToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 89–105

```
91 Объявляет — UISMEditorTool* NewTool = NewObject<UISMEditorTool>(SceneState.ToolManager);
93 Объявляет — TArray<UInstancedStaticMeshComponent*> Targets;
94 Вызывает ComponentsIteration(SceneState, [&Targets](UActorComponent* Component) { if (Cast<UInstancedStaticMeshComponent>(Component) != nullptr) { Targets.Add(Cast<UInstancedStaticMeshComponent>(Component)); } return true; })
103 Вызывает NewTool->SetTargets(MoveTemp(Targets))
104 Возвращает NewTool
```

<a id="sym-258009"></a>

## UISMEditorToolBuilder::BuildTool::__anon6f92a5500202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 95 · function

```
UISMEditorToolBuilder::BuildTool::__anon6f92a5500202(UActorComponent* Component)
```

Лямбда AST · строки 95–101

```
94 Захват лямбды — [&Targets]
96 Если (Cast<UInstancedStaticMeshComponent>(Component) != nullptr)
98   Вызывает Targets.Add(Cast<UInstancedStaticMeshComponent>(Component))
100 Возвращает true
```

<a id="sym-258010"></a>

## UISMEditorToolActionPropertySetBase::PostAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 109 · function

```
void UISMEditorToolActionPropertySetBase::PostAction(EISMEditorToolActions Action)
```

Передаёт управление ParentTool->RequestAction с аргументами Action. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает ParentTool->RequestAction(Action)
```

<a id="sym-258011"></a>

## UISMEditorTool::SetTargets

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 119 · function

```
void UISMEditorTool::SetTargets(TArray<UInstancedStaticMeshComponent * > Components)
```

Выполняет присваивание TargetComponents из Components. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–122

```
121 Записывает в TargetComponents значение Components
```

<a id="sym-258012"></a>

## UISMEditorTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 125 · function

```
void UISMEditorTool::Setup()
```

AST · строки 125–195

```
127 Вызывает UInteractiveTool::Setup()
129 Записывает в bMeshSceneDirty значение true
132 Записывает в RectangleMarqueeMechanic значение NewObject<URectangleMarqueeMechanic>(this)
133 Записывает в RectangleMarqueeMechanic->bUseExternalClickDragBehavior значение true
134 Вызывает RectangleMarqueeMechanic->Setup(this)
135 Вызывает RectangleMarqueeMechanic->SetIsEnabled(true)
136 Вызывает RectangleMarqueeMechanic->OnDragRectangleFinished.AddUObject(this, &UISMEditorTool::OnMarqueeRectangleFinished)
139 Записывает в ClickOrDragBehavior значение NewObject<USingleClickOrDragInputBehavior>()
140 Вызывает ClickOrDragBehavior->Initialize(this, RectangleMarqueeMechanic)
141 Вызывает ClickOrDragBehavior->Modifiers.RegisterModifier(1, FInputDeviceState::IsShiftKeyDown)
142 Вызывает ClickOrDragBehavior->Modifiers.RegisterModifier(2, FInputDeviceState::IsCtrlKeyDown)
143 Вызывает AddInputBehavior(ClickOrDragBehavior)
145 Записывает в DoubleClickBehavior значение NewObject<ULocalDoubleClickInputBehavior>()
146 Вызывает DoubleClickBehavior->SetDefaultPriority(ClickOrDragBehavior->GetPriority().MakeHigher())
147 Вызывает DoubleClickBehavior->Initialize()
150 Вызывает DoubleClickBehavior->Modifiers.RegisterModifier(-1, FInputDeviceState::IsShiftKeyDown)
151 Вызывает DoubleClickBehavior->Modifiers.RegisterModifier(-2, FInputDeviceState::IsCtrlKeyDown)
152 Записывает в DoubleClickBehavior->IsHitByClickFunc значение [this](const FInputDeviceRay& ClickPos) { return IsHitByClick(ClickPos); }
153 Записывает в DoubleClickBehavior->OnUpdateModifierStateFunc значение [this](int ModifierID, bool bIsOn) { return OnUpdateModifierState(ModifierID, bIsOn); }
154 Записывает в DoubleClickBehavior->OnClickedFunc значение [this](const FInputDeviceRay& ClickPos) { return OnDoubleClicked(ClickPos); }
155 Вызывает AddInputBehavior(DoubleClickBehavior)
157 Записывает в TransformProps значение NewObject<UISMEditorToolProperties>()
158 Вызывает AddToolPropertySource(TransformProps)
159 Вызывает TransformProps->RestoreProperties(this)
160 Вызывает TransformProps->WatchProperty(TransformProps->TransformMode, [this](EISMEditorTransformMode NewMode) { UpdateTransformMode(NewMode); })
161 Вызывает TransformProps->WatchProperty(TransformProps->bSetPivotMode, [this](bool bNewValue) { UpdateSetPivotModes(bNewValue); })
163 Вызывает UpdateTransformMode(TransformProps->TransformMode)
165 Записывает в ToolActions значение NewObject<UISMEditorToolActionPropertySet>()
166 Вызывает ToolActions->Initialize(this)
167 Вызывает AddToolPropertySource(ToolActions)
169 Записывает в ExtractActions значение NewObject<UISMEditorToolExtractPropertySet>()
170 Вызывает ExtractActions->Initialize(this)
171 Вызывает AddToolPropertySource(ExtractActions)
173 Объявляет — TArray<AActor*> UniqueActors;
174 Перебор — for (UInstancedStaticMeshComponent* Component : TargetComponents)
176   Вызывает UniqueActors.AddUnique(Component->GetOwner())
178 Если (UniqueActors.Num() == 1)
180   Записывает в ReplaceAction значение NewObject<UISMEditorToolReplacePropertySet>()
181   Вызывает ReplaceAction->Initialize(this)
182   Вызывает AddToolPropertySource(ReplaceAction)
185 Записывает в PreviewGeometry значение NewObject<UPreviewGeometry>(this)
186 Вызывает PreviewGeometry->CreateInWorld(TargetComponents[0]->GetWorld(), FTransform::Identity)
188 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Edit ISMs"))
189 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartISMEditorTool", "Edit the selected ISMs"), EToolMessageLevel::UserNotification)
194 Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserError)
```

<a id="sym-258013"></a>

## UISMEditorTool::Setup::__anon6f92a5500302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 152 · function

```
UISMEditorTool::Setup::__anon6f92a5500302(const FInputDeviceRay& ClickPos)
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — [this]
152 Возвращает IsHitByClick(ClickPos)
```

<a id="sym-258014"></a>

## UISMEditorTool::Setup::__anon6f92a5500402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 153 · function

```
UISMEditorTool::Setup::__anon6f92a5500402(int ModifierID, bool bIsOn)
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — [this]
153 Возвращает OnUpdateModifierState(ModifierID, bIsOn)
```

<a id="sym-258015"></a>

## UISMEditorTool::Setup::__anon6f92a5500502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 154 · function

```
UISMEditorTool::Setup::__anon6f92a5500502(const FInputDeviceRay& ClickPos)
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — [this]
154 Возвращает OnDoubleClicked(ClickPos)
```

<a id="sym-258016"></a>

## UISMEditorTool::Setup::__anon6f92a5500602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 160 · function

```
UISMEditorTool::Setup::__anon6f92a5500602(EISMEditorTransformMode NewMode)
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — [this]
160 Вызывает UpdateTransformMode(NewMode)
```

<a id="sym-258017"></a>

## UISMEditorTool::Setup::__anon6f92a5500702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 161 · function

```
UISMEditorTool::Setup::__anon6f92a5500702(bool bNewValue)
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — [this]
161 Вызывает UpdateSetPivotModes(bNewValue)
```

<a id="sym-258018"></a>

## UISMEditorTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 198 · function

```
void UISMEditorTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 198–213

```
200 Вызывает TransformProps->SaveProperties(this)
202 Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyAllGizmosByOwner(this)
204 Если (PreviewGeometry)
206   Вызывает PreviewGeometry->Disconnect()
207   Записывает в PreviewGeometry значение nullptr
212 Вызывает MeshScene.Reset()
```

<a id="sym-258019"></a>

## UISMEditorTool::OnUpdateModifierState

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 216 · function

```
void UISMEditorTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 216–226

```
218 Если (ModifierID == 1)
220   Записывает в bShiftModifier значение bIsOn
222 Если (ModifierID == 2)
224   Записывает в bCtrlModifier значение bIsOn
```

<a id="sym-258020"></a>

## UISMEditorTool::OnMarqueeRectangleFinished

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 230 · function

```
void UISMEditorTool::OnMarqueeRectangleFinished(const FCameraRectangle & Rectangle,bool bCancelled)
```

AST · строки 230–291

```
232 Объявляет — using namespace UE::Geometry;
234 Если (!bCancelled)
236   Объявляет — TArray<const FActorChildMesh*> HitMeshes;
237   Объявляет — FCriticalSection HitMeshLock;
239   Вызывает MeshScene->ParallelMeshVertexEnumeration( [&](int32 NumMeshes) { return true; }, [&](int32 MeshIndex, AActor* SourceActor, const FActorChildMesh* ChildMeshInfo, const FAxisAlignedBox3d& WorldBounds) { return true; }, [&](int32 MeshIndex, AActor* SourceActor, const FActorChildMesh* ChildMeshInfo, const FVector3d& WorldPos) { if ( Rectangle.IsProjectedPointInRectangle( (FVector)WorldPos ) ) { HitMeshLock.Lock(); HitMeshes.Add(ChildMeshInfo); HitMeshLock.Unlock(); return false; } return true; })
254   Объявляет — TArray<FSelectedInstance> NewSelection;
255   Если (ModifyingSelection())
257     Записывает в NewSelection значение CurrentSelection
260   Перебор — for (const FActorChildMesh* HitMesh : HitMeshes)
262     Объявляет — FSelectedInstance NewItem{ (UInstancedStaticMeshComponent*)HitMesh->SourceComponent, HitMesh->ComponentIndex, HitMesh->MeshSpatial->GetWorldBounds( [&](const FVector3d& P) { return HitMesh->WorldTransform.TransformPosition(P); }) };
269     Если (ShouldSubtractSelection())
271       Вызывает NewSelection.RemoveSwap(NewItem)
273     Иначе
273       Если (ShouldToggleSelection())
275         Если (NewSelection.RemoveSwap(NewItem) == 0)
277           Вызывает NewSelection.Add(NewItem)
280       Иначе
282         Вызывает NewSelection.AddUnique(NewItem)
286   Если (NewSelection != CurrentSelection)
288     Вызывает UpdateSelectionInternal(NewSelection, true)
```

<a id="sym-258021"></a>

## UISMEditorTool::OnMarqueeRectangleFinished::__anon6f92a5500802

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 240 · function

```
UISMEditorTool::OnMarqueeRectangleFinished::__anon6f92a5500802(int32 NumMeshes)
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — [&]
240 Возвращает true
```

<a id="sym-258022"></a>

## UISMEditorTool::OnMarqueeRectangleFinished::__anon6f92a5500902

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 241 · function

```
UISMEditorTool::OnMarqueeRectangleFinished::__anon6f92a5500902(int32 MeshIndex, AActor* SourceActor, const FActorChildMesh* ChildMeshInfo, const FAxisAlignedBox3d& WorldBounds)
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — [&]
241 Возвращает true
```

<a id="sym-258023"></a>

## UISMEditorTool::OnMarqueeRectangleFinished::__anon6f92a5500a02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 243 · function

```
UISMEditorTool::OnMarqueeRectangleFinished::__anon6f92a5500a02(int32 MeshIndex, AActor* SourceActor, const FActorChildMesh* ChildMeshInfo, const FVector3d& WorldPos)
```

Лямбда AST · строки 243–252

```
242 Захват лямбды — [&]
244 Если ( Rectangle.IsProjectedPointInRectangle( (FVector)WorldPos ) )
246   Вызывает HitMeshLock.Lock()
247   Вызывает HitMeshes.Add(ChildMeshInfo)
248   Вызывает HitMeshLock.Unlock()
249   Возвращает false
251 Возвращает true
```

<a id="sym-258024"></a>

## UISMEditorTool::OnMarqueeRectangleFinished::__anon6f92a5500b02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 266 · function

```
UISMEditorTool::OnMarqueeRectangleFinished::__anon6f92a5500b02()
```

Лямбда AST · строки 266–266

```
266 Захват лямбды — [&]
266 Возвращает HitMesh->WorldTransform.TransformPosition(P)
```

<a id="sym-258025"></a>

## UISMEditorTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 294 · function

```
void UISMEditorTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 294–331

```
296 Если (bInActiveDrag && TransformProps->bHideWhenDragging)
298   Завершает вызов без значения
301 Если (RectangleMarqueeMechanic)
303   Вызывает RectangleMarqueeMechanic->Render(RenderAPI)
306 Объявляет — FToolDataVisualizer LineRenderer;
307 Вызывает LineRenderer.BeginFrame(RenderAPI)
318 Если (TransformProps->bShowSelected)
320   Вызывает LineRenderer.SetLineParameters(FLinearColor(0.95f, 0.05f, 0.05f), 4.0)
321   Перебор — for (FSelectedInstance Instance : CurrentSelection)
323     Если (Instance.Component->IsValidInstance(Instance.Index))
325       Вызывает LineRenderer.DrawWireBox((FBox)Instance.WorldBounds)
330 Вызывает LineRenderer.EndFrame()
```

<a id="sym-258026"></a>

## UISMEditorTool::DrawHUD

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 335 · function

```
void UISMEditorTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 335–341

```
337 Если (RectangleMarqueeMechanic)
339   Вызывает RectangleMarqueeMechanic->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-258027"></a>

## UISMEditorTool::UpdatePreviewGeometry

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 345 · function

```
void UISMEditorTool::UpdatePreviewGeometry()
```

AST · строки 345–384

```
347 Объявляет — FColor LinesColor(50, 225, 50);
348 Объявляет — static constexpr int BoxFaces[6][4] = { { 0, 1, 2, 3 }, // back, -z { 5, 4, 7, 6 }, // front, +z { 4, 0, 3, 7 }, // left, -x { 1, 5, 6, 2 }, // right, +x, { 4, 5, 1, 0 }, // bottom, -y { 3, 2, 6, 7 } // top, +y };
358 Вызывает PreviewGeometry->CreateOrUpdateLineSet(TEXT("SelectableBoxes"), AllMeshBoundingBoxes.Num(), [&](int32 Index, TArray<FRenderableLine>& LinesOut) { FBox Box = (FBox)AllMeshBoundingBoxes[Index]; FVector Corners[8] = { Box.Min, FVector(Box.Max.X, Box.Min.Y, Box.Min.Z), FVector(Box.Max.X, Box.Max.Y, Box.Min.Z), FVector(Box.Min.X, Box.Max.Y, Box.Min.Z), FVector(Box.Min.X, Box.Min.Y, Box.Max.Z), FVector(Box.Max.X, Box.Min.Y, Box.Max.Z), Box.Max, FVector(Box.Min.X, Box.Max.Y, Box.Max.Z) }; for (int FaceIdx = 0; FaceIdx < 6; FaceIdx++) { for (int Last = 3, Cur = 0; Cur < 4; Last = Cur++) { LinesOut.Add(FRenderableLine(Corners[BoxFaces[FaceIdx][Last]], Corners[BoxFaces[FaceIdx][Cur]], LinesColor, 2.0, 0.0)); } } }, 12)
```

<a id="sym-258028"></a>

## UISMEditorTool::UpdatePreviewGeometry::__anon6f92a5500c02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 360 · function

```
UISMEditorTool::UpdatePreviewGeometry::__anon6f92a5500c02(int32 Index, TArray<FRenderableLine>& LinesOut)
```

Лямбда AST · строки 360–382

```
359 Захват лямбды — [&]
361 Объявляет — FBox Box = (FBox)AllMeshBoundingBoxes[Index];
362 Объявляет — FVector Corners[8] = { Box.Min, FVector(Box.Max.X, Box.Min.Y, Box.Min.Z), FVector(Box.Max.X, Box.Max.Y, Box.Min.Z), FVector(Box.Min.X, Box.Max.Y, Box.Min.Z), FVector(Box.Min.X, Box.Min.Y, Box.Max.Z), FVector(Box.Max.X, Box.Min.Y, Box.Max.Z), Box.Max, FVector(Box.Min.X, Box.Max.Y, Box.Max.Z) };
373 Цикл — for (int FaceIdx = 0; FaceIdx < 6; FaceIdx++)
375   Цикл — for (int Last = 3, Cur = 0; Cur < 4; Last = Cur++)
377     Вызывает LinesOut.Add(FRenderableLine(Corners[BoxFaces[FaceIdx][Last]], Corners[BoxFaces[FaceIdx][Cur]], LinesColor, 2.0, 0.0))
```

<a id="sym-258029"></a>

## UISMEditorTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 387 · function

```
void UISMEditorTool::OnTick(float DeltaTime)
```

AST · строки 387–441

```
389 Если (PendingAction != EISMEditorToolActions::NoAction)
392   Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserError)
394   Выбор ветви — switch (PendingAction)
396     Ветка EISMEditorToolActions::ClearSelection
397       Вызывает OnClearSelection()
398       Выходит из ближайшего цикла или switch — break;
399     Ветка EISMEditorToolActions::Delete
400       Вызывает OnDeleteSelection()
401       Выходит из ближайшего цикла или switch — break;
402     Ветка EISMEditorToolActions::Duplicate
403       Вызывает OnDuplicateSelection()
404       Выходит из ближайшего цикла или switch — break;
405     Ветка EISMEditorToolActions::DuplicateToNew
406       Вызывает OnDuplicateToNew()
407       Выходит из ближайшего цикла или switch — break;
408     Ветка EISMEditorToolActions::ExtractToNew
409       Вызывает OnExtractToNew()
410       Выходит из ближайшего цикла или switch — break;
411     Ветка EISMEditorToolActions::Replace
412       Вызывает OnReplaceSelection()
413       Выходит из ближайшего цикла или switch — break;
414     Ветка EISMEditorToolActions::ExpandAll
415       Вызывает OnExpandAllSelection()
416       Выходит из ближайшего цикла или switch — break;
417     Ветка EISMEditorToolActions::ExpandLast
418       Вызывает OnExpandLastSelection()
419       Выходит из ближайшего цикла или switch — break;
420     Ветка EISMEditorToolActions::ContractLast
421       Вызывает OnContractLastSelection()
422       Выходит из ближайшего цикла или switch — break;
424   Записывает в PendingAction значение EISMEditorToolActions::NoAction
427 Если (bMeshSceneDirty)
429   Вызывает RebuildMeshScene()
430   Записывает в bMeshSceneDirty значение false
433   Вызывает OnSelectionUpdated()
436 Если (PreviewGeometry != nullptr)
438   Вызывает PreviewGeometry->SetLineSetVisibility(TEXT("SelectableBoxes"), TransformProps->bShowSelectable && !(bInActiveDrag && TransformProps->bHideWhenDragging))
```

<a id="sym-258030"></a>

## UISMEditorTool::UpdateSetPivotModes

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 444 · function

```
void UISMEditorTool::UpdateSetPivotModes(bool bEnableSetPivot)
```

AST · строки 444–450

```
446 Перебор — for (FISMEditorTarget& Target : ActiveGizmos)
448   Записывает в Target.TransformProxy->bSetPivotMode значение bEnableSetPivot
```

<a id="sym-258031"></a>

## UISMEditorTool::RegisterActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 454 · function

```
void UISMEditorTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 454–470

```
456 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 1, TEXT("ToggleSetPivot"), LOCTEXT("TransformToggleSetPivot", "Toggle Set Pivot"), LOCTEXT("TransformToggleSetPivotTooltip", "Toggle Set Pivot on and off"), EModifierKey::None, EKeys::S, [this]() { this->TransformProps->bSetPivotMode = !this->TransformProps->bSetPivotMode; })
463 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 3, TEXT("CycleTransformMode"), LOCTEXT("TransformCycleTransformMode", "Next Transform Mode"), LOCTEXT("TransformCycleTransformModeTooltip", "Cycle through available Transform Modes"), EModifierKey::None, EKeys::A, [this]() { this->TransformProps->TransformMode = (EISMEditorTransformMode)(((uint8)TransformProps->TransformMode+1) % (uint8)EISMEditorTransformMode::LastValue); })
```

<a id="sym-258032"></a>

## UISMEditorTool::RegisterActions::__anon6f92a5500d02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 461 · function

```
UISMEditorTool::RegisterActions::__anon6f92a5500d02()
```

Лямбда AST · строки 461–461

```
461 Захват лямбды — [this]
461 Записывает в this->TransformProps->bSetPivotMode значение !this->TransformProps->bSetPivotMode
```

<a id="sym-258033"></a>

## UISMEditorTool::RegisterActions::__anon6f92a5500e02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 468 · function

```
UISMEditorTool::RegisterActions::__anon6f92a5500e02()
```

Лямбда AST · строки 468–468

```
468 Захват лямбды — [this]
468 Записывает в this->TransformProps->TransformMode значение (EISMEditorTransformMode)(((uint8)TransformProps->TransformMode+1) % (uint8)EISMEditorTransformMode::LastValue)
```

<a id="sym-258034"></a>

## UISMEditorTool::IsHitByClick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 476 · function

```
FInputRayHit UISMEditorTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 476–493

```
478 Объявляет — using namespace UE::Geometry;
480 Если (CurrentSelection.Num() > 0)
482   Возвращает FInputRayHit(0)
484 Иначе
486   Объявляет — FMeshSceneRayHit HitResult;
487   Если (MeshScene->FindNearestRayIntersection(ClickPos.WorldRay, HitResult))
489     Возвращает FInputRayHit(HitResult.RayDistance)
491   Возвращает FInputRayHit()
```

<a id="sym-258035"></a>

## UISMEditorTool::OnClicked

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 496 · function

```
void UISMEditorTool::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 496–540

```
498 Объявляет — using namespace UE::Geometry;
500 Объявляет — TArray<FSelectedInstance> NewSelection;
502 Объявляет — FMeshSceneRayHit HitResult;
503 Если (MeshScene->FindNearestRayIntersection(ClickPos.WorldRay, HitResult))
505   Вызывает UE_LOGF(LogTemp, Warning, "Hit Component %ls, Element Index %d, Triangle %d", *HitResult.HitComponent->GetName(), HitResult.HitComponentElementIndex, HitResult.HitMeshTriIndex)
508   Объявляет — FSelectedInstance NewItem{ (UInstancedStaticMeshComponent*)HitResult.HitComponent, HitResult.HitComponentElementIndex, HitResult.HitMeshSpatialWrapper->GetWorldBounds( [&](const FVector3d& P) { return HitResult.LocalToWorld.TransformPosition(P); }) };
515   Если (ModifyingSelection())
517     Записывает в NewSelection значение CurrentSelection
519   Если (ShouldSubtractSelection())
521     Вызывает NewSelection.RemoveSwap(NewItem)
523   Иначе
523     Если (ShouldToggleSelection())
525       Если (NewSelection.RemoveSwap(NewItem) == 0)
527         Вызывает NewSelection.Add(NewItem)
530     Иначе
532       Вызывает NewSelection.AddUnique(NewItem)
536 Если (NewSelection != CurrentSelection)
538   Вызывает UpdateSelectionInternal(NewSelection, true)
```

<a id="sym-258036"></a>

## UISMEditorTool::OnClicked::__anon6f92a5500f02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 512 · function

```
UISMEditorTool::OnClicked::__anon6f92a5500f02()
```

Лямбда AST · строки 512–512

```
512 Захват лямбды — [&]
512 Возвращает HitResult.LocalToWorld.TransformPosition(P)
```

<a id="sym-258037"></a>

## UISMEditorTool::OnDoubleClicked

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 542 · function

```
void UISMEditorTool::OnDoubleClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 542–595

```
546 Объявляет — using namespace UE::Geometry;
548 Объявляет — FText TransactionLabel = LOCTEXT("ExpandByDoubleClick", "Expand Selection By Double Click");
549 Объявляет — TArray<FSelectedInstance> NewSelection;
551 Объявляет — FMeshSceneRayHit HitResult;
552 Если (MeshScene->FindNearestRayIntersection(ClickPos.WorldRay, HitResult))
554   Объявляет — FSelectedInstance NewItem{ (UInstancedStaticMeshComponent*)HitResult.HitComponent, HitResult.HitComponentElementIndex, HitResult.HitMeshSpatialWrapper->GetWorldBounds( [&](const FVector3d& P) { return HitResult.LocalToWorld.TransformPosition(P); }) };
561   Если (ModifyingSelection())
563     Записывает в NewSelection значение CurrentSelection
566   Если (ShouldSubtractSelection())
568     Записывает в TransactionLabel значение LOCTEXT("ContractByDoubleClick", "Contract Selection By Double Click")
569     Вызывает ContractSelectionBy(NewItem, NewSelection)
571   Иначе
571     Если (ShouldToggleSelection())
573       Записывает в TransactionLabel значение LOCTEXT("ToggleByDoubleClick", "Toggle Selection By Double Click")
574       Вызывает ToggleSelectionBy(NewItem, NewSelection)
580       Если (NewSelection.Remove(NewItem) == 0)
582         Вызывает NewSelection.AddUnique(NewItem)
585     Иначе
587       Вызывает ExpandSelectionBy(NewItem, NewSelection)
591 Если (NewSelection != CurrentSelection)
593   Вызывает UpdateSelectionInternal(NewSelection, true, TransactionLabel)
```

<a id="sym-258038"></a>

## UISMEditorTool::OnDoubleClicked::__anon6f92a5501002

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 558 · function

```
UISMEditorTool::OnDoubleClicked::__anon6f92a5501002()
```

Лямбда AST · строки 558–558

```
558 Захват лямбды — [&]
558 Возвращает HitResult.LocalToWorld.TransformPosition(P)
```

<a id="sym-258039"></a>

## UISMEditorTool::OnSelectionUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 597 · function

```
void UISMEditorTool::OnSelectionUpdated()
```

AST · строки 597–614

```
599 Объявляет — TArray<FString> SelectionStrings;
600 Перебор — for (FSelectedInstance& SelectedItem : CurrentSelection)
602   Если (TargetComponents.Num() > 1)
604     Вызывает SelectionStrings.Add(FString::Printf(TEXT("%s : %d"), *SelectedItem.Component->GetName(), SelectedItem.Index))
606   Иначе
608     Вызывает SelectionStrings.Add(FString::Printf(TEXT("%d"), SelectedItem.Index))
611 Записывает в TransformProps->SelectedInstances значение SelectionStrings
613 Вызывает UpdateTransformMode(TransformProps->TransformMode)
```

<a id="sym-258040"></a>

## UISMEditorTool::UpdateTransformMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 618 · function

```
void UISMEditorTool::UpdateTransformMode(EISMEditorTransformMode NewMode)
```

AST · строки 618–644

```
620 Вызывает ResetActiveGizmos()
622 Если (CurrentSelection.Num() == 0)
624   Завершает вызов без значения
627 Выбор ветви — switch (NewMode)
629   Ветка default
630   Ветка EISMEditorTransformMode::SharedGizmo
631     Вызывает SetActiveGizmos_Single(false)
632     Выходит из ближайшего цикла или switch — break;
634   Ветка EISMEditorTransformMode::SharedGizmoLocal
635     Вызывает SetActiveGizmos_Single(true)
636     Выходит из ближайшего цикла или switch — break;
638   Ветка EISMEditorTransformMode::PerObjectGizmo
639     Вызывает SetActiveGizmos_PerObject()
640     Выходит из ближайшего цикла или switch — break;
643 Записывает в CurTransformMode значение NewMode
```

<a id="sym-258041"></a>

## UE::Local::AddInstancedComponentInstance

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 651 · function

```
void UE::Local::AddInstancedComponentInstance(UInstancedStaticMeshComponent * ISMC,int32 Index,UTransformProxy * TransformProxy,bool bModifyOnTransform)
```

AST · строки 651–664

```
653 Вызывает TransformProxy->AddComponentCustom(ISMC, [ISMC, Index]() { FTransform Tmp; ISMC->GetInstanceTransform(Index, Tmp, true); return Tmp; }, [ISMC, Index](const FTransform& NewTransform) { ISMC->UpdateInstanceTransform(Index, NewTransform, true, true, true); }, Index, bModifyOnTransform )
```

<a id="sym-258042"></a>

## UE::Local::AddInstancedComponentInstance::__anon6f92a5501102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 654 · function

```
UE::Local::AddInstancedComponentInstance::__anon6f92a5501102()
```

Лямбда AST · строки 654–658

```
654 Захват лямбды — [ISMC, Index]
655 Объявляет — FTransform Tmp;
656 Вызывает ISMC->GetInstanceTransform(Index, Tmp, true)
657 Возвращает Tmp
```

<a id="sym-258043"></a>

## UE::Local::AddInstancedComponentInstance::__anon6f92a5501202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 659 · function

```
UE::Local::AddInstancedComponentInstance::__anon6f92a5501202(const FTransform& NewTransform)
```

Лямбда AST · строки 659–661

```
659 Захват лямбды — [ISMC, Index]
660 Вызывает ISMC->UpdateInstanceTransform(Index, NewTransform, true, true, true)
```

<a id="sym-258044"></a>

## UISMEditorTool::SetActiveGizmos_Single

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 671 · function

```
void UISMEditorTool::SetActiveGizmos_Single(bool bLocalRotations)
```

AST · строки 671–699

```
673 Вызывает check(ActiveGizmos.Num() == 0)
675 Объявляет — FISMEditorTarget Transformable;
676 Записывает в Transformable.TransformProxy значение NewObject<UTransformProxy>(this)
677 Записывает в Transformable.TransformProxy->bSetPivotMode значение TransformProps ? TransformProps->bSetPivotMode : false
678 Записывает в Transformable.TransformProxy->bRotatePerObject значение bLocalRotations
679 Вызывает Transformable.TransformProxy->OnBeginTransformEdit.AddLambda([this](UTransformProxy*) { bInActiveDrag = true; })
680 Вызывает Transformable.TransformProxy->OnEndTransformEdit.AddLambda([this](UTransformProxy*) { OnTransformCompleted(); bInActiveDrag = false; })
681 Вызывает Transformable.TransformProxy->OnTransformChangedUndoRedo.AddLambda([this](UTransformProxy*, FTransform) { OnTransformCompleted(); })
683 Перебор — for (FSelectedInstance Instance : CurrentSelection)
685   Если (Instance.Component->IsValidInstance(Instance.Index))
687     Вызывает UE::Local::AddInstancedComponentInstance(Instance.Component, Instance.Index, Transformable.TransformProxy, true)
692 Объявляет — bool bCanNonUniformScale = TargetComponents.Num() == 1 || bLocalRotations;
693 Объявляет — ETransformGizmoSubElements GizmoElements = (bCanNonUniformScale) ? ETransformGizmoSubElements::FullTranslateRotateScale : ETransformGizmoSubElements::TranslateRotateUniformScale;
695 Записывает в Transformable.TransformGizmo значение UE::TransformGizmoUtil::CreateCustomRepositionableTransformGizmo(GetToolManager(), GizmoElements, this)
696 Вызывает Transformable.TransformGizmo->SetActiveTarget(Transformable.TransformProxy, GetToolManager())
698 Вызывает ActiveGizmos.Add(Transformable)
```

<a id="sym-258045"></a>

## UISMEditorTool::SetActiveGizmos_Single::__anon6f92a5501302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 679 · function

```
UISMEditorTool::SetActiveGizmos_Single::__anon6f92a5501302(UTransformProxy*)
```

Лямбда AST · строки 679–679

```
679 Захват лямбды — [this]
679 Записывает в bInActiveDrag значение true
```

<a id="sym-258046"></a>

## UISMEditorTool::SetActiveGizmos_Single::__anon6f92a5501402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 680 · function

```
UISMEditorTool::SetActiveGizmos_Single::__anon6f92a5501402(UTransformProxy*)
```

Лямбда AST · строки 680–680

```
680 Захват лямбды — [this]
680 Вызывает OnTransformCompleted()
680 Записывает в bInActiveDrag значение false
```

<a id="sym-258047"></a>

## UISMEditorTool::SetActiveGizmos_Single::__anon6f92a5501502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 681 · function

```
UISMEditorTool::SetActiveGizmos_Single::__anon6f92a5501502(UTransformProxy*, FTransform)
```

Лямбда AST · строки 681–681

```
681 Захват лямбды — [this]
681 Вызывает OnTransformCompleted()
```

<a id="sym-258048"></a>

## UISMEditorTool::SetActiveGizmos_PerObject

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 701 · function

```
void UISMEditorTool::SetActiveGizmos_PerObject()
```

AST · строки 701–725

```
703 Вызывает check(ActiveGizmos.Num() == 0)
705 Перебор — for (FSelectedInstance Instance : CurrentSelection)
707   Если (Instance.Component->IsValidInstance(Instance.Index))
709     Объявляет — FISMEditorTarget Transformable;
710     Записывает в Transformable.TransformProxy значение NewObject<UTransformProxy>(this)
711     Записывает в Transformable.TransformProxy->bSetPivotMode значение TransformProps ? TransformProps->bSetPivotMode : false
712     Вызывает Transformable.TransformProxy->OnBeginTransformEdit.AddLambda([this](UTransformProxy*) { bInActiveDrag = true; })
713     Вызывает Transformable.TransformProxy->OnEndTransformEdit.AddLambda([this](UTransformProxy*) { OnTransformCompleted(); bInActiveDrag = false; })
714     Вызывает Transformable.TransformProxy->OnTransformChangedUndoRedo.AddLambda([this](UTransformProxy*, FTransform) { OnTransformCompleted(); })
716     Вызывает UE::Local::AddInstancedComponentInstance(Instance.Component, Instance.Index, Transformable.TransformProxy, true)
718     Объявляет — ETransformGizmoSubElements GizmoElements = ETransformGizmoSubElements::FullTranslateRotateScale;
719     Записывает в Transformable.TransformGizmo значение UE::TransformGizmoUtil::CreateCustomRepositionableTransformGizmo(GetToolManager(), GizmoElements, this)
720     Вызывает Transformable.TransformGizmo->SetActiveTarget(Transformable.TransformProxy, GetToolManager())
722     Вызывает ActiveGizmos.Add(Transformable)
```

<a id="sym-258049"></a>

## UISMEditorTool::SetActiveGizmos_PerObject::__anon6f92a5501602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 712 · function

```
UISMEditorTool::SetActiveGizmos_PerObject::__anon6f92a5501602(UTransformProxy*)
```

Лямбда AST · строки 712–712

```
712 Захват лямбды — [this]
712 Записывает в bInActiveDrag значение true
```

<a id="sym-258050"></a>

## UISMEditorTool::SetActiveGizmos_PerObject::__anon6f92a5501702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 713 · function

```
UISMEditorTool::SetActiveGizmos_PerObject::__anon6f92a5501702(UTransformProxy*)
```

Лямбда AST · строки 713–713

```
713 Захват лямбды — [this]
713 Вызывает OnTransformCompleted()
713 Записывает в bInActiveDrag значение false
```

<a id="sym-258051"></a>

## UISMEditorTool::SetActiveGizmos_PerObject::__anon6f92a5501802

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 714 · function

```
UISMEditorTool::SetActiveGizmos_PerObject::__anon6f92a5501802(UTransformProxy*, FTransform)
```

Лямбда AST · строки 714–714

```
714 Захват лямбды — [this]
714 Вызывает OnTransformCompleted()
```

<a id="sym-258052"></a>

## UISMEditorTool::ResetActiveGizmos

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 729 · function

```
void UISMEditorTool::ResetActiveGizmos()
```

AST · строки 729–733

```
731 Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyAllGizmosByOwner(this)
732 Вызывает ActiveGizmos.Reset()
```

<a id="sym-258053"></a>

## UISMEditorTool::RequestAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 736 · function

```
void UISMEditorTool::RequestAction(EISMEditorToolActions ActionType)
```

Выполняет присваивание PendingAction из ActionType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 736–739

```
738 Записывает в PendingAction значение ActionType
```

<a id="sym-258054"></a>

## UISMEditorTool::OnClearSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 742 · function

```
void UISMEditorTool::OnClearSelection()
```

AST · строки 742–745

```
744 Вызывает UpdateSelectionInternal(TArray<FSelectedInstance>(), true)
```

<a id="sym-258055"></a>

## UISMEditorTool::OnDeleteSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 747 · function

```
void UISMEditorTool::OnDeleteSelection()
```

AST · строки 747–780

```
749 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("DeleteSelected", "Delete Selected"))
751 Объявляет — TArray<UInstancedStaticMeshComponent*> UniqueInstances;
752 Перебор — for (FSelectedInstance Instance : CurrentSelection)
754   Если (Instance.Component->IsValidInstance(Instance.Index))
756     Вызывает UniqueInstances.AddUnique(Instance.Component)
760 Перебор — for (UInstancedStaticMeshComponent* DeleteFromComponent : UniqueInstances)
762   Объявляет — TArray<int32> InstanceList;
763   Перебор — for (FSelectedInstance Instance : CurrentSelection)
765     Если (Instance.Component == DeleteFromComponent && Instance.Component->IsValidInstance(Instance.Index))
767       Вызывает InstanceList.Add(Instance.Index)
771   Вызывает DeleteFromComponent->Modify()
772   Вызывает DeleteFromComponent->RemoveInstances(InstanceList)
775 Записывает в bMeshSceneDirty значение true
776 Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FISMEditorSceneChange>(), LOCTEXT("SceneChange", "Scene Update"))
777 Вызывает UpdateSelectionInternal(TArray<FSelectedInstance>(), true)
779 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-258056"></a>

## UISMEditorTool::OnDuplicateSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 783 · function

```
void UISMEditorTool::OnDuplicateSelection()
```

AST · строки 783–824

```
785 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("DuplicateSelected", "Duplicate Selected"))
787 Объявляет — TArray<FSelectedInstance> NewSelection;
788 Перебор — for (FSelectedInstance Instance : CurrentSelection)
790   Если (Instance.Component->IsValidInstance(Instance.Index))
792     Объявляет — FTransform CurInstanceTransform;
793     Вызывает Instance.Component->GetInstanceTransform(Instance.Index, CurInstanceTransform, true)
795     Вызывает Instance.Component->Modify()
796     Объявляет — int32 NewIndex = Instance.Component->AddInstance(CurInstanceTransform, true);
799     Объявляет — int32 NumCustomDataFloats = Instance.Component->NumCustomDataFloats;
800     Если (NumCustomDataFloats > 0)
802       Объявляет — const TArray<float>& CurCustomData = Instance.Component->PerInstanceSMCustomData;
803       Объявляет — int32 BaseIndex = Instance.Index * NumCustomDataFloats;
804       Если (CurCustomData.Num() >= (BaseIndex + NumCustomDataFloats))
806         Объявляет — TArray<float> NewCustomData;
807         Цикл — for (int32 k = 0; k < NumCustomDataFloats; ++k)
809           Вызывает NewCustomData.Add(CurCustomData[BaseIndex + k])
811         Вызывает Instance.Component->SetCustomData(NewIndex, NewCustomData)
815     Вызывает NewSelection.Add(FSelectedInstance{ Instance.Component, NewIndex, Instance.WorldBounds })
819 Записывает в bMeshSceneDirty значение true
820 Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FISMEditorSceneChange>(), LOCTEXT("SceneChange", "Scene Update"))
821 Вызывает UpdateSelectionInternal(NewSelection, true)
823 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-258057"></a>

## UISMEditorTool::OnDuplicateToNew

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 826 · function

```
void UISMEditorTool::OnDuplicateToNew()
```

Передаёт управление DuplicateToNew с аргументами /*bDeleteFromCurrent =*/ false. Сам вызов записан как отдельная инструкция.

AST · строки 826–829

```
828 Вызывает DuplicateToNew(/*bDeleteFromCurrent =*/ false)
```

<a id="sym-258058"></a>

## UISMEditorTool::DuplicateToNew

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 831 · function

```
void UISMEditorTool::DuplicateToNew(bool bDeleteFromCurrent)
```

AST с фрагментами · строки 831–981

```
833 Если (CurrentSelection.Num() == 0)
835   Вызывает GetToolManager()->DisplayMessage(ISMEditorToolsLocals::NoSelectionError, EToolMessageLevel::UserError)
836   Завершает вызов без значения
840 Объявляет — TArray<TArray<int32>> SelectionIndexBuckets;
841 Если (TargetComponents.Num() == 1)
843   Вызывает SelectionIndexBuckets.Emplace()
844   Цикл — for (int32 Index = 0; Index < CurrentSelection.Num(); ++Index)
846     Вызывает SelectionIndexBuckets[0].Add(Index)
849 Иначе
851   Объявляет — TMap<UInstancedStaticMeshComponent*, int32> ComponentToBucket;
852   Цикл — for (int32 SelectionIndex = 0; SelectionIndex < CurrentSelection.Num(); ++SelectionIndex)
854     Объявляет — FSelectedInstance& Instance = CurrentSelection[SelectionIndex];
855     Если (!ensure(Instance.Component))
857       Переходит к следующей итерации — continue;
860     Объявляет — int32 InstanceBucketIndex = INDEX_NONE;
861     Если (int32* KnownBucket = ComponentToBucket.Find(Instance.Component))
863       Записывает в InstanceBucketIndex значение *KnownBucket
865     Иначе
867       Объявляет — TArray<UMaterialInterface*> Materials = Instance.Component->GetMaterials();
868       Цикл — for (int32 BucketIndex = 0; BucketIndex < SelectionIndexBuckets.Num(); ++BucketIndex)
870         Объявляет — const FSelectedInstance& RepresentativeItem = CurrentSelection[SelectionIndexBuckets[BucketIndex][0]];
871         Если (Instance.Component->GetStaticMesh() == RepresentativeItem.Component->GetStaticMesh() && RepresentativeItem.Component->GetMaterials() == Materials)
874           Записывает в InstanceBucketIndex значение BucketIndex
875           Вызывает ComponentToBucket.Add(Instance.Component, InstanceBucketIndex)
876           Выходит из ближайшего цикла или switch — break;
880     Если (InstanceBucketIndex == INDEX_NONE)
882       Записывает в InstanceBucketIndex значение SelectionIndexBuckets.Emplace()
883       Вызывает ComponentToBucket.Add(Instance.Component, InstanceBucketIndex)
885     Вызывает SelectionIndexBuckets[InstanceBucketIndex].Add(SelectionIndex)
889 Если (!ensure(SelectionIndexBuckets.Num() > 0))
891   Завершает вызов без значения
894 Вызывает GetToolManager()->BeginUndoTransaction(bDeleteFromCurrent ? LOCTEXT("ExtractToNew_Transaction", "Extract To New") : LOCTEXT("DuplicateToNew_Transaction", "Duplicate To New"))
896 Операция — ON_SCOPE_EXIT { GetToolManager()->EndUndoTransaction(); }
902 Объявляет — UWorld* TargetWorld = CurrentSelection[SelectionIndexBuckets[0][0]].Component->GetWorld();
903 Объявляет — FString UseBaseName = (ExtractActions->ActorName.Len() > 0) ? ExtractActions->ActorName : TEXT("Instances");
904 Объявляет — FActorSpawnParameters SpawnInfo;
905 Записывает в SpawnInfo.ObjectFlags значение RF_Transactional
906 Объявляет — AActor* NewActor = TargetWorld ? TargetWorld->SpawnActor<AActor>(SpawnInfo) : nullptr;
907 Если (!NewActor)
909   Завершает вызов без значения
912 Вызывает FActorLabelUtilities::SetActorLabelUnique(NewActor, UseBaseName)
915 Объявляет — bool bFirst = true;
916 Цикл — for (int32 BucketIndex = 0; BucketIndex < SelectionIndexBuckets.Num(); ++BucketIndex)
918   Объявляет — TArray<int32>& SelectionIndices = SelectionIndexBuckets[BucketIndex];
919   Объявляет — const FSelectedInstance& RepresentativeItem = CurrentSelection[SelectionIndices[0]];
920   Если (!RepresentativeItem.Component || !RepresentativeItem.Component->GetStaticMesh())
922     Переходит к следующей итерации — continue;
925   Объявляет — UE::Geometry::FAxisAlignedBox3d Bounds;
926   Перебор — for (int32 Index : SelectionIndices)
928     Вызывает Bounds.Contain(CurrentSelection[Index].WorldBounds)
930   Объявляет — FVector ComponentPosition = Bounds.Center();
932   Объявляет — TSubclassOf<UInstancedStaticMeshComponent> ComponentClass = (ExtractActions->bCreateHISMs) ? UHierarchicalInstancedStaticMeshComponent::StaticClass() : UInstancedStaticMeshComponent::StaticClass();
934   Объявляет — FString Suffix = (ExtractActions->bCreateHISMs) ? TEXT("_HISM") : TEXT("_ISM");
936   Объявляет — FName UseName = (UseBaseName.Len() > 0) ? FName(UseBaseName + Suffix) : FName();
938   Объявляет — UInstancedStaticMeshComponent* ISMComponent = NewObject<UInstancedStaticMeshComponent>(NewActor, ComponentClass, MakeUniqueObjectName(NewActor, ComponentClass, UseName), RF_Transactional);
940   Записывает в ISMComponent->bHasPerInstanceHitProxies значение true
941   Вызывает ISMComponent->SetStaticMesh(RepresentativeItem.Component->GetStaticMesh())
942   Объявляет — TArray<UMaterialInterface*> Materials = RepresentativeItem.Component->GetMaterials();
943   Цикл — for (int32 j = 0; j < Materials.Num(); ++j)
945     Вызывает ISMComponent->SetMaterial(j, Materials[j])
947   Вызывает ISMComponent->OnComponentCreated()
949   Если (bFirst)
951     Вызывает NewActor->SetRootComponent(ISMComponent)
952     Вызывает NewActor->SetActorTransform(FTransform(ComponentPosition))
954     Записывает в bFirst значение false
956   Иначе
958     Вызывает ISMComponent->AttachToComponent(NewActor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
959     Вызывает ISMComponent->SetWorldTransform(FTransform(ComponentPosition))
961   Вызывает NewActor->AddInstanceComponent(ISMComponent)
963   Перебор — for (int32 SelectionIndex : SelectionIndices)
965     Объявляет — FTransform InstanceTransform;
966     Если (ensure(CurrentSelection.IsValidIndex(SelectionIndex)) && ensure(CurrentSelection[SelectionIndex].Component->GetInstanceTransform( CurrentSelection[SelectionIndex].Index, InstanceTransform, /*bWorldSpace=*/ true)))
970       Вызывает ISMComponent->AddInstance(InstanceTransform, /*bTransformInWorldSpace=*/true)
974   Вызывает ISMComponent->RegisterComponent()
977 Если (bDeleteFromCurrent)
979   Вызывает OnDeleteSelection()
```

<a id="sym-258059"></a>

## UISMEditorTool::OnExtractToNew

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 983 · function

```
void UISMEditorTool::OnExtractToNew()
```

Передаёт управление DuplicateToNew с аргументами /*bDeleteFromCurrent=*/ true. Сам вызов записан как отдельная инструкция.

AST · строки 983–986

```
985 Вызывает DuplicateToNew(/*bDeleteFromCurrent=*/ true)
```

<a id="sym-258060"></a>

## UISMEditorTool::OnReplaceSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 988 · function

```
void UISMEditorTool::OnReplaceSelection()
```

AST · строки 988–1067

```
990 Если (ReplaceAction->ReplaceWith == nullptr)
992   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnReplaceFailed", "Must set valid replacement StaticMesh"), EToolMessageLevel::UserError)
993   Завершает вызов без значения
995 Если (CurrentSelection.Num() == 0)
997   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("OnReplaceFailed2", "Must select at least one Instance"), EToolMessageLevel::UserError)
998   Завершает вызов без значения
1001 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("ReplaceSelected", "Replace Selected"))
1003 Объявляет — UInstancedStaticMeshComponent* DupeComponent = CurrentSelection[0].Component;
1004 Объявляет — FTransform ExistingTransform = DupeComponent->GetComponentToWorld();
1006 Объявляет — AActor* ParentActor = DupeComponent->GetOwner();
1007 Вызывает ParentActor->Modify()
1010 Объявляет — TArray<UActorComponent*> SourceComponents;
1011 Вызывает SourceComponents.Add(DupeComponent)
1012 Объявляет — TArray<UActorComponent*> NewComponents;
1013 Вызывает GUnrealEd->DuplicateComponents(SourceComponents, NewComponents)
1014 Объявляет — UInstancedStaticMeshComponent* NewComponent = Cast<UInstancedStaticMeshComponent>(NewComponents[0]);
1016 Вызывает NewComponent->Modify()
1017 Вызывает NewComponent->SetStaticMesh(ReplaceAction->ReplaceWith)
1018 Вызывает NewComponent->SetComponentToWorld(ExistingTransform)
1019 Вызывает NewComponent->UnregisterComponent()
1021 Вызывает NewComponent->ClearInstances()
1023 Объявляет — TArray<UInstancedStaticMeshComponent*> UniqueInstances;
1024 Перебор — for (FSelectedInstance Instance : CurrentSelection)
1026   Если (Instance.Component->IsValidInstance(Instance.Index))
1028     Вызывает UniqueInstances.AddUnique(Instance.Component)
1031 Перебор — for (UInstancedStaticMeshComponent* DeleteFromComponent : UniqueInstances)
1033   Объявляет — TArray<int32> InstanceList;
1034   Объявляет — TArray<FTransform> WorldTransforms;
1035   Перебор — for (FSelectedInstance Instance : CurrentSelection)
1037     Если (Instance.Component == DeleteFromComponent && Instance.Component->IsValidInstance(Instance.Index))
1039       Объявляет — FTransform InstanceTransform;
1040       Вызывает Instance.Component->GetInstanceTransform(Instance.Index, InstanceTransform, true)
1041       Вызывает WorldTransforms.Add(InstanceTransform)
1042       Вызывает InstanceList.Add(Instance.Index)
1046   Вызывает DeleteFromComponent->Modify()
1047   Вызывает DeleteFromComponent->RemoveInstances(InstanceList)
1049   Вызывает NewComponent->AddInstances(WorldTransforms, false, true)
1052 Вызывает NewComponent->RegisterComponent()
1054 Вызывает TargetComponents.Add(NewComponent)
1055 Записывает в bMeshSceneDirty значение true
1057 Объявляет — TUniquePtr<FISMEditorSceneChange> SceneChange = MakeUnique<FISMEditorSceneChange>();
1058 Вызывает SceneChange->Components.Add(NewComponent)
1059 Записывает в SceneChange->bAdded значение true
1060 Вызывает GetToolManager()->EmitObjectChange(this, MoveTemp(SceneChange), LOCTEXT("SceneChange", "Scene Update"))
1061 Вызывает UpdateSelectionInternal(TArray<FSelectedInstance>(), true)
1063 Вызывает GetToolManager()->EndUndoTransaction()
1065 Вызывает NewComponent->PostEditChange()
1066 Вызывает ParentActor->PostEditChange()
```

<a id="sym-258061"></a>

## UISMEditorTool::OnContractLastSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1069 · function

```
void UISMEditorTool::OnContractLastSelection()
```

AST · строки 1069–1086

```
1071 Если (CurrentSelection.IsEmpty())
1073   Завершает вызов без значения
1075 Если (!ensure(CurrentSelection.Last().Component))
1077   Завершает вызов без значения
1080 Объявляет — TArray<FSelectedInstance> NewSelection = CurrentSelection;
1081 Вызывает ContractSelectionBy(CurrentSelection.Last(), NewSelection)
1082 Если (NewSelection.Num() != CurrentSelection.Num())
1084   Вызывает UpdateSelectionInternal(NewSelection, true)
```

<a id="sym-258062"></a>

## UISMEditorTool::ContractSelectionBy

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1088 · function

```
void UISMEditorTool::ContractSelectionBy(const FSelectedInstance & SelectedInstance,TArray<FSelectedInstance> & SelectionToModify)
```

AST · строки 1088–1107

```
1091 Объявляет — UInstancedStaticMeshComponent* SourceComponent = SelectedInstance.Component;
1092 Объявляет — UStaticMesh* StaticMesh = SelectedInstance.Component->GetStaticMesh();
1093 Объявляет — TArray<UMaterialInterface*> Materials = SelectedInstance.Component->GetMaterials();
1095 Объявляет — TArray<UInstancedStaticMeshComponent*> ComponentsToUnselect = TargetComponents.FilterByPredicate( [SourceComponent, StaticMesh, &Materials](UInstancedStaticMeshComponent* Component) { return SourceComponent == Component || (Component && Component->GetStaticMesh() == StaticMesh && Component->GetMaterials() == Materials); });
1103 Вызывает SelectionToModify.RemoveAll([&ComponentsToUnselect](const FSelectedInstance& Instance) { return ComponentsToUnselect.Contains(Instance.Component); })
```

<a id="sym-258063"></a>

## UISMEditorTool::ContractSelectionBy::__anon6f92a5501902

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1097 · function

```
UISMEditorTool::ContractSelectionBy::__anon6f92a5501902(UInstancedStaticMeshComponent* Component)
```

Лямбда AST · строки 1097–1100

```
1096 Захват лямбды — [SourceComponent, StaticMesh, &Materials]
1098 Возвращает SourceComponent == Component || (Component && Component->GetStaticMesh() == StaticMesh && Component->GetMaterials() == Materials)
```

<a id="sym-258064"></a>

## UISMEditorTool::ContractSelectionBy::__anon6f92a5501a02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1104 · function

```
UISMEditorTool::ContractSelectionBy::__anon6f92a5501a02(const FSelectedInstance& Instance)
```

Лямбда AST · строки 1104–1106

```
1103 Захват лямбды — [&ComponentsToUnselect]
1105 Возвращает ComponentsToUnselect.Contains(Instance.Component)
```

<a id="sym-258065"></a>

## UISMEditorTool::ToggleSelectionBy

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1109 · function

```
void UISMEditorTool::ToggleSelectionBy(const FSelectedInstance & SelectedInstance,TArray<FSelectedInstance> & SelectionToModify)
```

AST · строки 1109–1138

```
1112 Объявляет — UInstancedStaticMeshComponent* SourceComponent = SelectedInstance.Component;
1113 Объявляет — UStaticMesh* StaticMesh = SelectedInstance.Component->GetStaticMesh();
1114 Объявляет — TArray<UMaterialInterface*> Materials = SelectedInstance.Component->GetMaterials();
1116 Объявляет — TArray<UInstancedStaticMeshComponent*> ComponentsToProcess = TargetComponents.FilterByPredicate( [SourceComponent, StaticMesh, &Materials](UInstancedStaticMeshComponent* Component) { return SourceComponent == Component || (Component && Component->GetStaticMesh() == StaticMesh && Component->GetMaterials() == Materials); });
1123 Перебор — for (UInstancedStaticMeshComponent* Component : ComponentsToProcess)
1125   Объявляет — int32 NumIndices = Component->GetInstanceCount();
1126   Цикл — for (int32 Index = 0; Index < NumIndices; ++Index)
1128     Если (Component->IsValidInstance(Index))
1130       Объявляет — FSelectedInstance Instance(Component, Index, MeshScene->GetMeshBoundingBox(Component, Index));
1131       Если (SelectionToModify.RemoveSwap(Instance) == 0)
1133         Вызывает SelectionToModify.Add(Instance)
```

<a id="sym-258066"></a>

## UISMEditorTool::ToggleSelectionBy::__anon6f92a5501b02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1118 · function

```
UISMEditorTool::ToggleSelectionBy::__anon6f92a5501b02(UInstancedStaticMeshComponent* Component)
```

Лямбда AST · строки 1118–1121

```
1117 Захват лямбды — [SourceComponent, StaticMesh, &Materials]
1119 Возвращает SourceComponent == Component || (Component && Component->GetStaticMesh() == StaticMesh && Component->GetMaterials() == Materials)
```

<a id="sym-258067"></a>

## UISMEditorTool::OnExpandLastSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1140 · function

```
void UISMEditorTool::OnExpandLastSelection()
```

AST · строки 1140–1156

```
1142 Если (CurrentSelection.IsEmpty())
1144   Завершает вызов без значения
1146 Если (!ensure(CurrentSelection.Last().Component))
1148   Завершает вызов без значения
1150 Объявляет — TArray<FSelectedInstance> NewSelection = CurrentSelection;
1151 Вызывает ExpandSelectionBy(CurrentSelection.Last(), NewSelection)
1152 Если (NewSelection.Num() != CurrentSelection.Num())
1154   Вызывает UpdateSelectionInternal(NewSelection, true)
```

<a id="sym-258068"></a>

## UISMEditorTool::ExpandSelectionBy

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1158 · function

```
void UISMEditorTool::ExpandSelectionBy(const FSelectedInstance & SelectedInstance,TArray<FSelectedInstance> & SelectionToModify)
```

AST · строки 1158–1185

```
1161 Объявляет — UInstancedStaticMeshComponent* SourceComponent = SelectedInstance.Component;
1162 Объявляет — UStaticMesh* StaticMesh = SelectedInstance.Component->GetStaticMesh();
1163 Объявляет — TArray<UMaterialInterface*> Materials = SelectedInstance.Component->GetMaterials();
1165 Объявляет — TArray<UInstancedStaticMeshComponent*> ComponentsToFullySelect = TargetComponents.FilterByPredicate( [SourceComponent, StaticMesh, &Materials](UInstancedStaticMeshComponent* Component) { return SourceComponent == Component || (Component && Component->GetStaticMesh() == StaticMesh && Component->GetMaterials() == Materials); });
1173 Перебор — for (UInstancedStaticMeshComponent* Component : ComponentsToFullySelect)
1175   Объявляет — int32 NumIndices = Component->GetInstanceCount();
1176   Цикл — for (int32 Index = 0; Index < NumIndices; ++Index)
1178     Если (Component->IsValidInstance(Index))
1180       Вызывает SelectionToModify.AddUnique(FSelectedInstance(Component, Index, MeshScene->GetMeshBoundingBox(Component, Index)))
```

<a id="sym-258069"></a>

## UISMEditorTool::ExpandSelectionBy::__anon6f92a5501c02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1167 · function

```
UISMEditorTool::ExpandSelectionBy::__anon6f92a5501c02(UInstancedStaticMeshComponent* Component)
```

Лямбда AST · строки 1167–1170

```
1166 Захват лямбды — [SourceComponent, StaticMesh, &Materials]
1168 Возвращает SourceComponent == Component || (Component && Component->GetStaticMesh() == StaticMesh && Component->GetMaterials() == Materials)
```

<a id="sym-258070"></a>

## UISMEditorTool::OnExpandAllSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1187 · function

```
void UISMEditorTool::OnExpandAllSelection()
```

AST · строки 1187–1239

```
1189 Если (CurrentSelection.IsEmpty())
1191   Завершает вызов без значения
1194 Объявляет — TArray<UInstancedStaticMeshComponent*> SourceComponents;
1195 Перебор — for (const FSelectedInstance& Instance : CurrentSelection)
1197   Если (ensure(Instance.Component))
1199     Вызывает SourceComponents.AddUnique(Instance.Component)
1203 Объявляет — TArray<UInstancedStaticMeshComponent*> ComponentsToFullySelect = SourceComponents;
1204 Перебор — for (UInstancedStaticMeshComponent* TargetComponent : TargetComponents)
1206   Если (!SourceComponents.Contains(TargetComponent))
1208     Перебор — for (UInstancedStaticMeshComponent* SourceComponent : SourceComponents)
1210       Если (TargetComponent->GetStaticMesh() == SourceComponent->GetStaticMesh() && TargetComponent->GetMaterials() == SourceComponent->GetMaterials())
1213         Вызывает ComponentsToFullySelect.Add(TargetComponent)
1214         Выходит из ближайшего цикла или switch — break;
1221 Объявляет — TArray<FSelectedInstance> NewSelection = CurrentSelection;
1222 Перебор — for (UInstancedStaticMeshComponent* Component : ComponentsToFullySelect)
1224   Объявляет — int32 NumIndices = Component->GetInstanceCount();
1225   Цикл — for (int32 Index = 0; Index < NumIndices; ++Index)
1227     Если (Component->IsValidInstance(Index))
1229       Вызывает NewSelection.AddUnique(FSelectedInstance(Component, Index, MeshScene->GetMeshBoundingBox(Component, Index)))
1235 Если (NewSelection.Num() != CurrentSelection.Num())
1237   Вызывает UpdateSelectionInternal(NewSelection, true)
```

<a id="sym-258071"></a>

## UISMEditorTool::RebuildMeshScene

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1241 · function

```
void UISMEditorTool::RebuildMeshScene()
```

AST · строки 1241–1263

```
1243 Объявляет — using namespace UE::Geometry;
1245 Записывает в MeshScene значение MakeShared<FMeshSceneAdapter>()
1246 Объявляет — TArray<UActorComponent*> TempComponents;
1247 Перебор — for (UInstancedStaticMeshComponent* ISMC : TargetComponents)
1249   Вызывает TempComponents.Add(ISMC)
1251 Вызывает MeshScene->AddComponents(TempComponents)
1252 Объявляет — FMeshSceneAdapterBuildOptions BuildOptions;
1253 Записывает в BuildOptions.bThickenThinMeshes значение false
1254 Записывает в BuildOptions.bFilterTinyObjects значение false
1255 Записывает в BuildOptions.bOnlySurfaceMaterials значение false
1256 Записывает в BuildOptions.bBuildSpatialDataStructures значение true
1257 Вызывает MeshScene->Build(BuildOptions)
1258 Вызывает MeshScene->BuildSpatialEvaluationCache()
1260 Вызывает AllMeshBoundingBoxes.Reset()
1261 Вызывает MeshScene->GetMeshBoundingBoxes(AllMeshBoundingBoxes)
1262 Вызывает UpdatePreviewGeometry()
```

<a id="sym-258072"></a>

## UISMEditorTool::OnTransformCompleted

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1266 · function

```
void UISMEditorTool::OnTransformCompleted()
```

AST · строки 1266–1282

```
1268 Если (bMeshSceneDirty == false)
1270   Вызывает MeshScene->FastUpdateTransforms(true)
1272   Вызывает AllMeshBoundingBoxes.Reset()
1273   Вызывает MeshScene->GetMeshBoundingBoxes(AllMeshBoundingBoxes)
1274   Вызывает UpdatePreviewGeometry()
1276   Вызывает ParallelFor(CurrentSelection.Num(), [&](int32 k) { FSelectedInstance& Instance = CurrentSelection[k]; Instance.WorldBounds = MeshScene->GetMeshBoundingBox(Instance.Component, Instance.Index); })
```

<a id="sym-258073"></a>

## UISMEditorTool::OnTransformCompleted::__anon6f92a5501d02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1277 · function

```
UISMEditorTool::OnTransformCompleted::__anon6f92a5501d02(int32 k)
```

Лямбда AST · строки 1277–1280

```
1276 Захват лямбды — [&]
1278 Объявляет — FSelectedInstance& Instance = CurrentSelection[k];
1279 Записывает в Instance.WorldBounds значение MeshScene->GetMeshBoundingBox(Instance.Component, Instance.Index)
```

<a id="sym-258074"></a>

## UISMEditorTool::NotifySceneModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1286 · function

```
void UISMEditorTool::NotifySceneModified()
```

Выполняет присваивание bMeshSceneDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1286–1289

```
1288 Записывает в bMeshSceneDirty значение true
```

<a id="sym-258075"></a>

## UISMEditorTool::InternalNotifySceneModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1291 · function

```
void UISMEditorTool::InternalNotifySceneModified(const TArray<UInstancedStaticMeshComponent * > & ComponentList,bool bAddToScene)
```

AST · строки 1291–1309

```
1293 Если (bAddToScene)
1295   Перебор — for (UInstancedStaticMeshComponent* Component : ComponentList)
1297     Вызывает TargetComponents.Add(Component)
1300 Иначе
1302   Перебор — for (UInstancedStaticMeshComponent* Component : ComponentList)
1304     Вызывает TargetComponents.Remove(Component)
1308 Вызывает NotifySceneModified()
```

<a id="sym-258076"></a>

## UISMEditorTool::UpdateSelectionInternal

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1312 · function

```
void UISMEditorTool::UpdateSelectionInternal(const TArray<FSelectedInstance> & NewSelection,bool bEmitChange)
```

AST · строки 1312–1315

```
1314 Вызывает UpdateSelectionInternal(NewSelection, bEmitChange, LOCTEXT("SelectionChange", "Selection Change"))
```

<a id="sym-258077"></a>

## UISMEditorTool::UpdateSelectionInternal

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1317 · function

```
void UISMEditorTool::UpdateSelectionInternal(const TArray<FSelectedInstance> & NewSelection,bool bEmitChange,const FText & TransactionLabel)
```

AST · строки 1317–1329

```
1319 Если (bEmitChange)
1321   Объявляет — TUniquePtr<FISMEditorSelectionChange> SelectionChange = MakeUnique<FISMEditorSelectionChange>();
1322   Записывает в SelectionChange->OldSelection значение CurrentSelection
1323   Записывает в SelectionChange->NewSelection значение NewSelection
1324   Вызывает GetToolManager()->EmitObjectChange(this, MoveTemp(SelectionChange), TransactionLabel)
1327 Записывает в CurrentSelection значение NewSelection
1328 Вызывает OnSelectionUpdated()
```

<a id="sym-258078"></a>

## UISMEditorTool::UpdateSelectionFromUndoRedo

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1331 · function

```
void UISMEditorTool::UpdateSelectionFromUndoRedo(const TArray<FSelectedInstance> & NewSelection)
```

AST · строки 1331–1335

```
1333 Записывает в CurrentSelection значение NewSelection
1334 Вызывает OnSelectionUpdated()
```

<a id="sym-258079"></a>

## FISMEditorSelectionChange::Apply

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1338 · function

```
void FISMEditorSelectionChange::Apply(UObject * Object)
```

AST · строки 1338–1341

```
1340 Вызывает Cast<UISMEditorTool>(Object)->UpdateSelectionFromUndoRedo(NewSelection)
```

<a id="sym-258080"></a>

## FISMEditorSelectionChange::Revert

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1343 · function

```
void FISMEditorSelectionChange::Revert(UObject * Object)
```

AST · строки 1343–1346

```
1345 Вызывает Cast<UISMEditorTool>(Object)->UpdateSelectionFromUndoRedo(OldSelection)
```

<a id="sym-258081"></a>

## FISMEditorSelectionChange::ToString

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1348 · function

```
FString FISMEditorSelectionChange::ToString() const
```

Возвращает результат TEXT с аргументами "FISMEditorSceneChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1348–1348

```
1348 Возвращает TEXT("FISMEditorSceneChange")
```

<a id="sym-258082"></a>

## FISMEditorSceneChange::Apply

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1354 · function

```
void FISMEditorSceneChange::Apply(UObject * Object)
```

AST · строки 1354–1357

```
1356 Вызывает Cast<UISMEditorTool>(Object)->InternalNotifySceneModified(Components, bAdded)
```

<a id="sym-258083"></a>

## FISMEditorSceneChange::Revert

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1359 · function

```
void FISMEditorSceneChange::Revert(UObject * Object)
```

AST · строки 1359–1362

```
1361 Вызывает Cast<UISMEditorTool>(Object)->InternalNotifySceneModified(Components, !bAdded)
```

<a id="sym-258084"></a>

## FISMEditorSceneChange::ToString

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ISMEditorTool.cpp, строка 1364 · function

```
FString FISMEditorSceneChange::ToString() const
```

Возвращает результат TEXT с аргументами "FISMEditorSceneChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1364–1364

```
1364 Возвращает TEXT("FISMEditorSceneChange")
```

<a id="sym-258085"></a>

## UMergeMeshesTool::SetupProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MergeMeshesTool.cpp, строка 32 · function

```
void UMergeMeshesTool::SetupProperties()
```

AST · строки 32–47

```
37 Вызывает UBaseCreateFromSelectedTool::SetupProperties()
38 Записывает в MergeProps значение NewObject<UMergeMeshesToolProperties>(this)
39 Вызывает MergeProps->RestoreProperties(this)
40 Вызывает AddToolPropertySource(MergeProps)
42 Вызывает SetToolDisplayName(LOCTEXT("UMergeMeshesToolName", "Voxel Merge Meshes"))
43 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Compute a CSG Union of the input meshes using voxelization techniques.UVs, sharp edges, and small / thin features will be lost.Increase Voxel Count to enhance accuracy."), EToolMessageLevel::UserNotification)
```

<a id="sym-258086"></a>

## UMergeMeshesTool::SaveProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MergeMeshesTool.cpp, строка 49 · function

```
void UMergeMeshesTool::SaveProperties()
```

AST · строки 49–54

```
51 Вызывает UBaseCreateFromSelectedTool::SaveProperties()
53 Вызывает MergeProps->SaveProperties(this)
```

<a id="sym-258087"></a>

## UMergeMeshesTool::ConvertInputsAndSetPreviewMaterials

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MergeMeshesTool.cpp, строка 57 · function

```
void UMergeMeshesTool::ConvertInputsAndSetPreviewMaterials(bool bSetPreviewMesh)
```

AST · строки 57–67

```
59 Вызывает Super::ConvertInputsAndSetPreviewMaterials(bSetPreviewMesh)
61 Если (HasOpenBoundariesInMeshInputs())
63   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("WarnOpenEdges", "Open edges found: some artifacts will result."), EToolMessageLevel::UserWarning)
```

<a id="sym-258088"></a>

## UMergeMeshesTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MergeMeshesTool.cpp, строка 69 · function

```
TUniquePtr<FDynamicMeshOperator> UMergeMeshesTool::MakeNewOperator()
```

AST · строки 69–84

```
71 Объявляет — TUniquePtr<FVoxelMergeMeshesOp> MergeOp = MakeUnique<FVoxelMergeMeshesOp>();
72 Записывает в MergeOp->VoxelCount значение MergeProps->VoxelCount
73 Записывает в MergeOp->AdaptivityD значение MergeProps->MeshAdaptivity
74 Записывает в MergeOp->IsoSurfaceD значение MergeProps->OffsetDistance
75 Записывает в MergeOp->bAutoSimplify значение MergeProps->bAutoSimplify
76 Вызывает MergeOp->Transforms.SetNum(Targets.Num())
77 Вызывает MergeOp->Meshes.SetNum(Targets.Num())
78 Цикл — for (int Idx = 0; Idx < Targets.Num(); Idx++)
80   Записывает в MergeOp->Meshes[Idx] значение OriginalDynamicMeshes[Idx]
81   Записывает в MergeOp->Transforms[Idx] значение TransformProxies[Idx]->GetTransform()
83 Возвращает MergeOp
```

<a id="sym-258089"></a>

## UMergeMeshesTool::GetCreatedAssetName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MergeMeshesTool.cpp, строка 87 · function

```
FString UMergeMeshesTool::GetCreatedAssetName() const
```

Возвращает результат TEXT с аргументами "VoxelMergedMeshes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает TEXT("VoxelMergedMeshes")
```

<a id="sym-258090"></a>

## UMergeMeshesTool::GetActionName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MergeMeshesTool.cpp, строка 92 · function

```
FText UMergeMeshesTool::GetActionName() const
```

Возвращает результат LOCTEXT с аргументами "VoxelMergeMeshes", "Voxel Merge Meshes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает LOCTEXT("VoxelMergeMeshes", "Voxel Merge Meshes")
```

<a id="sym-258091"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshAttributePaintToolV2.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMeshAttributePaintToolV2,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-258092"></a>

## UMeshAttributePaintToolV2Builder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshAttributePaintToolV2.cpp, строка 23 · function

```
UMeshSurfacePointTool * UMeshAttributePaintToolV2Builder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 23–28

```
25 Объявляет — UMeshAttributePaintToolV2* PaintTool = NewObject<UMeshAttributePaintToolV2>(SceneState.ToolManager);
26 Вызывает PaintTool->SetWorld(SceneState.World)
27 Возвращает PaintTool
```

<a id="sym-258093"></a>

## UMeshAttributePaintToolV2Builder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshAttributePaintToolV2.cpp, строка 30 · function

```
const FToolTargetTypeRequirements & UMeshAttributePaintToolV2Builder::GetTargetRequirements() const
```

Границы Ctags · строки 30–39

```
32 Объявляет — static FToolTargetTypeRequirements ToolRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UDynamicMeshCommitter::StaticClass(), });
38 Возвращает ToolRequirements
```

<a id="sym-258094"></a>

## UMeshAttributePaintToolV2Properties::Initialize

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshAttributePaintToolV2.cpp, строка 41 · function

```
void UMeshAttributePaintToolV2Properties::Initialize(const TArray<FName> & AttributeNames,bool bInitialize)
```

AST · строки 41–52

```
43 Вызывает Attributes.Reset(AttributeNames.Num())
44 Перебор — for (const FName& AttributeName : AttributeNames)
46   Вызывает Attributes.Add(AttributeName.ToString())
49 Если (bInitialize)
50   Записывает в Attribute значение (Attributes.Num() > 0) ? Attributes[0] : TEXT("")
```

<a id="sym-258095"></a>

## UMeshAttributePaintToolV2Properties::GetSelectedAttributeIndex

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshAttributePaintToolV2.cpp, строка 54 · function

```
int32 UMeshAttributePaintToolV2Properties::GetSelectedAttributeIndex()
```

AST · строки 54–59

```
56 Вызывает ensure(INDEX_NONE == -1)
57 Объявляет — int32 FoundIndex = Attributes.IndexOfByKey(Attribute);
58 Возвращает FoundIndex
```

<a id="sym-258096"></a>

## UMeshAttributePaintToolV2::SetupToolMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshAttributePaintToolV2.cpp, строка 61 · function

```
bool UMeshAttributePaintToolV2::SetupToolMesh(FDynamicMesh3 & InOutToolMesh,int32 & OutInitialAttributeIndex)
```

AST · строки 61–92

```
63 Записывает в OutInitialAttributeIndex значение INDEX_NONE
65 Объявляет — using namespace UE::Geometry;
66 Объявляет — FDynamicMeshAttributeSet* Attributes = InOutToolMesh.Attributes();
68 Если (!Attributes)
70   Возвращает false
73 Если (Attributes->NumWeightLayers() == 0)
75   Возвращает false
78 Записывает в OutInitialAttributeIndex значение 0
80 Объявляет — TArray<FName> AttributeNames;
81 Объявляет — const int32 NumLayers = Attributes->NumWeightLayers();
82 Цикл — for (int32 LayerIdx = 0; LayerIdx < NumLayers; ++LayerIdx)
84   Объявляет — FDynamicMeshWeightAttribute* WeightLayer = Attributes->GetWeightLayer(LayerIdx);
85   Вызывает AttributeNames.Add(WeightLayer->GetName())
88 Объявляет — constexpr bool bSelectInitialSelection = true;
89 Вызывает AttribProps->Initialize(AttributeNames, bSelectInitialSelection)
91 Возвращает true
```

<a id="sym-258097"></a>

## UMeshAttributePaintToolV2::CommitToolMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshAttributePaintToolV2.cpp, строка 94 · function

```
void UMeshAttributePaintToolV2::CommitToolMesh(FDynamicMesh3 & InToolMesh)
```

AST · строки 94–109

```
96 Если (UInteractiveToolManager* ToolManager = GetToolManager())
98   Вызывает ToolManager->BeginUndoTransaction(LOCTEXT("MeshAttributePaintToolV2_TransactionName", "Paint Weights"))
104   Объявляет — constexpr bool bForceModifiedTopology = true;
105   Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, InToolMesh, bForceModifiedTopology)
107   Вызывает ToolManager->EndUndoTransaction()
```

<a id="sym-258098"></a>

## UMeshAttributePaintToolV2::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshAttributePaintToolV2.cpp, строка 111 · function

```
void UMeshAttributePaintToolV2::Setup()
```

AST · строки 111–130

```
113 Записывает в AttribProps значение NewObject<UMeshAttributePaintToolV2Properties>(this)
114 Вызывает AttribProps->RestoreProperties(this)
115 Вызывает AddToolPropertySource(AttribProps)
117 Вызывает AttribProps->SetFlags(RF_Transactional)
119 Вызывает Super::Setup()
121 Вызывает SelectedAttributeWatcher.Initialize([this]() { return AttribProps->GetSelectedAttributeIndex(); }, [this](int32 NewAttributeIndex) { SetAttributeToPaint(NewAttributeIndex); }, AttribProps->GetSelectedAttributeIndex())
```

<a id="sym-258099"></a>

## UMeshAttributePaintToolV2::Setup::__anonebb016c50102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshAttributePaintToolV2.cpp, строка 122 · function

```
UMeshAttributePaintToolV2::Setup::__anonebb016c50102()
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [this]
123 Возвращает AttribProps->GetSelectedAttributeIndex()
```

<a id="sym-258100"></a>

## UMeshAttributePaintToolV2::Setup::__anonebb016c50202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshAttributePaintToolV2.cpp, строка 126 · function

```
UMeshAttributePaintToolV2::Setup::__anonebb016c50202(int32 NewAttributeIndex)
```

Лямбда AST · строки 126–129

```
125 Захват лямбды — [this]
127 Вызывает SetAttributeToPaint(NewAttributeIndex)
```

<a id="sym-258101"></a>

## UMeshAttributePaintToolV2::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshAttributePaintToolV2.cpp, строка 132 · function

```
void UMeshAttributePaintToolV2::OnTick(float DeltaTime)
```

AST · строки 132–137

```
134 Вызывает SelectedAttributeWatcher.CheckAndUpdate()
136 Вызывает Super::OnTick(DeltaTime)
```

<a id="sym-258102"></a>

## FMeshModelingToolsEditorOnlyExpModule::StartupModule

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshModelingToolsEditorOnlyExp.cpp, строка 7 · function

```
void FMeshModelingToolsEditorOnlyExpModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-258103"></a>

## FMeshModelingToolsEditorOnlyExpModule::ShutdownModule

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshModelingToolsEditorOnlyExp.cpp, строка 11 · function

```
void FMeshModelingToolsEditorOnlyExpModule::ShutdownModule()
```

AST · строки 11–15

```
12 Пустое тело функции.
```

<a id="sym-258104"></a>

## UMeshTangentsToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 42 · function

```
const FToolTargetTypeRequirements & UMeshTangentsToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 42–51

```
44 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UMeshDescriptionCommitter::StaticClass(), UMeshDescriptionProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass(), });
50 Возвращает TypeRequirements
```

<a id="sym-258105"></a>

## UMeshTangentsToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 53 · function

```
USingleSelectionMeshEditingTool * UMeshTangentsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 53–56

```
55 Возвращает NewObject<UMeshTangentsTool>(SceneState.ToolManager)
```

<a id="sym-258106"></a>

## UMeshTangentsToolBuilder::InitializeNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 58 · function

```
void UMeshTangentsToolBuilder::InitializeNewTool(USingleSelectionMeshEditingTool * NewTool,const FToolBuilderState & SceneState) const
```

AST · строки 58–73

```
60 Объявляет — UToolTarget* Target = SceneState.TargetManager->BuildFirstSelectedTargetable(SceneState, GetTargetRequirements());
61 Вызывает check(Target)
62 Вызывает NewTool->SetTarget(Target)
63 Вызывает NewTool->SetWorld(SceneState.World)
65 Если (UMeshTangentsTool* TangentsTool = Cast<UMeshTangentsTool>(NewTool))
67   Объявляет — UE::Geometry::FGeometrySelection Selection;
68   Если (UE::Geometry::GetCurrentGeometrySelectionForTarget(SceneState, Target, Selection))
70     Вызывает TangentsTool->SetGeometrySelection(MoveTemp(Selection))
```

<a id="sym-258107"></a>

## UMeshTangentsToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 75 · function

```
bool UMeshTangentsToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 75–80

```
77 Возвращает USingleSelectionMeshEditingToolBuilder::CanBuildTool(SceneState) && SceneState.TargetManager->CountSelectedAndTargetableWithPredicate(SceneState, GetTargetRequirements(), [](UActorComponent& Component) { return !ToolBuilderUtil::IsVolume(Component); }) >= 1
```

<a id="sym-258108"></a>

## UMeshTangentsToolBuilder::CanBuildTool::__anon3e2197510102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 79 · function

```
UMeshTangentsToolBuilder::CanBuildTool::__anon3e2197510102(UActorComponent& Component)
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — []
79 Возвращает !ToolBuilderUtil::IsVolume(Component)
```

<a id="sym-258109"></a>

## UMeshTangentsTool::UMeshTangentsTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 85 · function

```
UMeshTangentsTool::UMeshTangentsTool()
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-258110"></a>

## UMeshTangentsTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 91 · function

```
void UMeshTangentsTool::Setup()
```

AST · строки 91–221

```
93 Вызывает UInteractiveTool::Setup()
95 Вызывает UE::ToolTarget::HideSourceObject(Target)
98 Объявляет — AActor* TargetActor = UE::ToolTarget::GetTargetActor(Target);
99 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this)
100 Записывает в PreviewMesh->bBuildSpatialDataStructure значение false
101 Вызывает PreviewMesh->CreateInWorld(TargetActor->GetWorld(), FTransform::Identity)
102 Вызывает PreviewMesh->SetTransform((FTransform)UE::ToolTarget::GetLocalToWorldTransform(Target))
103 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewMesh, nullptr)
105 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
106 Вызывает PreviewMesh->SetMaterials(MaterialSet.Materials)
108 Вызывает PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::ExternallyProvided)
109 Объявляет — static FGetMeshParameters GetMeshParams;
110 Записывает в GetMeshParams.bWantMeshTangents значение true
111 Объявляет — FDynamicMesh3 InputMeshWithTangents = UE::ToolTarget::GetDynamicMeshCopy(Target, GetMeshParams);
112 Вызывает PreviewMesh->ReplaceMesh(MoveTemp(InputMeshWithTangents))
115 Вызывает PreviewMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { InputMesh = MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(ReadMesh); InitialTangents = MakeShared<FMeshTangentsf, ESPMode::ThreadSafe>(InputMesh.Get()); InitialTangents->CopyTriVertexTangents(ReadMesh); })
123 Записывает в Settings значение NewObject<UMeshTangentsToolProperties>(this)
124 Вызывает Settings->RestoreProperties(this)
125 Вызывает AddToolPropertySource(Settings)
126 Записывает в UVChannelProperties значение NewObject<UMeshUVChannelProperties>(this)
127 Вызывает UVChannelProperties->RestoreProperties(this)
128 Вызывает PreviewMesh->ProcessMesh([&](const FDynamicMesh3& ReadMesh) { UVChannelProperties->Initialize(&ReadMesh, false); })
129 Вызывает UVChannelProperties->ValidateSelection(true)
130 Вызывает AddToolPropertySource(UVChannelProperties)
132 Вызывает Settings->WatchProperty(Settings->CalculationMethod, [this](EMeshTangentsType) { Compute->InvalidateResult(); })
133 Вызывает Settings->WatchProperty(Settings->LineLength, [this](float) { bLengthDirty = true; })
134 Вызывает Settings->WatchProperty(Settings->LineThickness, [this](float) { bThicknessDirty = true; })
135 Вызывает Settings->WatchProperty(Settings->bShowTangents, [this](bool) { bVisibilityChanged = true; })
136 Вызывает Settings->WatchProperty(Settings->bShowNormals, [this](bool) { bVisibilityChanged = true; })
137 Вызывает Settings->WatchProperty(Settings->bCompareWithMikkt, [this](bool) { ComputeMikkTDeviations(ComputeDegenerateTris()); })
138 Вызывает UVChannelProperties->WatchProperty(UVChannelProperties->UVChannel, [this](const FString& NewValue) { Compute->InvalidateResult(); })
140 Если (InputGeometrySelection.IsEmpty() == false)
142   Записывает в GeometrySelectionVizProperties значение NewObject<UGeometrySelectionVisualizationProperties>(this)
143   Вызывает GeometrySelectionVizProperties->RestoreProperties(this)
144   Вызывает AddToolPropertySource(GeometrySelectionVizProperties)
145   Вызывает GeometrySelectionVizProperties->Initialize(this)
146   Записывает в GeometrySelectionVizProperties->SelectionElementType значение static_cast<EGeometrySelectionElementType>(InputGeometrySelection.ElementType)
147   Записывает в GeometrySelectionVizProperties->SelectionTopologyType значение static_cast<EGeometrySelectionTopologyType>(InputGeometrySelection.TopologyType)
148   Записывает в GeometrySelectionVizProperties->bEnableShowEdgeSelectionVertices значение true
155   Объявляет — FGroupTopology GroupTopology(InputMesh.Get(), InputGeometrySelection.TopologyType == EGeometryTopologyType::Polygroup);
159   Если (InputGeometrySelection.TopologyType == EGeometryTopologyType::Polygroup)
161     Вызывает ConvertPolygroupSelectionToIncidentOverlaySelection( *InputMesh, GroupTopology, InputGeometrySelection, EditTriangles, EditVertices, &TriangleVertexGeometrySelection)
169   Иначе
171     Вызывает ConvertTriangleSelectionToOverlaySelection( *InputMesh, InputGeometrySelection, EditTriangles, EditVertices, &TriangleVertexGeometrySelection)
180   Объявляет — FTransform ApplyTransform = UE::ToolTarget::GetLocalToWorldTransform(Target);
181   Записывает в GeometrySelectionViz значение NewObject<UPreviewGeometry>(this)
182   Вызывает GeometrySelectionViz->CreateInWorld(GetTargetWorld(), ApplyTransform)
183   Вызывает InitializeGeometrySelectionVisualization( GeometrySelectionViz, GeometrySelectionVizProperties, *InputMesh, InputGeometrySelection, &GroupTopology, !TriangleVertexGeometrySelection.IsEmpty() ? &TriangleVertexGeometrySelection : nullptr)
192 Записывает в PreviewGeometry значение NewObject<UPreviewGeometry>(this)
193 Вызывает PreviewGeometry->CreateInWorld(TargetActor->GetWorld(), PreviewMesh->GetTransform())
195 Записывает в Compute значение MakeUnique<TGenericDataBackgroundCompute<FMeshTangentsd>>()
196 Вызывает Compute->Setup(this)
197 Вызывает Compute->OnOpCompleted.AddLambda([this](const UE::Geometry::TGenericDataOperator<UE::Geometry::FMeshTangentsd>* Op) { if (((FCalculateTangentsOp*)(Op))->bNoAttributesError) { bHasDisplayedNoAttributeError = true; GetToolManager()->DisplayMessage( LOCTEXT("TangentsNoAttributesError", "Error: Source mesh did not have tangents."), EToolMessageLevel::UserWarning); } else if (bHasDisplayedNoAttributeError) { bHasDisplayedNoAttributeError = false; GetToolManager()->DisplayMessage( FText(), EToolMessageLevel::UserWarning); } })
214 Вызывает Compute->OnResultUpdated.AddLambda( [this](const TUniquePtr<FMeshTangentsd>& NewResult) { OnTangentsUpdated(NewResult); } )
215 Вызывает Compute->InvalidateResult()
217 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Edit Tangents"))
218 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Configure or Recalculate Tangents on a Static Mesh Asset (disables autogenerated Tangents and Normals)"), EToolMessageLevel::UserNotification)
```

<a id="sym-258111"></a>

## UMeshTangentsTool::Setup::__anon3e2197510202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 116 · function

```
UMeshTangentsTool::Setup::__anon3e2197510202(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 116–120

```
115 Захват лямбды — [&]
117 Записывает в InputMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(ReadMesh)
118 Записывает в InitialTangents значение MakeShared<FMeshTangentsf, ESPMode::ThreadSafe>(InputMesh.Get())
119 Вызывает InitialTangents->CopyTriVertexTangents(ReadMesh)
```

<a id="sym-258112"></a>

## UMeshTangentsTool::Setup::__anon3e2197510302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 128 · function

```
UMeshTangentsTool::Setup::__anon3e2197510302(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — [&]
128 Вызывает UVChannelProperties->Initialize(&ReadMesh, false)
```

<a id="sym-258113"></a>

## UMeshTangentsTool::Setup::__anon3e2197510402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 132 · function

```
UMeshTangentsTool::Setup::__anon3e2197510402(EMeshTangentsType)
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — [this]
132 Вызывает Compute->InvalidateResult()
```

<a id="sym-258114"></a>

## UMeshTangentsTool::Setup::__anon3e2197510502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 133 · function

```
UMeshTangentsTool::Setup::__anon3e2197510502(float)
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [this]
133 Записывает в bLengthDirty значение true
```

<a id="sym-258115"></a>

## UMeshTangentsTool::Setup::__anon3e2197510602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 134 · function

```
UMeshTangentsTool::Setup::__anon3e2197510602(float)
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — [this]
134 Записывает в bThicknessDirty значение true
```

<a id="sym-258116"></a>

## UMeshTangentsTool::Setup::__anon3e2197510702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 135 · function

```
UMeshTangentsTool::Setup::__anon3e2197510702(bool)
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — [this]
135 Записывает в bVisibilityChanged значение true
```

<a id="sym-258117"></a>

## UMeshTangentsTool::Setup::__anon3e2197510802

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 136 · function

```
UMeshTangentsTool::Setup::__anon3e2197510802(bool)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [this]
136 Записывает в bVisibilityChanged значение true
```

<a id="sym-258118"></a>

## UMeshTangentsTool::Setup::__anon3e2197510902

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 137 · function

```
UMeshTangentsTool::Setup::__anon3e2197510902(bool)
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — [this]
137 Вызывает ComputeMikkTDeviations(ComputeDegenerateTris())
```

<a id="sym-258119"></a>

## UMeshTangentsTool::Setup::__anon3e2197510a02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 138 · function

```
UMeshTangentsTool::Setup::__anon3e2197510a02(const FString& NewValue)
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — [this]
138 Вызывает Compute->InvalidateResult()
```

<a id="sym-258120"></a>

## UMeshTangentsTool::Setup::__anon3e2197510b02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 198 · function

```
UMeshTangentsTool::Setup::__anon3e2197510b02(const UE::Geometry::TGenericDataOperator<UE::Geometry::FMeshTangentsd>* Op)
```

Лямбда AST · строки 198–213

```
197 Захват лямбды — [this]
199 Если (((FCalculateTangentsOp*)(Op))->bNoAttributesError)
201   Записывает в bHasDisplayedNoAttributeError значение true
202   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("TangentsNoAttributesError", "Error: Source mesh did not have tangents."), EToolMessageLevel::UserWarning)
206 Иначе
206   Если (bHasDisplayedNoAttributeError)
208     Записывает в bHasDisplayedNoAttributeError значение false
209     Вызывает GetToolManager()->DisplayMessage( FText(), EToolMessageLevel::UserWarning)
```

<a id="sym-258121"></a>

## UMeshTangentsTool::Setup::__anon3e2197510c02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 214 · function

```
UMeshTangentsTool::Setup::__anon3e2197510c02(const TUniquePtr<FMeshTangentsd>& NewResult)
```

Лямбда AST · строки 214–214

```
214 Захват лямбды — [this]
214 Вызывает OnTangentsUpdated(NewResult)
```

<a id="sym-258122"></a>

## UMeshTangentsTool::SetGeometrySelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 223 · function

```
void UMeshTangentsTool::SetGeometrySelection(UE::Geometry::FGeometrySelection && SelectionIn)
```

AST · строки 223–226

```
225 Записывает в InputGeometrySelection значение MoveTemp(SelectionIn)
```

<a id="sym-258123"></a>

## UMeshTangentsTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 230 · function

```
void UMeshTangentsTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 230–282

```
232 Вызывает PreviewGeometry->Disconnect()
233 Вызывает PreviewMesh->Disconnect()
235 Вызывает Settings->SaveProperties(this)
236 Вызывает UVChannelProperties->SaveProperties(this)
238 Если (GeometrySelectionViz)
240   Вызывает GeometrySelectionViz->Disconnect()
243 Если (GeometrySelectionVizProperties)
245   Вызывает GeometrySelectionVizProperties->SaveProperties(this)
249 Вызывает UE::ToolTarget::ShowSourceObject(Target)
251 Объявляет — TUniquePtr<FMeshTangentsd> Tangents = Compute->Shutdown();
252 Если (ShutdownType == EToolShutdownType::Accept)
254   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("UpdateTangents", "Update Tangents"))
256   Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(UE::ToolTarget::GetTargetComponent(Target));
257   Если (StaticMeshComponent != nullptr)
259     Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
260     Если (ensure(StaticMesh != nullptr))
262       Вызывает StaticMesh->Modify()
265       Объявляет — UE::MeshDescription::FStaticMeshBuildSettingChange SettingsChange;
266       Записывает в SettingsChange.AutoGeneratedNormals значение UE::MeshDescription::EBuildSettingBoolChange::Disable
267       Записывает в SettingsChange.AutoGeneratedTangents значение UE::MeshDescription::EBuildSettingBoolChange::Disable
268       Вызывает UE::MeshDescription::ConfigureBuildSettings(StaticMesh, 0, SettingsChange)
272   Вызывает CopyToOverlays(*Tangents, *InputMesh)
274   Объявляет — FConversionToMeshDescriptionOptions Options;
275   Записывает в Options.bUpdatePositions значение false
276   Записывает в Options.bUpdateNormals значение true
277   Записывает в Options.bUpdateTangents значение true
278   Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, *InputMesh, false, Options)
280   Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-258124"></a>

## UMeshTangentsTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 284 · function

```
void UMeshTangentsTool::OnTick(float DeltaTime)
```

AST · строки 284–298

```
286 Вызывает Compute->Tick(DeltaTime)
288 Если (bThicknessDirty || bLengthDirty || bVisibilityChanged)
290   Вызывает UpdateVisualization(bThicknessDirty, bLengthDirty)
291   Записывает в bThicknessDirty значение bLengthDirty = bVisibilityChanged = false
294 Если (GeometrySelectionViz)
296   Вызывает UpdateGeometrySelectionVisualization(GeometrySelectionViz, GeometrySelectionVizProperties)
```

<a id="sym-258125"></a>

## UMeshTangentsTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 301 · function

```
void UMeshTangentsTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 301–322

```
303 Если (Settings->bCompareWithMikkt && Deviations.Num() > 0)
305   Объявляет — FToolDataVisualizer Visualizer;
306   Вызывает Visualizer.BeginFrame(RenderAPI)
307   Вызывает Visualizer.SetTransform(PreviewMesh->GetTransform())
308   Перебор — for (const FMikktDeviation& ErrorPt : Deviations)
310     Если (ErrorPt.MaxAngleDeg > Settings->CompareWithMikktThreshold)
312       Вызывает Visualizer.DrawPoint(ErrorPt.VertexPos, FLinearColor(0.95f, 0.05f, 0.05f), 4.0f * Settings->LineThickness, false)
313       Вызывает Visualizer.DrawLine<FVector3f>(ErrorPt.VertexPos, ErrorPt.VertexPos + Settings->LineLength * ErrorPt.MikktTangent, FLinearColor(0.95f, 0.05f, 0.05f), 2.0f * Settings->LineThickness, false)
314       Вызывает Visualizer.DrawLine<FVector3f>(ErrorPt.VertexPos, ErrorPt.VertexPos + Settings->LineLength * ErrorPt.MikktBitangent, FLinearColor(0.05f, 0.95f, 0.05f), 2.0f * Settings->LineThickness, false)
316       Вызывает Visualizer.DrawLine<FVector3f>(ErrorPt.VertexPos, ErrorPt.VertexPos + (1.1f * Settings->LineLength) * ErrorPt.OtherTangent, FLinearColor(0.95f, 0.50f, 0.05f), Settings->LineThickness, false)
317       Вызывает Visualizer.DrawLine<FVector3f>(ErrorPt.VertexPos, ErrorPt.VertexPos + (1.1f * Settings->LineLength) * ErrorPt.OtherBitangent, FLinearColor(0.05f, 0.95f, 0.95f), Settings->LineThickness, false)
320   Вызывает Visualizer.EndFrame()
```

<a id="sym-258126"></a>

## UMeshTangentsTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 325 · function

```
bool UMeshTangentsTool::CanAccept() const
```

AST · строки 325–328

```
327 Возвращает Super::CanAccept() && Compute->HaveValidResult()
```

<a id="sym-258127"></a>

## UMeshTangentsTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 331 · function

```
TUniquePtr<TGenericDataOperator<FMeshTangentsd>> UMeshTangentsTool::MakeNewOperator()
```

AST · строки 331–341

```
333 Объявляет — TUniquePtr<FCalculateTangentsOp> TangentsOp = MakeUnique<FCalculateTangentsOp>();
335 Записывает в TangentsOp->SourceMesh значение InputMesh
336 Записывает в TangentsOp->SourceTangents значение InitialTangents
337 Записывает в TangentsOp->CalculationMethod значение Settings->CalculationMethod
338 Записывает в TangentsOp->TargetUVLayer значение UVChannelProperties->GetSelectedChannelIndex(true /*use 0 on failure*/)
340 Возвращает TangentsOp
```

<a id="sym-258128"></a>

## UMeshTangentsTool::UpdateVisualization

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 344 · function

```
void UMeshTangentsTool::UpdateVisualization(bool bThicknessChanged,bool bLengthChanged)
```

AST · строки 344–369

```
346 Объявляет — ULineSetComponent* TangentLines = PreviewGeometry->FindLineSet(TEXT("Tangents"));
347 Объявляет — ULineSetComponent* NormalLines = PreviewGeometry->FindLineSet(TEXT("Normals"));
348 Если (TangentLines == nullptr || NormalLines == nullptr)
350   Завершает вызов без значения
353 Если (bThicknessChanged)
355   Объявляет — float Thickness = Settings->LineThickness;
356   Вызывает TangentLines->SetAllLinesThickness(Thickness)
357   Вызывает NormalLines->SetAllLinesThickness(Thickness)
360 Если (bLengthChanged)
362   Объявляет — float LineLength = Settings->LineLength;
363   Вызывает TangentLines->SetAllLinesLength(LineLength)
364   Вызывает NormalLines->SetAllLinesLength(LineLength)
367 Вызывает PreviewGeometry->SetLineSetVisibility(TEXT("Tangents"), Settings->bShowTangents)
368 Вызывает PreviewGeometry->SetLineSetVisibility(TEXT("Normals"), Settings->bShowNormals)
```

<a id="sym-258129"></a>

## UMeshTangentsTool::OnTangentsUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 372 · function

```
void UMeshTangentsTool::OnTangentsUpdated(const TUniquePtr<FMeshTangentsd> & NewResult)
```

AST · строки 372–433

```
374 Объявляет — const float LineLength = Settings->LineLength;
375 Объявляет — const float Thickness = Settings->LineThickness;
377 Объявляет — const TSet<int32> DegenerateTris = ComputeDegenerateTris();
380 Вызывает PreviewGeometry->CreateOrUpdateLineSet(TEXT("Tangents"), InputMesh->MaxTriangleID(), [&](int32 Index, TArray<FRenderableLine>& Lines) { bool bValid = InputMesh->IsTriangle(Index) && !DegenerateTris.Contains(Index); bool bIncludedTriangle = EditTriangles.IsEmpty() || EditTriangles.Contains(Index); if (bValid && bIncludedTriangle) { FIndex3i Vids = InputMesh->GetTriangle(Index); for (int j = 0; j < 3; ++j) { bool bIncludedVertex = EditVertices.IsEmpty() || EditVertices.Contains(Vids[j]); if (bIncludedVertex) { FVector3d Origin = InputMesh->GetVertex(Vids[j]); FVector3d Tangent, Bitangent; NewResult->GetPerTriangleTangent(Index, j, Tangent, Bitangent); Lines.Add(FRenderableLine((FVector)Origin, (FVector)Origin + LineLength * (FVector)Tangent, FColor(240,15,15), Thickness)); Lines.Add(FRenderableLine((FVector)Origin, (FVector)Origin + LineLength * (FVector)Bitangent, FColor(15,240,15), Thickness)); } } } }, 6)
407 Объявляет — const FDynamicMeshNormalOverlay* NormalOverlay = InputMesh->Attributes()->PrimaryNormals();
408 Вызывает PreviewGeometry->CreateOrUpdateLineSet(TEXT("Normals"), NormalOverlay->MaxElementID(), [&](int32 Index, TArray<FRenderableLine>& Lines) { if (NormalOverlay->IsElement(Index)) { int32 ParentVtx = NormalOverlay->GetParentVertex(Index); bool bIncluded = InputGeometrySelection.IsEmpty() || EditVertices.Contains(ParentVtx); if (bIncluded) { FVector3f Normal = NormalOverlay->GetElement(Index); FVector3f Origin = (FVector3f)InputMesh->GetVertex(ParentVtx); Lines.Add(FRenderableLine((FVector)Origin, (FVector)Origin + LineLength * (FVector)Normal, FColor(15,15,240), Thickness)); } } }, 1)
424 Вызывает ComputeMikkTDeviations(DegenerateTris)
426 Вызывает PreviewMesh->DeferredEditMesh([&](FDynamicMesh3& EditMesh) { CopyToOverlays(*NewResult, EditMesh); }, false)
430 Вызывает PreviewMesh->NotifyDeferredEditCompleted(UPreviewMesh::ERenderUpdateMode::FastUpdate, EMeshRenderAttributeFlags::VertexNormals, false)
432 Вызывает UpdateVisualization(false, false)
```

<a id="sym-258130"></a>

## UMeshTangentsTool::OnTangentsUpdated::__anon3e2197510d02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 382 · function

```
UMeshTangentsTool::OnTangentsUpdated::__anon3e2197510d02(int32 Index, TArray<FRenderableLine>& Lines)
```

Лямбда AST · строки 382–403

```
381 Захват лямбды — [&]
383 Объявляет — bool bValid = InputMesh->IsTriangle(Index) && !DegenerateTris.Contains(Index);
384 Объявляет — bool bIncludedTriangle = EditTriangles.IsEmpty() || EditTriangles.Contains(Index);
385 Если (bValid && bIncludedTriangle)
387   Объявляет — FIndex3i Vids = InputMesh->GetTriangle(Index);
388   Цикл — for (int j = 0; j < 3; ++j)
390     Объявляет — bool bIncludedVertex = EditVertices.IsEmpty() || EditVertices.Contains(Vids[j]);
391     Если (bIncludedVertex)
393       Объявляет — FVector3d Origin = InputMesh->GetVertex(Vids[j]);
395       Объявляет — FVector3d Tangent, Bitangent;
396       Вызывает NewResult->GetPerTriangleTangent(Index, j, Tangent, Bitangent)
398       Вызывает Lines.Add(FRenderableLine((FVector)Origin, (FVector)Origin + LineLength * (FVector)Tangent, FColor(240,15,15), Thickness))
399       Вызывает Lines.Add(FRenderableLine((FVector)Origin, (FVector)Origin + LineLength * (FVector)Bitangent, FColor(15,240,15), Thickness))
```

<a id="sym-258131"></a>

## UMeshTangentsTool::OnTangentsUpdated::__anon3e2197510e02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 410 · function

```
UMeshTangentsTool::OnTangentsUpdated::__anon3e2197510e02(int32 Index, TArray<FRenderableLine>& Lines)
```

Лямбда AST · строки 410–422

```
409 Захват лямбды — [&]
411 Если (NormalOverlay->IsElement(Index))
413   Объявляет — int32 ParentVtx = NormalOverlay->GetParentVertex(Index);
414   Объявляет — bool bIncluded = InputGeometrySelection.IsEmpty() || EditVertices.Contains(ParentVtx);
415   Если (bIncluded)
417     Объявляет — FVector3f Normal = NormalOverlay->GetElement(Index);
418     Объявляет — FVector3f Origin = (FVector3f)InputMesh->GetVertex(ParentVtx);
419     Вызывает Lines.Add(FRenderableLine((FVector)Origin, (FVector)Origin + LineLength * (FVector)Normal, FColor(15,15,240), Thickness))
```

<a id="sym-258132"></a>

## UMeshTangentsTool::OnTangentsUpdated::__anon3e2197510f02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 427 · function

```
UMeshTangentsTool::OnTangentsUpdated::__anon3e2197510f02(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 427–429

```
426 Захват лямбды — [&]
428 Вызывает CopyToOverlays(*NewResult, EditMesh)
```

<a id="sym-258133"></a>

## UMeshTangentsTool::CopyToOverlays

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 436 · function

```
void UMeshTangentsTool::CopyToOverlays(const FMeshTangentsd & Tangents,FDynamicMesh3 & Mesh)
```

AST · строки 436–476

```
438 Если (ensure(Mesh.HasAttributes()) == false || ensure(Mesh.Attributes()->NumNormalLayers() == 3) == false)
440   Завершает вызов без значения
443 Если (InputGeometrySelection.IsEmpty())
445   Вызывает Tangents.CopyToOverlays(Mesh)
447 Иначе
449   Объявляет — FDynamicMesh3 MeshCopy;
451   Объявляет — bool bCopyNormals = false;
452   Объявляет — bool bCopyColors = false;
453   Объявляет — bool bCopyUVs = false;
454   Объявляет — bool bCopyAttributes = true;
455   Вызывает MeshCopy.Copy(Mesh, bCopyNormals, bCopyColors, bCopyUVs, bCopyAttributes)
459   Вызывает Tangents.CopyToOverlays(MeshCopy)
462   Объявляет — FDynamicMeshEditor Editor(&Mesh);
463   Вызывает Editor.AppendElementSubset( &MeshCopy, EditTriangles, EditVertices, MeshCopy.Attributes()->PrimaryTangents(), Mesh.Attributes()->PrimaryTangents())
469   Вызывает Editor.AppendElementSubset( &MeshCopy, EditTriangles, EditVertices, MeshCopy.Attributes()->PrimaryBiTangents(), Mesh.Attributes()->PrimaryBiTangents())
```

<a id="sym-258134"></a>

## UMeshTangentsTool::ComputeDegenerateTris

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 478 · function

```
TSet<int32> UMeshTangentsTool::ComputeDegenerateTris() const
```

AST · строки 478–489

```
480 Объявляет — TSet<int32> DegenerateTris;
481 Если (!Settings->bShowDegenerates || (Settings->bCompareWithMikkt && Settings->CalculationMethod != EMeshTangentsType::MikkTSpace))
483   Объявляет — FMeshTangentsd DegenTangents(InputMesh.Get());
484   Объявляет — int32 UVLayer = UVChannelProperties->GetSelectedChannelIndex(true /*use 0 on failure*/);
485   Вызывает DegenTangents.ComputeTriangleTangents(InputMesh->Attributes()->GetUVLayer(UVLayer))
486   Записывает в DegenerateTris значение TSet<int32>(DegenTangents.GetDegenerateTris())
488 Возвращает DegenerateTris
```

<a id="sym-258135"></a>

## UMeshTangentsTool::ComputeMikkTDeviations

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshTangentsTool.cpp, строка 492 · function

```
void UMeshTangentsTool::ComputeMikkTDeviations(const TSet<int32> & DegenerateTris)
```

AST · строки 492–565

```
495 Вызывает Deviations.Reset()
496 Если (Settings->bCompareWithMikkt && Settings->CalculationMethod == EMeshTangentsType::FastMikkTSpace)
498   Объявляет — int32 UVLayer = UVChannelProperties->GetSelectedChannelIndex(true /*use 0 on failure*/);
500   Объявляет — FProgressCancel TmpCancel;
501   Объявляет — FCalculateTangentsOp MikktOp;
502   Записывает в MikktOp.SourceMesh значение InputMesh
503   Записывает в MikktOp.CalculationMethod значение EMeshTangentsType::MikkTSpace
504   Записывает в MikktOp.TargetUVLayer значение UVLayer
505   Вызывает MikktOp.CalculateResult(&TmpCancel)
506   Объявляет — TUniquePtr<FMeshTangentsd> MikktTangents = MikktOp.ExtractResult();
508   Объявляет — FCalculateTangentsOp NewOp;
509   Записывает в NewOp.SourceMesh значение InputMesh
510   Записывает в NewOp.CalculationMethod значение EMeshTangentsType::FastMikkTSpace
511   Записывает в NewOp.TargetUVLayer значение UVLayer
512   Вызывает NewOp.CalculateResult(&TmpCancel)
513   Объявляет — TUniquePtr<FMeshTangentsd> NewTangents = NewOp.ExtractResult();
515   Перебор — for (int32 Index : InputMesh->TriangleIndicesItr())
517     Объявляет — bool bValid = !DegenerateTris.Contains(Index);
518     Объявляет — bool bIncludedTriangle = EditTriangles.IsEmpty() || EditTriangles.Contains(Index);
519     Если (bValid && bIncludedTriangle)
521       Объявляет — FIndex3i Vids = InputMesh->GetTriangle(Index);
522       Цикл — for (int j = 0; j < 3; ++j)
524         Объявляет — bool bIncludedVertex = EditVertices.IsEmpty() || EditVertices.Contains(Vids[j]);
525         Если (bIncludedVertex)
527           Объявляет — FVector3f TangentMikkt, BitangentMikkt;
528           Вызывает MikktTangents->GetPerTriangleTangent<FVector3f, float>(Index, j, TangentMikkt, BitangentMikkt)
529           Вызывает UE::Geometry::Normalize(TangentMikkt)
530           Вызывает UE::Geometry::Normalize(BitangentMikkt)
531           Вызывает ensure(UE::Geometry::IsNormalized(TangentMikkt))
532           Вызывает ensure(UE::Geometry::IsNormalized(BitangentMikkt))
534           Объявляет — FVector3f TangentNew, BitangentNew;
535           Вызывает NewTangents->GetPerTriangleTangent<FVector3f, float>(Index, j, TangentNew, BitangentNew)
536           Вызывает UE::Geometry::Normalize(TangentNew)
537           Вызывает UE::Geometry::Normalize(BitangentNew)
538           Вызывает ensure(UE::Geometry::IsNormalized(TangentNew))
539           Вызывает ensure(UE::Geometry::IsNormalized(BitangentNew))
541           Объявляет — float TangentAngleDeg = UE::Geometry::AngleD(TangentMikkt, TangentNew);
542           Объявляет — float BiTangentAngleDeg = UE::Geometry::AngleD(BitangentMikkt, BitangentNew);
543           Объявляет — float MaxAngleDeg = FMathf::Max(TangentAngleDeg, BiTangentAngleDeg);
545           Если (MaxAngleDeg > 0.5f)
547             Объявляет — FMikktDeviation Deviation;
549             Записывает в Deviation.MaxAngleDeg значение MaxAngleDeg
550             Записывает в Deviation.TriangleID значение Index
551             Записывает в Deviation.TriVertIndex значение j
552             Записывает в Deviation.VertexPos значение (FVector3f)InputMesh->GetVertex(Vids[j])
553             Записывает в Deviation.MikktTangent значение TangentMikkt
554             Записывает в Deviation.MikktBitangent значение BitangentMikkt
555             Записывает в Deviation.OtherTangent значение TangentNew
556             Записывает в Deviation.OtherBitangent значение BitangentNew
558             Вызывает Deviations.Add(Deviation)
```

<a id="sym-258136"></a>

## UMeshToVolumeToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshToVolumeTool.cpp, строка 31 · function

```
bool UMeshToVolumeToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 31–35

```
34 Возвращает ToolBuilderUtil::CountSelectedActorsOfType<AVolume>(SceneState) == 0 && Super::CanBuildTool(SceneState)
```

<a id="sym-258137"></a>

## UMeshToVolumeToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshToVolumeTool.cpp, строка 37 · function

```
USingleSelectionMeshEditingTool * UMeshToVolumeToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 37–40

```
39 Возвращает NewObject<UMeshToVolumeTool>(SceneState.ToolManager)
```

<a id="sym-258138"></a>

## FCalculateVolumeOp::~FCalculateVolumeOp

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshToVolumeTool.cpp, строка 46 · function

```
FCalculateVolumeOp::~FCalculateVolumeOp()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-258139"></a>

## FCalculateVolumeOp::CalculateResult

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshToVolumeTool.cpp, строка 62 · function

```
void FCalculateVolumeOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 62–101

```
64 Если (Progress && Progress->Cancelled())
66   Завершает вызов без значения
69 Объявляет — auto SimplifyToMax = [this](FDynamicMesh3& Mesh, int32 TriangleCount) { FVolPresMeshSimplification Simplifier(&Mesh); Simplifier.SimplifyToTriangleCount(TriangleCount); };
75 Если (ConversionMode == EMeshToVolumeMode::MinimalPolygons)
77   Вызывает UE::Conversion::GetPolygonFaces(*SourceMesh, MeshToVolumeOptions, *Result)
79 Иначе
81   Записывает в bTooManyTriangles значение MeshToVolumeOptions.bAutoSimplify && (SourceMesh->TriangleCount() > MeshToVolumeOptions.MaxTriangles)
84   Если (Progress && Progress->Cancelled())
86     Завершает вызов без значения
89   Если (bTooManyTriangles)
91     Объявляет — FDynamicMesh3 LocalMesh = *SourceMesh;
92     Вызывает LocalMesh.DiscardAttributes()
93     Вызывает SimplifyToMax(LocalMesh, MeshToVolumeOptions.MaxTriangles)
94     Вызывает UE::Conversion::GetTriangleFaces(LocalMesh, *Result)
96   Иначе
98     Вызывает UE::Conversion::GetTriangleFaces(*SourceMesh, *Result)
```

<a id="sym-258140"></a>

## FCalculateVolumeOp::CalculateResult::__anon9a14d9480102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshToVolumeTool.cpp, строка 70 · function

```
FCalculateVolumeOp::CalculateResult::__anon9a14d9480102(FDynamicMesh3& Mesh, int32 TriangleCount)
```

Лямбда AST · строки 70–73

```
69 Захват лямбды — [this]
71 Объявляет — FVolPresMeshSimplification Simplifier(&Mesh);
72 Вызывает Simplifier.SimplifyToTriangleCount(TriangleCount)
```

<a id="sym-258141"></a>

## UMeshToVolumeTool::UMeshToVolumeTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshToVolumeTool.cpp, строка 108 · function

```
UMeshToVolumeTool::UMeshToVolumeTool()
```

AST · строки 108–111

```
110 Вызывает SetToolDisplayName(LOCTEXT("MeshToVolumeToolName", "Mesh To Volume"))
```

<a id="sym-258142"></a>

## UMeshToVolumeTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshToVolumeTool.cpp, строка 114 · function

```
void UMeshToVolumeTool::Setup()
```

AST · строки 114–192

```
116 Вызывает UInteractiveTool::Setup()
118 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this)
119 Записывает в PreviewMesh->bBuildSpatialDataStructure значение false
120 Вызывает PreviewMesh->CreateInWorld(UE::ToolTarget::GetTargetActor(Target)->GetWorld(), FTransform::Identity)
121 Вызывает PreviewMesh->SetTransform((FTransform)UE::ToolTarget::GetLocalToWorldTransform(Target))
122 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewMesh, nullptr)
124 Вызывает PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
125 Вызывает PreviewMesh->ReplaceMesh(UE::ToolTarget::GetDynamicMeshCopy(Target))
127 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
128 Вызывает PreviewMesh->SetMaterials(MaterialSet.Materials)
130 Записывает в InputMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>()
131 Вызывает InputMesh->Copy(*PreviewMesh->GetMesh())
133 Записывает в VolumeEdgesSet значение NewObject<ULineSetComponent>(PreviewMesh->GetRootComponent())
134 Вызывает VolumeEdgesSet->SetupAttachment(PreviewMesh->GetRootComponent())
135 Вызывает VolumeEdgesSet->SetLineMaterial(ToolSetupUtil::GetDefaultLineComponentMaterial(GetToolManager()))
136 Вызывает VolumeEdgesSet->RegisterComponent()
138 Вызывает UE::ToolTarget::HideSourceObject(Target)
140 Записывает в Settings значение NewObject<UMeshToVolumeToolProperties>(this)
141 Вызывает Settings->RestoreProperties(this)
142 Вызывает AddToolPropertySource(Settings)
144 Вызывает Settings->WatchProperty(Settings->ConversionMode, [this](EMeshToVolumeMode NewMode) { Compute->InvalidateResult(); })
146 Вызывает Settings->WatchProperty(Settings->bPreserveGroupBoundaries, [this](bool NewValue) { Compute->InvalidateResult(); })
148 Вызывает Settings->WatchProperty(Settings->bAutoSimplify, [this](bool NewValue) { Compute->InvalidateResult(); })
150 Вызывает Settings->WatchProperty(Settings->SimplifyMaxTriangles, [this](int32 NewValue) { Compute->InvalidateResult(); })
154 Записывает в HandleSourcesProperties значение NewObject<UOnAcceptHandleSourcesPropertiesSingle>(this)
155 Вызывает HandleSourcesProperties->RestoreProperties(this)
156 Вызывает AddToolPropertySource(HandleSourcesProperties)
158 Записывает в Compute значение MakeUnique<TGenericDataBackgroundCompute<FDynamicMeshFaceArray>>()
159 Вызывает Compute->Setup(this)
160 Вызывает Compute->OnResultUpdated.AddLambda([this](const TUniquePtr<FDynamicMeshFaceArray>& NewResult) { UpdateLineSet(*NewResult); })
164 Вызывает Compute->OnOpCompleted.AddLambda([this](const TGenericDataOperator<FDynamicMeshFaceArray>* UncastOp) { const FCalculateVolumeOp* Op = static_cast<const FCalculateVolumeOp*>(UncastOp); if (Op->bTooManyTriangles) { GetToolManager()->DisplayMessage( LOCTEXT("LargeFaceCount", "Mesh has large face count; output Volume representation has been automatically simplified"), EToolMessageLevel::UserWarning); } else { GetToolManager()->DisplayMessage({}, EToolMessageLevel::UserWarning); } })
178 Вызывает Compute->InvalidateResult()
181 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Convert a Static Mesh to a Volume, or update an existing Volume"), EToolMessageLevel::UserNotification)
186 Если (auto It = InputMesh->BoundaryEdgeIndicesItr(); It.begin() != It.end())
188   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OpenBoundaryEdges", "Input Mesh is non-Closed and may produce a broken Volume"), EToolMessageLevel::UserWarning)
```

<a id="sym-258143"></a>

## UMeshToVolumeTool::Setup::__anon9a14d9480202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshToVolumeTool.cpp, строка 145 · function

```
UMeshToVolumeTool::Setup::__anon9a14d9480202(EMeshToVolumeMode NewMode)
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — [this]
145 Вызывает Compute->InvalidateResult()
```

<a id="sym-258144"></a>

## UMeshToVolumeTool::Setup::__anon9a14d9480302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshToVolumeTool.cpp, строка 147 · function

```
UMeshToVolumeTool::Setup::__anon9a14d9480302(bool NewValue)
```

Лямбда AST · строки 147–147

```
147 Захват лямбды — [this]
147 Вызывает Compute->InvalidateResult()
```

<a id="sym-258145"></a>

## UMeshToVolumeTool::Setup::__anon9a14d9480402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshToVolumeTool.cpp, строка 149 · function

```
UMeshToVolumeTool::Setup::__anon9a14d9480402(bool NewValue)
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — [this]
149 Вызывает Compute->InvalidateResult()
```

<a id="sym-258146"></a>

## UMeshToVolumeTool::Setup::__anon9a14d9480502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshToVolumeTool.cpp, строка 151 · function

```
UMeshToVolumeTool::Setup::__anon9a14d9480502(int32 NewValue)
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — [this]
151 Вызывает Compute->InvalidateResult()
```

<a id="sym-258147"></a>

## UMeshToVolumeTool::Setup::__anon9a14d9480602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshToVolumeTool.cpp, строка 161 · function

```
UMeshToVolumeTool::Setup::__anon9a14d9480602(const TUniquePtr<FDynamicMeshFaceArray>& NewResult)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [this]
162 Вызывает UpdateLineSet(*NewResult)
```

<a id="sym-258148"></a>

## UMeshToVolumeTool::Setup::__anon9a14d9480702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshToVolumeTool.cpp, строка 165 · function

```
UMeshToVolumeTool::Setup::__anon9a14d9480702(const TGenericDataOperator<FDynamicMeshFaceArray>* UncastOp)
```

Лямбда AST · строки 165–177

```
164 Захват лямбды — [this]
166 Объявляет — const FCalculateVolumeOp* Op = static_cast<const FCalculateVolumeOp*>(UncastOp);
167 Если (Op->bTooManyTriangles)
169   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("LargeFaceCount", "Mesh has large face count; output Volume representation has been automatically simplified"), EToolMessageLevel::UserWarning)
173 Иначе
175   Вызывает GetToolManager()->DisplayMessage({}, EToolMessageLevel::UserWarning)
```

<a id="sym-258149"></a>

## UMeshToVolumeTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshToVolumeTool.cpp, строка 194 · function

```
void UMeshToVolumeTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 194–257

```
196 Вызывает Settings->SaveProperties(this)
197 Вызывает HandleSourcesProperties->SaveProperties(this)
199 Вызывает PreviewMesh->SetVisible(false)
200 Вызывает PreviewMesh->Disconnect()
201 Записывает в PreviewMesh значение nullptr
203 Вызывает UE::ToolTarget::ShowSourceObject(Target)
205 Если (ShutdownType == EToolShutdownType::Accept)
207   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("MeshToVolumeToolTransactionName", "Create Volume"))
209   Объявляет — AActor* TargetOwnerActor = UE::ToolTarget::GetTargetActor(Target);
210   Объявляет — UWorld* TargetOwnerWorld = TargetOwnerActor->GetWorld();
211   Объявляет — FTransform SetTransform = (FTransform)UE::ToolTarget::GetLocalToWorldTransform(Target);
213   Объявляет — AVolume* TargetVolume = nullptr;
215   Объявляет — const bool bHasTargetVolume = Settings->TargetVolume.IsValid();
216   Если (bHasTargetVolume == false)
218     Объявляет — FRotator Rotation(0.0f, 0.0f, 0.0f);
219     Объявляет — FActorSpawnParameters SpawnInfo;
220     Объявляет — FTransform NewActorTransform = FTransform::Identity;
221     Объявляет — UClass* VolumeClass = Settings->NewVolumeType.Get();
222     Если (VolumeClass)
224       Записывает в TargetVolume значение (AVolume*)TargetOwnerWorld->SpawnActor(VolumeClass, &NewActorTransform, SpawnInfo)
226     Иначе
228       Записывает в TargetVolume значение TargetOwnerWorld->SpawnActor<ABlockingVolume>(FVector::ZeroVector, Rotation, SpawnInfo)
230     Записывает в TargetVolume->BrushType значение EBrushType::Brush_Add
231     Объявляет — UModel* Model = NewObject<UModel>(TargetVolume);
232     Записывает в TargetVolume->Brush значение Model
233     Записывает в TargetVolume->GetBrushComponent()->Brush значение TargetVolume->Brush
235   Иначе
237     Записывает в TargetVolume значение Settings->TargetVolume.Get()
238     Записывает в SetTransform значение TargetVolume->GetActorTransform()
239     Вызывает TargetVolume->Modify(true)
240     Вызывает TargetVolume->GetBrushComponent()->Modify()
244   Объявляет — TUniquePtr<FDynamicMeshFaceArray> Faces = Compute->Shutdown();
245   Вызывает UE::Conversion::DynamicMeshToVolume(*InputMesh, *Faces, TargetVolume)
246   Вызывает TargetVolume->SetActorTransform(SetTransform)
247   Вызывает TargetVolume->PostEditChange()
249   Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), TargetVolume)
251   Объявляет — TArray<AActor*> Actors;
252   Вызывает Actors.Add(TargetOwnerActor)
253   Вызывает HandleSourcesProperties->ApplyMethod(Actors, GetToolManager())
255   Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-258150"></a>

## UMeshToVolumeTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshToVolumeTool.cpp, строка 259 · function

```
void UMeshToVolumeTool::OnTick(float DeltaTime)
```

Передаёт управление Compute->Tick с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает Compute->Tick(DeltaTime)
```

<a id="sym-258151"></a>

## UMeshToVolumeTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshToVolumeTool.cpp, строка 264 · function

```
void UMeshToVolumeTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 264–266

```
265 Пустое тело функции.
```

<a id="sym-258152"></a>

## UMeshToVolumeTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshToVolumeTool.cpp, строка 268 · function

```
bool UMeshToVolumeTool::CanAccept() const
```

AST · строки 268–271

```
270 Возвращает Super::CanAccept() && Compute->HaveValidResult()
```

<a id="sym-258153"></a>

## UMeshToVolumeTool::UpdateLineSet

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshToVolumeTool.cpp, строка 274 · function

```
void UMeshToVolumeTool::UpdateLineSet(FDynamicMeshFaceArray & FaceArr)
```

AST · строки 274–292

```
276 Объявляет — FColor BoundaryEdgeColor(240, 15, 15);
277 Объявляет — float BoundaryEdgeThickness = 0.5;
278 Объявляет — float BoundaryEdgeDepthBias = 2.0f;
280 Вызывает VolumeEdgesSet->Clear()
281 Перебор — for (const UE::Conversion::FDynamicMeshFace& Face : FaceArr)
283   Объявляет — int32 NumV = Face.BoundaryLoop.Num();
284   Цикл — for (int32 k = 0; k < NumV; ++k)
286     Вызывает VolumeEdgesSet->AddLine( (FVector)Face.BoundaryLoop[k], (FVector)Face.BoundaryLoop[(k+1)%NumV], BoundaryEdgeColor, BoundaryEdgeThickness, BoundaryEdgeDepthBias)
```

<a id="sym-258154"></a>

## UMeshToVolumeTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshToVolumeTool.cpp, строка 294 · function

```
TUniquePtr<UE::Geometry::TGenericDataOperator<FDynamicMeshFaceArray>> UMeshToVolumeTool::MakeNewOperator()
```

AST · строки 294–306

```
296 Объявляет — TUniquePtr<FCalculateVolumeOp> VolumeOp = MakeUnique<FCalculateVolumeOp>();
298 Записывает в VolumeOp->SourceMesh значение InputMesh
299 Записывает в VolumeOp->ConversionMode значение Settings->ConversionMode
301 Записывает в VolumeOp->MeshToVolumeOptions.bAutoSimplify значение Settings->bAutoSimplify
302 Записывает в VolumeOp->MeshToVolumeOptions.MaxTriangles значение Settings->SimplifyMaxTriangles
303 Записывает в VolumeOp->MeshToVolumeOptions.bRespectGroupBoundaries значение Settings->bPreserveGroupBoundaries
305 Возвращает VolumeOp
```

<a id="sym-258155"></a>

## FMeshVertexAttributePaintToolBrushOpBase::IgnoreZeroMovements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.cpp, строка 9 · function

```
bool FMeshVertexAttributePaintToolBrushOpBase::IgnoreZeroMovements() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 9–12

```
11 Возвращает true
```

<a id="sym-258156"></a>

## FMeshVertexAttributePaintToolEraseBrushOp::ApplyStampByVertices

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.cpp, строка 19 · function

```
void FMeshVertexAttributePaintToolEraseBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TFunctionRef<double (int32)> GetVertexWeightFunc,TArray<double> & InOutROIBuffer)
```

AST · строки 19–49

```
26 Объявляет — UMeshVertexAttributePaintToolEraseBrushOpProps* Props = GetPropertySetAs<UMeshVertexAttributePaintToolEraseBrushOpProps>();
27 Объявляет — const double EraseAttribute = (double)Props->GetAttribute();
32 Вызывает check(InOutROIBuffer.Num() == Vertices.Num())
34 Цикл — for (int32 k = 0; k < Vertices.Num(); ++k)
36   Если (bApplyRadiusLimit)
38     Объявляет — const FVector3d& StampPos = Stamp.LocalFrame.Origin;
39     Объявляет — const int32 VertIdx = Vertices[k];
40     Объявляет — const FVector3d VertexPos = Mesh->GetVertex(VertIdx);
41     Объявляет — const double DistanceSquared = (VertexPos - StampPos).SquaredLength();
42     Если (DistanceSquared >= Stamp.Radius * Stamp.Radius)
44       Переходит к следующей итерации — continue;
47   Записывает в InOutROIBuffer[k] значение EraseAttribute
```

<a id="sym-258157"></a>

## FMeshVertexAttributePaintToolSmoothBrushOp::ApplyStampByVertices

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.cpp, строка 56 · function

```
void FMeshVertexAttributePaintToolSmoothBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TFunctionRef<double (int32)> GetVertexWeightFunc,TArray<double> & InOutROIBuffer)
```

AST · строки 56–68

```
65 Объявляет — static const TArray<double> EmptySmoothEdgeWeights;
66 Объявляет — const TArray<double>& SmoothEdgeWeights = GetSmoothEdgeWeights ? GetSmoothEdgeWeights() : EmptySmoothEdgeWeights;
67 Вызывает ApplyStampByVerticesStatic(Mesh, Stamp, Vertices, GetVertexWeightFunc, SmoothEdgeWeights, InOutROIBuffer, bApplyRadiusLimit, Falloff)
```

<a id="sym-258158"></a>

## FMeshVertexAttributePaintToolSmoothBrushOp::ApplyStampByVerticesStatic

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.cpp, строка 71 · function

```
void FMeshVertexAttributePaintToolSmoothBrushOp::ApplyStampByVerticesStatic(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TFunctionRef<double (int32)> GetVertexWeightFunc,const TArray<double> & SmoothEdgeWeights,TArray<double> & InOutROIBuffer,bool bApplyRadiusLimit,TSharedPtr<FMeshSculptFallofFunc> FalloffFunc)
```

AST · строки 71–92

```
81 Объявляет — auto FalloffFunction = [&Stamp, &FalloffFunc](const FVector& Position) { if (FalloffFunc) { return (float)FalloffFunc->Evaluate(Stamp, Position); } return 1.0f; };
89 Вызывает FMeshVertexAttributePaintToolSmoothBrushOp::ApplyToVerticesStatic( Mesh, Vertices, GetVertexWeightFunc, SmoothEdgeWeights, InOutROIBuffer, Stamp.Power, bApplyRadiusLimit, Stamp.LocalFrame.Origin, Stamp.Radius, FalloffFunction)
```

<a id="sym-258159"></a>

## FMeshVertexAttributePaintToolSmoothBrushOp::ApplyStampByVerticesStatic::__anonc9ad39b30102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.cpp, строка 82 · function

```
FMeshVertexAttributePaintToolSmoothBrushOp::ApplyStampByVerticesStatic::__anonc9ad39b30102(const FVector& Position)
```

Лямбда AST · строки 82–88

```
81 Захват лямбды — [&Stamp, &FalloffFunc]
83 Если (FalloffFunc)
85   Возвращает (float)FalloffFunc->Evaluate(Stamp, Position)
87 Возвращает 1.0f
```

<a id="sym-258160"></a>

## FMeshVertexAttributePaintToolSmoothBrushOp::ApplyToVerticesStatic

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.cpp, строка 94 · function

```
void FMeshVertexAttributePaintToolSmoothBrushOp::ApplyToVerticesStatic(const FDynamicMesh3 * Mesh,const TArray<int32> & Vertices,TFunctionRef<double (int32)> GetVertexWeightFunc,const TArray<double> & SmoothEdgeWeights,TArray<double> & InOutROIBuffer,const double SmoothingFactor,bool bApplyRadiusLimit,const FVector Center,const float Radius,FalloffFunction FalloffFunc)
```

AST · строки 94–165

```
107 Объявляет — const int32 NumVertices = Vertices.Num();
108 Вызывает check(InOutROIBuffer.Num() == NumVertices)
111 Объявляет — const bool bUseSmoothEdgeWeights = (SmoothEdgeWeights.Num() > 0);
113 Вызывает ParallelFor(NumVertices, [&Vertices, &Mesh, &InOutROIBuffer, &GetVertexWeightFunc, &SmoothEdgeWeights, bUseSmoothEdgeWeights, bApplyRadiusLimit, &Center, &Radius, &SmoothingFactor, &FalloffFunc](int32 BufferIndex) { const int32 VertexIndex = Vertices[BufferIndex]; float FalloffScalar = 1.0; if (bApplyRadiusLimit) { const FVector3d VertexPos = Mesh->GetVertex(VertexIndex); const double DistanceSquared = (VertexPos - Center).SquaredLength(); if (DistanceSquared >= Radius * Radius) { return; } if (FalloffFunc) { FalloffScalar = FalloffFunc(VertexPos); } } // Cotan-weighted one-ring average. Cotan weights can be negative; clamp to keep the // operator on the simplex (mirrors SmoothBoneWeights.cpp / SmoothDynamicMeshAttributes.cpp). double WeightedSum = 0.0; double TotalWeight = 0.0; for (const int32 NeighborIndex : Mesh->VtxVerticesItr(VertexIndex)) { double EdgeWeight = 1.0; if (bUseSmoothEdgeWeights) { const int32 EdgeId = Mesh->FindEdge(VertexIndex, NeighborIndex); if (EdgeId == FDynamicMesh3::InvalidID || !SmoothEdgeWeights.IsValidIndex(EdgeId)) { continue; } EdgeWeight = FMath::Max(0.0, SmoothEdgeWeights[EdgeId]); if (EdgeWeight <= 0.0) { continue; } } WeightedSum += GetVertexWeightFunc(NeighborIndex) * EdgeWeight; TotalWeight += EdgeWeight; } const double CurrentValue = GetVertexWeightFunc(VertexIndex); const double OneRingAverage = (TotalWeight > 0.0) ? (WeightedSum / TotalWeight) : CurrentValue; const double NewValue = FMath::Lerp(CurrentValue, OneRingAverage, SmoothingFactor * FalloffScalar); InOutROIBuffer[BufferIndex] = FMath::Clamp(NewValue, 0.0, 1.0); }, EParallelForFlags::None )
```

<a id="sym-258161"></a>

## FMeshVertexAttributePaintToolSmoothBrushOp::ApplyToVerticesStatic::__anonc9ad39b30202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.cpp, строка 116 · function

```
FMeshVertexAttributePaintToolSmoothBrushOp::ApplyToVerticesStatic::__anonc9ad39b30202(int32 BufferIndex)
```

Лямбда AST · строки 116–162

```
114 Захват лямбды — [&Vertices, &Mesh, &InOutROIBuffer, &GetVertexWeightFunc, &SmoothEdgeWeights, bUseSmoothEdgeWeights, bApplyRadiusLimit, &Center, &Radius, &SmoothingFactor, &FalloffFunc]
117 Объявляет — const int32 VertexIndex = Vertices[BufferIndex];
119 Объявляет — float FalloffScalar = 1.0;
120 Если (bApplyRadiusLimit)
122   Объявляет — const FVector3d VertexPos = Mesh->GetVertex(VertexIndex);
123   Объявляет — const double DistanceSquared = (VertexPos - Center).SquaredLength();
124   Если (DistanceSquared >= Radius * Radius)
126     Завершает вызов без значения
128   Если (FalloffFunc)
130     Записывает в FalloffScalar значение FalloffFunc(VertexPos)
136 Объявляет — double WeightedSum = 0.0;
137 Объявляет — double TotalWeight = 0.0;
138 Перебор — for (const int32 NeighborIndex : Mesh->VtxVerticesItr(VertexIndex))
140   Объявляет — double EdgeWeight = 1.0;
141   Если (bUseSmoothEdgeWeights)
143     Объявляет — const int32 EdgeId = Mesh->FindEdge(VertexIndex, NeighborIndex);
144     Если (EdgeId == FDynamicMesh3::InvalidID || !SmoothEdgeWeights.IsValidIndex(EdgeId))
146       Переходит к следующей итерации — continue;
148     Записывает в EdgeWeight значение FMath::Max(0.0, SmoothEdgeWeights[EdgeId])
149     Если (EdgeWeight <= 0.0)
151       Переходит к следующей итерации — continue;
154   Обновляет WeightedSum операцией += с GetVertexWeightFunc(NeighborIndex) * EdgeWeight
155   Обновляет TotalWeight операцией += с EdgeWeight
158 Объявляет — const double CurrentValue = GetVertexWeightFunc(VertexIndex);
159 Объявляет — const double OneRingAverage = (TotalWeight > 0.0) ? (WeightedSum / TotalWeight) : CurrentValue;
160 Объявляет — const double NewValue = FMath::Lerp(CurrentValue, OneRingAverage, SmoothingFactor * FalloffScalar);
161 Записывает в InOutROIBuffer[BufferIndex] значение FMath::Clamp(NewValue, 0.0, 1.0)
```

<a id="sym-258162"></a>

## FMeshVertexAttributePaintToolPaintBrushOp::ApplyStampByVertices

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.cpp, строка 169 · function

```
void FMeshVertexAttributePaintToolPaintBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TFunctionRef<double (int32)> GetVertexWeightFunc,TArray<double> & InOutROIBuffer)
```

AST · строки 169–182

```
176 Вызывает check(InOutROIBuffer.Num() == Vertices.Num())
178 Если (UMeshVertexAttributePaintToolPaintBrushOpProps* Props = GetPropertySetAs<UMeshVertexAttributePaintToolPaintBrushOpProps>())
180   Вызывает ApplyStampByVerticesStatic(Mesh, Stamp, Vertices, GetVertexWeightFunc, InOutROIBuffer, Props->EditOperation, Props->GetAttribute(), bApplyRadiusLimit, Falloff)
```

<a id="sym-258163"></a>

## FMeshVertexAttributePaintToolPaintBrushOp::ApplyStampByVerticesStatic

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.cpp, строка 184 · function

```
void FMeshVertexAttributePaintToolPaintBrushOp::ApplyStampByVerticesStatic(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TFunctionRef<double (int32)> GetVertexWeightFunc,TArray<double> & InOutROIBuffer,EMeshVertexAttributePaintToolEditOperation EditOperation,const double ToolValue,bool bApplyRadiusLimit,TSharedPtr<FMeshSculptFallofFunc> FalloffFunc)
```

AST · строки 184–206

```
195 Объявляет — auto FalloffFunction = [&Stamp, &FalloffFunc](const FVector& Position) { if (FalloffFunc) { return (float)FalloffFunc->Evaluate(Stamp, Position); } return 1.0f; };
203 Вызывает FMeshVertexAttributePaintToolPaintBrushOp::ApplyToVerticesStatic( Mesh, Vertices, GetVertexWeightFunc, InOutROIBuffer, EditOperation, ToolValue, bApplyRadiusLimit, Stamp.LocalFrame.Origin, Stamp.Radius, FalloffFunction)
```

<a id="sym-258164"></a>

## FMeshVertexAttributePaintToolPaintBrushOp::ApplyStampByVerticesStatic::__anonc9ad39b30302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.cpp, строка 196 · function

```
FMeshVertexAttributePaintToolPaintBrushOp::ApplyStampByVerticesStatic::__anonc9ad39b30302(const FVector& Position)
```

Лямбда AST · строки 196–202

```
195 Захват лямбды — [&Stamp, &FalloffFunc]
197 Если (FalloffFunc)
199   Возвращает (float)FalloffFunc->Evaluate(Stamp, Position)
201 Возвращает 1.0f
```

<a id="sym-258165"></a>

## FMeshVertexAttributePaintToolPaintBrushOp::ApplyToVerticesStatic

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.cpp, строка 208 · function

```
void FMeshVertexAttributePaintToolPaintBrushOp::ApplyToVerticesStatic(const FDynamicMesh3 * Mesh,const TArray<int32> & Vertices,TFunctionRef<double (int32)> GetVertexWeightFunc,TArray<double> & InOutROIBuffer,EMeshVertexAttributePaintToolEditOperation EditOperation,const double ToolValue,bool bApplyRadiusLimit,const FVector Center,const float Radius,FalloffFunction FalloffFunc)
```

AST · строки 208–274

```
222 Вызывает ensure(EditOperation != EMeshVertexAttributePaintToolEditOperation::Relax)
224 Объявляет — const int32 NumVertices = Vertices.Num();
225 Вызывает check(InOutROIBuffer.Num() == NumVertices)
227 Вызывает ParallelFor(NumVertices, [bApplyRadiusLimit, ToolValue, EditOperation, &Center, &Radius, &Mesh, &Vertices, &InOutROIBuffer, &GetVertexWeightFunc, &FalloffFunc] (int32 BufferIndex) { const int32 VertexIndex = Vertices[BufferIndex]; const double CurrentValue = GetVertexWeightFunc(VertexIndex); float FalloffScalar = 1.0; if (bApplyRadiusLimit) { const FVector3d VertexPos = Mesh->GetVertex(VertexIndex); const double DistanceSquared = (VertexPos - Center).SquaredLength(); if (DistanceSquared >= Radius * Radius) { return; } if (FalloffFunc.IsSet()) { FalloffScalar = FalloffFunc(VertexPos); } } double NewValue = CurrentValue; switch (EditOperation) { case EMeshVertexAttributePaintToolEditOperation::Add: NewValue = CurrentValue + ToolValue; break; case EMeshVertexAttributePaintToolEditOperation::Replace: NewValue = ToolValue; break; case EMeshVertexAttributePaintToolEditOperation::Multiply: NewValue = CurrentValue * ToolValue; break; case EMeshVertexAttributePaintToolEditOperation::Invert: NewValue = 1.0 - CurrentValue; // no falloff break; case EMeshVertexAttributePaintToolEditOperation::Relax: ensure(false); // dispatch should happen upstream } NewValue = FMath::Lerp(CurrentValue, NewValue, (double)FalloffScalar); InOutROIBuffer[BufferIndex] = FMath::Clamp(NewValue, 0.0, 1.0); }, EParallelForFlags::None )
```

<a id="sym-258166"></a>

## FMeshVertexAttributePaintToolPaintBrushOp::ApplyToVerticesStatic::__anonc9ad39b30402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.cpp, строка 230 · function

```
FMeshVertexAttributePaintToolPaintBrushOp::ApplyToVerticesStatic::__anonc9ad39b30402(int32 BufferIndex)
```

Лямбда AST · строки 230–271

```
228 Захват лямбды — [bApplyRadiusLimit, ToolValue, EditOperation, &Center, &Radius, &Mesh, &Vertices, &InOutROIBuffer, &GetVertexWeightFunc, &FalloffFunc]
231 Объявляет — const int32 VertexIndex = Vertices[BufferIndex];
232 Объявляет — const double CurrentValue = GetVertexWeightFunc(VertexIndex);
234 Объявляет — float FalloffScalar = 1.0;
235 Если (bApplyRadiusLimit)
237   Объявляет — const FVector3d VertexPos = Mesh->GetVertex(VertexIndex);
238   Объявляет — const double DistanceSquared = (VertexPos - Center).SquaredLength();
239   Если (DistanceSquared >= Radius * Radius)
241     Завершает вызов без значения
243   Если (FalloffFunc.IsSet())
245     Записывает в FalloffScalar значение FalloffFunc(VertexPos)
249 Объявляет — double NewValue = CurrentValue;
251 Выбор ветви — switch (EditOperation)
253   Ветка EMeshVertexAttributePaintToolEditOperation::Add
254     Записывает в NewValue значение CurrentValue + ToolValue
255     Выходит из ближайшего цикла или switch — break;
256   Ветка EMeshVertexAttributePaintToolEditOperation::Replace
257     Записывает в NewValue значение ToolValue
258     Выходит из ближайшего цикла или switch — break;
259   Ветка EMeshVertexAttributePaintToolEditOperation::Multiply
260     Записывает в NewValue значение CurrentValue * ToolValue
261     Выходит из ближайшего цикла или switch — break;
262   Ветка EMeshVertexAttributePaintToolEditOperation::Invert
263     Записывает в NewValue значение 1.0 - CurrentValue
264     Выходит из ближайшего цикла или switch — break;
265   Ветка EMeshVertexAttributePaintToolEditOperation::Relax
266     Вызывает ensure(false)
269 Записывает в NewValue значение FMath::Lerp(CurrentValue, NewValue, (double)FalloffScalar)
270 Записывает в InOutROIBuffer[BufferIndex] значение FMath::Clamp(NewValue, 0.0, 1.0)
```

<a id="sym-258167"></a>

## FMeshVertexAttributePaintToolBrushOpBase::ApplyStamp

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 20 · function

```
void FMeshVertexAttributePaintToolBrushOpBase::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewColorsOut)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 20–27

```
26 Вызывает check(false)
```

<a id="sym-258168"></a>

## FMeshVertexAttributePaintToolBrushOpBase::ApplyStampByVertices

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 30 · prototype

```
void FMeshVertexAttributePaintToolBrushOpBase::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TFunctionRef<double (int32)> GetVertexWeightFunc,TArray<double> & InOutROIBuffer)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-258169"></a>

## FMeshVertexAttributePaintToolBrushOpBase::IgnoreZeroMovements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 40 · prototype

```
bool FMeshVertexAttributePaintToolBrushOpBase::IgnoreZeroMovements() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258155)

<a id="sym-258170"></a>

## UMeshVertexAttributePaintToolEraseBrushOpProps::GetAttribute

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 59 · function

```
double UMeshVertexAttributePaintToolEraseBrushOpProps::GetAttribute()
```

AST · строки 59–59

```
59 Возвращает AttributeValue
```

<a id="sym-258171"></a>

## UMeshVertexAttributePaintToolEraseBrushOpProps::GetFalloff

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 61 · function

```
float UMeshVertexAttributePaintToolEraseBrushOpProps::GetFalloff()
```

AST · строки 61–61

```
61 Возвращает 0.0f
```

<a id="sym-258172"></a>

## FMeshVertexAttributePaintToolEraseBrushOp::ApplyStampByVertices

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 70 · prototype

```
void FMeshVertexAttributePaintToolEraseBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TFunctionRef<double (int32)> GetVertexWeightFunc,TArray<double> & InOutROIBuffer)
```

[Разбор связанной реализации](symbols-0259.md#sym-258156)

<a id="sym-258173"></a>

## UMeshVertexAttributePaintToolSmoothBrushOpProps::GetStrength

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 100 · function

```
float UMeshVertexAttributePaintToolSmoothBrushOpProps::GetStrength()
```

AST · строки 100–100

```
100 Возвращает Strength
```

<a id="sym-258174"></a>

## UMeshVertexAttributePaintToolSmoothBrushOpProps::SetStrength

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 101 · function

```
void UMeshVertexAttributePaintToolSmoothBrushOpProps::SetStrength(float NewStrength)
```

Выполняет присваивание Strength из NewStrength. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–101

```
101 Записывает в Strength значение NewStrength
```

<a id="sym-258175"></a>

## UMeshVertexAttributePaintToolSmoothBrushOpProps::GetFalloff

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 103 · function

```
float UMeshVertexAttributePaintToolSmoothBrushOpProps::GetFalloff()
```

AST · строки 103–103

```
103 Возвращает Falloff
```

<a id="sym-258176"></a>

## FMeshVertexAttributePaintToolSmoothBrushOp::ApplyStampByVertices

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 114 · prototype

```
void FMeshVertexAttributePaintToolSmoothBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TFunctionRef<double (int32)> GetVertexWeightFunc,TArray<double> & InOutROIBuffer)
```

[Разбор связанной реализации](symbols-0259.md#sym-258157)

<a id="sym-258177"></a>

## FMeshVertexAttributePaintToolSmoothBrushOp::ApplyStampByVerticesStatic

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 121 · prototype

```
void FMeshVertexAttributePaintToolSmoothBrushOp::ApplyStampByVerticesStatic(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TFunctionRef<double (int32)> GetVertexWeightFunc,const TArray<double> & SmoothEdgeWeights,TArray<double> & InOutROIBuffer,bool bApplyRadiusLimit,TSharedPtr<FMeshSculptFallofFunc> FalloffFunc={})
```

[Разбор связанной реализации](symbols-0259.md#sym-258158)

<a id="sym-258178"></a>

## FMeshVertexAttributePaintToolSmoothBrushOp::ApplyToVerticesStatic

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 131 · prototype

```
void FMeshVertexAttributePaintToolSmoothBrushOp::ApplyToVerticesStatic(const FDynamicMesh3 * Mesh,const TArray<int32> & Vertices,TFunctionRef<double (int32)> GetVertexWeightFunc,const TArray<double> & SmoothEdgeWeights,TArray<double> & InOutROIBuffer,const double SmoothingFactor,bool bApplyRadiusLimit,const FVector Center,const float Radius,FalloffFunction FalloffFunc={})
```

[Разбор связанной реализации](symbols-0259.md#sym-258160)

<a id="sym-258179"></a>

## UMeshVertexAttributePaintToolPaintBrushOpProps::GetAttribute

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 163 · function

```
double UMeshVertexAttributePaintToolPaintBrushOpProps::GetAttribute()
```

AST · строки 163–163

```
163 Возвращает AttributeValue
```

<a id="sym-258180"></a>

## UMeshVertexAttributePaintToolPaintBrushOpProps::GetStrength

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 164 · function

```
float UMeshVertexAttributePaintToolPaintBrushOpProps::GetStrength()
```

AST · строки 164–164

```
164 Возвращает Strength
```

<a id="sym-258181"></a>

## UMeshVertexAttributePaintToolPaintBrushOpProps::SetStrength

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 165 · function

```
void UMeshVertexAttributePaintToolPaintBrushOpProps::SetStrength(float NewStrength)
```

Выполняет присваивание Strength из NewStrength. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–165

```
165 Записывает в Strength значение NewStrength
```

<a id="sym-258182"></a>

## UMeshVertexAttributePaintToolPaintBrushOpProps::SetFalloff

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 167 · function

```
void UMeshVertexAttributePaintToolPaintBrushOpProps::SetFalloff(float NewFalloff)
```

AST · строки 167–167

```
167 Записывает в Falloff значение FMath::Clamp(NewFalloff, 0.f, 1.f)
```

<a id="sym-258183"></a>

## UMeshVertexAttributePaintToolPaintBrushOpProps::GetFalloff

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 168 · function

```
float UMeshVertexAttributePaintToolPaintBrushOpProps::GetFalloff()
```

AST · строки 168–168

```
168 Возвращает Falloff
```

<a id="sym-258184"></a>

## FMeshVertexAttributePaintToolPaintBrushOp::ApplyStampByVertices

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 177 · prototype

```
void FMeshVertexAttributePaintToolPaintBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TFunctionRef<double (int32)> GetVertexWeightFunc,TArray<double> & InOutROIBuffer)
```

[Разбор связанной реализации](symbols-0259.md#sym-258162)

<a id="sym-258185"></a>

## FMeshVertexAttributePaintToolPaintBrushOp::ApplyStampByVerticesStatic

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 184 · prototype

```
void FMeshVertexAttributePaintToolPaintBrushOp::ApplyStampByVerticesStatic(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TFunctionRef<double (int32)> GetVertexWeightFunc,TArray<double> & InOutROIBuffer,EMeshVertexAttributePaintToolEditOperation EditOperation,const double ToolValue,bool bApplyRadiusLimit,TSharedPtr<FMeshSculptFallofFunc> FalloffFunc={})
```

[Разбор связанной реализации](symbols-0259.md#sym-258163)

<a id="sym-258186"></a>

## FMeshVertexAttributePaintToolPaintBrushOp::ApplyToVerticesStatic

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintBrushOps.h, строка 195 · prototype

```
void FMeshVertexAttributePaintToolPaintBrushOp::ApplyToVerticesStatic(const FDynamicMesh3 * Mesh,const TArray<int32> & Vertices,TFunctionRef<double (int32)> GetVertexWeightFunc,TArray<double> & InOutROIBuffer,EMeshVertexAttributePaintToolEditOperation EditOperation,const double ToolValue,bool bApplyRadiusLimit,const FVector Center,const float Radius,FalloffFunction FalloffFunc={})
```

[Разбор связанной реализации](symbols-0259.md#sym-258165)

<a id="sym-258187"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 46 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMeshVertexAttributePaintToolBase,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-258188"></a>

## UE::MeshVertexAttributePaintToolBase::Private::ShowEditorMessage

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 63 · function

```
void UE::MeshVertexAttributePaintToolBase::Private::ShowEditorMessage(ELogVerbosity::Type InMessageType,const FText & InMessage)
```

AST · строки 63–85

```
65 Объявляет — FNotificationInfo Notification(InMessage);
66 Записывает в Notification.bUseSuccessFailIcons значение true
67 Записывает в Notification.ExpireDuration значение 5.0f
69 Объявляет — SNotificationItem::ECompletionState State = SNotificationItem::CS_Success;
71 Выбор ветви — switch (InMessageType)
73   Ветка ELogVerbosity::Warning
74     Вызывает UE_LOGF(LogMeshVertexAttributePaintToolBase, Warning, "%ls", *InMessage.ToString())
75     Выходит из ближайшего цикла или switch — break;
76   Ветка ELogVerbosity::Error
77     Записывает в State значение SNotificationItem::CS_Fail
78     Вызывает UE_LOGF(LogMeshVertexAttributePaintToolBase, Error, "%ls", *InMessage.ToString())
79     Выходит из ближайшего цикла или switch — break;
80   Ветка default
81     Выходит из ближайшего цикла или switch — break;
84 Вызывает FSlateNotificationManager::Get().AddNotification(Notification)->SetCompletionState(State)
```

<a id="sym-258189"></a>

## UE::MeshVertexAttributePaintToolBase::Private::FMeshChange::FMeshChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 93 · function

```
UE::MeshVertexAttributePaintToolBase::Private::FMeshChange::FMeshChange(TUniquePtr<UE::Geometry::FDynamicMeshChange> DynamicMeshChangeIn)
```

AST · строки 93–97

```
93 Инициализирует — : DynamicMeshChange(MoveTemp(DynamicMeshChangeIn))
96 Вызывает ensure(DynamicMeshChange)
```

<a id="sym-258190"></a>

## UE::MeshVertexAttributePaintToolBase::Private::FMeshChange::Apply

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 99 · function

```
void UE::MeshVertexAttributePaintToolBase::Private::FMeshChange::Apply(UObject * Object)
```

AST · строки 99–106

```
101 Объявляет — UDynamicMesh* ToolDynamicMesh = CastChecked<UDynamicMesh>(Object);
102 Вызывает ToolDynamicMesh->EditMesh([this](FDynamicMesh3& InMesh) { DynamicMeshChange->Apply(&InMesh, false); })
```

<a id="sym-258191"></a>

## UE::MeshVertexAttributePaintToolBase::Private::FMeshChange::Apply::__anonc0e1fbf60102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 103 · function

```
UE::MeshVertexAttributePaintToolBase::Private::FMeshChange::Apply::__anonc0e1fbf60102(FDynamicMesh3& InMesh)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [this]
104 Вызывает DynamicMeshChange->Apply(&InMesh, false)
```

<a id="sym-258192"></a>

## UE::MeshVertexAttributePaintToolBase::Private::FMeshChange::Revert

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 108 · function

```
void UE::MeshVertexAttributePaintToolBase::Private::FMeshChange::Revert(UObject * Object)
```

AST · строки 108–115

```
110 Объявляет — UDynamicMesh* ToolDynamicMesh = CastChecked<UDynamicMesh>(Object);
111 Вызывает ToolDynamicMesh->EditMesh([this](FDynamicMesh3& InMesh) { DynamicMeshChange->Apply(&InMesh, true); })
```

<a id="sym-258193"></a>

## UE::MeshVertexAttributePaintToolBase::Private::FMeshChange::Revert::__anonc0e1fbf60202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 112 · function

```
UE::MeshVertexAttributePaintToolBase::Private::FMeshChange::Revert::__anonc0e1fbf60202(FDynamicMesh3& InMesh)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [this]
113 Вызывает DynamicMeshChange->Apply(&InMesh, true)
```

<a id="sym-258194"></a>

## UE::MeshVertexAttributePaintToolBase::Private::FMeshChange::ToString

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 117 · function

```
FString UE::MeshVertexAttributePaintToolBase::Private::FMeshChange::ToString() const
```

Возвращает результат TEXT с аргументами "MeshVertexAttributePaintToolMeshChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает TEXT("MeshVertexAttributePaintToolMeshChange")
```

<a id="sym-258195"></a>

## UE::MeshVertexAttributePaintToolBase::Private::FStrokeAccumulator::Begin

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 158 · function

```
void UE::MeshVertexAttributePaintToolBase::Private::FStrokeAccumulator::Begin(EMode InMode,FMeshVertexAttributePaintToolData & InVertexData)
```

AST · строки 158–168

```
160 Вызывает ensure(!bActive)
161 Записывает в bActive значение true
162 Записывает в Mode значение InMode
163 Записывает в VertexData значение &InVertexData
164 Если (Mode == EMode::GatedByMaxFalloff)
166   Вызывает MaxFalloffPerVertex.SetNumZeroed(VertexData->GetNumVerts())
```

<a id="sym-258196"></a>

## UE::MeshVertexAttributePaintToolBase::Private::FStrokeAccumulator::End

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 170 · function

```
void UE::MeshVertexAttributePaintToolBase::Private::FStrokeAccumulator::End()
```

AST · строки 170–176

```
172 Записывает в bActive значение false
173 Записывает в VertexData значение nullptr
174 Вызывает MaxFalloffPerVertex.Reset()
175 Вызывает PreStampScratch.Reset()
```

<a id="sym-258197"></a>

## UE::MeshVertexAttributePaintToolBase::Private::FStrokeAccumulator::MakeVertexWeightFunc

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 178 · function

```
TFunction<double (int32)> UE::MeshVertexAttributePaintToolBase::Private::FStrokeAccumulator::MakeVertexWeightFunc() const
```

AST · строки 178–193

```
180 Если (Mode == EMode::GatedByMaxFalloff)
182   Возвращает [this](int32 V) -> double { return VertexData->GetPreChangeValue(V); }
189 Возвращает [this](int32 V) -> double { return VertexData->GetValue(V); }
```

<a id="sym-258198"></a>

## UE::MeshVertexAttributePaintToolBase::Private::FStrokeAccumulator::MakeVertexWeightFunc::__anonc0e1fbf60302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 183 · function

```
double UE::MeshVertexAttributePaintToolBase::Private::FStrokeAccumulator::MakeVertexWeightFunc::__anonc0e1fbf60302(int32 V)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — [this]
184 Возвращает VertexData->GetPreChangeValue(V)
```

<a id="sym-258199"></a>

## UE::MeshVertexAttributePaintToolBase::Private::FStrokeAccumulator::MakeVertexWeightFunc::__anonc0e1fbf60402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 190 · function

```
double UE::MeshVertexAttributePaintToolBase::Private::FStrokeAccumulator::MakeVertexWeightFunc::__anonc0e1fbf60402(int32 V)
```

Лямбда AST · строки 190–192

```
189 Захват лямбды — [this]
191 Возвращает VertexData->GetValue(V)
```

<a id="sym-258200"></a>

## UE::MeshVertexAttributePaintToolBase::Private::FStrokeAccumulator::PrepareStampInput

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 195 · function

```
void UE::MeshVertexAttributePaintToolBase::Private::FStrokeAccumulator::PrepareStampInput(const TArray<int32> & VertexROI,const TArray<double> & ROIBuffer)
```

AST · строки 195–201

```
197 Если (Mode == EMode::GatedByMaxFalloff)
199   Записывает в PreStampScratch значение ROIBuffer
```

<a id="sym-258201"></a>

## UE::MeshVertexAttributePaintToolBase::Private::FStrokeAccumulator::FinalizeStampOutput

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 204 · function

```
void UE::MeshVertexAttributePaintToolBase::Private::FStrokeAccumulator::FinalizeStampOutput(const TArray<int32> & VertexROI,TArray<double> & ROIBuffer,TFunctionRef<float (int32 VertexIndex)> ComputeFalloff)
```

AST · строки 204–238

```
209 Если (Mode != EMode::GatedByMaxFalloff)
214   Завершает вызов без значения
217 Объявляет — const int32 NumVerts = VertexROI.Num();
218 Цикл — for (int32 i = 0; i < NumVerts; ++i)
220   Объявляет — const int32 V = VertexROI[i];
221   Если (!MaxFalloffPerVertex.IsValidIndex(V))
223     Записывает в ROIBuffer[i] значение PreStampScratch[i]
224     Переходит к следующей итерации — continue;
226   Объявляет — const float StampFalloff = ComputeFalloff(V);
227   Объявляет — float& Max = MaxFalloffPerVertex[V];
228   Если (StampFalloff > Max)
230     Записывает в Max значение StampFalloff
233   Иначе
235     Записывает в ROIBuffer[i] значение PreStampScratch[i]
```

<a id="sym-258202"></a>

## UMeshVertexAttributePaintToolProperties::UMeshVertexAttributePaintToolProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 265 · function

```
UMeshVertexAttributePaintToolProperties::UMeshVertexAttributePaintToolProperties()
```

AST · строки 265–281

```
266 Инициализирует — : UInteractiveToolPropertySet()
268 Вызывает LoadConfig()
270 Если (DisplayProperties.ColorRamp.IsEmpty())
272   Вызывает CreateDefaultColorRamp()
275 Объявляет — constexpr bool bOnlyRGB = true;
276 Вызывает DisplayProperties.GreyScaleColorRamp.SetColorAtTime(0.0f, FLinearColor::Black, bOnlyRGB)
277 Вызывает DisplayProperties.GreyScaleColorRamp.SetColorAtTime(1.0f, FLinearColor::White, bOnlyRGB)
279 Вызывает DisplayProperties.WhiteColorRamp.SetColorAtTime(0.0f, FLinearColor::White, bOnlyRGB)
280 Вызывает DisplayProperties.WhiteColorRamp.SetColorAtTime(1.0f, FLinearColor::White, bOnlyRGB)
```

<a id="sym-258203"></a>

## UMeshVertexAttributePaintToolProperties::CreateDefaultColorRamp

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 283 · function

```
void UMeshVertexAttributePaintToolProperties::CreateDefaultColorRamp()
```

Передаёт управление ResetColorRamp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает ResetColorRamp()
```

<a id="sym-258204"></a>

## UMeshVertexAttributePaintToolProperties::ResetColorRamp

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 289 · function

```
void UMeshVertexAttributePaintToolProperties::ResetColorRamp()
```

AST · строки 289–312

```
291 Объявляет — constexpr FLinearColor HeatMapColors[] = { FLinearColor(0.8f, 0.4f, 0.8f), // Purple FLinearColor(0.0f, 0.0f, 0.5f), // Dark Blue FLinearColor(0.2f, 0.2f, 1.0f), // Light Blue FLinearColor(0.0f, 1.0f, 0.0f), // Green FLinearColor(1.0f, 1.0f, 0.0f), // Yellow FLinearColor(1.0f, 0.65f, 0.0f), // Orange FLinearColor(1.0f, 0.0f, 0.0f, 0.0f), // Red };
301 Объявляет — constexpr int32 NumColors = sizeof(HeatMapColors) / sizeof(FLinearColor);
302 Вызывает ensure(NumColors > 1)
305 Вызывает DisplayProperties.ColorRamp.Reset()
306 Цикл — for (int32 Index = 0; Index < NumColors; ++Index)
308   Объявляет — const float Time = (float)Index / ((float)NumColors - 1.f);
309   Вызывает DisplayProperties.ColorRamp.SetColorAtTime(Time, HeatMapColors[Index], /*bOnlyRGB*/true)
311 Вызывает DisplayProperties.ColorRamp.GetCurves()[3].CurveToEdit->AddKey(0.f, 1.f)
```

<a id="sym-258205"></a>

## UMeshVertexAttributePaintToolProperties::GetBrushConfig

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 314 · function

```
const FMeshVertexAttributePaintToolBrushConfig & UMeshVertexAttributePaintToolProperties::GetBrushConfig(EMeshVertexAttributePaintToolEditOperation BrushMode) const
```

Границы Ctags · строки 314–336

```
316 Объявляет — static FMeshVertexAttributePaintToolBrushConfig DefaultConfig;
318 Выбор ветви — switch (BrushMode)
320   Ветка EMeshVertexAttributePaintToolEditOperation::Add
321     Возвращает BrushConfigAdd
323   Ветка EMeshVertexAttributePaintToolEditOperation::Replace
324     Возвращает BrushConfigReplace
326   Ветка EMeshVertexAttributePaintToolEditOperation::Multiply
327     Возвращает BrushConfigMultiply
329   Ветка EMeshVertexAttributePaintToolEditOperation::Relax
330     Возвращает BrushConfigRelax
332   Ветка EMeshVertexAttributePaintToolEditOperation::Invert
333   Ветка default
334     Возвращает DefaultConfig
335 Операция — ;
```

<a id="sym-258206"></a>

## UMeshVertexAttributePaintToolProperties::SetBrushConfig

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 338 · function

```
void UMeshVertexAttributePaintToolProperties::SetBrushConfig(EMeshVertexAttributePaintToolEditOperation BrushMode,const FMeshVertexAttributePaintToolBrushConfig & BrushConfig)
```

AST · строки 338–363

```
340 Выбор ветви — switch (BrushMode)
342   Ветка EMeshVertexAttributePaintToolEditOperation::Add
343     Записывает в BrushConfigAdd значение BrushConfig
344     Выходит из ближайшего цикла или switch — break;
346   Ветка EMeshVertexAttributePaintToolEditOperation::Replace
347     Записывает в BrushConfigReplace значение BrushConfig
348     Выходит из ближайшего цикла или switch — break;
350   Ветка EMeshVertexAttributePaintToolEditOperation::Multiply
351     Записывает в BrushConfigMultiply значение BrushConfig
352     Выходит из ближайшего цикла или switch — break;
354   Ветка EMeshVertexAttributePaintToolEditOperation::Relax
355     Записывает в BrushConfigRelax значение BrushConfig
356     Выходит из ближайшего цикла или switch — break;
358   Ветка EMeshVertexAttributePaintToolEditOperation::Invert
359   Ветка default
361     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-258207"></a>

## FMeshVertexAttributePaintToolData::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 371 · function

```
void FMeshVertexAttributePaintToolData::Setup(UDynamicMesh * InToolDynamicMesh,int32 InInitialAttributeIndex)
```

AST · строки 371–376

```
373 Записывает в ToolDynamicMesh значение InToolDynamicMesh
375 Вызывает SetAttributeToEdit(InInitialAttributeIndex)
```

<a id="sym-258208"></a>

## FMeshVertexAttributePaintToolData::SetAttributeToEdit

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 379 · function

```
bool FMeshVertexAttributePaintToolData::SetAttributeToEdit(int32 InNewAttributeIndex)
```

AST · строки 379–413

```
381 Объявляет — using namespace UE::Geometry;
383 Если (!ToolDynamicMesh.IsValid())
385   Возвращает false
388 Объявляет — bool bSuccess = true;
389 Вызывает ToolDynamicMesh->ProcessMesh([&bSuccess, InNewAttributeIndex](const FDynamicMesh3& InMesh) { const FDynamicMeshAttributeSet* Attributes = InMesh.Attributes(); if (!Attributes) { bSuccess = false; return; } if (InNewAttributeIndex < 0 || InNewAttributeIndex >= Attributes->NumWeightLayers()) { bSuccess = false; return; } })
406 Если (bSuccess)
408   Записывает в AttributeIndex значение InNewAttributeIndex
409   Вызывает SyncPreChangeWeightsToCurrentWeights()
412 Возвращает bSuccess
```

<a id="sym-258209"></a>

## FMeshVertexAttributePaintToolData::SetAttributeToEdit::__anonc0e1fbf60502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 390 · function

```
FMeshVertexAttributePaintToolData::SetAttributeToEdit::__anonc0e1fbf60502(const FDynamicMesh3& InMesh)
```

Лямбда AST · строки 390–404

```
389 Захват лямбды — [&bSuccess, InNewAttributeIndex]
391 Объявляет — const FDynamicMeshAttributeSet* Attributes = InMesh.Attributes();
393 Если (!Attributes)
395   Записывает в bSuccess значение false
396   Завершает вызов без значения
399 Если (InNewAttributeIndex < 0 || InNewAttributeIndex >= Attributes->NumWeightLayers())
401   Записывает в bSuccess значение false
402   Завершает вызов без значения
```

<a id="sym-258210"></a>

## FMeshVertexAttributePaintToolData::SyncPreChangeWeightsToCurrentWeights

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 415 · function

```
void FMeshVertexAttributePaintToolData::SyncPreChangeWeightsToCurrentWeights()
```

Передаёт управление SnapshotAllValues с аргументами PreChangeWeights. Сам вызов записан как отдельная инструкция.

AST · строки 415–418

```
417 Вызывает SnapshotAllValues(PreChangeWeights)
```

<a id="sym-258211"></a>

## FMeshVertexAttributePaintToolData::BeginChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 420 · function

```
void FMeshVertexAttributePaintToolData::BeginChange()
```

AST · строки 420–432

```
422 Если (!IsValid())
424   Завершает вызов без значения
426 Вызывает ensure(ActiveWeightEditChangeTracker == nullptr)
427 Вызывает ToolDynamicMesh->ProcessMesh([this](const FDynamicMesh3& InMesh) { ActiveWeightEditChangeTracker = MakeUnique<UE::Geometry::FDynamicMeshChangeTracker>(&InMesh); ActiveWeightEditChangeTracker->BeginChange(); })
```

<a id="sym-258212"></a>

## FMeshVertexAttributePaintToolData::BeginChange::__anonc0e1fbf60602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 428 · function

```
FMeshVertexAttributePaintToolData::BeginChange::__anonc0e1fbf60602(const FDynamicMesh3& InMesh)
```

Лямбда AST · строки 428–431

```
427 Захват лямбды — [this]
429 Записывает в ActiveWeightEditChangeTracker значение MakeUnique<UE::Geometry::FDynamicMeshChangeTracker>(&InMesh)
430 Вызывает ActiveWeightEditChangeTracker->BeginChange()
```

<a id="sym-258213"></a>

## FMeshVertexAttributePaintToolData::EndChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 434 · function

```
TUniquePtr<UE::MeshVertexAttributePaintToolBase::Private::FMeshChange> FMeshVertexAttributePaintToolData::EndChange()
```

AST · строки 434–454

```
436 Если (!IsValid())
438   Возвращает {}
441 Если (!ensure(ActiveWeightEditChangeTracker))
443   Возвращает {}
446 Объявляет — TUniquePtr<UE::Geometry::FDynamicMeshChange> EditResult = ActiveWeightEditChangeTracker->EndChange();
448 Объявляет — using namespace UE::MeshVertexAttributePaintToolBase;
449 Объявляет — TUniquePtr<Private::FMeshChange> MeshChange = MakeUnique<Private::FMeshChange>(MoveTemp(EditResult));
451 Записывает в ActiveWeightEditChangeTracker значение nullptr
453 Возвращает MoveTemp(MeshChange)
```

<a id="sym-258214"></a>

## FMeshVertexAttributePaintToolData::CancelChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 456 · function

```
void FMeshVertexAttributePaintToolData::CancelChange()
```

AST · строки 456–468

```
458 Если (!IsValid())
460   Завершает вызов без значения
463 Если (ensure(ActiveWeightEditChangeTracker))
465   Вызывает ActiveWeightEditChangeTracker->EndChange()
466   Записывает в ActiveWeightEditChangeTracker значение nullptr
```

<a id="sym-258215"></a>

## FMeshVertexAttributePaintToolData::IsValid

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 470 · function

```
bool FMeshVertexAttributePaintToolData::IsValid() const
```

Результат определяет оператор != для левого операнда AttributeIndex и правого операнда INDEX_NONE.

AST · строки 470–473

```
472 Возвращает AttributeIndex != INDEX_NONE
```

<a id="sym-258216"></a>

## FMeshVertexAttributePaintToolData::GetPreChangeValue

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 475 · function

```
float FMeshVertexAttributePaintToolData::GetPreChangeValue(int32 VertexIdx) const
```

AST · строки 475–482

```
477 Если (!IsValid() || !ensure(PreChangeWeights.IsValidIndex(VertexIdx)))
479   Возвращает 0.f
481 Возвращает PreChangeWeights[VertexIdx]
```

<a id="sym-258217"></a>

## FMeshVertexAttributePaintToolData::GetValue

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 484 · function

```
float FMeshVertexAttributePaintToolData::GetValue(int32 VertexIdx) const
```

AST · строки 484–504

```
486 Если (!IsValid())
488   Возвращает 0.f
491 Объявляет — float Value = 0.f;
493 Объявляет — using namespace UE::Geometry;
494 Вызывает ToolDynamicMesh->ProcessMesh([this, VertexIdx, &Value](const FDynamicMesh3& InMesh) { const FDynamicMeshWeightAttribute* ActiveWeightMap = InMesh.Attributes()->GetWeightLayer(AttributeIndex); if (VertexIdx != IndexConstants::InvalidID) { ActiveWeightMap->GetValue(VertexIdx, &Value); } })
503 Возвращает Value
```

<a id="sym-258218"></a>

## FMeshVertexAttributePaintToolData::GetValue::__anonc0e1fbf60702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 495 · function

```
FMeshVertexAttributePaintToolData::GetValue::__anonc0e1fbf60702(const FDynamicMesh3& InMesh)
```

Лямбда AST · строки 495–501

```
494 Захват лямбды — [this, VertexIdx, &Value]
496 Объявляет — const FDynamicMeshWeightAttribute* ActiveWeightMap = InMesh.Attributes()->GetWeightLayer(AttributeIndex);
497 Если (VertexIdx != IndexConstants::InvalidID)
499   Вызывает ActiveWeightMap->GetValue(VertexIdx, &Value)
```

<a id="sym-258219"></a>

## FMeshVertexAttributePaintToolData::GetAverageValue

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 506 · function

```
float FMeshVertexAttributePaintToolData::GetAverageValue(const TArray<int32> & Vertices) const
```

AST · строки 506–541

```
508 Если (!IsValid())
510   Возвращает 0.f
513 Объявляет — double AverageValue = 0.f;
515 Объявляет — using namespace UE::Geometry;
516 Вызывает ToolDynamicMesh->ProcessMesh([&AverageValue, this, &Vertices](const FDynamicMesh3& InMesh) { const FDynamicMeshWeightAttribute* ActiveWeightMap = InMesh.Attributes()->GetWeightLayer(AttributeIndex); if (ActiveWeightMap) { int32 NumValidValues = 0; for (int32 VertexIdx : Vertices) { if (VertexIdx != IndexConstants::InvalidID) { float Value = 0.0f; ActiveWeightMap->GetValue(VertexIdx, &Value); AverageValue += (double)Value; ++NumValidValues; } } if (NumValidValues > 0) { AverageValue = AverageValue / (double)NumValidValues; } } })
540 Возвращает (float)AverageValue
```

<a id="sym-258220"></a>

## FMeshVertexAttributePaintToolData::GetAverageValue::__anonc0e1fbf60802

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 517 · function

```
FMeshVertexAttributePaintToolData::GetAverageValue::__anonc0e1fbf60802(const FDynamicMesh3& InMesh)
```

Лямбда AST · строки 517–538

```
516 Захват лямбды — [&AverageValue, this, &Vertices]
518 Объявляет — const FDynamicMeshWeightAttribute* ActiveWeightMap = InMesh.Attributes()->GetWeightLayer(AttributeIndex);
520 Если (ActiveWeightMap)
522   Объявляет — int32 NumValidValues = 0;
523   Перебор — for (int32 VertexIdx : Vertices)
525     Если (VertexIdx != IndexConstants::InvalidID)
527       Объявляет — float Value = 0.0f;
528       Вызывает ActiveWeightMap->GetValue(VertexIdx, &Value)
529       Обновляет AverageValue операцией += с (double)Value
530       Операция — ++NumValidValues
533   Если (NumValidValues > 0)
535     Записывает в AverageValue значение AverageValue / (double)NumValidValues
```

<a id="sym-258221"></a>

## FMeshVertexAttributePaintToolData::SetValue

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 543 · function

```
void FMeshVertexAttributePaintToolData::SetValue(int32 VertexIdx,float Value)
```

AST · строки 543–564

```
545 Если (!IsValid())
547   Завершает вызов без значения
550 Объявляет — using namespace UE::Geometry;
551 Вызывает ToolDynamicMesh->EditMesh([this, VertexIdx, Value](FDynamicMesh3& InMesh) { FDynamicMeshWeightAttribute* ActiveWeightMap = InMesh.Attributes()->GetWeightLayer(AttributeIndex); if (ActiveWeightEditChangeTracker) { ActiveWeightEditChangeTracker->SaveVertexOneRingTriangles(VertexIdx, true); } if (VertexIdx != IndexConstants::InvalidID) { ActiveWeightMap->SetValue(VertexIdx, &Value); } })
```

<a id="sym-258222"></a>

## FMeshVertexAttributePaintToolData::SetValue::__anonc0e1fbf60902

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 552 · function

```
FMeshVertexAttributePaintToolData::SetValue::__anonc0e1fbf60902(FDynamicMesh3& InMesh)
```

Лямбда AST · строки 552–563

```
551 Захват лямбды — [this, VertexIdx, Value]
553 Объявляет — FDynamicMeshWeightAttribute* ActiveWeightMap = InMesh.Attributes()->GetWeightLayer(AttributeIndex);
554 Если (ActiveWeightEditChangeTracker)
556   Вызывает ActiveWeightEditChangeTracker->SaveVertexOneRingTriangles(VertexIdx, true)
559 Если (VertexIdx != IndexConstants::InvalidID)
561   Вызывает ActiveWeightMap->SetValue(VertexIdx, &Value)
```

<a id="sym-258223"></a>

## FMeshVertexAttributePaintToolData::SnapshotAllValues

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 566 · function

```
void FMeshVertexAttributePaintToolData::SnapshotAllValues(TArray<float> & OutSnapshot) const
```

AST · строки 566–592

```
568 Вызывает OutSnapshot.Reset()
569 Если (!IsValid())
571   Завершает вызов без значения
574 Объявляет — using namespace UE::Geometry;
575 Вызывает ToolDynamicMesh->ProcessMesh([this, &OutSnapshot](const FDynamicMesh3& InMesh) { const FDynamicMeshWeightAttribute* ActiveWeightMap = InMesh.Attributes()->GetWeightLayer(AttributeIndex); if (!ActiveWeightMap) { return; } const int32 MaxVID = InMesh.MaxVertexID(); OutSnapshot.SetNumZeroed(MaxVID); for (int32 V = 0; V < MaxVID; ++V) { if (InMesh.IsVertex(V)) { ActiveWeightMap->GetValue(V, &OutSnapshot[V]); } } })
```

<a id="sym-258224"></a>

## FMeshVertexAttributePaintToolData::SnapshotAllValues::__anonc0e1fbf60a02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 576 · function

```
FMeshVertexAttributePaintToolData::SnapshotAllValues::__anonc0e1fbf60a02(const FDynamicMesh3& InMesh)
```

Лямбда AST · строки 576–591

```
575 Захват лямбды — [this, &OutSnapshot]
577 Объявляет — const FDynamicMeshWeightAttribute* ActiveWeightMap = InMesh.Attributes()->GetWeightLayer(AttributeIndex);
578 Если (!ActiveWeightMap)
580   Завершает вызов без значения
582 Объявляет — const int32 MaxVID = InMesh.MaxVertexID();
583 Вызывает OutSnapshot.SetNumZeroed(MaxVID)
584 Цикл — for (int32 V = 0; V < MaxVID; ++V)
586   Если (InMesh.IsVertex(V))
588     Вызывает ActiveWeightMap->GetValue(V, &OutSnapshot[V])
```

<a id="sym-258225"></a>

## UMeshVertexAttributePaintToolBase::UMeshVertexAttributePaintToolBase

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 600 · function

```
UMeshVertexAttributePaintToolBase::UMeshVertexAttributePaintToolBase()
```

AST · строки 600–603

```
601 Инициализирует — : StrokeAccumulator(MakeShared<UE::MeshVertexAttributePaintToolBase::Private::FStrokeAccumulator>())
602 Пустое тело функции.
```

<a id="sym-258226"></a>

## UMeshVertexAttributePaintToolBase::~UMeshVertexAttributePaintToolBase

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 605 · prototype

```
UMeshVertexAttributePaintToolBase::~UMeshVertexAttributePaintToolBase()
```

Явное объявление · строки 605–605

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-258227"></a>

## UMeshVertexAttributePaintToolBase::GetSculptMeshComponent

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 607 · function

```
UBaseDynamicMeshComponent * UMeshVertexAttributePaintToolBase::GetSculptMeshComponent()
```

AST · строки 607–610

```
609 Возвращает PreviewMesh ? Cast<UBaseDynamicMeshComponent>(PreviewMesh->GetRootComponent()) : nullptr
```

<a id="sym-258228"></a>

## UMeshVertexAttributePaintToolBase::SetupBrushEditBehaviorSetup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 612 · function

```
void UMeshVertexAttributePaintToolBase::SetupBrushEditBehaviorSetup(ULocalTwoAxisPropertyEditInputBehavior & OutBehavior)
```

AST · строки 612–647

```
618 Записывает в OutBehavior.HorizontalProperty.GetValueFunc значение [this]() { return GetCurrentBrushRadius(); }
619 Записывает в OutBehavior.HorizontalProperty.SetValueFunc значение [this](float NewValue) { SetBrushRadius(NewValue); }
620 Записывает в OutBehavior.HorizontalProperty.MutateDeltaFunc значение [this](float Delta) { // Scale delta if brush size is in world units. //return Delta * (BrushProperties->BrushSize.SizeType == EBrushToolSizeType::World ? (CameraState.Position - LastBrushFrameWorld.Origin).Length() : 1.f); return Delta * (CameraState.Position - LastBrushFrameWorld.Origin).Length(); }
626 Записывает в OutBehavior.HorizontalProperty.Name значение LOCTEXT("BrushRadius", "Radius")
627 Записывает в OutBehavior.HorizontalProperty.bEnabled значение true
631 Записывает в OutBehavior.VerticalProperty.GetValueFunc значение [this]() { return ToolProperties->BrushProperties.AttributeValue; }
636 Записывает в OutBehavior.VerticalProperty.SetValueFunc значение [this](float NewValue) { ToolProperties->BrushProperties.AttributeValue = FMath::Min(1.0f, FMath::Max(NewValue, 0.f)); #if WITH_EDITOR FPropertyChangedEvent PropertyChangedEvent(FMeshVertexAttributePaintToolBrushProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMeshVertexAttributePaintToolBrushProperties, AttributeValue))); ToolProperties->PostEditChangeProperty(PropertyChangedEvent); #endif }
644 Записывает в OutBehavior.VerticalProperty.Name значение LOCTEXT("AttributeValue", "Value")
645 Записывает в OutBehavior.VerticalProperty.EditRate значение 0.005f
646 Записывает в OutBehavior.VerticalProperty.bEnabled значение true
```

<a id="sym-258229"></a>

## UMeshVertexAttributePaintToolBase::SetupBrushEditBehaviorSetup::__anonc0e1fbf60b02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 618 · function

```
UMeshVertexAttributePaintToolBase::SetupBrushEditBehaviorSetup::__anonc0e1fbf60b02()
```

Лямбда AST · строки 618–618

```
618 Захват лямбды — [this]
618 Возвращает GetCurrentBrushRadius()
```

<a id="sym-258230"></a>

## UMeshVertexAttributePaintToolBase::SetupBrushEditBehaviorSetup::__anonc0e1fbf60c02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 619 · function

```
UMeshVertexAttributePaintToolBase::SetupBrushEditBehaviorSetup::__anonc0e1fbf60c02(float NewValue)
```

Лямбда AST · строки 619–619

```
619 Захват лямбды — [this]
619 Вызывает SetBrushRadius(NewValue)
```

<a id="sym-258231"></a>

## UMeshVertexAttributePaintToolBase::SetupBrushEditBehaviorSetup::__anonc0e1fbf60d02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 621 · function

```
UMeshVertexAttributePaintToolBase::SetupBrushEditBehaviorSetup::__anonc0e1fbf60d02(float Delta)
```

Лямбда AST · строки 621–625

```
620 Захват лямбды — [this]
624 Возвращает Delta * (CameraState.Position - LastBrushFrameWorld.Origin).Length()
```

<a id="sym-258232"></a>

## UMeshVertexAttributePaintToolBase::SetupBrushEditBehaviorSetup::__anonc0e1fbf60e02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 632 · function

```
UMeshVertexAttributePaintToolBase::SetupBrushEditBehaviorSetup::__anonc0e1fbf60e02()
```

Лямбда AST · строки 632–634

```
631 Захват лямбды — [this]
633 Возвращает ToolProperties->BrushProperties.AttributeValue
```

<a id="sym-258233"></a>

## UMeshVertexAttributePaintToolBase::SetupBrushEditBehaviorSetup::__anonc0e1fbf60f02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 637 · function

```
UMeshVertexAttributePaintToolBase::SetupBrushEditBehaviorSetup::__anonc0e1fbf60f02(float NewValue)
```

Лямбда AST · строки 637–643

```
636 Захват лямбды — [this]
638 Записывает в ToolProperties->BrushProperties.AttributeValue значение FMath::Min(1.0f, FMath::Max(NewValue, 0.f))
639 Ветка препроцессора — #if WITH_EDITOR
640   Объявляет — FPropertyChangedEvent PropertyChangedEvent(FMeshVertexAttributePaintToolBrushProperties::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMeshVertexAttributePaintToolBrushProperties, AttributeValue)));
641   Вызывает ToolProperties->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-258234"></a>

## UMeshVertexAttributePaintToolBase::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 649 · function

```
void UMeshVertexAttributePaintToolBase::Setup()
```

AST · строки 649–865

```
651 Записывает в MinimumBrushAdaptiveSizeRatio значение 0.001
653 Вызывает UMeshSculptToolBase::Setup()
656 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Paint Weight Maps"))
659 Вызывает UE::ToolTarget::HideSourceObject(Target)
663 Объявляет — FGetMeshParameters GetMeshParams;
664 Записывает в GetMeshParams.bWantMeshTangents значение true
665 Объявляет — FDynamicMesh3 DynamicMeshCopy = UE::ToolTarget::GetDynamicMeshCopy(Target, GetMeshParams);
667 Записывает в ToolDynamicMesh значение NewObject<UDynamicMesh>()
668 Вызывает ToolDynamicMesh->SetMesh(MoveTemp(DynamicMeshCopy))
671 Вызывает ToolDynamicMesh->EditMesh([this](FDynamicMesh3& InMesh) { int32 InitialAttributeIndex = INDEX_NONE; // give derived class a chance to customize the tool mesh and decide which attribute to paint into first if (SetupToolMesh(InMesh, InitialAttributeIndex)) { VertexData.Setup(ToolDynamicMesh, InitialAttributeIndex); } })
682 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this)
683 Вызывает PreviewMesh->CreateInWorld(TargetWorld, FTransform::Identity)
684 Вызывает PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
685 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewMesh, Target)
686 Вызывает ToolDynamicMesh->ProcessMesh([this](const FDynamicMesh3& InToolMesh) { PreviewMesh->ReplaceMesh(InToolMesh); })
692 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
693 Вызывает PreviewMesh->SetMaterials(MaterialSet.Materials)
697 Объявляет — UBaseDynamicMeshComponent* PreviewDynaMeshComponent = GetSculptMeshComponent();
701 Записывает в InitialTargetTransform значение UE::ToolTarget::GetLocalToWorldTransform(Target)
702 Объявляет — FVector3d WorldTranslation = InitialTargetTransform.GetTranslation();
703 Объявляет — UE::Geometry::FQuaterniond WorldRotation = InitialTargetTransform.GetRotation();
706 Объявляет — UE::Geometry::FTransformSRT3d BakedTransform;
707 Вызывает BakedTransform.SetScale(InitialTargetTransform.GetScale())
708 Вызывает BakedTransform.ClampMinimumScale(0.01)
710 Вызывает PreviewDynaMeshComponent->ApplyTransform(BakedTransform, false)
711 Записывает в CurTargetTransform значение InitialTargetTransform
712 Вызывает CurTargetTransform.SetScale(FVector3d::One())
713 Вызывает PreviewDynaMeshComponent->SetWorldTransform((FTransform)CurTargetTransform)
716 Объявляет — FDynamicMesh3* PreviewDynaMesh = GetSculptMesh();
717 Вызывает check(PreviewDynaMesh)
718 Вызывает PreviewDynaMesh->EnableVertexColors(FVector3f::One())
719 Вызывает PreviewDynaMesh->Attributes()->EnablePrimaryColors()
720 Вызывает PreviewDynaMesh->Attributes()->PrimaryColors()->CreatePerVertex(0.f)
721 Записывает в MeshLocalBounds значение PreviewDynaMesh->GetBounds(true)
723 Объявляет — TFuture<void> PrecomputeFuture = Async(UE::MeshVertexAttributePaintToolBase::Private::WeightPaintToolAsyncExecTarget, [this]() { PrecomputeSeamEdges(); });
728 Объявляет — TFuture<void> OctreeFuture = Async(UE::MeshVertexAttributePaintToolBase::Private::WeightPaintToolAsyncExecTarget, [this, &PreviewDynaMesh]() { RebuildOctree(); });
734 Записывает в MeshSelector значение NewObject<UToolMeshSelector>(this)
735 Объявляет — auto OnSelectionChangedLambda = [this]() { /*OnSelectionModified();*/ };
736 Вызывает MeshSelector->InitialSetup(TargetWorld, this, OnSelectionChangedLambda)
737 Вызывает MeshSelector->SetMesh(PreviewMesh, PreviewMesh->GetTransform())
740 Вызывает UMeshSculptToolBase::InitializeBrushSizeRange(MeshLocalBounds)
743 Записывает в ToolProperties значение NewObject<UMeshVertexAttributePaintToolProperties>(this)
745 Вызывает ToolProperties->RestoreProperties(this)
746 Вызывает ToolProperties->DisplayProperties.ColorRamp.OnColorCurveChangedDelegate.AddUObject(this, &UMeshVertexAttributePaintToolBase::OnColorRampChanged)
748 Вызывает AddToolPropertySource(ToolProperties)
751 Вызывает MeshSelector->SetComponentSelectionMode(ToolProperties->SelectionProperties.ComponentSelectionMode)
752 Вызывает MeshSelector->SetSelectionTool(EMeshSelectorTool::Marquee)
753 Вызывает MeshSelector->GetSelectionMechanic()->SetSelectionDragToolUpdateType(ESelectionDragToolUpdateType::OnTickAndRelease)
755 Вызывает InitializeIndicator()
756 Вызывает InitializeMirrorIndicator()
759 Вызывает AddToolPropertySource(UMeshSculptToolBase::BrushProperties)
760 Вызывает SetToolPropertySourceEnabled(UMeshSculptToolBase::BrushProperties, false)
761 Записывает в UMeshSculptToolBase::BrushProperties->bShowPerBrushProps значение false
762 Записывает в UMeshSculptToolBase::BrushProperties->bShowFalloff значение true
763 Записывает в UMeshSculptToolBase::BrushProperties->bShowLazyness значение false
764 Записывает в UMeshSculptToolBase::BrushProperties->FlowRate значение 0.0f
765 Вызывает CalculateBrushRadius()
767 Записывает в PaintBrushOpProperties значение NewObject<UMeshVertexAttributePaintToolPaintBrushOpProps>(this)
768 Вызывает RegisterBrushType(PaintBrushId, LOCTEXT("Paint", "Paint"), MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { return MakeUnique<FMeshVertexAttributePaintToolPaintBrushOp>(); }), PaintBrushOpProperties)
773 Записывает в SmoothBrushOpProperties значение NewObject<UMeshVertexAttributePaintToolSmoothBrushOpProps>(this)
775 Объявляет — auto MakeSmoothBrushOpFactory = [this]() { return MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { TUniquePtr<FMeshVertexAttributePaintToolSmoothBrushOp> SmoothOp = MakeUnique<FMeshVertexAttributePaintToolSmoothBrushOp>(); SmoothOp->GetSmoothEdgeWeights = [WeakTool = TWeakObjectPtr<UMeshVertexAttributePaintToolBase>(this)]() -> const TArray<double>& { static const TArray<double> Empty; if (UMeshVertexAttributePaintToolBase* Tool = WeakTool.Get()) { return Tool->CotangentEdgeWeights; } return Empty; }; return SmoothOp; }); };
793 Вызывает RegisterBrushType(SmoothBrushId, LOCTEXT("RelaxBrushType", "Relax"), MakeSmoothBrushOpFactory(), SmoothBrushOpProperties)
794 Вызывает RegisterSecondaryBrushType(SmoothBrushId, LOCTEXT("SecondaryRelaxBrushType", "Relax"), MakeSmoothBrushOpFactory(), SmoothBrushOpProperties)
796 Вызывает AddToolPropertySource(UMeshSculptToolBase::ViewProperties)
797 Вызывает SetToolPropertySourceEnabled(UMeshSculptToolBase::ViewProperties, false)
799 Вызывает AddToolPropertySource(UMeshSculptToolBase::GizmoProperties)
800 Вызывает SetToolPropertySourceEnabled(UMeshSculptToolBase::GizmoProperties, false)
803 Вызывает UMeshSculptToolBase::OnCompleteSetup()
806 Вызывает UpdateBrushType(ToolProperties->BrushProperties.BrushMode)
809 Записывает в MeshElementsDisplay значение NewObject<UMeshElementsVisualizer>(this)
811 Вызывает MeshElementsDisplay->CreateInWorld(TargetWorld, PreviewMesh->GetTransform())
812 Если (ensure(MeshElementsDisplay->Settings))
814   Записывает в MeshElementsDisplay->Settings->bShowBorders значение ToolProperties->DisplayProperties.bShowBorders
815   Записывает в MeshElementsDisplay->Settings->bShowUVSeams значение ToolProperties->DisplayProperties.bShowUVSeams
816   Записывает в MeshElementsDisplay->Settings->bShowNormalSeams значение ToolProperties->DisplayProperties.bShowNormalSeams
817   Записывает в MeshElementsDisplay->Settings->bShowTangentSeams значение ToolProperties->DisplayProperties.bShowTangentSeams
818   Записывает в MeshElementsDisplay->Settings->bShowColorSeams значение ToolProperties->DisplayProperties.bShowColorSeams
819   Записывает в MeshElementsDisplay->Settings->ThicknessScale значение ToolProperties->DisplayProperties.ThicknessScale
820   Записывает в MeshElementsDisplay->Settings->WireframeColor значение ToolProperties->DisplayProperties.WireframeColor
821   Записывает в MeshElementsDisplay->Settings->BoundaryEdgeColor значение ToolProperties->DisplayProperties.BoundaryEdgeColor
822   Записывает в MeshElementsDisplay->Settings->UVSeamColor значение ToolProperties->DisplayProperties.UVSeamColor
823   Записывает в MeshElementsDisplay->Settings->NormalSeamColor значение ToolProperties->DisplayProperties.NormalSeamColor
824   Записывает в MeshElementsDisplay->Settings->TangentSeamColor значение ToolProperties->DisplayProperties.TangentSeamColor
825   Записывает в MeshElementsDisplay->Settings->ColorSeamColor значение ToolProperties->DisplayProperties.ColorSeamColor
826   Записывает в MeshElementsDisplay->Settings->bShowGroupBoundaries значение ToolProperties->DisplayProperties.bShowGroupBoundaries
827   Записывает в MeshElementsDisplay->Settings->GroupBoundaryColor значение ToolProperties->DisplayProperties.GroupBoundaryColor
828   Записывает в MeshElementsDisplay->Settings->DepthBias значение ToolProperties->DisplayProperties.DepthBias
829   Вызывает AddToolPropertySource(MeshElementsDisplay->Settings)
831 Вызывает MeshElementsDisplay->SetMeshAccessFunction([this](UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc) { ProcessFunc(*GetSculptMesh()); })
836 Вызывает SetViewPropertiesEnabled(false)
838 Вызывает UpdateMaterialMode(ToolProperties->DisplayProperties.ColorMode == EMeshVertexAttributePaintToolColorMode::FullMaterial ? EMeshEditingMaterialModes::ExistingMaterial : EMeshEditingMaterialModes::VertexColor)
841 Вызывает UpdateWireframeVisibility(false)
842 Вызывает UpdateFlatShadingSetting(false)
844 Вызывает PrecomputeFuture.Wait()
845 Вызывает OctreeFuture.Wait()
847 Если (FDynamicMesh3* SculptMesh = GetSculptMesh())
849   Вызывает UE::MeshDeformation::ConstructEdgeCotanWeightsDataArray(*SculptMesh, CotangentEdgeWeights)
853 Вызывает UpdatePreview()
855 Вызывает LoadBrushConfig(ToolProperties->BrushProperties.BrushMode)
856 Вызывает SetBrushMode(ToolProperties->BrushProperties.BrushMode)
858 Если (ToolProperties->bSyncBrushRadiusAcrossModes)
860   Вызывает ToolProperties->SetSharedBrushSize(GetBrushAdaptiveSize())
863 Вызывает SetPrimaryFalloffType(EMeshSculptFalloffType::Smooth)
```

<a id="sym-258235"></a>

## UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61002

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 672 · function

```
UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61002(FDynamicMesh3& InMesh)
```

Лямбда AST · строки 672–679

```
671 Захват лямбды — [this]
673 Объявляет — int32 InitialAttributeIndex = INDEX_NONE;
675 Если (SetupToolMesh(InMesh, InitialAttributeIndex))
677   Вызывает VertexData.Setup(ToolDynamicMesh, InitialAttributeIndex)
```

<a id="sym-258236"></a>

## UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 687 · function

```
UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61102(const FDynamicMesh3& InToolMesh)
```

Лямбда AST · строки 687–689

```
686 Захват лямбды — [this]
688 Вызывает PreviewMesh->ReplaceMesh(InToolMesh)
```

<a id="sym-258237"></a>

## UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 724 · function

```
UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61202()
```

Лямбда AST · строки 724–726

```
723 Захват лямбды — [this]
725 Вызывает PrecomputeSeamEdges()
```

<a id="sym-258238"></a>

## UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 729 · function

```
UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61302()
```

Лямбда AST · строки 729–731

```
728 Захват лямбды — [this, &PreviewDynaMesh]
730 Вызывает RebuildOctree()
```

<a id="sym-258239"></a>

## UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 735 · function

```
UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61402()
```

Лямбда AST · строки 735–735

```
735 Захват лямбды — [this]
735 Пустое тело функции.
```

<a id="sym-258240"></a>

## UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 769 · function

```
UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61502()
```

Лямбда AST · строки 769–769

```
769 Захват лямбды — [this]
769 Возвращает MakeUnique<FMeshVertexAttributePaintToolPaintBrushOp>()
```

<a id="sym-258241"></a>

## UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 776 · function

```
UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61602()
```

Лямбда AST · строки 776–791

```
775 Захват лямбды — [this]
777 Возвращает MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { TUniquePtr<FMeshVertexAttributePaintToolSmoothBrushOp> SmoothOp = MakeUnique<FMeshVertexAttributePaintToolSmoothBrushOp>(); SmoothOp->GetSmoothEdgeWeights = [WeakTool = TWeakObjectPtr<UMeshVertexAttributePaintToolBase>(this)]() -> const TArray<double>& { static const TArray<double> Empty; if (UMeshVertexAttributePaintToolBase* Tool = WeakTool.Get()) { return Tool->CotangentEdgeWeights; } return Empty; }; return SmoothOp; })
```

<a id="sym-258242"></a>

## UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61602::__anonc0e1fbf61702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 778 · function

```
UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61602::__anonc0e1fbf61702()
```

Лямбда AST · строки 778–790

```
777 Захват лямбды — [this]
779 Объявляет — TUniquePtr<FMeshVertexAttributePaintToolSmoothBrushOp> SmoothOp = MakeUnique<FMeshVertexAttributePaintToolSmoothBrushOp>();
780 Записывает в SmoothOp->GetSmoothEdgeWeights значение [WeakTool = TWeakObjectPtr<UMeshVertexAttributePaintToolBase>(this)]() -> const TArray<double>& { static const TArray<double> Empty; if (UMeshVertexAttributePaintToolBase* Tool = WeakTool.Get()) { return Tool->CotangentEdgeWeights; } return Empty; }
789 Возвращает SmoothOp
```

<a id="sym-258243"></a>

## UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61602::__anonc0e1fbf61702::__anonc0e1fbf61802

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 781 · function

```
const TArray<double> & UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61602::__anonc0e1fbf61702::__anonc0e1fbf61802()
```

Лямбда AST · строки 781–788

```
780 Захват лямбды — [WeakTool = TWeakObjectPtr<UMeshVertexAttributePaintToolBase>(this)]
782 Объявляет — static const TArray<double> Empty;
783 Если (UMeshVertexAttributePaintToolBase* Tool = WeakTool.Get())
785   Возвращает Tool->CotangentEdgeWeights
787 Возвращает Empty
```

<a id="sym-258244"></a>

## UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61902

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 831 · function

```
UMeshVertexAttributePaintToolBase::Setup::__anonc0e1fbf61902(UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc)
```

Лямбда AST · строки 831–833

```
831 Захват лямбды — [this]
832 Вызывает ProcessFunc(*GetSculptMesh())
```

<a id="sym-258245"></a>

## UMeshVertexAttributePaintToolBase::InitializeIndicator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 867 · function

```
void UMeshVertexAttributePaintToolBase::InitializeIndicator()
```

AST · строки 867–874

```
869 Вызывает UMeshSculptToolBase::InitializeIndicator()
870 Если (BrushIndicatorMesh)
872   Вызывает BrushIndicatorMesh->SetOverrideWireframeRenderMaterial(BrushIndicatorMaterial)
```

<a id="sym-258246"></a>

## UMeshVertexAttributePaintToolBase::InitializeMirrorIndicator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 876 · function

```
void UMeshVertexAttributePaintToolBase::InitializeMirrorIndicator()
```

AST · строки 876–917

```
879 Вызывает GetToolManager()->GetPairedGizmoManager()->RegisterGizmoType(UE::MeshVertexAttributePaintToolBase::Private::MirrorBrushGizmoType, NewObject<UBrushStampIndicatorBuilder>())
880 Записывает в MirrorBrushIndicator значение GetToolManager()->GetPairedGizmoManager()->CreateGizmo<UBrushStampIndicator>(UE::MeshVertexAttributePaintToolBase::Private::MirrorBrushGizmoType, FString(), this)
881 Записывает в MirrorBrushIndicatorMesh значение MakeBrushIndicatorMesh(this, TargetWorld)
882 Вызывает MirrorBrushIndicatorMesh->SetOverrideWireframeRenderMaterial(BrushIndicatorMaterial)
883 Записывает в MirrorBrushIndicator->AttachedComponent значение MirrorBrushIndicatorMesh->GetRootComponent()
884 Записывает в MirrorBrushIndicator->LineThickness значение 1.0
885 Записывает в MirrorBrushIndicator->bDrawIndicatorLines значение true
886 Записывает в MirrorBrushIndicator->bDrawRadiusCircle значение false
887 Записывает в MirrorBrushIndicator->LineColor значение FLinearColor(0.9f, 0.4f, 0.4f)
889 Записывает в MirrorPlaneMesh значение NewObject<UPreviewMesh>(this)
890 Вызывает MirrorPlaneMesh->CreateInWorld(TargetWorld, PreviewMesh->GetTransform())
891 Объявляет — UE::Geometry::FRoundedRectangleMeshGenerator Gen;
892 Записывает в Gen.Origin значение { 0,0,0 }
893 Записывает в Gen.Normal значение { 0,0,1 }
894 Записывает в Gen.Width значение 100.0
895 Записывает в Gen.Height значение 100.0
896 Записывает в Gen.WidthVertexCount значение 10
897 Записывает в Gen.HeightVertexCount значение 10
898 Записывает в Gen.bScaleUVByAspectRatio значение false
899 Записывает в Gen.Radius значение 10.0
900 Записывает в Gen.AngleSamples значение 8
901 Записывает в Gen.SharpCorners значение UE::Geometry::ERoundedRectangleCorner::None
902 Вызывает Gen.Generate()
903 Объявляет — FDynamicMesh3 PlaneMesh(&Gen);
904 Вызывает MirrorPlaneMesh->UpdatePreview(&PlaneMesh)
906 Если (BrushIndicatorMaterial)
908   Вызывает MirrorPlaneMesh->SetMaterial(BrushIndicatorMaterial)
912 Вызывает Cast<UDynamicMeshComponent>(MirrorPlaneMesh->GetRootComponent())->SetEnableRaytracing(false)
913 Вызывает MirrorPlaneMesh->SetShadowsEnabled(false)
914 Вызывает MirrorPlaneMesh->SetOverrideWireframeRenderMaterial(BrushIndicatorMaterial)
916 Вызывает UpdateMirrorPlaneMesh()
```

<a id="sym-258247"></a>

## UMeshVertexAttributePaintToolBase::SetFocusInViewport

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 919 · function

```
void UMeshVertexAttributePaintToolBase::SetFocusInViewport() const
```

AST · строки 919–922

```
920 Пустое тело функции.
```

<a id="sym-258248"></a>

## UMeshVertexAttributePaintToolBase::UpdateMirrorPlaneMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 924 · function

```
void UMeshVertexAttributePaintToolBase::UpdateMirrorPlaneMesh()
```

AST · строки 924–995

```
926 Если (MirrorPlaneMesh)
928   Объявляет — FTransform PlaneMeshTransform = FTransform::Identity;
930   Объявляет — const bool bIsBrushMirrorVisible = IsInBrushMode() && IsBrushMirroringEnabled() && IsMirrorPlaneWidgetVisible() && !bIsMirrorHiddenBecauseOfBrushStroke;
931   Объявляет — const bool bIsMeshMirrorVisible = !IsInBrushMode() && IsMirrorPlaneWidgetVisible();
932   Вызывает MirrorPlaneMesh->SetVisible(bIsBrushMirrorVisible || bIsMeshMirrorVisible)
934   Выбор ветви — switch(GetMirrorAxis())
936     Ветка EAxis::X
937       Записывает в PlaneMeshTransform значение FTransform(FRotator(90, 0, 0))
938       Выходит из ближайшего цикла или switch — break;
939     Ветка EAxis::Y
940       Записывает в PlaneMeshTransform значение FTransform(FRotator(0, 0, 90))
941       Выходит из ближайшего цикла или switch — break;
942     Ветка EAxis::Z
943       Записывает в PlaneMeshTransform значение FTransform::Identity
946   Объявляет — const FVector MeshExtents = MeshLocalBounds.Extents();
949   Объявляет — FVector PlaneScale(1.0);
950   Выбор ветви — switch (GetMirrorAxis())
952     Ветка EAxis::X
953       Записывает в PlaneScale.X значение MeshExtents.Z
954       Записывает в PlaneScale.Y значение MeshExtents.Y
955       Выходит из ближайшего цикла или switch — break;
956     Ветка EAxis::Y
957       Записывает в PlaneScale.X значение MeshExtents.X
958       Записывает в PlaneScale.Y значение MeshExtents.Z
959       Выходит из ближайшего цикла или switch — break;
960     Ветка EAxis::Z
961       Записывает в PlaneScale.X значение MeshExtents.X
962       Записывает в PlaneScale.Y значение MeshExtents.Y
966   Объявляет — constexpr double ScaleAdjustment = 0.02 * 1.10;
967   Вызывает PlaneMeshTransform.SetScale3D(PlaneScale * ScaleAdjustment)
970   Объявляет — FVector PlanePosition = MeshLocalBounds.Center();
971   Если (!IsBrushMirroringInObjectSpace())
973     Выбор ветви — switch (GetMirrorAxis())
975       Ветка EAxis::X
976         Записывает в PlanePosition.X значение 0
977         Выходит из ближайшего цикла или switch — break;
978       Ветка EAxis::Y
979         Записывает в PlanePosition.Y значение 0
980         Выходит из ближайшего цикла или switch — break;
981       Ветка EAxis::Z
982         Записывает в PlanePosition.Z значение 0
985   Вызывает PlaneMeshTransform.SetTranslation(PlanePosition)
987   Объявляет — const bool bIsObjectSpaceMirror = IsBrushMirroringInObjectSpace();
988   Если (bIsObjectSpaceMirror)
990     Обновляет PlaneMeshTransform операцией *= с CurTargetTransform
993   Вызывает MirrorPlaneMesh->SetTransform(PlaneMeshTransform)
```

<a id="sym-258249"></a>

## UMeshVertexAttributePaintToolBase::ComputeMirroredFrame

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 997 · function

```
UE::Geometry::FFrame3d UMeshVertexAttributePaintToolBase::ComputeMirroredFrame(const UE::Geometry::FFrame3d & InLocalSpaceFrame) const
```

AST · строки 997–1026

```
999 Объявляет — UE::Geometry::FFrame3d OutFrame{ InLocalSpaceFrame };
1001 Объявляет — const bool bIsObjectSpaceMirror = IsBrushMirroringInObjectSpace();
1002 Объявляет — const EAxis::Type MirrorAxis = GetMirrorAxis();
1003 Объявляет — FVector MirrorCenter = MeshLocalBounds.Center();
1005 Если (!bIsObjectSpaceMirror)
1008   Вызывает OutFrame.Transform(CurTargetTransform)
1009   Записывает в MirrorCenter значение FVector::ZeroVector
1013 Объявляет — FTransform LocalTransform = OutFrame.ToFTransform();
1014 Вызывает LocalTransform.SetTranslation(LocalTransform.GetTranslation() - MirrorCenter)
1015 Вызывает LocalTransform.Mirror(MirrorAxis, EAxis::None)
1016 Вызывает LocalTransform.SetTranslation(LocalTransform.GetTranslation() + MirrorCenter)
1017 Записывает в OutFrame значение UE::Geometry::FFrame3d(LocalTransform)
1019 Если (!bIsObjectSpaceMirror)
1022   Вызывает OutFrame.Transform(CurTargetTransform.InverseUnsafe())
1025 Возвращает OutFrame
```

<a id="sym-258250"></a>

## UMeshVertexAttributePaintToolBase::UpdateMirrorIndicator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1028 · function

```
void UMeshVertexAttributePaintToolBase::UpdateMirrorIndicator()
```

AST · строки 1028–1082

```
1030 Если (BrushIndicatorMesh && BrushIndicator)
1032   Записывает в MirrorBrushIndicator->bVisible значение BrushIndicator->bVisible && IsBrushMirroringEnabled()
1033   Вызывает MirrorBrushIndicatorMesh->SetVisible(BrushIndicatorMesh->IsVisible() && IsBrushMirroringEnabled())
1034   Записывает в MirrorBrushIndicator->bDrawRadiusCircle значение BrushIndicator->bDrawRadiusCircle
1036   Объявляет — FTransform MirrorBrushTransform = ComputeMirroredFrame(HoverStamp.LocalFrame).ToFTransform();
1039   Записывает в MirrorBrushTriangleID значение IndexConstants::InvalidID
1040   Если (const FDynamicMesh3* Mesh = GetSculptMesh())
1042     Объявляет — const double RayMaxDistance = 10.0;
1043     Объявляет — const FVector MirrorBrushNormal = MirrorBrushTransform.GetUnitAxis(EAxis::Z);
1044     Объявляет — const FVector RayDirection = -MirrorBrushNormal;
1045     Объявляет — const FVector RayOrigin = MirrorBrushTransform.GetTranslation() + MirrorBrushNormal * (RayMaxDistance * 0.5);
1047     Объявляет — double OutRayParameter = TNumericLimits<double>::Max();
1048     Объявляет — const int32 HitTID = Octree.FSparseDynamicOctree3::FindNearestHitObject( FRay3d(RayOrigin, RayDirection), [&](int tid) { return Mesh->GetTriBounds(tid); }, [&](int tid, const FRay3d& Ray) { UE::Geometry::FIntrRay3Triangle3d Intr = UE::Geometry::TMeshQueries<FDynamicMesh3>::TriangleIntersection(*Mesh, tid, Ray); if (Intr.IntersectionType == EIntersectionType::Point) { OutRayParameter = FMath::Min(OutRayParameter, Intr.RayParameter); return Intr.RayParameter; } return TNumericLimits<double>::Max(); }, RayMaxDistance);
1063     Если (HitTID != IndexConstants::InvalidID && Mesh->IsTriangle(HitTID))
1065       Записывает в MirrorBrushTriangleID значение HitTID
1066       Вызывает MirrorBrushTransform.SetTranslation(RayOrigin + RayDirection * OutRayParameter)
1070   Если (IsBrushMirroringInObjectSpace())
1072     Обновляет MirrorBrushTransform операцией *= с CurTargetTransform
1075   Вызывает MirrorBrushIndicator->Update( (float)GetCurrentBrushRadius(), MirrorBrushTransform, 1.0f - (float)GetCurrentBrushFalloff())
1080   Вызывает UpdateMirrorPlaneMesh()
```

<a id="sym-258251"></a>

## UMeshVertexAttributePaintToolBase::UpdateMirrorIndicator::__anonc0e1fbf61a02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1050 · function

```
UMeshVertexAttributePaintToolBase::UpdateMirrorIndicator::__anonc0e1fbf61a02(int tid)
```

Лямбда AST · строки 1050–1050

```
1050 Захват лямбды — [&]
1050 Возвращает Mesh->GetTriBounds(tid)
```

<a id="sym-258252"></a>

## UMeshVertexAttributePaintToolBase::UpdateMirrorIndicator::__anonc0e1fbf61b02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1052 · function

```
UMeshVertexAttributePaintToolBase::UpdateMirrorIndicator::__anonc0e1fbf61b02(int tid, const FRay3d& Ray)
```

Лямбда AST · строки 1052–1062

```
1051 Захват лямбды — [&]
1053 Объявляет — UE::Geometry::FIntrRay3Triangle3d Intr = UE::Geometry::TMeshQueries<FDynamicMesh3>::TriangleIntersection(*Mesh, tid, Ray);
1055 Если (Intr.IntersectionType == EIntersectionType::Point)
1057   Записывает в OutRayParameter значение FMath::Min(OutRayParameter, Intr.RayParameter)
1058   Возвращает Intr.RayParameter
1060 Возвращает TNumericLimits<double>::Max()
```

<a id="sym-258253"></a>

## UMeshVertexAttributePaintToolBase::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1085 · function

```
void UMeshVertexAttributePaintToolBase::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 1085–1163

```
1087 Если (MeshElementsDisplay)
1090   Если (ToolProperties && MeshElementsDisplay->Settings)
1092     Записывает в ToolProperties->DisplayProperties.bShowBorders значение MeshElementsDisplay->Settings->bShowBorders
1093     Записывает в ToolProperties->DisplayProperties.bShowUVSeams значение MeshElementsDisplay->Settings->bShowUVSeams
1094     Записывает в ToolProperties->DisplayProperties.bShowNormalSeams значение MeshElementsDisplay->Settings->bShowNormalSeams
1095     Записывает в ToolProperties->DisplayProperties.bShowTangentSeams значение MeshElementsDisplay->Settings->bShowTangentSeams
1096     Записывает в ToolProperties->DisplayProperties.bShowColorSeams значение MeshElementsDisplay->Settings->bShowColorSeams
1097     Записывает в ToolProperties->DisplayProperties.ThicknessScale значение MeshElementsDisplay->Settings->ThicknessScale
1098     Записывает в ToolProperties->DisplayProperties.WireframeColor значение MeshElementsDisplay->Settings->WireframeColor
1099     Записывает в ToolProperties->DisplayProperties.BoundaryEdgeColor значение MeshElementsDisplay->Settings->BoundaryEdgeColor
1100     Записывает в ToolProperties->DisplayProperties.UVSeamColor значение MeshElementsDisplay->Settings->UVSeamColor
1101     Записывает в ToolProperties->DisplayProperties.NormalSeamColor значение MeshElementsDisplay->Settings->NormalSeamColor
1102     Записывает в ToolProperties->DisplayProperties.TangentSeamColor значение MeshElementsDisplay->Settings->TangentSeamColor
1103     Записывает в ToolProperties->DisplayProperties.ColorSeamColor значение MeshElementsDisplay->Settings->ColorSeamColor
1104     Записывает в ToolProperties->DisplayProperties.bShowGroupBoundaries значение MeshElementsDisplay->Settings->bShowGroupBoundaries
1105     Записывает в ToolProperties->DisplayProperties.GroupBoundaryColor значение MeshElementsDisplay->Settings->GroupBoundaryColor
1106     Записывает в ToolProperties->DisplayProperties.DepthBias значение MeshElementsDisplay->Settings->DepthBias
1108   Вызывает MeshElementsDisplay->Disconnect()
1109   Записывает в MeshElementsDisplay значение nullptr
1113 Если (ToolProperties)
1115   Вызывает SaveBrushConfig(ToolProperties->BrushProperties.BrushMode)
1117   Вызывает ToolProperties->DisplayProperties.ColorRamp.OnColorCurveChangedDelegate.RemoveAll(this)
1118   Вызывает ToolProperties->SaveProperties(this)
1119   Вызывает ToolProperties->SaveConfig()
1122 Если (MeshSelector)
1124   Вызывает MeshSelector->Shutdown()
1125   Записывает в MeshSelector значение nullptr
1129 Если (ShutdownType == EToolShutdownType::Accept)
1131   Вызывает ToolDynamicMesh->EditMesh([this](FDynamicMesh3& Mesh) { CommitToolMesh(Mesh); })
1138 Если (PreviewMesh)
1140   Вызывает PreviewMesh->SetVisible(false)
1141   Вызывает PreviewMesh->Disconnect()
1142   Записывает в PreviewMesh значение nullptr
1145 Если (MirrorBrushIndicatorMesh)
1147   Вызывает MirrorBrushIndicatorMesh->Disconnect()
1148   Записывает в MirrorBrushIndicatorMesh значение nullptr
1151 Если (MirrorPlaneMesh)
1153   Вызывает MirrorPlaneMesh->Disconnect()
1154   Записывает в MirrorPlaneMesh значение nullptr
1157 Вызывает UE::ToolTarget::ShowSourceObject(Target)
1159 Вызывает UMeshSculptToolBase::Shutdown(ShutdownType)
1161 Записывает в BrushIndicatorMesh значение nullptr
1162 Вызывает GetToolManager()->GetPairedGizmoManager()->DeregisterGizmoType(UE::MeshVertexAttributePaintToolBase::Private::MirrorBrushGizmoType)
```

<a id="sym-258254"></a>

## UMeshVertexAttributePaintToolBase::Shutdown::__anonc0e1fbf61c02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1132 · function

```
UMeshVertexAttributePaintToolBase::Shutdown::__anonc0e1fbf61c02(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 1132–1134

```
1131 Захват лямбды — [this]
1133 Вызывает CommitToolMesh(Mesh)
```

<a id="sym-258255"></a>

## UMeshVertexAttributePaintToolBase::EnableValuePicker

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1166 · function

```
void UMeshVertexAttributePaintToolBase::EnableValuePicker(bool bEnable)
```

AST · строки 1166–1170

```
1168 Записывает в bPendingPickWeight значение bEnable
1169 Вызывает SetFocusInViewport()
```

<a id="sym-258256"></a>

## UMeshVertexAttributePaintToolBase::IsValuePickerEnabled

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1172 · function

```
bool UMeshVertexAttributePaintToolBase::IsValuePickerEnabled() const
```

AST · строки 1172–1175

```
1174 Возвращает bPendingPickWeight
```

<a id="sym-258257"></a>

## UMeshVertexAttributePaintToolBase::EnableBrushMirroring

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1177 · function

```
void UMeshVertexAttributePaintToolBase::EnableBrushMirroring(bool bEnable)
```

AST · строки 1177–1184

```
1179 Если (ToolProperties)
1181   Записывает в ToolProperties->MirrorProperties.bEnableBrushMirroring значение bEnable
1182   Вызывает SetFocusInViewport()
```

<a id="sym-258258"></a>

## UMeshVertexAttributePaintToolBase::IsBrushMirroringEnabled

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1186 · function

```
bool UMeshVertexAttributePaintToolBase::IsBrushMirroringEnabled() const
```

Выбирает возвращаемое выражение по условию ToolProperties. При истинном условии вычисляется ToolProperties->MirrorProperties.bEnableBrushMirroring, при ложном — false.

AST · строки 1186–1189

```
1188 Возвращает ToolProperties ? ToolProperties->MirrorProperties.bEnableBrushMirroring: false
```

<a id="sym-258259"></a>

## UMeshVertexAttributePaintToolBase::SetMirrorPlaneWidgetVisible

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1191 · function

```
void UMeshVertexAttributePaintToolBase::SetMirrorPlaneWidgetVisible(bool bVisible)
```

AST · строки 1191–1199

```
1193 Если (ToolProperties)
1195   Записывает в ToolProperties->MirrorProperties.bMirrorPlaneWidgetVisible значение bVisible
1196   Вызывает UpdateMirrorPlaneMesh()
1197   Вызывает SetFocusInViewport()
```

<a id="sym-258260"></a>

## UMeshVertexAttributePaintToolBase::IsMirrorPlaneWidgetVisible

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1201 · function

```
bool UMeshVertexAttributePaintToolBase::IsMirrorPlaneWidgetVisible()
```

Выбирает возвращаемое выражение по условию ToolProperties. При истинном условии вычисляется ToolProperties->MirrorProperties.bMirrorPlaneWidgetVisible, при ложном — true.

AST · строки 1201–1204

```
1203 Возвращает ToolProperties ? ToolProperties->MirrorProperties.bMirrorPlaneWidgetVisible : true
```

<a id="sym-258261"></a>

## UMeshVertexAttributePaintToolBase::IsBrushMirroringInObjectSpace

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1206 · function

```
bool UMeshVertexAttributePaintToolBase::IsBrushMirroringInObjectSpace() const
```

Выбирает возвращаемое выражение по условию ToolProperties. При истинном условии вычисляется ToolProperties->MirrorProperties.bObjectSpace, при ложном — false.

AST · строки 1206–1209

```
1208 Возвращает ToolProperties ? ToolProperties->MirrorProperties.bObjectSpace : false
```

<a id="sym-258262"></a>

## UMeshVertexAttributePaintToolBase::SetMirrorAxis

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1211 · function

```
void UMeshVertexAttributePaintToolBase::SetMirrorAxis(EAxis::Type InAxis)
```

AST · строки 1211–1220

```
1213 Если (ToolProperties)
1215   Записывает в ToolProperties->MirrorProperties.MirrorAxis значение InAxis
1216   Вызывает UpdateMirrorPlaneMesh()
1218   Вызывает SetFocusInViewport()
```

<a id="sym-258263"></a>

## UMeshVertexAttributePaintToolBase::GetMirrorAxis

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1222 · function

```
EAxis::Type UMeshVertexAttributePaintToolBase::GetMirrorAxis() const
```

AST · строки 1222–1225

```
1224 Возвращает ToolProperties ? ToolProperties->MirrorProperties.MirrorAxis.GetValue() : EAxis::X
```

<a id="sym-258264"></a>

## UMeshVertexAttributePaintToolBase::SetMeshSelectionTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1227 · function

```
void UMeshVertexAttributePaintToolBase::SetMeshSelectionTool(EMeshSelectorTool SelectorTool)
```

AST · строки 1227–1234

```
1229 Если (MeshSelector)
1231   Вызывает MeshSelector->SetSelectionTool(SelectorTool)
1232   Вызывает SetFocusInViewport()
```

<a id="sym-258265"></a>

## UMeshVertexAttributePaintToolBase::GetMeshSelectionTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1236 · function

```
EMeshSelectorTool UMeshVertexAttributePaintToolBase::GetMeshSelectionTool() const
```

AST · строки 1236–1241

```
1238 Возвращает MeshSelector ? MeshSelector->GetSelectionTool() : EMeshSelectorTool::Ray
```

<a id="sym-258266"></a>

## UMeshVertexAttributePaintToolBase::SetupToolMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1262 · function

```
bool UMeshVertexAttributePaintToolBase::SetupToolMesh(FDynamicMesh3 & InOutToolMesh,int32 & OutInitialAttributeIndex)
```

AST · строки 1262–1273

```
1265 Объявляет — const int32 NumAttributeLayers = InOutToolMesh.Attributes()->NumWeightLayers();
1266 Вызывает InOutToolMesh.Attributes()->SetNumWeightLayers(NumAttributeLayers + 1)
1267 Объявляет — UE::Geometry::FDynamicMeshWeightAttribute* ActiveWeightMap = InOutToolMesh.Attributes()->GetWeightLayer(NumAttributeLayers);
1268 Вызывает ActiveWeightMap->SetName(FName("PaintLayer"))
1270 Записывает в OutInitialAttributeIndex значение NumAttributeLayers
1272 Возвращает true
```

<a id="sym-258267"></a>

## UMeshVertexAttributePaintToolBase::SetAttributeToPaint

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1275 · function

```
bool UMeshVertexAttributePaintToolBase::SetAttributeToPaint(int32 InNewAttributeIndex)
```

AST · строки 1275–1290

```
1277 Если (!VertexData.IsValid())
1279   Возвращает false
1282 Объявляет — bool bSuccess = VertexData.SetAttributeToEdit(InNewAttributeIndex);
1284 Если (bSuccess)
1286   Вызывает UpdatePreview()
1289 Возвращает bSuccess
```

<a id="sym-258268"></a>

## UMeshVertexAttributePaintToolBase::CommitToolMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1292 · function

```
void UMeshVertexAttributePaintToolBase::CommitToolMesh(FDynamicMesh3 & InToolMesh)
```

AST · строки 1292–1295

```
1293 Пустое тело функции.
```

<a id="sym-258269"></a>

## UMeshVertexAttributePaintToolBase::RegisterActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1297 · function

```
void UMeshVertexAttributePaintToolBase::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 1297–1442

```
1301 Объявляет — int32 ActionID = (int32)EStandardToolActions::BaseClientDefinedActionID + 500;
1306 Вызывает ActionSet.RegisterAction(this, ActionID, TEXT("MeshDisplayGreyscale"), LOCTEXT("MeshDisplayGreyscale", "Greyscale Display"), LOCTEXT("MeshDisplayGreyscaleTooltip", "Use greyscale color ramp to display values"), GreyscaleDisplayInputChord.GetModifierKey(), GreyscaleDisplayInputChord.Key, [this]() { SetColorMode(EMeshVertexAttributePaintToolColorMode::Greyscale); })
1312 Операция — ++ActionID
1314 Вызывает ActionSet.RegisterAction(this, ActionID, TEXT("MeshDisplayColorRamp"), LOCTEXT("MeshDisplayColorRamp", "Color Ramp Display"), LOCTEXT("MeshDisplayColorRampTooltip", "Use custom color ramp to display values"), ColorMapDisplayInputChord.GetModifierKey(), ColorMapDisplayInputChord.Key, [this]() { SetColorMode(EMeshVertexAttributePaintToolColorMode::Ramp); })
1320 Операция — ++ActionID
1322 Вызывает ActionSet.RegisterAction(this, ActionID, TEXT("MeshDisplayFullMaterial"), LOCTEXT("MeshDisplayFullMaterial", "Full Material Display"), LOCTEXT("MeshDisplayFullMaterialTooltip", "Use normal material color to display values"), MaterialColorDisplayInputChord.GetModifierKey(), MaterialColorDisplayInputChord.Key, [this]() { SetColorMode(EMeshVertexAttributePaintToolColorMode::FullMaterial); })
1328 Операция — ++ActionID
1333 Вызывает ActionSet.RegisterAction(this, ActionID, TEXT("ComponentSelectionModeVertices"), LOCTEXT("ComponentSelectionModeVertices", "Vertex Selection Mode"), LOCTEXT("ComponentSelectionModeVerticesTooltip", "Enable vertex selection mode"), VerticesSelectionModeInputChord.GetModifierKey(), VerticesSelectionModeInputChord.Key, [this]() { SetComponentSelectionMode(EComponentSelectionMode::Vertices); })
1339 Операция — ++ActionID
1341 Вызывает ActionSet.RegisterAction(this, ActionID, TEXT("ComponentSelectionModeEdges"), LOCTEXT("ComponentSelectionModeEdges", "Edge Selection Mode"), LOCTEXT("ComponentSelectionModeEdgesTooltip", "Enable edge selection mode"), EdgesSelectionModeInputChord.GetModifierKey(), EdgesSelectionModeInputChord.Key, [this]() { SetComponentSelectionMode(EComponentSelectionMode::Edges); })
1347 Операция — ++ActionID
1349 Вызывает ActionSet.RegisterAction(this, ActionID, TEXT("ComponentSelectionModeFaces"), LOCTEXT("ComponentSelectionModeFaces", "Face Selection Mode"), LOCTEXT("ComponentSelectionModeFacesTooltip", "Enable face selection mode"), FacesSelectionModeInputChord.GetModifierKey(), FacesSelectionModeInputChord.Key, [this]() { SetComponentSelectionMode(EComponentSelectionMode::Faces); })
1355 Операция — ++ActionID
1360 Вызывает ActionSet.RegisterAction(this, ActionID, TEXT("SelectionGrow"), LOCTEXT("SelectionGrow", "Grow Selection"), LOCTEXT("SelectionGrowTooltip", "Grow the current selection"), GrowSelectionInputChord.GetModifierKey(), GrowSelectionInputChord.Key, [this]() { GrowSelection(); })
1366 Операция — ++ActionID
1368 Вызывает ActionSet.RegisterAction(this, ActionID, TEXT("SelectionShrink"), LOCTEXT("SelectionShrink", "Shrink Selection"), LOCTEXT("SelectionShrinkTooltip", "Shrink the current selection"), ShrinkSelectionInputChord.GetModifierKey(), ShrinkSelectionInputChord.Key, [this]() { ShrinkSelection(); })
1374 Операция — ++ActionID
1376 Вызывает ActionSet.RegisterAction(this, ActionID, TEXT("SelectionFlood"), LOCTEXT("SelectionFlood", "Flood Selection"), LOCTEXT("SelectionFloodTooltip", "Flood the current selection"), FloodSelectionInputChord.GetModifierKey(), FloodSelectionInputChord.Key, [this]() { FloodSelection(); })
1382 Операция — ++ActionID
1387 Вызывает ActionSet.RegisterAction(this, ActionID, TEXT("MirrorDirection"), LOCTEXT("MirrorDirection", "Invert Mirror Direction"), LOCTEXT("MirrorDirectionTooltip", "Invert the current mirror direction"), InvertMirrorDirectionInputChord.GetModifierKey(), InvertMirrorDirectionInputChord.Key, [this]() { if (ToolProperties) { ToolProperties->MirrorProperties.MirrorDirection = (ToolProperties->MirrorProperties.MirrorDirection == EMeshVertexAttributePaintToolMirrorDirection::PositiveToNegative) ? EMeshVertexAttributePaintToolMirrorDirection::NegativeToPositive : EMeshVertexAttributePaintToolMirrorDirection::PositiveToNegative; } })
1402 Операция — ++ActionID
1404 Вызывает ActionSet.RegisterAction(this, ActionID, TEXT("MirrorValues"), LOCTEXT("MirrorValues", "Mirror Values"), LOCTEXT("MirrorValuesTooltip", "Mirror the current selection values"), MirrorValuesInputChord.GetModifierKey(), MirrorValuesInputChord.Key, [this]() { OnMirrorCommand(); })
1410 Операция — ++ActionID
1415 Вызывает ActionSet.RegisterAction(this, ActionID, TEXT("CopyValue"), LOCTEXT("CopyValue", "Copy Average Value"), LOCTEXT("CopyValueTooltip", "Copy the current selection average value"), CopyAverageValueInputChord.GetModifierKey(), CopyAverageValueInputChord.Key, [this]() { CopyAverageFromSelectionToClipboard(); })
1421 Операция — ++ActionID
1423 Вызывает ActionSet.RegisterAction(this, ActionID, TEXT("PasteValue"), LOCTEXT("PasteValue", "Paste Value"), LOCTEXT("PasteValueTooltip", "Paste value onto the current selection"), PasteAverageValueInputChord.GetModifierKey(), PasteAverageValueInputChord.Key, [this]() { PasteValueToSelectionFromClipboard(); })
1429 Операция — ++ActionID
1434 Вызывает ActionSet.RegisterAction(this, ActionID, TEXT("PickValueUnderCursor"), LOCTEXT("PickValueUnderCursor", "Pick Value"), LOCTEXT("PickValueUnderCursorTooltip", "Set the active value to that currently under the cursor"), ToggleValuePickerInputChord.GetModifierKey(), ToggleValuePickerInputChord.Key, [this]() { EnableValuePicker(!IsValuePickerEnabled()); })
1440 Операция — ++ActionID
```

<a id="sym-258270"></a>

## UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf61d02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1311 · function

```
UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf61d02()
```

Лямбда AST · строки 1311–1311

```
1311 Захват лямбды — [this]
1311 Вызывает SetColorMode(EMeshVertexAttributePaintToolColorMode::Greyscale)
```

<a id="sym-258271"></a>

## UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf61e02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1319 · function

```
UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf61e02()
```

Лямбда AST · строки 1319–1319

```
1319 Захват лямбды — [this]
1319 Вызывает SetColorMode(EMeshVertexAttributePaintToolColorMode::Ramp)
```

<a id="sym-258272"></a>

## UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf61f02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1327 · function

```
UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf61f02()
```

Лямбда AST · строки 1327–1327

```
1327 Захват лямбды — [this]
1327 Вызывает SetColorMode(EMeshVertexAttributePaintToolColorMode::FullMaterial)
```

<a id="sym-258273"></a>

## UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62002

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1338 · function

```
UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62002()
```

Лямбда AST · строки 1338–1338

```
1338 Захват лямбды — [this]
1338 Вызывает SetComponentSelectionMode(EComponentSelectionMode::Vertices)
```

<a id="sym-258274"></a>

## UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1346 · function

```
UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62102()
```

Лямбда AST · строки 1346–1346

```
1346 Захват лямбды — [this]
1346 Вызывает SetComponentSelectionMode(EComponentSelectionMode::Edges)
```

<a id="sym-258275"></a>

## UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1354 · function

```
UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62202()
```

Лямбда AST · строки 1354–1354

```
1354 Захват лямбды — [this]
1354 Вызывает SetComponentSelectionMode(EComponentSelectionMode::Faces)
```

<a id="sym-258276"></a>

## UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1365 · function

```
UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62302()
```

Лямбда AST · строки 1365–1365

```
1365 Захват лямбды — [this]
1365 Вызывает GrowSelection()
```

<a id="sym-258277"></a>

## UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1373 · function

```
UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62402()
```

Лямбда AST · строки 1373–1373

```
1373 Захват лямбды — [this]
1373 Вызывает ShrinkSelection()
```

<a id="sym-258278"></a>

## UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1381 · function

```
UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62502()
```

Лямбда AST · строки 1381–1381

```
1381 Захват лямбды — [this]
1381 Вызывает FloodSelection()
```

<a id="sym-258279"></a>

## UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1393 · function

```
UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62602()
```

Лямбда AST · строки 1393–1401

```
1392 Захват лямбды — [this]
1394 Если (ToolProperties)
1396   Записывает в ToolProperties->MirrorProperties.MirrorDirection значение (ToolProperties->MirrorProperties.MirrorDirection == EMeshVertexAttributePaintToolMirrorDirection::PositiveToNegative) ? EMeshVertexAttributePaintToolMirrorDirection::NegativeToPositive : EMeshVertexAttributePaintToolMirrorDirection::PositiveToNegative
```

<a id="sym-258280"></a>

## UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1409 · function

```
UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62702()
```

Лямбда AST · строки 1409–1409

```
1409 Захват лямбды — [this]
1409 Вызывает OnMirrorCommand()
```

<a id="sym-258281"></a>

## UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62802

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1420 · function

```
UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62802()
```

Лямбда AST · строки 1420–1420

```
1420 Захват лямбды — [this]
1420 Вызывает CopyAverageFromSelectionToClipboard()
```

<a id="sym-258282"></a>

## UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62902

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1428 · function

```
UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62902()
```

Лямбда AST · строки 1428–1428

```
1428 Захват лямбды — [this]
1428 Вызывает PasteValueToSelectionFromClipboard()
```

<a id="sym-258283"></a>

## UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62a02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1439 · function

```
UMeshVertexAttributePaintToolBase::RegisterActions::__anonc0e1fbf62a02()
```

Лямбда AST · строки 1439–1439

```
1439 Захват лямбды — [this]
1439 Вызывает EnableValuePicker(!IsValuePickerEnabled())
```

<a id="sym-258284"></a>

## UMeshVertexAttributePaintToolBase::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1444 · function

```
void UMeshVertexAttributePaintToolBase::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

Передаёт управление CalculateBrushRadius без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1444–1447

```
1446 Вызывает CalculateBrushRadius()
```

<a id="sym-258285"></a>

## UMeshVertexAttributePaintToolBase::GetWorldSpaceFocusBox

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1449 · function

```
FBox UMeshVertexAttributePaintToolBase::GetWorldSpaceFocusBox()
```

AST · строки 1449–1473

```
1451 Если (ToolProperties->EditingMode == EMeshVertexAttributePaintToolEditMode::Mesh)
1453   Если (PreviewMesh && PreviewMesh->GetMesh())
1455     Объявляет — const TArray<int32>& SelectedVertices = GetSelectedVertices();
1456     Если (!SelectedVertices.IsEmpty())
1458       Объявляет — const FDynamicMesh3* Mesh = PreviewMesh->GetMesh();
1459       Объявляет — const FTransform3d Transform(PreviewMesh->GetTransform());
1461       Объявляет — FBox MeshBounds(EForceInit::ForceInit);
1462       Перебор — for (const int32 VertexID : SelectedVertices)
1464         Обновляет MeshBounds операцией += с Transform.TransformPosition(Mesh->GetVertex(VertexID))
1466       Возвращает static_cast<FBox>(MeshBounds)
1468     Возвращает FBox(MeshLocalBounds)
1472 Возвращает Super::GetWorldSpaceFocusBox()
```

<a id="sym-258286"></a>

## UMeshVertexAttributePaintToolBase::GetBrushMinRadius

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1475 · function

```
float UMeshVertexAttributePaintToolBase::GetBrushMinRadius() const
```

AST · строки 1475–1478

```
1477 Возвращает BrushProperties? BrushProperties->BrushSize.WorldSizeRange.Min * 0.5f: 0.001f
```

<a id="sym-258287"></a>

## UMeshVertexAttributePaintToolBase::GetBrushMaxRadius

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1480 · function

```
float UMeshVertexAttributePaintToolBase::GetBrushMaxRadius() const
```

AST · строки 1480–1483

```
1482 Возвращает BrushProperties ? BrushProperties->BrushSize.WorldSizeRange.Max * 0.5f: 20.0f
```

<a id="sym-258288"></a>

## UMeshVertexAttributePaintToolBase::GetBrushAdaptiveSize

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1485 · function

```
float UMeshVertexAttributePaintToolBase::GetBrushAdaptiveSize() const
```

Выбирает возвращаемое выражение по условию BrushProperties. При истинном условии вычисляется BrushProperties->BrushSize.AdaptiveSize, при ложном — 1.0f.

AST · строки 1485–1488

```
1487 Возвращает BrushProperties ? BrushProperties->BrushSize.AdaptiveSize : 1.0f
```

<a id="sym-258289"></a>

## UMeshVertexAttributePaintToolBase::SetBrushAdaptiveSize

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1490 · function

```
void UMeshVertexAttributePaintToolBase::SetBrushAdaptiveSize(float AdaptiveSize)
```

AST · строки 1490–1506

```
1492 Если (BrushProperties)
1494   Если (UMeshSculptToolBase::BrushProperties->BrushSize.SizeType == EBrushToolSizeType::Adaptive)
1496     Записывает в BrushProperties->BrushSize.AdaptiveSize значение FMath::Clamp(AdaptiveSize, 0.0f, 1.0f)
1498   Иначе
1500     Записывает в BrushProperties->BrushSize.WorldRadius значение FMath::Clamp(AdaptiveSize * GetBrushMaxRadius(), BrushProperties->BrushSize.WorldSizeRange.Min, BrushProperties->BrushSize.WorldSizeRange.Max)
1502   Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
1503   Вызывает CalculateBrushRadius()
1504   Вызывает SetFocusInViewport()
```

<a id="sym-258290"></a>

## UMeshVertexAttributePaintToolBase::SetBrushRadius

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1508 · function

```
void UMeshVertexAttributePaintToolBase::SetBrushRadius(float NewRadius)
```

AST · строки 1508–1530

```
1510 Если (BrushProperties)
1512   Если (UMeshSculptToolBase::BrushProperties->BrushSize.SizeType == EBrushToolSizeType::Adaptive)
1514     Записывает в BrushProperties->BrushSize.AdaptiveSize значение FMath::Clamp(NewRadius / FMath::Max(0.0001f, GetBrushMaxRadius()), 0.0f, 1.0f)
1516   Иначе
1518     Записывает в BrushProperties->BrushSize.WorldRadius значение FMath::Clamp(NewRadius, BrushProperties->BrushSize.WorldSizeRange.Min, BrushProperties->BrushSize.WorldSizeRange.Max)
1521   Если (ToolProperties && ToolProperties->bSyncBrushRadiusAcrossModes)
1523     Вызывает ToolProperties->SetSharedBrushSize(GetBrushAdaptiveSize())
1526   Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
1527   Вызывает CalculateBrushRadius()
1528   Вызывает SetFocusInViewport()
```

<a id="sym-258291"></a>

## UMeshVertexAttributePaintToolBase::GetBrushFalloff

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1532 · function

```
float UMeshVertexAttributePaintToolBase::GetBrushFalloff() const
```

Выбирает возвращаемое выражение по условию BrushProperties. При истинном условии вычисляется BrushProperties->BrushFalloffAmount, при ложном — 1.0f.

AST · строки 1532–1535

```
1534 Возвращает BrushProperties ? BrushProperties->BrushFalloffAmount : 1.0f
```

<a id="sym-258292"></a>

## UMeshVertexAttributePaintToolBase::SetBrushFalloff

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1537 · function

```
void UMeshVertexAttributePaintToolBase::SetBrushFalloff(float NewFalloff)
```

AST · строки 1537–1545

```
1539 Если (BrushProperties)
1541   Записывает в BrushProperties->BrushFalloffAmount значение FMath::Clamp(NewFalloff, 0.0f, 1.0f)
1542   Вызывает NotifyOfPropertyChangeByTool(BrushProperties)
1543   Вызывает SetFocusInViewport()
```

<a id="sym-258293"></a>

## UMeshVertexAttributePaintToolBase::SaveBrushConfig

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1547 · function

```
void UMeshVertexAttributePaintToolBase::SaveBrushConfig(EMeshVertexAttributePaintToolEditOperation BrushMode)
```

AST · строки 1547–1563

```
1549 Если (ToolProperties)
1552   Объявляет — FMeshVertexAttributePaintToolBrushConfig BrushConfigToSave;
1553   Записывает в BrushConfigToSave.BrushSize значение GetBrushAdaptiveSize()
1554   Записывает в BrushConfigToSave.Value значение ToolProperties->BrushProperties.AttributeValue
1555   Записывает в BrushConfigToSave.Falloff значение GetBrushFalloff()
1556   Вызывает ToolProperties->SetBrushConfig(BrushMode, BrushConfigToSave)
1558   Если (ToolProperties->bSyncBrushRadiusAcrossModes)
1560     Вызывает ToolProperties->SetSharedBrushSize(BrushConfigToSave.BrushSize)
```

<a id="sym-258294"></a>

## UMeshVertexAttributePaintToolBase::LoadBrushConfig

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1565 · function

```
void UMeshVertexAttributePaintToolBase::LoadBrushConfig(EMeshVertexAttributePaintToolEditOperation BrushMode)
```

AST · строки 1565–1583

```
1567 Объявляет — const FMeshVertexAttributePaintToolBrushConfig& NewBrushConfig = ToolProperties->GetBrushConfig(BrushMode);
1568 Вызывает SetBrushAdaptiveSize(NewBrushConfig.BrushSize)
1570 Объявляет — float UseValue = NewBrushConfig.Value;
1571 Если (BrushMode == EMeshVertexAttributePaintToolEditOperation::Multiply || BrushMode == EMeshVertexAttributePaintToolEditOperation::Add)
1574   Записывает в UseValue значение FMath::Clamp(UseValue, 0.0f, 1.0f)
1576 Записывает в ToolProperties->BrushProperties.AttributeValue значение UseValue
1578 Вызывает SetBrushFalloff(NewBrushConfig.Falloff)
1580 Объявляет — FPropertyChangedEvent ValuePropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMeshVertexAttributePaintToolBrushProperties, AttributeValue)));
1581 Вызывает ToolProperties->PostEditChangeProperty(ValuePropertyChangedEvent)
```

<a id="sym-258295"></a>

## UMeshVertexAttributePaintToolBase::SetEditingMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1585 · function

```
void UMeshVertexAttributePaintToolBase::SetEditingMode(EMeshVertexAttributePaintToolEditMode Editmode)
```

AST · строки 1585–1592

```
1587 Если (ToolProperties)
1589   Записывает в ToolProperties->EditingMode значение Editmode
1590   Вызывает SetFocusInViewport()
```

<a id="sym-258296"></a>

## UMeshVertexAttributePaintToolBase::GetEditingMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1594 · function

```
EMeshVertexAttributePaintToolEditMode UMeshVertexAttributePaintToolBase::GetEditingMode() const
```

AST · строки 1594–1597

```
1596 Возвращает ToolProperties->EditingMode
```

<a id="sym-258297"></a>

## UMeshVertexAttributePaintToolBase::SetBrushMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1599 · function

```
void UMeshVertexAttributePaintToolBase::SetBrushMode(EMeshVertexAttributePaintToolEditOperation NewBrushMode)
```

AST · строки 1599–1623

```
1601 Если (ToolProperties && BrushProperties)
1603   Объявляет — const EMeshVertexAttributePaintToolEditOperation CurrentBrushMode = ToolProperties->BrushProperties.BrushMode;
1604   Записывает в ToolProperties->BrushProperties.BrushMode значение NewBrushMode
1607   Вызывает SaveBrushConfig(CurrentBrushMode)
1610   Вызывает LoadBrushConfig(NewBrushMode)
1613   Объявляет — FPropertyChangedEvent BrushModePropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMeshVertexAttributePaintToolBrushProperties, BrushMode)));
1614   Вызывает ToolProperties->PostEditChangeProperty(BrushModePropertyChangedEvent)
1616   Вызывает ToolProperties->SaveConfig()
1617   Вызывает BrushProperties->SaveConfig()
1619   Вызывает UpdateBrushType(NewBrushMode)
1621   Вызывает SetFocusInViewport()
```

<a id="sym-258298"></a>

## UMeshVertexAttributePaintToolBase::IsInBrushMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1625 · function

```
bool UMeshVertexAttributePaintToolBase::IsInBrushMode() const
```

AST · строки 1625–1628

```
1627 Возвращает (ToolProperties && ToolProperties->EditingMode == EMeshVertexAttributePaintToolEditMode::Brush)
```

<a id="sym-258299"></a>

## UMeshVertexAttributePaintToolBase::SetBrushAreaMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1630 · function

```
void UMeshVertexAttributePaintToolBase::SetBrushAreaMode(EMeshVertexPaintBrushAreaType BrushAreaMode)
```

AST · строки 1630–1637

```
1632 Если (ToolProperties)
1634   Записывает в ToolProperties->BrushProperties.BrushAreaMode значение BrushAreaMode
1635   Вызывает SetFocusInViewport()
```

<a id="sym-258300"></a>

## UMeshVertexAttributePaintToolBase::IsVolumetricBrush

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1639 · function

```
bool UMeshVertexAttributePaintToolBase::IsVolumetricBrush() const
```

AST · строки 1639–1642

```
1641 Возвращает (ToolProperties && ToolProperties->BrushProperties.BrushAreaMode == EMeshVertexPaintBrushAreaType::Volumetric)
```

<a id="sym-258301"></a>

## UMeshVertexAttributePaintToolBase::OnBeginStroke

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1644 · function

```
void UMeshVertexAttributePaintToolBase::OnBeginStroke(const FRay & WorldRay)
```

AST · строки 1644–1725

```
1646 Если (!VertexData.IsValid())
1648   Завершает вызов без значения
1651 Записывает в bIsMirrorHiddenBecauseOfBrushStroke значение (ToolProperties && ToolProperties->MirrorProperties.bHideOnBrushStroke)
1653 Вызывает UpdateBrushPosition(WorldRay)
1655 Объявляет — const bool bPaintOpActive = (ToolProperties->BrushProperties.BrushMode != EMeshVertexAttributePaintToolEditOperation::Relax);
1658 Если (PaintBrushOpProperties && bPaintOpActive)
1660   Объявляет — float UseValue = ToolProperties->BrushProperties.AttributeValue;
1661   Если (GetInInvertStroke())
1663     Выбор ветви — switch (ToolProperties->BrushProperties.BrushMode)
1665       Ветка EMeshVertexAttributePaintToolEditOperation::Add
1666         Обновляет UseValue операцией *= с -1.0f
1667         Выходит из ближайшего цикла или switch — break;
1668       Ветка EMeshVertexAttributePaintToolEditOperation::Replace
1669         Записывает в UseValue значение 1.0f - UseValue
1670         Выходит из ближайшего цикла или switch — break;
1671       Ветка EMeshVertexAttributePaintToolEditOperation::Multiply
1672         Записывает в UseValue значение 1.0f + UseValue
1673         Выходит из ближайшего цикла или switch — break;
1674       Ветка EMeshVertexAttributePaintToolEditOperation::Invert
1675       Ветка EMeshVertexAttributePaintToolEditOperation::Relax
1676       Ветка default
1677         Выходит из ближайшего цикла или switch — break;
1680   Записывает в PaintBrushOpProperties->AttributeValue значение UseValue
1681   Записывает в PaintBrushOpProperties->EditOperation значение ToolProperties->BrushProperties.BrushMode
1682   Записывает в PaintBrushOpProperties->Strength значение 1.0f
1683   Вызывает PaintBrushOpProperties->SetFalloff(UMeshSculptToolBase::BrushProperties->BrushFalloffAmount)
1687 Если (SmoothBrushOpProperties)
1689   Записывает в SmoothBrushOpProperties->Strength значение ToolProperties->BrushProperties.AttributeValue
1690   Записывает в SmoothBrushOpProperties->Falloff значение UMeshSculptToolBase::BrushProperties->BrushFalloffAmount
1694 Записывает в LastStamp.WorldFrame значение GetBrushFrameWorld()
1695 Записывает в LastStamp.LocalFrame значение GetBrushFrameLocal()
1696 Записывает в LastStamp.Radius значение GetCurrentBrushRadius()
1697 Записывает в LastStamp.Falloff значение GetCurrentBrushFalloff()
1698 Записывает в LastStamp.Direction значение GetInInvertStroke() ? -1.0 : 1.0
1699 Записывает в LastStamp.Depth значение GetCurrentBrushDepth()
1700 Записывает в LastStamp.Power значение GetActivePressure() * GetCurrentBrushStrength()
1701 Записывает в LastStamp.TimeStamp значение FDateTime::Now()
1703 Объявляет — FSculptBrushOptions SculptOptions;
1704 Записывает в SculptOptions.ConstantReferencePlane значение GetCurrentStrokeReferencePlane()
1706 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
1707 Вызывает UseBrushOp->ConfigureOptions(SculptOptions)
1708 Вызывает UseBrushOp->BeginStroke(GetSculptMesh(), LastStamp, VertexROI)
1710 Записывает в bFirstStampPending значение true
1713 Вызывает BeginChange()
1717 Объявляет — const bool bRelaxActive = (ToolProperties->BrushProperties.BrushMode == EMeshVertexAttributePaintToolEditOperation::Relax) || GetInSmoothingStroke();
1721 Объявляет — const bool bAccumulating = bRelaxActive && ToolProperties->RelaxBrushAdvancedConfig.bAccumulate;
1723 Объявляет — using namespace UE::MeshVertexAttributePaintToolBase::Private;
1724 Вызывает StrokeAccumulator->Begin(bAccumulating ? EStampAccumulatorMode::Accumulate : EStampAccumulatorMode::GatedByMaxFalloff, VertexData)
```

<a id="sym-258302"></a>

## UMeshVertexAttributePaintToolBase::OnEndStroke

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1727 · function

```
void UMeshVertexAttributePaintToolBase::OnEndStroke()
```

AST · строки 1727–1755

```
1729 Если (!VertexData.IsValid())
1731   Завершает вызов без значения
1734 Записывает в bIsMirrorHiddenBecauseOfBrushStroke значение false
1736 Вызывает GetActiveBrushOp()->EndStroke(GetSculptMesh(), LastStamp, VertexROI)
1738 Вызывает UpdatePreview(&TriangleROI, &VertexROI)
1740 Вызывает StrokeAccumulator->End()
1743 Вызывает EndChange()
1745 Если (bPendingPickWeight)
1747   Если (GetSculptMesh()->IsTriangle(GetBrushTriangleID()) && ToolProperties->BrushProperties.BrushMode != EMeshVertexAttributePaintToolEditOperation::Relax)
1750     Записывает в ToolProperties->BrushProperties.AttributeValue значение GetCurrentWeightValueUnderBrush()
1751     Вызывает NotifyOfPropertyChangeByTool(ToolProperties)
1753   Вызывает EnableValuePicker(false)
```

<a id="sym-258303"></a>

## UMeshVertexAttributePaintToolBase::OnCancelStroke

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1757 · function

```
void UMeshVertexAttributePaintToolBase::OnCancelStroke()
```

AST · строки 1757–1769

```
1759 Если (!VertexData.IsValid())
1761   Завершает вызов без значения
1763 Если (const TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp())
1765   Вызывает UseBrushOp->CancelStroke()
1767 Вызывает StrokeAccumulator->End()
1768 Вызывает CancelChange()
```

<a id="sym-258304"></a>

## UMeshVertexAttributePaintToolBase::UpdateROI

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1771 · function

```
void UMeshVertexAttributePaintToolBase::UpdateROI(const FSculptBrushStamp & BrushStamp,int32 BrushTriangleID)
```

AST · строки 1771–1870

```
1773 Вызывает SCOPE_CYCLE_COUNTER(VertexAttributePaintTool_UpdateROI)
1775 Объявляет — const FVector3d& BrushPos = BrushStamp.LocalFrame.Origin;
1776 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
1777 Объявляет — const float RadiusSqr = GetCurrentBrushRadius() * GetCurrentBrushRadius();
1778 Объявляет — UE::Geometry::FAxisAlignedBox3d BrushBox( BrushPos - GetCurrentBrushRadius() * FVector3d::One(), BrushPos + GetCurrentBrushRadius() * FVector3d::One());
1782 Вызывает TriangleROI.Reset()
1784 Объявляет — int32 CenterTID = BrushTriangleID;
1785 Если (Mesh->IsTriangle(CenterTID))
1787   Вызывает TriangleROI.Add(CenterTID)
1790 Объявляет — FVector3d CenterNormal = Mesh->IsTriangle(CenterTID) ? Mesh->GetTriNormal(CenterTID) : FVector3d::One();
1792 Объявляет — const bool bVolumetric = IsVolumetricBrush();
1793 Объявляет — const bool bUseAngleThreshold = ToolProperties->BrushProperties.AngleThreshold < 180.0f;
1794 Объявляет — const double DotAngleThreshold = FMathd::Cos(ToolProperties->BrushProperties.AngleThreshold * FMathd::DegToRad);
1795 Объявляет — const bool bStopAtUVSeams = ToolProperties->BrushProperties.bUVSeams;
1796 Объявляет — const bool bStopAtNormalSeams = ToolProperties->BrushProperties.bNormalSeams;
1798 Объявляет — auto CheckEdgeCriteria = [&](int32 t1, int32 t2) -> bool { if (bUseAngleThreshold == false || CenterNormal.Dot(Mesh->GetTriNormal(t2)) > DotAngleThreshold) { int32 eid = Mesh->FindEdgeFromTriPair(t1, t2); if (bStopAtUVSeams == false || UVSeamEdges[eid] == false) { if (bStopAtNormalSeams == false || NormalSeamEdges[eid] == false) { return true; } } } return false; };
1814 Если (bVolumetric)
1816   Вызывает Octree.RangeQuery(BrushBox, [&](int TriIdx) { if ((Mesh->GetTriCentroid(TriIdx) - BrushPos).SquaredLength() < RadiusSqr) { TriangleROI.Add(TriIdx); } })
1824 Иначе
1826   Если (Mesh->IsTriangle(CenterTID))
1828     Объявляет — TArray<int32> StartROI;
1829     Вызывает StartROI.Add(CenterTID)
1830     Вызывает UE::Geometry::FMeshConnectedComponents::GrowToConnectedTriangles(Mesh, StartROI, TriangleROI, &TempROIBuffer, [&](int t1, int t2) { if ((Mesh->GetTriCentroid(t2) - BrushPos).SquaredLength() < RadiusSqr) { return CheckEdgeCriteria(t1, t2); } return false; })
1843 Вызывает VertexSetBuffer.Reset()
1844 Перебор — for (int32 tid : TriangleROI)
1846   Объявляет — UE::Geometry::FIndex3i Tri = Mesh->GetTriangle(tid);
1847   Вызывает VertexSetBuffer.Add(Tri.A)
1847   Вызывает VertexSetBuffer.Add(Tri.B)
1847   Вызывает VertexSetBuffer.Add(Tri.C)
1851 Если (ToolProperties->BrushProperties.VisibilityFilter != EMeshVertexAttributePaintToolVisibilityType::None)
1853   Объявляет — TArray<int32> ResultBuffer;
1854   Вызывает ApplyVisibilityFilter(VertexSetBuffer, TempROIBuffer, ResultBuffer)
1857 Вызывает VertexROI.SetNum(0, EAllowShrinking::No)
1859 Вызывает BufferUtil::AppendElements(VertexROI, VertexSetBuffer)
1862 Вызывает ROITriangleBuffer.Reserve(TriangleROI.Num())
1863 Вызывает ROITriangleBuffer.SetNum(0, EAllowShrinking::No)
1864 Перебор — for (int32 tid : TriangleROI)
1866   Вызывает ROITriangleBuffer.Add(tid)
1868 Вызывает ROIWeightValueBuffer.SetNum(VertexROI.Num(), EAllowShrinking::No)
1869 Вызывает SyncWeightBufferWithMesh()
```

<a id="sym-258305"></a>

## UMeshVertexAttributePaintToolBase::UpdateROI::__anonc0e1fbf62b02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1799 · function

```
bool UMeshVertexAttributePaintToolBase::UpdateROI::__anonc0e1fbf62b02(int32 t1, int32 t2)
```

Лямбда AST · строки 1799–1812

```
1798 Захват лямбды — [&]
1800 Если (bUseAngleThreshold == false || CenterNormal.Dot(Mesh->GetTriNormal(t2)) > DotAngleThreshold)
1802   Объявляет — int32 eid = Mesh->FindEdgeFromTriPair(t1, t2);
1803   Если (bStopAtUVSeams == false || UVSeamEdges[eid] == false)
1805     Если (bStopAtNormalSeams == false || NormalSeamEdges[eid] == false)
1807       Возвращает true
1811 Возвращает false
```

<a id="sym-258306"></a>

## UMeshVertexAttributePaintToolBase::UpdateROI::__anonc0e1fbf62c02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1817 · function

```
UMeshVertexAttributePaintToolBase::UpdateROI::__anonc0e1fbf62c02(int TriIdx)
```

Лямбда AST · строки 1817–1822

```
1817 Захват лямбды — [&]
1818 Если ((Mesh->GetTriCentroid(TriIdx) - BrushPos).SquaredLength() < RadiusSqr)
1820   Вызывает TriangleROI.Add(TriIdx)
```

<a id="sym-258307"></a>

## UMeshVertexAttributePaintToolBase::UpdateROI::__anonc0e1fbf62d02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1832 · function

```
UMeshVertexAttributePaintToolBase::UpdateROI::__anonc0e1fbf62d02(int t1, int t2)
```

Лямбда AST · строки 1832–1838

```
1831 Захват лямбды — [&]
1833 Если ((Mesh->GetTriCentroid(t2) - BrushPos).SquaredLength() < RadiusSqr)
1835   Возвращает CheckEdgeCriteria(t1, t2)
1837 Возвращает false
```

<a id="sym-258308"></a>

## UMeshVertexAttributePaintToolBase::UpdateStampPosition

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1872 · function

```
bool UMeshVertexAttributePaintToolBase::UpdateStampPosition(const FRay & WorldRay)
```

AST · строки 1872–1927

```
1874 Вызывает CalculateBrushRadius()
1876 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
1878 Объявляет — ESculptBrushOpTargetType TargetType = UseBrushOp->GetBrushTargetType();
1879 Выбор ветви — switch (TargetType)
1881   Ветка ESculptBrushOpTargetType::SculptMesh
1882   Ветка ESculptBrushOpTargetType::TargetMesh
1883     Вызывает UpdateBrushPositionOnSculptMesh(WorldRay, true)
1884     Выходит из ближайшего цикла или switch — break;
1885   Ветка ESculptBrushOpTargetType::ActivePlane
1886     Вызывает check(false)
1887     Вызывает UpdateBrushPositionOnActivePlane(WorldRay)
1888     Выходит из ближайшего цикла или switch — break;
1891 Если (UseBrushOp->GetAlignStampToView() || IsVolumetricBrush())
1893   Вызывает AlignBrushToView()
1896 Записывает в CurrentStamp значение LastStamp
1897 Записывает в CurrentStamp.DeltaTime значение FMathd::Min((FDateTime::Now() - LastStamp.TimeStamp).GetTotalSeconds(), 1.0)
1898 Записывает в CurrentStamp.WorldFrame значение GetBrushFrameWorld()
1899 Записывает в CurrentStamp.LocalFrame значение GetBrushFrameLocal()
1900 Записывает в CurrentStamp.Power значение GetActivePressure() * GetCurrentBrushStrength()
1901 Записывает в CurrentStamp.Falloff значение GetCurrentBrushFalloff()
1903 Записывает в CurrentStamp.PrevLocalFrame значение LastStamp.LocalFrame
1904 Записывает в CurrentStamp.PrevWorldFrame значение LastStamp.WorldFrame
1906 Объявляет — const EAxis::Type MirrorAxis = GetMirrorAxis();
1909 Записывает в MirrorCurrentStamp значение CurrentStamp
1910 Записывает в MirrorCurrentStamp.LocalFrame значение ComputeMirroredFrame(CurrentStamp.LocalFrame)
1911 Записывает в MirrorCurrentStamp.WorldFrame значение MirrorCurrentStamp.LocalFrame
1912 Вызывает MirrorCurrentStamp.WorldFrame.Transform(CurTargetTransform)
1913 Записывает в MirrorCurrentStamp.PrevLocalFrame значение ComputeMirroredFrame(CurrentStamp.PrevLocalFrame)
1914 Записывает в MirrorCurrentStamp.PrevWorldFrame значение MirrorCurrentStamp.PrevLocalFrame
1915 Вызывает MirrorCurrentStamp.PrevWorldFrame.Transform(CurTargetTransform)
1917 Объявляет — FVector3d MoveDelta = CurrentStamp.LocalFrame.Origin - CurrentStamp.PrevLocalFrame.Origin;
1919 Если (!bFirstStampPending && UseBrushOp->IgnoreZeroMovements() && MoveDelta.SquaredLength() < 0.1 * CurrentBrushRadius)
1921   Возвращает false
1924 Записывает в bFirstStampPending значение false
1926 Возвращает true
```

<a id="sym-258309"></a>

## UMeshVertexAttributePaintToolBase::ApplyStamp

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1929 · function

```
bool UMeshVertexAttributePaintToolBase::ApplyStamp(const FSculptBrushStamp & InStamp)
```

AST · строки 1929–1956

```
1931 Вызывает SCOPE_CYCLE_COUNTER(VertexAttributePaintTool_ApplyStamp)
1933 Если (!VertexData.IsValid())
1935   Возвращает false
1938 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
1941 Объявляет — FMeshVertexAttributePaintToolBrushOpBase* WeightBrushOp = static_cast<FMeshVertexAttributePaintToolBrushOpBase*>(UseBrushOp.Get());
1942 Записывает в WeightBrushOp->bApplyRadiusLimit значение IsInBrushMode()
1944 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
1947 Вызывает StrokeAccumulator->PrepareStampInput(VertexROI, ROIWeightValueBuffer)
1948 Вызывает WeightBrushOp->ApplyStampByVertices(Mesh, InStamp, VertexROI, StrokeAccumulator->MakeVertexWeightFunc(), ROIWeightValueBuffer)
1949 Вызывает StrokeAccumulator->FinalizeStampOutput(VertexROI, ROIWeightValueBuffer, [this, &InStamp, Mesh](int32 V) { return ComputeStampFalloffAtVertex(InStamp, Mesh->GetVertex(V)); })
1955 Возвращает SyncMeshWithWeightBuffer()
```

<a id="sym-258310"></a>

## UMeshVertexAttributePaintToolBase::ApplyStamp::__anonc0e1fbf62e02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1951 · function

```
UMeshVertexAttributePaintToolBase::ApplyStamp::__anonc0e1fbf62e02(int32 V)
```

Лямбда AST · строки 1951–1953

```
1950 Захват лямбды — [this, &InStamp, Mesh]
1952 Возвращает ComputeStampFalloffAtVertex(InStamp, Mesh->GetVertex(V))
```

<a id="sym-258311"></a>

## UMeshVertexAttributePaintToolBase::ComputeStampFalloffAtVertex

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1958 · function

```
float UMeshVertexAttributePaintToolBase::ComputeStampFalloffAtVertex(const FSculptBrushStamp & Stamp,const FVector3d & VertexPos)
```

AST · строки 1958–1972

```
1966 Объявляет — const TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
1967 Если (!UseBrushOp.IsValid() || !UseBrushOp->Falloff.IsValid())
1969   Возвращает 1.0f
1971 Возвращает (float)UseBrushOp->Falloff->Evaluate(Stamp, VertexPos)
```

<a id="sym-258312"></a>

## UMeshVertexAttributePaintToolBase::SyncMeshWithWeightBuffer

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1974 · function

```
bool UMeshVertexAttributePaintToolBase::SyncMeshWithWeightBuffer()
```

AST · строки 1974–1993

```
1976 Объявляет — int32 NumModified = 0;
1977 Если (VertexData.IsValid())
1980   Объявляет — const int32 NumVertexROI = VertexROI.Num();
1981   Цикл — for (int32 VertexROIIndex = 0; VertexROIIndex < NumVertexROI; ++VertexROIIndex)
1983     Объявляет — const int VertIdx = VertexROI[VertexROIIndex];
1984     Если (VertIdx != INDEX_NONE)
1986       Объявляет — const float NewValue = ROIWeightValueBuffer[VertexROIIndex];
1987       Вызывает VertexData.SetValue(VertIdx, NewValue)
1988       Операция — NumModified++
1992 Возвращает (NumModified > 0)
```

<a id="sym-258313"></a>

## UMeshVertexAttributePaintToolBase::SyncWeightBufferWithMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 1995 · function

```
bool UMeshVertexAttributePaintToolBase::SyncWeightBufferWithMesh()
```

AST · строки 1995–2014

```
1997 Объявляет — int32 NumModified = 0;
1998 Если (VertexData.IsValid())
2001   Объявляет — const int32 NumVertexROI = VertexROI.Num();
2002   Цикл — for (int32 VertexROIIndex = 0; VertexROIIndex < NumVertexROI; ++VertexROIIndex)
2004     Объявляет — const int VertIdx = VertexROI[VertexROIIndex];
2005     Объявляет — const float CurWeight = VertexData.GetValue(VertIdx);
2006     Если (ROIWeightValueBuffer[VertexROIIndex] != CurWeight)
2008       Записывает в ROIWeightValueBuffer[VertexROIIndex] значение CurWeight
2009       Операция — NumModified++
2013 Возвращает (NumModified > 0)
```

<a id="sym-258314"></a>

## UE::MeshVertexAttributePaintToolBase::Private::FindPolylineSelfIntersection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2020 · function

```
bool UE::MeshVertexAttributePaintToolBase::Private::FindPolylineSelfIntersection(const TArray<UE::Math::TVector2<RealType>> & Polyline,UE::Math::TVector2<RealType> & IntersectionPointOut,UE::Geometry::FIndex2i & IntersectionIndexOut,bool bParallel=true)
```

AST · строки 2020–2050

```
2026 Объявляет — int32 N = Polyline.Num();
2027 Объявляет — std::atomic<bool> bSelfIntersects(false);
2028 Вызывает ParallelFor(N - 1, [&](int32 i) { UE::Geometry::TSegment2<RealType> SegA(Polyline[i], Polyline[i + 1]); for (int32 j = i + 2; j < N - 1 && bSelfIntersects == false; ++j) { UE::Geometry::TSegment2<RealType> SegB(Polyline[j], Polyline[j + 1]); if (SegA.Intersects(SegB) && bSelfIntersects == false) { bool ExpectedValue = false; if (std::atomic_compare_exchange_strong(&bSelfIntersects, &ExpectedValue, true)) { UE::Geometry::TIntrSegment2Segment2<RealType> Intersection(SegA, SegB); Intersection.Find(); IntersectionPointOut = Intersection.Point0; IntersectionIndexOut = UE::Geometry::FIndex2i(i, j); return; } } } }, (bParallel) ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
2049 Возвращает bSelfIntersects
```

<a id="sym-258315"></a>

## UE::MeshVertexAttributePaintToolBase::Private::FindPolylineSelfIntersection::__anonc0e1fbf62f02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2029 · function

```
UE::MeshVertexAttributePaintToolBase::Private::FindPolylineSelfIntersection::__anonc0e1fbf62f02(int32 i)
```

Лямбда AST · строки 2029–2047

```
2028 Захват лямбды — [&]
2030 Объявляет — UE::Geometry::TSegment2<RealType> SegA(Polyline[i], Polyline[i + 1]);
2031 Цикл — for (int32 j = i + 2; j < N - 1 && bSelfIntersects == false; ++j)
2033   Объявляет — UE::Geometry::TSegment2<RealType> SegB(Polyline[j], Polyline[j + 1]);
2034   Если (SegA.Intersects(SegB) && bSelfIntersects == false)
2036     Объявляет — bool ExpectedValue = false;
2037     Если (std::atomic_compare_exchange_strong(&bSelfIntersects, &ExpectedValue, true))
2039       Объявляет — UE::Geometry::TIntrSegment2Segment2<RealType> Intersection(SegA, SegB);
2040       Вызывает Intersection.Find()
2041       Записывает в IntersectionPointOut значение Intersection.Point0
2042       Записывает в IntersectionIndexOut значение UE::Geometry::FIndex2i(i, j)
2043       Завершает вызов без значения
```

<a id="sym-258316"></a>

## UE::MeshVertexAttributePaintToolBase::Private::FindPolylineSegmentIntersection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2055 · function

```
bool UE::MeshVertexAttributePaintToolBase::Private::FindPolylineSegmentIntersection(const TArray<UE::Math::TVector2<RealType>> & Polyline,const UE::Geometry::TSegment2<RealType> & Segment,UE::Math::TVector2<RealType> & IntersectionPointOut,int & IntersectionIndexOut)
```

AST · строки 2055–2076

```
2062 Объявляет — int32 N = Polyline.Num();
2063 Цикл — for (int32 i = 0; i < N - 1; ++i)
2065   Объявляет — UE::Geometry::TSegment2<RealType> PolySeg(Polyline[i], Polyline[i + 1]);
2066   Если (Segment.Intersects(PolySeg))
2068     Объявляет — UE::Geometry::TIntrSegment2Segment2<RealType> Intersection(Segment, PolySeg);
2069     Вызывает Intersection.Find()
2070     Записывает в IntersectionPointOut значение Intersection.Point0
2071     Записывает в IntersectionIndexOut значение i
2072     Возвращает true
2075 Возвращает false
```

<a id="sym-258317"></a>

## UE::MeshVertexAttributePaintToolBase::Private::ApproxSelfClipPolyline

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2079 · function

```
bool UE::MeshVertexAttributePaintToolBase::Private::ApproxSelfClipPolyline(TArray<FVector2f> & Polyline)
```

AST · строки 2079–2144

```
2081 Объявляет — int32 N = Polyline.Num();
2084 Если (UE::Geometry::Distance(Polyline[0], Polyline[N - 1]) < 0.0001f)
2086   Возвращает true
2089 Объявляет — FVector2f IntersectPoint;
2090 Объявляет — UE::Geometry::FIndex2i IntersectionIndex(-1, -1);
2091 Объявляет — bool bSelfIntersects = FindPolylineSelfIntersection(Polyline, IntersectPoint, IntersectionIndex);
2092 Если (bSelfIntersects)
2094   Объявляет — TArray<FVector2f> NewPolyline;
2095   Вызывает NewPolyline.Add(IntersectPoint)
2096   Цикл — for (int32 i = IntersectionIndex.A; i <= IntersectionIndex.B; ++i)
2098     Вызывает NewPolyline.Add(Polyline[i])
2100   Вызывает NewPolyline.Add(IntersectPoint)
2101   Записывает в Polyline значение MoveTemp(NewPolyline)
2102   Возвращает true
2106 Объявляет — FVector2f StartDirOut = UE::Geometry::Normalized(Polyline[0] - Polyline[1]);
2107 Объявляет — UE::Geometry::FLine2f StartLine(Polyline[0], StartDirOut);
2108 Объявляет — FVector2f EndDirOut = UE::Geometry::Normalized(Polyline[N - 1] - Polyline[N - 2]);
2109 Объявляет — UE::Geometry::FLine2f EndLine(Polyline[N - 1], EndDirOut);
2110 Объявляет — UE::Geometry::FIntrLine2Line2f LineIntr(StartLine, EndLine);
2111 Объявляет — bool bIntersects = false;
2112 Если (LineIntr.Find())
2114   Записывает в bIntersects значение LineIntr.IsSimpleIntersection() && (LineIntr.Segment1Parameter > 0) && (LineIntr.Segment2Parameter > 0)
2115   Если (bIntersects)
2117     Вызывает Polyline.Add(StartLine.PointAt(LineIntr.Segment1Parameter))
2118     Вызывает Polyline.Add(StartLine.Origin)
2119     Возвращает true
2124 Объявляет — UE::Geometry::FAxisAlignedBox2f Bounds;
2125 Перебор — for (const FVector2f& P : Polyline)
2127   Вызывает Bounds.Contain(P)
2129 Объявляет — float Size = Bounds.DiagonalLength();
2131 Объявляет — FVector2f StartPos = Polyline[0] + 0.001f * StartDirOut;
2132 Если (FindPolylineSegmentIntersection(Polyline, UE::Geometry::FSegment2f(StartPos, StartPos + 2 * Size * StartDirOut), IntersectPoint, IntersectionIndex.A))
2134   Возвращает true
2137 Объявляет — FVector2f EndPos = Polyline[N - 1] + 0.001f * EndDirOut;
2138 Если (FindPolylineSegmentIntersection(Polyline, UE::Geometry::FSegment2f(EndPos, EndPos + 2 * Size * EndDirOut), IntersectPoint, IntersectionIndex.A))
2140   Возвращает true
2143 Возвращает false
```

<a id="sym-258318"></a>

## UMeshVertexAttributePaintToolBase::HasSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2147 · function

```
bool UMeshVertexAttributePaintToolBase::HasSelection() const
```

AST · строки 2147–2154

```
2149 Если (MeshSelector)
2151   Возвращает MeshSelector->IsAnyComponentSelected()
2153 Возвращает false
```

<a id="sym-258319"></a>

## UMeshVertexAttributePaintToolBase::GrowSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2156 · function

```
void UMeshVertexAttributePaintToolBase::GrowSelection() const
```

AST · строки 2156–2163

```
2158 Если (MeshSelector)
2160   Вызывает MeshSelector->GrowSelection()
2161   Вызывает SetFocusInViewport()
```

<a id="sym-258320"></a>

## UMeshVertexAttributePaintToolBase::ShrinkSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2165 · function

```
void UMeshVertexAttributePaintToolBase::ShrinkSelection() const
```

AST · строки 2165–2172

```
2167 Если (MeshSelector)
2169   Вызывает MeshSelector->ShrinkSelection()
2170   Вызывает SetFocusInViewport()
```

<a id="sym-258321"></a>

## UMeshVertexAttributePaintToolBase::InvertSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2174 · function

```
void UMeshVertexAttributePaintToolBase::InvertSelection() const
```

AST · строки 2174–2181

```
2176 Если (MeshSelector)
2178   Вызывает MeshSelector->InvertSelection()
2179   Вызывает SetFocusInViewport()
```

<a id="sym-258322"></a>

## UMeshVertexAttributePaintToolBase::FloodSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2183 · function

```
void UMeshVertexAttributePaintToolBase::FloodSelection() const
```

AST · строки 2183–2190

```
2185 Если (MeshSelector)
2187   Вызывает MeshSelector->FloodSelection()
2188   Вызывает SetFocusInViewport()
```

<a id="sym-258323"></a>

## UMeshVertexAttributePaintToolBase::SelectBorder

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2192 · function

```
void UMeshVertexAttributePaintToolBase::SelectBorder() const
```

AST · строки 2192–2199

```
2194 Если (MeshSelector)
2196   Вызывает MeshSelector->SelectBorder()
2197   Вызывает SetFocusInViewport()
```

<a id="sym-258324"></a>

## UMeshVertexAttributePaintToolBase::SetComponentSelectionMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2203 · function

```
void UMeshVertexAttributePaintToolBase::SetComponentSelectionMode(EComponentSelectionMode NewMode)
```

AST · строки 2203–2214

```
2205 Если (ToolProperties)
2207   Записывает в ToolProperties->SelectionProperties.ComponentSelectionMode значение NewMode
2208   Если (MeshSelector)
2210     Вызывает MeshSelector->SetComponentSelectionMode(NewMode)
2212   Вызывает SetFocusInViewport()
```

<a id="sym-258325"></a>

## UMeshVertexAttributePaintToolBase::GetSelectedVertices

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2216 · function

```
const TArray<int32> & UMeshVertexAttributePaintToolBase::GetSelectedVertices() const
```

Границы Ctags · строки 2216–2224

```
2218 Объявляет — static TArray<int32> EmptySelection;
2219 Если (MeshSelector)
2221   Возвращает MeshSelector->GetSelectedVertices()
2223 Возвращает EmptySelection
```

<a id="sym-258326"></a>

## UMeshVertexAttributePaintToolBase::ApplyValueToSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2226 · function

```
void UMeshVertexAttributePaintToolBase::ApplyValueToSelection(EMeshVertexAttributePaintToolEditOperation Operation,float InValue,bool bWithTransaction)
```

AST · строки 2226–2296

```
2228 Если (!VertexData.IsValid())
2230   Завершает вызов без значения
2233 Записывает в VertexROI значение UMeshVertexAttributePaintToolBase::GetSelectedVertices()
2234 Если (VertexROI.IsEmpty())
2236   Завершает вызов без значения
2239 Если (bWithTransaction)
2241   Вызывает BeginChange()
2243 Объявляет — using namespace UE::MeshVertexAttributePaintToolBase::Private;
2245 Если (FDynamicMesh3* Mesh = GetSculptMesh())
2247   Вызывает ROIWeightValueBuffer.SetNum(VertexROI.Num(), EAllowShrinking::No)
2248   Вызывает SyncWeightBufferWithMesh()
2250   Если (Operation == EMeshVertexAttributePaintToolEditOperation::Relax)
2254     Объявляет — constexpr int32 NumRelaxIterations = 5;
2256     Объявляет — auto GetVertexWeightFunc = [this](int32 V) -> double { return VertexData.GetValue(V); };
2261     Цикл — for (int32 Itr = 0; Itr < NumRelaxIterations; ++Itr)
2263       Вызывает FMeshVertexAttributePaintToolSmoothBrushOp::ApplyToVerticesStatic( Mesh, VertexROI, GetVertexWeightFunc, CotangentEdgeWeights, ROIWeightValueBuffer, /*SmoothingFactor*/InValue, /*bApplyRadiusLimit*/false, CurrentStamp.LocalFrame.Origin, CurrentStamp.Radius)
2269       Вызывает SyncMeshWithWeightBuffer()
2272   Иначе
2274     Объявляет — auto GetVertexWeightFunc = [this](int32 V) -> double { return VertexData.GetPreChangeValue(V); };
2279     Вызывает FMeshVertexAttributePaintToolPaintBrushOp::ApplyToVerticesStatic( Mesh, VertexROI, GetVertexWeightFunc, ROIWeightValueBuffer, Operation, InValue, /*bApplyRadiusLimit*/false, CurrentStamp.LocalFrame.Origin, CurrentStamp.Radius)
2285     Вызывает SyncMeshWithWeightBuffer()
2290 Вызывает UpdatePreview()
2291 Если (bWithTransaction)
2293   Вызывает EndChange()
2295 Вызывает SetFocusInViewport()
```

<a id="sym-258327"></a>

## UMeshVertexAttributePaintToolBase::ApplyValueToSelection::__anonc0e1fbf63002

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2257 · function

```
double UMeshVertexAttributePaintToolBase::ApplyValueToSelection::__anonc0e1fbf63002(int32 V)
```

Лямбда AST · строки 2257–2259

```
2256 Захват лямбды — [this]
2258 Возвращает VertexData.GetValue(V)
```

<a id="sym-258328"></a>

## UMeshVertexAttributePaintToolBase::ApplyValueToSelection::__anonc0e1fbf63102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2275 · function

```
double UMeshVertexAttributePaintToolBase::ApplyValueToSelection::__anonc0e1fbf63102(int32 V)
```

Лямбда AST · строки 2275–2277

```
2274 Захват лямбды — [this]
2276 Возвращает VertexData.GetPreChangeValue(V)
```

<a id="sym-258329"></a>

## UMeshVertexAttributePaintToolBase::PruneSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2298 · function

```
void UMeshVertexAttributePaintToolBase::PruneSelection(float Threshold)
```

AST · строки 2298–2324

```
2300 Если (!VertexData.IsValid())
2302   Завершает вызов без значения
2305 Объявляет — const TArray<int32>& SelectVertices = UMeshVertexAttributePaintToolBase::GetSelectedVertices();
2306 Если (SelectVertices.IsEmpty())
2308   Завершает вызов без значения
2311 Вызывает BeginChange()
2313 Перебор — for (int32 VertexIdx : SelectVertices)
2315   Объявляет — float CurrentValue = VertexData.GetValue(VertexIdx);
2316   Объявляет — float PrunedValue = CurrentValue >= Threshold ? CurrentValue : 0.0f;
2317   Вызывает VertexData.SetValue(VertexIdx, PrunedValue)
2320 Вызывает UpdatePreview()
2321 Вызывает EndChange()
2323 Вызывает SetFocusInViewport()
```

<a id="sym-258330"></a>

## UMeshVertexAttributePaintToolBase::CopyAverageFromSelectionToClipboard

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2331 · function

```
void UMeshVertexAttributePaintToolBase::CopyAverageFromSelectionToClipboard()
```

AST · строки 2331–2359

```
2333 Объявляет — using namespace UE::MeshVertexAttributePaintToolBase::Private;
2335 Если (!VertexData.IsValid())
2337   Завершает вызов без значения
2340 Объявляет — const TArray<int32>& SelectVertices = GetSelectedVertices();
2341 Если (SelectVertices.IsEmpty())
2343   Объявляет — const FText NotificationText = FText::FromString(TEXT("No vertices were selected. Nothing was copied to the clipboard."));
2344   Вызывает ShowEditorMessage(ELogVerbosity::Error, NotificationText)
2345   Завершает вызов без значения
2348 Объявляет — const float AverageValue = VertexData.GetAverageValue(SelectVertices);
2351 Объявляет — const FString ClipboardString = FString::Format(TEXT("{0}{1}"), { CopyAverageFromSelectionToClipboardIdentifier, FString::SanitizeFloat(AverageValue) });
2352 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardString)
2355 Объявляет — const FText NotificationText = FText::FromString("Selection average value copied to clipboard.");
2356 Вызывает ShowEditorMessage(ELogVerbosity::Log, NotificationText)
2358 Вызывает SetFocusInViewport()
```

<a id="sym-258331"></a>

## UMeshVertexAttributePaintToolBase::PasteValueToSelectionFromClipboard

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2361 · function

```
void UMeshVertexAttributePaintToolBase::PasteValueToSelectionFromClipboard()
```

AST · строки 2361–2403

```
2363 Объявляет — using namespace UE::MeshVertexAttributePaintToolBase::Private;
2365 Если (!HasSelection())
2367   Объявляет — const FText NotificationText = FText::FromString("No vertices were selected. Nothing was pasted.");
2368   Вызывает ShowEditorMessage(ELogVerbosity::Error, NotificationText)
2369   Завершает вызов без значения
2373 Объявляет — FString ClipboardContent;
2374 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
2375 Если (!ClipboardContent.StartsWith(CopyAverageFromSelectionToClipboardIdentifier))
2377   Объявляет — const FText NotificationText = FText::FromString("Failed to paste value from clipboard. Format is incompatible.");
2378   Вызывает ShowEditorMessage(ELogVerbosity::Fatal, NotificationText)
2379   Завершает вызов без значения
2383 Объявляет — const FString StringValue = ClipboardContent.RightChop(CopyAverageFromSelectionToClipboardIdentifier.Len());
2384 Объявляет — float ValueToPaste = 0.0f;
2385 Если (StringValue.IsNumeric())
2387   Вызывает LexFromString(ValueToPaste, *StringValue)
2388   Записывает в ValueToPaste значение FMath::Clamp(ValueToPaste, 0.0f, 1.0f)
2390   Вызывает ApplyValueToSelection(EMeshVertexAttributePaintToolEditOperation::Replace, ValueToPaste)
2392 Иначе
2394   Объявляет — const FText NotificationText = FText::FromString("Failed to paste value from clipboard, Value from the clipboard is not numeric.");
2395   Вызывает ShowEditorMessage(ELogVerbosity::Warning, NotificationText)
2399 Объявляет — const FText NotificationText = FText::FromString("Pasted weights.");
2400 Вызывает ShowEditorMessage(ELogVerbosity::Log, NotificationText)
2402 Вызывает SetFocusInViewport()
```

<a id="sym-258332"></a>

## UMeshVertexAttributePaintToolBase::OnSelectionModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2405 · function

```
void UMeshVertexAttributePaintToolBase::OnSelectionModified()
```

AST · строки 2405–2408

```
2406 Пустое тело функции.
```

<a id="sym-258333"></a>

## UMeshVertexAttributePaintToolBase::HaveVisibilityFilter

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2411 · function

```
bool UMeshVertexAttributePaintToolBase::HaveVisibilityFilter() const
```

AST · строки 2411–2414

```
2413 Возвращает (ToolProperties && ToolProperties->BrushProperties.VisibilityFilter != EMeshVertexAttributePaintToolVisibilityType::None)
```

<a id="sym-258334"></a>

## UMeshVertexAttributePaintToolBase::ApplyVisibilityFilter

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2416 · function

```
void UMeshVertexAttributePaintToolBase::ApplyVisibilityFilter(TSet<int32> & Vertices,TArray<int32> & ROIBuffer,TArray<int32> & OutputBuffer)
```

AST · строки 2416–2433

```
2418 Вызывает ROIBuffer.SetNum(0, EAllowShrinking::No)
2419 Вызывает ROIBuffer.Reserve(Vertices.Num())
2420 Перебор — for (int32 VertexIdx : Vertices)
2422   Вызывает ROIBuffer.Add(VertexIdx)
2425 Вызывает OutputBuffer.Reset()
2426 Вызывает ApplyVisibilityFilter(ROIBuffer, OutputBuffer)
2428 Вызывает Vertices.Reset()
2429 Перебор — for (int32 VertexIdx : OutputBuffer)
2431   Вызывает Vertices.Add(VertexIdx)
```

<a id="sym-258335"></a>

## UMeshVertexAttributePaintToolBase::ApplyVisibilityFilter

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2435 · function

```
void UMeshVertexAttributePaintToolBase::ApplyVisibilityFilter(const TArray<int32> & Vertices,TArray<int32> & VisibleVertices)
```

AST · строки 2435–2486

```
2437 Если (!HaveVisibilityFilter())
2439   Записывает в VisibleVertices значение Vertices
2440   Завершает вызов без значения
2443 Объявляет — FViewCameraState StateOut;
2444 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(StateOut)
2445 Объявляет — FTransform3d LocalToWorld = UE::ToolTarget::GetLocalToWorldTransform(Target);
2446 Объявляет — FVector3d LocalEyePosition(LocalToWorld.InverseTransformPosition(StateOut.Position));
2448 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
2450 Объявляет — int32 NumVertices = Vertices.Num();
2452 Вызывает VisibilityFilterBuffer.SetNum(NumVertices, EAllowShrinking::No)
2453 Вызывает ParallelFor(NumVertices, [&](int32 idx) { VisibilityFilterBuffer[idx] = true; UE::Geometry::FVertexInfo VertexInfo; Mesh->GetVertex(Vertices[idx], VertexInfo, true, false, false); const FVector3d Centroid = VertexInfo.Position; const FVector3d FaceNormal = (FVector3d)VertexInfo.Normal; const FVector3d CameraToVertexNormal = UE::Geometry::Normalized(Centroid - LocalEyePosition); if (!FaceNormal.IsZero() && FaceNormal.Dot(CameraToVertexNormal) > 0) { VisibilityFilterBuffer[idx] = false; } else if (ToolProperties->BrushProperties.VisibilityFilter == EMeshVertexAttributePaintToolVisibilityType::Unoccluded) { const FVector RayDirection = CameraToVertexNormal; const FVector RayOrigin = LocalEyePosition; const double MaxDistance = (LocalEyePosition - Centroid).Size() - UE_SMALL_NUMBER; const int32 HitTID = Octree.FindNearestHitObject(FRay3d(RayOrigin, RayDirection), MaxDistance); if (HitTID != IndexConstants::InvalidID && Mesh->IsTriangle(HitTID)) { VisibilityFilterBuffer[idx] = false; } } })
2478 Вызывает VisibleVertices.Reset()
2479 Цикл — for (int32 k = 0; k < NumVertices; ++k)
2481   Если (VisibilityFilterBuffer[k])
2483     Вызывает VisibleVertices.Add(Vertices[k])
```

<a id="sym-258336"></a>

## UMeshVertexAttributePaintToolBase::ApplyVisibilityFilter::__anonc0e1fbf63202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2454 · function

```
UMeshVertexAttributePaintToolBase::ApplyVisibilityFilter::__anonc0e1fbf63202(int32 idx)
```

Лямбда AST · строки 2454–2476

```
2453 Захват лямбды — [&]
2455 Записывает в VisibilityFilterBuffer[idx] значение true
2456 Объявляет — UE::Geometry::FVertexInfo VertexInfo;
2457 Вызывает Mesh->GetVertex(Vertices[idx], VertexInfo, true, false, false)
2458 Объявляет — const FVector3d Centroid = VertexInfo.Position;
2459 Объявляет — const FVector3d FaceNormal = (FVector3d)VertexInfo.Normal;
2460 Объявляет — const FVector3d CameraToVertexNormal = UE::Geometry::Normalized(Centroid - LocalEyePosition);
2461 Если (!FaceNormal.IsZero() && FaceNormal.Dot(CameraToVertexNormal) > 0)
2463   Записывает в VisibilityFilterBuffer[idx] значение false
2465 Иначе
2465   Если (ToolProperties->BrushProperties.VisibilityFilter == EMeshVertexAttributePaintToolVisibilityType::Unoccluded)
2467     Объявляет — const FVector RayDirection = CameraToVertexNormal;
2468     Объявляет — const FVector RayOrigin = LocalEyePosition;
2469     Объявляет — const double MaxDistance = (LocalEyePosition - Centroid).Size() - UE_SMALL_NUMBER;
2470     Объявляет — const int32 HitTID = Octree.FindNearestHitObject(FRay3d(RayOrigin, RayDirection), MaxDistance);
2471     Если (HitTID != IndexConstants::InvalidID && Mesh->IsTriangle(HitTID))
2473       Записывает в VisibilityFilterBuffer[idx] значение false
```

<a id="sym-258337"></a>

## UMeshVertexAttributePaintToolBase::FindHitSculptMeshTriangleConst

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2490 · function

```
int32 UMeshVertexAttributePaintToolBase::FindHitSculptMeshTriangleConst(const FRay3d & LocalRay) const
```

AST · строки 2490–2517

```
2492 Если (!IsInBrushMode())
2494   Возвращает IndexConstants::InvalidID
2497 Если (GetBrushCanHitBackFaces())
2499   Возвращает Octree.FindNearestHitObject(LocalRay)
2501 Иначе
2503   Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
2505   Объявляет — FViewCameraState StateOut;
2506   Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(StateOut)
2507   Объявляет — FVector3d LocalEyePosition(CurTargetTransform.InverseTransformPosition((FVector3d)StateOut.Position));
2508   Объявляет — int HitTID = Octree.FindNearestHitObject(LocalRay, [this, Mesh, &LocalEyePosition](int TriangleID) { FVector3d Normal, Centroid; double Area; Mesh->GetTriInfo(TriangleID, Normal, Area, Centroid); return Normal.Dot((Centroid - LocalEyePosition)) < 0; });
2515   Возвращает HitTID
```

<a id="sym-258338"></a>

## UMeshVertexAttributePaintToolBase::FindHitSculptMeshTriangleConst::__anonc0e1fbf63302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2509 · function

```
UMeshVertexAttributePaintToolBase::FindHitSculptMeshTriangleConst::__anonc0e1fbf63302(int TriangleID)
```

Лямбда AST · строки 2509–2514

```
2509 Захват лямбды — [this, Mesh, &LocalEyePosition]
2510 Объявляет — FVector3d Normal, Centroid;
2511 Объявляет — double Area;
2512 Вызывает Mesh->GetTriInfo(TriangleID, Normal, Area, Centroid)
2513 Возвращает Normal.Dot((Centroid - LocalEyePosition)) < 0
```

<a id="sym-258339"></a>

## UMeshVertexAttributePaintToolBase::FindHitTargetMeshTriangleConst

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2519 · function

```
int32 UMeshVertexAttributePaintToolBase::FindHitTargetMeshTriangleConst(const FRay3d & LocalRay) const
```

AST · строки 2519–2523

```
2521 Вызывает check(false)
2522 Возвращает IndexConstants::InvalidID
```

<a id="sym-258340"></a>

## UMeshVertexAttributePaintToolBase::UpdateHitSculptMeshTriangle

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2525 · function

```
void UMeshVertexAttributePaintToolBase::UpdateHitSculptMeshTriangle(int32 TriangleID,const FRay3d & LocalRay)
```

AST · строки 2525–2541

```
2527 Объявляет — using namespace UE::Geometry;
2529 Записывает в CurrentBaryCentricCoords значение FVector3d::Zero()
2531 Объявляет — const FDynamicMesh3* const Mesh = GetSculptMesh();
2533 Если (Mesh->IsTriangle(TriangleID))
2535   Объявляет — FTriangle3d Triangle;
2536   Вызывает Mesh->GetTriVertices(TriangleID, Triangle.V[0], Triangle.V[1], Triangle.V[2])
2537   Объявляет — FIntrRay3Triangle3d Query(LocalRay, Triangle);
2538   Вызывает Query.Find()
2539   Записывает в CurrentBaryCentricCoords значение Query.TriangleBaryCoords
```

<a id="sym-258341"></a>

## UMeshVertexAttributePaintToolBase::UpdateBrushPosition

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2543 · function

```
bool UMeshVertexAttributePaintToolBase::UpdateBrushPosition(const FRay & WorldRay)
```

AST · строки 2543–2567

```
2545 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
2547 Объявляет — bool bHit = false;
2548 Объявляет — ESculptBrushOpTargetType TargetType = UseBrushOp->GetBrushTargetType();
2549 Выбор ветви — switch (TargetType)
2551   Ветка ESculptBrushOpTargetType::SculptMesh
2552   Ветка ESculptBrushOpTargetType::TargetMesh
2553     Записывает в bHit значение UpdateBrushPositionOnSculptMesh(WorldRay, false)
2554     Выходит из ближайшего цикла или switch — break;
2555   Ветка ESculptBrushOpTargetType::ActivePlane
2556     Вызывает check(false)
2557     Записывает в bHit значение UpdateBrushPositionOnSculptMesh(WorldRay, false)
2558     Выходит из ближайшего цикла или switch — break;
2561 Если (bHit && (UseBrushOp->GetAlignStampToView() || IsVolumetricBrush()))
2563   Вызывает AlignBrushToView()
2566 Возвращает bHit
```

<a id="sym-258342"></a>

## UMeshVertexAttributePaintToolBase::BeginHoverSequenceHitTest

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2569 · function

```
FInputRayHit UMeshVertexAttributePaintToolBase::BeginHoverSequenceHitTest(const FInputDeviceRay & Ray)
```

AST · строки 2569–2574

```
2571 Объявляет — FInputRayHit RayHit = Super::BeginHoverSequenceHitTest(Ray);
2572 Записывает в bBrushIsHoverMesh значение RayHit.bHit
2573 Возвращает RayHit
```

<a id="sym-258343"></a>

## UMeshVertexAttributePaintToolBase::OnUpdateHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2576 · function

```
bool UMeshVertexAttributePaintToolBase::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 2576–2583

```
2578 Если (ensure(InStroke() == false))
2580   Вызывает UpdateBrushPosition(DevicePos.WorldRay)
2582 Возвращает true
```

<a id="sym-258344"></a>

## UMeshVertexAttributePaintToolBase::DrawHUD

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2586 · function

```
void UMeshVertexAttributePaintToolBase::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 2586–2734

```
2588 Если (ToolProperties->EditingMode == EMeshVertexAttributePaintToolEditMode::Mesh)
2590   Если (MeshSelector)
2592     Вызывает MeshSelector->DrawHUD(Canvas, RenderAPI)
2596 Если (BrushEditBehavior.IsValid())
2598   Вызывает BrushEditBehavior->DrawHUD(Canvas, RenderAPI)
2601 Объявляет — const bool bInteractiveBrushIsAdjusting = (BrushEditBehavior.IsValid() && BrushEditBehavior->IsEditing());
2604 Если (!bInteractiveBrushIsAdjusting && IsInBrushMode())
2606   Если (Canvas && RenderAPI && BrushIndicator && bBrushIsHoverMesh)
2609     Объявляет — const float BrushRadius = BrushIndicator->BrushRadius;
2610     Объявляет — const FVector HoverPosition = HoverStamp.WorldFrame.ToFTransform().GetTranslation();
2612     Объявляет — FVector2D ScreenBrushPos2D;
2613     Объявляет — static FVector2D Offset(0,75.0);
2614     Вызывает RenderAPI->GetSceneView()->WorldToPixel(HoverPosition, ScreenBrushPos2D)
2615     Обновляет ScreenBrushPos2D операцией += с Offset
2616     Обновляет ScreenBrushPos2D операцией /= с Canvas->GetDPIScale()
2619     Объявляет — const FText BaseText = bPendingPickWeight ? LOCTEXT("MeshVertexAttributePaintToolPaintTool_PickValueAtBrush_TextFormat", "Pick Value: {0}") : LOCTEXT("MeshVertexAttributePaintToolPaintTool_ValueAtBrush_TextFormat", "Value at brush: {0}");
2622     Объявляет — const FText ValueAtBrushText = FText::Format(BaseText, FText::AsNumber(ToolProperties->BrushProperties.ValueAtBrush));
2623     Объявляет — FCanvasTextItem TextItem(ScreenBrushPos2D, ValueAtBrushText, GEngine->GetLargeFont(), FLinearColor::White);
2624     Вызывает TextItem.EnableShadow(FLinearColor::Black)
2625     Записывает в TextItem.bCentreX значение true
2626     Вызывает Canvas->DrawItem(TextItem)
2630 Если (ToolProperties && ToolProperties->DisplayProperties.bShowValues && VertexData.IsValid())
2632   Если (Canvas && RenderAPI)
2634     Если (const FDynamicMesh3* Mesh = GetSculptMesh())
2636       Объявляет — FViewCameraState StateOut;
2637       Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(StateOut)
2638       Объявляет — const FTransform3d LocalToWorld = UE::ToolTarget::GetLocalToWorldTransform(Target);
2639       Объявляет — const FVector3d LocalEyePosition(LocalToWorld.InverseTransformPosition(StateOut.Position));
2641       Объявляет — auto IsVertexVisible = [&LocalEyePosition, &Octree = Octree](const FDynamicMesh3& Mesh, const int32 VtxIndex) { UE::Geometry::FVertexInfo VertexInfo; Mesh.GetVertex(VtxIndex, VertexInfo, true, false, false); const FVector3d Centroid = VertexInfo.Position; const FVector3d FaceNormal = FVector3d(VertexInfo.Normal); const FVector3d CameraToVertexNormal = UE::Geometry::Normalized(Centroid - LocalEyePosition); if (!FaceNormal.IsZero() && FaceNormal.Dot(CameraToVertexNormal) > 0) { return false; } const FVector RayDirection = CameraToVertexNormal; const FVector RayOrigin = LocalEyePosition; const double MaxDistance = (LocalEyePosition - Centroid).Size() - UE_SMALL_NUMBER; const int32 HitTID = Octree.FindNearestHitObject(FRay3d(RayOrigin, RayDirection), MaxDistance); if (HitTID != IndexConstants::InvalidID && Mesh.IsTriangle(HitTID)) { return false; } return true; };
2664       Объявляет — FNumberFormattingOptions NumberFormattingOptions;
2665       Записывает в NumberFormattingOptions.AlwaysSign значение false
2666       Записывает в NumberFormattingOptions.UseGrouping значение false
2667       Записывает в NumberFormattingOptions.RoundingMode значение ERoundingMode::HalfFromZero
2668       Записывает в NumberFormattingOptions.MinimumIntegralDigits значение 1
2669       Записывает в NumberFormattingOptions.MaximumIntegralDigits значение 6
2670       Записывает в NumberFormattingOptions.MinimumFractionalDigits значение 2
2671       Записывает в NumberFormattingOptions.MaximumFractionalDigits значение 2
2673       Объявляет — const float MinValue = ToolProperties->DisplayProperties.MinValue;
2674       Объявляет — const float MaxValue = ToolProperties->DisplayProperties.MaxValue;
2675       Объявляет — const float ValueRange = MaxValue - MinValue;
2677       Объявляет — UFont* EngineLargeFont = GEngine->GetLargeFont();
2679       Объявляет — const int32 MaxVertexId = Mesh->MaxVertexID();
2680       Объявляет — TArray<bool> VertexVisibility;
2681       Вызывает VertexVisibility.Init(false, MaxVertexId)
2683       Вызывает ParallelFor(Mesh->MaxVertexID(), [this, &VertexVisibility, &Mesh, IsVertexVisible](int32 VertexID) { if (Mesh->IsVertex(VertexID)) { if (IsVertexVisible(*Mesh, VertexID)) { VertexVisibility[VertexID] = true; } } })
2694       Объявляет — auto DrawValue = [this, &VertexVisibility, &MinValue, &MaxValue, &ValueRange, &NumberFormattingOptions, &Canvas, &RenderAPI, &Mesh] (int32 VertexID) { if (VertexVisibility.IsValidIndex(VertexID) && VertexVisibility[VertexID]) { const float NormalizedValue = VertexData.GetValue(VertexID); const float RemappedValue = MinValue + NormalizedValue * ValueRange; const FText ValueText = FText::AsNumber(RemappedValue, &NumberFormattingOptions); const FVector3d VtxPosition = Mesh->GetVertex(VertexID); FVector2D ScreenBrushPos2D; RenderAPI->GetSceneView()->WorldToPixel(VtxPosition, ScreenBrushPos2D); ScreenBrushPos2D /= Canvas->GetDPIScale(); FCanvasTextItem TextItem(ScreenBrushPos2D, ValueText, GEngine->GetLargeFont(), FLinearColor::White); TextItem.EnableShadow(FLinearColor::Black); TextItem.bCentreX = true; Canvas->DrawItem(TextItem); } };
2716       Если (IsInBrushMode() || ToolProperties->DisplayProperties.bShowValuesOnlySelected == false)
2718         Цикл — for (int32 VertexID = 0; VertexID < MaxVertexId; ++VertexID)
2720           Вызывает DrawValue(VertexID)
2723       Иначе
2725         Объявляет — const TArray<int32>& SelectedVertices = GetSelectedVertices();
2726         Перебор — for (const int32 VertexID : SelectedVertices)
2728           Вызывает DrawValue(VertexID)
```

<a id="sym-258345"></a>

## UMeshVertexAttributePaintToolBase::DrawHUD::__anonc0e1fbf63402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2643 · function

```
UMeshVertexAttributePaintToolBase::DrawHUD::__anonc0e1fbf63402(const FDynamicMesh3& Mesh, const int32 VtxIndex)
```

Лямбда AST · строки 2643–2662

```
2642 Захват лямбды — [&LocalEyePosition, &Octree = Octree]
2644 Объявляет — UE::Geometry::FVertexInfo VertexInfo;
2645 Вызывает Mesh.GetVertex(VtxIndex, VertexInfo, true, false, false)
2646 Объявляет — const FVector3d Centroid = VertexInfo.Position;
2647 Объявляет — const FVector3d FaceNormal = FVector3d(VertexInfo.Normal);
2648 Объявляет — const FVector3d CameraToVertexNormal = UE::Geometry::Normalized(Centroid - LocalEyePosition);
2649 Если (!FaceNormal.IsZero() && FaceNormal.Dot(CameraToVertexNormal) > 0)
2651   Возвращает false
2653 Объявляет — const FVector RayDirection = CameraToVertexNormal;
2654 Объявляет — const FVector RayOrigin = LocalEyePosition;
2655 Объявляет — const double MaxDistance = (LocalEyePosition - Centroid).Size() - UE_SMALL_NUMBER;
2656 Объявляет — const int32 HitTID = Octree.FindNearestHitObject(FRay3d(RayOrigin, RayDirection), MaxDistance);
2657 Если (HitTID != IndexConstants::InvalidID && Mesh.IsTriangle(HitTID))
2659   Возвращает false
2661 Возвращает true
```

<a id="sym-258346"></a>

## UMeshVertexAttributePaintToolBase::DrawHUD::__anonc0e1fbf63502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2684 · function

```
UMeshVertexAttributePaintToolBase::DrawHUD::__anonc0e1fbf63502(int32 VertexID)
```

Лямбда AST · строки 2684–2692

```
2683 Захват лямбды — [this, &VertexVisibility, &Mesh, IsVertexVisible]
2685 Если (Mesh->IsVertex(VertexID))
2687   Если (IsVertexVisible(*Mesh, VertexID))
2689     Записывает в VertexVisibility[VertexID] значение true
```

<a id="sym-258347"></a>

## UMeshVertexAttributePaintToolBase::DrawHUD::__anonc0e1fbf63602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2697 · function

```
UMeshVertexAttributePaintToolBase::DrawHUD::__anonc0e1fbf63602(int32 VertexID)
```

Лямбда AST · строки 2697–2714

```
2695 Захват лямбды — [this, &VertexVisibility, &MinValue, &MaxValue, &ValueRange, &NumberFormattingOptions, &Canvas, &RenderAPI, &Mesh]
2698 Если (VertexVisibility.IsValidIndex(VertexID) && VertexVisibility[VertexID])
2700   Объявляет — const float NormalizedValue = VertexData.GetValue(VertexID);
2701   Объявляет — const float RemappedValue = MinValue + NormalizedValue * ValueRange;
2702   Объявляет — const FText ValueText = FText::AsNumber(RemappedValue, &NumberFormattingOptions);
2704   Объявляет — const FVector3d VtxPosition = Mesh->GetVertex(VertexID);
2705   Объявляет — FVector2D ScreenBrushPos2D;
2706   Вызывает RenderAPI->GetSceneView()->WorldToPixel(VtxPosition, ScreenBrushPos2D)
2707   Обновляет ScreenBrushPos2D операцией /= с Canvas->GetDPIScale()
2709   Объявляет — FCanvasTextItem TextItem(ScreenBrushPos2D, ValueText, GEngine->GetLargeFont(), FLinearColor::White);
2710   Вызывает TextItem.EnableShadow(FLinearColor::Black)
2711   Записывает в TextItem.bCentreX значение true
2712   Вызывает Canvas->DrawItem(TextItem)
```

<a id="sym-258348"></a>

## UMeshVertexAttributePaintToolBase::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2736 · function

```
void UMeshVertexAttributePaintToolBase::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 2736–2747

```
2738 Вызывает UMeshSculptToolBase::Render(RenderAPI)
2740 Если (ToolProperties->EditingMode == EMeshVertexAttributePaintToolEditMode::Mesh)
2742   Если (MeshSelector)
2744     Вызывает MeshSelector->Render(RenderAPI)
```

<a id="sym-258349"></a>

## UMeshVertexAttributePaintToolBase::UpdateMaterialMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2750 · function

```
void UMeshVertexAttributePaintToolBase::UpdateMaterialMode(EMeshEditingMaterialModes MaterialMode)
```

AST · строки 2750–2767

```
2752 Если (MaterialMode == EMeshEditingMaterialModes::VertexColor)
2754   Объявляет — constexpr bool bUseTwoSidedMaterial = true;
2755   Записывает в ActiveOverrideMaterial значение ToolSetupUtil::GetVertexColorMaterial(GetToolManager(), bUseTwoSidedMaterial)
2756   Если (ensure(ActiveOverrideMaterial != nullptr))
2758     Вызывает GetSculptMeshComponent()->SetOverrideRenderMaterial(ActiveOverrideMaterial)
2759     Вызывает ActiveOverrideMaterial->SetScalarParameterValue(TEXT("FlatShading"), (ViewProperties->bFlatShading) ? 1.0f : 0.0f)
2761   Вызывает GetSculptMeshComponent()->SetShadowsEnabled(false)
2763 Иначе
2765   Вызывает UMeshSculptToolBase::UpdateMaterialMode(MaterialMode)
```

<a id="sym-258350"></a>

## UMeshVertexAttributePaintToolBase::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2769 · function

```
void UMeshVertexAttributePaintToolBase::OnTick(float DeltaTime)
```

AST · строки 2769–2860

```
2771 Вызывает UMeshSculptToolBase::OnTick(DeltaTime)
2772 Вызывает MeshElementsDisplay->OnTick(DeltaTime)
2774 Объявляет — const bool bIsMeshEditMode = (ToolProperties->EditingMode == EMeshVertexAttributePaintToolEditMode::Mesh);
2775 Если (MeshSelector)
2777   Вызывает MeshSelector->SetIsEnabled(bIsMeshEditMode)
2778   Вызывает MeshSelector->Tick(DeltaTime)
2781 Вызывает ConfigureIndicator(IsVolumetricBrush())
2782 Вызывает SetIndicatorVisibility(!bIsMeshEditMode && bBrushIsHoverMesh && !bPendingPickWeight)
2783 Вызывает UpdateMirrorIndicator()
2785 Вызывает SCOPE_CYCLE_COUNTER(VertexAttributePaintTool_Tick)
2788 Если (IsInBrushMode())
2790   Если (GetSculptMesh()->IsTriangle(GetBrushTriangleID()))
2792     Объявляет — const double HitWeightValue = GetCurrentWeightValueUnderBrush();
2793     Записывает в ToolProperties->BrushProperties.ValueAtBrush значение HitWeightValue
2796 Иначе
2798   Записывает в ToolProperties->BrushProperties.ValueAtBrush значение GetAverageWeightValueFromSelection()
2801 Объявляет — auto ExecuteStampOperation = [this](int StampIndex, const FRay& StampRay) { SCOPE_CYCLE_COUNTER(VertexAttributePaintTool_Tick_ApplyStampBlock); FDynamicMesh3* Mesh = GetSculptMesh(); // update sculpt ROI UpdateROI(CurrentStamp, GetBrushTriangleID()); // apply the stamp bool bWeightsModified = ApplyStamp(CurrentStamp); if (bWeightsModified) { UpdatePreview(&TriangleROI, &VertexROI); } LastStamp = CurrentStamp; LastStamp.TimeStamp = FDateTime::Now(); // now mirror stamp if (IsBrushMirroringEnabled()) { bWeightsModified = false; // update sculpt ROI UpdateROI(MirrorCurrentStamp, MirrorBrushTriangleID); // apply the stamp bWeightsModified = ApplyStamp(MirrorCurrentStamp); if (bWeightsModified) { UpdatePreview(&TriangleROI, &VertexROI); } } };
2840 Если (IsInBrushMode() && !bPendingPickWeight)
2842   Вызывает ProcessPerTickStamps( [this](const FRay& StampRay) -> bool { return UpdateStampPosition(StampRay); }, ExecuteStampOperation)
2848 Если (UToolsContextCursorAPI* ToolsContextCursorAPI = GetToolManager()->GetContextObjectStore()->FindContext<UToolsContextCursorAPI>())
2850   Если (bPendingPickWeight)
2852     Вызывает ToolsContextCursorAPI->SetCursorOverride(EMouseCursor::EyeDropper)
2854   Иначе
2856     Вызывает ToolsContextCursorAPI->ClearCursorOverride()
```

<a id="sym-258351"></a>

## UMeshVertexAttributePaintToolBase::OnTick::__anonc0e1fbf63702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2802 · function

```
UMeshVertexAttributePaintToolBase::OnTick::__anonc0e1fbf63702(int StampIndex, const FRay& StampRay)
```

Лямбда AST · строки 2802–2838

```
2801 Захват лямбды — [this]
2803 Вызывает SCOPE_CYCLE_COUNTER(VertexAttributePaintTool_Tick_ApplyStampBlock)
2805 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
2808 Вызывает UpdateROI(CurrentStamp, GetBrushTriangleID())
2812 Объявляет — bool bWeightsModified = ApplyStamp(CurrentStamp);
2814 Если (bWeightsModified)
2816   Вызывает UpdatePreview(&TriangleROI, &VertexROI)
2819 Записывает в LastStamp значение CurrentStamp
2820 Записывает в LastStamp.TimeStamp значение FDateTime::Now()
2823 Если (IsBrushMirroringEnabled())
2825   Записывает в bWeightsModified значение false
2827   Вызывает UpdateROI(MirrorCurrentStamp, MirrorBrushTriangleID)
2830   Записывает в bWeightsModified значение ApplyStamp(MirrorCurrentStamp)
2832   Если (bWeightsModified)
2834     Вызывает UpdatePreview(&TriangleROI, &VertexROI)
```

<a id="sym-258352"></a>

## UMeshVertexAttributePaintToolBase::OnTick::__anonc0e1fbf63802

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2843 · function

```
bool UMeshVertexAttributePaintToolBase::OnTick::__anonc0e1fbf63802(const FRay& StampRay)
```

Лямбда AST · строки 2843–2845

```
2843 Захват лямбды — [this]
2844 Возвращает UpdateStampPosition(StampRay)
```

<a id="sym-258353"></a>

## UMeshVertexAttributePaintToolBase::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2863 · function

```
bool UMeshVertexAttributePaintToolBase::CanAccept() const
```

AST · строки 2863–2866

```
2865 Возвращает bAnyChangeMade
```

<a id="sym-258354"></a>

## UMeshVertexAttributePaintToolBase::BeginChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2868 · function

```
void UMeshVertexAttributePaintToolBase::BeginChange()
```

AST · строки 2868–2876

```
2870 Если (!VertexData.IsValid())
2872   Завершает вызов без значения
2874 Вызывает LongTransactions.Open(LOCTEXT("WeightPaintChange", "Weight Stroke"), GetToolManager())
2875 Вызывает VertexData.BeginChange()
```

<a id="sym-258355"></a>

## UMeshVertexAttributePaintToolBase::EndChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2878 · function

```
void UMeshVertexAttributePaintToolBase::EndChange()
```

AST · строки 2878–2906

```
2880 Если (!VertexData.IsValid())
2882   Завершает вызов без значения
2885 Записывает в bAnyChangeMade значение true
2887 Объявляет — using namespace UE::MeshVertexAttributePaintToolBase;
2888 Объявляет — TUniquePtr<Private::FMeshChange> MeshChange = VertexData.EndChange();
2890 Объявляет — TUniquePtr<TWrappedToolCommandChange<Private::FMeshChange>> NewChange = MakeUnique<TWrappedToolCommandChange<Private::FMeshChange>>();
2891 Записывает в NewChange->WrappedChange значение MoveTemp(MeshChange)
2892 Записывает в NewChange->AfterModify значение [WeakTool = TWeakObjectPtr<UMeshVertexAttributePaintToolBase>(this)](bool bRevert) { if (UMeshVertexAttributePaintToolBase* Tool = WeakTool.Get(); Tool && Tool->VertexData.IsValid()) { Tool->VertexData.SyncPreChangeWeightsToCurrentWeights(); Tool->UpdatePreview(); } }
2901 Вызывает GetToolManager()->EmitObjectChange(ToolDynamicMesh, MoveTemp(NewChange), LOCTEXT("WeightPaintChange", "Weight Stroke"))
2903 Вызывает VertexData.SyncPreChangeWeightsToCurrentWeights()
2905 Вызывает LongTransactions.Close(GetToolManager())
```

<a id="sym-258356"></a>

## UMeshVertexAttributePaintToolBase::EndChange::__anonc0e1fbf63902

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2893 · function

```
UMeshVertexAttributePaintToolBase::EndChange::__anonc0e1fbf63902(bool bRevert)
```

Лямбда AST · строки 2893–2899

```
2892 Захват лямбды — [WeakTool = TWeakObjectPtr<UMeshVertexAttributePaintToolBase>(this)]
2894 Если (UMeshVertexAttributePaintToolBase* Tool = WeakTool.Get(); Tool && Tool->VertexData.IsValid())
2896   Вызывает Tool->VertexData.SyncPreChangeWeightsToCurrentWeights()
2897   Вызывает Tool->UpdatePreview()
```

<a id="sym-258357"></a>

## UMeshVertexAttributePaintToolBase::CancelChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2908 · function

```
void UMeshVertexAttributePaintToolBase::CancelChange()
```

AST · строки 2908–2917

```
2910 Если (!VertexData.IsValid())
2912   Завершает вызов без значения
2914 Вызывает VertexData.CancelChange()
2915 Вызывает VertexData.SyncPreChangeWeightsToCurrentWeights()
2916 Вызывает LongTransactions.Close(GetToolManager())
```

<a id="sym-258358"></a>

## UMeshVertexAttributePaintToolBase::PrecomputeSeamEdges

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2920 · function

```
void UMeshVertexAttributePaintToolBase::PrecomputeSeamEdges()
```

AST · строки 2920–2936

```
2922 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
2924 Объявляет — const UE::Geometry::FDynamicMeshNormalOverlay* Normals = Mesh->Attributes()->PrimaryNormals();
2925 Объявляет — const UE::Geometry::FDynamicMeshUVOverlay* UVs = Mesh->Attributes()->PrimaryUV();
2926 Вызывает UVSeamEdges.SetNum(Mesh->MaxEdgeID())
2927 Вызывает NormalSeamEdges.SetNum(Mesh->MaxEdgeID())
2928 Вызывает ParallelFor(Mesh->MaxEdgeID(), [&](int32 eid) { if (Mesh->IsEdge(eid)) { UVSeamEdges[eid] = UVs ? UVs->IsSeamEdge(eid) : false; NormalSeamEdges[eid] = Normals ? Normals->IsSeamEdge(eid) : false; } })
```

<a id="sym-258359"></a>

## UMeshVertexAttributePaintToolBase::PrecomputeSeamEdges::__anonc0e1fbf63a02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2929 · function

```
UMeshVertexAttributePaintToolBase::PrecomputeSeamEdges::__anonc0e1fbf63a02(int32 eid)
```

Лямбда AST · строки 2929–2935

```
2928 Захват лямбды — [&]
2930 Если (Mesh->IsEdge(eid))
2932   Записывает в UVSeamEdges[eid] значение UVs ? UVs->IsSeamEdge(eid) : false
2933   Записывает в NormalSeamEdges[eid] значение Normals ? Normals->IsSeamEdge(eid) : false
```

<a id="sym-258360"></a>

## UMeshVertexAttributePaintToolBase::GetCurrentWeightValueUnderBrush

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2938 · function

```
float UMeshVertexAttributePaintToolBase::GetCurrentWeightValueUnderBrush() const
```

AST · строки 2938–2987

```
2940 Объявляет — using namespace UE::Geometry;
2942 Если (!VertexData.IsValid())
2944   Возвращает 0.f
2947 Объявляет — float Value = 0;
2948 Если (ToolProperties)
2950   Выбор ветви — switch (ToolProperties->BrushProperties.ValueQueryType)
2953     Ветка EMeshVertexAttributePaintToolValueQueryType::Interpolated
2955       Объявляет — const int32 Tid = GetBrushTriangleID();
2956       Если (Tid != IndexConstants::InvalidID)
2958         Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
2959         Объявляет — const FIndex3i Vertices = Mesh->GetTriangle(Tid);
2960         Записывает в Value значение 0.0f
2961         Цикл — for (int32 TriangleVertexIndex = 0; TriangleVertexIndex < 3; ++TriangleVertexIndex)
2963           Объявляет — const float VertexWeight = VertexData.GetValue(Vertices[TriangleVertexIndex]);
2964           Обновляет Value операцией += с CurrentBaryCentricCoords[TriangleVertexIndex] * VertexWeight
2968       Выходит из ближайшего цикла или switch — break;
2970     Ветка EMeshVertexAttributePaintToolValueQueryType::NearestVertexFast
2972       Объявляет — const int32 VertexID = GetBrushNearestVertex();
2973       Записывает в Value значение VertexData.GetValue(VertexID)
2975       Выходит из ближайшего цикла или switch — break;
2977     Ветка EMeshVertexAttributePaintToolValueQueryType::NearestVertexAccurate
2979       Объявляет — const int32 VertexID = GetBrushNearestVertexAccurate();
2980       Записывает в Value значение VertexData.GetValue(VertexID)
2983       Выходит из ближайшего цикла или switch — break;
2986 Возвращает Value
```

<a id="sym-258361"></a>

## UMeshVertexAttributePaintToolBase::GetBrushNearestVertex

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 2989 · function

```
int32 UMeshVertexAttributePaintToolBase::GetBrushNearestVertex() const
```

AST · строки 2989–3018

```
2991 Объявляет — int TriangleVertex = 0;
2993 Если (CurrentBaryCentricCoords.X >= CurrentBaryCentricCoords.Y && CurrentBaryCentricCoords.X >= CurrentBaryCentricCoords.Z)
2995   Записывает в TriangleVertex значение 0
2997 Иначе
2999   Если (CurrentBaryCentricCoords.Y >= CurrentBaryCentricCoords.X && CurrentBaryCentricCoords.Y >= CurrentBaryCentricCoords.Z)
3001     Записывает в TriangleVertex значение 1
3003   Иначе
3005     Записывает в TriangleVertex значение 2
3008 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
3010 Объявляет — int32 Tid = GetBrushTriangleID();
3011 Если (Tid == IndexConstants::InvalidID)
3013   Возвращает IndexConstants::InvalidID
3016 Объявляет — UE::Geometry::FIndex3i Vertices = Mesh->GetTriangle(Tid);
3017 Возвращает Vertices[TriangleVertex]
```

<a id="sym-258362"></a>

## UMeshVertexAttributePaintToolBase::GetBrushNearestVertexAccurate

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3021 · function

```
int32 UMeshVertexAttributePaintToolBase::GetBrushNearestVertexAccurate() const
```

AST · строки 3021–3054

```
3023 Объявляет — using namespace UE::Geometry;
3025 Объявляет — int32 NearestVertexIndex = INDEX_NONE;
3026 Объявляет — const int32 Tid = GetBrushTriangleID();
3028 Если (Tid != IndexConstants::InvalidID)
3030   Объявляет — const FDynamicMesh3* const Mesh = GetSculptMesh();
3032   Объявляет — FVector3d PointOnSurface(0, 0, 0);
3033   Объявляет — const FIndex3i Vertices = Mesh->GetTriangle(Tid);
3034   Цикл — for (int32 TriangleVertexIndex = 0; TriangleVertexIndex < 3; ++TriangleVertexIndex)
3036     Обновляет PointOnSurface операцией += с CurrentBaryCentricCoords[TriangleVertexIndex] * Mesh->GetVertex(Vertices[TriangleVertexIndex])
3039   Объявляет — double MinDist = UE_BIG_NUMBER;
3040   Цикл — for (int32 TriangleVertexIndex = 0; TriangleVertexIndex < 3; ++TriangleVertexIndex)
3042     Объявляет — const int32 VertexIndex = Vertices[TriangleVertexIndex];
3043     Объявляет — const FVector3d& VertexPosition = Mesh->GetVertex(VertexIndex);
3044     Объявляет — const double CurrDist = FVector3d::Distance(VertexPosition, PointOnSurface);
3045     Если (CurrDist < MinDist)
3047       Записывает в MinDist значение CurrDist
3048       Записывает в NearestVertexIndex значение VertexIndex
3053 Возвращает NearestVertexIndex
```

<a id="sym-258363"></a>

## UMeshVertexAttributePaintToolBase::GetAverageWeightValueFromSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3056 · function

```
float UMeshVertexAttributePaintToolBase::GetAverageWeightValueFromSelection() const
```

AST · строки 3056–3063

```
3058 Если (!VertexData.IsValid())
3060   Возвращает 0.f
3062 Возвращает VertexData.GetAverageValue(GetSelectedVertices())
```

<a id="sym-258364"></a>

## UMeshVertexAttributePaintToolBase::RebuildOctree

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3065 · function

```
void UMeshVertexAttributePaintToolBase::RebuildOctree()
```

AST · строки 3065–3084

```
3067 Вызывает PreviewMesh->ProcessMesh([this](const FDynamicMesh3& InMesh) { Octree = {}; // initialize dynamic octree if (InMesh.TriangleCount() > 100000) { Octree.RootDimension = MeshLocalBounds.MaxDim() / 10.0; Octree.SetMaxTreeDepth(4); } else { Octree.RootDimension = MeshLocalBounds.MaxDim(); Octree.SetMaxTreeDepth(8); } Octree.Initialize(&InMesh); })
```

<a id="sym-258365"></a>

## UMeshVertexAttributePaintToolBase::RebuildOctree::__anonc0e1fbf63b02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3068 · function

```
UMeshVertexAttributePaintToolBase::RebuildOctree::__anonc0e1fbf63b02(const FDynamicMesh3& InMesh)
```

Лямбда AST · строки 3068–3083

```
3067 Захват лямбды — [this]
3069 Записывает в Octree значение {}
3072 Если (InMesh.TriangleCount() > 100000)
3074   Записывает в Octree.RootDimension значение MeshLocalBounds.MaxDim() / 10.0
3075   Вызывает Octree.SetMaxTreeDepth(4)
3077 Иначе
3079   Записывает в Octree.RootDimension значение MeshLocalBounds.MaxDim()
3080   Вызывает Octree.SetMaxTreeDepth(8)
3082 Вызывает Octree.Initialize(&InMesh)
```

<a id="sym-258366"></a>

## UMeshVertexAttributePaintToolBase::UpdateBrushType

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3086 · function

```
void UMeshVertexAttributePaintToolBase::UpdateBrushType(EMeshVertexAttributePaintToolEditOperation BrushMode)
```

AST · строки 3086–3108

```
3088 Объявляет — static const FText BaseMessage = LOCTEXT("OnStartTool", "Hold [Shift] to Relax values, Hold [Ctrl] to Invert Value, [/] and S/D change Size (+Shift to small-step)");
3089 Объявляет — FTextBuilder Builder;
3090 Вызывает Builder.AppendLine(BaseMessage)
3092 Если (ToolProperties)
3094   Записывает в ToolProperties->BrushProperties.BrushMode значение BrushMode
3098 Объявляет — const int32 PrimaryBrushIdToUse = (BrushMode == EMeshVertexAttributePaintToolEditOperation::Relax) ? SmoothBrushId : PaintBrushId;
3100 Вызывает SetActivePrimaryBrushType(PrimaryBrushIdToUse)
3101 Вызывает SetActiveSecondaryBrushType(SmoothBrushId)
3103 Вызывает SetToolPropertySourceEnabled(PaintBrushOpProperties, false)
3104 Вызывает SetToolPropertySourceEnabled(SmoothBrushOpProperties, false)
3105 Вызывает SetToolPropertySourceEnabled(GizmoProperties, false)
3107 Вызывает GetToolManager()->DisplayMessage(Builder.ToText(), EToolMessageLevel::UserNotification)
```

<a id="sym-258367"></a>

## UMeshVertexAttributePaintToolBase::OnColorRampChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3110 · function

```
void UMeshVertexAttributePaintToolBase::OnColorRampChanged(TArray<FRichCurve * > Curves)
```

AST · строки 3110–3117

```
3112 Если (ToolProperties)
3114   Вызывает ToolProperties->SaveConfig()
3116 Вызывает UpdatePreview()
```

<a id="sym-258368"></a>

## UMeshVertexAttributePaintToolBase::SetColorMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3119 · function

```
void UMeshVertexAttributePaintToolBase::SetColorMode(EMeshVertexAttributePaintToolColorMode NewColorMode)
```

AST · строки 3119–3139

```
3121 Если (ToolProperties)
3123   Записывает в ToolProperties->DisplayProperties.ColorMode значение NewColorMode
3124   Вызывает ToolProperties->SaveConfig()
3128   Вызывает UpdateMaterialMode(NewColorMode == EMeshVertexAttributePaintToolColorMode::FullMaterial ? EMeshEditingMaterialModes::ExistingMaterial : EMeshEditingMaterialModes::VertexColor)
3132   Вызывает UpdatePreview()
3134   Объявляет — FPropertyChangedEvent ColorModePropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMeshVertexAttributePaintToolDisplayProperties, ColorMode)));
3135   Вызывает ToolProperties->PostEditChangeProperty(ColorModePropertyChangedEvent)
3137   Вызывает SetFocusInViewport()
```

<a id="sym-258369"></a>

## UMeshVertexAttributePaintToolBase::UpdatePreview

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3141 · function

```
void UMeshVertexAttributePaintToolBase::UpdatePreview(const TSet<int32> * TrianglesToUpdate,const TArray<int32> * VerticesToUpdate)
```

Передаёт управление UpdateVertexColorOverlay с аргументами TrianglesToUpdate. Сам вызов записан как отдельная инструкция.

AST · строки 3141–3144

```
3143 Вызывает UpdateVertexColorOverlay(TrianglesToUpdate)
```

<a id="sym-258370"></a>

## UMeshVertexAttributePaintToolBase::UpdateVertexColorOverlay

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3146 · function

```
void UMeshVertexAttributePaintToolBase::UpdateVertexColorOverlay(const TSet<int32> * TrianglesToUpdate)
```

AST · строки 3146–3207

```
3148 Если (!VertexData.IsValid())
3150   Завершает вызов без значения
3153 Объявляет — auto ValueToColor = [this](float Value) -> FVector4f { switch (ToolProperties->DisplayProperties.ColorMode) { case EMeshVertexAttributePaintToolColorMode::Greyscale: return FMath::Lerp(FLinearColor::Black, FLinearColor::White, Value); case EMeshVertexAttributePaintToolColorMode::Ramp: return ToolProperties->DisplayProperties.ColorRamp.GetLinearColorValue(Value); case EMeshVertexAttributePaintToolColorMode::FullMaterial: return FLinearColor::White; } return FLinearColor::White; };
3167 Объявляет — auto SetColorsFromWeights = [&](FDynamicMesh3& Mesh, UE::Geometry::FDynamicMeshColorOverlay& ColorOverlay, int TriangleID) { const UE::Geometry::FIndex3i Tri = Mesh.GetTriangle(TriangleID); const UE::Geometry::FIndex3i ColorElementTri = ColorOverlay.GetTriangle(TriangleID); for (int TriVertIndex = 0; TriVertIndex < 3; ++TriVertIndex) { const float Value = VertexData.GetValue(Tri[TriVertIndex]); ColorOverlay.SetElement(ColorElementTri[TriVertIndex], ValueToColor(Value)); } };
3180 Вызывает PreviewMesh->DeferredEditMesh( [this, &TrianglesToUpdate, &SetColorsFromWeights](FDynamicMesh3& Mesh) { check(Mesh.HasAttributes()); check(Mesh.Attributes()->PrimaryColors()); if (UE::Geometry::FDynamicMeshColorOverlay* ColorOverlay = Mesh.Attributes()->PrimaryColors()) { if (TrianglesToUpdate) { for (const int TriangleID : *TrianglesToUpdate) { SetColorsFromWeights(Mesh, *ColorOverlay, TriangleID); } } else { for (const int TriangleID : Mesh.TriangleIndicesItr()) { SetColorsFromWeights(Mesh, *ColorOverlay, TriangleID); } } } }, false)
3204 Вызывает PreviewMesh->NotifyDeferredEditCompleted(UPreviewMesh::ERenderUpdateMode::FastUpdate, EMeshRenderAttributeFlags::VertexColors, false)
3206 Вызывает GetToolManager()->PostInvalidation()
```

<a id="sym-258371"></a>

## UMeshVertexAttributePaintToolBase::UpdateVertexColorOverlay::__anonc0e1fbf63c02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3154 · function

```
FVector4f UMeshVertexAttributePaintToolBase::UpdateVertexColorOverlay::__anonc0e1fbf63c02(float Value)
```

Лямбда AST · строки 3154–3165

```
3153 Захват лямбды — [this]
3155 Выбор ветви — switch (ToolProperties->DisplayProperties.ColorMode)
3157   Ветка EMeshVertexAttributePaintToolColorMode::Greyscale
3158     Возвращает FMath::Lerp(FLinearColor::Black, FLinearColor::White, Value)
3159   Ветка EMeshVertexAttributePaintToolColorMode::Ramp
3160     Возвращает ToolProperties->DisplayProperties.ColorRamp.GetLinearColorValue(Value)
3161   Ветка EMeshVertexAttributePaintToolColorMode::FullMaterial
3162     Возвращает FLinearColor::White
3164 Возвращает FLinearColor::White
```

<a id="sym-258372"></a>

## UMeshVertexAttributePaintToolBase::UpdateVertexColorOverlay::__anonc0e1fbf63d02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3168 · function

```
UMeshVertexAttributePaintToolBase::UpdateVertexColorOverlay::__anonc0e1fbf63d02(FDynamicMesh3& Mesh, UE::Geometry::FDynamicMeshColorOverlay& ColorOverlay, int TriangleID)
```

Лямбда AST · строки 3168–3177

```
3167 Захват лямбды — [&]
3169 Объявляет — const UE::Geometry::FIndex3i Tri = Mesh.GetTriangle(TriangleID);
3170 Объявляет — const UE::Geometry::FIndex3i ColorElementTri = ColorOverlay.GetTriangle(TriangleID);
3172 Цикл — for (int TriVertIndex = 0; TriVertIndex < 3; ++TriVertIndex)
3174   Объявляет — const float Value = VertexData.GetValue(Tri[TriVertIndex]);
3175   Вызывает ColorOverlay.SetElement(ColorElementTri[TriVertIndex], ValueToColor(Value))
```

<a id="sym-258373"></a>

## UMeshVertexAttributePaintToolBase::UpdateVertexColorOverlay::__anonc0e1fbf63e02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3182 · function

```
UMeshVertexAttributePaintToolBase::UpdateVertexColorOverlay::__anonc0e1fbf63e02(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 3182–3203

```
3181 Захват лямбды — [this, &TrianglesToUpdate, &SetColorsFromWeights]
3183 Вызывает check(Mesh.HasAttributes())
3184 Вызывает check(Mesh.Attributes()->PrimaryColors())
3186 Если (UE::Geometry::FDynamicMeshColorOverlay* ColorOverlay = Mesh.Attributes()->PrimaryColors())
3188   Если (TrianglesToUpdate)
3190     Перебор — for (const int TriangleID : *TrianglesToUpdate)
3192       Вызывает SetColorsFromWeights(Mesh, *ColorOverlay, TriangleID)
3195   Иначе
3197     Перебор — for (const int TriangleID : Mesh.TriangleIndicesItr())
3199       Вызывает SetColorsFromWeights(Mesh, *ColorOverlay, TriangleID)
```

<a id="sym-258374"></a>

## UMeshVertexAttributePaintToolBase::OnMirrorCommand

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3209 · function

```
void UMeshVertexAttributePaintToolBase::OnMirrorCommand()
```

AST · строки 3209–3219

```
3211 Если (IsInBrushMode())
3213   Вызывает EnableBrushMirroring(!IsBrushMirroringEnabled())
3215 Иначе
3217   Вызывает MirrorValues()
```

<a id="sym-258375"></a>

## UMeshVertexAttributePaintToolBase::MirrorValues

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3221 · function

```
void UMeshVertexAttributePaintToolBase::MirrorValues()
```

AST · строки 3221–3263

```
3223 Если (ToolProperties)
3225   Если (!VertexData.IsValid())
3227     Завершает вызов без значения
3230   Записывает в VertexROI значение UMeshVertexAttributePaintToolBase::GetSelectedVertices()
3231   Если (VertexROI.IsEmpty())
3233     Завершает вызов без значения
3236   Вызывает BeginChange()
3239   Вызывает ToolDynamicMesh->ProcessMesh([this](const FDynamicMesh3& Mesh) { MirrorData.EnsureMirrorDataIsUpdated(Mesh, ToolProperties->MirrorProperties.MirrorAxis, ToolProperties->MirrorProperties.MirrorDirection, ToolProperties->MirrorProperties.bObjectSpace); TArray<int32> VerticesToUpdate; MirrorData.FindMirroredIndices(Mesh, VertexROI, VerticesToUpdate); // get the selected vertices values ROIWeightValueBuffer.SetNum(VertexROI.Num(), EAllowShrinking::No); SyncWeightBufferWithMesh(); // now swap VertexROI with VerticesToUpdate ( ROIWeightValueBuffer map 1:1 to VerticesToUpdate) Swap(VertexROI, VerticesToUpdate); // apply the values back to the mesh with the mirrored indices SyncMeshWithWeightBuffer(); })
3257   Вызывает EndChange()
3260   Вызывает UpdatePreview()
3261   Вызывает SetFocusInViewport()
```

<a id="sym-258376"></a>

## UMeshVertexAttributePaintToolBase::MirrorValues::__anonc0e1fbf63f02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3240 · function

```
UMeshVertexAttributePaintToolBase::MirrorValues::__anonc0e1fbf63f02(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 3240–3255

```
3239 Захват лямбды — [this]
3241 Вызывает MirrorData.EnsureMirrorDataIsUpdated(Mesh, ToolProperties->MirrorProperties.MirrorAxis, ToolProperties->MirrorProperties.MirrorDirection, ToolProperties->MirrorProperties.bObjectSpace)
3243 Объявляет — TArray<int32> VerticesToUpdate;
3244 Вызывает MirrorData.FindMirroredIndices(Mesh, VertexROI, VerticesToUpdate)
3247 Вызывает ROIWeightValueBuffer.SetNum(VertexROI.Num(), EAllowShrinking::No)
3248 Вызывает SyncWeightBufferWithMesh()
3251 Вызывает Swap(VertexROI, VerticesToUpdate)
3254 Вызывает SyncMeshWithWeightBuffer()
```

<a id="sym-258377"></a>

## UMeshVertexAttributePaintToolBase::AddReferencedObjects

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3265 · function

```
void UMeshVertexAttributePaintToolBase::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 3265–3273

```
3267 Объявляет — UMeshVertexAttributePaintToolBase* This = CastChecked<UMeshVertexAttributePaintToolBase>(InThis);
3268 Вызывает Collector.AddReferencedObject(This->PreviewMesh)
3269 Вызывает Collector.AddReferencedObject(This->MeshSelector)
3270 Вызывает Collector.AddReferencedObject(This->MeshElementsDisplay)
3272 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-258378"></a>

## UMeshVertexAttributePaintToolBase::FMirrorData::IsPointOnTargetMirrorSide

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3281 · function

```
bool UMeshVertexAttributePaintToolBase::FMirrorData::IsPointOnTargetMirrorSide(const FVector & InPoint) const
```

Границы Ctags · строки 3281–3297

```
3283 Если (Axis == EAxis::None)
3285   Возвращает false
3287 Объявляет — const int32 AxisIndex = (Axis - 1);
3288 Если (Direction == EMeshVertexAttributePaintToolMirrorDirection::PositiveToNegative && InPoint[AxisIndex] >= PlaneOffsets[AxisIndex])
3290   Возвращает false
3292 Если (Direction == EMeshVertexAttributePaintToolMirrorDirection::NegativeToPositive && InPoint[AxisIndex] <= PlaneOffsets[AxisIndex])
3294   Возвращает false
3296 Возвращает true
```

<a id="sym-258379"></a>

## UMeshVertexAttributePaintToolBase::FMirrorData::EnsureMirrorDataIsUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3299 · function

```
void UMeshVertexAttributePaintToolBase::FMirrorData::EnsureMirrorDataIsUpdated(const FDynamicMesh3 & Mesh,EAxis::Type InMirrorAxis,EMeshVertexAttributePaintToolMirrorDirection InMirrorDirection,bool bInObjectSpace)
```

Границы Ctags · строки 3299–3371

```
3301 Если (VertexMap.Num() > 0 && InMirrorAxis == Axis && InMirrorDirection == Direction && bObjectSpace == bInObjectSpace)
3304   Завершает вызов без значения
3308 Записывает в Axis значение InMirrorAxis
3309 Записывает в Direction значение InMirrorDirection
3310 Записывает в bObjectSpace значение bInObjectSpace
3311 Вызывает VertexMap.Reset()
3313 Объявляет — const int32 NumVertices = Mesh.VertexCount();
3316 Объявляет — constexpr float HashGridCellSize = 2.0f;
3317 Объявляет — UE::Geometry::TPointHashGrid3f<int32> VertHash(HashGridCellSize, INDEX_NONE);
3318 Вызывает VertHash.Reserve(NumVertices)
3320 Записывает в PlaneOffsets значение FVector{ 0, 0, 0 }
3321 Если (bObjectSpace)
3323   Объявляет — const UE::Geometry::FAxisAlignedBox3d MeshBounds = Mesh.GetBounds(true);
3324   Записывает в PlaneOffsets значение MeshBounds.Center()
3327 Перебор — for (int32 VertexID : Mesh.VertexIndicesItr())
3329   Объявляет — const FVector VertexPos = Mesh.GetVertex(VertexID);
3330   Вызывает VertHash.InsertPointUnsafe(VertexID, static_cast<FVector3f>(VertexPos))
3334 Перебор — for (int32 TargetVertexID : Mesh.VertexIndicesItr())
3336   Объявляет — const FVector SourcePosition = Mesh.GetVertex(TargetVertexID);
3339   Объявляет — FVector3f MirroredPosition = FVector3f(SourcePosition);
3340   Объявляет — const int32 AxisIndex = (Axis - 1);
3341   Записывает в MirroredPosition[AxisIndex] значение ((MirroredPosition[AxisIndex] - PlaneOffsets[AxisIndex]) * (-1.0f)) + PlaneOffsets[AxisIndex]
3344   Объявляет — TPair<int32, double> ClosestMirroredPoint = { INDEX_NONE, TNumericLimits<double>::Max() };
3345   Объявляет — float SearchRadius = HashGridCellSize;
3346   Цикл с условием — while (ClosestMirroredPoint.Key == INDEX_NONE)
3348     Записывает в ClosestMirroredPoint значение VertHash.FindNearestInRadius( MirroredPosition, SearchRadius, [&Mesh, MirroredPosition](int32 VID) { return FVector3f::DistSquared(FVector3f(Mesh.GetVertex(VID)), MirroredPosition); })
3356     Обновляет SearchRadius операцией += с HashGridCellSize
3359     Объявляет — static float MaxSearchRadius = 15.f;
3360     Если (SearchRadius >= MaxSearchRadius)
3362       Выходит из ближайшего цикла или switch — break;
3366   Если (ClosestMirroredPoint.Key != INDEX_NONE)
3368     Вызывает VertexMap.FindOrAdd(TargetVertexID, ClosestMirroredPoint.Key)
```

<a id="sym-258380"></a>

## UMeshVertexAttributePaintToolBase::FMirrorData::EnsureMirrorDataIsUpdated::__anonc0e1fbf64002

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3352 · function

```
UMeshVertexAttributePaintToolBase::FMirrorData::EnsureMirrorDataIsUpdated::__anonc0e1fbf64002(int32 VID)
```

Лямбда AST · строки 3352–3354

```
3351 Захват лямбды — [&Mesh, MirroredPosition]
3353 Возвращает FVector3f::DistSquared(FVector3f(Mesh.GetVertex(VID)), MirroredPosition)
```

<a id="sym-258381"></a>

## UMeshVertexAttributePaintToolBase::FMirrorData::FindMirroredIndices

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/MeshVertexAttributePaintToolBase.cpp, строка 3373 · function

```
void UMeshVertexAttributePaintToolBase::FMirrorData::FindMirroredIndices(const FDynamicMesh3 & Mesh,const TArray<int32> & SelectedVertices,TArray<int32> & OutVerticesToUpdate)
```

Границы Ctags · строки 3373–3403

```
3375 Вызывает check(Axis != EAxis::None)
3378 Вызывает OutVerticesToUpdate.SetNum(SelectedVertices.Num())
3383 Объявляет — TSet<VertexIndex> TargetVertices;
3384 Объявляет — TArray<VertexIndex> MissingVertices;
3385 Цикл — for (int32 Index = 0; Index < SelectedVertices.Num(); ++Index)
3387   Объявляет — const int32 SelectedVertexID = SelectedVertices[Index];
3388   Объявляет — int32& TargetVertexID = OutVerticesToUpdate[Index];
3391   Записывает в OutVerticesToUpdate[Index] значение VertexMap.FindRef(SelectedVertexID, INDEX_NONE)
3394   Если (Mesh.IsVertex(TargetVertexID))
3396     Объявляет — const FVector TargetPosition = Mesh.GetVertex(TargetVertexID);
3397     Если (!IsPointOnTargetMirrorSide(TargetPosition))
3399       Записывает в OutVerticesToUpdate[Index] значение INDEX_NONE
```

<a id="sym-258382"></a>

## UShapeSprayToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ShapeSprayTool.cpp, строка 26 · function

```
UMeshSurfacePointTool * UShapeSprayToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 26–31

```
28 Объявляет — UShapeSprayTool* NewTool = NewObject<UShapeSprayTool>(SceneState.ToolManager);
29 Вызывает NewTool->SetWorld(SceneState.World)
30 Возвращает NewTool
```

<a id="sym-258383"></a>

## UShapeSprayToolProperties::UShapeSprayToolProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ShapeSprayTool.cpp, строка 39 · function

```
UShapeSprayToolProperties::UShapeSprayToolProperties()
```

AST · строки 39–46

```
41 Записывает в DropSpeed значение 0.5
42 Записывает в Color значение FLinearColor(0.25f, 0.08f, 0.32f)
43 Записывает в bRandomColor значение false
44 Записывает в ObjectSize значение 20.0
45 Записывает в NumSplats значение 1
```

<a id="sym-258384"></a>

## UShapeSprayTool::UShapeSprayTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ShapeSprayTool.cpp, строка 49 · function

```
UShapeSprayTool::UShapeSprayTool()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-258385"></a>

## UShapeSprayTool::SetWorld

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ShapeSprayTool.cpp, строка 54 · function

```
void UShapeSprayTool::SetWorld(UWorld * World)
```

Выполняет присваивание this->TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–57

```
56 Записывает в this->TargetWorld значение World
```

<a id="sym-258386"></a>

## UShapeSprayTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ShapeSprayTool.cpp, строка 60 · function

```
void UShapeSprayTool::Setup()
```

AST · строки 60–85

```
62 Вызывает UDynamicMeshBrushTool::Setup()
65 Записывает в Settings значение NewObject<UShapeSprayToolProperties>(this, TEXT("Settings"))
66 Вызывает AddToolPropertySource(Settings)
68 Вызывает UpdateShapeMesh()
69 Вызывает Random.Initialize(31337)
72 Объявляет — IPrimitiveComponentBackedTarget* TargetComponent = Cast<IPrimitiveComponentBackedTarget>(Target);
73 Записывает в AccumMeshComponent значение NewObject<UDynamicMeshComponent>(TargetComponent->GetOwnerActor(), "SprayMesh")
74 Вызывает AccumMeshComponent->SetupAttachment(TargetComponent->GetOwnerActor()->GetRootComponent())
75 Вызывает AccumMeshComponent->RegisterComponent()
77 Объявляет — UMaterialInterface* VtxColorMaterial = GetToolManager()->GetContextQueriesAPI()->GetStandardMaterial(EStandardToolContextMaterials::VertexColorMaterial);
78 Вызывает check(VtxColorMaterial)
79 Если (VtxColorMaterial)
81   Вызывает AccumMeshComponent->SetMaterial(0, VtxColorMaterial)
82   Вызывает AccumMeshComponent->GetMesh()->EnableVertexColors(FVector3f::One())
83   Вызывает AccumMeshComponent->GetMesh()->EnableVertexNormals(FVector3f::UnitX())
```

<a id="sym-258387"></a>

## UShapeSprayTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ShapeSprayTool.cpp, строка 89 · function

```
void UShapeSprayTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 89–105

```
91 Вызывает UDynamicMeshBrushTool::Shutdown(ShutdownType)
93 Если (ShutdownType == EToolShutdownType::Accept)
95   Вызывает EmitResult()
98 Если (AccumMeshComponent != nullptr)
100   Вызывает AccumMeshComponent->UnregisterComponent()
101   Вызывает AccumMeshComponent->DestroyComponent()
102   Записывает в AccumMeshComponent значение nullptr
```

<a id="sym-258388"></a>

## UShapeSprayTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ShapeSprayTool.cpp, строка 108 · function

```
void UShapeSprayTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 108–119

```
110 Вызывает UDynamicMeshBrushTool::OnPropertyModified(PropertySet, Property)
111 Если (PropertySet == Settings)
113   Если (Settings->Material != nullptr && AccumMeshComponent->GetMaterial(0) != Settings->Material)
115     Вызывает AccumMeshComponent->SetMaterial(0, Settings->Material)
```

<a id="sym-258389"></a>

## UShapeSprayTool::OnBeginDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ShapeSprayTool.cpp, строка 123 · function

```
void UShapeSprayTool::OnBeginDrag(const FRay & Ray)
```

Передаёт управление UDynamicMeshBrushTool::OnBeginDrag с аргументами Ray. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает UDynamicMeshBrushTool::OnBeginDrag(Ray)
```

<a id="sym-258390"></a>

## UShapeSprayTool::OnUpdateDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ShapeSprayTool.cpp, строка 128 · function

```
void UShapeSprayTool::OnUpdateDrag(const FRay & Ray)
```

AST · строки 128–168

```
130 Вызывает UDynamicMeshBrushTool::OnUpdateDrag(Ray)
132 Объявляет — FFrame3f WorldFrame((FVector3f)LastBrushStamp.WorldPosition, (FVector3f)LastBrushStamp.WorldNormal);
133 Объявляет — FTransform3d Transform(Cast<IPrimitiveComponentBackedTarget>(Target)->GetWorldTransform());
136 Объявляет — FDynamicMesh3* Mesh = AccumMeshComponent->GetMesh();
138 Объявляет — float Radius = LastBrushStamp.Radius;
139 Объявляет — float DiscardT = 0.8 + (1-Settings->DropSpeed)*0.19;
141 Цикл — for (int k = 0; k < Settings->NumSplats; ++k)
143   Если (Random.GetFraction() < DiscardT)
145     Переходит к следующей итерации — continue;
148   Объявляет — float Angle = Random.GetFraction() * FMathf::TwoPi;
149   Объявляет — float Rad = Random.GetFraction() * Radius;
150   Объявляет — FVector3f PlanePt(Rad*FMathf::Cos(Angle), Rad*FMathf::Sin(Angle), 0);
151   Объявляет — FVector3f WorldPt = WorldFrame.PointAt(PlanePt);
152   Объявляет — FVector3f SampleRayDir = WorldPt - (FVector3f)Ray.Origin;
153   Вызывает UE::Geometry::Normalize(SampleRayDir)
154   Объявляет — FRay WorldRay((FVector)Ray.Origin, (FVector)SampleRayDir);
155   Объявляет — FHitResult Hit;
156   Если (HitTest(WorldRay, Hit))
158     Объявляет — float ObjSize = (1.0f + (Random.GetFraction()-0.5f) ) * (Settings->ObjectSize);
160     Объявляет — FFrame3d SurfFrame( Transform.InverseTransformPosition((FVector3d)Hit.ImpactPoint), Transform.InverseTransformVector((FVector3d)Hit.Normal));
163     Вызывает SplatShape(SurfFrame, ObjSize, Mesh)
167 Вызывает AccumMeshComponent->NotifyMeshUpdated()
```

<a id="sym-258391"></a>

## UShapeSprayTool::SplatShape

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ShapeSprayTool.cpp, строка 172 · function

```
void UShapeSprayTool::SplatShape(const FFrame3d & LocalFrame,double Scale,FDynamicMesh3 * TargetMesh)
```

AST · строки 172–195

```
174 Объявляет — FLinearColor UseColor = (Settings->bRandomColor) ? FLinearColor::MakeRandomColor() : Settings->Color;
175 Объявляет — FQuaternionf Rotationf = (FQuaternionf)LocalFrame.Rotation;
177 Вызывает VertexMap.Reset()
178 Вызывает VertexMap.SetNum(ShapeMesh.MaxVertexID())
179 Перебор — for (int vid : ShapeMesh.VertexIndicesItr())
181   Объявляет — FVector3d Pos = Scale * ShapeMesh.GetVertex(vid);
182   Записывает в Pos значение LocalFrame.PointAt(Pos.X, Pos.Y, Pos.Z)
183   Записывает в VertexMap[vid] значение TargetMesh->AppendVertex(Pos)
185   Объявляет — FVector3f Normal = Rotationf * ShapeMesh.GetVertexNormal(vid);
186   Вызывает TargetMesh->SetVertexNormal(VertexMap[vid], Normal)
188   Вызывает TargetMesh->SetVertexColor(VertexMap[vid], (FVector3f)UseColor)
190 Перебор — for (int tid : ShapeMesh.TriangleIndicesItr())
192   Объявляет — FIndex3i Tri = ShapeMesh.GetTriangle(tid);
193   Вызывает TargetMesh->AppendTriangle(VertexMap[Tri.A], VertexMap[Tri.B], VertexMap[Tri.C])
```

<a id="sym-258392"></a>

## UShapeSprayTool::OnEndDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ShapeSprayTool.cpp, строка 198 · function

```
void UShapeSprayTool::OnEndDrag(const FRay & Ray)
```

Передаёт управление UDynamicMeshBrushTool::OnEndDrag с аргументами Ray. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает UDynamicMeshBrushTool::OnEndDrag(Ray)
```

<a id="sym-258393"></a>

## UShapeSprayTool::UpdateShapeMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ShapeSprayTool.cpp, строка 204 · function

```
void UShapeSprayTool::UpdateShapeMesh()
```

AST · строки 204–217

```
206 Записывает в ShapeMesh значение FDynamicMesh3()
207 Объявляет — FMinimalBoxMeshGenerator BoxGen;
208 Вызывает ShapeMesh.Copy(&BoxGen.Generate())
210 Вызывает ShapeMesh.EnableVertexNormals(FVector3f::UnitX())
211 Перебор — for (int vid : ShapeMesh.VertexIndicesItr())
213   Объявляет — FVector3d Pos = ShapeMesh.GetVertex(vid);
214   Вызывает UE::Geometry::Normalize(Pos)
215   Вызывает ShapeMesh.SetVertexNormal(vid, (FVector3f)Pos)
```

<a id="sym-258394"></a>

## UShapeSprayTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ShapeSprayTool.cpp, строка 220 · function

```
bool UShapeSprayTool::CanAccept() const
```

AST · строки 220–223

```
222 Возвращает AccumMeshComponent->GetMesh()->TriangleCount() > 0
```

<a id="sym-258395"></a>

## UShapeSprayTool::EmitResult

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/ShapeSprayTool.cpp, строка 230 · function

```
void UShapeSprayTool::EmitResult()
```

AST · строки 230–250

```
232 Объявляет — const FDynamicMesh3* Mesh = AccumMeshComponent->GetMesh();
233 Объявляет — FTransform3d UseTransform(Cast<IPrimitiveComponentBackedTarget>(Target)->GetOwnerActor()->GetTransform());
235 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("EmitShapeSpray", "Create ShapeSpray"))
237 Объявляет — FCreateMeshObjectParams NewMeshObjectParams;
238 Записывает в NewMeshObjectParams.TargetWorld значение TargetWorld
239 Записывает в NewMeshObjectParams.Transform значение (FTransform)UseTransform
240 Записывает в NewMeshObjectParams.BaseName значение TEXT("Spray")
241 Вызывает NewMeshObjectParams.Materials.Add( ToolSetupUtil::GetDefaultMaterial() )
242 Вызывает NewMeshObjectParams.SetMesh(Mesh)
243 Объявляет — FCreateMeshObjectResult Result = UE::Modeling::CreateMeshObject(GetToolManager(), MoveTemp(NewMeshObjectParams));
244 Если (Result.IsOK() && Result.NewActor != nullptr)
246   Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), Result.NewActor)
249 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-258396"></a>

## USkeletalMeshVertexAttributePaintToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 30 · function

```
bool USkeletalMeshVertexAttributePaintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 30–38

```
32 Объявляет — USkeletalMeshEditorContextObjectBase* EditorContext = SceneState.ToolManager->GetContextObjectStore()->FindContext<USkeletalMeshEditorContextObjectBase>();
33 Если (!EditorContext)
35   Возвращает false
37 Возвращает Super::CanBuildTool(SceneState)
```

<a id="sym-258397"></a>

## USkeletalMeshVertexAttributePaintToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 40 · function

```
UMeshSurfacePointTool * USkeletalMeshVertexAttributePaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 40–45

```
42 Объявляет — USkeletalMeshVertexAttributePaintTool* Tool = NewObject<USkeletalMeshVertexAttributePaintTool>(SceneState.ToolManager);
43 Вызывает Tool->SetWorld(SceneState.World)
44 Возвращает Tool
```

<a id="sym-258398"></a>

## USkeletalMeshVertexAttributePaintToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 47 · function

```
const FToolTargetTypeRequirements & USkeletalMeshVertexAttributePaintToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 47–57

```
49 Объявляет — static FToolTargetTypeRequirements ToolRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UDynamicMeshCommitter::StaticClass(), USceneComponentBackedTarget::StaticClass(), USkeletonProvider::StaticClass(), });
56 Возвращает ToolRequirements
```

<a id="sym-258399"></a>

## USkeletalMeshVertexAttributePaintToolProperties::Initialize

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 65 · function

```
void USkeletalMeshVertexAttributePaintToolProperties::Initialize(const TArray<FName> & AttributeNames,bool bInitialize)
```

AST · строки 65–76

```
67 Вызывает Attributes.Reset(AttributeNames.Num())
68 Перебор — for (const FName& AttributeName : AttributeNames)
70   Вызывает Attributes.Add(AttributeName.ToString())
72 Если (bInitialize)
74   Записывает в Attribute значение (Attributes.Num() > 0) ? Attributes[0] : TEXT("")
```

<a id="sym-258400"></a>

## USkeletalMeshVertexAttributePaintToolProperties::GetSelectedAttributeIndex

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 78 · function

```
int32 USkeletalMeshVertexAttributePaintToolProperties::GetSelectedAttributeIndex()
```

AST · строки 78–82

```
80 Вызывает ensure(INDEX_NONE == -1)
81 Возвращает Attributes.IndexOfByKey(Attribute)
```

<a id="sym-258401"></a>

## USkeletalMeshVertexAttributePaintTool::SetupToolMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 90 · function

```
bool USkeletalMeshVertexAttributePaintTool::SetupToolMesh(UE::Geometry::FDynamicMesh3 & InOutToolMesh,int32 & OutInitialAttributeIndex)
```

AST · строки 90–126

```
92 Объявляет — using namespace UE::Geometry;
94 Записывает в OutInitialAttributeIndex значение INDEX_NONE
96 Если (EditorContext.IsValid())
98   Объявляет — const TArray<int32>& IsolatedTriangles = EditorContext->GetIsolatedTriangles();
99   Если (!IsolatedTriangles.IsEmpty())
101     Записывает в FullUnposedMesh значение InOutToolMesh
102     Записывает в IsolationSubmesh значение FDynamicSubmesh3(&FullUnposedMesh.GetValue(), IsolatedTriangles)
103     Записывает в InOutToolMesh значение IsolationSubmesh->GetSubmesh()
107 Объявляет — FDynamicMeshAttributeSet* Attributes = InOutToolMesh.Attributes();
108 Если (!Attributes || Attributes->NumWeightLayers() == 0)
110   Возвращает false
113 Объявляет — TArray<FName> AttributeNames;
114 Объявляет — const int32 NumLayers = Attributes->NumWeightLayers();
115 Вызывает AttributeNames.Reserve(NumLayers)
116 Цикл — for (int32 LayerIdx = 0; LayerIdx < NumLayers; ++LayerIdx)
118   Вызывает AttributeNames.Add(Attributes->GetWeightLayer(LayerIdx)->GetName())
121 Объявляет — constexpr bool bSelectInitialSelection = true;
122 Вызывает AttribProps->Initialize(AttributeNames, bSelectInitialSelection)
124 Записывает в OutInitialAttributeIndex значение FMath::Max(0, AttribProps->GetSelectedAttributeIndex())
125 Возвращает true
```

<a id="sym-258402"></a>

## USkeletalMeshVertexAttributePaintTool::CommitToolMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 128 · function

```
void USkeletalMeshVertexAttributePaintTool::CommitToolMesh(UE::Geometry::FDynamicMesh3 & InToolMesh)
```

AST · строки 128–183

```
130 Объявляет — using namespace UE::Geometry;
132 Объявляет — UInteractiveToolManager* ToolManager = GetToolManager();
133 Если (!ToolManager)
135   Завершает вызов без значения
138 Вызывает ToolManager->BeginUndoTransaction(LOCTEXT("SkeletalMeshVertexAttributePaintTool_TransactionName", "Paint Maps"))
141 Объявляет — constexpr bool bForceModifiedTopology = true;
143 Если (!IsolationSubmesh.IsSet())
146   Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, InToolMesh, bForceModifiedTopology)
148 Иначе
152   Объявляет — FDynamicMesh3& FullMesh = FullUnposedMesh.GetValue();
153   Объявляет — const FDynamicMeshAttributeSet* InAttrs = InToolMesh.Attributes();
154   Объявляет — FDynamicMeshAttributeSet* OutAttrs = FullMesh.Attributes();
155   Объявляет — const int32 NumLayers = (InAttrs && OutAttrs) ? InAttrs->NumWeightLayers() : 0;
156   Вызывает check(!OutAttrs || OutAttrs->NumWeightLayers() == NumLayers)
158   Цикл — for (int32 LayerIdx = 0; LayerIdx < NumLayers; ++LayerIdx)
160     Объявляет — const FDynamicMeshWeightAttribute* SourceLayer = InAttrs->GetWeightLayer(LayerIdx);
161     Объявляет — FDynamicMeshWeightAttribute* TargetLayer = OutAttrs->GetWeightLayer(LayerIdx);
163     Вызывает ParallelFor(InToolMesh.MaxVertexID(), [this, &InToolMesh, &FullMesh, SourceLayer, TargetLayer](int32 SubVID) { if (!InToolMesh.IsVertex(SubVID)) { return; } const int32 FullVID = IsolationSubmesh->MapVertexToBaseMesh(SubVID); if (FullVID != FDynamicMesh3::InvalidID && FullMesh.IsVertex(FullVID)) { float Weight = 0.0f; SourceLayer->GetValue(SubVID, &Weight); TargetLayer->SetValue(FullVID, &Weight); } })
179   Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, FullMesh, bForceModifiedTopology)
182 Вызывает ToolManager->EndUndoTransaction()
```

<a id="sym-258403"></a>

## USkeletalMeshVertexAttributePaintTool::CommitToolMesh::__anon2a4c67a10102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 164 · function

```
USkeletalMeshVertexAttributePaintTool::CommitToolMesh::__anon2a4c67a10102(int32 SubVID)
```

Лямбда AST · строки 164–176

```
163 Захват лямбды — [this, &InToolMesh, &FullMesh, SourceLayer, TargetLayer]
165 Если (!InToolMesh.IsVertex(SubVID))
167   Завершает вызов без значения
169 Объявляет — const int32 FullVID = IsolationSubmesh->MapVertexToBaseMesh(SubVID);
170 Если (FullVID != FDynamicMesh3::InvalidID && FullMesh.IsVertex(FullVID))
172   Объявляет — float Weight = 0.0f;
173   Вызывает SourceLayer->GetValue(SubVID, &Weight)
174   Вызывает TargetLayer->SetValue(FullVID, &Weight)
```

<a id="sym-258404"></a>

## USkeletalMeshVertexAttributePaintTool::UpdatePreview

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 185 · function

```
void USkeletalMeshVertexAttributePaintTool::UpdatePreview(const TSet<int32> * TrianglesToUpdate,const TArray<int32> * VerticesToUpdate)
```

AST · строки 185–203

```
187 Вызывает Super::UpdatePreview(TrianglesToUpdate, VerticesToUpdate)
189 Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = GetComponentSpaceBoneTransforms();
190 Объявляет — const TMap<FName, float> MorphTargetWeights = GetMorphTargetWeights();
191 Вызывает PosePreviewMesh(ComponentSpaceTransforms, MorphTargetWeights, TrianglesToUpdate, VerticesToUpdate)
193 Если (TrianglesToUpdate)
195   Вызывает Octree.ReinsertTriangles(*TrianglesToUpdate)
197 Иначе
199   Записывает в bRebuildOctree значение true
202 Записывает в bMeshSelectorNeedsUpdate значение true
```

<a id="sym-258405"></a>

## USkeletalMeshVertexAttributePaintTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 205 · function

```
void USkeletalMeshVertexAttributePaintTool::Setup()
```

AST · строки 205–229

```
207 Записывает в EditorContext значение GetToolManager()->GetContextObjectStore()->FindContext<USkeletalMeshEditorContextObjectBase>()
209 Записывает в AttribProps значение NewObject<USkeletalMeshVertexAttributePaintToolProperties>(this)
210 Вызывает AttribProps->RestoreProperties(this)
211 Вызывает AddToolPropertySource(AttribProps)
212 Вызывает AttribProps->SetFlags(RF_Transactional)
214 Объявляет — const FReferenceSkeleton& RefSkeleton = CastChecked<ISkeletonProvider>(GetTarget())->GetSkeleton();
215 Вызывает RefSkeleton.GetBoneAbsoluteTransforms(ComponentSpaceTransformsRefPose)
217 Вызывает ToggleBoneManipulation(true)
219 Вызывает PoseChangeDetector.GetNotifier().AddUObject(this, &USkeletalMeshVertexAttributePaintTool::HandlePoseChangeDetectorEvent)
221 Вызывает Super::Setup()
223 Вызывает SelectedAttributeWatcher.Initialize( [this]() { return AttribProps->GetSelectedAttributeIndex(); }, [this](int32 NewAttributeIndex) { SetAttributeToPaint(NewAttributeIndex); }, AttribProps->GetSelectedAttributeIndex())
228 Вызывает SkeletalMeshToolsHelper::SetupPreviewTangentMode(Cast<UDynamicMeshComponent>(GetSculptMeshComponent()))
```

<a id="sym-258406"></a>

## USkeletalMeshVertexAttributePaintTool::Setup::__anon2a4c67a10202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 224 · function

```
USkeletalMeshVertexAttributePaintTool::Setup::__anon2a4c67a10202()
```

Лямбда AST · строки 224–224

```
224 Захват лямбды — [this]
224 Возвращает AttribProps->GetSelectedAttributeIndex()
```

<a id="sym-258407"></a>

## USkeletalMeshVertexAttributePaintTool::Setup::__anon2a4c67a10302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 225 · function

```
USkeletalMeshVertexAttributePaintTool::Setup::__anon2a4c67a10302(int32 NewAttributeIndex)
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — [this]
225 Вызывает SetAttributeToPaint(NewAttributeIndex)
```

<a id="sym-258408"></a>

## USkeletalMeshVertexAttributePaintTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 231 · function

```
void USkeletalMeshVertexAttributePaintTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 231–241

```
233 Вызывает Super::Shutdown(ShutdownType)
235 Если (AttribProps && ShutdownType != EToolShutdownType::Cancel)
237   Вызывает AttribProps->SaveProperties(this)
240 Вызывает ToggleBoneManipulation(false)
```

<a id="sym-258409"></a>

## USkeletalMeshVertexAttributePaintTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 243 · function

```
void USkeletalMeshVertexAttributePaintTool::OnTick(float DeltaTime)
```

AST · строки 243–274

```
245 Вызывает Super::OnTick(DeltaTime)
247 Если (!InStroke())
249   Вызывает SelectedAttributeWatcher.CheckAndUpdate()
251   Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = GetComponentSpaceBoneTransforms();
252   Объявляет — const TMap<FName, float> MorphTargetWeights = GetMorphTargetWeights();
254   Вызывает PoseChangeDetector.CheckPose(ComponentSpaceTransforms, MorphTargetWeights)
256   Если (bFastDeformPreviewMesh)
258     Записывает в bFastDeformPreviewMesh значение false
259     Вызывает PosePreviewMesh(ComponentSpaceTransforms, MorphTargetWeights)
262   Если (GetEditingMode() == EMeshVertexAttributePaintToolEditMode::Mesh && bMeshSelectorNeedsUpdate)
264     Записывает в bMeshSelectorNeedsUpdate значение false
265     Вызывает MeshSelector->UpdateAfterMeshDeformation()
268   Если (bRebuildOctree)
270     Записывает в bRebuildOctree значение false
271     Вызывает RebuildOctree()
```

<a id="sym-258410"></a>

## USkeletalMeshVertexAttributePaintTool::IsInputIsolationValidOnOutput

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 276 · function

```
bool USkeletalMeshVertexAttributePaintTool::IsInputIsolationValidOnOutput() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 276–279

```
278 Возвращает true
```

<a id="sym-258411"></a>

## USkeletalMeshVertexAttributePaintTool::GetHotkeyHints

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 281 · function

```
void USkeletalMeshVertexAttributePaintTool::GetHotkeyHints(TArray<FHotkeyHint> & OutHints) const
```

AST · строки 281–285

```
283 Вызывает OutHints.Add({ LOCTEXT("HintBrushSize", "Brush Size"), LOCTEXT("HintBrushSizeChord", "B + drag left/right") })
284 Вызывает OutHints.Add({ LOCTEXT("HintAttribValue", "Attribute Value"), LOCTEXT("HintAttribValueChord", "B + drag up/down") })
```

<a id="sym-258412"></a>

## USkeletalMeshVertexAttributePaintTool::GetComponentSpaceBoneTransforms

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 287 · function

```
const TArray<FTransform> & USkeletalMeshVertexAttributePaintTool::GetComponentSpaceBoneTransforms()
```

Границы Ctags · строки 287–308

```
291 Если (IsBrushMirroringEnabled() && IsInBrushMode())
293   Возвращает ComponentSpaceTransformsRefPose
296 Если (EditorContext.IsValid())
298   Возвращает EditorContext->GetComponentSpaceBoneTransforms(GetTarget())
301 Если (DefaultComponentSpaceBoneTransforms.IsEmpty())
303   Объявляет — ISkeletonProvider* SkeletonProvider = CastChecked<ISkeletonProvider>(GetTarget());
304   Вызывает SkeletonProvider->GetSkeleton().GetBoneAbsoluteTransforms(DefaultComponentSpaceBoneTransforms)
307 Возвращает DefaultComponentSpaceBoneTransforms
```

<a id="sym-258413"></a>

## USkeletalMeshVertexAttributePaintTool::GetMorphTargetWeights

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 310 · function

```
TMap<FName,float> USkeletalMeshVertexAttributePaintTool::GetMorphTargetWeights()
```

AST · строки 310–323

```
312 Если (IsBrushMirroringEnabled() && IsInBrushMode())
314   Возвращает {}
317 Если (EditorContext.IsValid())
319   Возвращает EditorContext->GetMorphTargetWeights()
322 Возвращает {}
```

<a id="sym-258414"></a>

## USkeletalMeshVertexAttributePaintTool::ToggleBoneManipulation

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 325 · function

```
void USkeletalMeshVertexAttributePaintTool::ToggleBoneManipulation(bool bEnable)
```

AST · строки 325–331

```
327 Если (EditorContext.IsValid())
329   Вызывает EditorContext->ToggleBoneManipulation(bEnable)
```

<a id="sym-258415"></a>

## USkeletalMeshVertexAttributePaintTool::HandlePoseChangeDetectorEvent

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 333 · function

```
void USkeletalMeshVertexAttributePaintTool::HandlePoseChangeDetectorEvent(SkeletalMeshToolsHelper::FPoseChangeDetector::FPayload Payload)
```

AST · строки 333–351

```
335 Если (InStroke())
337   Завершает вызов без значения
340 Объявляет — using namespace SkeletalMeshToolsHelper;
341 Если (Payload.CurrentState == FPoseChangeDetector::PoseStoppedChanging)
343   Записывает в bRebuildOctree значение true
345 Иначе
345   Если (Payload.CurrentState == FPoseChangeDetector::PoseJustChanged || Payload.CurrentState == FPoseChangeDetector::PoseChanged)
348     Записывает в bFastDeformPreviewMesh значение true
349     Записывает в bMeshSelectorNeedsUpdate значение true
```

<a id="sym-258416"></a>

## USkeletalMeshVertexAttributePaintTool::PosePreviewMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 353 · function

```
void USkeletalMeshVertexAttributePaintTool::PosePreviewMesh(const TArray<FTransform> & ComponentSpaceTransforms,const TMap<FName,float> & MorphTargetWeights,const TSet<int32> * TrianglesToUpdate,const TArray<int32> * VerticesToUpdate)
```

AST · строки 353–426

```
359 Объявляет — using namespace UE::Geometry;
360 Объявляет — using namespace SkeletalMeshToolsHelper;
362 Объявляет — TArray<FMatrix> BoneMatrices = ComputeBoneMatrices(ComponentSpaceTransformsRefPose, ComponentSpaceTransforms);
364 Объявляет — FDynamicMesh3& SculptMesh = *GetSculptMesh();
367 Объявляет — TArray<int32> FullMeshVertArrayForIsolation;
368 Если (IsolationSubmesh)
370   Если (VerticesToUpdate)
372     Вызывает FullMeshVertArrayForIsolation.Reserve(VerticesToUpdate->Num())
373     Перебор — for (int32 SubVID : *VerticesToUpdate)
375       Вызывает FullMeshVertArrayForIsolation.Add(IsolationSubmesh->MapVertexToBaseMesh(SubVID))
378   Иначе
380     Вызывает FullMeshVertArrayForIsolation.Reserve(IsolationSubmesh->GetSubmesh().VertexCount())
381     Перебор — for (int32 SubVID : IsolationSubmesh->GetSubmesh().VertexIndicesItr())
383       Вызывает FullMeshVertArrayForIsolation.Add(IsolationSubmesh->MapVertexToBaseMesh(SubVID))
388 Объявляет — const TArray<int32>* FinalFullMeshVertArrayPtr = IsolationSubmesh ? &FullMeshVertArrayForIsolation : VerticesToUpdate;
390 Объявляет — auto WriteFunc = [&](FVertInfo VertInfo, const FVector& PosedVertPos) { const int32 SculptVID = IsolationSubmesh ? IsolationSubmesh->MapVertexToSubmesh(VertInfo.VertID) : VertInfo.VertID; if (SculptVID != FDynamicMesh3::InvalidID) { SculptMesh.SetVertex(SculptVID, PosedVertPos); } };
399 Объявляет — const TArray<int32>& VertArray = FinalFullMeshVertArrayPtr ? *FinalFullMeshVertArrayPtr : TArray<int32>{};
400 Если (IsolationSubmesh.IsSet())
402   Вызывает GetPosedMesh(WriteFunc, FullUnposedMesh.GetValue(), BoneMatrices, NAME_None, MorphTargetWeights, VertArray)
404 Иначе
407   Вызывает ToolDynamicMesh->ProcessMesh([&](const FDynamicMesh3& UnposedSource) { GetPosedMesh(WriteFunc, UnposedSource, BoneMatrices, NAME_None, MorphTargetWeights, VertArray); })
413 Если (!TrianglesToUpdate)
415   Вызывает FMeshNormals::QuickRecomputeOverlayNormals(SculptMesh)
417 Иначе
419   Вызывает FMeshNormals::RecomputeOverlayTriNormals(SculptMesh, TrianglesToUpdate->Array())
422 Объявляет — constexpr bool bNormal = true;
423 Вызывает CastChecked<UDynamicMeshComponent>(GetSculptMeshComponent())->FastNotifyPositionsUpdated(bNormal)
425 Вызывает MeshElementsDisplay->NotifyMeshChanged()
```

<a id="sym-258417"></a>

## USkeletalMeshVertexAttributePaintTool::PosePreviewMesh::__anon2a4c67a10402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 391 · function

```
USkeletalMeshVertexAttributePaintTool::PosePreviewMesh::__anon2a4c67a10402(FVertInfo VertInfo, const FVector& PosedVertPos)
```

Лямбда AST · строки 391–397

```
390 Захват лямбды — [&]
392 Объявляет — const int32 SculptVID = IsolationSubmesh ? IsolationSubmesh->MapVertexToSubmesh(VertInfo.VertID) : VertInfo.VertID;
393 Если (SculptVID != FDynamicMesh3::InvalidID)
395   Вызывает SculptMesh.SetVertex(SculptVID, PosedVertPos)
```

<a id="sym-258418"></a>

## USkeletalMeshVertexAttributePaintTool::PosePreviewMesh::__anon2a4c67a10502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.cpp, строка 408 · function

```
USkeletalMeshVertexAttributePaintTool::PosePreviewMesh::__anon2a4c67a10502(const FDynamicMesh3& UnposedSource)
```

Лямбда AST · строки 408–410

```
407 Захват лямбды — [&]
409 Вызывает GetPosedMesh(WriteFunc, UnposedSource, BoneMatrices, NAME_None, MorphTargetWeights, VertArray)
```

<a id="sym-258419"></a>

## SubdivPostProcessor::SubdivPostProcessor

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 29 · function

```
SubdivPostProcessor::SubdivPostProcessor(int InSubdivisionLevel,ESubdivisionScheme InSubdivisionScheme,ESubdivisionBoundaryScheme InBoundaryScheme,ESubdivisionOutputNormals InNormalComputationMethod,ESubdivisionOutputUVs InUVComputationMethod,bool bInNewPolyGroups,TFunction<bool (const FGroupTopology & GroupTopology,int32 Vid,const FIndex2i & AttachedGroupEdgeEids)> ShouldAddExtraCornerAtVertIn)
```

AST · строки 29–44

```
36 Инициализирует — : SubdivisionLevel(InSubdivisionLevel), SubdivisionScheme(InSubdivisionScheme), BoundaryScheme(InBoundaryScheme), NormalComputationMethod(InNormalComputationMethod), UVComputationMethod(InUVComputationMethod), bNewPolyGroups(bInNewPolyGroups), ShouldAddExtraCornerAtVert(ShouldAddExtraCornerAtVertIn)
44 Пустое тело функции.
```

<a id="sym-258420"></a>

## SubdivPostProcessor::ProcessMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 55 · function

```
void SubdivPostProcessor::ProcessMesh(const FDynamicMesh3 & Mesh,FDynamicMesh3 & OutRenderMesh)
```

AST · строки 55–82

```
57 Если (Mesh.TriangleCount() == 0 || Mesh.VertexCount() == 0)
59   Завершает вызов без значения
62 Если (SubdivisionLevel == 0)
64   Завершает вызов без значения
67 Объявляет — constexpr bool bBuildTopologyImmediately = false;
68 Объявляет — FGroupTopology Topo(&Mesh, bBuildTopologyImmediately);
69 Записывает в Topo.ShouldAddExtraCornerAtVert значение ShouldAddExtraCornerAtVert
70 Вызывает Topo.RebuildTopology()
72 Объявляет — FSubdividePoly Subd(Topo, Mesh, SubdivisionLevel);
73 Записывает в Subd.SubdivisionScheme значение SubdivisionScheme
74 Записывает в Subd.BoundaryScheme значение BoundaryScheme
75 Записывает в Subd.NormalComputationMethod значение NormalComputationMethod
76 Записывает в Subd.UVComputationMethod значение UVComputationMethod
77 Записывает в Subd.bNewPolyGroups значение bNewPolyGroups
79 Вызывает ensure(Subd.ComputeTopologySubdivision())
81 Вызывает ensure(Subd.ComputeSubdividedMesh(OutRenderMesh))
```

<a id="sym-258421"></a>

## USubdividePolyToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 88 · function

```
USingleSelectionMeshEditingTool * USubdividePolyToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 88–91

```
90 Возвращает NewObject<USubdividePolyTool>(SceneState.ToolManager)
```

<a id="sym-258422"></a>

## USubdividePolyTool::CheckGroupTopology

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 94 · function

```
bool USubdividePolyTool::CheckGroupTopology(FText & Message)
```

AST · строки 94–144

```
96 Записывает в Message значение FText()
98 Если (!ensure(Topology.IsValid()))
100   Возвращает false
103 Объявляет — FSubdividePoly TempSubD(*Topology, *OriginalMesh, 1);
104 Записывает в TempSubD.BoundaryScheme значение Properties->BoundaryScheme
105 Объявляет — FSubdividePoly::ETopologyCheckResult CheckResult = TempSubD.ValidateTopology();
107 Если (CheckResult == FSubdividePoly::ETopologyCheckResult::NoGroups)
109   Записывает в Message значение LOCTEXT("NoGroupsWarning", "This object has no PolyGroups.\nTool can only use Loop subdivision scheme.\nUse the PolyGroups or Select Tool to assign PolyGroups.")
111   Возвращает false
114 Если (CheckResult == FSubdividePoly::ETopologyCheckResult::InsufficientGroups)
116   Записывает в Message значение LOCTEXT("SingleGroupsWarning", "This object has only one PolyGroup.\nTool can only use Loop subdivision scheme.\nUse the PolyGroups or Select Tool to assign PolyGroups.")
118   Возвращает false
121 Если (CheckResult == FSubdividePoly::ETopologyCheckResult::UnboundedPolygroup)
123   Записывает в Message значение LOCTEXT("NoGroupBoundaryWarning", "Found a PolyGroup with no boundaries.\nTool can only use Loop subdivision scheme.\nUse the PolyGroups or Select Tool to assign PolyGroups.")
125   Возвращает false
128 Если (CheckResult == FSubdividePoly::ETopologyCheckResult::MultiBoundaryPolygroup)
130   Записывает в Message значение LOCTEXT("MultipleGroupBoundaryWarning", "Found a PolyGroup with multiple boundaries, which is not supported.\nTool can only use Loop subdivision scheme.\nUse the PolyGroups or Select Tool to assign PolyGroups.")
132   Возвращает false
135 Если (CheckResult == FSubdividePoly::ETopologyCheckResult::DegeneratePolygroup)
137   Записывает в Message значение LOCTEXT("DegenerateGroupPolygon", "One PolyGroup has fewer than three boundary edges.\nTool can only use Loop subdivision scheme.\n" "Use the PolyGroups or Select Tool to assign/fix PolyGroups, or use the \"Extra Corner\" settings to break up edges.")
140   Возвращает false
143 Возвращает true
```

<a id="sym-258423"></a>

## USubdividePolyTool::CapSubdivisionLevel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 147 · function

```
void USubdividePolyTool::CapSubdivisionLevel(ESubdivisionScheme Scheme,int DesiredLevel)
```

AST · строки 147–174

```
150 Объявляет — constexpr int MaxFaces = 3000000;
152 Объявляет — int NumOriginalFaces = MaxFaces;
153 Если (Scheme == ESubdivisionScheme::Loop)
155   Записывает в NumOriginalFaces значение OriginalMesh->TriangleCount()
157 Иначе
159   Записывает в NumOriginalFaces значение Topology->Groups.Num()
161 Объявляет — int MaxLevel = (int)floor(log2(MaxFaces / (NumOriginalFaces+1)) / 2.0);
163 Записывает в CappedSubdivisionMessage значение FText()
164 Если (DesiredLevel > MaxLevel)
166   Записывает в CappedSubdivisionMessage значение FText::Format(LOCTEXT("SubdivisionLevelTooHigh", "Subdivision level clamped: desired subdivision level ({0}) exceeds maximum level ({1}) for a mesh with this number of faces."), FText::AsNumber(DesiredLevel), FText::AsNumber(MaxLevel))
171   Записывает в Properties->SubdivisionLevel значение MaxLevel
172   Вызывает Properties->SilentUpdateWatched()
```

<a id="sym-258424"></a>

## USubdividePolyTool::GetSubdivisionSchemeToUse

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 176 · function

```
ESubdivisionScheme USubdividePolyTool::GetSubdivisionSchemeToUse()
```

Выбирает возвращаемое выражение по условию Properties->bOverriddenSubdivisionScheme. При истинном условии вычисляется ESubdivisionScheme::Loop, при ложном — Properties->SubdivisionScheme.

AST · строки 176–179

```
178 Возвращает Properties->bOverriddenSubdivisionScheme ? ESubdivisionScheme::Loop : Properties->SubdivisionScheme
```

<a id="sym-258425"></a>

## USubdividePolyTool::UpdateDisplayedMessage

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 181 · function

```
void USubdividePolyTool::UpdateDisplayedMessage()
```

AST · строки 181–196

```
183 Объявляет — FText Message;
184 Если (Properties->bOverriddenSubdivisionScheme && Properties->SubdivisionScheme != ESubdivisionScheme::Loop)
186   Записывает в Message значение OverriddenSchemeMessage
189 Объявляет — FText Delimiter = FText::FromString("\n");
190 Если (!CappedSubdivisionMessage.IsEmpty())
192   Записывает в Message значение FText::Join(Delimiter, Message, CappedSubdivisionMessage)
195 Вызывает GetToolManager()->DisplayMessage(Message, EToolMessageLevel::UserWarning)
```

<a id="sym-258426"></a>

## USubdividePolyTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 199 · function

```
void USubdividePolyTool::Setup()
```

AST · строки 199–386

```
201 Вызывает UInteractiveTool::Setup()
202 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Subdivide"))
204 Если (!Target)
206   Завершает вызов без значения
209 Вызывает GetToolManager()->DisplayMessage(LOCTEXT("SubdividePolyToolMessage", "Set the subdivision level and hit Accept to create a new subdivided mesh"), EToolMessageLevel::UserNotification)
211 Записывает в Properties значение NewObject<USubdividePolyToolProperties>(this, TEXT("Subdivide Mesh Tool Settings"))
212 Вызывает Properties->RestoreProperties(this)
214 Объявляет — bool bWantVertexNormals = false;
215 Записывает в OriginalMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(bWantVertexNormals, false, false, false)
216 Записывает в *OriginalMesh значение UE::ToolTarget::GetDynamicMeshCopy(Target)
218 Записывает в Topology значение MakeShared<FGroupTopology>(OriginalMesh.Get(), false)
219 Объявляет — auto ShouldAddExtraCornerAtVert = [this](const FGroupTopology& GroupTopology, int32 Vid, const FIndex2i& AttachedGroupEdgeEids) { return Properties->bAddExtraCorners && GroupTopology.GetMesh()->IsBoundaryVertex(Vid) && FGroupTopology::IsEdgeAngleSharp(GroupTopology.GetMesh(), Vid, AttachedGroupEdgeEids, ExtraCornerDotProductThreshold); };
223 Записывает в Topology->ShouldAddExtraCornerAtVert значение ShouldAddExtraCornerAtVert
225 Объявляет — auto UpdateExtraCornerThreshold = [this]() { ExtraCornerDotProductThreshold = FMathd::Cos(Properties->ExtraCornerAngleThresholdDegrees * FMathd::DegToRad); };
226 Вызывает UpdateExtraCornerThreshold()
228 Вызывает Topology->RebuildTopology()
230 Записывает в Properties->bOverriddenSubdivisionScheme значение !CheckGroupTopology(OverriddenSchemeMessage)
232 Если (Properties->bOverriddenSubdivisionScheme)
234   Записывает в Properties->SubdivisionScheme значение ESubdivisionScheme::Loop
237 Вызывает AddToolPropertySource(Properties)
238 Вызывает SetToolPropertySourceEnabled(Properties, true)
240 Объявляет — IPrimitiveComponentBackedTarget* TargetComponent = Cast<IPrimitiveComponentBackedTarget>(Target);
241 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this)
242 Если (PreviewMesh == nullptr)
244   Завершает вызов без значения
246 Вызывает PreviewMesh->CreateInWorld(GetTargetWorld(), FTransform::Identity)
247 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewMesh, nullptr)
249 Вызывает PreviewMesh->SetTransform(TargetComponent->GetWorldTransform())
250 Вызывает PreviewMesh->UpdatePreview(OriginalMesh.Get())
252 Объявляет — UDynamicMeshComponent* PreviewDynamicMeshComponent = (UDynamicMeshComponent*)PreviewMesh->GetRootComponent();
253 Если (PreviewDynamicMeshComponent == nullptr)
255   Завершает вызов без значения
258 Если (Properties->SubdivisionLevel < 1)
260   Записывает в Properties->SubdivisionLevel значение 1
263 Вызывает CapSubdivisionLevel(GetSubdivisionSchemeToUse(), Properties->SubdivisionLevel)
266 Объявляет — FComponentMaterialSet MaterialSet;
267 Вызывает Cast<IMaterialProvider>(Target)->GetMaterialSet(MaterialSet)
268 Цикл — for (int k = 0; k < MaterialSet.Materials.Num(); ++k)
270   Вызывает PreviewMesh->SetMaterial(k, MaterialSet.Materials[k])
274 Объявляет — UMaterialInterface* SelectionMaterial = ToolSetupUtil::GetSelectionMaterial(FLinearColor(0.8f, 0.75f, 0.0f), GetToolManager());
275 Если (SelectionMaterial != nullptr)
277   Вызывает PreviewMesh->SetSecondaryRenderMaterial(SelectionMaterial)
281 Объявляет — auto RebuildMeshPostProcessor = [this, ShouldAddExtraCornerAtVert]() { UDynamicMeshComponent* PreviewDynamicMeshComponent = (UDynamicMeshComponent*)PreviewMesh->GetRootComponent(); PreviewDynamicMeshComponent->SetRenderMeshPostProcessor(MakeUnique<SubdivPostProcessor>( Properties->SubdivisionLevel, GetSubdivisionSchemeToUse(), Properties->BoundaryScheme, Properties->NormalComputationMethod, Properties->UVComputationMethod, Properties->bNewPolyGroups, ShouldAddExtraCornerAtVert)); PreviewDynamicMeshComponent->NotifyMeshUpdated(); };
294 Вызывает RebuildMeshPostProcessor()
297 Вызывает Properties->WatchProperty(Properties->SubdivisionLevel, [this, RebuildMeshPostProcessor](int NewSubdLevel) { CapSubdivisionLevel(GetSubdivisionSchemeToUse(), NewSubdLevel); UpdateDisplayedMessage(); RebuildMeshPostProcessor(); })
304 Вызывает Properties->WatchProperty(Properties->SubdivisionScheme, [this, RebuildMeshPostProcessor](ESubdivisionScheme NewScheme) { CapSubdivisionLevel(GetSubdivisionSchemeToUse(), Properties->SubdivisionLevel); UpdateDisplayedMessage(); RebuildMeshPostProcessor(); bPreviewGeometryNeedsUpdate = true; })
312 Вызывает Properties->WatchProperty(Properties->NormalComputationMethod, [this, RebuildMeshPostProcessor](ESubdivisionOutputNormals) { RebuildMeshPostProcessor(); })
316 Вызывает Properties->WatchProperty(Properties->UVComputationMethod, [this, RebuildMeshPostProcessor](ESubdivisionOutputUVs) { RebuildMeshPostProcessor(); })
320 Вызывает Properties->WatchProperty(Properties->bNewPolyGroups, [this, RebuildMeshPostProcessor](bool) { RebuildMeshPostProcessor(); })
324 Вызывает Properties->WatchProperty(Properties->BoundaryScheme, [this, RebuildMeshPostProcessor](ESubdivisionBoundaryScheme) { RebuildMeshPostProcessor(); })
329 Объявляет — auto OnCornerChange = [this, UpdateExtraCornerThreshold, RebuildMeshPostProcessor]() { UpdateExtraCornerThreshold(); Topology->RebuildTopology(); Properties->bOverriddenSubdivisionScheme = !CheckGroupTopology(OverriddenSchemeMessage); UpdateDisplayedMessage(); NotifyOfPropertyChangeByTool(Properties); bPreviewGeometryNeedsUpdate = true; RebuildMeshPostProcessor(); };
340 Вызывает Properties->WatchProperty(Properties->bAddExtraCorners, [this, OnCornerChange](bool) { OnCornerChange(); })
343 Вызывает Properties->WatchProperty(Properties->ExtraCornerAngleThresholdDegrees, [this, OnCornerChange](double) { OnCornerChange(); })
347 Объявляет — auto RenderGroupsChanged = [this](bool bNewRenderGroups) { if (bNewRenderGroups) { PreviewMesh->SetOverrideRenderMaterial(ToolSetupUtil::GetVertexColorMaterial(GetToolManager())); PreviewMesh->SetTriangleColorFunction([](const FDynamicMesh3* Mesh, int TriangleID) { return LinearColors::SelectFColor(Mesh->GetTriangleGroup(TriangleID)); }, UPreviewMesh::ERenderUpdateMode::FullUpdate); } else { PreviewMesh->SetOverrideRenderMaterial(nullptr); PreviewMesh->SetTriangleColorFunction(nullptr, UPreviewMesh::ERenderUpdateMode::FullUpdate); } };
364 Вызывает Properties->WatchProperty(Properties->bRenderGroups, RenderGroupsChanged)
367 Вызывает RenderGroupsChanged(Properties->bRenderGroups)
369 Вызывает Properties->WatchProperty(Properties->bRenderCage, [this](bool bNewRenderCage) { bPreviewGeometryNeedsUpdate = true; })
374 Записывает в PreviewGeometry значение NewObject<UPreviewGeometry>(this)
375 Вызывает PreviewGeometry->CreateInWorld(TargetComponent->GetOwnerActor()->GetWorld(), TargetComponent->GetWorldTransform())
376 Вызывает CreateOrUpdatePreviewGeometry()
379 Вызывает PreviewDynamicMeshComponent->OnMeshChanged.AddLambda([this]() { bPreviewGeometryNeedsUpdate = true; })
381 Вызывает TargetComponent->SetOwnerVisibility(false)
382 Вызывает PreviewMesh->SetVisible(true)
384 Вызывает Properties->SilentUpdateWatched()
385 Вызывает UpdateDisplayedMessage()
```

<a id="sym-258427"></a>

## USubdividePolyTool::Setup::__anone10257a30102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 220 · function

```
USubdividePolyTool::Setup::__anone10257a30102(const FGroupTopology& GroupTopology, int32 Vid, const FIndex2i& AttachedGroupEdgeEids)
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — [this]
221 Возвращает Properties->bAddExtraCorners && GroupTopology.GetMesh()->IsBoundaryVertex(Vid) && FGroupTopology::IsEdgeAngleSharp(GroupTopology.GetMesh(), Vid, AttachedGroupEdgeEids, ExtraCornerDotProductThreshold)
```

<a id="sym-258428"></a>

## USubdividePolyTool::Setup::__anone10257a30202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 225 · function

```
USubdividePolyTool::Setup::__anone10257a30202()
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — [this]
225 Записывает в ExtraCornerDotProductThreshold значение FMathd::Cos(Properties->ExtraCornerAngleThresholdDegrees * FMathd::DegToRad)
```

<a id="sym-258429"></a>

## USubdividePolyTool::Setup::__anone10257a30302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 282 · function

```
USubdividePolyTool::Setup::__anone10257a30302()
```

Лямбда AST · строки 282–293

```
281 Захват лямбды — [this, ShouldAddExtraCornerAtVert]
283 Объявляет — UDynamicMeshComponent* PreviewDynamicMeshComponent = (UDynamicMeshComponent*)PreviewMesh->GetRootComponent();
284 Вызывает PreviewDynamicMeshComponent->SetRenderMeshPostProcessor(MakeUnique<SubdivPostProcessor>( Properties->SubdivisionLevel, GetSubdivisionSchemeToUse(), Properties->BoundaryScheme, Properties->NormalComputationMethod, Properties->UVComputationMethod, Properties->bNewPolyGroups, ShouldAddExtraCornerAtVert))
292 Вызывает PreviewDynamicMeshComponent->NotifyMeshUpdated()
```

<a id="sym-258430"></a>

## USubdividePolyTool::Setup::__anone10257a30402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 298 · function

```
USubdividePolyTool::Setup::__anone10257a30402(int NewSubdLevel)
```

Лямбда AST · строки 298–302

```
297 Захват лямбды — [this, RebuildMeshPostProcessor]
299 Вызывает CapSubdivisionLevel(GetSubdivisionSchemeToUse(), NewSubdLevel)
300 Вызывает UpdateDisplayedMessage()
301 Вызывает RebuildMeshPostProcessor()
```

<a id="sym-258431"></a>

## USubdividePolyTool::Setup::__anone10257a30502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 305 · function

```
USubdividePolyTool::Setup::__anone10257a30502(ESubdivisionScheme NewScheme)
```

Лямбда AST · строки 305–310

```
304 Захват лямбды — [this, RebuildMeshPostProcessor]
306 Вызывает CapSubdivisionLevel(GetSubdivisionSchemeToUse(), Properties->SubdivisionLevel)
307 Вызывает UpdateDisplayedMessage()
308 Вызывает RebuildMeshPostProcessor()
309 Записывает в bPreviewGeometryNeedsUpdate значение true
```

<a id="sym-258432"></a>

## USubdividePolyTool::Setup::__anone10257a30602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 313 · function

```
USubdividePolyTool::Setup::__anone10257a30602(ESubdivisionOutputNormals)
```

Лямбда AST · строки 313–315

```
312 Захват лямбды — [this, RebuildMeshPostProcessor]
314 Вызывает RebuildMeshPostProcessor()
```

<a id="sym-258433"></a>

## USubdividePolyTool::Setup::__anone10257a30702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 317 · function

```
USubdividePolyTool::Setup::__anone10257a30702(ESubdivisionOutputUVs)
```

Лямбда AST · строки 317–319

```
316 Захват лямбды — [this, RebuildMeshPostProcessor]
318 Вызывает RebuildMeshPostProcessor()
```

<a id="sym-258434"></a>

## USubdividePolyTool::Setup::__anone10257a30802

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 321 · function

```
USubdividePolyTool::Setup::__anone10257a30802(bool)
```

Лямбда AST · строки 321–323

```
320 Захват лямбды — [this, RebuildMeshPostProcessor]
322 Вызывает RebuildMeshPostProcessor()
```

<a id="sym-258435"></a>

## USubdividePolyTool::Setup::__anone10257a30902

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 325 · function

```
USubdividePolyTool::Setup::__anone10257a30902(ESubdivisionBoundaryScheme)
```

Лямбда AST · строки 325–327

```
324 Захват лямбды — [this, RebuildMeshPostProcessor]
326 Вызывает RebuildMeshPostProcessor()
```

<a id="sym-258436"></a>

## USubdividePolyTool::Setup::__anone10257a30a02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 329 · function

```
USubdividePolyTool::Setup::__anone10257a30a02()
```

Лямбда AST · строки 329–339

```
329 Захват лямбды — [this, UpdateExtraCornerThreshold, RebuildMeshPostProcessor]
330 Вызывает UpdateExtraCornerThreshold()
331 Вызывает Topology->RebuildTopology()
333 Записывает в Properties->bOverriddenSubdivisionScheme значение !CheckGroupTopology(OverriddenSchemeMessage)
334 Вызывает UpdateDisplayedMessage()
335 Вызывает NotifyOfPropertyChangeByTool(Properties)
337 Записывает в bPreviewGeometryNeedsUpdate значение true
338 Вызывает RebuildMeshPostProcessor()
```

<a id="sym-258437"></a>

## USubdividePolyTool::Setup::__anone10257a30b02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 340 · function

```
USubdividePolyTool::Setup::__anone10257a30b02(bool)
```

Лямбда AST · строки 340–342

```
340 Захват лямбды — [this, OnCornerChange]
341 Вызывает OnCornerChange()
```

<a id="sym-258438"></a>

## USubdividePolyTool::Setup::__anone10257a30c02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 343 · function

```
USubdividePolyTool::Setup::__anone10257a30c02(double)
```

Лямбда AST · строки 343–345

```
343 Захват лямбды — [this, OnCornerChange]
344 Вызывает OnCornerChange()
```

<a id="sym-258439"></a>

## USubdividePolyTool::Setup::__anone10257a30d02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 348 · function

```
USubdividePolyTool::Setup::__anone10257a30d02(bool bNewRenderGroups)
```

Лямбда AST · строки 348–362

```
347 Захват лямбды — [this]
349 Если (bNewRenderGroups)
351   Вызывает PreviewMesh->SetOverrideRenderMaterial(ToolSetupUtil::GetVertexColorMaterial(GetToolManager()))
352   Вызывает PreviewMesh->SetTriangleColorFunction([](const FDynamicMesh3* Mesh, int TriangleID) { return LinearColors::SelectFColor(Mesh->GetTriangleGroup(TriangleID)); }, UPreviewMesh::ERenderUpdateMode::FullUpdate)
357 Иначе
359   Вызывает PreviewMesh->SetOverrideRenderMaterial(nullptr)
360   Вызывает PreviewMesh->SetTriangleColorFunction(nullptr, UPreviewMesh::ERenderUpdateMode::FullUpdate)
```

<a id="sym-258440"></a>

## USubdividePolyTool::Setup::__anone10257a30d02::__anone10257a30e02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 353 · function

```
USubdividePolyTool::Setup::__anone10257a30d02::__anone10257a30e02(const FDynamicMesh3* Mesh, int TriangleID)
```

Лямбда AST · строки 353–355

```
352 Захват лямбды — []
354 Возвращает LinearColors::SelectFColor(Mesh->GetTriangleGroup(TriangleID))
```

<a id="sym-258441"></a>

## USubdividePolyTool::Setup::__anone10257a30f02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 370 · function

```
USubdividePolyTool::Setup::__anone10257a30f02(bool bNewRenderCage)
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — [this]
371 Записывает в bPreviewGeometryNeedsUpdate значение true
```

<a id="sym-258442"></a>

## USubdividePolyTool::Setup::__anone10257a31002

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 379 · function

```
USubdividePolyTool::Setup::__anone10257a31002()
```

Лямбда AST · строки 379–379

```
379 Захват лямбды — [this]
379 Записывает в bPreviewGeometryNeedsUpdate значение true
```

<a id="sym-258443"></a>

## USubdividePolyTool::CreateOrUpdatePreviewGeometry

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 388 · function

```
void USubdividePolyTool::CreateOrUpdatePreviewGeometry()
```

AST · строки 388–448

```
390 Если (!Properties->bRenderCage)
392   Вызывает PreviewGeometry->RemoveLineSet(TEXT("TopologyEdges"))
393   Вызывает PreviewGeometry->RemoveLineSet(TEXT("AllEdges"))
394   Завершает вызов без значения
397 Если (GetSubdivisionSchemeToUse() == ESubdivisionScheme::Loop)
399   Объявляет — int NumEdges = OriginalMesh->EdgeCount();
401   Вызывает PreviewGeometry->RemoveLineSet(TEXT("TopologyEdges"))
403   Вызывает PreviewGeometry->CreateOrUpdateLineSet(TEXT("AllEdges"), NumEdges, [this](int32 Index, TArray<FRenderableLine>& LinesOut) { FIndex2i EdgeVertices = OriginalMesh->GetEdgeV(Index); if (EdgeVertices[0] == FDynamicMesh3::InvalidID || EdgeVertices[1] == FDynamicMesh3::InvalidID) { return; } FVector A = (FVector)OriginalMesh->GetVertex(EdgeVertices[0]); FVector B = (FVector)OriginalMesh->GetVertex(EdgeVertices[1]); const float TopologyLineThickness = 4.0f; const FColor TopologyLineColor(255, 0, 0); LinesOut.Add(FRenderableLine(A, B, TopologyLineColor, TopologyLineThickness)); })
420 Иначе
422   Объявляет — int NumEdges = Topology->Edges.Num();
424   Вызывает PreviewGeometry->RemoveLineSet(TEXT("AllEdges"))
426   Вызывает PreviewGeometry->CreateOrUpdateLineSet(TEXT("TopologyEdges"), NumEdges, [this](int32 Index, TArray<FRenderableLine>& LinesOut) { const FGroupTopology::FGroupEdge& Edge = Topology->Edges[Index]; FIndex2i EdgeCorners = Edge.EndpointCorners; if (EdgeCorners[0] == FDynamicMesh3::InvalidID || EdgeCorners[1] == FDynamicMesh3::InvalidID) { return; } FIndex2i EdgeVertices{ Topology->Corners[EdgeCorners[0]].VertexID, Topology->Corners[EdgeCorners[1]].VertexID }; FVector A = (FVector)OriginalMesh->GetVertex(EdgeVertices[0]); FVector B = (FVector)OriginalMesh->GetVertex(EdgeVertices[1]); const float TopologyLineThickness = 4.0f; const FColor TopologyLineColor(255, 0, 0); LinesOut.Add(FRenderableLine(A, B, TopologyLineColor, TopologyLineThickness)); })
```

<a id="sym-258444"></a>

## USubdividePolyTool::CreateOrUpdatePreviewGeometry::__anone10257a31102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 406 · function

```
USubdividePolyTool::CreateOrUpdatePreviewGeometry::__anone10257a31102(int32 Index, TArray<FRenderableLine>& LinesOut)
```

Лямбда AST · строки 406–418

```
405 Захват лямбды — [this]
407 Объявляет — FIndex2i EdgeVertices = OriginalMesh->GetEdgeV(Index);
409 Если (EdgeVertices[0] == FDynamicMesh3::InvalidID || EdgeVertices[1] == FDynamicMesh3::InvalidID)
411   Завершает вызов без значения
413 Объявляет — FVector A = (FVector)OriginalMesh->GetVertex(EdgeVertices[0]);
414 Объявляет — FVector B = (FVector)OriginalMesh->GetVertex(EdgeVertices[1]);
415 Объявляет — const float TopologyLineThickness = 4.0f;
416 Объявляет — const FColor TopologyLineColor(255, 0, 0);
417 Вызывает LinesOut.Add(FRenderableLine(A, B, TopologyLineColor, TopologyLineThickness))
```

<a id="sym-258445"></a>

## USubdividePolyTool::CreateOrUpdatePreviewGeometry::__anone10257a31202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 429 · function

```
USubdividePolyTool::CreateOrUpdatePreviewGeometry::__anone10257a31202(int32 Index, TArray<FRenderableLine>& LinesOut)
```

Лямбда AST · строки 429–446

```
428 Захват лямбды — [this]
430 Объявляет — const FGroupTopology::FGroupEdge& Edge = Topology->Edges[Index];
431 Объявляет — FIndex2i EdgeCorners = Edge.EndpointCorners;
433 Если (EdgeCorners[0] == FDynamicMesh3::InvalidID || EdgeCorners[1] == FDynamicMesh3::InvalidID)
435   Завершает вызов без значения
438 Объявляет — FIndex2i EdgeVertices{ Topology->Corners[EdgeCorners[0]].VertexID, Topology->Corners[EdgeCorners[1]].VertexID };
440 Объявляет — FVector A = (FVector)OriginalMesh->GetVertex(EdgeVertices[0]);
441 Объявляет — FVector B = (FVector)OriginalMesh->GetVertex(EdgeVertices[1]);
443 Объявляет — const float TopologyLineThickness = 4.0f;
444 Объявляет — const FColor TopologyLineColor(255, 0, 0);
445 Вызывает LinesOut.Add(FRenderableLine(A, B, TopologyLineColor, TopologyLineThickness))
```

<a id="sym-258446"></a>

## USubdividePolyTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 451 · function

```
void USubdividePolyTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 451–481

```
453 Если (Properties)
455   Вызывает Properties->SaveProperties(this)
458 Если (PreviewGeometry)
460   Вызывает PreviewGeometry->Disconnect()
463 Вызывает Cast<IPrimitiveComponentBackedTarget>(Target)->SetOwnerVisibility(true)
465 Если (PreviewMesh)
467   Если (ShutdownType == EToolShutdownType::Accept)
469     Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("USubdividePolyTool", "Subdivide Mesh"))
471     Объявляет — UDynamicMeshComponent* PreviewDynamicMeshComponent = (UDynamicMeshComponent*)PreviewMesh->GetRootComponent();
472     Объявляет — FDynamicMesh3* DynamicMeshResult = PreviewDynamicMeshComponent->GetRenderMesh();
474     Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, *DynamicMeshResult, true)
476     Вызывает GetToolManager()->EndUndoTransaction()
478   Вызывает PreviewMesh->Disconnect()
479   Записывает в PreviewMesh значение nullptr
```

<a id="sym-258447"></a>

## USubdividePolyTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 483 · function

```
bool USubdividePolyTool::CanAccept() const
```

Результат определяет оператор != для левого операнда PreviewMesh и правого операнда nullptr.

AST · строки 483–486

```
485 Возвращает PreviewMesh != nullptr
```

<a id="sym-258448"></a>

## USubdividePolyTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/SubdividePolyTool.cpp, строка 489 · function

```
void USubdividePolyTool::OnTick(float DeltaTime)
```

AST · строки 489–496

```
491 Если (bPreviewGeometryNeedsUpdate)
493   Вызывает CreateOrUpdatePreviewGeometry()
494   Записывает в bPreviewGeometryNeedsUpdate значение false
```

<a id="sym-258449"></a>

## UVoxelCSGMeshesTool::SetupProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/VoxelCSGMeshesTool.cpp, строка 31 · function

```
void UVoxelCSGMeshesTool::SetupProperties()
```

AST · строки 31–47

```
36 Вызывает UBaseCreateFromSelectedTool::SetupProperties()
38 Записывает в CSGProps значение NewObject<UVoxelCSGMeshesToolProperties>(this)
39 Вызывает CSGProps->RestoreProperties(this)
40 Вызывает AddToolPropertySource(CSGProps)
42 Вызывает SetToolDisplayName(LOCTEXT("UVoxelCSGMeshesToolName", "Voxel Boolean"))
43 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Compute a CSG Boolean of the input meshes using voxelization techniques.UVs, sharp edges, and small / thin features will be lost.Increase Voxel Count to enhance accuracy."), EToolMessageLevel::UserNotification)
```

<a id="sym-258450"></a>

## UVoxelCSGMeshesTool::SaveProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/VoxelCSGMeshesTool.cpp, строка 50 · function

```
void UVoxelCSGMeshesTool::SaveProperties()
```

AST · строки 50–55

```
53 Вызывает UBaseCreateFromSelectedTool::SaveProperties()
54 Вызывает CSGProps->SaveProperties(this)
```

<a id="sym-258451"></a>

## UVoxelCSGMeshesTool::ConvertInputsAndSetPreviewMaterials

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/VoxelCSGMeshesTool.cpp, строка 58 · function

```
void UVoxelCSGMeshesTool::ConvertInputsAndSetPreviewMaterials(bool bSetPreviewMesh)
```

AST · строки 58–68

```
60 Вызывает Super::ConvertInputsAndSetPreviewMaterials(bSetPreviewMesh)
62 Если (HasOpenBoundariesInMeshInputs())
64   Вызывает GetToolManager()->DisplayMessage( LOCTEXT("WarnOpenEdges", "Open edges found: some artifacts will result."), EToolMessageLevel::UserWarning)
```

<a id="sym-258452"></a>

## UVoxelCSGMeshesTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/VoxelCSGMeshesTool.cpp, строка 70 · function

```
TUniquePtr<FDynamicMeshOperator> UVoxelCSGMeshesTool::MakeNewOperator()
```

AST · строки 70–86

```
72 Объявляет — TUniquePtr<FVoxelBooleanMeshesOp> CSGOp = MakeUnique<FVoxelBooleanMeshesOp>();
73 Записывает в CSGOp->Operation значение (FVoxelBooleanMeshesOp::EBooleanOperation)(int)CSGProps->Operation
74 Записывает в CSGOp->VoxelCount значение CSGProps->VoxelCount
75 Записывает в CSGOp->AdaptivityD значение CSGProps->MeshAdaptivity
76 Записывает в CSGOp->IsoSurfaceD значение CSGProps->OffsetDistance
77 Записывает в CSGOp->bAutoSimplify значение CSGProps->bAutoSimplify
78 Вызывает CSGOp->Transforms.SetNum(Targets.Num())
79 Вызывает CSGOp->Meshes.SetNum(Targets.Num())
80 Цикл — for (int Idx = 0; Idx < Targets.Num(); Idx++)
82   Записывает в CSGOp->Meshes[Idx] значение OriginalDynamicMeshes[Idx]
83   Записывает в CSGOp->Transforms[Idx] значение TransformProxies[Idx]->GetTransform()
85 Возвращает CSGOp
```

<a id="sym-258453"></a>

## UVoxelCSGMeshesTool::GetCreatedAssetName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/VoxelCSGMeshesTool.cpp, строка 90 · function

```
FString UVoxelCSGMeshesTool::GetCreatedAssetName() const
```

Возвращает результат TEXT с аргументами "VoxelBoolean". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает TEXT("VoxelBoolean")
```

<a id="sym-258454"></a>

## UVoxelCSGMeshesTool::GetActionName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Private/VoxelCSGMeshesTool.cpp, строка 95 · function

```
FText UVoxelCSGMeshesTool::GetActionName() const
```

Возвращает результат LOCTEXT с аргументами "VoxelCSGMeshes", "Voxel Boolean". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает LOCTEXT("VoxelCSGMeshes", "Voxel Boolean")
```

<a id="sym-258455"></a>

## UAddPivotActorToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/AddPivotActorTool.h, строка 41 · prototype

```
UE_API bool UAddPivotActorToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257789)

<a id="sym-258456"></a>

## UAddPivotActorToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/AddPivotActorTool.h, строка 42 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UAddPivotActorToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257791)

<a id="sym-258457"></a>

## UAddPivotActorToolBuilder::InitializeNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/AddPivotActorTool.h, строка 44 · prototype

```
UE_API void UAddPivotActorToolBuilder::InitializeNewTool(UMultiSelectionMeshEditingTool * NewTool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257792)

<a id="sym-258458"></a>

## UAddPivotActorToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/AddPivotActorTool.h, строка 47 · prototype

```
UE_API const FToolTargetTypeRequirements & UAddPivotActorToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257788)

<a id="sym-258459"></a>

## UAddPivotActorTool::SetPivotRepositionMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/AddPivotActorTool.h, строка 61 · function

```
void UAddPivotActorTool::SetPivotRepositionMode(AActor * PivotActor)
```

Выполняет присваивание ExistingPivotActor из PivotActor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в ExistingPivotActor значение PivotActor
```

<a id="sym-258460"></a>

## UAddPivotActorTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/AddPivotActorTool.h, строка 63 · prototype

```
UE_API void UAddPivotActorTool::Setup()
```

[Разбор связанной реализации](symbols-0258.md#sym-257794)

<a id="sym-258461"></a>

## UAddPivotActorTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/AddPivotActorTool.h, строка 64 · prototype

```
UE_API void UAddPivotActorTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0258.md#sym-257802)

<a id="sym-258462"></a>

## UAddPivotActorTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/AddPivotActorTool.h, строка 66 · prototype

```
UE_API void UAddPivotActorTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0258.md#sym-257803)

<a id="sym-258463"></a>

## UAddPivotActorTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/AddPivotActorTool.h, строка 68 · function

```
bool UAddPivotActorTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–68

```
68 Возвращает true
```

<a id="sym-258464"></a>

## UAddPivotActorTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/AddPivotActorTool.h, строка 69 · function

```
bool UAddPivotActorTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-258465"></a>

## UAddPivotActorTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/AddPivotActorTool.h, строка 71 · prototype

```
UE_API void UAddPivotActorTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0258.md#sym-257799)

<a id="sym-258466"></a>

## UAddPivotActorTool::UpdateGizmoFromProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/AddPivotActorTool.h, строка 94 · prototype

```
UE_API void UAddPivotActorTool::UpdateGizmoFromProperties()
```

[Разбор связанной реализации](symbols-0258.md#sym-257800)

<a id="sym-258467"></a>

## UAddPivotActorTool::GizmoTransformChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/AddPivotActorTool.h, строка 95 · prototype

```
UE_API void UAddPivotActorTool::GizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0258.md#sym-257801)

<a id="sym-258468"></a>

## UBakeRenderCaptureResults::operator []

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 78 · prototype

```
UE_API const TObjectPtr<UTexture2D> & UBakeRenderCaptureResults::operator [](UE::Geometry::ERenderCaptureType CaptureType) const
```

Комментарий исходника

```
Return the texture corresponding to the given CaptureType
```

<a id="sym-258469"></a>

## UBakeRenderCaptureResults::IsEmpty

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 80 · prototype

```
UE_API bool UBakeRenderCaptureResults::IsEmpty() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257806)

<a id="sym-258470"></a>

## UBakeRenderCaptureToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 96 · prototype

```
UE_API bool UBakeRenderCaptureToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257814)

<a id="sym-258471"></a>

## UBakeRenderCaptureToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 97 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UBakeRenderCaptureToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257815)

<a id="sym-258472"></a>

## UBakeRenderCaptureToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 100 · prototype

```
UE_API const FToolTargetTypeRequirements & UBakeRenderCaptureToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257813)

<a id="sym-258473"></a>

## URenderCaptureProperties::operator ==

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 173 · prototype

```
UE_API bool URenderCaptureProperties::operator ==(const URenderCaptureProperties & Other) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257809)

<a id="sym-258474"></a>

## URenderCaptureProperties::operator !=

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 174 · prototype

```
UE_API bool URenderCaptureProperties::operator !=(const URenderCaptureProperties & Other) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257810)

<a id="sym-258475"></a>

## UBakeRenderCaptureToolProperties::GetMapPreviewNamesFunc

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 217 · function

```
const TArray<FString> & UBakeRenderCaptureToolProperties::GetMapPreviewNamesFunc()
```

Границы Ctags · строки 217–220

```
219 Возвращает MapPreviewNamesList
```

<a id="sym-258476"></a>

## UBakeRenderCaptureInputToolProperties::GetTargetUVLayerIndex

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 242 · function

```
int32 UBakeRenderCaptureInputToolProperties::GetTargetUVLayerIndex() const
```

Возвращает результат TargetUVLayerNamesList.IndexOfByKey с аргументами TargetUVLayer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает TargetUVLayerNamesList.IndexOfByKey(TargetUVLayer)
```

<a id="sym-258477"></a>

## UBakeRenderCaptureInputToolProperties::GetTargetUVLayerNamesFunc

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 248 · function

```
const TArray<FString> & UBakeRenderCaptureInputToolProperties::GetTargetUVLayerNamesFunc() const
```

Границы Ctags · строки 248–251

```
250 Возвращает TargetUVLayerNamesList
```

<a id="sym-258478"></a>

## UBakeRenderCaptureTool::UBakeRenderCaptureTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 298 · prototype

```
UBakeRenderCaptureTool::UBakeRenderCaptureTool()
```

Явное объявление · строки 298–298

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-258479"></a>

## UBakeRenderCaptureTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 301 · prototype

```
UE_API void UBakeRenderCaptureTool::Setup()
```

[Разбор связанной реализации](symbols-0258.md#sym-257816)

Комментарий исходника

```
Begin UMultiSelectionMeshEditing < UMultiSelectionTool < UInteractiveTool interface
```

<a id="sym-258480"></a>

## UBakeRenderCaptureTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 302 · prototype

```
UE_API void UBakeRenderCaptureTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0258.md#sym-257838)

<a id="sym-258481"></a>

## UBakeRenderCaptureTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 303 · prototype

```
UE_API void UBakeRenderCaptureTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0258.md#sym-257839)

<a id="sym-258482"></a>

## UBakeRenderCaptureTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 304 · prototype

```
UE_API void UBakeRenderCaptureTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0258.md#sym-257840)

<a id="sym-258483"></a>

## UBakeRenderCaptureTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 305 · function

```
bool UBakeRenderCaptureTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 305–305

```
305 Возвращает true
```

<a id="sym-258484"></a>

## UBakeRenderCaptureTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 306 · function

```
bool UBakeRenderCaptureTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 306–306

```
306 Возвращает true
```

<a id="sym-258485"></a>

## UBakeRenderCaptureTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 307 · prototype

```
UE_API bool UBakeRenderCaptureTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257844)

<a id="sym-258486"></a>

## UBakeRenderCaptureTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 311 · prototype

```
UE_API TUniquePtr<UE::Geometry::TGenericDataOperator<UE::Geometry::FMeshMapBaker>> UBakeRenderCaptureTool::MakeNewOperator()
```

Комментарий исходника

```
Begin IGenericDataOperatorFactory interface
```

<a id="sym-258487"></a>

## UBakeRenderCaptureTool::UpdateResult

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 339 · prototype

```
UE_API void UBakeRenderCaptureTool::UpdateResult()
```

[Разбор связанной реализации](symbols-0258.md#sym-257850)

<a id="sym-258488"></a>

## UBakeRenderCaptureTool::UpdateVisualization

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 340 · prototype

```
UE_API void UBakeRenderCaptureTool::UpdateVisualization()
```

[Разбор связанной реализации](symbols-0258.md#sym-257852)

<a id="sym-258489"></a>

## UBakeRenderCaptureTool::InvalidateResults

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 341 · prototype

```
UE_API void UBakeRenderCaptureTool::InvalidateResults(UE::Geometry::FRenderCaptureTypeFlags ToInvalidate)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1142](symbols-0258.md#sym-257850)

<a id="sym-258490"></a>

## UBakeRenderCaptureTool::OnMapsUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 342 · prototype

```
UE_API void UBakeRenderCaptureTool::OnMapsUpdated(const TUniquePtr<UE::Geometry::FMeshMapBaker> & NewResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-258491"></a>

## UBakeRenderCaptureTool::ValidTargetMeshTangents

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 350 · prototype

```
UE_API bool UBakeRenderCaptureTool::ValidTargetMeshTangents()
```

[Разбор связанной реализации](symbols-0258.md#sym-257848)

Комментарий исходника

```
Compute validity of the Target Mesh tangents. Only checks validity
once and then caches the result for successive calls.

@return true if the TargetMesh tangents are valid
```

<a id="sym-258492"></a>

## UBakeRenderCaptureTool::CreateAssets

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 358 · prototype

```
UE_API void UBakeRenderCaptureTool::CreateAssets(UWorld * SourceWorld)
```

[Разбор связанной реализации](symbols-0258.md#sym-257841)

Комментарий исходника

```
Create texture and material assets from our result map of Texture2D
@param SourceWorld the source world to define where the assets will be stored.
```

<a id="sym-258493"></a>

## UBakeRenderCaptureTool::InitializePreviewMaterials

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 405 · prototype

```
UE_API void UBakeRenderCaptureTool::InitializePreviewMaterials()
```

[Разбор связанной реализации](symbols-0258.md#sym-257849)

<a id="sym-258494"></a>

## UBakeRenderCaptureTool::GetAnalyticsEventName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 444 · function

```
FString UBakeRenderCaptureTool::GetAnalyticsEventName() const
```

Возвращает результат TEXT с аргументами "BakeRC". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–444

```
444 Возвращает TEXT("BakeRC")
```

<a id="sym-258495"></a>

## UBakeRenderCaptureTool::GatherAnalytics

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 445 · prototype

```
UE_API void UBakeRenderCaptureTool::GatherAnalytics(FBakeAnalytics::FMeshSettings & Data)
```

[Разбор связанной реализации](symbols-0258.md#sym-257857)

<a id="sym-258496"></a>

## UBakeRenderCaptureTool::GatherAnalytics

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 446 · prototype

```
UE_API void UBakeRenderCaptureTool::GatherAnalytics(const UE::Geometry::FMeshMapBaker & Result)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 389](symbols-0258.md#sym-257816) · [строка 843](symbols-0258.md#sym-257847)

<a id="sym-258497"></a>

## UBakeRenderCaptureTool::RecordAnalytics

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BakeRenderCaptureTool.h, строка 447 · prototype

```
UE_API void UBakeRenderCaptureTool::RecordAnalytics() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257855)

<a id="sym-258498"></a>

## UBspConversionToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 29 · prototype

```
UE_API bool UBspConversionToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257861)

<a id="sym-258499"></a>

## UBspConversionToolBuilder::BuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 30 · prototype

```
UE_API UInteractiveTool * UBspConversionToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257862)

<a id="sym-258500"></a>

## UBspConversionToolActionPropertySet::Initialize

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 104 · function

```
void UBspConversionToolActionPropertySet::Initialize(UBspConversionTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–104

```
104 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-258501"></a>

## UBspConversionToolActionPropertySet::PostAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 105 · prototype

```
UE_API void UBspConversionToolActionPropertySet::PostAction(EBspConversionToolAction Action)
```

[Разбор связанной реализации](symbols-0258.md#sym-257863)

<a id="sym-258502"></a>

## UBspConversionToolActionPropertySet::SelectAllValidBrushes

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 109 · function

```
void UBspConversionToolActionPropertySet::SelectAllValidBrushes()
```

Передаёт управление PostAction с аргументами EBspConversionToolAction::SelectAllValidBrushes. Сам вызов записан как отдельная инструкция.

AST · строки 109–109

```
109 Вызывает PostAction(EBspConversionToolAction::SelectAllValidBrushes)
```

<a id="sym-258503"></a>

## UBspConversionToolActionPropertySet::DeselectVolumes

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 113 · function

```
void UBspConversionToolActionPropertySet::DeselectVolumes()
```

Передаёт управление PostAction с аргументами EBspConversionToolAction::DeselectVolumes. Сам вызов записан как отдельная инструкция.

AST · строки 113–113

```
113 Вызывает PostAction(EBspConversionToolAction::DeselectVolumes)
```

<a id="sym-258504"></a>

## UBspConversionToolActionPropertySet::DeselectNonValid

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 117 · function

```
void UBspConversionToolActionPropertySet::DeselectNonValid()
```

Передаёт управление PostAction с аргументами EBspConversionToolAction::DeselectNonValid. Сам вызов записан как отдельная инструкция.

AST · строки 117–117

```
117 Вызывает PostAction(EBspConversionToolAction::DeselectNonValid)
```

<a id="sym-258505"></a>

## UBspConversionTool::UBspConversionTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 135 · prototype

```
UE_API UBspConversionTool::UBspConversionTool()
```

[Разбор связанной реализации](symbols-0258.md#sym-257864)

<a id="sym-258506"></a>

## UBspConversionTool::RegisterActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 137 · prototype

```
UE_API void UBspConversionTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0258.md#sym-257865)

<a id="sym-258507"></a>

## UBspConversionTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 139 · prototype

```
UE_API void UBspConversionTool::Setup()
```

[Разбор связанной реализации](symbols-0258.md#sym-257868)

<a id="sym-258508"></a>

## UBspConversionTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 140 · prototype

```
UE_API void UBspConversionTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0258.md#sym-257871)

<a id="sym-258509"></a>

## UBspConversionTool::SetWorld

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 142 · function

```
void UBspConversionTool::SetWorld(UWorld * World)
```

Выполняет присваивание this->TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–142

```
142 Записывает в this->TargetWorld значение World
```

<a id="sym-258510"></a>

## UBspConversionTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 144 · prototype

```
UE_API void UBspConversionTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0258.md#sym-257880)

<a id="sym-258511"></a>

## UBspConversionTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 145 · prototype

```
UE_API void UBspConversionTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0258.md#sym-257866)

<a id="sym-258512"></a>

## UBspConversionTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 147 · function

```
bool UBspConversionTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 147–147

```
147 Возвращает true
```

<a id="sym-258513"></a>

## UBspConversionTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 148 · function

```
bool UBspConversionTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 148–148

```
148 Возвращает true
```

<a id="sym-258514"></a>

## UBspConversionTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 149 · prototype

```
UE_API bool UBspConversionTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257867)

<a id="sym-258515"></a>

## UBspConversionTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 151 · prototype

```
UE_API void UBspConversionTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0258.md#sym-257885)

<a id="sym-258516"></a>

## UBspConversionTool::RequestAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 153 · prototype

```
UE_API void UBspConversionTool::RequestAction(EBspConversionToolAction ActionType)
```

[Разбор связанной реализации](symbols-0258.md#sym-257879)

<a id="sym-258517"></a>

## UBspConversionTool::IsValidConversionTarget

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 177 · prototype

```
UE_API bool UBspConversionTool::IsValidConversionTarget(const ABrush * Brush) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257870)

<a id="sym-258518"></a>

## UBspConversionTool::AtLeastOneValidConversionTarget

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 178 · prototype

```
UE_API bool UBspConversionTool::AtLeastOneValidConversionTarget() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257869)

<a id="sym-258519"></a>

## UBspConversionTool::CompareAndUpdateConversionTargets

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 179 · prototype

```
UE_API bool UBspConversionTool::CompareAndUpdateConversionTargets()
```

[Разбор связанной реализации](symbols-0258.md#sym-257872)

<a id="sym-258520"></a>

## UBspConversionTool::OnEditorSelectionChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 181 · prototype

```
UE_API void UBspConversionTool::OnEditorSelectionChanged(UObject * NewSelection)
```

[Разбор связанной реализации](symbols-0258.md#sym-257882)

<a id="sym-258521"></a>

## UBspConversionTool::OnEditorLevelActorListChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 182 · prototype

```
UE_API void UBspConversionTool::OnEditorLevelActorListChanged()
```

[Разбор связанной реализации](symbols-0258.md#sym-257883)

<a id="sym-258522"></a>

## UBspConversionTool::OnEditorActorMoved

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 183 · prototype

```
UE_API void UBspConversionTool::OnEditorActorMoved(AActor * InActor)
```

[Разбор связанной реализации](symbols-0258.md#sym-257884)

<a id="sym-258523"></a>

## UBspConversionTool::ApplyAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 185 · prototype

```
UE_API void UBspConversionTool::ApplyAction(EBspConversionToolAction ActionType)
```

[Разбор связанной реализации](symbols-0258.md#sym-257881)

<a id="sym-258524"></a>

## UBspConversionTool::ComputeAndUpdatePreviewMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 186 · prototype

```
UE_API bool UBspConversionTool::ComputeAndUpdatePreviewMesh(FText * ErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0258.md#sym-257873)

<a id="sym-258525"></a>

## UBspConversionTool::ConvertThenCombine

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 187 · prototype

```
UE_API bool UBspConversionTool::ConvertThenCombine(FText * ErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0258.md#sym-257875)

<a id="sym-258526"></a>

## UBspConversionTool::CombineThenConvert

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/BspConversionTool.h, строка 188 · prototype

```
UE_API bool UBspConversionTool::CombineThenConvert(FText * ErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0258.md#sym-257874)

<a id="sym-258527"></a>

## UDrawSplineTool::SetSelectedActor

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 212 · prototype

```
UE_API void UDrawSplineTool::SetSelectedActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-0258.md#sym-257938)

<a id="sym-258528"></a>

## UDrawSplineTool::SetWorld

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 214 · prototype

```
UE_API void UDrawSplineTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0258.md#sym-257939)

<a id="sym-258529"></a>

## UDrawSplineTool::GetTargetWorld

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 215 · function

```
UWorld * UDrawSplineTool::GetTargetWorld()
```

Возвращает результат TargetWorld.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает TargetWorld.Get()
```

<a id="sym-258530"></a>

## UDrawSplineTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 218 · prototype

```
UE_API void UDrawSplineTool::Setup()
```

[Разбор связанной реализации](symbols-0258.md#sym-257905)

Комментарий исходника

```
UInteractiveTool
```

<a id="sym-258531"></a>

## UDrawSplineTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 219 · prototype

```
UE_API void UDrawSplineTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0258.md#sym-257920)

<a id="sym-258532"></a>

## UDrawSplineTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 220 · prototype

```
UE_API void UDrawSplineTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0258.md#sym-257934)

<a id="sym-258533"></a>

## UDrawSplineTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 221 · function

```
bool UDrawSplineTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 221–221

```
221 Возвращает true
```

<a id="sym-258534"></a>

## UDrawSplineTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 222 · function

```
bool UDrawSplineTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 222–222

```
222 Возвращает true
```

<a id="sym-258535"></a>

## UDrawSplineTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 223 · prototype

```
UE_API bool UDrawSplineTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257937)

<a id="sym-258536"></a>

## UDrawSplineTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 224 · prototype

```
UE_API void UDrawSplineTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0258.md#sym-257935)

<a id="sym-258537"></a>

## UDrawSplineTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 225 · prototype

```
UE_API void UDrawSplineTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0258.md#sym-257936)

<a id="sym-258538"></a>

## UDrawSplineTool::IsHitByClick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 228 · prototype

```
UE_API FInputRayHit UDrawSplineTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0258.md#sym-257927)

Комментарий исходника

```
IClickBehaviorTarget
```

<a id="sym-258539"></a>

## UDrawSplineTool::OnClicked

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 229 · prototype

```
UE_API void UDrawSplineTool::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0258.md#sym-257928)

<a id="sym-258540"></a>

## UDrawSplineTool::CanBeginClickDragSequence

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 232 · prototype

```
UE_API FInputRayHit UDrawSplineTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0258.md#sym-257929)

Комментарий исходника

```
IClickDragBehaviorTarget
```

<a id="sym-258541"></a>

## UDrawSplineTool::OnClickPress

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 233 · prototype

```
UE_API void UDrawSplineTool::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0258.md#sym-257930)

<a id="sym-258542"></a>

## UDrawSplineTool::OnClickDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 234 · prototype

```
UE_API void UDrawSplineTool::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0258.md#sym-257931)

<a id="sym-258543"></a>

## UDrawSplineTool::OnClickRelease

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 235 · prototype

```
UE_API void UDrawSplineTool::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-0258.md#sym-257932)

<a id="sym-258544"></a>

## UDrawSplineTool::OnTerminateDragSequence

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 236 · prototype

```
UE_API void UDrawSplineTool::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-0258.md#sym-257933)

<a id="sym-258545"></a>

## UDrawSplineTool::RefitToSurface

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 269 · prototype

```
void UDrawSplineTool::RefitToSurface()
```

[Разбор связанной реализации](symbols-0258.md#sym-257923)

<a id="sym-258546"></a>

## UDrawSplineTool::Raycast

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 271 · prototype

```
UE_API bool UDrawSplineTool::Raycast(const FRay & WorldRay,FVector3d & HitLocationOut,FVector3d & HitNormalOut,double & HitTOut)
```

[Разбор связанной реализации](symbols-0258.md#sym-257926)

<a id="sym-258547"></a>

## UDrawSplineTool::AddSplinePoint

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 272 · prototype

```
UE_API void UDrawSplineTool::AddSplinePoint(const FVector3d & HitLocation,const FVector3d & UpVector)
```

[Разбор связанной реализации](symbols-0258.md#sym-257924)

<a id="sym-258548"></a>

## UDrawSplineTool::GetUpVectorToUse

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 273 · prototype

```
UE_API FVector3d UDrawSplineTool::GetUpVectorToUse(const FVector3d & HitLocation,const FVector3d & HitNormal,int32 NumSplinePointsBeforehand)
```

[Разбор связанной реализации](symbols-0258.md#sym-257925)

<a id="sym-258549"></a>

## UDrawSplineTool::TransitionOutputMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 275 · prototype

```
UE_API void UDrawSplineTool::TransitionOutputMode()
```

[Разбор связанной реализации](symbols-0258.md#sym-257917)

<a id="sym-258550"></a>

## UDrawSplineTool::GenerateAsset

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 276 · prototype

```
UE_API void UDrawSplineTool::GenerateAsset()
```

[Разбор связанной реализации](symbols-0258.md#sym-257921)

<a id="sym-258551"></a>

## UDrawSplineTool::FSplineChange::Apply

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 308 · prototype

```
void UDrawSplineTool::FSplineChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0258.md#sym-257944)

Комментарий исходника

```
These pass the working spline to the overloads below
```

<a id="sym-258552"></a>

## UDrawSplineTool::FSplineChange::Revert

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 309 · prototype

```
void UDrawSplineTool::FSplineChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0258.md#sym-257945)

<a id="sym-258553"></a>

## UDrawSplineTool::FSplineChange::Apply

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 312 · prototype

```
void UDrawSplineTool::FSplineChange::Apply(USplineComponent & Spline)
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-258554"></a>

## UDrawSplineTool::FSplineChange::Revert

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 313 · prototype

```
void UDrawSplineTool::FSplineChange::Revert(USplineComponent & Spline)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-258555"></a>

## UDrawSplineToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 325 · prototype

```
UE_API bool UDrawSplineToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257940)

<a id="sym-258556"></a>

## UDrawSplineToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 327 · prototype

```
UE_API USingleSelectionMeshEditingTool * UDrawSplineToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257941)

<a id="sym-258557"></a>

## UDrawSplineToolBuilder::InitializeNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/DrawSplineTool.h, строка 329 · prototype

```
UE_API void UDrawSplineToolBuilder::InitializeNewTool(USingleSelectionMeshEditingTool * Tool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257942)

<a id="sym-258558"></a>

## UEditMeshMaterialsToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 20 · prototype

```
UE_API UMeshSurfacePointTool * UEditMeshMaterialsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257949)

<a id="sym-258559"></a>

## UEditMeshMaterialsToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 21 · prototype

```
UE_API bool UEditMeshMaterialsToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257950)

<a id="sym-258560"></a>

## UEditMeshMaterialsToolProperties::GetMaterialNamesFunc

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 39 · function

```
const TArray<FString> & UEditMeshMaterialsToolProperties::GetMaterialNamesFunc()
```

Границы Ctags · строки 39–39

```
39 Возвращает MaterialNamesList
```

<a id="sym-258561"></a>

## UEditMeshMaterialsToolProperties::UpdateFromMaterialsList

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 44 · prototype

```
UE_API void UEditMeshMaterialsToolProperties::UpdateFromMaterialsList()
```

[Разбор связанной реализации](symbols-0258.md#sym-257947)

<a id="sym-258562"></a>

## UEditMeshMaterialsToolProperties::GetSelectedMaterialIndex

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 45 · prototype

```
UE_API int32 UEditMeshMaterialsToolProperties::GetSelectedMaterialIndex() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257948)

<a id="sym-258563"></a>

## UEditMeshMaterialsEditActions::AssignActiveMaterial

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 71 · function

```
void UEditMeshMaterialsEditActions::AssignActiveMaterial()
```

Передаёт управление PostMaterialAction с аргументами EEditMeshMaterialsToolActions::AssignMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает PostMaterialAction(EEditMeshMaterialsToolActions::AssignMaterial)
```

<a id="sym-258564"></a>

## UEditMeshMaterialsEditActions::PostMaterialAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 76 · prototype

```
UE_API void UEditMeshMaterialsEditActions::PostMaterialAction(EEditMeshMaterialsToolActions Action)
```

[Разбор связанной реализации](symbols-0258.md#sym-257946)

<a id="sym-258565"></a>

## UEditMeshMaterialsTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 93 · prototype

```
UE_API void UEditMeshMaterialsTool::Setup()
```

[Разбор связанной реализации](symbols-0258.md#sym-257952)

<a id="sym-258566"></a>

## UEditMeshMaterialsTool::RegisterActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 94 · prototype

```
UE_API void UEditMeshMaterialsTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0258.md#sym-257964)

<a id="sym-258567"></a>

## UEditMeshMaterialsTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 95 · prototype

```
UE_API void UEditMeshMaterialsTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0258.md#sym-257963)

<a id="sym-258568"></a>

## UEditMeshMaterialsTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 97 · prototype

```
UE_API bool UEditMeshMaterialsTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257978)

<a id="sym-258569"></a>

## UEditMeshMaterialsTool::RequestMaterialAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 99 · prototype

```
UE_API void UEditMeshMaterialsTool::RequestMaterialAction(EEditMeshMaterialsToolActions ActionType)
```

[Разбор связанной реализации](symbols-0258.md#sym-257962)

<a id="sym-258570"></a>

## UEditMeshMaterialsTool::CreateEditActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 105 · prototype

```
UE_API UMeshSelectionToolActionPropertySet * UEditMeshMaterialsTool::CreateEditActions()
```

[Разбор связанной реализации](symbols-0258.md#sym-257960)

<a id="sym-258571"></a>

## UEditMeshMaterialsTool::AddSubclassPropertySets

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 106 · prototype

```
UE_API void UEditMeshMaterialsTool::AddSubclassPropertySets()
```

[Разбор связанной реализации](symbols-0258.md#sym-257961)

<a id="sym-258572"></a>

## UEditMeshMaterialsTool::ApplyMaterialAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 111 · prototype

```
UE_API void UEditMeshMaterialsTool::ApplyMaterialAction(EEditMeshMaterialsToolActions ActionType)
```

[Разбор связанной реализации](symbols-0258.md#sym-257972)

<a id="sym-258573"></a>

## UEditMeshMaterialsTool::AssignMaterialToSelectedTriangles

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 112 · prototype

```
UE_API void UEditMeshMaterialsTool::AssignMaterialToSelectedTriangles()
```

[Разбор связанной реализации](symbols-0258.md#sym-257973)

<a id="sym-258574"></a>

## UEditMeshMaterialsTool::OnMaterialSetChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 115 · prototype

```
UE_API void UEditMeshMaterialsTool::OnMaterialSetChanged()
```

[Разбор связанной реализации](symbols-0258.md#sym-257975)

<a id="sym-258575"></a>

## UEditMeshMaterialsTool::FMaterialSetKey::operator !=

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 120 · prototype

```
bool UEditMeshMaterialsTool::FMaterialSetKey::operator !=(const FMaterialSetKey & Key2) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257980)

<a id="sym-258576"></a>

## UEditMeshMaterialsTool::GetMaterialKey

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 122 · prototype

```
UE_API FMaterialSetKey UEditMeshMaterialsTool::GetMaterialKey()
```

[Разбор связанной реализации](symbols-0258.md#sym-257981)

<a id="sym-258577"></a>

## UEditMeshMaterialsTool::ApplyShutdownAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 129 · prototype

```
UE_API void UEditMeshMaterialsTool::ApplyShutdownAction(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0258.md#sym-257979)

<a id="sym-258578"></a>

## UEditMeshMaterialsTool::ExternalUpdateMaterialSet

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 131 · prototype

```
UE_API void UEditMeshMaterialsTool::ExternalUpdateMaterialSet(const TArray<UMaterialInterface * > & NewMaterialSet)
```

[Разбор связанной реализации](symbols-0258.md#sym-257977)

<a id="sym-258579"></a>

## UEditMeshMaterialsTool::FindMaxActiveMaterialID

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 137 · prototype

```
UE_API int32 UEditMeshMaterialsTool::FindMaxActiveMaterialID() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257956)

Комментарий исходника

```
@return the max material ID used in the PreviewMesh
```

<a id="sym-258580"></a>

## UEditMeshMaterialsTool::FixInvalidMaterialIDs

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 140 · prototype

```
UE_API bool UEditMeshMaterialsTool::FixInvalidMaterialIDs()
```

[Разбор связанной реализации](symbols-0258.md#sym-257958)

Комментарий исходника

```
Clamp material IDs to be less than the number of materials
```

<a id="sym-258581"></a>

## UEditMeshMaterialsTool::UpdateMaterialSetErrors

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 143 · prototype

```
UE_API void UEditMeshMaterialsTool::UpdateMaterialSetErrors()
```

[Разбор связанной реализации](symbols-0258.md#sym-257976)

Комментарий исходника

```
Update error messages regarding whether we have enough materials on the current mesh
```

<a id="sym-258582"></a>

## FEditMeshMaterials_MaterialSetChange::Apply

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 160 · prototype

```
UE_API void FEditMeshMaterials_MaterialSetChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0258.md#sym-257982)

Комментарий исходника

```
Makes the change to the object
```

<a id="sym-258583"></a>

## FEditMeshMaterials_MaterialSetChange::Revert

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 163 · prototype

```
UE_API void FEditMeshMaterials_MaterialSetChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0258.md#sym-257983)

Комментарий исходника

```
Reverts change to the object
```

<a id="sym-258584"></a>

## FEditMeshMaterials_MaterialSetChange::ToString

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/EditMeshMaterialsTool.h, строка 166 · prototype

```
UE_API FString FEditMeshMaterials_MaterialSetChange::ToString() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257984)

Комментарий исходника

```
Describes this change (for debugging)
```

<a id="sym-258585"></a>

## UHarvestInstancesToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/HarvestInstancesTool.h, строка 31 · prototype

```
UE_API bool UHarvestInstancesToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257985)

<a id="sym-258586"></a>

## UHarvestInstancesToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/HarvestInstancesTool.h, строка 33 · prototype

```
UE_API UMultiSelectionMeshEditingTool * UHarvestInstancesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257987)

<a id="sym-258587"></a>

## UHarvestInstancesToolBuilder::InitializeNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/HarvestInstancesTool.h, строка 35 · prototype

```
UE_API void UHarvestInstancesToolBuilder::InitializeNewTool(UMultiSelectionMeshEditingTool * NewTool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0258.md#sym-257988)

<a id="sym-258588"></a>

## UHarvestInstancesToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/HarvestInstancesTool.h, строка 38 · prototype

```
UE_API const FToolTargetTypeRequirements & UHarvestInstancesToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0258.md#sym-257990)

<a id="sym-258589"></a>

## UHarvestInstancesTool::UHarvestInstancesTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/HarvestInstancesTool.h, строка 115 · prototype

```
UE_API UHarvestInstancesTool::UHarvestInstancesTool()
```

[Разбор связанной реализации](symbols-0258.md#sym-257991)

<a id="sym-258590"></a>

## UHarvestInstancesTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/HarvestInstancesTool.h, строка 117 · prototype

```
UE_API void UHarvestInstancesTool::Setup()
```

[Разбор связанной реализации](symbols-0258.md#sym-257992)

<a id="sym-258591"></a>

## UHarvestInstancesTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/HarvestInstancesTool.h, строка 118 · prototype

```
UE_API void UHarvestInstancesTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0258.md#sym-257994)

<a id="sym-258592"></a>

## UHarvestInstancesTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/HarvestInstancesTool.h, строка 120 · prototype

```
UE_API void UHarvestInstancesTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0258.md#sym-257995)

<a id="sym-258593"></a>

## UHarvestInstancesTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/HarvestInstancesTool.h, строка 122 · prototype

```
UE_API void UHarvestInstancesTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0258.md#sym-258000)

<a id="sym-258594"></a>

## UHarvestInstancesTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/HarvestInstancesTool.h, строка 124 · function

```
bool UHarvestInstancesTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–124

```
124 Возвращает true
```

<a id="sym-258595"></a>

## UHarvestInstancesTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/HarvestInstancesTool.h, строка 125 · function

```
bool UHarvestInstancesTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–125

```
125 Возвращает true
```

<a id="sym-258596"></a>

## UHarvestInstancesTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/HarvestInstancesTool.h, строка 126 · function

```
bool UHarvestInstancesTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 126–126

```
126 Возвращает true
```

<a id="sym-258597"></a>

## UHarvestInstancesTool::OnParametersUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/HarvestInstancesTool.h, строка 137 · prototype

```
UE_API void UHarvestInstancesTool::OnParametersUpdated()
```

[Разбор связанной реализации](symbols-0259.md#sym-258001)

<a id="sym-258598"></a>

## UHarvestInstancesTool::InitializeInstanceSets

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/HarvestInstancesTool.h, строка 169 · prototype

```
UE_API void UHarvestInstancesTool::InitializeInstanceSets()
```

[Разбор связанной реализации](symbols-0258.md#sym-257996)

<a id="sym-258599"></a>

## UHarvestInstancesTool::UpdateInstanceSets

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/HarvestInstancesTool.h, строка 170 · prototype

```
UE_API void UHarvestInstancesTool::UpdateInstanceSets()
```

[Разбор связанной реализации](symbols-0258.md#sym-257997)

<a id="sym-258600"></a>

## UHarvestInstancesTool::EmitResults

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/HarvestInstancesTool.h, строка 172 · prototype

```
UE_API void UHarvestInstancesTool::EmitResults()
```

[Разбор связанной реализации](symbols-0259.md#sym-258002)

<a id="sym-258601"></a>

## UHarvestInstancesTool::UpdateWarningMessages

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/HarvestInstancesTool.h, строка 174 · prototype

```
UE_API void UHarvestInstancesTool::UpdateWarningMessages()
```

[Разбор связанной реализации](symbols-0258.md#sym-257999)

<a id="sym-258602"></a>

## PREDECLARE_GEOMETRY

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 28 · prototype

```
PREDECLARE_GEOMETRY(class FMeshSceneAdapter)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-258603"></a>

## UISMEditorToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 39 · prototype

```
UE_API bool UISMEditorToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258006)

<a id="sym-258604"></a>

## UISMEditorToolBuilder::BuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 40 · prototype

```
UE_API UInteractiveTool * UISMEditorToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258008)

<a id="sym-258605"></a>

## UISMEditorToolActionPropertySetBase::Initialize

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 134 · function

```
void UISMEditorToolActionPropertySetBase::Initialize(UISMEditorTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–134

```
134 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-258606"></a>

## UISMEditorToolActionPropertySetBase::PostAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 136 · prototype

```
UE_API void UISMEditorToolActionPropertySetBase::PostAction(EISMEditorToolActions Action)
```

[Разбор связанной реализации](symbols-0259.md#sym-258010)

<a id="sym-258607"></a>

## UISMEditorToolActionPropertySet::ClearSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 148 · function

```
void UISMEditorToolActionPropertySet::ClearSelection()
```

Передаёт управление PostAction с аргументами EISMEditorToolActions::ClearSelection. Сам вызов записан как отдельная инструкция.

AST · строки 148–148

```
148 Вызывает PostAction(EISMEditorToolActions::ClearSelection)
```

<a id="sym-258608"></a>

## UISMEditorToolActionPropertySet::ContractLast

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 154 · function

```
void UISMEditorToolActionPropertySet::ContractLast()
```

Передаёт управление PostAction с аргументами EISMEditorToolActions::ContractLast. Сам вызов записан как отдельная инструкция.

AST · строки 154–154

```
154 Вызывает PostAction(EISMEditorToolActions::ContractLast)
```

<a id="sym-258609"></a>

## UISMEditorToolActionPropertySet::ExpandLast

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 160 · function

```
void UISMEditorToolActionPropertySet::ExpandLast()
```

Передаёт управление PostAction с аргументами EISMEditorToolActions::ExpandLast. Сам вызов записан как отдельная инструкция.

AST · строки 160–160

```
160 Вызывает PostAction(EISMEditorToolActions::ExpandLast)
```

<a id="sym-258610"></a>

## UISMEditorToolActionPropertySet::ExpandAll

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 166 · function

```
void UISMEditorToolActionPropertySet::ExpandAll()
```

Передаёт управление PostAction с аргументами EISMEditorToolActions::ExpandAll. Сам вызов записан как отдельная инструкция.

AST · строки 166–166

```
166 Вызывает PostAction(EISMEditorToolActions::ExpandAll)
```

<a id="sym-258611"></a>

## UISMEditorToolActionPropertySet::Delete

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 170 · function

```
void UISMEditorToolActionPropertySet::Delete()
```

Передаёт управление PostAction с аргументами EISMEditorToolActions::Delete. Сам вызов записан как отдельная инструкция.

AST · строки 170–170

```
170 Вызывает PostAction(EISMEditorToolActions::Delete)
```

<a id="sym-258612"></a>

## UISMEditorToolActionPropertySet::Duplicate

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 174 · function

```
void UISMEditorToolActionPropertySet::Duplicate()
```

Передаёт управление PostAction с аргументами EISMEditorToolActions::Duplicate. Сам вызов записан как отдельная инструкция.

AST · строки 174–174

```
174 Вызывает PostAction(EISMEditorToolActions::Duplicate)
```

<a id="sym-258613"></a>

## UISMEditorToolReplacePropertySet::Replace

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 189 · function

```
void UISMEditorToolReplacePropertySet::Replace()
```

Передаёт управление PostAction с аргументами EISMEditorToolActions::Replace. Сам вызов записан как отдельная инструкция.

AST · строки 189–189

```
189 Вызывает PostAction(EISMEditorToolActions::Replace)
```

<a id="sym-258614"></a>

## UISMEditorToolExtractPropertySet::DuplicateToNew

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 207 · function

```
void UISMEditorToolExtractPropertySet::DuplicateToNew()
```

Передаёт управление PostAction с аргументами EISMEditorToolActions::DuplicateToNew. Сам вызов записан как отдельная инструкция.

AST · строки 207–207

```
207 Вызывает PostAction(EISMEditorToolActions::DuplicateToNew)
```

<a id="sym-258615"></a>

## UISMEditorToolExtractPropertySet::ExtractToNew

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 211 · function

```
void UISMEditorToolExtractPropertySet::ExtractToNew()
```

Передаёт управление PostAction с аргументами EISMEditorToolActions::ExtractToNew. Сам вызов записан как отдельная инструкция.

AST · строки 211–211

```
211 Вызывает PostAction(EISMEditorToolActions::ExtractToNew)
```

<a id="sym-258616"></a>

## UISMEditorTool::RegisterActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 225 · prototype

```
UE_API void UISMEditorTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0259.md#sym-258031)

<a id="sym-258617"></a>

## UISMEditorTool::SetTargets

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 227 · prototype

```
UE_API void UISMEditorTool::SetTargets(TArray<UInstancedStaticMeshComponent * > Components)
```

[Разбор связанной реализации](symbols-0259.md#sym-258011)

<a id="sym-258618"></a>

## UISMEditorTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 229 · prototype

```
UE_API void UISMEditorTool::Setup()
```

[Разбор связанной реализации](symbols-0259.md#sym-258012)

<a id="sym-258619"></a>

## UISMEditorTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 230 · prototype

```
UE_API void UISMEditorTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0259.md#sym-258018)

<a id="sym-258620"></a>

## UISMEditorTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 232 · prototype

```
UE_API void UISMEditorTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0259.md#sym-258025)

<a id="sym-258621"></a>

## UISMEditorTool::DrawHUD

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 233 · prototype

```
UE_API void UISMEditorTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0259.md#sym-258026)

<a id="sym-258622"></a>

## UISMEditorTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 234 · prototype

```
UE_API void UISMEditorTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0259.md#sym-258029)

<a id="sym-258623"></a>

## UISMEditorTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 236 · function

```
bool UISMEditorTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 236–236

```
236 Возвращает false
```

<a id="sym-258624"></a>

## UISMEditorTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 237 · function

```
bool UISMEditorTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 237–237

```
237 Возвращает false
```

<a id="sym-258625"></a>

## UISMEditorTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 238 · function

```
bool UISMEditorTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 238–238

```
238 Возвращает false
```

<a id="sym-258626"></a>

## UISMEditorTool::IsHitByClick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 241 · prototype

```
UE_API FInputRayHit UISMEditorTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0259.md#sym-258034)

<a id="sym-258627"></a>

## UISMEditorTool::OnClicked

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 242 · prototype

```
UE_API void UISMEditorTool::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0259.md#sym-258035)

<a id="sym-258628"></a>

## UISMEditorTool::RequestAction

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 244 · prototype

```
UE_API void UISMEditorTool::RequestAction(EISMEditorToolActions ActionType)
```

[Разбор связанной реализации](symbols-0259.md#sym-258053)

<a id="sym-258629"></a>

## UISMEditorTool::NotifySceneModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 246 · prototype

```
UE_API void UISMEditorTool::NotifySceneModified()
```

[Разбор связанной реализации](symbols-0259.md#sym-258074)

<a id="sym-258630"></a>

## UISMEditorTool::OnMarqueeRectangleFinished

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 260 · prototype

```
UE_API void UISMEditorTool::OnMarqueeRectangleFinished(const FCameraRectangle & Rectangle,bool bCancelled)
```

[Разбор связанной реализации](symbols-0259.md#sym-258020)

<a id="sym-258631"></a>

## UISMEditorTool::RebuildMeshScene

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 292 · prototype

```
UE_API void UISMEditorTool::RebuildMeshScene()
```

[Разбор связанной реализации](symbols-0259.md#sym-258071)

<a id="sym-258632"></a>

## UISMEditorTool::FSelectedInstance::operator ==

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 299 · function

```
bool UISMEditorTool::FSelectedInstance::operator ==(const FSelectedInstance & Other) const
```

AST · строки 299–299

```
299 Возвращает Component == Other.Component && Index == Other.Index
```

<a id="sym-258633"></a>

## UISMEditorTool::OnSelectionUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 302 · prototype

```
UE_API void UISMEditorTool::OnSelectionUpdated()
```

[Разбор связанной реализации](symbols-0259.md#sym-258039)

<a id="sym-258634"></a>

## UISMEditorTool::UpdateSelectionInternal

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 303 · prototype

```
UE_API void UISMEditorTool::UpdateSelectionInternal(const TArray<FSelectedInstance> & NewSelection,bool bEmitChange)
```

[Разбор связанной реализации](symbols-0259.md#sym-258076)

<a id="sym-258635"></a>

## UISMEditorTool::UpdateSelectionFromUndoRedo

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 304 · prototype

```
UE_API void UISMEditorTool::UpdateSelectionFromUndoRedo(const TArray<FSelectedInstance> & NewSelection)
```

[Разбор связанной реализации](symbols-0259.md#sym-258078)

<a id="sym-258636"></a>

## UISMEditorTool::OnUpdateModifierState

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 309 · prototype

```
UE_API void UISMEditorTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0259.md#sym-258019)

<a id="sym-258637"></a>

## UISMEditorTool::UpdateTransformMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 312 · prototype

```
UE_API void UISMEditorTool::UpdateTransformMode(EISMEditorTransformMode NewMode)
```

[Разбор связанной реализации](symbols-0259.md#sym-258040)

<a id="sym-258638"></a>

## UISMEditorTool::UpdateSetPivotModes

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 313 · prototype

```
UE_API void UISMEditorTool::UpdateSetPivotModes(bool bEnableSetPivot)
```

[Разбор связанной реализации](symbols-0259.md#sym-258030)

<a id="sym-258639"></a>

## UISMEditorTool::OnTransformCompleted

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 314 · prototype

```
UE_API void UISMEditorTool::OnTransformCompleted()
```

[Разбор связанной реализации](symbols-0259.md#sym-258072)

<a id="sym-258640"></a>

## UISMEditorTool::SetActiveGizmos_Single

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 316 · prototype

```
UE_API void UISMEditorTool::SetActiveGizmos_Single(bool bLocalRotations)
```

[Разбор связанной реализации](symbols-0259.md#sym-258044)

<a id="sym-258641"></a>

## UISMEditorTool::SetActiveGizmos_PerObject

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 317 · prototype

```
UE_API void UISMEditorTool::SetActiveGizmos_PerObject()
```

[Разбор связанной реализации](symbols-0259.md#sym-258048)

<a id="sym-258642"></a>

## UISMEditorTool::ResetActiveGizmos

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 318 · prototype

```
UE_API void UISMEditorTool::ResetActiveGizmos()
```

[Разбор связанной реализации](symbols-0259.md#sym-258052)

<a id="sym-258643"></a>

## UISMEditorTool::OnClearSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 321 · prototype

```
UE_API void UISMEditorTool::OnClearSelection()
```

[Разбор связанной реализации](symbols-0259.md#sym-258054)

<a id="sym-258644"></a>

## UISMEditorTool::OnDeleteSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 322 · prototype

```
UE_API void UISMEditorTool::OnDeleteSelection()
```

[Разбор связанной реализации](symbols-0259.md#sym-258055)

<a id="sym-258645"></a>

## UISMEditorTool::OnDuplicateSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 323 · prototype

```
UE_API void UISMEditorTool::OnDuplicateSelection()
```

[Разбор связанной реализации](symbols-0259.md#sym-258056)

<a id="sym-258646"></a>

## UISMEditorTool::OnReplaceSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 324 · prototype

```
UE_API void UISMEditorTool::OnReplaceSelection()
```

[Разбор связанной реализации](symbols-0259.md#sym-258060)

<a id="sym-258647"></a>

## UISMEditorTool::OnContractLastSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 326 · prototype

```
void UISMEditorTool::OnContractLastSelection()
```

[Разбор связанной реализации](symbols-0259.md#sym-258061)

<a id="sym-258648"></a>

## UISMEditorTool::OnExpandLastSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 327 · prototype

```
void UISMEditorTool::OnExpandLastSelection()
```

[Разбор связанной реализации](symbols-0259.md#sym-258067)

<a id="sym-258649"></a>

## UISMEditorTool::OnExpandAllSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 328 · prototype

```
void UISMEditorTool::OnExpandAllSelection()
```

[Разбор связанной реализации](symbols-0259.md#sym-258070)

<a id="sym-258650"></a>

## UISMEditorTool::OnDuplicateToNew

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 329 · prototype

```
void UISMEditorTool::OnDuplicateToNew()
```

[Разбор связанной реализации](symbols-0259.md#sym-258057)

<a id="sym-258651"></a>

## UISMEditorTool::OnExtractToNew

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 330 · prototype

```
void UISMEditorTool::OnExtractToNew()
```

[Разбор связанной реализации](symbols-0259.md#sym-258059)

<a id="sym-258652"></a>

## UISMEditorTool::ExpandSelectionBy

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 332 · prototype

```
void UISMEditorTool::ExpandSelectionBy(const FSelectedInstance & SelectedInstance,TArray<FSelectedInstance> & SelectionToModify)
```

[Разбор связанной реализации](symbols-0259.md#sym-258068)

<a id="sym-258653"></a>

## UISMEditorTool::ContractSelectionBy

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 333 · prototype

```
void UISMEditorTool::ContractSelectionBy(const FSelectedInstance & SelectedInstance,TArray<FSelectedInstance> & SelectionToModify)
```

[Разбор связанной реализации](symbols-0259.md#sym-258062)

<a id="sym-258654"></a>

## UISMEditorTool::ToggleSelectionBy

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 334 · prototype

```
void UISMEditorTool::ToggleSelectionBy(const FSelectedInstance & SelectedInstance,TArray<FSelectedInstance> & SelectionToModify)
```

[Разбор связанной реализации](symbols-0259.md#sym-258065)

<a id="sym-258655"></a>

## UISMEditorTool::UpdateSelectionInternal

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 335 · prototype

```
void UISMEditorTool::UpdateSelectionInternal(const TArray<FSelectedInstance> & NewSelection,bool bEmitChange,const FText & TransactionLabel)
```

[Разбор связанной реализации](symbols-0259.md#sym-258077)

<a id="sym-258656"></a>

## UISMEditorTool::DuplicateToNew

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 337 · prototype

```
void UISMEditorTool::DuplicateToNew(bool bDeleteFromCurrent)
```

[Разбор связанной реализации](symbols-0259.md#sym-258058)

<a id="sym-258657"></a>

## UISMEditorTool::OnDoubleClicked

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 339 · prototype

```
void UISMEditorTool::OnDoubleClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0259.md#sym-258037)

<a id="sym-258658"></a>

## UISMEditorTool::ShouldAddToSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 342 · function

```
bool UISMEditorTool::ShouldAddToSelection()
```

AST · строки 342–342

```
342 Возвращает bShiftModifier && !bCtrlModifier
```

<a id="sym-258659"></a>

## UISMEditorTool::ShouldToggleSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 343 · function

```
bool UISMEditorTool::ShouldToggleSelection()
```

AST · строки 343–343

```
343 Возвращает bShiftModifier && bCtrlModifier
```

<a id="sym-258660"></a>

## UISMEditorTool::ShouldSubtractSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 344 · function

```
bool UISMEditorTool::ShouldSubtractSelection()
```

AST · строки 344–344

```
344 Возвращает !bShiftModifier && bCtrlModifier
```

<a id="sym-258661"></a>

## UISMEditorTool::ModifyingSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 345 · function

```
bool UISMEditorTool::ModifyingSelection()
```

AST · строки 345–345

```
345 Возвращает bShiftModifier || bCtrlModifier
```

<a id="sym-258662"></a>

## UISMEditorTool::UpdatePreviewGeometry

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 347 · prototype

```
UE_API void UISMEditorTool::UpdatePreviewGeometry()
```

[Разбор связанной реализации](symbols-0259.md#sym-258027)

<a id="sym-258663"></a>

## UISMEditorTool::InternalNotifySceneModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 350 · prototype

```
UE_API void UISMEditorTool::InternalNotifySceneModified(const TArray<UInstancedStaticMeshComponent * > & ComponentList,bool bAddToScene)
```

[Разбор связанной реализации](symbols-0259.md#sym-258075)

<a id="sym-258664"></a>

## FISMEditorSelectionChange::Apply

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 363 · prototype

```
UE_API void FISMEditorSelectionChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0259.md#sym-258079)

<a id="sym-258665"></a>

## FISMEditorSelectionChange::Revert

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 364 · prototype

```
UE_API void FISMEditorSelectionChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0259.md#sym-258080)

<a id="sym-258666"></a>

## FISMEditorSelectionChange::ToString

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 365 · prototype

```
UE_API FString FISMEditorSelectionChange::ToString() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258081)

<a id="sym-258667"></a>

## FISMEditorSceneChange::Apply

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 375 · prototype

```
UE_API void FISMEditorSceneChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0259.md#sym-258082)

<a id="sym-258668"></a>

## FISMEditorSceneChange::Revert

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 376 · prototype

```
UE_API void FISMEditorSceneChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0259.md#sym-258083)

<a id="sym-258669"></a>

## FISMEditorSceneChange::ToString

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ISMEditorTool.h, строка 377 · prototype

```
UE_API FString FISMEditorSceneChange::ToString() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258084)

<a id="sym-258670"></a>

## UMergeMeshesTool::UMergeMeshesTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MergeMeshesTool.h, строка 49 · function

```
UMergeMeshesTool::UMergeMeshesTool()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-258671"></a>

## UMergeMeshesTool::SetupProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MergeMeshesTool.h, строка 53 · prototype

```
UE_API void UMergeMeshesTool::SetupProperties()
```

[Разбор связанной реализации](symbols-0259.md#sym-258085)

<a id="sym-258672"></a>

## UMergeMeshesTool::SaveProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MergeMeshesTool.h, строка 54 · prototype

```
UE_API void UMergeMeshesTool::SaveProperties()
```

[Разбор связанной реализации](symbols-0259.md#sym-258086)

<a id="sym-258673"></a>

## UMergeMeshesTool::GetCreatedAssetName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MergeMeshesTool.h, строка 56 · prototype

```
UE_API FString UMergeMeshesTool::GetCreatedAssetName() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258089)

<a id="sym-258674"></a>

## UMergeMeshesTool::GetActionName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MergeMeshesTool.h, строка 57 · prototype

```
UE_API FText UMergeMeshesTool::GetActionName() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258090)

<a id="sym-258675"></a>

## UMergeMeshesTool::ConvertInputsAndSetPreviewMaterials

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MergeMeshesTool.h, строка 59 · prototype

```
UE_API void UMergeMeshesTool::ConvertInputsAndSetPreviewMaterials(bool bSetPreviewMesh)
```

[Разбор связанной реализации](symbols-0259.md#sym-258087)

<a id="sym-258676"></a>

## UMergeMeshesTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MergeMeshesTool.h, строка 62 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UMergeMeshesTool::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-258677"></a>

## UMergeMeshesToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MergeMeshesTool.h, строка 79 · function

```
UMultiSelectionMeshEditingTool * UMergeMeshesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 79–82

```
81 Возвращает NewObject<UMergeMeshesTool>(SceneState.ToolManager)
```

<a id="sym-258678"></a>

## UMergeMeshesToolBuilder::MinComponentsSupported

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MergeMeshesTool.h, строка 84 · function

```
int32 UMergeMeshesToolBuilder::MinComponentsSupported() const
```

AST · строки 84–84

```
84 Возвращает 1
```

<a id="sym-258679"></a>

## UMeshAttributePaintToolV2Builder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshAttributePaintToolV2.h, строка 28 · prototype

```
UE_API UMeshSurfacePointTool * UMeshAttributePaintToolV2Builder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258092)

<a id="sym-258680"></a>

## UMeshAttributePaintToolV2Builder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshAttributePaintToolV2.h, строка 29 · prototype

```
const FToolTargetTypeRequirements & UMeshAttributePaintToolV2Builder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258093)

<a id="sym-258681"></a>

## UMeshAttributePaintToolV2Properties::GetAttributeNames

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshAttributePaintToolV2.h, строка 45 · function

```
const TArray<FString> & UMeshAttributePaintToolV2Properties::GetAttributeNames()
```

Границы Ctags · строки 45–45

```
45 Возвращает Attributes
```

<a id="sym-258682"></a>

## UMeshAttributePaintToolV2Properties::Initialize

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshAttributePaintToolV2.h, строка 54 · prototype

```
UE_API void UMeshAttributePaintToolV2Properties::Initialize(const TArray<FName> & AttributeNames,bool bInitialize=false)
```

[Разбор связанной реализации](symbols-0259.md#sym-258094)

Комментарий исходника

```
Initialize the internal array of attribute names
@param bInitialize if set, selected Attribute will be reset to the first attribute or empty if there are none.
```

<a id="sym-258683"></a>

## UMeshAttributePaintToolV2Properties::GetSelectedAttributeIndex

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshAttributePaintToolV2.h, строка 59 · prototype

```
UE_API int32 UMeshAttributePaintToolV2Properties::GetSelectedAttributeIndex()
```

[Разбор связанной реализации](symbols-0259.md#sym-258095)

Комментарий исходника

```
@return selected attribute index, or -1 if invalid selection
```

<a id="sym-258684"></a>

## UMeshAttributePaintToolV2::SetupToolMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshAttributePaintToolV2.h, строка 70 · prototype

```
UE_API bool UMeshAttributePaintToolV2::SetupToolMesh(FDynamicMesh3 & InOutToolMesh,int32 & OutInitialAttributeIndex)
```

[Разбор связанной реализации](symbols-0259.md#sym-258096)

<a id="sym-258685"></a>

## UMeshAttributePaintToolV2::CommitToolMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshAttributePaintToolV2.h, строка 71 · prototype

```
UE_API void UMeshAttributePaintToolV2::CommitToolMesh(FDynamicMesh3 & InToolMesh)
```

[Разбор связанной реализации](symbols-0259.md#sym-258097)

<a id="sym-258686"></a>

## UMeshAttributePaintToolV2::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshAttributePaintToolV2.h, строка 74 · prototype

```
UE_API void UMeshAttributePaintToolV2::Setup()
```

[Разбор связанной реализации](symbols-0259.md#sym-258098)

<a id="sym-258687"></a>

## UMeshAttributePaintToolV2::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshAttributePaintToolV2.h, строка 75 · prototype

```
UE_API void UMeshAttributePaintToolV2::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0259.md#sym-258101)

<a id="sym-258688"></a>

## FMeshModelingToolsEditorOnlyExpModule::StartupModule

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshModelingToolsEditorOnlyExp.h, строка 13 · prototype

```
void FMeshModelingToolsEditorOnlyExpModule::StartupModule()
```

[Разбор связанной реализации](symbols-0259.md#sym-258102)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-258689"></a>

## FMeshModelingToolsEditorOnlyExpModule::ShutdownModule

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshModelingToolsEditorOnlyExp.h, строка 14 · prototype

```
void FMeshModelingToolsEditorOnlyExpModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0259.md#sym-258103)

<a id="sym-258690"></a>

## UMeshTangentsToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 38 · prototype

```
UE_API USingleSelectionMeshEditingTool * UMeshTangentsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258105)

<a id="sym-258691"></a>

## UMeshTangentsToolBuilder::InitializeNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 39 · prototype

```
UE_API void UMeshTangentsToolBuilder::InitializeNewTool(USingleSelectionMeshEditingTool * Tool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258106)

<a id="sym-258692"></a>

## UMeshTangentsToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 40 · prototype

```
UE_API bool UMeshTangentsToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258107)

<a id="sym-258693"></a>

## UMeshTangentsToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 43 · prototype

```
UE_API const FToolTargetTypeRequirements & UMeshTangentsToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258104)

<a id="sym-258694"></a>

## UMeshTangentsTool::UMeshTangentsTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 104 · prototype

```
UE_API UMeshTangentsTool::UMeshTangentsTool()
```

[Разбор связанной реализации](symbols-0259.md#sym-258109)

<a id="sym-258695"></a>

## UMeshTangentsTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 106 · prototype

```
UE_API void UMeshTangentsTool::Setup()
```

[Разбор связанной реализации](symbols-0259.md#sym-258110)

<a id="sym-258696"></a>

## UMeshTangentsTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 107 · prototype

```
UE_API void UMeshTangentsTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0259.md#sym-258123)

<a id="sym-258697"></a>

## UMeshTangentsTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 109 · prototype

```
UE_API void UMeshTangentsTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0259.md#sym-258124)

<a id="sym-258698"></a>

## UMeshTangentsTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 110 · prototype

```
UE_API void UMeshTangentsTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0259.md#sym-258125)

<a id="sym-258699"></a>

## UMeshTangentsTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 112 · function

```
bool UMeshTangentsTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 112–112

```
112 Возвращает true
```

<a id="sym-258700"></a>

## UMeshTangentsTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 113 · function

```
bool UMeshTangentsTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 113–113

```
113 Возвращает true
```

<a id="sym-258701"></a>

## UMeshTangentsTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 114 · prototype

```
UE_API bool UMeshTangentsTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258126)

<a id="sym-258702"></a>

## UMeshTangentsTool::SetGeometrySelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 117 · prototype

```
UE_API void UMeshTangentsTool::SetGeometrySelection(UE::Geometry::FGeometrySelection && SelectionIn)
```

[Разбор связанной реализации](symbols-0259.md#sym-258122)

Комментарий исходника

```
input selection support
```

<a id="sym-258703"></a>

## UMeshTangentsTool::IsInputSelectionValidOnOutput

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 120 · function

```
bool UMeshTangentsTool::IsInputSelectionValidOnOutput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 120–123

```
122 Возвращает true
```

<a id="sym-258704"></a>

## UMeshTangentsTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 126 · prototype

```
UE_API TUniquePtr<UE::Geometry::TGenericDataOperator<UE::Geometry::FMeshTangentsd>> UMeshTangentsTool::MakeNewOperator()
```

Комментарий исходника

```
IGenericDataOperatorFactory API
```

<a id="sym-258705"></a>

## UMeshTangentsTool::OnTangentsUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 154 · prototype

```
UE_API void UMeshTangentsTool::OnTangentsUpdated(const TUniquePtr<UE::Geometry::FMeshTangentsd> & NewResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-258706"></a>

## UMeshTangentsTool::CopyToOverlays

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 155 · prototype

```
UE_API void UMeshTangentsTool::CopyToOverlays(const UE::Geometry::FMeshTangentsd & Tangents,FDynamicMesh3 & Mesh)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 272](symbols-0259.md#sym-258123)

<a id="sym-258707"></a>

## UMeshTangentsTool::UpdateVisualization

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 156 · prototype

```
UE_API void UMeshTangentsTool::UpdateVisualization(bool bThicknessChanged,bool bLengthChanged)
```

[Разбор связанной реализации](symbols-0259.md#sym-258128)

<a id="sym-258708"></a>

## UMeshTangentsTool::ComputeDegenerateTris

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 157 · prototype

```
UE_API TSet<int32> UMeshTangentsTool::ComputeDegenerateTris() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258134)

<a id="sym-258709"></a>

## UMeshTangentsTool::ComputeMikkTDeviations

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshTangentsTool.h, строка 158 · prototype

```
UE_API void UMeshTangentsTool::ComputeMikkTDeviations(const TSet<int32> & DegenerateTris)
```

[Разбор связанной реализации](symbols-0259.md#sym-258135)

<a id="sym-258710"></a>

## UMeshToVolumeToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshToVolumeTool.h, строка 31 · prototype

```
UE_API bool UMeshToVolumeToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258136)

<a id="sym-258711"></a>

## UMeshToVolumeToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshToVolumeTool.h, строка 32 · prototype

```
UE_API USingleSelectionMeshEditingTool * UMeshToVolumeToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258137)

<a id="sym-258712"></a>

## UMeshToVolumeTool::UMeshToVolumeTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshToVolumeTool.h, строка 103 · prototype

```
UE_API UMeshToVolumeTool::UMeshToVolumeTool()
```

[Разбор связанной реализации](symbols-0259.md#sym-258141)

<a id="sym-258713"></a>

## UMeshToVolumeTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshToVolumeTool.h, строка 105 · prototype

```
UE_API void UMeshToVolumeTool::Setup()
```

[Разбор связанной реализации](symbols-0259.md#sym-258142)

<a id="sym-258714"></a>

## UMeshToVolumeTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshToVolumeTool.h, строка 106 · prototype

```
UE_API void UMeshToVolumeTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0259.md#sym-258149)

<a id="sym-258715"></a>

## UMeshToVolumeTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshToVolumeTool.h, строка 108 · prototype

```
UE_API void UMeshToVolumeTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0259.md#sym-258151)

<a id="sym-258716"></a>

## UMeshToVolumeTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshToVolumeTool.h, строка 109 · prototype

```
UE_API void UMeshToVolumeTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0259.md#sym-258150)

<a id="sym-258717"></a>

## UMeshToVolumeTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshToVolumeTool.h, строка 111 · function

```
bool UMeshToVolumeTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–111

```
111 Возвращает true
```

<a id="sym-258718"></a>

## UMeshToVolumeTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshToVolumeTool.h, строка 112 · function

```
bool UMeshToVolumeTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 112–112

```
112 Возвращает true
```

<a id="sym-258719"></a>

## UMeshToVolumeTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshToVolumeTool.h, строка 113 · prototype

```
UE_API bool UMeshToVolumeTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258152)

<a id="sym-258720"></a>

## UMeshToVolumeTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshToVolumeTool.h, строка 116 · prototype

```
UE_API TUniquePtr<UE::Geometry::TGenericDataOperator<FDynamicMeshFaceArray>> UMeshToVolumeTool::MakeNewOperator()
```

[Разбор связанной реализации](symbols-0259.md#sym-258154)

Комментарий исходника

```
IGenericDataOperatorFactory API
```

<a id="sym-258721"></a>

## UMeshToVolumeTool::UpdateLineSet

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshToVolumeTool.h, строка 136 · prototype

```
UE_API void UMeshToVolumeTool::UpdateLineSet(FDynamicMeshFaceArray & Faces)
```

[Разбор связанной реализации](symbols-0259.md#sym-258153)

<a id="sym-258722"></a>

## UMeshVertexAttributePaintToolProperties::UMeshVertexAttributePaintToolProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 359 · prototype

```
UE_API UMeshVertexAttributePaintToolProperties::UMeshVertexAttributePaintToolProperties()
```

[Разбор связанной реализации](symbols-0259.md#sym-258202)

<a id="sym-258723"></a>

## UMeshVertexAttributePaintToolProperties::GetBrushConfig

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 382 · prototype

```
const FMeshVertexAttributePaintToolBrushConfig & UMeshVertexAttributePaintToolProperties::GetBrushConfig(EMeshVertexAttributePaintToolEditOperation BrushMode) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258205)

<a id="sym-258724"></a>

## UMeshVertexAttributePaintToolProperties::SetBrushConfig

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 383 · prototype

```
void UMeshVertexAttributePaintToolProperties::SetBrushConfig(EMeshVertexAttributePaintToolEditOperation BrushMode,const FMeshVertexAttributePaintToolBrushConfig & BrushConfig)
```

[Разбор связанной реализации](symbols-0259.md#sym-258206)

<a id="sym-258725"></a>

## UMeshVertexAttributePaintToolProperties::SetSharedBrushSize

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 393 · function

```
void UMeshVertexAttributePaintToolProperties::SetSharedBrushSize(float NewBrushSize)
```

AST · строки 393–399

```
395 Записывает в BrushConfigAdd.BrushSize значение NewBrushSize
396 Записывает в BrushConfigReplace.BrushSize значение NewBrushSize
397 Записывает в BrushConfigMultiply.BrushSize значение NewBrushSize
398 Записывает в BrushConfigRelax.BrushSize значение NewBrushSize
```

<a id="sym-258726"></a>

## UMeshVertexAttributePaintToolProperties::ResetColorRamp

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 428 · prototype

```
UE_API void UMeshVertexAttributePaintToolProperties::ResetColorRamp()
```

[Разбор связанной реализации](symbols-0259.md#sym-258204)

<a id="sym-258727"></a>

## UMeshVertexAttributePaintToolProperties::CreateDefaultColorRamp

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 431 · prototype

```
void UMeshVertexAttributePaintToolProperties::CreateDefaultColorRamp()
```

[Разбор связанной реализации](symbols-0259.md#sym-258203)

<a id="sym-258728"></a>

## FMeshVertexAttributePaintToolData::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 440 · prototype

```
void FMeshVertexAttributePaintToolData::Setup(UDynamicMesh * InToolDynamicMesh,int32 InInitialAttributeIndex)
```

[Разбор связанной реализации](symbols-0259.md#sym-258207)

<a id="sym-258729"></a>

## FMeshVertexAttributePaintToolData::SetAttributeToEdit

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 441 · prototype

```
bool FMeshVertexAttributePaintToolData::SetAttributeToEdit(int32 InNewAttributeIndex)
```

[Разбор связанной реализации](symbols-0259.md#sym-258208)

<a id="sym-258730"></a>

## FMeshVertexAttributePaintToolData::BeginChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 444 · prototype

```
void FMeshVertexAttributePaintToolData::BeginChange()
```

[Разбор связанной реализации](symbols-0259.md#sym-258211)

<a id="sym-258731"></a>

## FMeshVertexAttributePaintToolData::EndChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 445 · prototype

```
TUniquePtr<UE::MeshVertexAttributePaintToolBase::Private::FMeshChange> FMeshVertexAttributePaintToolData::EndChange()
```

[Разбор связанной реализации](symbols-0259.md#sym-258213)

<a id="sym-258732"></a>

## FMeshVertexAttributePaintToolData::CancelChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 446 · prototype

```
void FMeshVertexAttributePaintToolData::CancelChange()
```

[Разбор связанной реализации](symbols-0259.md#sym-258214)

<a id="sym-258733"></a>

## FMeshVertexAttributePaintToolData::IsValid

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 448 · prototype

```
bool FMeshVertexAttributePaintToolData::IsValid() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258215)

<a id="sym-258734"></a>

## FMeshVertexAttributePaintToolData::GetValue

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 450 · prototype

```
UE_API float FMeshVertexAttributePaintToolData::GetValue(int32 VertexIdx) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258217)

<a id="sym-258735"></a>

## FMeshVertexAttributePaintToolData::GetAverageValue

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 451 · prototype

```
float FMeshVertexAttributePaintToolData::GetAverageValue(const TArray<int32> & Vertices) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258219)

<a id="sym-258736"></a>

## FMeshVertexAttributePaintToolData::SetValue

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 453 · prototype

```
void FMeshVertexAttributePaintToolData::SetValue(int32 VertexIdx,float Value)
```

[Разбор связанной реализации](symbols-0259.md#sym-258221)

<a id="sym-258737"></a>

## FMeshVertexAttributePaintToolData::SnapshotAllValues

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 458 · prototype

```
UE_API void FMeshVertexAttributePaintToolData::SnapshotAllValues(TArray<float> & OutSnapshot) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258223)

Комментарий исходника

```
Bulk-read every vertex's current value into OutSnapshot, sized to MaxVertexID.
Holes (invalid vertex IDs) are written as 0. Performed in a single ProcessMesh
call so the cost is one mesh lock plus one linear pass over the weight layer.
```

<a id="sym-258738"></a>

## FMeshVertexAttributePaintToolData::SyncPreChangeWeightsToCurrentWeights

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 464 · prototype

```
UE_API void FMeshVertexAttributePaintToolData::SyncPreChangeWeightsToCurrentWeights()
```

[Разбор связанной реализации](symbols-0259.md#sym-258210)

Комментарий исходника

```
Sync PreChangeWeights to the current mesh attribute values (the "current weights").
Called at every transaction boundary (EndChange/CancelChange/AfterModify) and at
attribute swap so the next transaction's stamps read against a baseline matching
the current mesh state.
```

<a id="sym-258739"></a>

## FMeshVertexAttributePaintToolData::GetPreChangeValue

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 469 · prototype

```
UE_API float FMeshVertexAttributePaintToolData::GetPreChangeValue(int32 VertexIdx) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258216)

Комментарий исходника

```
Stable baseline for gated-mode stamp reads. Frozen across an entire transaction
so multi-call sequences (e.g. slider drag) read the same pre-transaction value
for a given vertex. Returns 0 if invalid or vertex index is out of range.
```

<a id="sym-258740"></a>

## FMeshVertexAttributePaintToolData::GetNumVerts

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 471 · function

```
int32 FMeshVertexAttributePaintToolData::GetNumVerts() const
```

Возвращает результат PreChangeWeights.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–471

```
471 Возвращает PreChangeWeights.Num()
```

<a id="sym-258741"></a>

## UMeshVertexAttributePaintToolBase::UMeshVertexAttributePaintToolBase

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 494 · prototype

```
UE_API UMeshVertexAttributePaintToolBase::UMeshVertexAttributePaintToolBase()
```

[Разбор связанной реализации](symbols-0259.md#sym-258225)

<a id="sym-258742"></a>

## UMeshVertexAttributePaintToolBase::~UMeshVertexAttributePaintToolBase

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 495 · prototype

```
UE_API UMeshVertexAttributePaintToolBase::~UMeshVertexAttributePaintToolBase()
```

[Разбор связанной реализации](symbols-0259.md#sym-258226)

<a id="sym-258743"></a>

## UMeshVertexAttributePaintToolBase::SetupToolMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 498 · prototype

```
UE_API bool UMeshVertexAttributePaintToolBase::SetupToolMesh(FDynamicMesh3 & InOutToolMesh,int32 & OutInitialAttributeIndex)
```

[Разбор связанной реализации](symbols-0259.md#sym-258266)

<a id="sym-258744"></a>

## UMeshVertexAttributePaintToolBase::CommitToolMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 499 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::CommitToolMesh(FDynamicMesh3 & InToolMesh)
```

[Разбор связанной реализации](symbols-0259.md#sym-258268)

<a id="sym-258745"></a>

## UMeshVertexAttributePaintToolBase::UpdatePreview

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 500 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::UpdatePreview(const TSet<int32> * TrianglesToUpdate=nullptr,const TArray<int32> * VerticesToUpdate=nullptr)
```

[Разбор связанной реализации](symbols-0259.md#sym-258369)

<a id="sym-258746"></a>

## UMeshVertexAttributePaintToolBase::SetAttributeToPaint

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 502 · prototype

```
UE_API bool UMeshVertexAttributePaintToolBase::SetAttributeToPaint(int32 InNewAttributeIndex)
```

[Разбор связанной реализации](symbols-0259.md#sym-258267)

<a id="sym-258747"></a>

## UMeshVertexAttributePaintToolBase::RebuildOctree

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 503 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::RebuildOctree()
```

[Разбор связанной реализации](symbols-0259.md#sym-258364)

<a id="sym-258748"></a>

## UMeshVertexAttributePaintToolBase::RegisterActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 506 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0259.md#sym-258269)

<a id="sym-258749"></a>

## UMeshVertexAttributePaintToolBase::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 508 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::Setup()
```

[Разбор связанной реализации](symbols-0259.md#sym-258234)

<a id="sym-258750"></a>

## UMeshVertexAttributePaintToolBase::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 509 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0259.md#sym-258253)

<a id="sym-258751"></a>

## UMeshVertexAttributePaintToolBase::DrawHUD

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 510 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0259.md#sym-258344)

<a id="sym-258752"></a>

## UMeshVertexAttributePaintToolBase::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 511 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0259.md#sym-258348)

<a id="sym-258753"></a>

## UMeshVertexAttributePaintToolBase::UpdateMaterialMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 512 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::UpdateMaterialMode(EMeshEditingMaterialModes MaterialMode)
```

[Разбор связанной реализации](symbols-0259.md#sym-258349)

<a id="sym-258754"></a>

## UMeshVertexAttributePaintToolBase::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 513 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0259.md#sym-258350)

<a id="sym-258755"></a>

## UMeshVertexAttributePaintToolBase::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 515 · function

```
bool UMeshVertexAttributePaintToolBase::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 515–515

```
515 Возвращает true
```

<a id="sym-258756"></a>

## UMeshVertexAttributePaintToolBase::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 516 · function

```
bool UMeshVertexAttributePaintToolBase::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 516–516

```
516 Возвращает true
```

<a id="sym-258757"></a>

## UMeshVertexAttributePaintToolBase::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 517 · prototype

```
UE_API bool UMeshVertexAttributePaintToolBase::CanAccept() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258353)

<a id="sym-258758"></a>

## UMeshVertexAttributePaintToolBase::BeginHoverSequenceHitTest

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 519 · prototype

```
UE_API FInputRayHit UMeshVertexAttributePaintToolBase::BeginHoverSequenceHitTest(const FInputDeviceRay & Ray)
```

[Разбор связанной реализации](symbols-0259.md#sym-258342)

<a id="sym-258759"></a>

## UMeshVertexAttributePaintToolBase::OnUpdateHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 520 · prototype

```
UE_API bool UMeshVertexAttributePaintToolBase::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0259.md#sym-258343)

<a id="sym-258760"></a>

## UMeshVertexAttributePaintToolBase::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 522 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0259.md#sym-258284)

<a id="sym-258761"></a>

## UMeshVertexAttributePaintToolBase::GetWorldSpaceFocusBox

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 524 · prototype

```
UE_API FBox UMeshVertexAttributePaintToolBase::GetWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-0259.md#sym-258285)

<a id="sym-258762"></a>

## UMeshVertexAttributePaintToolBase::SetEditingMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 526 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::SetEditingMode(EMeshVertexAttributePaintToolEditMode Editmode)
```

[Разбор связанной реализации](symbols-0259.md#sym-258295)

<a id="sym-258763"></a>

## UMeshVertexAttributePaintToolBase::GetEditingMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 527 · prototype

```
UE_API EMeshVertexAttributePaintToolEditMode UMeshVertexAttributePaintToolBase::GetEditingMode() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258296)

<a id="sym-258764"></a>

## UMeshVertexAttributePaintToolBase::SetBrushMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 529 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::SetBrushMode(EMeshVertexAttributePaintToolEditOperation BrushMode)
```

[Разбор связанной реализации](symbols-0259.md#sym-258297)

<a id="sym-258765"></a>

## UMeshVertexAttributePaintToolBase::IsInBrushMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 530 · prototype

```
UE_API bool UMeshVertexAttributePaintToolBase::IsInBrushMode() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258298)

<a id="sym-258766"></a>

## UMeshVertexAttributePaintToolBase::SetBrushAreaMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 532 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::SetBrushAreaMode(EMeshVertexPaintBrushAreaType BrushAreaMode)
```

[Разбор связанной реализации](symbols-0259.md#sym-258299)

<a id="sym-258767"></a>

## UMeshVertexAttributePaintToolBase::IsVolumetricBrush

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 533 · prototype

```
UE_API bool UMeshVertexAttributePaintToolBase::IsVolumetricBrush() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258300)

<a id="sym-258768"></a>

## UMeshVertexAttributePaintToolBase::SetupBrushEditBehaviorSetup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 535 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::SetupBrushEditBehaviorSetup(ULocalTwoAxisPropertyEditInputBehavior & OutBehavior)
```

[Разбор связанной реализации](symbols-0259.md#sym-258228)

<a id="sym-258769"></a>

## UMeshVertexAttributePaintToolBase::AddReferencedObjects

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 540 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0259.md#sym-258377)

<a id="sym-258770"></a>

## UMeshVertexAttributePaintToolBase::HaveVisibilityFilter

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 553 · prototype

```
UE_API bool UMeshVertexAttributePaintToolBase::HaveVisibilityFilter() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258333)

<a id="sym-258771"></a>

## UMeshVertexAttributePaintToolBase::ApplyVisibilityFilter

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 554 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::ApplyVisibilityFilter(const TArray<int32> & Vertices,TArray<int32> & VisibleVertices)
```

[Разбор связанной реализации](symbols-0259.md#sym-258335)

<a id="sym-258772"></a>

## UMeshVertexAttributePaintToolBase::ApplyVisibilityFilter

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 555 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::ApplyVisibilityFilter(TSet<int32> & Triangles,TArray<int32> & ROIBuffer,TArray<int32> & OutputBuffer)
```

[Разбор связанной реализации](symbols-0259.md#sym-258334)

<a id="sym-258773"></a>

## UMeshVertexAttributePaintToolBase::GetBrushAdaptiveSize

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 558 · prototype

```
UE_API float UMeshVertexAttributePaintToolBase::GetBrushAdaptiveSize() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258288)

<a id="sym-258774"></a>

## UMeshVertexAttributePaintToolBase::GetBrushMinRadius

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 559 · prototype

```
UE_API float UMeshVertexAttributePaintToolBase::GetBrushMinRadius() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258286)

<a id="sym-258775"></a>

## UMeshVertexAttributePaintToolBase::GetBrushMaxRadius

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 560 · prototype

```
UE_API float UMeshVertexAttributePaintToolBase::GetBrushMaxRadius() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258287)

<a id="sym-258776"></a>

## UMeshVertexAttributePaintToolBase::SetBrushRadius

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 561 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::SetBrushRadius(float NewRadius)
```

[Разбор связанной реализации](symbols-0259.md#sym-258290)

<a id="sym-258777"></a>

## UMeshVertexAttributePaintToolBase::SetBrushAdaptiveSize

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 562 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::SetBrushAdaptiveSize(float AdaptiveSize)
```

[Разбор связанной реализации](symbols-0259.md#sym-258289)

<a id="sym-258778"></a>

## UMeshVertexAttributePaintToolBase::GetBrushFalloff

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 564 · prototype

```
UE_API float UMeshVertexAttributePaintToolBase::GetBrushFalloff() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258291)

<a id="sym-258779"></a>

## UMeshVertexAttributePaintToolBase::SetBrushFalloff

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 565 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::SetBrushFalloff(float NewFalloff)
```

[Разбор связанной реализации](symbols-0259.md#sym-258292)

<a id="sym-258780"></a>

## UMeshVertexAttributePaintToolBase::SetColorMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 567 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::SetColorMode(EMeshVertexAttributePaintToolColorMode NewColorMode)
```

[Разбор связанной реализации](symbols-0259.md#sym-258368)

<a id="sym-258781"></a>

## UMeshVertexAttributePaintToolBase::HasSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 569 · prototype

```
UE_API bool UMeshVertexAttributePaintToolBase::HasSelection() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258318)

<a id="sym-258782"></a>

## UMeshVertexAttributePaintToolBase::GrowSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 570 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::GrowSelection() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258319)

<a id="sym-258783"></a>

## UMeshVertexAttributePaintToolBase::ShrinkSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 571 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::ShrinkSelection() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258320)

<a id="sym-258784"></a>

## UMeshVertexAttributePaintToolBase::InvertSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 572 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::InvertSelection() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258321)

<a id="sym-258785"></a>

## UMeshVertexAttributePaintToolBase::FloodSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 573 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::FloodSelection() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258322)

<a id="sym-258786"></a>

## UMeshVertexAttributePaintToolBase::SelectBorder

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 574 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::SelectBorder() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258323)

<a id="sym-258787"></a>

## UMeshVertexAttributePaintToolBase::SetComponentSelectionMode

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 575 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::SetComponentSelectionMode(EComponentSelectionMode NewMode)
```

[Разбор связанной реализации](symbols-0259.md#sym-258324)

<a id="sym-258788"></a>

## UMeshVertexAttributePaintToolBase::CopyAverageFromSelectionToClipboard

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 577 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::CopyAverageFromSelectionToClipboard()
```

[Разбор связанной реализации](symbols-0259.md#sym-258330)

<a id="sym-258789"></a>

## UMeshVertexAttributePaintToolBase::PasteValueToSelectionFromClipboard

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 578 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::PasteValueToSelectionFromClipboard()
```

[Разбор связанной реализации](symbols-0259.md#sym-258331)

<a id="sym-258790"></a>

## UMeshVertexAttributePaintToolBase::PruneSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 579 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::PruneSelection(float Threshold)
```

[Разбор связанной реализации](symbols-0259.md#sym-258329)

<a id="sym-258791"></a>

## UMeshVertexAttributePaintToolBase::ApplyValueToSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 582 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::ApplyValueToSelection(EMeshVertexAttributePaintToolEditOperation Operation,float InValue,bool bWithTransaction=true)
```

[Разбор связанной реализации](symbols-0259.md#sym-258326)

Комментарий исходника

```
selection operations
```

<a id="sym-258792"></a>

## UMeshVertexAttributePaintToolBase::MirrorValues

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 583 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::MirrorValues()
```

[Разбор связанной реализации](symbols-0259.md#sym-258375)

<a id="sym-258793"></a>

## UMeshVertexAttributePaintToolBase::GetSelectedVertices

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 585 · prototype

```
UE_API const TArray<int32> & UMeshVertexAttributePaintToolBase::GetSelectedVertices() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258325)

<a id="sym-258794"></a>

## UMeshVertexAttributePaintToolBase::SetFocusInViewport

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 587 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::SetFocusInViewport() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258247)

<a id="sym-258795"></a>

## UMeshVertexAttributePaintToolBase::GetSculptMeshComponent

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 615 · prototype

```
UE_API UBaseDynamicMeshComponent * UMeshVertexAttributePaintToolBase::GetSculptMeshComponent()
```

[Разбор связанной реализации](symbols-0259.md#sym-258227)

Комментарий исходника

```
UMeshSculptToolBase API
```

<a id="sym-258796"></a>

## UMeshVertexAttributePaintToolBase::GetBaseMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 616 · function

```
FDynamicMesh3 * UMeshVertexAttributePaintToolBase::GetBaseMesh()
```

AST · строки 616–616

```
616 Вызывает check(false)
616 Возвращает nullptr
```

<a id="sym-258797"></a>

## UMeshVertexAttributePaintToolBase::GetBaseMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 617 · function

```
const FDynamicMesh3 * UMeshVertexAttributePaintToolBase::GetBaseMesh() const
```

AST · строки 617–617

```
617 Вызывает check(false)
617 Возвращает nullptr
```

<a id="sym-258798"></a>

## UMeshVertexAttributePaintToolBase::FindHitSculptMeshTriangleConst

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 619 · prototype

```
UE_API int32 UMeshVertexAttributePaintToolBase::FindHitSculptMeshTriangleConst(const FRay3d & LocalRay) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258337)

<a id="sym-258799"></a>

## UMeshVertexAttributePaintToolBase::FindHitTargetMeshTriangleConst

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 620 · prototype

```
UE_API int32 UMeshVertexAttributePaintToolBase::FindHitTargetMeshTriangleConst(const FRay3d & LocalRay) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258339)

<a id="sym-258800"></a>

## UMeshVertexAttributePaintToolBase::UpdateHitSculptMeshTriangle

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 621 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::UpdateHitSculptMeshTriangle(int32 TriangleID,const FRay3d & LocalRay)
```

[Разбор связанной реализации](symbols-0259.md#sym-258340)

<a id="sym-258801"></a>

## UMeshVertexAttributePaintToolBase::OnBeginStroke

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 623 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::OnBeginStroke(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0259.md#sym-258301)

<a id="sym-258802"></a>

## UMeshVertexAttributePaintToolBase::OnEndStroke

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 624 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::OnEndStroke()
```

[Разбор связанной реализации](symbols-0259.md#sym-258302)

<a id="sym-258803"></a>

## UMeshVertexAttributePaintToolBase::OnCancelStroke

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 625 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::OnCancelStroke()
```

[Разбор связанной реализации](symbols-0259.md#sym-258303)

<a id="sym-258804"></a>

## UMeshVertexAttributePaintToolBase::OnColorRampChanged

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 627 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::OnColorRampChanged(TArray<FRichCurve * > Curves)
```

[Разбор связанной реализации](symbols-0259.md#sym-258367)

<a id="sym-258805"></a>

## UMeshVertexAttributePaintToolBase::SaveBrushConfig

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 629 · prototype

```
void UMeshVertexAttributePaintToolBase::SaveBrushConfig(EMeshVertexAttributePaintToolEditOperation BrushMode)
```

[Разбор связанной реализации](symbols-0259.md#sym-258293)

<a id="sym-258806"></a>

## UMeshVertexAttributePaintToolBase::LoadBrushConfig

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 630 · prototype

```
void UMeshVertexAttributePaintToolBase::LoadBrushConfig(EMeshVertexAttributePaintToolEditOperation BrushMode)
```

[Разбор связанной реализации](symbols-0259.md#sym-258294)

<a id="sym-258807"></a>

## UMeshVertexAttributePaintToolBase::SharesBrushPropertiesChanges

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 632 · function

```
bool UMeshVertexAttributePaintToolBase::SharesBrushPropertiesChanges() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 632–632

```
632 Возвращает false
```

<a id="sym-258808"></a>

## UMeshVertexAttributePaintToolBase::InitializeIndicator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 633 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::InitializeIndicator()
```

[Разбор связанной реализации](symbols-0259.md#sym-258245)

<a id="sym-258809"></a>

## UMeshVertexAttributePaintToolBase::EnableValuePicker

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 636 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::EnableValuePicker(bool bEnable)
```

[Разбор связанной реализации](symbols-0259.md#sym-258255)

<a id="sym-258810"></a>

## UMeshVertexAttributePaintToolBase::IsValuePickerEnabled

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 637 · prototype

```
UE_API bool UMeshVertexAttributePaintToolBase::IsValuePickerEnabled() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258256)

<a id="sym-258811"></a>

## UMeshVertexAttributePaintToolBase::EnableBrushMirroring

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 639 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::EnableBrushMirroring(bool bEnable)
```

[Разбор связанной реализации](symbols-0259.md#sym-258257)

<a id="sym-258812"></a>

## UMeshVertexAttributePaintToolBase::IsBrushMirroringEnabled

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 640 · prototype

```
UE_API bool UMeshVertexAttributePaintToolBase::IsBrushMirroringEnabled() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258258)

<a id="sym-258813"></a>

## UMeshVertexAttributePaintToolBase::SetMirrorPlaneWidgetVisible

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 642 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::SetMirrorPlaneWidgetVisible(bool bVisible)
```

[Разбор связанной реализации](symbols-0259.md#sym-258259)

<a id="sym-258814"></a>

## UMeshVertexAttributePaintToolBase::IsMirrorPlaneWidgetVisible

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 643 · prototype

```
UE_API bool UMeshVertexAttributePaintToolBase::IsMirrorPlaneWidgetVisible()
```

[Разбор связанной реализации](symbols-0259.md#sym-258260)

<a id="sym-258815"></a>

## UMeshVertexAttributePaintToolBase::IsBrushMirroringInObjectSpace

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 645 · prototype

```
bool UMeshVertexAttributePaintToolBase::IsBrushMirroringInObjectSpace() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258261)

<a id="sym-258816"></a>

## UMeshVertexAttributePaintToolBase::SetMirrorAxis

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 647 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::SetMirrorAxis(EAxis::Type InAxis)
```

[Разбор связанной реализации](symbols-0259.md#sym-258262)

<a id="sym-258817"></a>

## UMeshVertexAttributePaintToolBase::GetMirrorAxis

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 648 · prototype

```
UE_API EAxis::Type UMeshVertexAttributePaintToolBase::GetMirrorAxis() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258263)

<a id="sym-258818"></a>

## UMeshVertexAttributePaintToolBase::InitializeMirrorIndicator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 650 · prototype

```
void UMeshVertexAttributePaintToolBase::InitializeMirrorIndicator()
```

[Разбор связанной реализации](symbols-0259.md#sym-258246)

<a id="sym-258819"></a>

## UMeshVertexAttributePaintToolBase::UpdateMirrorIndicator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 651 · prototype

```
void UMeshVertexAttributePaintToolBase::UpdateMirrorIndicator()
```

[Разбор связанной реализации](symbols-0259.md#sym-258250)

<a id="sym-258820"></a>

## UMeshVertexAttributePaintToolBase::UpdateMirrorPlaneMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 652 · prototype

```
void UMeshVertexAttributePaintToolBase::UpdateMirrorPlaneMesh()
```

[Разбор связанной реализации](symbols-0259.md#sym-258248)

<a id="sym-258821"></a>

## UMeshVertexAttributePaintToolBase::ComputeMirroredFrame

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 653 · prototype

```
UE::Geometry::FFrame3d UMeshVertexAttributePaintToolBase::ComputeMirroredFrame(const UE::Geometry::FFrame3d & InLocalSpaceFrame) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258249)

<a id="sym-258822"></a>

## UMeshVertexAttributePaintToolBase::OnMirrorCommand

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 654 · prototype

```
void UMeshVertexAttributePaintToolBase::OnMirrorCommand()
```

[Разбор связанной реализации](symbols-0259.md#sym-258374)

<a id="sym-258823"></a>

## UMeshVertexAttributePaintToolBase::SetMeshSelectionTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 656 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::SetMeshSelectionTool(EMeshSelectorTool SelectorTool)
```

[Разбор связанной реализации](symbols-0259.md#sym-258264)

<a id="sym-258824"></a>

## UMeshVertexAttributePaintToolBase::GetMeshSelectionTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 657 · prototype

```
UE_API EMeshSelectorTool UMeshVertexAttributePaintToolBase::GetMeshSelectionTool() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258265)

<a id="sym-258825"></a>

## UMeshVertexAttributePaintToolBase::OnSelectionModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 669 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::OnSelectionModified()
```

[Разбор связанной реализации](symbols-0259.md#sym-258332)

<a id="sym-258826"></a>

## UMeshVertexAttributePaintToolBase::GetCurrentWeightValueUnderBrush

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 699 · prototype

```
UE_API float UMeshVertexAttributePaintToolBase::GetCurrentWeightValueUnderBrush() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258360)

<a id="sym-258827"></a>

## UMeshVertexAttributePaintToolBase::GetBrushNearestVertex

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 701 · prototype

```
UE_API int32 UMeshVertexAttributePaintToolBase::GetBrushNearestVertex() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258361)

<a id="sym-258828"></a>

## UMeshVertexAttributePaintToolBase::GetBrushNearestVertexAccurate

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 702 · prototype

```
UE_API int32 UMeshVertexAttributePaintToolBase::GetBrushNearestVertexAccurate() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258362)

<a id="sym-258829"></a>

## UMeshVertexAttributePaintToolBase::GetAverageWeightValueFromSelection

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 703 · prototype

```
UE_API float UMeshVertexAttributePaintToolBase::GetAverageWeightValueFromSelection() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258363)

<a id="sym-258830"></a>

## UMeshVertexAttributePaintToolBase::UpdateROI

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 714 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::UpdateROI(const FSculptBrushStamp & CurrentStamp,int32 BrushTriangleID)
```

[Разбор связанной реализации](symbols-0259.md#sym-258304)

<a id="sym-258831"></a>

## UMeshVertexAttributePaintToolBase::UpdateStampPosition

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 716 · prototype

```
UE_API bool UMeshVertexAttributePaintToolBase::UpdateStampPosition(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0259.md#sym-258308)

<a id="sym-258832"></a>

## UMeshVertexAttributePaintToolBase::ApplyStamp

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 717 · prototype

```
UE_API bool UMeshVertexAttributePaintToolBase::ApplyStamp(const FSculptBrushStamp & InStamp)
```

[Разбор связанной реализации](symbols-0259.md#sym-258309)

<a id="sym-258833"></a>

## UMeshVertexAttributePaintToolBase::ComputeStampFalloffAtVertex

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 725 · prototype

```
UE_API float UMeshVertexAttributePaintToolBase::ComputeStampFalloffAtVertex(const FSculptBrushStamp & Stamp,const FVector3d & VertexPos)
```

[Разбор связанной реализации](symbols-0259.md#sym-258311)

<a id="sym-258834"></a>

## UMeshVertexAttributePaintToolBase::FullUpdateOctree

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 728 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::FullUpdateOctree()
```

Реализация для этой записи пока не установлена.

<a id="sym-258835"></a>

## UMeshVertexAttributePaintToolBase::UpdateBrushType

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 730 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::UpdateBrushType(EMeshVertexAttributePaintToolEditOperation EditOperation)
```

[Разбор связанной реализации](symbols-0259.md#sym-258366)

<a id="sym-258836"></a>

## UMeshVertexAttributePaintToolBase::UpdateBrushPosition

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 731 · prototype

```
UE_API bool UMeshVertexAttributePaintToolBase::UpdateBrushPosition(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0259.md#sym-258341)

<a id="sym-258837"></a>

## UMeshVertexAttributePaintToolBase::SyncMeshWithWeightBuffer

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 739 · prototype

```
UE_API bool UMeshVertexAttributePaintToolBase::SyncMeshWithWeightBuffer()
```

[Разбор связанной реализации](symbols-0259.md#sym-258312)

<a id="sym-258838"></a>

## UMeshVertexAttributePaintToolBase::SyncWeightBufferWithMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 740 · prototype

```
UE_API bool UMeshVertexAttributePaintToolBase::SyncWeightBufferWithMesh()
```

[Разбор связанной реализации](symbols-0259.md#sym-258313)

<a id="sym-258839"></a>

## UMeshVertexAttributePaintToolBase::BeginChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 743 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::BeginChange()
```

[Разбор связанной реализации](symbols-0259.md#sym-258354)

<a id="sym-258840"></a>

## UMeshVertexAttributePaintToolBase::EndChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 744 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::EndChange()
```

[Разбор связанной реализации](symbols-0259.md#sym-258355)

<a id="sym-258841"></a>

## UMeshVertexAttributePaintToolBase::CancelChange

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 745 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::CancelChange()
```

[Разбор связанной реализации](symbols-0259.md#sym-258357)

<a id="sym-258842"></a>

## UMeshVertexAttributePaintToolBase::PrecomputeSeamEdges

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 749 · prototype

```
UE_API void UMeshVertexAttributePaintToolBase::PrecomputeSeamEdges()
```

[Разбор связанной реализации](symbols-0259.md#sym-258358)

<a id="sym-258843"></a>

## UMeshVertexAttributePaintToolBase::ShowWorkPlane

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 754 · function

```
bool UMeshVertexAttributePaintToolBase::ShowWorkPlane() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 754–754

```
754 Возвращает false
```

<a id="sym-258844"></a>

## UMeshVertexAttributePaintToolBase::UpdateVertexColorOverlay

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 762 · prototype

```
void UMeshVertexAttributePaintToolBase::UpdateVertexColorOverlay(const TSet<int32> * TrianglesToUpdate=nullptr)
```

[Разбор связанной реализации](symbols-0259.md#sym-258370)

<a id="sym-258845"></a>

## UMeshVertexAttributePaintToolBase::FMirrorData::EnsureMirrorDataIsUpdated

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 773 · prototype

```
void UMeshVertexAttributePaintToolBase::FMirrorData::EnsureMirrorDataIsUpdated(const FDynamicMesh3 & Mesh,EAxis::Type InMirrorAxis,EMeshVertexAttributePaintToolMirrorDirection InMirrorDirection,bool bInObjectSpace)
```

[Разбор связанной реализации](symbols-0259.md#sym-258379)

Комментарий исходника

```
lazily updates the mirror data tables for the current skeleton/mesh/mirror plane
```

<a id="sym-258846"></a>

## UMeshVertexAttributePaintToolBase::FMirrorData::FindMirroredIndices

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 775 · prototype

```
void UMeshVertexAttributePaintToolBase::FMirrorData::FindMirroredIndices(const FDynamicMesh3 & Mesh,const TArray<int32> & SelectedVertices,TArray<int32> & OutVerticesToUpdate)
```

[Разбор связанной реализации](symbols-0259.md#sym-258381)

<a id="sym-258847"></a>

## UMeshVertexAttributePaintToolBase::FMirrorData::IsPointOnTargetMirrorSide

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/MeshVertexAttributePaintToolBase.h, строка 779 · prototype

```
bool UMeshVertexAttributePaintToolBase::FMirrorData::IsPointOnTargetMirrorSide(const FVector & InPoint) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258378)

Комментарий исходника

```
return true if the point lies on the TARGET side of the mirror plane
```

<a id="sym-258848"></a>

## UShapeSprayToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ShapeSprayTool.h, строка 22 · prototype

```
UE_API UMeshSurfacePointTool * UShapeSprayToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258382)

<a id="sym-258849"></a>

## UShapeSprayToolProperties::UShapeSprayToolProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ShapeSprayTool.h, строка 34 · prototype

```
UE_API UShapeSprayToolProperties::UShapeSprayToolProperties()
```

[Разбор связанной реализации](symbols-0259.md#sym-258383)

<a id="sym-258850"></a>

## UShapeSprayTool::UShapeSprayTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ShapeSprayTool.h, строка 69 · prototype

```
UE_API UShapeSprayTool::UShapeSprayTool()
```

[Разбор связанной реализации](symbols-0259.md#sym-258384)

<a id="sym-258851"></a>

## UShapeSprayTool::SetWorld

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ShapeSprayTool.h, строка 71 · prototype

```
UE_API void UShapeSprayTool::SetWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0259.md#sym-258385)

<a id="sym-258852"></a>

## UShapeSprayTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ShapeSprayTool.h, строка 75 · prototype

```
UE_API void UShapeSprayTool::Setup()
```

[Разбор связанной реализации](symbols-0259.md#sym-258386)

<a id="sym-258853"></a>

## UShapeSprayTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ShapeSprayTool.h, строка 76 · prototype

```
UE_API void UShapeSprayTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0259.md#sym-258387)

<a id="sym-258854"></a>

## UShapeSprayTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ShapeSprayTool.h, строка 78 · function

```
bool UShapeSprayTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-258855"></a>

## UShapeSprayTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ShapeSprayTool.h, строка 79 · function

```
bool UShapeSprayTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-258856"></a>

## UShapeSprayTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ShapeSprayTool.h, строка 80 · prototype

```
UE_API bool UShapeSprayTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258394)

<a id="sym-258857"></a>

## UShapeSprayTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ShapeSprayTool.h, строка 82 · prototype

```
UE_API void UShapeSprayTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0259.md#sym-258388)

<a id="sym-258858"></a>

## UShapeSprayTool::OnBeginDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ShapeSprayTool.h, строка 85 · prototype

```
UE_API void UShapeSprayTool::OnBeginDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0259.md#sym-258389)

Комментарий исходника

```
UMeshSurfacePointTool API
```

<a id="sym-258859"></a>

## UShapeSprayTool::OnUpdateDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ShapeSprayTool.h, строка 86 · prototype

```
UE_API void UShapeSprayTool::OnUpdateDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0259.md#sym-258390)

<a id="sym-258860"></a>

## UShapeSprayTool::OnEndDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ShapeSprayTool.h, строка 87 · prototype

```
UE_API void UShapeSprayTool::OnEndDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0259.md#sym-258392)

<a id="sym-258861"></a>

## UShapeSprayTool::UpdateShapeMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ShapeSprayTool.h, строка 102 · prototype

```
UE_API void UShapeSprayTool::UpdateShapeMesh()
```

[Разбор связанной реализации](symbols-0259.md#sym-258393)

<a id="sym-258862"></a>

## UShapeSprayTool::SplatShape

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ShapeSprayTool.h, строка 103 · prototype

```
UE_API void UShapeSprayTool::SplatShape(const UE::Geometry::FFrame3d & LocalFrame,double Scale,UE::Geometry::FDynamicMesh3 * TargetMesh)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 163](symbols-0259.md#sym-258390)

<a id="sym-258863"></a>

## UShapeSprayTool::EmitResult

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/ShapeSprayTool.h, строка 108 · prototype

```
UE_API void UShapeSprayTool::EmitResult()
```

[Разбор связанной реализации](symbols-0259.md#sym-258395)

<a id="sym-258864"></a>

## USkeletalMeshVertexAttributePaintToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.h, строка 29 · prototype

```
UE_API bool USkeletalMeshVertexAttributePaintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258396)

<a id="sym-258865"></a>

## USkeletalMeshVertexAttributePaintToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.h, строка 30 · prototype

```
UE_API UMeshSurfacePointTool * USkeletalMeshVertexAttributePaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258397)

<a id="sym-258866"></a>

## USkeletalMeshVertexAttributePaintToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.h, строка 31 · prototype

```
UE_API const FToolTargetTypeRequirements & USkeletalMeshVertexAttributePaintToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258398)

<a id="sym-258867"></a>

## USkeletalMeshVertexAttributePaintToolProperties::GetAttributeNames

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.h, строка 50 · function

```
const TArray<FString> & USkeletalMeshVertexAttributePaintToolProperties::GetAttributeNames()
```

Границы Ctags · строки 50–50

```
50 Возвращает Attributes
```

<a id="sym-258868"></a>

## USkeletalMeshVertexAttributePaintToolProperties::Initialize

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.h, строка 55 · prototype

```
UE_API void USkeletalMeshVertexAttributePaintToolProperties::Initialize(const TArray<FName> & AttributeNames,bool bInitialize=false)
```

[Разбор связанной реализации](symbols-0259.md#sym-258399)

<a id="sym-258869"></a>

## USkeletalMeshVertexAttributePaintToolProperties::GetSelectedAttributeIndex

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.h, строка 57 · prototype

```
UE_API int32 USkeletalMeshVertexAttributePaintToolProperties::GetSelectedAttributeIndex()
```

[Разбор связанной реализации](symbols-0259.md#sym-258400)

<a id="sym-258870"></a>

## USkeletalMeshVertexAttributePaintTool::SetupToolMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.h, строка 78 · prototype

```
UE_API bool USkeletalMeshVertexAttributePaintTool::SetupToolMesh(UE::Geometry::FDynamicMesh3 & InOutToolMesh,int32 & OutInitialAttributeIndex)
```

[Разбор связанной реализации](symbols-0259.md#sym-258401)

<a id="sym-258871"></a>

## USkeletalMeshVertexAttributePaintTool::CommitToolMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.h, строка 79 · prototype

```
UE_API void USkeletalMeshVertexAttributePaintTool::CommitToolMesh(UE::Geometry::FDynamicMesh3 & InToolMesh)
```

[Разбор связанной реализации](symbols-0259.md#sym-258402)

<a id="sym-258872"></a>

## USkeletalMeshVertexAttributePaintTool::UpdatePreview

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.h, строка 80 · prototype

```
UE_API void USkeletalMeshVertexAttributePaintTool::UpdatePreview(const TSet<int32> * TrianglesToUpdate=nullptr,const TArray<int32> * VerticesToUpdate=nullptr)
```

[Разбор связанной реализации](symbols-0259.md#sym-258404)

<a id="sym-258873"></a>

## USkeletalMeshVertexAttributePaintTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.h, строка 83 · prototype

```
UE_API void USkeletalMeshVertexAttributePaintTool::Setup()
```

[Разбор связанной реализации](symbols-0259.md#sym-258405)

<a id="sym-258874"></a>

## USkeletalMeshVertexAttributePaintTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.h, строка 84 · prototype

```
UE_API void USkeletalMeshVertexAttributePaintTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0259.md#sym-258408)

<a id="sym-258875"></a>

## USkeletalMeshVertexAttributePaintTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.h, строка 85 · prototype

```
UE_API void USkeletalMeshVertexAttributePaintTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0259.md#sym-258409)

<a id="sym-258876"></a>

## USkeletalMeshVertexAttributePaintTool::IsInputIsolationValidOnOutput

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.h, строка 88 · prototype

```
UE_API bool USkeletalMeshVertexAttributePaintTool::IsInputIsolationValidOnOutput() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258410)

Комментарий исходника

```
ISkeletalMeshGeometryIsolationAwareTool
```

<a id="sym-258877"></a>

## USkeletalMeshVertexAttributePaintTool::GetHotkeyHints

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.h, строка 91 · prototype

```
UE_API void USkeletalMeshVertexAttributePaintTool::GetHotkeyHints(TArray<FHotkeyHint> & OutHints) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258411)

Комментарий исходника

```
IHotkeyHintProvider
```

<a id="sym-258878"></a>

## USkeletalMeshVertexAttributePaintTool::GetComponentSpaceBoneTransforms

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.h, строка 94 · prototype

```
UE_API const TArray<FTransform> & USkeletalMeshVertexAttributePaintTool::GetComponentSpaceBoneTransforms()
```

[Разбор связанной реализации](symbols-0259.md#sym-258412)

<a id="sym-258879"></a>

## USkeletalMeshVertexAttributePaintTool::GetMorphTargetWeights

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.h, строка 95 · prototype

```
UE_API TMap<FName,float> USkeletalMeshVertexAttributePaintTool::GetMorphTargetWeights()
```

[Разбор связанной реализации](symbols-0259.md#sym-258413)

<a id="sym-258880"></a>

## USkeletalMeshVertexAttributePaintTool::ToggleBoneManipulation

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.h, строка 96 · prototype

```
UE_API void USkeletalMeshVertexAttributePaintTool::ToggleBoneManipulation(bool bEnable)
```

[Разбор связанной реализации](symbols-0259.md#sym-258414)

<a id="sym-258881"></a>

## USkeletalMeshVertexAttributePaintTool::HandlePoseChangeDetectorEvent

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.h, строка 98 · prototype

```
UE_API void USkeletalMeshVertexAttributePaintTool::HandlePoseChangeDetectorEvent(SkeletalMeshToolsHelper::FPoseChangeDetector::FPayload Payload)
```

[Разбор связанной реализации](symbols-0259.md#sym-258415)

<a id="sym-258882"></a>

## USkeletalMeshVertexAttributePaintTool::PosePreviewMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SkeletalMesh/SkeletalMeshVertexAttributePaintTool.h, строка 100 · prototype

```
UE_API void USkeletalMeshVertexAttributePaintTool::PosePreviewMesh(const TArray<FTransform> & ComponentSpaceTransforms,const TMap<FName,float> & MorphTargetWeights,const TSet<int32> * TrianglesToUpdate=nullptr,const TArray<int32> * VerticesToUpdate=nullptr)
```

[Разбор связанной реализации](symbols-0259.md#sym-258416)

<a id="sym-258883"></a>

## USubdividePolyToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SubdividePolyTool.h, строка 29 · prototype

```
UE_API USingleSelectionMeshEditingTool * USubdividePolyToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0259.md#sym-258421)

<a id="sym-258884"></a>

## USubdividePolyTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SubdividePolyTool.h, строка 96 · prototype

```
UE_API void USubdividePolyTool::Setup()
```

[Разбор связанной реализации](symbols-0259.md#sym-258426)

<a id="sym-258885"></a>

## USubdividePolyTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SubdividePolyTool.h, строка 97 · prototype

```
UE_API void USubdividePolyTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0259.md#sym-258446)

<a id="sym-258886"></a>

## USubdividePolyTool::HasCancel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SubdividePolyTool.h, строка 99 · function

```
bool USubdividePolyTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 99–99

```
99 Возвращает true
```

<a id="sym-258887"></a>

## USubdividePolyTool::HasAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SubdividePolyTool.h, строка 100 · function

```
bool USubdividePolyTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–100

```
100 Возвращает true
```

<a id="sym-258888"></a>

## USubdividePolyTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SubdividePolyTool.h, строка 101 · prototype

```
UE_API bool USubdividePolyTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258447)

<a id="sym-258889"></a>

## USubdividePolyTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SubdividePolyTool.h, строка 103 · prototype

```
UE_API void USubdividePolyTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0259.md#sym-258448)

<a id="sym-258890"></a>

## USubdividePolyTool::CreateOrUpdatePreviewGeometry

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SubdividePolyTool.h, строка 124 · prototype

```
UE_API void USubdividePolyTool::CreateOrUpdatePreviewGeometry()
```

[Разбор связанной реализации](symbols-0259.md#sym-258443)

<a id="sym-258891"></a>

## USubdividePolyTool::CheckGroupTopology

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SubdividePolyTool.h, строка 128 · prototype

```
UE_API bool USubdividePolyTool::CheckGroupTopology(FText & Message)
```

[Разбор связанной реализации](symbols-0259.md#sym-258422)

Комментарий исходника

```
Determine if the mesh group topology can be used for Catmull-Clark or Bilinear subdivision. If not, we can only
Loop subdivision on the original triangle mesh.
```

<a id="sym-258892"></a>

## USubdividePolyTool::CapSubdivisionLevel

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SubdividePolyTool.h, строка 130 · prototype

```
UE_API void USubdividePolyTool::CapSubdivisionLevel(ESubdivisionScheme Scheme,int DesiredLevel)
```

[Разбор связанной реализации](symbols-0259.md#sym-258423)

<a id="sym-258893"></a>

## USubdividePolyTool::GetSubdivisionSchemeToUse

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SubdividePolyTool.h, строка 133 · prototype

```
UE_API ESubdivisionScheme USubdividePolyTool::GetSubdivisionSchemeToUse()
```

[Разбор связанной реализации](symbols-0259.md#sym-258424)

<a id="sym-258894"></a>

## USubdividePolyTool::UpdateDisplayedMessage

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/SubdividePolyTool.h, строка 136 · prototype

```
UE_API void USubdividePolyTool::UpdateDisplayedMessage()
```

[Разбор связанной реализации](symbols-0259.md#sym-258425)

<a id="sym-258895"></a>

## UVoxelCSGMeshesTool::UVoxelCSGMeshesTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/VoxelCSGMeshesTool.h, строка 71 · function

```
UVoxelCSGMeshesTool::UVoxelCSGMeshesTool()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-258896"></a>

## UVoxelCSGMeshesTool::SetupProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/VoxelCSGMeshesTool.h, строка 75 · prototype

```
UE_API void UVoxelCSGMeshesTool::SetupProperties()
```

[Разбор связанной реализации](symbols-0259.md#sym-258449)

<a id="sym-258897"></a>

## UVoxelCSGMeshesTool::SaveProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/VoxelCSGMeshesTool.h, строка 76 · prototype

```
UE_API void UVoxelCSGMeshesTool::SaveProperties()
```

[Разбор связанной реализации](symbols-0259.md#sym-258450)

<a id="sym-258898"></a>

## UVoxelCSGMeshesTool::GetCreatedAssetName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/VoxelCSGMeshesTool.h, строка 78 · prototype

```
UE_API FString UVoxelCSGMeshesTool::GetCreatedAssetName() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258453)

<a id="sym-258899"></a>

## UVoxelCSGMeshesTool::GetActionName

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/VoxelCSGMeshesTool.h, строка 79 · prototype

```
UE_API FText UVoxelCSGMeshesTool::GetActionName() const
```

[Разбор связанной реализации](symbols-0259.md#sym-258454)

<a id="sym-258900"></a>

## UVoxelCSGMeshesTool::ConvertInputsAndSetPreviewMaterials

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/VoxelCSGMeshesTool.h, строка 81 · prototype

```
UE_API void UVoxelCSGMeshesTool::ConvertInputsAndSetPreviewMaterials(bool bSetPreviewMesh)
```

[Разбор связанной реализации](symbols-0259.md#sym-258451)

<a id="sym-258901"></a>

## UVoxelCSGMeshesTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/VoxelCSGMeshesTool.h, строка 84 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UVoxelCSGMeshesTool::MakeNewOperator()
```

Комментарий исходника

```
IDynamicMeshOperatorFactory API
```

<a id="sym-258902"></a>

## UVoxelCSGMeshesTool::KeepCollisionFrom

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/VoxelCSGMeshesTool.h, строка 89 · function

```
bool UVoxelCSGMeshesTool::KeepCollisionFrom(int32 TargetIdx) const
```

AST · строки 89–100

```
91 Если (CSGProps->Operation == EVoxelCSGOperation::DifferenceAB)
93   Возвращает TargetIdx == 0
95 Иначе
95   Если (CSGProps->Operation == EVoxelCSGOperation::DifferenceBA)
97     Возвращает TargetIdx == 1
99 Возвращает true
```

<a id="sym-258903"></a>

## UVoxelCSGMeshesToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/VoxelCSGMeshesTool.h, строка 114 · function

```
UMultiSelectionMeshEditingTool * UVoxelCSGMeshesToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 114–117

```
116 Возвращает NewObject<UVoxelCSGMeshesTool>(SceneState.ToolManager)
```

<a id="sym-258904"></a>

## UVoxelCSGMeshesToolBuilder::MaxComponentsSupported

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/VoxelCSGMeshesTool.h, строка 119 · function

```
TOptional<int32> UVoxelCSGMeshesToolBuilder::MaxComponentsSupported() const
```

AST · строки 119–119

```
119 Возвращает 2
```

<a id="sym-258905"></a>

## UVoxelCSGMeshesToolBuilder::MinComponentsSupported

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsEditorOnlyExp/Public/VoxelCSGMeshesTool.h, строка 120 · function

```
int32 UVoxelCSGMeshesToolBuilder::MinComponentsSupported() const
```

AST · строки 120–120

```
120 Возвращает 2
```

<a id="sym-258906"></a>

## UAddPatchToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AddPatchTool.cpp, строка 33 · function

```
bool UAddPatchToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–36

```
35 Возвращает true
```

<a id="sym-258907"></a>

## UAddPatchToolBuilder::BuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AddPatchTool.cpp, строка 38 · function

```
UInteractiveTool * UAddPatchToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 38–43

```
40 Объявляет — UAddPatchTool* NewTool = NewObject<UAddPatchTool>(SceneState.ToolManager);
41 Вызывает NewTool->SetWorld(SceneState.World)
42 Возвращает NewTool
```

<a id="sym-258908"></a>

## UAddPatchToolProperties::UAddPatchToolProperties

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AddPatchTool.cpp, строка 48 · function

```
UAddPatchToolProperties::UAddPatchToolProperties()
```

AST · строки 48–54

```
50 Записывает в Width значение 10000
51 Записывает в Subdivisions значение 50
52 Записывает в Rotation значение 0
53 Записывает в Shift значение 0.0
```

<a id="sym-258909"></a>

## UAddPatchTool::SetWorld

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AddPatchTool.cpp, строка 56 · function

```
void UAddPatchTool::SetWorld(UWorld * World)
```

Выполняет присваивание this->TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в this->TargetWorld значение World
```

<a id="sym-258910"></a>

## UAddPatchTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AddPatchTool.cpp, строка 61 · function

```
void UAddPatchTool::Setup()
```

AST · строки 61–109

```
63 Вызывает USingleClickTool::Setup()
65 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>(this);
66 Вызывает HoverBehavior->Initialize(this)
67 Вызывает AddInputBehavior(HoverBehavior)
69 Записывает в ShapeSettings значение NewObject<UAddPatchToolProperties>(this)
70 Вызывает AddToolPropertySource(ShapeSettings)
71 Вызывает ShapeSettings->RestoreProperties(this)
73 Записывает в MaterialProperties значение NewObject<UNewMeshMaterialProperties>(this)
74 Вызывает AddToolPropertySource(MaterialProperties)
75 Вызывает MaterialProperties->RestoreProperties(this)
78 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this)
79 Вызывает PreviewMesh->CreateInWorld(TargetWorld, FTransform::Identity)
80 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewMesh, nullptr)
81 Вызывает PreviewMesh->SetVisible(false)
82 Вызывает PreviewMesh->SetMaterial(MaterialProperties->Material.Get())
83 Вызывает GeneratePreviewBaseMesh()
85 Записывает в WorldBounds значение FBox(ForceInit)
86 Перебор — for (const ULevel* Level : TargetWorld->GetLevels())
88   Перебор — for (AActor* Actor : Level->Actors)
90     Если (Actor)
92       Объявляет — FBox ActorBox = Actor->GetComponentsBoundingBox(true);
93       Если (ActorBox.IsValid)
95         Обновляет WorldBounds операцией += с ActorBox
100 Объявляет — float WorldDiag = WorldBounds.GetSize().Size();
101 Если (ShapeSettings->Width > WorldDiag * 0.25)
103   Записывает в ShapeSettings->Width значение WorldDiag * 0.25
106 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartAddPatchTool", "Position the Patch by moving the mouse over the scene. Drop a new instance by Left-clicking."), EToolMessageLevel::UserNotification)
```

<a id="sym-258911"></a>

## UAddPatchTool::Shutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AddPatchTool.cpp, строка 112 · function

```
void UAddPatchTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 112–120

```
114 Вызывает PreviewMesh->SetVisible(false)
115 Вызывает PreviewMesh->Disconnect()
116 Записывает в PreviewMesh значение nullptr
118 Вызывает ShapeSettings->SaveProperties(this)
119 Вызывает MaterialProperties->SaveProperties(this)
```

<a id="sym-258912"></a>

## UAddPatchTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AddPatchTool.cpp, строка 123 · function

```
void UAddPatchTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 123–125

```
124 Пустое тело функции.
```

<a id="sym-258913"></a>

## UAddPatchTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AddPatchTool.cpp, строка 129 · function

```
void UAddPatchTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 129–134

```
131 Вызывает PreviewMesh->EnableWireframe(MaterialProperties->bShowWireframe)
132 Вызывает PreviewMesh->SetMaterial(MaterialProperties->Material.Get())
133 Вызывает GeneratePreviewBaseMesh()
```

<a id="sym-258914"></a>

## UAddPatchTool::BeginHoverSequenceHitTest

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AddPatchTool.cpp, строка 138 · function

```
FInputRayHit UAddPatchTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

Возвращает результат FInputRayHit с аргументами 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает FInputRayHit(0.0f)
```

<a id="sym-258915"></a>

## UAddPatchTool::OnBeginHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AddPatchTool.cpp, строка 143 · function

```
void UAddPatchTool::OnBeginHover(const FInputDeviceRay & DevicePos)
```

Передаёт управление UpdatePreviewPosition с аргументами DevicePos. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает UpdatePreviewPosition(DevicePos)
```

<a id="sym-258916"></a>

## UAddPatchTool::OnUpdateHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AddPatchTool.cpp, строка 148 · function

```
bool UAddPatchTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 148–152

```
150 Вызывает UpdatePreviewPosition(DevicePos)
151 Возвращает true
```

<a id="sym-258917"></a>

## UAddPatchTool::OnEndHover

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AddPatchTool.cpp, строка 154 · function

```
void UAddPatchTool::OnEndHover()
```

AST · строки 154–157

```
155 Пустое тело функции.
```

<a id="sym-258918"></a>

## UAddPatchTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AddPatchTool.cpp, строка 161 · function

```
void UAddPatchTool::OnTick(float DeltaTime)
```

AST · строки 161–169

```
163 Если (bPreviewValid == false)
165   Вызывает UpdatePreviewMesh()
166   Вызывает PreviewMesh->SetVisible(true)
167   Записывает в bPreviewValid значение true
```

<a id="sym-258919"></a>

## UAddPatchTool::UpdatePreviewPosition

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AddPatchTool.cpp, строка 173 · function

```
void UAddPatchTool::UpdatePreviewPosition(const FInputDeviceRay & DeviceClickPos)
```

AST · строки 173–203

```
175 Объявляет — FRay ClickPosWorldRay = DeviceClickPos.WorldRay;
178 Объявляет — FHitResult Result;
179 Объявляет — bool bHit = ToolSceneQueriesUtil::FindNearestVisibleObjectHit(this, Result, ClickPosWorldRay);
180 Если (bHit)
182   Записывает в ShapeFrame значение FFrame3f((FVector3f)Result.ImpactPoint, (FVector3f)Result.ImpactNormal)
187 Записывает в ShapeFrame.Rotation значение FQuaternionf::Identity()
190 Если (ShapeSettings->Rotation != 0)
192   Вызывает ShapeFrame.Rotate(FQuaternionf(ShapeFrame.Z(), ShapeSettings->Rotation, true))
195 Если (bHit == false)
197   Вызывает PreviewMesh->SetVisible(false)
199 Иначе
201   Записывает в bPreviewValid значение false
```

<a id="sym-258920"></a>

## UAddPatchTool::UpdatePreviewMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AddPatchTool.cpp, строка 206 · function

```
void UAddPatchTool::UpdatePreviewMesh()
```

AST · строки 206–267

```
208 Объявляет — FVector3d Direction = FVector3d(0, 0, 1.0);
209 Объявляет — float WorldMaxHeight = WorldBounds.Max.Z;
210 Объявляет — float WorldMinHeight = WorldBounds.Min.Z;
211 Объявляет — float WorldHeight = WorldMaxHeight - WorldMinHeight;
213 Объявляет — FDynamicMesh3 Projected(*BaseMesh);
215 Объявляет — FTransform MoveTransform = ShapeFrame.ToFTransform();
217 Объявляет — FFrame3d RayFrame(MoveTransform);
218 Записывает в RayFrame.Origin.Z значение WorldMaxHeight + 100.0f
220 Объявляет — TSet<int> Misses;
221 Объявляет — FCriticalSection MissesLock;
224 Объявляет — int NumVerts = Projected.MaxVertexID();
225 Вызывает ParallelFor(NumVerts, [this, &Misses, &MissesLock, &Projected, RayFrame, WorldMinHeight, Direction, MoveTransform](int vid) { FVector3d Pos = Projected.GetVertex(vid); Pos = RayFrame.FromFramePoint(Pos); FVector RayStart = (FVector)Pos; FVector RayEnd = RayStart; RayEnd.Z = WorldMinHeight; FHitResult Result; bool bHit = ToolSceneQueriesUtil::FindNearestVisibleObjectHit(this, Result, RayStart, RayEnd); if (bHit) { FVector3d HitPoint = (FVector3d)Result.ImpactPoint + (double)ShapeSettings->Shift * Direction; FVector HitPosWorld = (FVector)HitPoint; FVector HitPosLocal = MoveTransform.InverseTransformPosition(HitPosWorld); Projected.SetVertex(vid, (FVector3d)HitPosLocal); } else { MissesLock.Lock(); Misses.Add(vid); MissesLock.Unlock(); } })
249 Объявляет — TArray<int> RemoveTris;
250 Перебор — for (int tid : Projected.TriangleIndicesItr())
252   Объявляет — FIndex3i Tri = Projected.GetTriangle(tid);
253   Если (Misses.Contains(Tri.A) || Misses.Contains(Tri.B) || Misses.Contains(Tri.C))
255     Вызывает RemoveTris.Add(tid)
259 Вызывает FMeshNormals::QuickComputeVertexNormals(Projected)
261 Объявляет — FDynamicMeshEditor Editor(&Projected);
262 Вызывает Editor.RemoveTriangles(RemoveTris, false)
263 Вызывает PreviewMesh->UpdatePreview(&Projected)
264 Вызывает PreviewMesh->SetTransform(MoveTransform)
266 Вызывает PreviewMesh->SetVisible(true)
```

<a id="sym-258921"></a>

## UAddPatchTool::UpdatePreviewMesh::__anon4615f9b00102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AddPatchTool.cpp, строка 226 · function

```
UAddPatchTool::UpdatePreviewMesh::__anon4615f9b00102(int vid)
```

Лямбда AST · строки 226–247

```
225 Захват лямбды — [this, &Misses, &MissesLock, &Projected, RayFrame, WorldMinHeight, Direction, MoveTransform]
227 Объявляет — FVector3d Pos = Projected.GetVertex(vid);
228 Записывает в Pos значение RayFrame.FromFramePoint(Pos)
229 Объявляет — FVector RayStart = (FVector)Pos;
230 Объявляет — FVector RayEnd = RayStart;
230 Записывает в RayEnd.Z значение WorldMinHeight
232 Объявляет — FHitResult Result;
233 Объявляет — bool bHit = ToolSceneQueriesUtil::FindNearestVisibleObjectHit(this, Result, RayStart, RayEnd);
234 Если (bHit)
236   Объявляет — FVector3d HitPoint = (FVector3d)Result.ImpactPoint + (double)ShapeSettings->Shift * Direction;
237   Объявляет — FVector HitPosWorld = (FVector)HitPoint;
238   Объявляет — FVector HitPosLocal = MoveTransform.InverseTransformPosition(HitPosWorld);
239   Вызывает Projected.SetVertex(vid, (FVector3d)HitPosLocal)
241 Иначе
243   Вызывает MissesLock.Lock()
244   Вызывает Misses.Add(vid)
245   Вызывает MissesLock.Unlock()
```

<a id="sym-258922"></a>

## UAddPatchTool::GeneratePreviewBaseMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AddPatchTool.cpp, строка 271 · function

```
void UAddPatchTool::GeneratePreviewBaseMesh()
```

AST · строки 271–294

```
273 Записывает в BaseMesh значение MakeUnique<FDynamicMesh3>()
274 Вызывает GeneratePlane(BaseMesh.Get())
276 Если (MaterialProperties->UVScale != 1.0 || MaterialProperties->bWorldSpaceUVScale)
278   Объявляет — FDynamicMeshEditor Editor(BaseMesh.Get());
279   Объявляет — float WorldUnitsInMetersFactor = MaterialProperties->bWorldSpaceUVScale ? .01f : 1.0f;
280   Вызывает Editor.RescaleAttributeUVs(MaterialProperties->UVScale * WorldUnitsInMetersFactor, MaterialProperties->bWorldSpaceUVScale)
284 Объявляет — FAxisAlignedBox3d Bounds = BaseMesh->GetBounds(true);
285 Объявляет — FVector3d TargetOrigin = Bounds.Center();
286 Перебор — for (int vid : BaseMesh->VertexIndicesItr())
288   Объявляет — FVector3d Pos = BaseMesh->GetVertex(vid);
289   Обновляет Pos операцией -= с TargetOrigin
290   Вызывает BaseMesh->SetVertex(vid, Pos)
293 Вызывает PreviewMesh->UpdatePreview(BaseMesh.Get())
```

<a id="sym-258923"></a>

## UAddPatchTool::OnClicked

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AddPatchTool.cpp, строка 297 · function

```
void UAddPatchTool::OnClicked(const FInputDeviceRay & DeviceClickPos)
```

AST · строки 297–318

```
299 Объявляет — const FDynamicMesh3* CurMesh = PreviewMesh->GetPreviewDynamicMesh();
300 Объявляет — FTransform3d CurTransform(PreviewMesh->GetTransform());
301 Объявляет — UMaterialInterface* Material = PreviewMesh->GetMaterial();
302 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("AddPatchToolTransactionName", "Add Patch Mesh"))
304 Объявляет — FCreateMeshObjectParams NewMeshObjectParams;
305 Записывает в NewMeshObjectParams.TargetWorld значение TargetWorld
306 Записывает в NewMeshObjectParams.Transform значение (FTransform)CurTransform
307 Записывает в NewMeshObjectParams.BaseName значение TEXT("Patch")
308 Вызывает NewMeshObjectParams.Materials.Add(Material)
309 Вызывает NewMeshObjectParams.SetMesh(CurMesh)
310 Объявляет — FCreateMeshObjectResult Result = UE::Modeling::CreateMeshObject(GetToolManager(), MoveTemp(NewMeshObjectParams));
311 Если (Result.IsOK() && Result.NewActor != nullptr)
314   Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), Result.NewActor)
317 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-258924"></a>

## UAddPatchTool::GeneratePlane

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AddPatchTool.cpp, строка 324 · function

```
void UAddPatchTool::GeneratePlane(FDynamicMesh3 * OutMesh)
```

AST · строки 324–331

```
326 Объявляет — FRectangleMeshGenerator RectGen;
327 Записывает в RectGen.Width значение RectGen.Height = ShapeSettings->Width
328 Записывает в RectGen.WidthVertexCount значение RectGen.HeightVertexCount = ShapeSettings->Subdivisions + 2
329 Вызывает RectGen.Generate()
330 Вызывает OutMesh->Copy(&RectGen)
```

<a id="sym-258925"></a>

## UAlignObjectsToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 29 · function

```
const FToolTargetTypeRequirements & UAlignObjectsToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 29–35

```
31 Объявляет — static FToolTargetTypeRequirements TypeRequirements( UPrimitiveComponentBackedTarget::StaticClass() );
34 Возвращает TypeRequirements
```

<a id="sym-258926"></a>

## UAlignObjectsToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 37 · function

```
bool UAlignObjectsToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 37–40

```
39 Возвращает SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements()) >= 2
```

<a id="sym-258927"></a>

## UAlignObjectsToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 42 · function

```
UMultiSelectionMeshEditingTool * UAlignObjectsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 42–45

```
44 Возвращает NewObject<UAlignObjectsTool>(SceneState.ToolManager)
```

<a id="sym-258928"></a>

## UAlignObjectsTool::UAlignObjectsTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 51 · function

```
UAlignObjectsTool::UAlignObjectsTool()
```

AST · строки 51–53

```
52 Пустое тело функции.
```

<a id="sym-258929"></a>

## UAlignObjectsTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 56 · function

```
void UAlignObjectsTool::Setup()
```

AST · строки 56–74

```
58 Вызывает UInteractiveTool::Setup()
60 Объявляет — UClickDragInputBehavior* ClickDragBehavior = NewObject<UClickDragInputBehavior>(this);
61 Вызывает ClickDragBehavior->Initialize(this)
62 Вызывает AddInputBehavior(ClickDragBehavior)
64 Записывает в AlignProps значение NewObject<UAlignObjectsToolProperties>()
65 Вызывает AlignProps->RestoreProperties(this)
66 Вызывает AddToolPropertySource(AlignProps)
68 Вызывает Precompute()
70 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Align"))
71 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "This Tool aligns the Pivots or Bounding Boxes of the input Objects."), EToolMessageLevel::UserNotification)
```

<a id="sym-258930"></a>

## UAlignObjectsTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 78 · function

```
void UAlignObjectsTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 78–101

```
80 Вызывает AlignProps->SaveProperties(this)
83 Перебор — for (const FAlignInfo& Align : ComponentInfo)
85   Вызывает Align.Component->SetWorldTransform(Align.SavedTransform)
88 Если (ShutdownType == EToolShutdownType::Accept)
90   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("AlignObjectsTransactionName", "Align Objects"))
92   Перебор — for (const FAlignInfo& Align : ComponentInfo)
94     Вызывает Align.Component->Modify()
96   Записывает в bAlignDirty значение true
97   Вызывает UpdateAlignment()
99   Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-258931"></a>

## UAlignObjectsTool::OnTick

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 106 · function

```
void UAlignObjectsTool::OnTick(float DeltaTime)
```

AST · строки 106–113

```
108 Если (bAlignDirty)
110   Вызывает UpdateAlignment()
111   Записывает в bAlignDirty значение false
```

<a id="sym-258932"></a>

## UAlignObjectsTool::Render

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 115 · function

```
void UAlignObjectsTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 115–117

```
116 Пустое тело функции.
```

<a id="sym-258933"></a>

## UAlignObjectsTool::OnPropertyModified

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 119 · function

```
void UAlignObjectsTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

Выполняет присваивание bAlignDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–122

```
121 Записывает в bAlignDirty значение true
```

<a id="sym-258934"></a>

## UAlignObjectsTool::RegisterActions

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 125 · function

```
void UAlignObjectsTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 125–127

```
126 Пустое тело функции.
```

<a id="sym-258935"></a>

## UAlignObjectsTool::Precompute

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 132 · function

```
void UAlignObjectsTool::Precompute()
```

AST · строки 132–156

```
134 Записывает в PivotBounds значение FAxisAlignedBox3d::Empty()
135 Записывает в CombinedBounds значение FAxisAlignedBox3d::Empty()
136 Записывает в AveragePivot значение FVector3d::Zero()
138 Перебор — for (TObjectPtr<UToolTarget>& Target : Targets)
140   Объявляет — FAlignInfo AlignInfo;
141   Записывает в AlignInfo.Component значение UE::ToolTarget::GetTargetComponent(Target)
142   Записывает в AlignInfo.SavedTransform значение (FTransform) UE::ToolTarget::GetLocalToWorldTransform(Target)
143   Записывает в AlignInfo.WorldTransform значение UE::ToolTarget::GetLocalToWorldTransform(Target)
144   Записывает в AlignInfo.WorldBounds значение FAxisAlignedBox3d(AlignInfo.Component->Bounds.GetBox())
145   Записывает в AlignInfo.WorldPivot значение AlignInfo.WorldTransform.TransformPosition(FVector3d::Zero())
146   Вызывает ComponentInfo.Add(AlignInfo)
148   Вызывает CombinedBounds.Contain(AlignInfo.WorldBounds)
149   Вызывает PivotBounds.Contain(AlignInfo.WorldPivot)
150   Обновляет AveragePivot операцией += с AlignInfo.WorldPivot
153 Обновляет AveragePivot операцией /= с (double)ComponentInfo.Num()
155 Записывает в bAlignDirty значение true
```

<a id="sym-258936"></a>

## GetBoxPoint

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 159 · function

```
FVector3d GetBoxPoint(const FAxisAlignedBox3d & Box,EAlignObjectsBoxPoint BoxPoint)
```

AST · строки 159–194

```
161 Объявляет — FVector3d Point = Box.Center();
162 Выбор ветви — switch(BoxPoint)
164   Ветка default
165   Ветка EAlignObjectsBoxPoint::Center
166     Выходит из ближайшего цикла или switch — break;
168   Ветка EAlignObjectsBoxPoint::Top
169     Записывает в Point.Z значение Box.Max.Z
169     Выходит из ближайшего цикла или switch — break;
171   Ветка EAlignObjectsBoxPoint::Bottom
172     Записывает в Point.Z значение Box.Min.Z
172     Выходит из ближайшего цикла или switch — break;
174   Ветка EAlignObjectsBoxPoint::Left
175     Записывает в Point.Y значение Box.Min.Y
175     Выходит из ближайшего цикла или switch — break;
177   Ветка EAlignObjectsBoxPoint::Right
178     Записывает в Point.Y значение Box.Max.Y
178     Выходит из ближайшего цикла или switch — break;
180   Ветка EAlignObjectsBoxPoint::Front
181     Записывает в Point.X значение Box.Min.X
181     Выходит из ближайшего цикла или switch — break;
183   Ветка EAlignObjectsBoxPoint::Back
184     Записывает в Point.X значение Box.Max.X
184     Выходит из ближайшего цикла или switch — break;
186   Ветка EAlignObjectsBoxPoint::Min
187     Записывает в Point значение Box.Min
187     Выходит из ближайшего цикла или switch — break;
189   Ветка EAlignObjectsBoxPoint::Max
190     Записывает в Point значение Box.Max
190     Выходит из ближайшего цикла или switch — break;
193 Возвращает Point
```

<a id="sym-258937"></a>

## UAlignObjectsTool::UpdateAlignment

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 197 · function

```
void UAlignObjectsTool::UpdateAlignment()
```

AST · строки 197–207

```
199 Если (AlignProps->AlignType == EAlignObjectsAlignTypes::Pivots)
201   Вызывает UpdateAlignment_Pivots()
203 Иначе
203   Если (AlignProps->AlignType == EAlignObjectsAlignTypes::BoundingBoxes)
205     Вызывает UpdateAlignment_BoundingBoxes()
```

<a id="sym-258938"></a>

## UAlignObjectsTool::UpdateAlignment_Pivots

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 212 · function

```
void UAlignObjectsTool::UpdateAlignment_Pivots()
```

AST · строки 212–242

```
214 Объявляет — FVector3d TargetPoint;
215 Если (AlignProps->AlignTo == EAlignObjectsAlignToOptions::FirstSelected)
217   Записывает в TargetPoint значение ComponentInfo[0].WorldPivot
219 Иначе
219   Если (AlignProps->AlignTo == EAlignObjectsAlignToOptions::LastSelected)
221     Записывает в TargetPoint значение ComponentInfo[ComponentInfo.Num()-1].WorldPivot
223   Иначе
225     Записывает в TargetPoint значение GetBoxPoint(PivotBounds, AlignProps->BoxPosition)
228 Перебор — for (const FAlignInfo& AlignObj : ComponentInfo)
230   Объявляет — FVector3d SourcePoint = AlignObj.WorldPivot;
232   Объявляет — FVector3d UseTarget( (AlignProps->bAlignX) ? TargetPoint.X : SourcePoint.X, (AlignProps->bAlignY) ? TargetPoint.Y : SourcePoint.Y, (AlignProps->bAlignZ) ? TargetPoint.Z : SourcePoint.Z);
237   Объявляет — FVector3d Translation = UseTarget - SourcePoint;
238   Объявляет — FTransform3d NewTransform = AlignObj.WorldTransform;
239   Вызывает NewTransform.SetTranslation(NewTransform.GetTranslation() + Translation)
240   Вызывает AlignObj.Component->SetWorldTransform((FTransform)NewTransform)
```

<a id="sym-258939"></a>

## UAlignObjectsTool::UpdateAlignment_BoundingBoxes

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 248 · function

```
void UAlignObjectsTool::UpdateAlignment_BoundingBoxes()
```

AST · строки 248–278

```
250 Объявляет — FVector3d TargetPoint;
251 Если (AlignProps->AlignTo == EAlignObjectsAlignToOptions::FirstSelected)
253   Записывает в TargetPoint значение GetBoxPoint(ComponentInfo[0].WorldBounds, AlignProps->BoxPosition)
255 Иначе
255   Если (AlignProps->AlignTo == EAlignObjectsAlignToOptions::LastSelected)
257     Записывает в TargetPoint значение GetBoxPoint(ComponentInfo[ComponentInfo.Num()-1].WorldBounds, AlignProps->BoxPosition)
259   Иначе
261     Записывает в TargetPoint значение GetBoxPoint(CombinedBounds, AlignProps->BoxPosition)
264 Перебор — for (const FAlignInfo& AlignObj : ComponentInfo)
266   Объявляет — FVector3d SourcePoint = GetBoxPoint(AlignObj.WorldBounds, AlignProps->BoxPosition);
268   Объявляет — FVector3d UseTarget( (AlignProps->bAlignX) ? TargetPoint.X : SourcePoint.X, (AlignProps->bAlignY) ? TargetPoint.Y : SourcePoint.Y, (AlignProps->bAlignZ) ? TargetPoint.Z : SourcePoint.Z);
273   Объявляет — FVector3d Translation = UseTarget - SourcePoint;
274   Объявляет — FTransform3d NewTransform = AlignObj.WorldTransform;
275   Вызывает NewTransform.SetTranslation(NewTransform.GetTranslation() + Translation)
276   Вызывает AlignObj.Component->SetWorldTransform((FTransform)NewTransform)
```

<a id="sym-258940"></a>

## UAlignObjectsTool::CanBeginClickDragSequence

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 283 · function

```
FInputRayHit UAlignObjectsTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

Возвращает результат FInputRayHit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает FInputRayHit()
```

<a id="sym-258941"></a>

## UAlignObjectsTool::OnClickPress

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 288 · function

```
void UAlignObjectsTool::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 288–290

```
289 Пустое тело функции.
```

<a id="sym-258942"></a>

## UAlignObjectsTool::OnClickDrag

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 293 · function

```
void UAlignObjectsTool::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 293–295

```
294 Пустое тело функции.
```

<a id="sym-258943"></a>

## UAlignObjectsTool::OnClickRelease

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 298 · function

```
void UAlignObjectsTool::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 298–300

```
299 Пустое тело функции.
```

<a id="sym-258944"></a>

## UAlignObjectsTool::OnTerminateDragSequence

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/AlignObjectsTool.cpp, строка 302 · function

```
void UAlignObjectsTool::OnTerminateDragSequence()
```

AST · строки 302–304

```
303 Пустое тело функции.
```

<a id="sym-258945"></a>

## UBakeMeshAttributeMapsToolBuilder::GetTargetRequirements

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 51 · function

```
const FToolTargetTypeRequirements & UBakeMeshAttributeMapsToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 51–59

```
53 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMeshDescriptionProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass(), UMaterialProvider::StaticClass() });
58 Возвращает TypeRequirements
```

<a id="sym-258946"></a>

## UBakeMeshAttributeMapsToolBuilder::CanBuildTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 61 · function

```
bool UBakeMeshAttributeMapsToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 61–78

```
63 Объявляет — const int32 NumTargets = SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements());
64 Если (NumTargets == 1 || NumTargets == 2)
66   Объявляет — bool bValidTargets = true;
67   Вызывает SceneState.TargetManager->EnumerateSelectedAndTargetableComponents(SceneState, GetTargetRequirements(), [&bValidTargets](UActorComponent* Component) { UStaticMeshComponent* StaticMesh = Cast<UStaticMeshComponent>(Component); USkeletalMeshComponent* SkeletalMesh = Cast<USkeletalMeshComponent>(Component); UDynamicMeshComponent* DynMesh = Cast<UDynamicMeshComponent>(Component); bValidTargets = bValidTargets && (StaticMesh || SkeletalMesh || DynMesh); })
75   Возвращает bValidTargets
77 Возвращает false
```

<a id="sym-258947"></a>

## UBakeMeshAttributeMapsToolBuilder::CanBuildTool::__anon20bae31c0102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 69 · function

```
UBakeMeshAttributeMapsToolBuilder::CanBuildTool::__anon20bae31c0102(UActorComponent* Component)
```

Лямбда AST · строки 69–74

```
68 Захват лямбды — [&bValidTargets]
70 Объявляет — UStaticMeshComponent* StaticMesh = Cast<UStaticMeshComponent>(Component);
71 Объявляет — USkeletalMeshComponent* SkeletalMesh = Cast<USkeletalMeshComponent>(Component);
72 Объявляет — UDynamicMeshComponent* DynMesh = Cast<UDynamicMeshComponent>(Component);
73 Записывает в bValidTargets значение bValidTargets && (StaticMesh || SkeletalMesh || DynMesh)
```

<a id="sym-258948"></a>

## UBakeMeshAttributeMapsToolBuilder::CreateNewTool

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 80 · function

```
UMultiSelectionMeshEditingTool * UBakeMeshAttributeMapsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 80–83

```
82 Возвращает NewObject<UBakeMeshAttributeMapsTool>(SceneState.ToolManager)
```

<a id="sym-258949"></a>

## UBakeMeshAttributeMapsToolProperties::GetMapPreviewNamesFunc

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 86 · function

```
const TArray<FString> & UBakeMeshAttributeMapsToolProperties::GetMapPreviewNamesFunc()
```

Границы Ctags · строки 86–89

```
88 Возвращает MapPreviewNamesList
```

<a id="sym-258950"></a>

## FMeshMapBakerOp::CalculateResult

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 135 · function

```
void FMeshMapBakerOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 135–317

```
137 Записывает в Baker значение MakeUnique<FMeshMapBaker>()
138 Записывает в Baker->CancelF значение [Progress]() { return Progress && Progress->Cancelled(); }
141 Вызывает Baker->SetTargetMesh(BaseMesh.Get())
142 Вызывает Baker->SetTargetMeshUVLayer(BakeSettings.TargetUVLayer)
143 Вызывает Baker->SetDimensions(BakeSettings.Dimensions)
144 Вызывает Baker->SetProjectionDistance(BakeSettings.ProjectionDistance)
145 Вызывает Baker->SetSamplesPerPixel(BakeSettings.SamplesPerPixel)
146 Вызывает Baker->SetTargetMeshUVCharts(BaseMeshUVCharts.Get())
147 Вызывает Baker->SetTargetMeshTangents(BaseMeshTangents)
148 Если (bIsBakeToSelf)
150   Вызывает Baker->SetCorrespondenceStrategy(FMeshBaseBaker::ECorrespondenceStrategy::Identity)
152 Если (SampleFilterMask)
154   Записывает в Baker->SampleFilterF значение [this](const FVector2i& ImageCoords, const FVector2d& UV, int32 TriID) { const FVector4f Mask = SampleFilterMask->BilinearSampleUV<float>(UV, FVector4f::One()); return (Mask.X + Mask.Y + Mask.Z) / 3; }
161 Объявляет — FMeshBakerDynamicMeshSampler DetailSampler(DetailMesh.Get(), DetailSpatial.Get(), DetailMeshTangents.Get());
162 Вызывает Baker->SetDetailSampler(&DetailSampler)
167 Объявляет — auto InitOcclusionEval = [this](TSharedPtr<FMeshOcclusionMapEvaluator>& Eval) { if (!Eval) { Eval = MakeShared<FMeshOcclusionMapEvaluator>(); Eval->OcclusionType = EMeshOcclusionMapType::None; Eval->NumOcclusionRays = OcclusionSettings.OcclusionRays; Eval->MaxDistance = OcclusionSettings.MaxDistance; Eval->SpreadAngle = OcclusionSettings.SpreadAngle; Eval->BiasAngleDeg = OcclusionSettings.BiasAngle; switch (OcclusionSettings.NormalSpace) { case EBakeNormalSpace::Tangent: Eval->NormalSpace = FMeshOcclusionMapEvaluator::ESpace::Tangent; break; case EBakeNormalSpace::Object: Eval->NormalSpace = FMeshOcclusionMapEvaluator::ESpace::Object; break; } Baker->AddEvaluator(Eval); } };
190 Объявляет — TSharedPtr<FMeshOcclusionMapEvaluator> OcclusionEval;
191 Перебор — for (const EBakeMapType MapType : ENUM_EBAKEMAPTYPE_ALL)
193   Выбор ветви — switch (BakeSettings.BakeMapTypes & MapType)
195     Ветка EBakeMapType::TangentSpaceNormal
197       Объявляет — TSharedPtr<FMeshNormalMapEvaluator> NormalEval = MakeShared<FMeshNormalMapEvaluator>();
198       Вызывает DetailSampler.SetNormalTextureMap(DetailMesh.Get(), IMeshBakerDetailSampler::FBakeDetailNormalTexture(DetailMeshNormalMap.Get(), DetailMeshNormalUVLayer, DetailMeshNormalSpace))
199       Вызывает Baker->AddEvaluator(NormalEval)
200       Выходит из ближайшего цикла или switch — break;
202     Ветка EBakeMapType::AmbientOcclusion
204       Вызывает InitOcclusionEval(OcclusionEval)
205       Обновляет OcclusionEval->OcclusionType операцией |= с EMeshOcclusionMapType::AmbientOcclusion
206       Выходит из ближайшего цикла или switch — break;
208     Ветка EBakeMapType::BentNormal
210       Вызывает InitOcclusionEval(OcclusionEval)
211       Обновляет OcclusionEval->OcclusionType операцией |= с EMeshOcclusionMapType::BentNormal
212       Выходит из ближайшего цикла или switch — break;
214     Ветка EBakeMapType::Curvature
216       Объявляет — TSharedPtr<FMeshCurvatureMapEvaluator> CurvatureEval = MakeShared<FMeshCurvatureMapEvaluator>();
217       Записывает в CurvatureEval->RangeScale значение FMathd::Clamp(CurvatureSettings.RangeMultiplier, 0.0001, 1000.0)
218       Записывает в CurvatureEval->MinRangeScale значение FMathd::Clamp(CurvatureSettings.MinRangeMultiplier, 0.0, 1.0)
219       Записывает в CurvatureEval->UseCurvatureType значение (FMeshCurvatureMapEvaluator::ECurvatureType)CurvatureSettings.CurvatureType
220       Записывает в CurvatureEval->UseColorMode значение (FMeshCurvatureMapEvaluator::EColorMode)CurvatureSettings.ColorMode
221       Записывает в CurvatureEval->UseClampMode значение (FMeshCurvatureMapEvaluator::EClampMode)CurvatureSettings.ClampMode
222       Вызывает Baker->AddEvaluator(CurvatureEval)
223       Выходит из ближайшего цикла или switch — break;
225     Ветка EBakeMapType::ObjectSpaceNormal
227       Объявляет — TSharedPtr<FMeshPropertyMapEvaluator> PropertyEval = MakeShared<FMeshPropertyMapEvaluator>();
228       Записывает в PropertyEval->Property значение EMeshPropertyMapType::Normal
229       Вызывает DetailSampler.SetNormalTextureMap(DetailMesh.Get(), IMeshBakerDetailSampler::FBakeDetailNormalTexture(DetailMeshNormalMap.Get(), DetailMeshNormalUVLayer, DetailMeshNormalSpace))
230       Вызывает Baker->AddEvaluator(PropertyEval)
231       Выходит из ближайшего цикла или switch — break;
233     Ветка EBakeMapType::FaceNormal
235       Объявляет — TSharedPtr<FMeshPropertyMapEvaluator> PropertyEval = MakeShared<FMeshPropertyMapEvaluator>();
236       Записывает в PropertyEval->Property значение EMeshPropertyMapType::FacetNormal
237       Вызывает Baker->AddEvaluator(PropertyEval)
238       Выходит из ближайшего цикла или switch — break;
240     Ветка EBakeMapType::Position
242       Объявляет — TSharedPtr<FMeshPropertyMapEvaluator> PropertyEval = MakeShared<FMeshPropertyMapEvaluator>();
243       Записывает в PropertyEval->Property значение EMeshPropertyMapType::Position
244       Вызывает Baker->AddEvaluator(PropertyEval)
245       Выходит из ближайшего цикла или switch — break;
247     Ветка EBakeMapType::MaterialID
249       Объявляет — TSharedPtr<FMeshPropertyMapEvaluator> PropertyEval = MakeShared<FMeshPropertyMapEvaluator>();
250       Записывает в PropertyEval->Property значение EMeshPropertyMapType::MaterialID
251       Вызывает Baker->AddEvaluator(PropertyEval)
252       Выходит из ближайшего цикла или switch — break;
254     Ветка EBakeMapType::PolyGroupID
256       Объявляет — TSharedPtr<FMeshPropertyMapEvaluator> PropertyEval = MakeShared<FMeshPropertyMapEvaluator>();
257       Записывает в PropertyEval->Property значение EMeshPropertyMapType::PolyGroupID
258       Вызывает Baker->AddEvaluator(PropertyEval)
259       Выходит из ближайшего цикла или switch — break;
261     Ветка EBakeMapType::Height
263       Объявляет — TSharedPtr<FMeshHeightMapEvaluator> HeightEval = MakeShared<FMeshHeightMapEvaluator>();
264       Записывает в HeightEval->RangeMode значение (FMeshHeightMapEvaluator::EHeightRangeMode) HeightSettings.HeightRangeMode
265       Выбор ветви — switch(HeightEval->RangeMode)
267         Ветка FMeshHeightMapEvaluator::EHeightRangeMode::Absolute
268           Записывает в HeightEval->Range значение FInterval1f::MakeFromUnordered(HeightSettings.InnerDistance, HeightSettings.OuterDistance)
269           Выходит из ближайшего цикла или switch — break;
270         Ветка FMeshHeightMapEvaluator::EHeightRangeMode::RelativeBounds
271           Записывает в HeightEval->Range значение FInterval1f::MakeFromUnordered(HeightSettings.InnerBoundsDistance, HeightSettings.OuterBoundsDistance)
272           Выходит из ближайшего цикла или switch — break;
274       Вызывает Baker->AddEvaluator(HeightEval)
275       Выходит из ближайшего цикла или switch — break;
277     Ветка EBakeMapType::UVShell
279       Объявляет — TSharedPtr<FMeshUVShellMapEvaluator> UVShellEval = MakeShared<FMeshUVShellMapEvaluator>();
280       Записывает в UVShellEval->TexelSize значение BakeSettings.Dimensions.GetTexelSize()
281       Записывает в UVShellEval->UVLayer значение UVShellSettings.UVLayer
282       Записывает в UVShellEval->WireframeThickness значение UVShellSettings.WireframeThickness
283       Записывает в UVShellEval->WireframeColor значение UVShellSettings.WireframeColor
284       Записывает в UVShellEval->ShellColor значение UVShellSettings.ShellColor
285       Записывает в UVShellEval->BackgroundColor значение UVShellSettings.BackgroundColor
286       Вызывает Baker->AddEvaluator(UVShellEval)
287       Выходит из ближайшего цикла или switch — break;
289     Ветка EBakeMapType::VertexColor
291       Объявляет — TSharedPtr<FMeshPropertyMapEvaluator> PropertyEval = MakeShared<FMeshPropertyMapEvaluator>();
292       Записывает в PropertyEval->Property значение EMeshPropertyMapType::VertexColor
293       Вызывает Baker->AddEvaluator(PropertyEval)
294       Выходит из ближайшего цикла или switch — break;
296     Ветка EBakeMapType::Texture
298       Объявляет — TSharedPtr<FMeshResampleImageEvaluator> TextureEval = MakeShared<FMeshResampleImageEvaluator>();
299       Вызывает DetailSampler.SetTextureMap(DetailMesh.Get(), IMeshBakerDetailSampler::FBakeDetailTexture(TextureImage.Get(), TextureSettings.UVLayer))
300       Вызывает Baker->AddEvaluator(TextureEval)
301       Выходит из ближайшего цикла или switch — break;
303     Ветка EBakeMapType::MultiTexture
305       Объявляет — TSharedPtr<FMeshMultiResampleImageEvaluator> TextureEval = MakeShared<FMeshMultiResampleImageEvaluator>();
306       Записывает в TextureEval->DetailUVLayer значение MultiTextureSettings.UVLayer
307       Записывает в TextureEval->MultiTextures значение MaterialIDTextures
308       Вызывает Baker->AddEvaluator(TextureEval)
309       Выходит из ближайшего цикла или switch — break;
311     Ветка default
312       Выходит из ближайшего цикла или switch — break;
315 Вызывает Baker->Bake()
316 Вызывает SetResult(MoveTemp(Baker))
```

<a id="sym-258951"></a>

## FMeshMapBakerOp::CalculateResult::__anon20bae31c0202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 138 · function

```
FMeshMapBakerOp::CalculateResult::__anon20bae31c0202()
```

Лямбда AST · строки 138–140

```
138 Захват лямбды — [Progress]
139 Возвращает Progress && Progress->Cancelled()
```

<a id="sym-258952"></a>

## FMeshMapBakerOp::CalculateResult::__anon20bae31c0302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 155 · function

```
FMeshMapBakerOp::CalculateResult::__anon20bae31c0302(const FVector2i& ImageCoords, const FVector2d& UV, int32 TriID)
```

Лямбда AST · строки 155–158

```
154 Захват лямбды — [this]
156 Объявляет — const FVector4f Mask = SampleFilterMask->BilinearSampleUV<float>(UV, FVector4f::One());
157 Возвращает (Mask.X + Mask.Y + Mask.Z) / 3
```

<a id="sym-258953"></a>

## FMeshMapBakerOp::CalculateResult::__anon20bae31c0402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 168 · function

```
FMeshMapBakerOp::CalculateResult::__anon20bae31c0402(TSharedPtr<FMeshOcclusionMapEvaluator>& Eval)
```

Лямбда AST · строки 168–188

```
167 Захват лямбды — [this]
169 Если (!Eval)
171   Записывает в Eval значение MakeShared<FMeshOcclusionMapEvaluator>()
172   Записывает в Eval->OcclusionType значение EMeshOcclusionMapType::None
173   Записывает в Eval->NumOcclusionRays значение OcclusionSettings.OcclusionRays
174   Записывает в Eval->MaxDistance значение OcclusionSettings.MaxDistance
175   Записывает в Eval->SpreadAngle значение OcclusionSettings.SpreadAngle
176   Записывает в Eval->BiasAngleDeg значение OcclusionSettings.BiasAngle
177   Выбор ветви — switch (OcclusionSettings.NormalSpace)
179     Ветка EBakeNormalSpace::Tangent
180       Записывает в Eval->NormalSpace значение FMeshOcclusionMapEvaluator::ESpace::Tangent
181       Выходит из ближайшего цикла или switch — break;
182     Ветка EBakeNormalSpace::Object
183       Записывает в Eval->NormalSpace значение FMeshOcclusionMapEvaluator::ESpace::Object
184       Выходит из ближайшего цикла или switch — break;
186   Вызывает Baker->AddEvaluator(Eval)
```

<a id="sym-258954"></a>

## UBakeMeshAttributeMapsTool::Setup

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 325 · function

```
void UBakeMeshAttributeMapsTool::Setup()
```

AST · строки 325–477

```
327 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UBakeMeshAttributeMapsTool::Setup)
329 Вызывает Super::Setup()
332 Записывает в bIsBakeToSelf значение (Targets.Num() == 1)
334 Вызывает PreviewMesh->ProcessMesh([this](const FDynamicMesh3& Mesh) { TargetMesh = MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(); TargetMesh->Copy(Mesh); TargetMeshTangents = MakeShared<FMeshTangentsd, ESPMode::ThreadSafe>(TargetMesh.Get()); TargetMeshTangents->CopyTriVertexTangents(Mesh); })
343 Объявляет — UToolTarget* Target = Targets[0];
344 Объявляет — UToolTarget* DetailTarget = Targets[bIsBakeToSelf ? 0 : 1];
348 Записывает в Settings значение NewObject<UBakeMeshAttributeMapsToolProperties>(this)
349 Вызывает Settings->RestoreProperties(this)
350 Вызывает AddToolPropertySource(Settings)
352 Вызывает Settings->WatchProperty(Settings->MapTypes, [this](int32) { OpState |= EBakeOpState::Evaluate; UpdateOnModeChange(); })
353 Вызывает Settings->WatchProperty(Settings->MapPreview, [this](FString) { UpdateVisualization(); GetToolManager()->PostInvalidation(); })
354 Вызывает Settings->WatchProperty(Settings->Resolution, [this](EBakeTextureResolution) { OpState |= EBakeOpState::Evaluate; })
355 Вызывает Settings->WatchProperty(Settings->BitDepth, [this](EBakeTextureBitDepth) { OpState |= EBakeOpState::Evaluate; })
356 Вызывает Settings->WatchProperty(Settings->SamplesPerPixel, [this](EBakeTextureSamplesPerPixel) { OpState |= EBakeOpState::Evaluate; })
357 Вызывает Settings->WatchProperty(Settings->SampleFilterMask, [this](UTexture2D*){ OpState |= EBakeOpState::Evaluate; })
360 Записывает в InputMeshSettings значение NewObject<UBakeInputMeshProperties>(this)
361 Вызывает InputMeshSettings->RestoreProperties(this)
362 Вызывает AddToolPropertySource(InputMeshSettings)
363 Вызывает SetToolPropertySourceEnabled(InputMeshSettings, true)
364 Записывает в InputMeshSettings->bHasTargetUVLayer значение true
365 Записывает в InputMeshSettings->bHasSourceNormalMap значение true
366 Записывает в InputMeshSettings->TargetStaticMesh значение UE::ToolTarget::GetStaticMeshFromTargetIfAvailable(Target)
367 Записывает в InputMeshSettings->TargetSkeletalMesh значение UE::ToolTarget::GetSkeletalMeshFromTargetIfAvailable(Target)
368 Записывает в InputMeshSettings->TargetDynamicMesh значение GetTargetActorViaIPersistentDynamicMeshSource(Target)
369 Записывает в InputMeshSettings->SourceStaticMesh значение !bIsBakeToSelf ? UE::ToolTarget::GetStaticMeshFromTargetIfAvailable(DetailTarget) : nullptr
370 Записывает в InputMeshSettings->SourceSkeletalMesh значение !bIsBakeToSelf ? UE::ToolTarget::GetSkeletalMeshFromTargetIfAvailable(DetailTarget) : nullptr
371 Записывает в InputMeshSettings->SourceDynamicMesh значение !bIsBakeToSelf ? GetTargetActorViaIPersistentDynamicMeshSource(DetailTarget) : nullptr
372 Записывает в InputMeshSettings->SourceNormalMap значение nullptr
373 Вызывает UpdateUVLayerNames(InputMeshSettings->TargetUVLayer, InputMeshSettings->TargetUVLayerNamesList, *TargetMesh)
374 Вызывает InputMeshSettings->WatchProperty(InputMeshSettings->bHideSourceMesh, [this](bool bState) { SetSourceObjectVisible(!bState); })
375 Вызывает InputMeshSettings->WatchProperty(InputMeshSettings->TargetUVLayer, [this](FString) { OpState |= EBakeOpState::Evaluate; })
376 Вызывает InputMeshSettings->WatchProperty(InputMeshSettings->ProjectionDistance, [this](float) { OpState |= EBakeOpState::Evaluate; })
377 Вызывает InputMeshSettings->WatchProperty(InputMeshSettings->bProjectionInWorldSpace, [this](bool) { OpState |= EBakeOpState::EvaluateDetailMesh; })
378 Вызывает InputMeshSettings->WatchProperty(InputMeshSettings->SourceNormalMapUVLayer, [this](FString) { OpState |= EBakeOpState::Evaluate; })
379 Вызывает InputMeshSettings->WatchProperty(InputMeshSettings->SourceNormalMap, [this](UTexture2D*) { // Only invalidate detail mesh if we need to recompute tangents. if (!DetailMeshTangents && InputMeshSettings->SourceNormalSpace == EBakeNormalSpace::Tangent) { OpState |= EBakeOpState::EvaluateDetailMesh; } OpState |= EBakeOpState::Evaluate; })
388 Вызывает InputMeshSettings->WatchProperty(InputMeshSettings->SourceNormalSpace, [this](EBakeNormalSpace Space) { if (!DetailMeshTangents && Space == EBakeNormalSpace::Tangent) { OpState |= EBakeOpState::EvaluateDetailMesh; } OpState |= EBakeOpState::Evaluate; })
396 Вызывает SetSourceObjectVisible(!InputMeshSettings->bHideSourceMesh)
399 Записывает в ResultSettings значение NewObject<UBakeMeshAttributeMapsResultToolProperties>(this)
400 Вызывает ResultSettings->RestoreProperties(this)
401 Вызывает AddToolPropertySource(ResultSettings)
402 Вызывает SetToolPropertySourceEnabled(ResultSettings, true)
405 Записывает в OcclusionSettings значение NewObject<UBakeOcclusionMapToolProperties>(this)
406 Вызывает OcclusionSettings->RestoreProperties(this)
407 Вызывает AddToolPropertySource(OcclusionSettings)
408 Вызывает SetToolPropertySourceEnabled(OcclusionSettings, false)
409 Вызывает OcclusionSettings->WatchProperty(OcclusionSettings->OcclusionRays, [this](int32) { OpState |= EBakeOpState::Evaluate; })
410 Вызывает OcclusionSettings->WatchProperty(OcclusionSettings->MaxDistance, [this](float) { OpState |= EBakeOpState::Evaluate; })
411 Вызывает OcclusionSettings->WatchProperty(OcclusionSettings->SpreadAngle, [this](float) { OpState |= EBakeOpState::Evaluate; })
412 Вызывает OcclusionSettings->WatchProperty(OcclusionSettings->BiasAngle, [this](float) { OpState |= EBakeOpState::Evaluate; })
413 Вызывает OcclusionSettings->WatchProperty(OcclusionSettings->NormalSpace, [this](EBakeNormalSpace) { OpState |= EBakeOpState::Evaluate; })
416 Записывает в CurvatureSettings значение NewObject<UBakeCurvatureMapToolProperties>(this)
417 Вызывает CurvatureSettings->RestoreProperties(this)
418 Вызывает AddToolPropertySource(CurvatureSettings)
419 Вызывает SetToolPropertySourceEnabled(CurvatureSettings, false)
420 Вызывает CurvatureSettings->WatchProperty(CurvatureSettings->ColorRangeMultiplier, [this](float) { OpState |= EBakeOpState::Evaluate; })
421 Вызывает CurvatureSettings->WatchProperty(CurvatureSettings->MinRangeMultiplier, [this](float) { OpState |= EBakeOpState::Evaluate; })
422 Вызывает CurvatureSettings->WatchProperty(CurvatureSettings->CurvatureType, [this](EBakeCurvatureTypeMode) { OpState |= EBakeOpState::Evaluate; })
423 Вызывает CurvatureSettings->WatchProperty(CurvatureSettings->ColorMapping, [this](EBakeCurvatureColorMode) { OpState |= EBakeOpState::Evaluate; })
424 Вызывает CurvatureSettings->WatchProperty(CurvatureSettings->Clamping, [this](EBakeCurvatureClampMode) { OpState |= EBakeOpState::Evaluate; })
427 Записывает в UVShellSettings значение NewObject<UBakeUVShellMapToolProperties>(this)
428 Вызывает UVShellSettings->RestoreProperties(this)
429 Вызывает AddToolPropertySource(UVShellSettings)
430 Вызывает SetToolPropertySourceEnabled(UVShellSettings, false)
431 Вызывает UVShellSettings->WatchProperty(UVShellSettings->UVLayer, [this](int) { OpState |= EBakeOpState::Evaluate; })
432 Вызывает UVShellSettings->WatchProperty(UVShellSettings->WireframeThickness, [this](float) { OpState |= EBakeOpState::Evaluate; })
433 Вызывает UVShellSettings->WatchProperty(UVShellSettings->WireframeColor, [this](FLinearColor) { OpState |= EBakeOpState::Evaluate; })
434 Вызывает UVShellSettings->WatchProperty(UVShellSettings->ShellColor, [this](FLinearColor) { OpState |= EBakeOpState::Evaluate; })
435 Вызывает UVShellSettings->WatchProperty(UVShellSettings->BackgroundColor, [this](FLinearColor) { OpState |= EBakeOpState::Evaluate; })
438 Записывает в HeightSettings значение NewObject<UBakeHeightMapToolProperties>(this)
439 Вызывает HeightSettings->RestoreProperties(this)
440 Вызывает AddToolPropertySource(HeightSettings)
441 Вызывает SetToolPropertySourceEnabled(HeightSettings, false)
442 Вызывает HeightSettings->WatchProperty(HeightSettings->HeightRangeMode, [this](EBakeHeightRangeMode) { OpState |= EBakeOpState::Evaluate; })
443 Вызывает HeightSettings->WatchProperty(HeightSettings->InnerDistance, [this](float) { OpState |= EBakeOpState::Evaluate; })
444 Вызывает HeightSettings->WatchProperty(HeightSettings->OuterDistance, [this](float) { OpState |= EBakeOpState::Evaluate; })
445 Вызывает HeightSettings->WatchProperty(HeightSettings->InnerBoundsDistance, [this](float) { OpState |= EBakeOpState::Evaluate; })
446 Вызывает HeightSettings->WatchProperty(HeightSettings->OuterBoundsDistance, [this](float) { OpState |= EBakeOpState::Evaluate; })
449 Записывает в TextureSettings значение NewObject<UBakeTexture2DProperties>(this)
450 Вызывает TextureSettings->RestoreProperties(this)
451 Вызывает AddToolPropertySource(TextureSettings)
452 Вызывает SetToolPropertySourceEnabled(TextureSettings, false)
453 Вызывает TextureSettings->WatchProperty(TextureSettings->UVLayer, [this](FString) { OpState |= EBakeOpState::Evaluate; })
454 Вызывает TextureSettings->WatchProperty(TextureSettings->SourceTexture, [this](UTexture2D*) { OpState |= EBakeOpState::Evaluate; })
456 Записывает в MultiTextureSettings значение NewObject<UBakeMultiTexture2DProperties>(this)
457 Вызывает MultiTextureSettings->RestoreProperties(this)
458 Вызывает AddToolPropertySource(MultiTextureSettings)
459 Вызывает SetToolPropertySourceEnabled(MultiTextureSettings, false)
461 Объявляет — auto SetDirtyCallback = [this](decltype(MultiTextureSettings->MaterialIDSourceTextures)) { OpState |= EBakeOpState::Evaluate; };
462 Объявляет — auto NotEqualsCallback = [](const decltype(MultiTextureSettings->MaterialIDSourceTextures)& A, const decltype(MultiTextureSettings->MaterialIDSourceTextures)& B) -> bool { return A != B; };
463 Вызывает MultiTextureSettings->WatchProperty(MultiTextureSettings->MaterialIDSourceTextures, SetDirtyCallback, NotEqualsCallback)
464 Вызывает MultiTextureSettings->WatchProperty(MultiTextureSettings->UVLayer, [this](FString) { OpState |= EBakeOpState::Evaluate; })
465 Вызывает UpdateMultiTextureMaterialIDs(DetailTarget, MultiTextureSettings->AllSourceTextures, MultiTextureSettings->MaterialIDSourceTextures)
467 Вызывает UpdateOnModeChange()
469 Вызывает UpdateDetailMesh()
471 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Bake Textures"))
472 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Bake Maps. Select Bake Mesh (LowPoly) first, then (optionally) Detail Mesh second. Texture Assets will be created on Accept. "), EToolMessageLevel::UserNotification)
476 Вызывает PostSetup()
```

<a id="sym-258955"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 335 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0502(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 335–341

```
334 Захват лямбды — [this]
336 Записывает в TargetMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>()
337 Вызывает TargetMesh->Copy(Mesh)
339 Записывает в TargetMeshTangents значение MakeShared<FMeshTangentsd, ESPMode::ThreadSafe>(TargetMesh.Get())
340 Вызывает TargetMeshTangents->CopyTriVertexTangents(Mesh)
```

<a id="sym-258956"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 352 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0602(int32)
```

Лямбда AST · строки 352–352

```
352 Захват лямбды — [this]
352 Обновляет OpState операцией |= с EBakeOpState::Evaluate
352 Вызывает UpdateOnModeChange()
```

<a id="sym-258957"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 353 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0702(FString)
```

Лямбда AST · строки 353–353

```
353 Захват лямбды — [this]
353 Вызывает UpdateVisualization()
353 Вызывает GetToolManager()->PostInvalidation()
```

<a id="sym-258958"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0802

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 354 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0802(EBakeTextureResolution)
```

Лямбда AST · строки 354–354

```
354 Захват лямбды — [this]
354 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258959"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0902

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 355 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0902(EBakeTextureBitDepth)
```

Лямбда AST · строки 355–355

```
355 Захват лямбды — [this]
355 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258960"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0a02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 356 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0a02(EBakeTextureSamplesPerPixel)
```

Лямбда AST · строки 356–356

```
356 Захват лямбды — [this]
356 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258961"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0b02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 357 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0b02(UTexture2D*)
```

Лямбда AST · строки 357–357

```
357 Захват лямбды — [this]
357 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258962"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0c02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 374 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0c02(bool bState)
```

Лямбда AST · строки 374–374

```
374 Захват лямбды — [this]
374 Вызывает SetSourceObjectVisible(!bState)
```

<a id="sym-258963"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0d02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 375 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0d02(FString)
```

Лямбда AST · строки 375–375

```
375 Захват лямбды — [this]
375 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258964"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0e02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 376 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0e02(float)
```

Лямбда AST · строки 376–376

```
376 Захват лямбды — [this]
376 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258965"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0f02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 377 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c0f02(bool)
```

Лямбда AST · строки 377–377

```
377 Захват лямбды — [this]
377 Обновляет OpState операцией |= с EBakeOpState::EvaluateDetailMesh
```

<a id="sym-258966"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1002

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 378 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1002(FString)
```

Лямбда AST · строки 378–378

```
378 Захват лямбды — [this]
378 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258967"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 380 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1102(UTexture2D*)
```

Лямбда AST · строки 380–387

```
379 Захват лямбды — [this]
382 Если (!DetailMeshTangents && InputMeshSettings->SourceNormalSpace == EBakeNormalSpace::Tangent)
384   Обновляет OpState операцией |= с EBakeOpState::EvaluateDetailMesh
386 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258968"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 389 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1202(EBakeNormalSpace Space)
```

Лямбда AST · строки 389–395

```
388 Захват лямбды — [this]
390 Если (!DetailMeshTangents && Space == EBakeNormalSpace::Tangent)
392   Обновляет OpState операцией |= с EBakeOpState::EvaluateDetailMesh
394 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258969"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 409 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1302(int32)
```

Лямбда AST · строки 409–409

```
409 Захват лямбды — [this]
409 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258970"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 410 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1402(float)
```

Лямбда AST · строки 410–410

```
410 Захват лямбды — [this]
410 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258971"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 411 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1502(float)
```

Лямбда AST · строки 411–411

```
411 Захват лямбды — [this]
411 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258972"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 412 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1602(float)
```

Лямбда AST · строки 412–412

```
412 Захват лямбды — [this]
412 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258973"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 413 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1702(EBakeNormalSpace)
```

Лямбда AST · строки 413–413

```
413 Захват лямбды — [this]
413 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258974"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1802

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 420 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1802(float)
```

Лямбда AST · строки 420–420

```
420 Захват лямбды — [this]
420 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258975"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1902

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 421 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1902(float)
```

Лямбда AST · строки 421–421

```
421 Захват лямбды — [this]
421 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258976"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1a02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 422 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1a02(EBakeCurvatureTypeMode)
```

Лямбда AST · строки 422–422

```
422 Захват лямбды — [this]
422 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258977"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1b02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 423 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1b02(EBakeCurvatureColorMode)
```

Лямбда AST · строки 423–423

```
423 Захват лямбды — [this]
423 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258978"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1c02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 424 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1c02(EBakeCurvatureClampMode)
```

Лямбда AST · строки 424–424

```
424 Захват лямбды — [this]
424 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258979"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1d02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 431 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1d02(int)
```

Лямбда AST · строки 431–431

```
431 Захват лямбды — [this]
431 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258980"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1e02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 432 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1e02(float)
```

Лямбда AST · строки 432–432

```
432 Захват лямбды — [this]
432 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258981"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1f02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 433 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c1f02(FLinearColor)
```

Лямбда AST · строки 433–433

```
433 Захват лямбды — [this]
433 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258982"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2002

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 434 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2002(FLinearColor)
```

Лямбда AST · строки 434–434

```
434 Захват лямбды — [this]
434 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258983"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2102

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 435 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2102(FLinearColor)
```

Лямбда AST · строки 435–435

```
435 Захват лямбды — [this]
435 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258984"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2202

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 442 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2202(EBakeHeightRangeMode)
```

Лямбда AST · строки 442–442

```
442 Захват лямбды — [this]
442 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258985"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2302

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 443 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2302(float)
```

Лямбда AST · строки 443–443

```
443 Захват лямбды — [this]
443 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258986"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2402

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 444 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2402(float)
```

Лямбда AST · строки 444–444

```
444 Захват лямбды — [this]
444 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258987"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2502

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 445 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2502(float)
```

Лямбда AST · строки 445–445

```
445 Захват лямбды — [this]
445 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258988"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2602

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 446 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2602(float)
```

Лямбда AST · строки 446–446

```
446 Захват лямбды — [this]
446 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258989"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2702

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 453 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2702(FString)
```

Лямбда AST · строки 453–453

```
453 Захват лямбды — [this]
453 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258990"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2802

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 454 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2802(UTexture2D*)
```

Лямбда AST · строки 454–454

```
454 Захват лямбды — [this]
454 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258991"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2902

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 461 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2902(decltype(MultiTextureSettings->MaterialIDSourceTextures))
```

Лямбда AST · строки 461–461

```
461 Захват лямбды — [this]
461 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258992"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2a02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 462 · function

```
bool UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2a02(const decltype(MultiTextureSettings->MaterialIDSourceTextures)& A, const decltype(MultiTextureSettings->MaterialIDSourceTextures)& B)
```

Лямбда AST · строки 462–462

```
462 Захват лямбды — []
462 Возвращает A != B
```

<a id="sym-258993"></a>

## UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2b02

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 464 · function

```
UBakeMeshAttributeMapsTool::Setup::__anon20bae31c2b02(FString)
```

Лямбда AST · строки 464–464

```
464 Захват лямбды — [this]
464 Обновляет OpState операцией |= с EBakeOpState::Evaluate
```

<a id="sym-258994"></a>

## UBakeMeshAttributeMapsTool::CanAccept

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 482 · function

```
bool UBakeMeshAttributeMapsTool::CanAccept() const
```

AST · строки 482–495

```
484 Объявляет — const bool bValidOp = (OpState & EBakeOpState::Invalid) != EBakeOpState::Invalid;
485 Объявляет — bool bCanAccept = bValidOp && Compute ? Compute->HaveValidResult() : false;
486 Если (bCanAccept)
489   Перебор — for (const TTuple<EBakeMapType, TObjectPtr<UTexture2D>>& Result : ResultSettings->Result)
491     Записывает в bCanAccept значение bCanAccept && Result.Get<1>()
494 Возвращает bCanAccept
```

<a id="sym-258995"></a>

## UBakeMeshAttributeMapsTool::MakeNewOperator

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 498 · function

```
TUniquePtr<UE::Geometry::TGenericDataOperator<FMeshMapBaker>> UBakeMeshAttributeMapsTool::MakeNewOperator()
```

AST · строки 498–572

```
500 Объявляет — TUniquePtr<FMeshMapBakerOp> Op = MakeUnique<FMeshMapBakerOp>();
501 Записывает в Op->DetailMesh значение DetailMesh
502 Записывает в Op->DetailSpatial значение DetailSpatial
503 Записывает в Op->BaseMesh значение TargetMesh
504 Записывает в Op->BakeSettings значение CachedBakeSettings
505 Записывает в Op->BaseMeshUVCharts значение TargetMeshUVCharts
506 Записывает в Op->bIsBakeToSelf значение bIsBakeToSelf
507 Записывает в Op->SampleFilterMask значение CachedSampleFilterMask
509 Объявляет — constexpr EBakeMapType RequiresTangents = EBakeMapType::TangentSpaceNormal | EBakeMapType::BentNormal;
510 Если ((bool)(CachedBakeSettings.BakeMapTypes & RequiresTangents))
512   Записывает в Op->BaseMeshTangents значение TargetMeshTangents
515 Если (CachedDetailNormalMap)
517   Записывает в Op->DetailMeshTangents значение DetailMeshTangents
518   Записывает в Op->DetailMeshNormalMap значение CachedDetailNormalMap
519   Записывает в Op->DetailMeshNormalUVLayer значение CachedDetailMeshSettings.UVLayer
520   Записывает в Op->DetailMeshNormalSpace значение CachedDetailMeshSettings.NormalSpace == EBakeNormalSpace::Tangent ? IMeshBakerDetailSampler::EBakeDetailNormalSpace::Tangent : IMeshBakerDetailSampler::EBakeDetailNormalSpace::Object
524 Если ((bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::TangentSpaceNormal))
526   Записывает в Op->NormalSettings значение CachedNormalMapSettings
529 Если ((bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::AmbientOcclusion) || (bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::BentNormal))
532   Записывает в Op->OcclusionSettings значение CachedOcclusionMapSettings
535 Если ((bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::Curvature))
537   Записывает в Op->CurvatureSettings значение CachedCurvatureMapSettings
540 Если ((bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::ObjectSpaceNormal) || (bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::FaceNormal) || (bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::Position) || (bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::MaterialID) || (bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::VertexColor))
546   Записывает в Op->PropertySettings значение CachedMeshPropertyMapSettings
549 Если ((bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::Height))
551   Записывает в Op->HeightSettings значение CachedHeightMapSettings
554 Если ((bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::UVShell))
556   Записывает в Op->UVShellSettings значение CachedUVShellMapSettings
559 Если ((bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::Texture))
561   Записывает в Op->TextureSettings значение CachedTexture2DSettings
562   Записывает в Op->TextureImage значение CachedTextureImage
565 Если ((bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::MultiTexture))
567   Записывает в Op->MultiTextureSettings значение CachedMultiTexture2DSettings
568   Записывает в Op->MaterialIDTextures значение CachedMultiTextures
571 Возвращает Op
```

<a id="sym-258996"></a>

## UBakeMeshAttributeMapsTool::OnShutdown

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 575 · function

```
void UBakeMeshAttributeMapsTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 575–609

```
577 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UBakeMeshAttributeMapsTool::Shutdown)
579 Вызывает Super::OnShutdown(ShutdownType)
581 Вызывает Settings->SaveProperties(this)
582 Вызывает InputMeshSettings->SaveProperties(this)
583 Вызывает OcclusionSettings->SaveProperties(this)
584 Вызывает CurvatureSettings->SaveProperties(this)
585 Вызывает HeightSettings->SaveProperties(this)
586 Вызывает TextureSettings->SaveProperties(this)
587 Вызывает MultiTextureSettings->SaveProperties(this)
589 Вызывает SetSourceObjectVisible(true)
591 Если (Compute)
593   Вызывает Compute->Shutdown()
595 Если (ShutdownType == EToolShutdownType::Accept)
598   Объявляет — IStaticMeshBackedTarget* StaticMeshTarget = Cast<IStaticMeshBackedTarget>(Targets[0]);
599   Объявляет — UObject* SourceAsset = StaticMeshTarget ? StaticMeshTarget->GetStaticMesh() : nullptr;
600   Если (!SourceAsset)
603     Объявляет — ISkeletalMeshBackedTarget* SkeletalMeshTarget = Cast<ISkeletalMeshBackedTarget>(Targets[0]);
604     Записывает в SourceAsset значение SkeletalMeshTarget ? SkeletalMeshTarget->GetSkeletalMesh() : nullptr
606   Объявляет — const UPrimitiveComponent* SourceComponent = UE::ToolTarget::GetTargetComponent(Targets[0]);
607   Вызывает CreateTextureAssets(ResultSettings->Result, SourceComponent->GetWorld(), SourceAsset)
```

<a id="sym-258997"></a>

## UBakeMeshAttributeMapsTool::ValidDetailMeshTangents

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 612 · function

```
bool UBakeMeshAttributeMapsTool::ValidDetailMeshTangents()
```

AST · строки 612–624

```
614 Если (!DetailMesh)
616   Возвращает false
618 Если (bCheckDetailMeshTangents)
620   Записывает в bValidDetailMeshTangents значение FDynamicMeshTangents(DetailMesh.Get()).HasValidTangents(true)
621   Записывает в bCheckDetailMeshTangents значение false
623 Возвращает bValidDetailMeshTangents
```

<a id="sym-258998"></a>

## UBakeMeshAttributeMapsTool::UpdateDetailMesh

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 627 · function

```
void UBakeMeshAttributeMapsTool::UpdateDetailMesh()
```

AST · строки 627–667

```
629 Объявляет — UToolTarget* DetailTarget = Targets[bIsBakeToSelf ? 0 : 1];
631 Объявляет — const bool bWantMeshTangents = (InputMeshSettings->SourceNormalMap != nullptr);
632 Объявляет — FGetMeshParameters GetMeshParams;
633 Записывает в GetMeshParams.bWantMeshTangents значение bWantMeshTangents
634 Записывает в DetailMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(UE::ToolTarget::GetDynamicMeshCopy(DetailTarget, GetMeshParams))
636 Если (InputMeshSettings->bProjectionInWorldSpace && bIsBakeToSelf == false)
638   Объявляет — const FTransformSRT3d DetailToWorld = UE::ToolTarget::GetLocalToWorldTransform(DetailTarget);
639   Вызывает MeshTransforms::ApplyTransform(*DetailMesh, DetailToWorld, true)
640   Объявляет — const FTransformSRT3d WorldToBase = UE::ToolTarget::GetLocalToWorldTransform(Targets[0]);
641   Вызывает MeshTransforms::ApplyTransformInverse(*DetailMesh, WorldToBase, true)
644 Записывает в DetailSpatial значение MakeShared<FDynamicMeshAABBTree3, ESPMode::ThreadSafe>()
645 Вызывает DetailSpatial->SetMesh(DetailMesh.Get(), true)
648 Если (bWantMeshTangents)
650   Записывает в DetailMeshTangents значение MakeShared<FMeshTangentsd, ESPMode::ThreadSafe>(DetailMesh.Get())
651   Вызывает DetailMeshTangents->CopyTriVertexTangents(*DetailMesh)
653 Иначе
655   Записывает в DetailMeshTangents значение nullptr
658 Вызывает UpdateUVLayerNames(InputMeshSettings->SourceNormalMapUVLayer, InputMeshSettings->SourceUVLayerNamesList, *DetailMesh)
659 Вызывает UpdateUVLayerNames(TextureSettings->UVLayer, TextureSettings->UVLayerNamesList, *DetailMesh)
660 Вызывает UpdateUVLayerNames(MultiTextureSettings->UVLayer, MultiTextureSettings->UVLayerNamesList, *DetailMesh)
663 Обновляет OpState операцией &= с ~EBakeOpState::EvaluateDetailMesh
664 Обновляет OpState операцией |= с EBakeOpState::Evaluate
665 Записывает в CachedBakeSettings значение FBakeSettings()
666 Операция — DetailMeshTimestamp++
```

<a id="sym-258999"></a>

## UBakeMeshAttributeMapsTool::UpdateResult

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 670 · function

```
void UBakeMeshAttributeMapsTool::UpdateResult()
```

AST · строки 670–774

```
672 Если (static_cast<bool>(OpState & EBakeOpState::EvaluateDetailMesh))
674   Вызывает UpdateDetailMesh()
677 Если (OpState == EBakeOpState::Clean)
679   Завершает вызов без значения
683 Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning)
685 Объявляет — int32 ImageSize = (int32)Settings->Resolution;
686 Объявляет — FImageDimensions Dimensions(ImageSize, ImageSize);
688 Объявляет — FBakeSettings BakeSettings;
689 Записывает в BakeSettings.Dimensions значение Dimensions
690 Записывает в BakeSettings.BitDepth значение Settings->BitDepth
691 Записывает в BakeSettings.TargetUVLayer значение InputMeshSettings->TargetUVLayerNamesList.IndexOfByKey(InputMeshSettings->TargetUVLayer)
692 Записывает в BakeSettings.DetailTimestamp значение this->DetailMeshTimestamp
693 Записывает в BakeSettings.ProjectionDistance значение InputMeshSettings->ProjectionDistance
694 Записывает в BakeSettings.SamplesPerPixel значение (int32)Settings->SamplesPerPixel
695 Записывает в BakeSettings.bProjectionInWorldSpace значение InputMeshSettings->bProjectionInWorldSpace
699 Записывает в BakeSettings.SourceBakeMapTypes значение static_cast<EBakeMapType>(Settings->MapTypes)
700 Записывает в BakeSettings.BakeMapTypes значение GetMapTypes(Settings->MapTypes)
703 Если (!(CachedBakeSettings == BakeSettings))
705   Записывает в CachedBakeSettings значение BakeSettings
707   Записывает в CachedNormalMapSettings значение FNormalMapSettings()
708   Записывает в CachedOcclusionMapSettings значение FOcclusionMapSettings()
709   Записывает в CachedCurvatureMapSettings значение FCurvatureMapSettings()
710   Записывает в CachedMeshPropertyMapSettings значение FMeshPropertyMapSettings()
711   Записывает в CachedTexture2DSettings значение FTexture2DSettings()
712   Записывает в CachedMultiTexture2DSettings значение FTexture2DSettings()
716 Обновляет OpState операцией &= с ~EBakeOpState::Invalid
718 Обновляет OpState операцией |= с UpdateResult_TargetMeshTangents(CachedBakeSettings.BakeMapTypes)
720 Обновляет OpState операцией |= с UpdateResult_DetailNormalMap()
722 Обновляет OpState операцией |= с UpdateResult_SampleFilterMask(Settings->SampleFilterMask)
725 Если ((bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::TangentSpaceNormal))
727   Обновляет OpState операцией |= с UpdateResult_Normal(CachedBakeSettings.Dimensions)
729 Если ((bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::AmbientOcclusion) || (bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::BentNormal))
732   Обновляет OpState операцией |= с UpdateResult_Occlusion(CachedBakeSettings.Dimensions)
734 Если ((bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::Curvature))
736   Обновляет OpState операцией |= с UpdateResult_Curvature(CachedBakeSettings.Dimensions)
738 Если ((bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::ObjectSpaceNormal) || (bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::FaceNormal) || (bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::Position) || (bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::MaterialID) || (bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::PolyGroupID) || (bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::VertexColor))
745   Обновляет OpState операцией |= с UpdateResult_MeshProperty(CachedBakeSettings.Dimensions)
747 Если ((bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::Height))
749   Обновляет OpState операцией |= с UpdateResult_Height(CachedBakeSettings.Dimensions)
751 Если ((bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::UVShell))
753   Обновляет OpState операцией |= с UpdateResult_UVShellMap(CachedBakeSettings.Dimensions)
755 Если ((bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::Texture))
757   Обновляет OpState операцией |= с UpdateResult_Texture2DImage(CachedBakeSettings.Dimensions, DetailMesh.Get())
759 Если ((bool)(CachedBakeSettings.BakeMapTypes & EBakeMapType::MultiTexture))
761   Обновляет OpState операцией |= с UpdateResult_MultiTexture(CachedBakeSettings.Dimensions, DetailMesh.Get())
765 Если ((bool)(OpState & EBakeOpState::Invalid))
767   Вызывает InvalidateResults()
768   Завершает вызов без значения
773 Вызывает InvalidateCompute()
```

<a id="sym-259000"></a>

## UBakeMeshAttributeMapsTool::UpdateResult_DetailMeshTangents

Plugins/Experimental/MeshModelingToolsetExp/Source/MeshModelingToolsExp/Private/BakeMeshAttributeMapsTool.cpp, строка 777 · function

```
EBakeOpState UBakeMeshAttributeMapsTool::UpdateResult_DetailMeshTangents(EBakeMapType BakeType)
```

AST · строки 777–787

```
779 Объявляет — EBakeOpState ResultState = EBakeOpState::Clean;
780 Объявляет — const bool bNeedDetailMeshTangents = (bool)(BakeType & (EBakeMapType::TangentSpaceNormal | EBakeMapType::BentNormal));
781 Если (bNeedDetailMeshTangents && !ValidDetailMeshTangents())
783   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("InvalidSourceTangentsWarning", "The Source Mesh does not have valid tangents."), EToolMessageLevel::UserWarning)
784   Записывает в ResultState значение EBakeOpState::Invalid
786 Возвращает ResultState
```


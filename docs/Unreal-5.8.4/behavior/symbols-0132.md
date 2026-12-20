# Записи 131001–132000

[По модулям](README.md) · [Предыдущий том](symbols-0131.md) · [Следующий том](symbols-0133.md)

<a id="sym-131001"></a>

## UDataflowComponentToolTarget::CommitDynamicMesh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.h, строка 76 · prototype

```
UE_API void UDataflowComponentToolTarget::CommitDynamicMesh(const UE::Geometry::FDynamicMesh3 & Mesh,const FDynamicMeshCommitInfo & CommitInfo)
```

Комментарий исходника

```
IDynamicMeshCommitter
```

<a id="sym-131002"></a>

## UDataflowComponentReadOnlyToolTargetFactory::CanBuildTarget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.h, строка 94 · prototype

```
UE_API bool UDataflowComponentReadOnlyToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo) const
```

[Разбор связанной реализации](symbols-0131.md#sym-130988)

Комментарий исходника

```
UToolTargetFactory implementation
```

<a id="sym-131003"></a>

## UDataflowComponentReadOnlyToolTargetFactory::BuildTarget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.h, строка 95 · prototype

```
UE_API UToolTarget * UDataflowComponentReadOnlyToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo)
```

[Разбор связанной реализации](symbols-0131.md#sym-130989)

<a id="sym-131004"></a>

## UDataflowComponentToolTargetFactory::CanBuildTarget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.h, строка 108 · prototype

```
UE_API bool UDataflowComponentToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo) const
```

[Разбор связанной реализации](symbols-0131.md#sym-130990)

Комментарий исходника

```
UToolTargetFactory implementation
```

<a id="sym-131005"></a>

## UDataflowComponentToolTargetFactory::BuildTarget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowComponentToolTarget.h, строка 109 · prototype

```
UE_API UToolTarget * UDataflowComponentToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo)
```

[Разбор связанной реализации](symbols-0131.md#sym-130991)

<a id="sym-131006"></a>

## FDataflowConstructionScene::FDataflowConstructionScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 34 · function

```
FDataflowConstructionScene::FDataflowConstructionScene(FPreviewScene::ConstructionValues ConstructionValues,UDataflowEditor * InEditor)
```

AST · строки 34–36

```
35 Инициализирует — : FDataflowPreviewSceneBase(ConstructionValues, InEditor, FName("Construction Components"))
36 Пустое тело функции.
```

<a id="sym-131007"></a>

## FDataflowConstructionScene::~FDataflowConstructionScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 38 · function

```
FDataflowConstructionScene::~FDataflowConstructionScene()
```

AST · строки 38–42

```
40 Вызывает ResetWireframeMeshElementsVisualizer()
41 Вызывает ResetSceneComponents()
```

<a id="sym-131008"></a>

## FDataflowConstructionScene::GetDynamicMeshComponents

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 44 · function

```
TArray<TObjectPtr<UDynamicMeshComponent>> FDataflowConstructionScene::GetDynamicMeshComponents() const
```

AST · строки 44–49

```
46 Объявляет — TArray<TObjectPtr<UDynamicMeshComponent>> OutValues;
47 Вызывает DynamicMeshComponents.GenerateValueArray(OutValues)
48 Возвращает MoveTemp(OutValues)
```

<a id="sym-131009"></a>

## FDataflowConstructionScene::GetDebugDrawComponents

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 51 · function

```
TArray<TObjectPtr<UDebugDrawComponent>> FDataflowConstructionScene::GetDebugDrawComponents() const
```

AST · строки 51–66

```
53 Объявляет — TArray<TObjectPtr<UDebugDrawComponent>> DebugDrawComponents;
54 Перебор — for (TObjectPtr<UPrimitiveComponent> PrimitiveComponent : PrimitiveComponents)
56   Если (UDebugDrawComponent* DebugDrawComponentToAdd = Cast<UDebugDrawComponent>(PrimitiveComponent))
58     Вызывает DebugDrawComponents.Add(DebugDrawComponentToAdd)
61 Если (UDebugDrawComponent* DebugDrawComponentToAdd = Cast<UDebugDrawComponent>(GetDebugDrawComponent()))
63   Вызывает DebugDrawComponents.Add(DebugDrawComponentToAdd)
65 Возвращает DebugDrawComponents
```

<a id="sym-131010"></a>

## FDataflowConstructionScene::GetRenderableTypeSettings

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 68 · function

```
TArray<UDataflowRenderableTypeSettings * > FDataflowConstructionScene::GetRenderableTypeSettings() const
```

AST · строки 68–90

```
70 Объявляет — TArray<UDataflowRenderableTypeSettings*> RenderSettingsArray;
72 Если (RenderableTypeInstances.Num() > 0)
74   Перебор — for (const UE::Dataflow::FRenderableTypeInstance& RenderableInstance : RenderableTypeInstances)
76     Перебор — for (UDataflowRenderableTypeSettings* RenderSettings : RenderableInstance.GetAllRenderSettings())
78       Вызывает RenderSettingsArray.AddUnique(RenderSettings)
81   Если (DebugMeshRenderSettings)
83     Если (DynamicMeshComponents.Num() > 0)
85       Вызывает RenderSettingsArray.AddUnique(DebugMeshRenderSettings)
89 Возвращает RenderSettingsArray
```

<a id="sym-131011"></a>

## FDataflowConstructionScene::SetVisibility

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 93 · function

```
void FDataflowConstructionScene::SetVisibility(bool bVisibility,UActorComponent * InComponent)
```

AST · строки 93–120

```
95 Объявляет — auto SetCollectionVisiblity = [](bool bVisibility,TObjectPtr<UDataflowEditorCollectionComponent> Component) { Component->SetVisibility(bVisibility); if (Component->WireframeComponent) { Component->WireframeComponent->SetVisibility(bVisibility); } };
103 Перебор — for (FRenderElement& RenderElement : DynamicMeshComponents)
105   Если (TObjectPtr<UDataflowEditorCollectionComponent> DynamicMeshComponent = Cast<UDataflowEditorCollectionComponent>(RenderElement.Value))
107     Если (InComponent != nullptr)
109       Если (InComponent == DynamicMeshComponent.Get())
111         Вызывает SetCollectionVisiblity(bVisibility,DynamicMeshComponent)
114     Иначе
116       Вызывает SetCollectionVisiblity(bVisibility,DynamicMeshComponent)
```

<a id="sym-131012"></a>

## FDataflowConstructionScene::SetVisibility::__anon466b0ea60102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 95 · function

```
FDataflowConstructionScene::SetVisibility::__anon466b0ea60102(bool bVisibility,TObjectPtr<UDataflowEditorCollectionComponent> Component)
```

Лямбда AST · строки 95–101

```
95 Захват лямбды — []
96 Вызывает Component->SetVisibility(bVisibility)
97 Если (Component->WireframeComponent)
99   Вызывает Component->WireframeComponent->SetVisibility(bVisibility)
```

<a id="sym-131013"></a>

## FDataflowConstructionScene::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 123 · function

```
void FDataflowConstructionScene::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 123–130

```
125 Вызывает FDataflowPreviewSceneBase::AddReferencedObjects(Collector)
127 Вызывает Collector.AddReferencedObjects(DynamicMeshComponents)
128 Вызывает Collector.AddReferencedObjects(WireframeElements)
129 Вызывает Collector.AddReferencedObject(DebugMeshRenderSettings)
```

<a id="sym-131014"></a>

## FDataflowConstructionScene::TickDataflowScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 132 · function

```
void FDataflowConstructionScene::TickDataflowScene(const float DeltaSeconds)
```

AST · строки 132–182

```
134 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
136   Если (const UDataflow* Dataflow = EditorContent->GetDataflowAsset())
138     Если (Dataflow->GetDataflow())
140       Объявляет — UE::Dataflow::FTimestamp SystemTimestamp = UE::Dataflow::FTimestamp::Invalid;
141       Объявляет — bool bMustUpdateConstructionScene = false;
142       Перебор — for (TObjectPtr<const UDataflowBaseContent> DataflowBaseContent : GetTerminalContents())
144         Объявляет — const FName DataflowTerminalName(DataflowBaseContent->GetDataflowTerminal());
145         Если (TSharedPtr<const FDataflowNode> DataflowTerminalNode = Dataflow->GetDataflow()->FindBaseNode(DataflowTerminalName))
147           Записывает в SystemTimestamp значение DataflowTerminalNode->GetTimestamp()
150         Если (LastRenderedTimestamp < SystemTimestamp)
152           Записывает в LastRenderedTimestamp значение SystemTimestamp
153           Записывает в bMustUpdateConstructionScene значение true
156       Если (bMustUpdateConstructionScene || EditorContent->IsConstructionDirty())
158         Вызывает UpdateConstructionScene()
163 Перебор — for (TObjectPtr<UInteractiveToolPropertySet>& Propset : PropertyObjectsToTick)
165   Если (Propset)
167     Если (Propset->IsPropertySetEnabled())
169       Вызывает Propset->CheckAndUpdateWatched()
171     Иначе
173       Вызывает Propset->SilentUpdateWatched()
178 Перебор — for (FRenderWireElement Elem : WireframeElements)
180   Вызывает Elem.Value->OnTick(DeltaSeconds)
```

<a id="sym-131015"></a>

## FDataflowConstructionScene::UpdateDynamicMeshComponents

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 184 · function

```
void FDataflowConstructionScene::UpdateDynamicMeshComponents()
```

AST · строки 184–234

```
186 Объявляет — using namespace UE::Geometry;
188 Если (!DebugMeshRenderSettings)
190   Записывает в DebugMeshRenderSettings значение NewObject<UDataflowDebugMeshRenderSettings>()
199 Объявляет — const bool bEvaluateOutputs = false;
201 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
203   Объявляет — const TObjectPtr<UDataflow>& DataflowAsset = EditorContent->GetDataflowAsset();
204   Объявляет — const TSharedPtr<UE::Dataflow::FEngineContext>& DataflowContext = EditorContent->GetDataflowContext();
205   Если (DataflowAsset && DataflowContext)
207     Перебор — for (TObjectPtr<const UDataflowEdNode> Target : DataflowAsset->GetRenderTargets())
209       Вызывает UpdateComponentsFromNode(Target, /*bWireframe*/false)
212     Вызывает MeshComponentsForWireframeRendering.Reset()
213     Перебор — for (TObjectPtr<const UDataflowEdNode> Target : DataflowAsset->GetWireframeRenderTargets())
215       Вызывает UpdateComponentsFromNode(Target, /*bWireframe*/true)
219     Если (DynamicMeshComponents.Num() == 1 && DataflowModeManager)
221       Если (USelection* const SelectedComponents = DataflowModeManager->GetSelectedComponents())
223         Объявляет — UDynamicMeshComponent* const DynamicMeshComponent = DynamicMeshComponents.CreateIterator()->Value;
224         Вызывает SelectedComponents->Select(DynamicMeshComponent)
225         Вызывает DynamicMeshComponent->PushSelectionToProxy()
231 Вызывает UpdateFloorVisibility()
233 Записывает в bPreviewSceneDirty значение true
```

<a id="sym-131016"></a>

## FDataflowConstructionScene::UpdatePrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 236 · function

```
void FDataflowConstructionScene::UpdatePrimitiveComponents()
```

AST · строки 236–247

```
238 Перебор — for(TObjectPtr<UPrimitiveComponent> PrimitiveComponent : PrimitiveComponents)
240   Записывает в PrimitiveComponent->SelectionOverrideDelegate значение UPrimitiveComponent::FSelectionOverride::CreateRaw(this, &FDataflowPreviewSceneBase::IsComponentSelected)
241   Вызывает PrimitiveComponent->UpdateBounds()
243   Вызывает AddComponent(PrimitiveComponent, PrimitiveComponent->GetRelativeTransform())
244   Вызывает AddSceneObject(PrimitiveComponent, true)
246 Записывает в bPreviewSceneDirty значение true
```

<a id="sym-131017"></a>

## FDataflowConstructionScene::RemoveSceneComponent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 249 · function

```
void FDataflowConstructionScene::RemoveSceneComponent(USelection * SelectedComponents,UPrimitiveComponent * PrimitiveComponent)
```

AST · строки 249–263

```
251 Если (PrimitiveComponent)
253   Вызывает PrimitiveComponent->SelectionOverrideDelegate.Unbind()
254   Если (SelectedComponents->IsSelected(PrimitiveComponent))
256     Вызывает SelectedComponents->Deselect(PrimitiveComponent)
257     Вызывает PrimitiveComponent->PushSelectionToProxy()
259   Вызывает RemoveSceneObject(PrimitiveComponent)
260   Вызывает RemoveComponent(PrimitiveComponent)
261   Вызывает PrimitiveComponent->DestroyComponent()
```

<a id="sym-131018"></a>

## FDataflowConstructionScene::ResetSceneComponents

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 265 · function

```
void FDataflowConstructionScene::ResetSceneComponents()
```

AST · строки 265–282

```
267 Объявляет — USelection* SelectedComponents = DataflowModeManager->GetSelectedComponents();
268 Перебор — for (FRenderElement RenderElement : DynamicMeshComponents)
270   Вызывает RemoveSceneComponent(SelectedComponents, RenderElement.Value)
272 Перебор — for (TObjectPtr<UPrimitiveComponent> PrimitiveComponent : PrimitiveComponents)
274   Вызывает RemoveSceneComponent(SelectedComponents, PrimitiveComponent)
276 Вызывает DynamicMeshComponents.Reset()
277 Вызывает PrimitiveComponents.Reset()
278 Вызывает RenderableTypeInstances.Reset()
279 Записывает в bPreviewSceneDirty значение true
281 Вызывает RemoveSceneObject(RootSceneActor)
```

<a id="sym-131019"></a>

## FDataflowConstructionScene::AddDynamicMeshComponent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 284 · function

```
TObjectPtr<UDynamicMeshComponent> & FDataflowConstructionScene::AddDynamicMeshComponent(FDataflowRenderKey InKey,const FString & MeshName,UE::Geometry::FDynamicMesh3 && DynamicMesh,const TArray<UMaterialInterface * > & MaterialSet,const FTransform & InMeshTransform)
```

Границы Ctags · строки 284–335

```
286 Объявляет — const FName UniqueObjectName = MakeUniqueObjectName(RootSceneActor, UDataflowEditorCollectionComponent::StaticClass(), FName(MeshName));
287 Объявляет — TObjectPtr<UDataflowEditorCollectionComponent> DynamicMeshComponent = NewObject<UDataflowEditorCollectionComponent>(RootSceneActor, UniqueObjectName);
289 Записывает в DynamicMeshComponent->MeshIndex значение InKey.Value
290 Записывает в DynamicMeshComponent->Node значение InKey.Key
291 Вызывает DynamicMeshComponent->SetMesh(MoveTemp(DynamicMesh))
293 Если (MaterialSet.Num() == 0)
295   Объявляет — const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent();
296   Если (EditorContent && EditorContent->GetDataflowAsset() && EditorContent->GetDataflowAsset()->Material)
298     Вызывает DynamicMeshComponent->ConfigureMaterialSet({ EditorContent->GetDataflowAsset()->Material })
300   Иначе
302     Вызывает ensure(FDataflowEditorStyle::Get().DefaultTwoSidedMaterial)
303     Вызывает DynamicMeshComponent->SetOverrideRenderMaterial(FDataflowEditorStyle::Get().DefaultTwoSidedMaterial)
304     Вызывает DynamicMeshComponent->SetCastShadow(false)
307 Иначе
309   Вызывает DynamicMeshComponent->ConfigureMaterialSet(MaterialSet)
312 Записывает в DynamicMeshComponent->SelectionOverrideDelegate значение UPrimitiveComponent::FSelectionOverride::CreateRaw(this, &FDataflowPreviewSceneBase::IsComponentSelected)
313 Вызывает DynamicMeshComponent->UpdateBounds()
316 Объявляет — int32 DefaultMaterialID = INDEX_NONE;
317 Перебор — for (const int32 TriID : DynamicMeshComponent->GetMesh()->TriangleIndicesItr())
319   Объявляет — const int32 MaterialID = DynamicMeshComponent->GetMesh()->Attributes()->GetMaterialID()->GetValue(TriID);
320   Если (!DynamicMeshComponent->GetMaterial(MaterialID))
322     Если (DefaultMaterialID == INDEX_NONE)
324       Записывает в DefaultMaterialID значение DynamicMeshComponent->GetNumMaterials()
325       Вызывает DynamicMeshComponent->SetMaterial(DefaultMaterialID, FDataflowEditorStyle::Get().VertexMaterial)
327     Вызывает DynamicMeshComponent->GetMesh()->Attributes()->GetMaterialID()->SetValue(TriID, DefaultMaterialID)
331 Вызывает AddComponent(DynamicMeshComponent, InMeshTransform)
332 Вызывает DynamicMeshComponents.Emplace(InKey, DynamicMeshComponent)
333 Вызывает AddSceneObject(DynamicMeshComponent, true)
334 Возвращает DynamicMeshComponents[InKey]
```

<a id="sym-131020"></a>

## FDataflowConstructionScene::AddWireframeMeshElementsVisualizer

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 337 · function

```
void FDataflowConstructionScene::AddWireframeMeshElementsVisualizer()
```

AST · строки 337–377

```
339 Вызывает ensure(WireframeElements.Num() == 0)
340 Перебор — for (UDynamicMeshComponent* Elem : MeshComponentsForWireframeRendering)
342   Если (TObjectPtr<UDataflowEditorCollectionComponent> DynamicMeshComponent = Cast<UDataflowEditorCollectionComponent>(Elem))
346     Объявляет — TObjectPtr<UMeshElementsVisualizer> WireframeDraw = NewObject<UMeshElementsVisualizer>(RootSceneActor);
347     Вызывает WireframeElements.Add(DynamicMeshComponent, WireframeDraw)
349     Вызывает WireframeDraw->CreateInWorld(GetWorld(), DynamicMeshComponent->GetComponentToWorld())
350     Вызывает checkf(WireframeDraw->Settings, TEXT("Expected UMeshElementsVisualizer::Settings to exist after CreateInWorld"))
352     Записывает в WireframeDraw->Settings->DepthBias значение 2.0
353     Записывает в WireframeDraw->Settings->bAdjustDepthBiasUsingMeshSize значение false
354     Записывает в WireframeDraw->Settings->bShowWireframe значение true
355     Записывает в WireframeDraw->Settings->bShowBorders значение true
356     Записывает в WireframeDraw->Settings->bShowUVSeams значение false
357     Записывает в WireframeDraw->WireframeComponent->BoundaryEdgeThickness значение 2
358     Записывает в DynamicMeshComponent->WireframeComponent значение WireframeDraw->WireframeComponent
360     Вызывает WireframeDraw->SetMeshAccessFunction([DynamicMeshComponent](UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc) { ProcessFunc(*DynamicMeshComponent->GetMesh()); })
365     Перебор — for (FRenderElement RenderElement : DynamicMeshComponents)
367       Вызывает RenderElement.Value->OnMeshChanged.Add(FSimpleMulticastDelegate::FDelegate::CreateLambda([WireframeDraw, this]() { WireframeDraw->NotifyMeshChanged(); }))
373     Записывает в WireframeDraw->Settings->bVisible значение false
374     Вызывает PropertyObjectsToTick.Add(WireframeDraw->Settings)
```

<a id="sym-131021"></a>

## FDataflowConstructionScene::AddWireframeMeshElementsVisualizer::__anon466b0ea60202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 361 · function

```
FDataflowConstructionScene::AddWireframeMeshElementsVisualizer::__anon466b0ea60202(UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc)
```

Лямбда AST · строки 361–363

```
360 Захват лямбды — [DynamicMeshComponent]
362 Вызывает ProcessFunc(*DynamicMeshComponent->GetMesh())
```

<a id="sym-131022"></a>

## FDataflowConstructionScene::AddWireframeMeshElementsVisualizer::__anon466b0ea60302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 368 · function

```
FDataflowConstructionScene::AddWireframeMeshElementsVisualizer::__anon466b0ea60302()
```

Лямбда AST · строки 368–370

```
367 Захват лямбды — [WireframeDraw, this]
369 Вызывает WireframeDraw->NotifyMeshChanged()
```

<a id="sym-131023"></a>

## FDataflowConstructionScene::ResetWireframeMeshElementsVisualizer

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 379 · function

```
void FDataflowConstructionScene::ResetWireframeMeshElementsVisualizer()
```

AST · строки 379–386

```
381 Перебор — for (FRenderWireElement Elem : WireframeElements)
383   Вызывает Elem.Value->Disconnect()
385 Вызывает WireframeElements.Empty()
```

<a id="sym-131024"></a>

## FDataflowConstructionScene::UpdateWireframeMeshElementsVisualizer

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 388 · function

```
void FDataflowConstructionScene::UpdateWireframeMeshElementsVisualizer()
```

AST · строки 388–392

```
390 Вызывает ResetWireframeMeshElementsVisualizer()
391 Вызывает AddWireframeMeshElementsVisualizer()
```

<a id="sym-131025"></a>

## FDataflowConstructionScene::HasRenderableGeometry

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 394 · function

```
bool FDataflowConstructionScene::HasRenderableGeometry()
```

AST · строки 394–411

```
396 Перебор — for (FRenderElement RenderElement : DynamicMeshComponents)
398   Если (RenderElement.Value->GetMesh()->TriangleCount() > 0)
400     Возвращает true
403 Перебор — for (const UPrimitiveComponent* PrimitiveComponent : PrimitiveComponents)
405   Если (PrimitiveComponent->Bounds.SphereRadius > UE_SMALL_NUMBER)
407     Возвращает true
410 Возвращает false
```

<a id="sym-131026"></a>

## FDataflowConstructionScene::UpdateFloorVisibility

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 413 · function

```
void FDataflowConstructionScene::UpdateFloorVisibility()
```

AST · строки 413–438

```
416 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
418   Если (const UE::Dataflow::IDataflowConstructionViewMode* ConstructionViewMode = EditorContent->GetConstructionViewMode())
420     Если (!ConstructionViewMode->IsPerspective())
422       Объявляет — constexpr bool bDontModifyProfile = true;
423       Вызывает SetFloorVisibility(false, bDontModifyProfile)
425     Иначе
428       Объявляет — const int32 ProfileIndex = GetCurrentProfileIndex();
429       Если (DefaultSettings->Profiles.IsValidIndex(ProfileIndex))
431         Объявляет — const bool bProfileSetting = DefaultSettings->Profiles[CurrentProfileIndex].bShowFloor;
432         Объявляет — constexpr bool bDontModifyProfile = true;
433         Вызывает SetFloorVisibility(bProfileSetting, bDontModifyProfile)
```

<a id="sym-131027"></a>

## FDataflowConstructionScene::ResetConstructionScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 440 · function

```
void FDataflowConstructionScene::ResetConstructionScene()
```

AST · строки 440–463

```
447 Если (GetDataflowModeManager())
449   Если (USelection* SelectedComponents = GetDataflowModeManager()->GetSelectedComponents())
451     Вызывает SelectedComponents->DeselectAll()
458 Вызывает PropertyObjectsToTick.Empty()
460 Вызывает ResetWireframeMeshElementsVisualizer()
462 Вызывает ResetSceneComponents()
```

<a id="sym-131028"></a>

## FDataflowConstructionScene::UpdateConstructionScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 465 · function

```
void FDataflowConstructionScene::UpdateConstructionScene()
```

AST · строки 465–502

```
467 Вызывает ResetConstructionScene()
470 Вызывает AddSceneObject(RootSceneActor, true)
475 Вызывает UpdateDynamicMeshComponents()
478 Вызывает UpdateWireframeMeshElementsVisualizer()
481 Вызывает UpdatePrimitiveComponents()
483 Перебор — for (const UDynamicMeshComponent* const DynamicMeshComponent : MeshComponentsForWireframeRendering)
485   Записывает в WireframeElements[DynamicMeshComponent]->Settings->bVisible значение true
488 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
490   Вызывает EditorContent->SetConstructionDirty(false)
493 Перебор — for(const TObjectPtr<UDataflowBaseContent>& TerminalContent : GetTerminalContents())
495   Вызывает TerminalContent->SetConstructionDirty(false)
498 Если (OnConstructionSceneUpdated.IsBound())
500   Вызывает OnConstructionSceneUpdated.Broadcast()
```

<a id="sym-131029"></a>

## FDataflowConstructionScene::SelectNodeComponents

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 504 · function

```
void FDataflowConstructionScene::SelectNodeComponents(const UDataflowEdNode * EdNode)
```

AST · строки 504–542

```
506 Объявляет — TArray<AActor*> FoundActors;
507 Если (USelection* SelectedComponents = GetDataflowModeManager()->GetSelectedComponents())
509   Вызывает SelectedComponents->Modify()
510   Вызывает SelectedComponents->BeginBatchSelectOperation()
512   Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
513   Объявляет — const int32 NumSelected = SelectedComponents->GetSelectedObjects(SelectedObjects);
514   Перебор — for (TWeakObjectPtr<UObject> WeakObject : SelectedObjects)
516     Если (WeakObject.IsValid())
518       Если (UDataflowEditorCollectionComponent* ActorComponent = Cast< UDataflowEditorCollectionComponent>(WeakObject.Get()))
520         Вызывает SelectedComponents->Deselect(ActorComponent)
521         Вызывает ActorComponent->PushSelectionToProxy()
526   Если (TObjectPtr<AActor> RootActor = GetRootActor())
528     Перебор — for (UActorComponent* ActorComponent : RootActor->GetComponents())
530       Если (UDataflowEditorCollectionComponent* Component = Cast<UDataflowEditorCollectionComponent>(ActorComponent))
532         Если (Component->Node == EdNode)
534           Вызывает SelectedComponents->Select(Component)
535           Вызывает Component->PushSelectionToProxy()
540   Вызывает SelectedComponents->EndBatchSelectOperation()
```

<a id="sym-131030"></a>

## FDataflowConstructionScene::GetMaterialsFromRenderingFacade

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 544 · function

```
TArray<UMaterialInterface * > FDataflowConstructionScene::GetMaterialsFromRenderingFacade(const GeometryCollection::Facades::FRenderingFacade & RenderingFacade,int32 MeshIndex)
```

AST · строки 544–562

```
546 Объявляет — TArray<UMaterialInterface*> Materials;
548 Если (MeshIndex >= 0 && MeshIndex < RenderingFacade.NumGeometry())
550   Объявляет — const TManagedArray<FString>& MaterialPaths = RenderingFacade.GetMaterialPaths();
551   Объявляет — const int32 MaterialStart = RenderingFacade.GetMaterialStart()[MeshIndex];
552   Объявляет — const int32 MaterialCount = RenderingFacade.GetMaterialCount()[MeshIndex];
554   Цикл — for (int32 MaterialIndex = MaterialStart; MaterialIndex < MaterialStart + MaterialCount; ++MaterialIndex)
556     Объявляет — const FString& Path = MaterialPaths[MaterialIndex];
557     Объявляет — UMaterialInterface* const Material = LoadObject<UMaterialInterface>(nullptr, *Path);
558     Вызывает Materials.Add(Material)
561 Возвращает Materials
```

<a id="sym-131031"></a>

## FDataflowConstructionScene::UpdateComponentsFromNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionScene.cpp, строка 564 · function

```
void FDataflowConstructionScene::UpdateComponentsFromNode(const UDataflowEdNode * EdNode,bool bWireframe)
```

AST · строки 564–726

```
566 Если (EdNode == nullptr)
568   Завершает вызов без значения
571 Объявляет — using namespace UE::Geometry;
575 Объявляет — const bool bEvaluateOutputs = false;
577 Объявляет — const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent();
578 Объявляет — const TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = EditorContent ? EditorContent->GetDataflowContext() : TSharedPtr<UE::Dataflow::FEngineContext>();
580 Если (EditorContent && DataflowContext)
582   Объявляет — const int32 TotalWork = 4.f;
583   Объявляет — UE::Dataflow::FScopedProgressNotification ProgressNotification(LOCTEXT("FDataflowConstructionScene_UpdateCOmponentFromNode_Progress", "Generating construction view components..."), TotalWork);
585   Объявляет — const UE::Dataflow::IDataflowConstructionViewMode* ConstructionViewMode = EditorContent->GetConstructionViewMode();
588   Вызывает ProgressNotification.SetProgress(0)
590   Объявляет — TSharedPtr<FManagedArrayCollection> RenderCollection(new FManagedArrayCollection);
591   Объявляет — GeometryCollection::Facades::FRenderingFacade RenderingFacade(*RenderCollection);
592   Вызывает RenderingFacade.DefineSchema()
595   Объявляет — const bool bCanRenderOutput = (ConstructionViewMode) ? UE::Dataflow::CanRenderNodeOutput(*EdNode, *EditorContent, *ConstructionViewMode, /*bCheckDebugDraw*/false) : false;
600   Вызывает ProgressNotification.AddProgress(1.f)
601   Объявляет — bool bHasRenderCollectionPrimitives = false;
602   Если (bCanRenderOutput)
604     Записывает в bHasRenderCollectionPrimitives значение UE::Dataflow::RenderNodeOutput(RenderingFacade, *EdNode, *EditorContent, bEvaluateOutputs)
605     Если (EdNode == EditorContent->GetSelectedNode())
607       Вызывает EditorContent->SetRenderCollection(RenderCollection)
612   Вызывает ProgressNotification.AddProgress(1.f)
617   Если (TSharedPtr<const FDataflowNode> DataflowNode = EdNode->GetDataflowNode())
621     Если (FDataflowPrimitiveNode* PrimitiveDataflowNode = const_cast<FDataflowPrimitiveNode*>(DataflowNode->AsType<FDataflowPrimitiveNode>()))
623       Вызывает PrimitiveDataflowNode->AddPrimitiveComponents(*DataflowContext, EditorContent->GetRenderCollection(), DataflowContext->Owner, RootSceneActor, PrimitiveComponents)
628   Вызывает ProgressNotification.AddProgress(1.f)
630   Если (!bHasRenderCollectionPrimitives)
632     Если (bCanRenderOutput)
634       Объявляет — const int32 NumGeometry = RenderingFacade.NumGeometry();
635       Объявляет — const float GeometryProgress = (NumGeometry > 0) ? (1.f / (float)NumGeometry) : 0;
637       Цикл — for (int32 MeshIndex = 0; MeshIndex < NumGeometry; ++MeshIndex)
639         Объявляет — FDataflowRenderKey DynamicMeshKey{ EdNode, MeshIndex };
640         Если (bWireframe && DynamicMeshComponents.Contains(DynamicMeshKey))
642           Объявляет — UDynamicMeshComponent* const ExistingMeshComponent = DynamicMeshComponents[DynamicMeshKey];
643           Вызывает MeshComponentsForWireframeRendering.Add(ExistingMeshComponent)
645         Иначе
647           Объявляет — FDynamicMesh3 DynamicMesh;
648           Вызывает UE::Dataflow::Conversion::RenderingFacadeToDynamicMesh(RenderingFacade, MeshIndex, DynamicMesh)
650           Если (DynamicMesh.VertexCount())
652             Объявляет — const FString MeshName = RenderingFacade.GetGeometryName()[MeshIndex];
653             Объявляет — const FTransform& MeshTransform = RenderingFacade.GetGeometryTransform()[MeshIndex];
654             Если (bWireframe)
663               Объявляет — const FString UniqueObjectName = MakeUniqueObjectName(RootSceneActor, UDataflowEditorCollectionComponent::StaticClass(), FName(MeshName)).ToString();
664               Объявляет — UDynamicMeshComponent* const NewDynamicMeshComponent = AddDynamicMeshComponent(DynamicMeshKey, UniqueObjectName, MoveTemp(DynamicMesh), {}, MeshTransform);
665               Вызывает NewDynamicMeshComponent->SetVisibility(false)
666               Вызывает MeshComponentsForWireframeRendering.Add(NewDynamicMeshComponent)
668             Иначе
670               Объявляет — const TArray<UMaterialInterface*> Materials = GetMaterialsFromRenderingFacade(RenderingFacade, MeshIndex);
671               Вызывает AddDynamicMeshComponent(DynamicMeshKey, MeshName, MoveTemp(DynamicMesh), Materials, MeshTransform)
676         Вызывает ProgressNotification.AddProgress(GeometryProgress)
679     Иначе
681       Объявляет — TArray<UE::Dataflow::FRenderableTypeInstance> NodeRenderableTypeInstances;
682       Если (ConstructionViewMode)
684         Если (TSharedPtr<const FDataflowNode> DataflowNode = EdNode->GetDataflowNode())
686           Вызывает UE::Dataflow::FRenderableTypeInstance::GetRenderableInstancesForNode(*DataflowContext, *ConstructionViewMode, *DataflowNode, bEvaluateOutputs, NodeRenderableTypeInstances)
689       Вызывает RenderableTypeInstances.Append(NodeRenderableTypeInstances)
692       Объявляет — const float RenderableTypeProgress = (NodeRenderableTypeInstances.Num() > 0) ? (1.f / (float)NodeRenderableTypeInstances.Num()) : 0;
694       Объявляет — UE::Dataflow::FRenderableComponents NodeRenderableComponents(RootSceneActor);
695       Объявляет — TArray<UPrimitiveComponent*> ComponentsFromOutputTypes;
696       Перебор — for (UE::Dataflow::FRenderableTypeInstance& Instance : NodeRenderableTypeInstances)
699         Вызывает Instance.GetPrimitiveComponents(NodeRenderableComponents)
701         Вызывает ProgressNotification.AddProgress(RenderableTypeProgress)
704       Если (DebugMeshRenderSettings)
706         Вызывает UE::Dataflow::Private::AddDebugComponents(NodeRenderableComponents, *DebugMeshRenderSettings)
709       Вызывает PrimitiveComponents.Append(NodeRenderableComponents.GetComponents())
711       Объявляет — int32 MeshIndex = 0;
712       Объявляет — const TArray<UPrimitiveComponent*>& NodeComponents = NodeRenderableComponents.GetComponents();
713       Перебор — for (UPrimitiveComponent* PrimitiveComponent : NodeComponents)
715         Если (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(PrimitiveComponent))
717           Объявляет — FDataflowRenderKey DynamicMeshKey{ EdNode, MeshIndex };
718           Вызывает DynamicMeshComponents.Emplace(DynamicMeshKey, DynamicMeshComponent)
719           Операция — ++MeshIndex
```

<a id="sym-131032"></a>

## SDataflowConstructionViewport::SDataflowConstructionViewport

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 25 · function

```
SDataflowConstructionViewport::SDataflowConstructionViewport()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-131033"></a>

## SDataflowConstructionViewport::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 29 · function

```
void SDataflowConstructionViewport::Construct(const FArguments & InArgs,const FAssetEditorViewportConstructionArgs & InViewportConstructionArgs)
```

AST · строки 29–36

```
31 Объявляет — SAssetEditorViewport::FArguments ParentArgs;
32 Записывает в ParentArgs._EditorViewportClient значение InArgs._ViewportClient
33 Записывает в DataflowClient значение InArgs._ViewportClient
34 Вызывает SAssetEditorViewport::Construct(ParentArgs, InViewportConstructionArgs)
35 Вызывает Client->VisibilityDelegate.BindSP(this, &SDataflowConstructionViewport::IsVisible)
```

<a id="sym-131034"></a>

## SDataflowConstructionViewport::GetConstructionScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 38 · function

```
TWeakPtr<FDataflowConstructionScene> SDataflowConstructionViewport::GetConstructionScene() const
```

AST · строки 38–48

```
40 Если (DataflowClient)
42   Если (const TSharedPtr<FDataflowEditorToolkit> Toolkit = DataflowClient->GetDataflowEditorToolkit().Pin())
44     Возвращает Toolkit->GetConstructionScene()
47 Возвращает nullptr
```

<a id="sym-131035"></a>

## SDataflowConstructionViewport::BuildVisualizationMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 50 · function

```
void SDataflowConstructionViewport::BuildVisualizationMenu(FToolMenuSection & MenuSection)
```

AST · строки 50–75

```
52 Если (UUnrealEdViewportToolbarContext* Context = MenuSection.FindContext<UUnrealEdViewportToolbarContext>())
54   Вызывает MenuSection.AddSubMenu( "Visualization", LOCTEXT("VisualizationSubmenuLabel", "Visualization"), LOCTEXT("VisualizationSubmenuTooltip", "Controls visualization options"), FNewMenuDelegate::CreateLambda([WeakViewport = Context->Viewport](FMenuBuilder& Menu) { if (const TSharedPtr<SDataflowConstructionViewport> Viewport = StaticCastSharedPtr<SDataflowConstructionViewport>(WeakViewport.Pin())) { if (const TSharedPtr<FDataflowConstructionViewportClient> DataflowClient = Viewport->GetDataflowClient()) { for (const TPair<FName, TUniquePtr<UE::Dataflow::IDataflowConstructionVisualization>>& Visualization : UE::Dataflow::FDataflowConstructionVisualizationRegistry::GetInstance().GetVisualizations()) { Visualization.Value->ExtendViewportShowMenu(DataflowClient, Menu); } } } }), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "DetailsView.ViewOptions") )
```

<a id="sym-131036"></a>

## SDataflowConstructionViewport::BuildVisualizationMenu::__anondb7a7eb80102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 59 · function

```
SDataflowConstructionViewport::BuildVisualizationMenu::__anondb7a7eb80102(FMenuBuilder& Menu)
```

Лямбда AST · строки 59–70

```
58 Захват лямбды — [WeakViewport = Context->Viewport]
60 Если (const TSharedPtr<SDataflowConstructionViewport> Viewport = StaticCastSharedPtr<SDataflowConstructionViewport>(WeakViewport.Pin()))
62   Если (const TSharedPtr<FDataflowConstructionViewportClient> DataflowClient = Viewport->GetDataflowClient())
64     Перебор — for (const TPair<FName, TUniquePtr<UE::Dataflow::IDataflowConstructionVisualization>>& Visualization : UE::Dataflow::FDataflowConstructionVisualizationRegistry::GetInstance().GetVisualizations())
66       Вызывает Visualization.Value->ExtendViewportShowMenu(DataflowClient, Menu)
```

<a id="sym-131037"></a>

## SDataflowConstructionViewport::BuildViewMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 77 · function

```
void SDataflowConstructionViewport::BuildViewMenu(FToolMenuSection & MenuSection)
```

AST · строки 77–123

```
79 Если (UUnrealEdViewportToolbarContext* Context = MenuSection.FindContext<UUnrealEdViewportToolbarContext>())
82   Объявляет — const TAttribute<FText> Label = TAttribute<FText>::CreateLambda([WeakViewport = Context->Viewport] { if (const TSharedPtr<SDataflowConstructionViewport> Viewport = StaticCastSharedPtr<SDataflowConstructionViewport>(WeakViewport.Pin())) { if (UDataflowEditorMode* EditorMode = Viewport->GetEdMode()) { return EditorMode->GetConstructionViewMode()->GetButtonText(); } } return LOCTEXT("DataflowViewLabel", "View"); });
95   Вызывает MenuSection.AddSubMenu( "DataflowView", Label, LOCTEXT("DataflowViewTooltip", "Display view options for the construction viewport."), FNewToolMenuDelegate::CreateLambda([WeakViewport = Context->Viewport](UToolMenu* Menu) { FToolMenuSection& SimulationSection = Menu->AddSection("Simulation", LOCTEXT("SimulationSection", "Simulation")); if (const TSharedPtr<SDataflowConstructionViewport> Viewport = StaticCastSharedPtr<SDataflowConstructionViewport>(WeakViewport.Pin())) { if (UDataflowEditorMode* EditorMode = Viewport->GetEdMode()) { const bool bIsAnyNodeSelected = EditorMode->IsAnyNodeSelected(); for (const TPair<FName, TSharedPtr<FUICommandInfo>>& NameAndCommand : FDataflowEditorCommandsImpl::Get().SetConstructionViewModeCommands) { if (!bIsAnyNodeSelected || EditorMode->CanChangeConstructionViewModeTo(NameAndCommand.Key)) { SimulationSection.AddMenuEntry(NameAndCommand.Value); } } } } }), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.Perspective") )
```

<a id="sym-131038"></a>

## SDataflowConstructionViewport::BuildViewMenu::__anondb7a7eb80202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 83 · function

```
SDataflowConstructionViewport::BuildViewMenu::__anondb7a7eb80202
```

Лямбда AST · строки 83–93

```
82 Захват лямбды — [WeakViewport = Context->Viewport]
84 Если (const TSharedPtr<SDataflowConstructionViewport> Viewport = StaticCastSharedPtr<SDataflowConstructionViewport>(WeakViewport.Pin()))
86   Если (UDataflowEditorMode* EditorMode = Viewport->GetEdMode())
88     Возвращает EditorMode->GetConstructionViewMode()->GetButtonText()
92 Возвращает LOCTEXT("DataflowViewLabel", "View")
```

<a id="sym-131039"></a>

## SDataflowConstructionViewport::BuildViewMenu::__anondb7a7eb80302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 100 · function

```
SDataflowConstructionViewport::BuildViewMenu::__anondb7a7eb80302(UToolMenu* Menu)
```

Лямбда AST · строки 100–118

```
99 Захват лямбды — [WeakViewport = Context->Viewport]
101 Объявляет — FToolMenuSection& SimulationSection = Menu->AddSection("Simulation", LOCTEXT("SimulationSection", "Simulation"));
103 Если (const TSharedPtr<SDataflowConstructionViewport> Viewport = StaticCastSharedPtr<SDataflowConstructionViewport>(WeakViewport.Pin()))
105   Если (UDataflowEditorMode* EditorMode = Viewport->GetEdMode())
107     Объявляет — const bool bIsAnyNodeSelected = EditorMode->IsAnyNodeSelected();
109     Перебор — for (const TPair<FName, TSharedPtr<FUICommandInfo>>& NameAndCommand : FDataflowEditorCommandsImpl::Get().SetConstructionViewModeCommands)
111       Если (!bIsAnyNodeSelected || EditorMode->CanChangeConstructionViewModeTo(NameAndCommand.Key))
113         Вызывает SimulationSection.AddMenuEntry(NameAndCommand.Value)
```

<a id="sym-131040"></a>

## SDataflowConstructionViewport::BuildViewportToolbar

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 125 · function

```
TSharedPtr<SWidget> SDataflowConstructionViewport::BuildViewportToolbar()
```

AST · строки 125–172

```
127 Объявляет — const FName ToolbarName = "Dataflow.ConstructionViewportToolbar";
129 Если (!UToolMenus::Get()->IsMenuRegistered(ToolbarName))
131   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(ToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
132   Записывает в Menu->StyleName значение "ViewportToolbar"
134   Объявляет — FToolMenuSection& LeftSection = Menu->AddSection("Left");
137   Вызывает LeftSection.AddEntry(UE::UnrealEd::CreateSnappingSubmenu())
140   Объявляет — FToolMenuSection& RightSection = Menu->AddSection("Right");
142   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
144   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateCameraSubmenu( UE::UnrealEd::FViewportCameraMenuOptions() .ShowCameraMovement() .ShowLensControls() ))
149   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
150   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateDefaultShowSubmenu())
151   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateAssetViewerProfileSubmenu())
153   Вызывает RightSection.AddDynamicEntry("ViewAndVisualization", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { BuildVisualizationMenu(Section); BuildViewMenu(Section); }))
162 Объявляет — FToolMenuContext Context;
164 Вызывает Context.AppendCommandList(GetCommandList())
165 Вызывает Context.AddExtender(GetExtenders())
167 Объявляет — UUnrealEdViewportToolbarContext* ContextObject = UE::UnrealEd::CreateViewportToolbarDefaultContext(SharedThis(this));
168 Вызывает Context.AddObject(ContextObject)
171 Возвращает UToolMenus::Get()->GenerateWidget(ToolbarName, Context)
```

<a id="sym-131041"></a>

## SDataflowConstructionViewport::BuildViewportToolbar::__anondb7a7eb80402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 154 · function

```
SDataflowConstructionViewport::BuildViewportToolbar::__anondb7a7eb80402(FToolMenuSection& Section)
```

Лямбда AST · строки 154–157

```
153 Захват лямбды — []
155 Вызывает BuildVisualizationMenu(Section)
156 Вызывает BuildViewMenu(Section)
```

<a id="sym-131042"></a>

## SDataflowConstructionViewport::CreatePreviewProfileController

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 174 · function

```
TSharedPtr<IPreviewProfileController> SDataflowConstructionViewport::CreatePreviewProfileController()
```

AST · строки 174–178

```
176 Объявляет — TSharedPtr<FDataflowConstructionSceneProfileIndexStorage> ProfileIndexStorage = MakeShared<FDataflowConstructionSceneProfileIndexStorage>(GetConstructionScene());
177 Возвращает MakeShared<FDataflowPreviewProfileController>(ProfileIndexStorage)
```

<a id="sym-131043"></a>

## SDataflowConstructionViewport::OnFocusViewportToSelection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 180 · function

```
void SDataflowConstructionViewport::OnFocusViewportToSelection()
```

Передаёт управление FocusViewportToSelection с аргументами /*bInstant*/false. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает FocusViewportToSelection(/*bInstant*/false)
```

<a id="sym-131044"></a>

## SDataflowConstructionViewport::FocusViewportToSelection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 185 · function

```
void SDataflowConstructionViewport::FocusViewportToSelection(bool bInstant)
```

AST · строки 185–204

```
187 Объявляет — const UDataflowEditorMode* const DataflowEdMode = GetEdMode();
189 Если (DataflowEdMode && DataflowClient)
191   Объявляет — FBox BoundingBox = DataflowEdMode->SelectionBoundingBox();
192   Если (BoundingBox.IsValid && !(BoundingBox.Min == FVector::Zero() && BoundingBox.Max == FVector::Zero()))
194     Если (DataflowClient->IsOrtho())
196       Объявляет — const FVector Center = BoundingBox.GetCenter();
197       Объявляет — const FVector Extent = BoundingBox.GetExtent() * 0.5;
198       Записывает в BoundingBox значение FBox(Center - Extent, Center + Extent)
201     Вызывает DataflowClient->FocusViewportOnBoundingBox(BoundingBox, bInstant)
```

<a id="sym-131045"></a>

## SDataflowConstructionViewport::GetEdMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 206 · function

```
UDataflowEditorMode * SDataflowConstructionViewport::GetEdMode() const
```

AST · строки 206–216

```
208 Если (const FEditorModeTools* const EditorModeTools = Client->GetModeTools())
210   Если (UDataflowEditorMode* const DataflowEdMode = Cast<UDataflowEditorMode>(EditorModeTools->GetActiveScriptableMode(UDataflowEditorMode::EM_DataflowEditorModeId)))
212     Возвращает DataflowEdMode
215 Возвращает nullptr
```

<a id="sym-131046"></a>

## SDataflowConstructionViewport::BindCommands

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 218 · function

```
void SDataflowConstructionViewport::BindCommands()
```

AST · строки 218–297

```
220 Вызывает SAssetEditorViewport::BindCommands()
222 Объявляет — const FDataflowEditorCommandsImpl& CommandInfos = FDataflowEditorCommands::Get();
224 Перебор — for (const TPair<FName, TSharedPtr<FUICommandInfo>>& SetViewModeCommand : CommandInfos.SetConstructionViewModeCommands)
226   Вызывает CommandList->MapAction( SetViewModeCommand.Value, FExecuteAction::CreateLambda([this, ViewModeName = SetViewModeCommand.Key]() { if (UDataflowEditorMode* const EdMode = GetEdMode()) { EdMode->SetConstructionViewMode(ViewModeName); } }), FCanExecuteAction::CreateLambda([this, ViewModeName = SetViewModeCommand.Key]() { if (const UDataflowEditorMode* const EdMode = GetEdMode()) { const bool bIsAnyNodeSelected = EdMode->IsAnyNodeSelected(); return !bIsAnyNodeSelected || EdMode->CanChangeConstructionViewModeTo(ViewModeName); } return false; }), FIsActionChecked::CreateLambda([this, ViewModeName = SetViewModeCommand.Key]() { if (const UDataflowEditorMode* const EdMode = GetEdMode()) { return EdMode->GetConstructionViewMode()->GetName() == ViewModeName; } return false; }) )
254   Объявляет — FUIAction InvalidAction;
255   Вызывает InvalidAction.IsActionVisibleDelegate.BindLambda([]() { return false; })
259 Объявляет — auto OverrideCameraViewVisibility = [this](const TSharedPtr<FUICommandInfo>& Command, ELevelViewportType ViewportType) { TWeakPtr<SDataflowConstructionViewport> WeakSelf = StaticCastWeakPtr<SDataflowConstructionViewport>(AsWeak()); if (CommandList) { if (const FUIAction* CameraViewAction = CommandList->GetActionForCommand(Command)) { FUIAction OverridenCameraViewAction = *CameraViewAction; OverridenCameraViewAction.CanExecuteAction = FCanExecuteAction::CreateLambda( [ViewportType, WeakSelf]() -> bool { if (const TSharedPtr<SDataflowConstructionViewport> Viewport = WeakSelf.Pin()) { if (UDataflowEditorMode* EditorMode = Viewport->GetEdMode()) { if (const UE::Dataflow::IDataflowConstructionViewMode* CurrentViewMode = EditorMode->GetConstructionViewMode()) { const ELevelViewportType ViewModeViewportType = CurrentViewMode->GetViewportType(); // perspective view mode can use any camera view type // ortho view modes are constrained by their unique camera veiw type return (ViewModeViewportType == ELevelViewportType::LVT_Perspective || ViewModeViewportType == ViewportType); } } } return true; }); CommandList->MapAction(Command, OverridenCameraViewAction); } } };
290 Вызывает OverrideCameraViewVisibility(FEditorViewportCommands::Get().Perspective, ELevelViewportType::LVT_Perspective)
291 Вызывает OverrideCameraViewVisibility(FEditorViewportCommands::Get().Front, ELevelViewportType::LVT_OrthoFront)
292 Вызывает OverrideCameraViewVisibility(FEditorViewportCommands::Get().Left, ELevelViewportType::LVT_OrthoLeft)
293 Вызывает OverrideCameraViewVisibility(FEditorViewportCommands::Get().Top, ELevelViewportType::LVT_OrthoTop)
294 Вызывает OverrideCameraViewVisibility(FEditorViewportCommands::Get().Back, ELevelViewportType::LVT_OrthoBack)
295 Вызывает OverrideCameraViewVisibility(FEditorViewportCommands::Get().Right, ELevelViewportType::LVT_OrthoRight)
296 Вызывает OverrideCameraViewVisibility(FEditorViewportCommands::Get().Bottom, ELevelViewportType::LVT_OrthoBottom)
```

<a id="sym-131047"></a>

## SDataflowConstructionViewport::BindCommands::__anondb7a7eb80502

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 229 · function

```
SDataflowConstructionViewport::BindCommands::__anondb7a7eb80502()
```

Лямбда AST · строки 229–234

```
228 Захват лямбды — [this, ViewModeName = SetViewModeCommand.Key]
230 Если (UDataflowEditorMode* const EdMode = GetEdMode())
232   Вызывает EdMode->SetConstructionViewMode(ViewModeName)
```

<a id="sym-131048"></a>

## SDataflowConstructionViewport::BindCommands::__anondb7a7eb80602

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 236 · function

```
SDataflowConstructionViewport::BindCommands::__anondb7a7eb80602()
```

Лямбда AST · строки 236–243

```
235 Захват лямбды — [this, ViewModeName = SetViewModeCommand.Key]
237 Если (const UDataflowEditorMode* const EdMode = GetEdMode())
239   Объявляет — const bool bIsAnyNodeSelected = EdMode->IsAnyNodeSelected();
240   Возвращает !bIsAnyNodeSelected || EdMode->CanChangeConstructionViewModeTo(ViewModeName)
242 Возвращает false
```

<a id="sym-131049"></a>

## SDataflowConstructionViewport::BindCommands::__anondb7a7eb80702

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 245 · function

```
SDataflowConstructionViewport::BindCommands::__anondb7a7eb80702()
```

Лямбда AST · строки 245–251

```
244 Захват лямбды — [this, ViewModeName = SetViewModeCommand.Key]
246 Если (const UDataflowEditorMode* const EdMode = GetEdMode())
248   Возвращает EdMode->GetConstructionViewMode()->GetName() == ViewModeName
250 Возвращает false
```

<a id="sym-131050"></a>

## SDataflowConstructionViewport::BindCommands::__anondb7a7eb80802

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 255 · function

```
SDataflowConstructionViewport::BindCommands::__anondb7a7eb80802()
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — []
255 Возвращает false
```

<a id="sym-131051"></a>

## SDataflowConstructionViewport::BindCommands::__anondb7a7eb80902

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 260 · function

```
SDataflowConstructionViewport::BindCommands::__anondb7a7eb80902(const TSharedPtr<FUICommandInfo>& Command, ELevelViewportType ViewportType)
```

Лямбда AST · строки 260–288

```
259 Захват лямбды — [this]
261 Объявляет — TWeakPtr<SDataflowConstructionViewport> WeakSelf = StaticCastWeakPtr<SDataflowConstructionViewport>(AsWeak());
262 Если (CommandList)
264   Если (const FUIAction* CameraViewAction = CommandList->GetActionForCommand(Command))
266     Объявляет — FUIAction OverridenCameraViewAction = *CameraViewAction;
267     Записывает в OverridenCameraViewAction.CanExecuteAction значение FCanExecuteAction::CreateLambda( [ViewportType, WeakSelf]() -> bool { if (const TSharedPtr<SDataflowConstructionViewport> Viewport = WeakSelf.Pin()) { if (UDataflowEditorMode* EditorMode = Viewport->GetEdMode()) { if (const UE::Dataflow::IDataflowConstructionViewMode* CurrentViewMode = EditorMode->GetConstructionViewMode()) { const ELevelViewportType ViewModeViewportType = CurrentViewMode->GetViewportType(); // perspective view mode can use any camera view type // ortho view modes are constrained by their unique camera veiw type return (ViewModeViewportType == ELevelViewportType::LVT_Perspective || ViewModeViewportType == ViewportType); } } } return true; })
285     Вызывает CommandList->MapAction(Command, OverridenCameraViewAction)
```

<a id="sym-131052"></a>

## SDataflowConstructionViewport::BindCommands::__anondb7a7eb80902::__anondb7a7eb80a02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 269 · function

```
bool SDataflowConstructionViewport::BindCommands::__anondb7a7eb80902::__anondb7a7eb80a02()
```

Лямбда AST · строки 269–284

```
268 Захват лямбды — [ViewportType, WeakSelf]
270 Если (const TSharedPtr<SDataflowConstructionViewport> Viewport = WeakSelf.Pin())
272   Если (UDataflowEditorMode* EditorMode = Viewport->GetEdMode())
274     Если (const UE::Dataflow::IDataflowConstructionViewMode* CurrentViewMode = EditorMode->GetConstructionViewMode())
276       Объявляет — const ELevelViewportType ViewModeViewportType = CurrentViewMode->GetViewportType();
279       Возвращает (ViewModeViewportType == ELevelViewportType::LVT_Perspective || ViewModeViewportType == ViewportType)
283 Возвращает true
```

<a id="sym-131053"></a>

## SDataflowConstructionViewport::IsVisible

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 299 · function

```
bool SDataflowConstructionViewport::IsVisible() const
```

Возвращает результат ViewportWidget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–303

```
302 Возвращает ViewportWidget.IsValid()
```

<a id="sym-131054"></a>

## SDataflowConstructionViewport::GetViewportWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 305 · function

```
TSharedRef<class SEditorViewport> SDataflowConstructionViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–308

```
307 Возвращает SharedThis(this)
```

<a id="sym-131055"></a>

## SDataflowConstructionViewport::GetExtenders

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 310 · function

```
TSharedPtr<FExtender> SDataflowConstructionViewport::GetExtenders() const
```

AST · строки 310–314

```
312 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
313 Возвращает Result
```

<a id="sym-131056"></a>

## SDataflowConstructionViewport::OnFloatingButtonClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 316 · function

```
void SDataflowConstructionViewport::OnFloatingButtonClicked()
```

AST · строки 316–318

```
317 Пустое тело функции.
```

<a id="sym-131057"></a>

## SDataflowConstructionViewport::PopulateViewportOverlays

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 320 · function

```
void SDataflowConstructionViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

AST · строки 320–364

```
322 Вызывает SEditorViewport::PopulateViewportOverlays(Overlay)
324 Операция — Overlay->AddSlot() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(6.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("FloatingBorder")) .Padding(4.f) [ SNew(SRichTextBlock) .Text(this, &SDataflowConstructionViewport::GetOverlayText) ] ]
338 Операция — Overlay->AddSlot() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) [ SNew(SBorder) .BorderBackgroundColor(FColor::Orange) .BorderImage(FCoreStyle::Get().GetBrush("ErrorReporting.Box")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(8, 8)) .Visibility(this, &SDataflowConstructionViewport::GetEditorModeMessageVisibility) [ SNew(STextBlock) .ColorAndOpacity(FColor::Black) .Text(this, &SDataflowConstructionViewport::GetEditorModeMessage) ] ]
357 Операция — Overlay->AddSlot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) .Padding(5.0f) [ BuildShaderPlatformWidget() ]
```

<a id="sym-131058"></a>

## SDataflowConstructionViewport::HasEditorModeMessage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 366 · function

```
bool SDataflowConstructionViewport::HasEditorModeMessage() const
```

AST · строки 366–373

```
368 Если (const UDataflowEditorMode* const DataflowEdMode = GetEdMode())
370   Возвращает DataflowEdMode->HasUserMessage()
372 Возвращает false
```

<a id="sym-131059"></a>

## SDataflowConstructionViewport::GetEditorModeMessageVisibility

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 375 · function

```
EVisibility SDataflowConstructionViewport::GetEditorModeMessageVisibility() const
```

AST · строки 375–380

```
377 Возвращает HasEditorModeMessage() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-131060"></a>

## SDataflowConstructionViewport::GetEditorModeMessage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 382 · function

```
FText SDataflowConstructionViewport::GetEditorModeMessage() const
```

AST · строки 382–389

```
384 Если (const UDataflowEditorMode* const DataflowEdMode = GetEdMode())
386   Возвращает DataflowEdMode->GetUserMessage()
388 Возвращает {}
```

<a id="sym-131061"></a>

## SDataflowConstructionViewport::GetOverlayText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.cpp, строка 391 · function

```
FText SDataflowConstructionViewport::GetOverlayText() const
```

AST · строки 391–399

```
393 Если (DataflowClient)
395   Возвращает FText::FromString(DataflowClient->GetOverlayString())
398 Возвращает FText()
```

<a id="sym-131062"></a>

## SDataflowConstructionViewport::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 21 · function

```
SDataflowConstructionViewport::SLATE_BEGIN_ARGS(SDataflowConstructionViewport)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-131063"></a>

## SDataflowConstructionViewport::SLATE_ARGUMENT

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 22 · prototype

```
SDataflowConstructionViewport::SLATE_ARGUMENT(TSharedPtr<FDataflowConstructionViewportClient>,ViewportClient)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-131064"></a>

## SDataflowConstructionViewport::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 27 · prototype

```
void SDataflowConstructionViewport::Construct(const FArguments & InArgs,const FAssetEditorViewportConstructionArgs & InViewportConstructionArgs)
```

[Разбор связанной реализации](symbols-0132.md#sym-131033)

<a id="sym-131065"></a>

## SDataflowConstructionViewport::BindCommands

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 30 · prototype

```
void SDataflowConstructionViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0132.md#sym-131046)

Комментарий исходника

```
SEditorViewport
```

<a id="sym-131066"></a>

## SDataflowConstructionViewport::BuildViewportToolbar

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 31 · prototype

```
TSharedPtr<SWidget> SDataflowConstructionViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0132.md#sym-131040)

<a id="sym-131067"></a>

## SDataflowConstructionViewport::CreatePreviewProfileController

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 32 · prototype

```
TSharedPtr<IPreviewProfileController> SDataflowConstructionViewport::CreatePreviewProfileController()
```

[Разбор связанной реализации](symbols-0132.md#sym-131042)

<a id="sym-131068"></a>

## SDataflowConstructionViewport::IsVisible

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 33 · prototype

```
bool SDataflowConstructionViewport::IsVisible() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131053)

<a id="sym-131069"></a>

## SDataflowConstructionViewport::OnFocusViewportToSelection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 34 · prototype

```
void SDataflowConstructionViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0132.md#sym-131043)

<a id="sym-131070"></a>

## SDataflowConstructionViewport::GetViewportWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 37 · prototype

```
TSharedRef<class SEditorViewport> SDataflowConstructionViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0132.md#sym-131054)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider
```

<a id="sym-131071"></a>

## SDataflowConstructionViewport::GetExtenders

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 38 · prototype

```
TSharedPtr<FExtender> SDataflowConstructionViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131055)

<a id="sym-131072"></a>

## SDataflowConstructionViewport::OnFloatingButtonClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 39 · prototype

```
void SDataflowConstructionViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0132.md#sym-131056)

<a id="sym-131073"></a>

## SDataflowConstructionViewport::PopulateViewportOverlays

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 40 · prototype

```
void SDataflowConstructionViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-0132.md#sym-131057)

<a id="sym-131074"></a>

## SDataflowConstructionViewport::GetOverlayText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 42 · prototype

```
FText SDataflowConstructionViewport::GetOverlayText() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131061)

<a id="sym-131075"></a>

## SDataflowConstructionViewport::HasEditorModeMessage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 43 · prototype

```
bool SDataflowConstructionViewport::HasEditorModeMessage() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131058)

<a id="sym-131076"></a>

## SDataflowConstructionViewport::GetEditorModeMessage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 44 · prototype

```
FText SDataflowConstructionViewport::GetEditorModeMessage() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131060)

<a id="sym-131077"></a>

## SDataflowConstructionViewport::GetEditorModeMessageVisibility

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 45 · prototype

```
EVisibility SDataflowConstructionViewport::GetEditorModeMessageVisibility() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131059)

<a id="sym-131078"></a>

## SDataflowConstructionViewport::FocusViewportToSelection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 46 · prototype

```
void SDataflowConstructionViewport::FocusViewportToSelection(bool bInstant)
```

[Разбор связанной реализации](symbols-0132.md#sym-131044)

<a id="sym-131079"></a>

## SDataflowConstructionViewport::GetDataflowClient

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 48 · function

```
TSharedPtr<FDataflowConstructionViewportClient> SDataflowConstructionViewport::GetDataflowClient() const
```

AST · строки 48–48

```
48 Возвращает DataflowClient
```

<a id="sym-131080"></a>

## SDataflowConstructionViewport::BuildVisualizationMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 51 · prototype

```
void SDataflowConstructionViewport::BuildVisualizationMenu(FToolMenuSection & MenuSection)
```

[Разбор связанной реализации](symbols-0132.md#sym-131035)

<a id="sym-131081"></a>

## SDataflowConstructionViewport::BuildViewMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 52 · prototype

```
void SDataflowConstructionViewport::BuildViewMenu(FToolMenuSection & MenuSection)
```

[Разбор связанной реализации](symbols-0132.md#sym-131037)

<a id="sym-131082"></a>

## SDataflowConstructionViewport::GetConstructionScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 54 · prototype

```
TWeakPtr<FDataflowConstructionScene> SDataflowConstructionViewport::GetConstructionScene() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131034)

<a id="sym-131083"></a>

## SDataflowConstructionViewport::GetEdMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewport.h, строка 62 · prototype

```
UDataflowEditorMode * SDataflowConstructionViewport::GetEdMode() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131045)

<a id="sym-131084"></a>

## FDataflowConstructionViewportClient::FDataflowConstructionViewportClient

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 30 · function

```
FDataflowConstructionViewportClient::FDataflowConstructionViewportClient(FEditorModeTools * InModeTools,TWeakPtr<FDataflowConstructionScene> InConstructionScene,const bool bCouldTickScene,const TWeakPtr<SEditorViewport> InEditorViewportWidget)
```

AST · строки 30–62

```
33 Инициализирует — : FDataflowEditorViewportClientBase(InModeTools, InConstructionScene, bCouldTickScene, InEditorViewportWidget) , ConstructionScene(InConstructionScene)
37 Вызывает OverrideNearClipPlane(KINDA_SMALL_NUMBER)
40 Записывает в MinimumFocusRadius значение 0.1f
42 Вызывает EngineShowFlags.SetSelectionOutline(true)
43 Вызывает EngineShowFlags.EnableAdvancedFeatures()
45 Записывает в bEnableSceneTicking значение bCouldTickScene
47 Вызывает UpdateFromSettings()
49 Если (UDataflowEditorOptions* const MutableOptions = GetMutableDefault<UDataflowEditorOptions>())
51   Записывает в OnSettingsChangeHandle значение MutableOptions->OnSettingChanged().AddLambda([this](UObject*, FPropertyChangedEvent& Event) { UpdateFromSettings(); })
53   Вызывает SetCameraSpeedSettings(MutableOptions->ConstructionCameraSpeedSettings)
56 Записывает в WidgetMode значение UE::Widget::WM_None
57 Если (ModeTools)
59   Вызывает ModeTools->SetWidgetMode(WidgetMode)
60   Вызывает ModeTools->SetCoordSystem(COORD_Local)
```

<a id="sym-131085"></a>

## FDataflowConstructionViewportClient::FDataflowConstructionViewportClient::__anon3e5298170102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 51 · function

```
FDataflowConstructionViewportClient::FDataflowConstructionViewportClient::__anon3e5298170102(UObject*, FPropertyChangedEvent& Event)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — [this]
51 Вызывает UpdateFromSettings()
```

<a id="sym-131086"></a>

## FDataflowConstructionViewportClient::ShouldOrbitCamera

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 64 · function

```
bool FDataflowConstructionViewportClient::ShouldOrbitCamera() const
```

AST · строки 64–71

```
66 Если (ConstructionViewMode && ConstructionViewMode->IsPerspective())
68   Возвращает FEditorViewportClient::ShouldOrbitCamera()
70 Возвращает false
```

<a id="sym-131087"></a>

## FDataflowConstructionViewportClient::UpdateFromSettings

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 74 · function

```
void FDataflowConstructionViewportClient::UpdateFromSettings()
```

AST · строки 74–132

```
76 Вызывает BehaviorsFor2DMode.Reset()
77 Записывает в OrthoScrollBehaviorTarget значение MakeUnique<FEditor2DScrollBehaviorTarget>(this)
79 Объявляет — bool bUseRightMouseButton = true;
80 Объявляет — bool bUseMiddleMouseButton = true;
81 Если (const UDataflowEditorOptions* const Options = GetDefault<UDataflowEditorOptions>())
83   Записывает в bUseRightMouseButton значение (Options->ConstructionViewportMousePanButton == EDataflowConstructionViewportMousePanButton::Right || Options->ConstructionViewportMousePanButton == EDataflowConstructionViewportMousePanButton::RightOrMiddle)
84   Записывает в bUseMiddleMouseButton значение (Options->ConstructionViewportMousePanButton == EDataflowConstructionViewportMousePanButton::Middle || Options->ConstructionViewportMousePanButton == EDataflowConstructionViewportMousePanButton::RightOrMiddle)
88 Объявляет — constexpr int ViewportBehaviorPriority = FMath::Max(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY, FInputCapturePriority::DEFAULT_TOOL_PRIORITY) + 3;
90 Если (bUseRightMouseButton)
92   Объявляет — UClickDragInputBehavior* const RightMouseClickDragInputBehavior = NewObject<UClickDragInputBehavior>();
93   Вызывает RightMouseClickDragInputBehavior->Initialize(OrthoScrollBehaviorTarget.Get())
94   Вызывает RightMouseClickDragInputBehavior->SetDefaultPriority(ViewportBehaviorPriority)
95   Вызывает RightMouseClickDragInputBehavior->SetUseRightMouseButton()
96   Вызывает BehaviorsFor2DMode.Add(RightMouseClickDragInputBehavior)
99 Если (bUseMiddleMouseButton)
101   Объявляет — UClickDragInputBehavior* const MiddleMouseClickDragInputBehavior = NewObject<UClickDragInputBehavior>();
102   Вызывает MiddleMouseClickDragInputBehavior->Initialize(OrthoScrollBehaviorTarget.Get())
103   Вызывает MiddleMouseClickDragInputBehavior->SetDefaultPriority(ViewportBehaviorPriority)
104   Вызывает MiddleMouseClickDragInputBehavior->SetUseMiddleMouseButton()
105   Вызывает BehaviorsFor2DMode.Add(MiddleMouseClickDragInputBehavior)
108 Записывает в ZoomBehaviorTarget значение MakeUnique<FEditor2DMouseWheelZoomBehaviorTarget>(this)
110 Объявляет — constexpr float CameraFarPlaneWorldZ = -10.0f;
111 Объявляет — constexpr float CameraNearPlaneProportionZ = 0.8f;
112 Вызывает ZoomBehaviorTarget->SetCameraFarPlaneWorldZ(CameraFarPlaneWorldZ)
113 Вызывает ZoomBehaviorTarget->SetCameraNearPlaneProportionZ(CameraNearPlaneProportionZ)
114 Вызывает ZoomBehaviorTarget->SetZoomLimits(0.001, 100000)
115 Объявляет — UMouseWheelInputBehavior* const ZoomBehavior = NewObject<UMouseWheelInputBehavior>();
116 Вызывает ZoomBehavior->Initialize(ZoomBehaviorTarget.Get())
117 Вызывает ZoomBehavior->SetDefaultPriority(ViewportBehaviorPriority)
118 Вызывает BehaviorsFor2DMode.Add(ZoomBehavior)
121 Если (const UDataflowEditorOptions* const Options = UDataflowEditorOptions::StaticClass()->GetDefaultObject<UDataflowEditorOptions>())
123   Записывает в FOVAngle значение Options->ConstructionViewFOV
124   Записывает в ViewFOV значение FOVAngle
125   Записывает в ExposureSettings.bFixed значение Options->bConstructionViewFixedExposure
128 Если (ConstructionViewMode != nullptr)
130   Вызывает SetConstructionViewMode(ConstructionViewMode)
```

<a id="sym-131088"></a>

## FDataflowConstructionViewportClient::~FDataflowConstructionViewportClient

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 134 · function

```
FDataflowConstructionViewportClient::~FDataflowConstructionViewportClient()
```

AST · строки 134–148

```
136 Если (UDataflowEditorOptions* const MutableOptions = GetMutableDefault<UDataflowEditorOptions>())
138   Вызывает MutableOptions->OnSettingChanged().Remove(OnSettingsChangeHandle)
141 Если (UDataflowEditorOptions* const Options = UDataflowEditorOptions::StaticClass()->GetDefaultObject<UDataflowEditorOptions>())
143   Записывает в Options->ConstructionViewFOV значение FOVAngle
144   Записывает в Options->bConstructionViewFixedExposure значение ExposureSettings.bFixed
145   Записывает в Options->ConstructionCameraSpeedSettings значение GetCameraSpeedSettings()
146   Вызывает Options->SaveConfig()
```

<a id="sym-131089"></a>

## FDataflowConstructionViewportClient::GetWidgetMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 150 · function

```
UE::Widget::EWidgetMode FDataflowConstructionViewportClient::GetWidgetMode() const
```

AST · строки 150–154

```
153 Возвращает UE::Widget::WM_None
```

<a id="sym-131090"></a>

## FDataflowConstructionViewportClient::CanSetWidgetMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 156 · function

```
bool FDataflowConstructionViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

AST · строки 156–161

```
158 Возвращает NewMode == UE::Widget::EWidgetMode::WM_Translate || NewMode == UE::Widget::EWidgetMode::WM_Scale || NewMode == UE::Widget::EWidgetMode::WM_Rotate
```

<a id="sym-131091"></a>

## FDataflowConstructionViewportClient::SetWidgetMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 163 · function

```
void FDataflowConstructionViewportClient::SetWidgetMode(UE::Widget::EWidgetMode NewMode)
```

AST · строки 163–170

```
165 Если (ModeTools)
167   Вызывает ModeTools->SetWidgetMode(NewMode)
169 Записывает в WidgetMode значение NewMode
```

<a id="sym-131092"></a>

## FDataflowConstructionViewportClient::SetDataflowEditorToolkit

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 172 · function

```
void FDataflowConstructionViewportClient::SetDataflowEditorToolkit(TWeakPtr<FDataflowEditorToolkit> InDataflowEditorToolkitPtr)
```

Выполняет присваивание DataflowEditorToolkitPtr из InDataflowEditorToolkitPtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–175

```
174 Записывает в DataflowEditorToolkitPtr значение InDataflowEditorToolkitPtr
```

<a id="sym-131093"></a>

## FDataflowConstructionViewportClient::SetToolCommandList

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 177 · function

```
void FDataflowConstructionViewportClient::SetToolCommandList(TWeakPtr<FUICommandList> InToolCommandList)
```

Выполняет присваивание ToolCommandList из InToolCommandList. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–180

```
179 Записывает в ToolCommandList значение InToolCommandList
```

<a id="sym-131094"></a>

## FDataflowConstructionViewportClient::Tick

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 182 · function

```
void FDataflowConstructionViewportClient::Tick(float DeltaSeconds)
```

AST · строки 182–189

```
184 Вызывает Super::Tick(DeltaSeconds)
185 Если (const TSharedPtr<FDataflowConstructionScene> DataflowConstructionScenePtr = ConstructionScene.Pin())
187   Вызывает DataflowConstructionScenePtr->TickDataflowScene(DeltaSeconds)
```

<a id="sym-131095"></a>

## FDataflowConstructionViewportClient::ShowMeshEdges

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 191 · function

```
void FDataflowConstructionViewportClient::ShowMeshEdges(bool bShow)
```

AST · строки 191–195

```
193 Вызывает EngineShowFlags.SetMeshEdges(bShow)
194 Вызывает Invalidate()
```

<a id="sym-131096"></a>

## FDataflowConstructionViewportClient::GetSelectedComponents

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 197 · function

```
USelection * FDataflowConstructionViewportClient::GetSelectedComponents() const
```

AST · строки 197–207

```
199 Если (const TSharedPtr<FDataflowConstructionScene> DataflowConstructionScenePtr = ConstructionScene.Pin())
201   Если (USelection* const SceneSelection = DataflowConstructionScenePtr->GetSelectedComponents())
203     Возвращает SceneSelection
206 Возвращает ModeTools? ModeTools->GetSelectedComponents(): nullptr
```

<a id="sym-131097"></a>

## FDataflowConstructionViewportClient::InputKey

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 209 · function

```
bool FDataflowConstructionViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 209–238

```
212 Объявляет — const TSharedPtr<FUICommandList> PinnedToolCommandList = ToolCommandList.Pin();
213 Если (EventArgs.Event != IE_Released && PinnedToolCommandList.IsValid())
215   Объявляет — const FModifierKeysState KeyState = FSlateApplication::Get().GetModifierKeys();
216   Если (PinnedToolCommandList->ProcessCommandBindings(EventArgs.Key, KeyState, (EventArgs.Event == IE_Repeat)))
218     Возвращает true
223 Если (ConstructionViewMode && ConstructionViewMode->IsPerspective())
225   Возвращает FDataflowEditorViewportClientBase::InputKey(EventArgs)
229 Если (bDisableInput)
231   Возвращает true
235 Возвращает ModeTools ? ModeTools->InputKey(this, EventArgs.Viewport, EventArgs.Key, EventArgs.Event) : false
```

<a id="sym-131098"></a>

## FDataflowConstructionViewportClient::ProcessClick

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 241 · function

```
void FDataflowConstructionViewportClient::ProcessClick(FSceneView & View,HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

AST · строки 241–245

```
243 Вызывает Super::ProcessClick(View, HitProxy, Key, Event, HitX, HitY)
244 Вызывает OnViewportClicked(HitProxy)
```

<a id="sym-131099"></a>

## FDataflowConstructionViewportClient::OnViewportClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 247 · function

```
void FDataflowConstructionViewportClient::OnViewportClicked(HHitProxy * HitProxy)
```

AST · строки 247–356

```
249 Объявляет — auto EnableToolForSelectedNode = [&](USelection* SelectedComponents) { if (TSharedPtr<FDataflowEditorToolkit> DataflowEditorToolkit = DataflowEditorToolkitPtr.Pin()) { const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin(); if (ConstructionScenePtr && ConstructionScenePtr->GetDataflowModeManager()) { if (UDataflowEditorMode* DataflowMode = Cast<UDataflowEditorMode>(ConstructionScenePtr->GetDataflowModeManager()->GetActiveScriptableMode(UDataflowEditorMode::EM_DataflowEditorModeId))) { if (TSharedPtr<SDataflowGraphEditor> GraphEditor = DataflowEditorToolkit->GetDataflowGraphEditor()) { if (UEdGraphNode* SelectedNode = GraphEditor->GetSingleSelectedNode()) { if (SelectedComponents && SelectedComponents->Num() == 1) { DataflowMode->StartToolForSelectedNode(SelectedNode); } } } } } } };
273 Объявляет — auto UpdateSelectedComponentInViewport = [&](USelection* SelectedComponents) { TArray<UPrimitiveComponent*> PreviouslySelectedComponents; SelectedComponents->GetSelectedObjects<UPrimitiveComponent>(PreviouslySelectedComponents); SelectedComponents->Modify(); SelectedComponents->BeginBatchSelectOperation(); SelectedComponents->DeselectAll(); if (HitProxy && HitProxy->IsA(HActor::StaticGetType())) { const HActor* ActorProxy = static_cast<HActor*>(HitProxy); if (ActorProxy && ActorProxy->PrimComponent && ActorProxy->Actor) { UPrimitiveComponent* Component = const_cast<UPrimitiveComponent*>(ActorProxy->PrimComponent.Get()); SelectedComponents->Select(Component); Component->PushSelectionToProxy(); } } SelectedComponents->EndBatchSelectOperation(); for (UPrimitiveComponent* const Component : PreviouslySelectedComponents) { Component->PushSelectionToProxy(); } };
302 Объявляет — auto SelectSingleNodeInGraph = [&](TObjectPtr<const UDataflowEdNode> Node) { if (TSharedPtr<FDataflowEditorToolkit> DataflowEditorToolkit = DataflowEditorToolkitPtr.Pin()) { if (TSharedPtr<SDataflowGraphEditor> GraphEditor = DataflowEditorToolkit->GetDataflowGraphEditor()) { GraphEditor->GetGraphPanel()->SelectionManager.SelectSingleNode((UObject*)Node.Get()); } } };
313 Объявляет — auto IsInteractiveToolActive = [&]() { if (const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin()) { if (UDataflowEditorMode* const DataflowMode = Cast<UDataflowEditorMode>( ConstructionScenePtr->GetDataflowModeManager()->GetActiveScriptableMode(UDataflowEditorMode::EM_DataflowEditorModeId))) { if (UEditorInteractiveToolsContext* const ToolsContext = DataflowMode->GetInteractiveToolsContext()) { return ToolsContext->HasActiveTool(); } } } return false; };
329 Объявляет — TArray<UPrimitiveComponent*> CurrentlySelectedComponents;
330 Если (!IsInteractiveToolActive())
332   Если (USelection* SelectedComponents = GetSelectedComponents())
334     Вызывает UpdateSelectedComponentInViewport(SelectedComponents)
336     Если (bool bIsAltKeyDown = Viewport->KeyState(EKeys::LeftAlt) || Viewport->KeyState(EKeys::RightAlt))
338       Если (UDataflowEditorCollectionComponent* DataflowComponent = SelectedComponents->GetBottom<UDataflowEditorCollectionComponent>())
341         Вызывает SelectSingleNodeInGraph(DataflowComponent->Node)
345     Вызывает EnableToolForSelectedNode(SelectedComponents)
347     Вызывает SelectedComponents->GetSelectedObjects<UPrimitiveComponent>(CurrentlySelectedComponents)
352 Объявляет — TArray<FDataflowBaseElement*> DataflowElements;
353 Вызывает GetSelectedElements(HitProxy, DataflowElements)
355 Вызывает OnSelectionChangedMulticast.Broadcast(CurrentlySelectedComponents, DataflowElements)
```

<a id="sym-131100"></a>

## FDataflowConstructionViewportClient::OnViewportClicked::__anon3e5298170202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 250 · function

```
FDataflowConstructionViewportClient::OnViewportClicked::__anon3e5298170202(USelection* SelectedComponents)
```

Лямбда AST · строки 250–271

```
249 Захват лямбды — [&]
251 Если (TSharedPtr<FDataflowEditorToolkit> DataflowEditorToolkit = DataflowEditorToolkitPtr.Pin())
253   Объявляет — const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin();
254   Если (ConstructionScenePtr && ConstructionScenePtr->GetDataflowModeManager())
256     Если (UDataflowEditorMode* DataflowMode = Cast<UDataflowEditorMode>(ConstructionScenePtr->GetDataflowModeManager()->GetActiveScriptableMode(UDataflowEditorMode::EM_DataflowEditorModeId)))
258       Если (TSharedPtr<SDataflowGraphEditor> GraphEditor = DataflowEditorToolkit->GetDataflowGraphEditor())
260         Если (UEdGraphNode* SelectedNode = GraphEditor->GetSingleSelectedNode())
262           Если (SelectedComponents && SelectedComponents->Num() == 1)
264             Вызывает DataflowMode->StartToolForSelectedNode(SelectedNode)
```

<a id="sym-131101"></a>

## FDataflowConstructionViewportClient::OnViewportClicked::__anon3e5298170302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 274 · function

```
FDataflowConstructionViewportClient::OnViewportClicked::__anon3e5298170302(USelection* SelectedComponents)
```

Лямбда AST · строки 274–300

```
273 Захват лямбды — [&]
275 Объявляет — TArray<UPrimitiveComponent*> PreviouslySelectedComponents;
276 Вызывает SelectedComponents->GetSelectedObjects<UPrimitiveComponent>(PreviouslySelectedComponents)
278 Вызывает SelectedComponents->Modify()
279 Вызывает SelectedComponents->BeginBatchSelectOperation()
281 Вызывает SelectedComponents->DeselectAll()
283 Если (HitProxy && HitProxy->IsA(HActor::StaticGetType()))
285   Объявляет — const HActor* ActorProxy = static_cast<HActor*>(HitProxy);
286   Если (ActorProxy && ActorProxy->PrimComponent && ActorProxy->Actor)
288     Объявляет — UPrimitiveComponent* Component = const_cast<UPrimitiveComponent*>(ActorProxy->PrimComponent.Get());
289     Вызывает SelectedComponents->Select(Component)
290     Вызывает Component->PushSelectionToProxy()
294 Вызывает SelectedComponents->EndBatchSelectOperation()
296 Перебор — for (UPrimitiveComponent* const Component : PreviouslySelectedComponents)
298   Вызывает Component->PushSelectionToProxy()
```

<a id="sym-131102"></a>

## FDataflowConstructionViewportClient::OnViewportClicked::__anon3e5298170402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 303 · function

```
FDataflowConstructionViewportClient::OnViewportClicked::__anon3e5298170402(TObjectPtr<const UDataflowEdNode> Node)
```

Лямбда AST · строки 303–311

```
302 Захват лямбды — [&]
304 Если (TSharedPtr<FDataflowEditorToolkit> DataflowEditorToolkit = DataflowEditorToolkitPtr.Pin())
306   Если (TSharedPtr<SDataflowGraphEditor> GraphEditor = DataflowEditorToolkit->GetDataflowGraphEditor())
308     Вызывает GraphEditor->GetGraphPanel()->SelectionManager.SelectSingleNode((UObject*)Node.Get())
```

<a id="sym-131103"></a>

## FDataflowConstructionViewportClient::OnViewportClicked::__anon3e5298170502

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 314 · function

```
FDataflowConstructionViewportClient::OnViewportClicked::__anon3e5298170502()
```

Лямбда AST · строки 314–327

```
313 Захват лямбды — [&]
315 Если (const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin())
317   Если (UDataflowEditorMode* const DataflowMode = Cast<UDataflowEditorMode>( ConstructionScenePtr->GetDataflowModeManager()->GetActiveScriptableMode(UDataflowEditorMode::EM_DataflowEditorModeId)))
320     Если (UEditorInteractiveToolsContext* const ToolsContext = DataflowMode->GetInteractiveToolsContext())
322       Возвращает ToolsContext->HasActiveTool()
326 Возвращает false
```

<a id="sym-131104"></a>

## FDataflowConstructionViewportClient::FocusViewportOnBoundingBox

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 358 · function

```
void FDataflowConstructionViewportClient::FocusViewportOnBoundingBox(const FBox & BoundingBox,bool bInstant)
```

AST · строки 358–371

```
360 Вызывает FDataflowEditorViewportClientBase::FocusViewportOnBox(BoundingBox, bInstant)
363 Если (ConstructionViewMode && !ConstructionViewMode->IsPerspective())
365   Объявляет — const double AbsZ = FMath::Abs(ViewTransformPerspective.GetLocation().Z);
366   Объявляет — constexpr double CameraFarPlaneWorldZ = -10.0;
367   Объявляет — constexpr double CameraNearPlaneProportionZ = 0.8;
368   Вызывает OverrideFarClipPlane(static_cast<float>(AbsZ - CameraFarPlaneWorldZ))
369   Вызывает OverrideNearClipPlane(static_cast<float>(AbsZ * (1.0 - CameraNearPlaneProportionZ)))
```

<a id="sym-131105"></a>

## FDataflowConstructionViewportClient::SetConstructionViewMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 373 · function

```
void FDataflowConstructionViewportClient::SetConstructionViewMode(const UE::Dataflow::IDataflowConstructionViewMode * InViewMode)
```

AST · строки 373–439

```
375 Вызывает checkf(InViewMode, TEXT("SetConstructionViewMode received null IDataflowConstructionViewMode pointer"))
377 Если (ConstructionViewMode)
379   Записывает в SavedInactiveViewTransforms.FindOrAdd(ConstructionViewMode->GetName()) значение GetViewTransform()
382 Записывает в ConstructionViewMode значение InViewMode
384 Если (ConstructionViewMode && ConstructionViewMode->IsPerspective())
386   Вызывает OverrideFarClipPlane(0)
387   Вызывает OverrideNearClipPlane(UE_KINDA_SMALL_NUMBER)
389 Иначе
391   Объявляет — const double AbsZ = FMath::Abs(ViewTransformPerspective.GetLocation().Z);
392   Объявляет — constexpr double CameraFarPlaneWorldZ = -10.0;
393   Объявляет — constexpr double CameraNearPlaneProportionZ = 0.8;
394   Вызывает OverrideFarClipPlane(static_cast<float>(AbsZ - CameraFarPlaneWorldZ))
395   Вызывает OverrideNearClipPlane(static_cast<float>(AbsZ * (1.0 - CameraNearPlaneProportionZ)))
398 Вызывает BehaviorSet->RemoveAll()
400 Если (InViewMode->IsPerspective())
402   Перебор — for (UInputBehavior* const Behavior : BaseBehaviors)
404     Вызывает BehaviorSet->Add(Behavior)
407 Иначе
409   Перебор — for (UInputBehavior* const Behavior : BehaviorsFor2DMode)
411     Вызывает BehaviorSet->Add(Behavior)
415 Если (ModeTools)
417   Вызывает ModeTools->GetInteractiveToolsContext()->InputRouter->DeregisterSource(this)
418   Вызывает ModeTools->GetInteractiveToolsContext()->InputRouter->RegisterSource(this)
421 Если (const FViewportCameraTransform* const FoundPreviousTransform = SavedInactiveViewTransforms.Find(InViewMode->GetName()))
423   Записывает в ViewTransformPerspective значение *FoundPreviousTransform
425 Иначе
430 Записывает в bDrawAxes значение ConstructionViewMode->IsPerspective()
433 Если (TSharedPtr<FDataflowEditorToolkit> DataflowEditorToolkit = DataflowEditorToolkitPtr.Pin())
435   Вызывает DataflowEditorToolkit->OnConstructionViewModeChanged(ConstructionViewMode)
438 Вызывает Invalidate()
```

<a id="sym-131106"></a>

## FDataflowConstructionViewportClient::Draw

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 441 · function

```
void FDataflowConstructionViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 441–453

```
443 Вызывает FDataflowEditorViewportClientBase::Draw(View, PDI)
445 Если (const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin())
447   Объявляет — using namespace UE::Dataflow;
448   Перебор — for (const TPair<FName, TUniquePtr<IDataflowConstructionVisualization>>& Visualization : FDataflowConstructionVisualizationRegistry::GetInstance().GetVisualizations())
450     Вызывает Visualization.Value->Draw(ConstructionScenePtr.Get(), PDI, View)
```

<a id="sym-131107"></a>

## FDataflowConstructionViewportClient::DrawCanvas

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 455 · function

```
void FDataflowConstructionViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 455–472

```
457 Вызывает FEditorViewportClient::DrawCanvas(InViewport, View, Canvas)
459 Если (const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin())
461   Объявляет — using namespace UE::Dataflow;
462   Перебор — for (const TPair<FName, TUniquePtr<IDataflowConstructionVisualization>>& Visualization : FDataflowConstructionVisualizationRegistry::GetInstance().GetVisualizations())
464     Вызывает Visualization.Value->DrawCanvas(ConstructionScenePtr.Get(), &Canvas, &View)
468 Если (const TSharedPtr<FDataflowEditorToolkit> DataflowEditorToolkit = DataflowEditorToolkitPtr.Pin())
470   Вызывает DataflowEditorToolkit->DrawPropertyGizmoLabels(&Canvas, &View)
```

<a id="sym-131108"></a>

## FDataflowConstructionViewportClient::GetMinimumOrthoZoom

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 474 · function

```
float FDataflowConstructionViewportClient::GetMinimumOrthoZoom() const
```

AST · строки 474–478

```
477 Возвращает 1.0f
```

<a id="sym-131109"></a>

## FDataflowConstructionViewportClient::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 480 · function

```
void FDataflowConstructionViewportClient::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 480–484

```
482 Вызывает FDataflowEditorViewportClientBase::AddReferencedObjects(Collector)
483 Вызывает Collector.AddReferencedObjects(BehaviorsFor2DMode)
```

<a id="sym-131110"></a>

## FDataflowConstructionViewportClient::GetOverlayString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionViewportClient.cpp, строка 486 · function

```
FString FDataflowConstructionViewportClient::GetOverlayString() const
```

AST · строки 486–494

```
488 Если (TSharedPtr<FDataflowEditorToolkit> DataflowEditorToolkit = DataflowEditorToolkitPtr.Pin())
490   Возвращает DataflowEditorToolkit->GetDebugDrawOverlayString()
493 Возвращает {}
```

<a id="sym-131111"></a>

## UE::Dataflow::FDataflowConstructionVisualizationRegistry::GetInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionVisualization.cpp, строка 11 · function

```
FDataflowConstructionVisualizationRegistry & UE::Dataflow::FDataflowConstructionVisualizationRegistry::GetInstance()
```

Границы Ctags · строки 11–14

```
13 Возвращает TLazySingleton<FDataflowConstructionVisualizationRegistry>::Get()
```

<a id="sym-131112"></a>

## UE::Dataflow::FDataflowConstructionVisualizationRegistry::TearDown

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionVisualization.cpp, строка 16 · function

```
void UE::Dataflow::FDataflowConstructionVisualizationRegistry::TearDown()
```

AST · строки 16–19

```
18 Возвращает TLazySingleton<FDataflowConstructionVisualizationRegistry>::TearDown()
```

<a id="sym-131113"></a>

## UE::Dataflow::FDataflowConstructionVisualizationRegistry::RegisterVisualization

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionVisualization.cpp, строка 21 · function

```
void UE::Dataflow::FDataflowConstructionVisualizationRegistry::RegisterVisualization(TUniquePtr<IDataflowConstructionVisualization> && Visualization)
```

AST · строки 21–32

```
23 Объявляет — const FName NewVisualizationName = Visualization->GetName();
24 Если (VisualizationMap.Contains(NewVisualizationName))
26   Вызывает UE_LOGF(LogChaos, Warning, "Dataflow construction viewport visualization registration conflicts with existing visualization: %ls", *NewVisualizationName.ToString())
28 Иначе
30   Вызывает VisualizationMap.Add(NewVisualizationName, MoveTemp(Visualization))
```

<a id="sym-131114"></a>

## UE::Dataflow::FDataflowConstructionVisualizationRegistry::DeregisterVisualization

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionVisualization.cpp, строка 34 · function

```
void UE::Dataflow::FDataflowConstructionVisualizationRegistry::DeregisterVisualization(const FName & VisualizationName)
```

AST · строки 34–44

```
36 Если (!VisualizationMap.Contains(VisualizationName))
38   Вызывает UE_LOGF(LogChaos, Warning, "Dataflow visualization deregistration -- visualization not registered : %ls", *VisualizationName.ToString())
40 Иначе
42   Вызывает VisualizationMap.Remove(VisualizationName)
```

<a id="sym-131115"></a>

## UE::Dataflow::FDataflowConstructionVisualizationRegistry::GetVisualizations

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionVisualization.cpp, строка 46 · function

```
const TMap<FName,TUniquePtr<IDataflowConstructionVisualization>> & UE::Dataflow::FDataflowConstructionVisualizationRegistry::GetVisualizations() const
```

Границы Ctags · строки 46–49

```
48 Возвращает VisualizationMap
```

<a id="sym-131116"></a>

## UE::Dataflow::FDataflowConstructionVisualizationRegistry::GetVisualization

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowConstructionVisualization.cpp, строка 51 · function

```
const IDataflowConstructionVisualization * UE::Dataflow::FDataflowConstructionVisualizationRegistry::GetVisualization(const FName & Name) const
```

AST · строки 51–58

```
53 Если (VisualizationMap.Contains(Name))
55   Возвращает VisualizationMap[Name].Get()
57 Возвращает nullptr
```

<a id="sym-131117"></a>

## DEFINE_LOG_CATEGORY

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditor.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogDataflowEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-131118"></a>

## UDataflowEditor::UDataflowEditor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditor.cpp, строка 19 · function

```
UDataflowEditor::UDataflowEditor()
```

AST · строки 19–20

```
19 Инициализирует — : Super()
20 Пустое тело функции.
```

<a id="sym-131119"></a>

## UDataflowEditor::CreateToolkit

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditor.cpp, строка 22 · function

```
TSharedPtr<FBaseAssetToolkit> UDataflowEditor::CreateToolkit()
```

AST · строки 22–26

```
24 Объявляет — TSharedPtr<FDataflowEditorToolkit> DataflowToolkit = MakeShared<FDataflowEditorToolkit>(this);
25 Возвращает DataflowToolkit
```

<a id="sym-131120"></a>

## UDataflowEditor::AddEditorSettings

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditor.cpp, строка 29 · function

```
void UDataflowEditor::AddEditorSettings(const UDataflowEditorSettings * Settings)
```

Передаёт управление EditorSettings.Add с аргументами Settings. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает EditorSettings.Add(Settings)
```

<a id="sym-131121"></a>

## UDataflowEditor::Initialize

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditor.cpp, строка 34 · function

```
void UDataflowEditor::Initialize(const TArray<TObjectPtr<UObject>> & InObjects,const TSubclassOf<AActor> & InPreviewClass)
```

AST · строки 34–93

```
36 Если (!InObjects.IsEmpty())
38   Объявляет — const TObjectPtr<UObject> ContentOwner = InObjects[0];
39   Объявляет — TArray<TObjectPtr<UObject>> RequiredObjects = { ContentOwner };
41   Если (!EditorContent)
43     Объявляет — UDataflow* DataflowAsset = Cast<UDataflow>(ContentOwner);
44     Если (DataflowAsset)
46       Записывает в EditorContent значение UE::DataflowContextHelpers::CreateNewDataflowContent<UDataflowBaseContent>(ContentOwner)
47       Вызывает EditorContent->SetDataflowOwner(DataflowAsset)
48       Вызывает EditorContent->SetDataflowAsset(DataflowAsset)
50     Иначе
52       Если (IDataflowContentOwner* EditorContentOwner = Cast<IDataflowContentOwner>(ContentOwner))
54         Записывает в EditorContent значение EditorContentOwner->BuildDataflowContent()
55         Если (EditorContent)
57           Если (EditorContent->IsSaved())
60             Вызывает FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser")
61             Вызывает FAssetRegistryModule::AssetCreated(EditorContent)
68           Записывает в DataflowAsset значение EditorContent->GetDataflowAsset()
69           Если (DataflowAsset && DataflowAsset->IsAsset())
71             Вызывает RequiredObjects.Add(DataflowAsset)
77   Если (EditorContent && InPreviewClass)
79     Вызывает EditorContent->SetPreviewClass(InPreviewClass)
81   Вызывает RequiredObjects.Add(EditorContent)
84   Вызывает UpdateEditorContent()
87   Вызывает UpdateTerminalContents(UE::Dataflow::FTimestamp::Invalid)
91   Вызывает UBaseCharacterFXEditor::Initialize(RequiredObjects)
```

<a id="sym-131122"></a>

## UDataflowEditor::UpdateEditorContent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditor.cpp, строка 95 · function

```
void UDataflowEditor::UpdateEditorContent()
```

AST · строки 95–101

```
97 Если (EditorContent && EditorContent->GetDataflowAsset())
99   Записывает в EditorContent->GetDataflowAsset()->Schema значение UDataflowSchema::StaticClass()
```

<a id="sym-131123"></a>

## UDataflowEditor::RemoveTerminalContents

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditor.cpp, строка 103 · function

```
void UDataflowEditor::RemoveTerminalContents(const TSharedPtr<UE::Dataflow::FGraph> & DataflowGraph,ValidTerminalsType & ValidTerminals)
```

AST · строки 103–125

```
105 Цикл — for(int32 ContentIndex = TerminalContents.Num()-1; ContentIndex >= 0; --ContentIndex)
107   Если (TSharedPtr<FDataflowNode> TerminalNode = DataflowGraph->FindFilteredNode(FDataflowTerminalNode::StaticType(), FName(TerminalContents[ContentIndex]->GetDataflowTerminal())))
110     Если (Cast<IDataflowContentOwner>(TerminalNode->AsType<FDataflowTerminalNode>()->GetTerminalAsset()))
112       Вызывает ValidTerminals.Add(TerminalNode, TerminalContents[ContentIndex])
114     Иначе
116       Вызывает TerminalContents.RemoveAt(ContentIndex)
119   Иначе
122     Вызывает TerminalContents.RemoveAt(ContentIndex)
```

<a id="sym-131124"></a>

## UDataflowEditor::AddTerminalContents

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditor.cpp, строка 127 · function

```
void UDataflowEditor::AddTerminalContents(const TSharedPtr<UE::Dataflow::FGraph> & DataflowGraph,ValidTerminalsType & ValidTerminals)
```

AST · строки 127–152

```
129 Перебор — for(const TSharedPtr<FDataflowNode>& DataflowNode : DataflowGraph->GetFilteredNodes(FDataflowTerminalNode::StaticType()))
131   Если (const FDataflowTerminalNode* TerminalNode = DataflowNode->AsType<FDataflowTerminalNode>())
133     Если (IDataflowContentOwner* TerminalOwner = Cast<IDataflowContentOwner>(TerminalNode->GetTerminalAsset()))
135       Объявляет — const TObjectPtr<UDataflowBaseContent>* TerminalContent = ValidTerminals.Find(DataflowNode);
136       Если (!TerminalContent)
138         Вызывает TerminalContents.Add(TerminalOwner->BuildDataflowContent())
139         Записывает в TerminalContent значение &TerminalContents.Last()
140         Вызывает (*TerminalContent)->SetDataflowTerminal(TerminalNode->GetName().ToString())
141         Вызывает (*TerminalContent)->SetDataflowContext(EditorContent->GetDataflowContext())
143         Вызывает (*TerminalContent)->SetLastModifiedTimestamp(EditorContent->GetLastModifiedTimestamp())
145       Если (TerminalNode->GetTerminalAsset() != (*TerminalContent)->GetTerminalAsset())
147         Вызывает (*TerminalContent)->SetTerminalAsset(TerminalNode->GetTerminalAsset())
```

<a id="sym-131125"></a>

## UDataflowEditor::UpdateTerminalContents

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditor.cpp, строка 154 · function

```
void UDataflowEditor::UpdateTerminalContents(const UE::Dataflow::FTimestamp TimeStamp)
```

AST · строки 154–170

```
157 Если (EditorContent && !EditorContent->GetTerminalAsset() && EditorContent->GetDataflowAsset())
159   Если (const TSharedPtr<UE::Dataflow::FGraph> DataflowGraph = EditorContent->GetDataflowAsset()->GetDataflow())
161     Объявляет — ValidTerminalsType ValidTerminals;
164     Вызывает RemoveTerminalContents(DataflowGraph, ValidTerminals)
167     Вызывает AddTerminalContents(DataflowGraph, ValidTerminals)
```

<a id="sym-131126"></a>

## UDataflowEditorBlueprintLibrary::AddDataflowNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorBlueprintLibrary.cpp, строка 14 · function

```
FName UDataflowEditorBlueprintLibrary::AddDataflowNode(UDataflow * Dataflow,FName NodeTypeName,FName BaseName,FVector2D Location)
```

AST · строки 14–26

```
16 Объявляет — FName NewNodeName;
17 Если (Dataflow)
19   Объявляет — UDataflowEdNode* NewNode = UE::Dataflow::FEditAssetUtils::AddNewNode(Dataflow, Location, BaseName, NodeTypeName, /*FromPin*/ nullptr);
20   Если (NewNode)
22     Записывает в NewNodeName значение NewNode->GetFName()
25 Возвращает NewNodeName
```

<a id="sym-131127"></a>

## UDataflowEditorBlueprintLibrary::ConnectDataflowNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorBlueprintLibrary.cpp, строка 28 · function

```
bool UDataflowEditorBlueprintLibrary::ConnectDataflowNodes(UDataflow * Dataflow,FName FromNodeName,FName OutputName,FName ToNodeName,FName InputName)
```

AST · строки 28–55

```
30 Объявляет — bool bSuccess = false;
31 Если (Dataflow)
33   Если (TSharedPtr<UE::Dataflow::FGraph> Graph = Dataflow->GetDataflow())
35     Объявляет — TSharedPtr<FDataflowNode> FromNode = Graph->FindBaseNode(FromNodeName);
36     Объявляет — TSharedPtr<FDataflowNode> ToNode = Graph->FindBaseNode(ToNodeName);
37     Если (FromNode && ToNode)
39       Объявляет — FDataflowOutput* Output = FromNode->FindOutput(OutputName);
40       Объявляет — FDataflowInput* Input = ToNode->FindInput(InputName);
41       Если (Output && Input)
43         Вызывает Dataflow->Modify()
44         Если (Graph->Connect(*Output, *Input))
46           Вызывает Dataflow->RefreshEdNodeByGuid(FromNode->GetGuid())
47           Вызывает Dataflow->RefreshEdNodeByGuid(ToNode->GetGuid())
48           Записывает в bSuccess значение true
54 Возвращает bSuccess
```

<a id="sym-131128"></a>

## UDataflowEditorBlueprintLibrary::AddDataflowFromClipboardContent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorBlueprintLibrary.cpp, строка 57 · function

```
bool UDataflowEditorBlueprintLibrary::AddDataflowFromClipboardContent(UDataflow * Dataflow,const FString & ClipboardContent,FVector2D Location)
```

AST · строки 57–68

```
59 Объявляет — bool bSuccess = false;
60 Если (Dataflow)
62   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardContent)
63   Объявляет — TArray<UEdGraphNode*> PastedNodes;
64   Вызывает UE::Dataflow::FEditAssetUtils::PasteNodesFromClipboard(Dataflow, Location, PastedNodes)
65   Записывает в bSuccess значение (PastedNodes.Num() > 0)
67 Возвращает bSuccess
```

<a id="sym-131129"></a>

## UDataflowEditorBlueprintLibrary::SetDataflowNodeProperty

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorBlueprintLibrary.cpp, строка 70 · function

```
bool UDataflowEditorBlueprintLibrary::SetDataflowNodeProperty(UDataflow * Dataflow,FName NodeName,FName PropertyName,FString Propertyvalue)
```

AST · строки 70–88

```
72 Объявляет — bool bSuccess = false;
73 Если (Dataflow)
75   Если (TSharedPtr<UE::Dataflow::FGraph> Graph = Dataflow->GetDataflow())
77     Если (TSharedPtr<FDataflowNode> Node = Graph->FindBaseNode(NodeName))
79       Если (const FProperty* Property = Node->TypedScriptStruct()->FindPropertyByName(PropertyName))
81         Объявляет — TUniquePtr<FStructOnScope> StructOnScope(Node->NewStructOnScope());
82         Записывает в bSuccess значение FBlueprintEditorUtils::PropertyValueFromString(Property, Propertyvalue, StructOnScope->GetStructMemory())
87 Возвращает bSuccess
```

<a id="sym-131130"></a>

## UDataflowEditorBlueprintLibrary::AddDataflowNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorBlueprintLibrary.h, строка 20 · prototype

```
FName UDataflowEditorBlueprintLibrary::AddDataflowNode(UDataflow * Dataflow,FName NodeTypeName,FName BaseName,FVector2D Location)
```

[Разбор связанной реализации](symbols-0132.md#sym-131126)

Комментарий исходника

```
Add a specific node , return the node name
```

<a id="sym-131131"></a>

## UDataflowEditorBlueprintLibrary::ConnectDataflowNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorBlueprintLibrary.h, строка 26 · prototype

```
bool UDataflowEditorBlueprintLibrary::ConnectDataflowNodes(UDataflow * Dataflow,FName FromNodeName,FName OutputName,FName ToNodeName,FName InputName)
```

[Разбор связанной реализации](symbols-0132.md#sym-131127)

Комментарий исходника

```
Connect the output oif a node to the input of another
```

<a id="sym-131132"></a>

## UDataflowEditorBlueprintLibrary::AddDataflowFromClipboardContent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorBlueprintLibrary.h, строка 29 · prototype

```
bool UDataflowEditorBlueprintLibrary::AddDataflowFromClipboardContent(UDataflow * Dataflow,const FString & ClipboardContent,FVector2D Location)
```

[Разбор связанной реализации](symbols-0132.md#sym-131128)

<a id="sym-131133"></a>

## UDataflowEditorBlueprintLibrary::SetDataflowNodeProperty

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorBlueprintLibrary.h, строка 32 · prototype

```
bool UDataflowEditorBlueprintLibrary::SetDataflowNodeProperty(UDataflow * Dataflow,FName NodeName,FName PropertyName,FString Propertyvalue)
```

[Разбор связанной реализации](symbols-0132.md#sym-131129)

<a id="sym-131134"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCollectionComponent.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDataflowEditorCollectionComponentInternal,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-131135"></a>

## UDataflowEditorCollectionComponent::UDataflowEditorCollectionComponent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCollectionComponent.cpp, строка 10 · function

```
UDataflowEditorCollectionComponent::UDataflowEditorCollectionComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-131136"></a>

## FDataflowEditorCommandsImpl::FDataflowEditorCommandsImpl

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 40 · function

```
FDataflowEditorCommandsImpl::FDataflowEditorCommandsImpl()
```

AST · строки 40–46

```
41 Инициализирует — : TBaseCharacterFXEditorCommands<FDataflowEditorCommandsImpl>("DataflowEditor", LOCTEXT("ContextDescription", "Dataflow Editor"), NAME_None, FDataflowEditorStyle::Get().GetStyleSetName())
45 Пустое тело функции.
```

<a id="sym-131137"></a>

## FDataflowEditorCommandsImpl::RegisterCommands

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 48 · function

```
void FDataflowEditorCommandsImpl::RegisterCommands()
```

AST · строки 48–135

```
50 Вызывает TBaseCharacterFXEditorCommands::RegisterCommands()
52 Вызывает UI_COMMAND(EvaluateNode, "Evaluate", "Trigger an evaluation of the selected node.", EUserInterfaceActionType::Button, FInputChord())
53 Вызывает UI_COMMAND(EvaluateGraph, "Evaluate Dataflow Graph", "Trigger an evaluation of the Dataflow graph terminal nodes.", EUserInterfaceActionType::Button, FInputChord(EKeys::F5))
54 Вызывает UI_COMMAND(ToggleSimulation, "Simulate Dataflow Scene", "Toggle the simulation of the registered components in the simulation scene.", EUserInterfaceActionType::RadioButton, FInputChord(EKeys::S, EModifierKey::Alt))
55 Вызывает UI_COMMAND(StartSimulation, "Start Dataflow Simulation", "Start the simulation of the asset", EUserInterfaceActionType::Button, FInputChord())
56 Вызывает UI_COMMAND(StopSimulation, "Stop Dataflow Simulation", "Stop the simulation of the asset.", EUserInterfaceActionType::Button, FInputChord())
57 Вызывает UI_COMMAND(PauseSimulation, "Pause Dataflow Simulation", "Pause the simulation of the asset.", EUserInterfaceActionType::Button, FInputChord())
58 Вызывает UI_COMMAND(StepSimulation, "Step Dataflow Simulation", "Advance the simulation of the asset by one frame.", EUserInterfaceActionType::Button, FInputChord())
59 Вызывает UI_COMMAND(ResetSimulation, "Reset Dataflow Simulation", "Reset the simulation of the asset.", EUserInterfaceActionType::Button, FInputChord())
60 Вызывает UI_COMMAND(EvaluateGraphAutomatic, "Automatic Graph Evaluation", "Set the evaluation mode of the Dataflow graph to Automatic.", EUserInterfaceActionType::RadioButton, FInputChord())
61 Вызывает UI_COMMAND(EvaluateGraphManual, "Manual Graph Evaluation", "Set the evaluation mode of the Dataflow graph to Manual.", EUserInterfaceActionType::RadioButton, FInputChord())
62 Вызывает UI_COMMAND(ClearGraphCache, "Force Graph Re-evaluation", "Force the entire Dataflow graph to re-evaluate by deleting the evaluation cache and re-evaluating the terminal nodes.", EUserInterfaceActionType::Button, FInputChord())
63 Вызывает UI_COMMAND(TogglePerfData, "Performance Data", "Toggle the evaluation performance data for each node.", EUserInterfaceActionType::ToggleButton, FInputChord())
64 Вызывает UI_COMMAND(ToggleAsyncEvaluation, "Asynchronous Evaluation (Experimental)", "Toggle asynchronous evaluation of the Dataflow graph (This is an experimental feature).", EUserInterfaceActionType::ToggleButton, FInputChord())
65 Вызывает UI_COMMAND(FreezeNodes, "FreezeNodes", "Freeze the evaluation of the selected nodes.", EUserInterfaceActionType::Button, FInputChord())
66 Вызывает UI_COMMAND(UnfreezeNodes, "UnfreezeNodes", "Unfreeze the evaluation of the selected nodes.", EUserInterfaceActionType::Button, FInputChord())
67 Вызывает UI_COMMAND(CreateComment, "CreateComment", "Create a Comment node.", EUserInterfaceActionType::None, FInputChord())
68 Вызывает UI_COMMAND(ToggleEnabledState, "ToggleEnabledState", "Toggle node between Enabled/Disabled state.", EUserInterfaceActionType::Button, FInputChord())
69 Вызывает UI_COMMAND(ToggleObjectSelection, "ToggleObjectSelection", "Enable object selection in editor.", EUserInterfaceActionType::ToggleButton, FInputChord())
70 Вызывает UI_COMMAND(ToggleFaceSelection, "ToggleFaceSelection", "Enable face selection in editor.", EUserInterfaceActionType::ToggleButton, FInputChord())
71 Вызывает UI_COMMAND(ToggleVertexSelection, "ToggleVertexSelection", "Enable vertex selection in editor.", EUserInterfaceActionType::ToggleButton, FInputChord())
72 Вызывает UI_COMMAND(AddOptionPin, "AddOptionPin", "Add an option pin to the selected nodes.", EUserInterfaceActionType::Button, FInputChord())
73 Вызывает UI_COMMAND(RemoveOptionPin, "RemoveOptionPin", "Remove the last option pin from the selected nodes.", EUserInterfaceActionType::Button, FInputChord())
74 Вызывает UI_COMMAND(ZoomToFitGraph, "ZoomToFitGraph", "Fit the Dataflow graph in the graph editor viewport.", EUserInterfaceActionType::None, FInputChord(EKeys::F))
76 Вызывает UI_COMMAND(AddWeightMapNode, "Add Weight Map", "Paint weight maps on the mesh", EUserInterfaceActionType::Button, FInputChord())
77 Вызывает UI_COMMAND(AddNewVariable, "Variable", "Adds a new variable to this Dataflow graph.", EUserInterfaceActionType::Button, FInputChord())
78 Вызывает UI_COMMAND(AddNewSubGraph, "SubGraph", "Adds a new subgraph to this Dataflow graph.", EUserInterfaceActionType::Button, FInputChord())
79 Вызывает UI_COMMAND(ConvertToBasicSubGraph, "Convert to Basic Subgraph", "Convert the subgraph to a basic one (no loop).", EUserInterfaceActionType::Button, FInputChord())
80 Вызывает UI_COMMAND(ConvertToForEachSubGraph, "Convert to For Each Subgraph", "Convert the subgraph to be able to iterate through an array.", EUserInterfaceActionType::Button, FInputChord())
81 Вызывает UI_COMMAND(CollapseToSubGraph, "Collapse to Sub-graph", "Collapse the selection into a subgraph", EUserInterfaceActionType::Button, FInputChord())
83 Вызывает UI_COMMAND(ConvertToEmbeddedDataflow, "Embed Dataflow", "Embed the Dataflow graph in the current asset", EUserInterfaceActionType::Button, FInputChord())
84 Вызывает UI_COMMAND(ConvertToExternalDataflow, "Extract and Reference Dataflow...", "Convert this Dataflow graph to be an external Dataflow asset that can be shared by other asset and assign it to this asset", EUserInterfaceActionType::Button, FInputChord())
85 Вызывает UI_COMMAND(ToggleDataflowEditingLock, "Lock/Unlock Editing", "Toggle editing for the current Dataflow graph.", EUserInterfaceActionType::ToggleButton, FInputChord())
87 Перебор — for (const TPair<FName, TUniquePtr<UE::Dataflow::IDataflowConstructionViewMode>>& NameAndMode : UE::Dataflow::FRenderingViewModeFactory::GetInstance().GetViewModes())
89   Объявляет — TSharedPtr< FUICommandInfo > SetViewModeCommand;
91   Объявляет — const UE::Dataflow::IDataflowConstructionViewMode* const ViewMode = NameAndMode.Value.Get();
92   Вызывает checkf(ViewMode, TEXT("Registered mode in FRenderingViewModeFactory has no associated IDataflowConstructionViewMode object. Registered name: %s"), *NameAndMode.Key.ToString())
94   Вызывает FUICommandInfo::MakeCommandInfo( this->AsShared(), SetViewModeCommand, ViewMode->GetName(), ViewMode->GetButtonText(), ViewMode->GetTooltipText(), FSlateIcon(), EUserInterfaceActionType::RadioButton, FInputChord() )
104   Вызывает SetConstructionViewModeCommands.Add(ViewMode->GetName(), SetViewModeCommand)
107 Объявляет — UE::Dataflow::FDataflowToolRegistry& ToolRegistry = UE::Dataflow::FDataflowToolRegistry::Get();
108 Объявляет — const TArray<FName> NodeNames = ToolRegistry.GetNodeNames();
109 Перебор — for (const FName& NodeName : NodeNames)
111   Вызывает FUICommandInfo::MakeCommandInfo( this->AsShared(), ToolRegistry.GetToolCommandForNode(NodeName), FName(NodeName.ToString() + "_Tool"), ToolRegistry.GetAddNodeButtonText(NodeName), // TODO: Replace placeholder names FText::Format(LOCTEXT("LaunchDataflowToolTooltip", "Launch a \"{0}\" Dataflow tool"), FText::FromString(NodeName.ToString())), ToolRegistry.GetAddNodeButtonIcon(NodeName), EUserInterfaceActionType::RadioButton, FInputChord() )
122   Вызывает FUICommandInfo::MakeCommandInfo( this->AsShared(), ToolRegistry.GetAddNodeCommandForNode(NodeName), FName("Add_" + NodeName.ToString()), ToolRegistry.GetAddNodeButtonText(NodeName), FText::Format(LOCTEXT("AddDataflowNodeTooltip", "Add a \"{0}\" node to the Dataflow graph"), FText::FromString(NodeName.ToString())), ToolRegistry.GetAddNodeButtonIcon(NodeName), EUserInterfaceActionType::Button, FInputChord() )
```

<a id="sym-131138"></a>

## FDataflowEditorCommandsImpl::UpdateToolCommandBinding

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 138 · function

```
void FDataflowEditorCommandsImpl::UpdateToolCommandBinding(UInteractiveTool * Tool,TSharedPtr<FUICommandList> UICommandList,bool bUnbind)
```

AST · строки 138–149

```
140 Объявляет — UE::Dataflow::FDataflowToolRegistry& ToolRegistry = UE::Dataflow::FDataflowToolRegistry::Get();
141 Если (bUnbind)
143   Вызывает ToolRegistry.UnbindActiveCommands(UICommandList)
145 Иначе
147   Вызывает ToolRegistry.BindCommandsForCurrentTool(UICommandList, Tool)
```

<a id="sym-131139"></a>

## FDataflowEditorCommands::Get

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 151 · function

```
const FDataflowEditorCommandsImpl & FDataflowEditorCommands::Get()
```

Возвращает результат FDataflowEditorCommandsImpl::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 151–154

```
153 Возвращает FDataflowEditorCommandsImpl::Get()
```

<a id="sym-131140"></a>

## FDataflowEditorCommands::Register

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 156 · function

```
void FDataflowEditorCommands::Register()
```

Возвращает результат FDataflowEditorCommandsImpl::Register без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает FDataflowEditorCommandsImpl::Register()
```

<a id="sym-131141"></a>

## FDataflowEditorCommands::Unregister

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 161 · function

```
void FDataflowEditorCommands::Unregister()
```

Возвращает результат FDataflowEditorCommandsImpl::Unregister без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает FDataflowEditorCommandsImpl::Unregister()
```

<a id="sym-131142"></a>

## FDataflowEditorCommands::IsRegistered

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 166 · function

```
bool FDataflowEditorCommands::IsRegistered()
```

Возвращает результат FDataflowEditorCommandsImpl::IsRegistered без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает FDataflowEditorCommandsImpl::IsRegistered()
```

<a id="sym-131143"></a>

## FDataflowEditorCommands::EvaluateNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 172 · function

```
const FDataflowNode * FDataflowEditorCommands::EvaluateNode(UE::Dataflow::FContext & Context,UE::Dataflow::FTimestamp & InOutLastNodeTimestamp,const UDataflow * Dataflow,const FDataflowNode * Node,const FDataflowOutput * Output,const FString & NodeName,UObject * Asset)
```

AST · строки 172–214

```
175 Вызывает UE_LOGF(LogChaosDataflow, VeryVerbose, "FDataflowEditorCommands::EvaluateNode(): Node [%ls], NodeName [%ls] Output [%ls]", Node ? *Node->GetName().ToString() : TEXT("nullptr"), *NodeName, Output ? *Output->GetName().ToString() : TEXT("nullptr"))
177 Если (!Node && Dataflow)
179   Если (const TSharedPtr<const UE::Dataflow::FGraph> Graph = Dataflow->GetDataflow())
181     Записывает в Node значение Graph->FindBaseNode(FName(NodeName)).Get()
184 Если (Node && InOutLastNodeTimestamp < Node->GetTimestamp())
190   Объявляет — TWeakPtr<const FDataflowNode> WeakNode{ Node->AsWeak() };
191   Объявляет — TWeakObjectPtr<UObject> WeakAsset{ Asset };
192   Объявляет — auto OnPostEvaluation = [WeakNode, WeakAsset](UE::Dataflow::FContext& Context) { if (TSharedPtr<const FDataflowNode> Node = WeakNode.Pin()) { if (const FDataflowTerminalNode* const TerminalNode = Node->AsType<const FDataflowTerminalNode>()) { if (TerminalNode->IsActive()) { TStrongObjectPtr<UObject> Asset = WeakAsset.Pin(); UE_LOGF(LogChaosDataflow, Verbose, "FDataflowTerminalNode::SetAssetValue(): TerminalNode [%ls], Asset [%ls]", *TerminalNode->GetName().ToString(), Asset? *Asset->GetName(): TEXT("<none>")); TerminalNode->SetAssetValue(Asset.Get(), Context); } } } };
209   Вызывает Context.Evaluate(Node, Output, OnPostEvaluation)
211   Записывает в InOutLastNodeTimestamp значение Node->GetTimestamp()
213 Возвращает Node
```

<a id="sym-131144"></a>

## FDataflowEditorCommands::EvaluateNode::__anona35d12a60102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 194 · function

```
FDataflowEditorCommands::EvaluateNode::__anona35d12a60102(UE::Dataflow::FContext& Context)
```

Лямбда AST · строки 194–207

```
193 Захват лямбды — [WeakNode, WeakAsset]
195 Если (TSharedPtr<const FDataflowNode> Node = WeakNode.Pin())
197   Если (const FDataflowTerminalNode* const TerminalNode = Node->AsType<const FDataflowTerminalNode>())
199     Если (TerminalNode->IsActive())
201       Объявляет — TStrongObjectPtr<UObject> Asset = WeakAsset.Pin();
202       Вызывает UE_LOGF(LogChaosDataflow, Verbose, "FDataflowTerminalNode::SetAssetValue(): TerminalNode [%ls], Asset [%ls]", *TerminalNode->GetName().ToString(), Asset? *Asset->GetName(): TEXT("<none>"))
203       Вызывает TerminalNode->SetAssetValue(Asset.Get(), Context)
```

<a id="sym-131145"></a>

## FDataflowEditorCommands::EvaluateNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 216 · function

```
void FDataflowEditorCommands::EvaluateNode(UE::Dataflow::FContext & Context,const FDataflowNode & Node,const FDataflowOutput * Output,UObject * Asset,UE::Dataflow::FTimestamp & InOutLastNodeTimestamp,UE::Dataflow::FOnPostEvaluationFunction OnEvaluationCompleted)
```

AST · строки 216–262

```
218 Вызывает UE_LOGF(LogChaosDataflow, VeryVerbose, "FDataflowEditorCommands::EvaluateNode() : Node [%ls], Output [%ls]", *Node.GetName().ToString(), Output ? *Output->GetName().ToString() : TEXT("nullptr"))
220 Если (InOutLastNodeTimestamp < Node.GetTimestamp())
226   Объявляет — TWeakPtr<const FDataflowNode> WeakNode{ Node.AsWeak() };
227   Объявляет — TWeakObjectPtr<UObject> WeakAsset{ Asset };
228   Объявляет — auto OnPostEvaluation = [WeakNode, WeakAsset, OnEvaluationCompleted](UE::Dataflow::FContext& Context) { if (TSharedPtr<const FDataflowNode> Node = WeakNode.Pin()) { if (const FDataflowTerminalNode* const TerminalNode = Node->AsType<const FDataflowTerminalNode>()) { if (TerminalNode->IsActive()) { TStrongObjectPtr<UObject> Asset = WeakAsset.Pin(); UE_LOGF(LogChaosDataflow, Verbose, "FDataflowTerminalNode::SetAssetValue(): TerminalNode [%ls], Asset [%ls]", *TerminalNode->GetName().ToString(), Asset ? *Asset->GetName() : TEXT("<none>")); TerminalNode->SetAssetValue(Asset.Get(), Context); } } } OnEvaluationCompleted(Context); };
246   Если (Output)
248     Вызывает Context.Evaluate(&Node, Output, OnPostEvaluation)
250   Иначе
252     Вызывает Node.EvaluateNode(Context)
253     Вызывает OnPostEvaluation(Context)
256   Записывает в InOutLastNodeTimestamp значение Node.GetTimestamp()
258 Иначе
260   Вызывает OnEvaluationCompleted(Context)
```

<a id="sym-131146"></a>

## FDataflowEditorCommands::EvaluateNode::__anona35d12a60202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 230 · function

```
FDataflowEditorCommands::EvaluateNode::__anona35d12a60202(UE::Dataflow::FContext& Context)
```

Лямбда AST · строки 230–244

```
229 Захват лямбды — [WeakNode, WeakAsset, OnEvaluationCompleted]
231 Если (TSharedPtr<const FDataflowNode> Node = WeakNode.Pin())
233   Если (const FDataflowTerminalNode* const TerminalNode = Node->AsType<const FDataflowTerminalNode>())
235     Если (TerminalNode->IsActive())
237       Объявляет — TStrongObjectPtr<UObject> Asset = WeakAsset.Pin();
238       Вызывает UE_LOGF(LogChaosDataflow, Verbose, "FDataflowTerminalNode::SetAssetValue(): TerminalNode [%ls], Asset [%ls]", *TerminalNode->GetName().ToString(), Asset ? *Asset->GetName() : TEXT("<none>"))
239       Вызывает TerminalNode->SetAssetValue(Asset.Get(), Context)
243 Вызывает OnEvaluationCompleted(Context)
```

<a id="sym-131147"></a>

## FDataflowEditorCommands::OnNodeVerifyTitleCommit

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 264 · function

```
bool FDataflowEditorCommands::OnNodeVerifyTitleCommit(const FText & NewText,UEdGraphNode * GraphNode,FText & OutErrorMessage)
```

AST · строки 264–308

```
266 Объявляет — const FString NewString = NewText.ToString();
267 Объявляет — const int32 NewStringLen = NewString.Len();
268 Если (NewStringLen >= NAME_SIZE)
270   Записывает в OutErrorMessage значение FText::FromString(FString::Printf(TEXT("Name length is %d characters which exceeds the maximum allowed of %d characters"), NewStringLen, NAME_SIZE - 1))
271   Возвращает false
273 Если (GraphNode)
276   Если (GraphNode->IsA<UEdGraphNode_Comment>())
278     Возвращает true
282   Объявляет — const FName NewNodeName(NewString);
285   Объявляет — bool bIsUniqueSubObjectName = false;
286   Если (UDataflow* DataflowAsset = UDataflow::GetDataflowAssetFromEdGraph(GraphNode->GetGraph()))
288     Записывает в bIsUniqueSubObjectName значение UE::Dataflow::FEditAssetUtils::IsUniqueDataflowSubObjectName(DataflowAsset, NewNodeName)
292   Если (bIsUniqueSubObjectName)
294     Если (UDataflowEdNode* DataflowNode = Cast<UDataflowEdNode>(GraphNode))
296       Если (TSharedPtr<UE::Dataflow::FGraph> Graph = DataflowNode->GetDataflowGraph())
298         Если (Graph->FindBaseNode(FName(NewString)).Get() == nullptr)
300           Возвращает true
306 Записывает в OutErrorMessage значение FText::FromString(FString::Printf(TEXT("Non-unique name for graph node (%s)"), *NewString))
307 Возвращает false
```

<a id="sym-131148"></a>

## FDataflowEditorCommands::OnNodeTitleCommitted

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 311 · function

```
void FDataflowEditorCommands::OnNodeTitleCommitted(const FText & InNewText,ETextCommit::Type InCommitType,UEdGraphNode * GraphNode)
```

AST · строки 311–336

```
313 Если (InCommitType == ETextCommit::OnCleared)
315   Завершает вызов без значения
318 Если (GraphNode)
320   Если (UDataflowEdNode* DataflowNode = Cast<UDataflowEdNode>(GraphNode))
322     Если (TSharedPtr<UE::Dataflow::FGraph> Graph = DataflowNode->GetDataflowGraph())
324       Если (TSharedPtr<FDataflowNode> Node = Graph->FindBaseNode(DataflowNode->GetDataflowNodeGuid()))
326         Вызывает GraphNode->Rename(*InNewText.ToString())
327         Вызывает Node->SetName(FName(InNewText.ToString()))
331   Иначе
331     Если (UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(GraphNode))
333       Записывает в GraphNode->NodeComment значение InNewText.ToString()
```

<a id="sym-131149"></a>

## FDataflowEditorCommands::OnNotifyPropertyPreChange

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 338 · function

```
void FDataflowEditorCommands::OnNotifyPropertyPreChange(TSharedPtr<IStructureDetailsView> PropertiesEditor,UDataflow * Graph,class FEditPropertyChain * PropertyAboutToChange)
```

AST · строки 338–383

```
341 Если (PropertiesEditor && Graph)
343   Вызывает Graph->Modify()
345   Если (TSharedPtr<const IStructureDataProvider> StructProvider = PropertiesEditor->GetStructureProvider())
347     Объявляет — const UStruct* const BaseStruct = StructProvider->GetBaseStructure();
348     Если (BaseStruct && BaseStruct->IsChildOf(FDataflowNode::StaticStruct()))
350       Объявляет — TArray<TSharedPtr<FStructOnScope>> StructData;
351       Вызывает StructProvider->GetInstances(StructData, FDataflowNode::StaticStruct())
352       Перебор — for (const TSharedPtr<FStructOnScope>& StructOnScope : StructData)
354         Если (StructOnScope.IsValid() && StructOnScope->IsValid())
356           Объявляет — const FDataflowNode* const Node = reinterpret_cast<FDataflowNode*>(StructOnScope->GetStructMemory());
357           Вызывает check(Node)
358           Если (const TObjectPtr<UDataflowEdNode> EdNode = Graph->FindEdNodeByDataflowNodeGuid(Node->GetGuid()))
360             Вызывает EdNode->Modify()
365     Иначе
365       Если (BaseStruct && BaseStruct->IsChildOf(UEdGraphNode_Comment::StaticClass()))
368         Объявляет — TArray<TSharedPtr<FStructOnScope>> StructData;
369         Вызывает StructProvider->GetInstances(StructData, UEdGraphNode_Comment::StaticClass())
370         Перебор — for (const TSharedPtr<FStructOnScope>& StructOnScope : StructData)
372           Если (StructOnScope.IsValid() && StructOnScope->IsValid())
374             Если (UEdGraphNode_Comment* const CommentNode = reinterpret_cast<UEdGraphNode_Comment*>(StructOnScope->GetStructMemory()))
376               Вызывает CommentNode->Modify()
```

<a id="sym-131150"></a>

## FDataflowEditorCommands::OnAssetPropertyValueChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 386 · function

```
void FDataflowEditorCommands::OnAssetPropertyValueChanged(TObjectPtr<UDataflowBaseContent> Content,const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 386–417

```
388 Если (Content)
390   Объявляет — const TObjectPtr<UDataflow>& DataflowAsset = Content->GetDataflowAsset();
391   Если (DataflowAsset)
393     Если (InPropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet || InPropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayRemove || InPropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayClear)
397       Если (InPropertyChangedEvent.GetPropertyName() == FName("Overrides_Key") || InPropertyChangedEvent.GetPropertyName() == FName("Overrides"))
400         Если (ensureMsgf(DataflowAsset != nullptr, TEXT("Warning : Failed to find valid graph.")))
402           Перебор — for (const TSharedPtr<FDataflowNode>& DataflowNode : DataflowAsset->Dataflow->GetNodes())
404             Если (DataflowNode->IsA(FDataflowOverrideNode::StaticType()))
409               Вызывает DataflowNode->Invalidate()
```

<a id="sym-131151"></a>

## FDataflowEditorCommands::OnPropertyValueChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 419 · function

```
void FDataflowEditorCommands::OnPropertyValueChanged(UDataflow * OutDataflow,TSharedPtr<UE::Dataflow::FEngineContext> & Context,UE::Dataflow::FTimestamp & OutLastNodeTimestamp,const FPropertyChangedEvent & InPropertyChangedEvent,const TSet<TObjectPtr<UDataflowEdNode>> & SelectedNodes)
```

AST · строки 419–461

```
421 Если (InPropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
423   Если (ensure(OutDataflow && InPropertyChangedEvent.Property && InPropertyChangedEvent.Property->GetOwnerUObject()))
425     Перебор — for (UDataflowEdNode* const SelectedNode : SelectedNodes)
427       Если (TSharedPtr<FDataflowNode> DataflowNode = SelectedNode->GetDataflowNode())
429         Объявляет — const FName PropertyName = InPropertyChangedEvent.GetPropertyName();
432         Если (PropertyName == FDataflowNode::GetActivePropertyName())
435           Объявляет — constexpr bool bCheckIsActiveFlagOnly = true;
436           Если (DataflowNode->IsActive(bCheckIsActiveFlagOnly) != SelectedNode->IsNodeEnabled())
438             Вызывает SelectedNode->SetEnabledState(DataflowNode->IsActive(bCheckIsActiveFlagOnly) ? ENodeEnabledState::Enabled : ENodeEnabledState::Disabled)
441         Иначе
444           Вызывает SelectedNode->UpdatePinsDefaultValuesFromNode()
447         Если (DataflowNode->ShouldInvalidateOnPropertyChanged(InPropertyChangedEvent))
450           Вызывает DataflowNode->Invalidate()
451           Записывает в OutLastNodeTimestamp значение UE::Dataflow::FTimestamp::Invalid
453         Если (Context.IsValid())
455           Вызывает DataflowNode->OnPropertyChanged(*Context, InPropertyChangedEvent)
```

<a id="sym-131152"></a>

## FDataflowEditorCommands::OnCommentPropertyValueChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 463 · function

```
void FDataflowEditorCommands::OnCommentPropertyValueChanged(const FPropertyChangedEvent & InPropertyChangedEvent,const TSet<TObjectPtr<UEdGraphNode_Comment>> & SelectedComments)
```

AST · строки 463–476

```
465 Если (InPropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
467   Перебор — for (UEdGraphNode_Comment* const SelectedComment : SelectedComments)
469     Если (SelectedComment)
471       Объявляет — FPropertyChangedEvent NonConstEvent = InPropertyChangedEvent;
472       Вызывает SelectedComment->PostEditChangeProperty(NonConstEvent)
```

<a id="sym-131153"></a>

## FDataflowEditorCommands::FreezeNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 478 · function

```
void FDataflowEditorCommands::FreezeNodes(UE::Dataflow::FContext & Context,const FGraphPanelSelectionSet & SelectedNodes)
```

AST · строки 478–493

```
480 Перебор — for (UObject* const SelectedNode : SelectedNodes)
482   Если (UDataflowEdNode* const Node = Cast<UDataflowEdNode>(SelectedNode))
484     Если (const TSharedPtr<FDataflowNode> DataflowNode = Node->GetDataflowNode())
486       Если (!DataflowNode->IsFrozen())
488         Вызывает DataflowNode->Freeze(Context)
```

<a id="sym-131154"></a>

## FDataflowEditorCommands::UnfreezeNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 495 · function

```
void FDataflowEditorCommands::UnfreezeNodes(UE::Dataflow::FContext & Context,const FGraphPanelSelectionSet & SelectedNodes)
```

AST · строки 495–510

```
497 Перебор — for (UObject* const SelectedNode : SelectedNodes)
499   Если (UDataflowEdNode* const Node = Cast<UDataflowEdNode>(SelectedNode))
501     Если (const TSharedPtr<FDataflowNode> DataflowNode = Node->GetDataflowNode())
503       Если (DataflowNode->IsFrozen())
505         Вызывает DataflowNode->Unfreeze(Context)
```

<a id="sym-131155"></a>

## FDataflowEditorCommands::DeleteNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 512 · function

```
void FDataflowEditorCommands::DeleteNodes(UEdGraph * EdGraph,const FGraphPanelSelectionSet & SelectedNodes)
```

AST · строки 512–524

```
514 Объявляет — TArray<UEdGraphNode*> NodesToDelete;
515 Вызывает NodesToDelete.Reserve(SelectedNodes.Num())
516 Перебор — for (UObject* Node : SelectedNodes)
518   Если (UEdGraphNode* EdNode = Cast<UEdGraphNode>(Node))
520     Вызывает NodesToDelete.Add(EdNode)
523 Вызывает UE::Dataflow::FEditAssetUtils::DeleteNodes(EdGraph, NodesToDelete)
```

<a id="sym-131156"></a>

## FDataflowEditorCommands::RenameNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 526 · function

```
void FDataflowEditorCommands::RenameNode(const TSharedPtr<SDataflowGraphEditor> & DataflowGraphEditor,UEdGraphNode * EdNode)
```

AST · строки 526–533

```
528 Если (EdNode && DataflowGraphEditor.IsValid())
531   Вызывает DataflowGraphEditor->IsNodeTitleVisible(EdNode, /*bRequestRename*/true)
```

<a id="sym-131157"></a>

## FDataflowEditorCommands::OnSelectedNodesChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 535 · function

```
void FDataflowEditorCommands::OnSelectedNodesChanged(TSharedPtr<IStructureDetailsView> PropertiesEditor,UObject * Asset,UDataflow * Graph,const TSet<TObjectPtr<UObject>> & NewSelection)
```

AST · строки 535–611

```
537 Вызывает PropertiesEditor->SetStructureData(nullptr)
539 Если (Graph && PropertiesEditor)
541   Если (const TSharedPtr<UE::Dataflow::FGraph> DataflowGraph = Graph->GetDataflow())
543     Объявляет — auto AsRawPointers = [](const TSet<TObjectPtr<UObject> >& NewSelection) { TSet<UObject*> Raw; for (UObject* Elem : NewSelection) Raw.Add(Elem); return Raw; };
547     Объявляет — FGraphPanelSelectionSet SelectedNodes = AsRawPointers(NewSelection);
548     Если (SelectedNodes.Num())
550       Объявляет — TArray<TSharedPtr<FStructOnScope>> StructData;
551       Вызывает StructData.Reserve(SelectedNodes.Num())
552       Перебор — for (UObject* SelectedObject : SelectedNodes)
554         Если (UDataflowEdNode* EdNode = Cast<UDataflowEdNode>(SelectedObject))
556           Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowGraph->FindBaseNode(EdNode->GetDataflowNodeGuid()))
558             Объявляет — FIsPropertyReadOnly IsPropertyReadOnlyLambda = FIsPropertyReadOnly::CreateLambda( [WeakNode = DataflowNode.ToWeakPtr()](const FPropertyAndParent& PropertyAndParent) { if (TSharedPtr<FDataflowNode> DataflowNode = WeakNode.Pin()) { if (DataflowNode->MakeConnectedPropertiesReadOnly()) { if (const FDataflowInput* Input = DataflowNode->FindInput(PropertyAndParent.Property.GetFName())) { if (Input->IsConnected()) { return true; } } // let's check the parents so that we can disable cghildren properties of structures ( Vectors for example ) for (const FProperty* ParentProperty : PropertyAndParent.ParentProperties) { if (ParentProperty) { if (const FDataflowInput* Input = DataflowNode->FindInput(ParentProperty->GetFName())) { if (Input->IsConnected()) { return true; } } } } } } return false; });
590             Вызывает PropertiesEditor->GetDetailsView()->SetIsPropertyReadOnlyDelegate(IsPropertyReadOnlyLambda)
592             Вызывает StructData.Emplace(DataflowNode->NewStructOnScope())
595         Иначе
595           Если (UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(SelectedObject))
597             Вызывает StructData.Emplace(new FStructOnScope(UEdGraphNode_Comment::StaticClass(), (uint8*)CommentNode))
600       Если (StructData.Num())
602         Перебор — for (TSharedPtr<FStructOnScope>& StructOnScope : StructData)
604           Вызывает StructOnScope->SetPackage(Graph->GetPackage())
606         Вызывает PropertiesEditor->SetStructureProvider(MakeShared<FStructOnScopeStructureDataProvider>(StructData))
```

<a id="sym-131158"></a>

## FDataflowEditorCommands::OnSelectedNodesChanged::__anona35d12a60302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 543 · function

```
FDataflowEditorCommands::OnSelectedNodesChanged::__anona35d12a60302(const TSet<TObjectPtr<UObject> >& NewSelection)
```

Лямбда AST · строки 543–546

```
543 Захват лямбды — []
544 Объявляет — TSet<UObject*> Raw;
544 Перебор — for (UObject* Elem : NewSelection)
544   Вызывает Raw.Add(Elem)
545 Возвращает Raw
```

<a id="sym-131159"></a>

## FDataflowEditorCommands::OnSelectedNodesChanged::__anona35d12a60402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 560 · function

```
FDataflowEditorCommands::OnSelectedNodesChanged::__anona35d12a60402(const FPropertyAndParent& PropertyAndParent)
```

Лямбда AST · строки 560–589

```
559 Захват лямбды — [WeakNode = DataflowNode.ToWeakPtr()]
561 Если (TSharedPtr<FDataflowNode> DataflowNode = WeakNode.Pin())
563   Если (DataflowNode->MakeConnectedPropertiesReadOnly())
565     Если (const FDataflowInput* Input = DataflowNode->FindInput(PropertyAndParent.Property.GetFName()))
567       Если (Input->IsConnected())
569         Возвращает true
573     Перебор — for (const FProperty* ParentProperty : PropertyAndParent.ParentProperties)
575       Если (ParentProperty)
577         Если (const FDataflowInput* Input = DataflowNode->FindInput(ParentProperty->GetFName()))
579           Если (Input->IsConnected())
581             Возвращает true
588 Возвращает false
```

<a id="sym-131160"></a>

## FDataflowEditorCommands::ToggleEnabledState

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 613 · function

```
void FDataflowEditorCommands::ToggleEnabledState(UDataflow * Graph)
```

AST · строки 613–615

```
614 Пустое тело функции.
```

<a id="sym-131161"></a>

## GetPin

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 617 · function

```
UEdGraphPin * GetPin(const UDataflowEdNode * Node,const EEdGraphPinDirection Direction,const FName Name)
```

AST · строки 617–628

```
619 Перебор — for (UEdGraphPin* Pin : Node->GetAllPins())
621   Если (Pin->PinName == Name && Pin->Direction == Direction)
623     Возвращает Pin
627 Возвращает nullptr
```

<a id="sym-131162"></a>

## ShowNotificationMessage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 630 · function

```
void ShowNotificationMessage(const FText & Message,const SNotificationItem::ECompletionState CompletionState)
```

AST · строки 630–642

```
632 Объявляет — FNotificationInfo Info(Message);
633 Записывает в Info.ExpireDuration значение 5.0f
634 Записывает в Info.bUseLargeFont значение false
635 Записывает в Info.bUseThrobber значение false
636 Записывает в Info.bUseSuccessFailIcons значение false
637 Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
638 Если (Notification.IsValid())
640   Вызывает Notification->SetCompletionState(CompletionState)
```

<a id="sym-131163"></a>

## FDataflowEditorCommands::DuplicateNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 644 · function

```
void FDataflowEditorCommands::DuplicateNodes(UEdGraph * EdGraph,const TSharedPtr<SDataflowGraphEditor> & DataflowGraphEditor,const FGraphPanelSelectionSet & SelectedNodes)
```

AST · строки 644–682

```
646 Если (ensureMsgf(EdGraph != nullptr, TEXT("Warning : Failed to find valid graph.")))
648   Объявляет — TArray<UEdGraphNode*> SelectedEdNodes;
649   Перебор — for (UObject* SelectedNode : SelectedNodes)
651     Если (UEdGraphNode* EdNode = Cast<UEdGraphNode>(SelectedNode))
653       Вызывает SelectedEdNodes.Add(EdNode)
656   Объявляет — TArray<UEdGraphNode*> DuplicatedEdNodes;
657   Объявляет — const FVector2f PasteLocation = DataflowGraphEditor->GetPasteLocation2f();
658   Вызывает UE::Dataflow::FEditAssetUtils::DuplicateNodes(EdGraph, SelectedEdNodes, FDeprecateSlateVector2D(PasteLocation), DuplicatedEdNodes)
661   Если (DuplicatedEdNodes.Num())
663     Вызывает DataflowGraphEditor->ClearSelectionSet()
664     Перебор — for (UEdGraphNode* Node : DuplicatedEdNodes)
666       Вызывает DataflowGraphEditor->SetNodeSelection(Node, true)
670     Объявляет — FText MessageFormat;
671     Если (DuplicatedEdNodes.Num() == 1)
673       Записывает в MessageFormat значение LOCTEXT("DataflowDuplicatedNodesSingleNode", "{0} node/comment was duplicated")
675     Иначе
677       Записывает в MessageFormat значение LOCTEXT("DataflowDuplicatedNodesMultipleNodes", "{0} nodes/comments were duplicated")
679     Вызывает ShowNotificationMessage(FText::Format(MessageFormat, DuplicatedEdNodes.Num()), SNotificationItem::CS_Success)
```

<a id="sym-131164"></a>

## FDataflowEditorCommands::CopyNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 684 · function

```
void FDataflowEditorCommands::CopyNodes(UEdGraph * EdGraph,const TSharedPtr<SDataflowGraphEditor> & DataflowGraphEditor,const FGraphPanelSelectionSet & InSelectedNodes)
```

AST · строки 684–718

```
686 Если (ensureMsgf(EdGraph != nullptr, TEXT("Warning : Failed to find valid graph.")))
688   Если (InSelectedNodes.Num() > 0)
690     Объявляет — TArray<const UEdGraphNode*> SelectedEdNodes;
691     Перебор — for (UObject* SelectedNode : InSelectedNodes)
693       Если (const UEdGraphNode* EdNode = Cast<const UEdGraphNode>(SelectedNode))
695         Вызывает SelectedEdNodes.Add(EdNode)
699     Объявляет — int32 NumCopiedNodes = 0;
700     Вызывает UE::Dataflow::FEditAssetUtils::CopyNodesToClipboard(SelectedEdNodes, NumCopiedNodes)
703     Если (NumCopiedNodes > 0)
705       Объявляет — FText MessageFormat;
706       Если (NumCopiedNodes == 1)
708         Записывает в MessageFormat значение LOCTEXT("DataflowCopiedNodesToClipboardSingleNode", "{0} node/comment was copied to clipboard")
710       Иначе
712         Записывает в MessageFormat значение LOCTEXT("DataflowCopiedNodesToClipboardMultipleNodes", "{0} nodes/comments were copied to clipboard")
714       Вызывает ShowNotificationMessage(FText::Format(MessageFormat, NumCopiedNodes), SNotificationItem::CS_Success)
```

<a id="sym-131165"></a>

## FDataflowEditorCommands::PasteNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorCommands.cpp, строка 720 · function

```
void FDataflowEditorCommands::PasteNodes(UEdGraph * EdGraph,const TSharedPtr<SDataflowGraphEditor> & DataflowGraphEditor)
```

AST · строки 720–747

```
722 Объявляет — TArray<UEdGraphNode*> PastedEdNodes;
723 Объявляет — const FVector2f PasteLocation = DataflowGraphEditor->GetPasteLocation2f();
724 Вызывает UE::Dataflow::FEditAssetUtils::PasteNodesFromClipboard(EdGraph, FDeprecateSlateVector2D(PasteLocation), PastedEdNodes)
727 Если (PastedEdNodes.Num())
729   Вызывает DataflowGraphEditor->ClearSelectionSet()
730   Перебор — for (UEdGraphNode* Node : PastedEdNodes)
732     Вызывает DataflowGraphEditor->SetNodeSelection(Node, true)
736   Объявляет — FText MessageFormat;
737   Если (PastedEdNodes.Num() == 1)
739     Записывает в MessageFormat значение LOCTEXT("DataflowPastedNodesFromClipboardSingleNode", "{0} node/comment was pasted from clipboard")
741   Иначе
743     Записывает в MessageFormat значение LOCTEXT("DataflowPastedNodesFromClipboardMultipleNodes", "{0} nodes/comments were pasted from clipboard")
745   Вызывает ShowNotificationMessage(FText::Format(MessageFormat, PastedEdNodes.Num()), SNotificationItem::CS_Success)
```

<a id="sym-131166"></a>

## UE::Dataflow::RegisterModeForToolManager

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 73 · function

```
void UE::Dataflow::RegisterModeForToolManager(FToolBuilderModeMap & InOutMap,UDataflowEditorMode * InMode)
```

AST · строки 73–95

```
77 Цикл — for (auto It = InOutMap.CreateIterator(); It; ++It)
79   Если (!It.Key().IsValid() || !It.Value().IsValid())
81     Вызывает It.RemoveCurrent()
85 Если (InMode)
87   Если (const UEditorInteractiveToolsContext* ToolsContext = InMode->GetInteractiveToolsContext())
89     Если (UInteractiveToolManager* ToolManager = ToolsContext->ToolManager)
91       Вызывает InOutMap.Add(ToolManager, InMode)
```

<a id="sym-131167"></a>

## UE::Dataflow::FindModeForToolManager

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 97 · function

```
UDataflowEditorMode * UE::Dataflow::FindModeForToolManager(const FToolBuilderModeMap & InMap,const UInteractiveToolManager * ToolManager)
```

AST · строки 97–104

```
99 Если (const TWeakObjectPtr<UDataflowEditorMode>* Found = InMap.Find(ToolManager))
101   Возвращает Found->Get()
103 Возвращает nullptr
```

<a id="sym-131168"></a>

## UDataflowEditorMode::UDataflowEditorMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 107 · function

```
UDataflowEditorMode::UDataflowEditorMode()
```

AST · строки 107–114

```
109 Записывает в Info значение FEditorModeInfo( EM_DataflowEditorModeId, LOCTEXT("DataflowEditorModeName", "Dataflow Toolbox"), FSlateIcon(), false)
```

<a id="sym-131169"></a>

## UDataflowEditorMode::GetToolTargetRequirements

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 116 · function

```
const FToolTargetTypeRequirements & UDataflowEditorMode::GetToolTargetRequirements()
```

Границы Ctags · строки 116–126

```
118 Объявляет — static const FToolTargetTypeRequirements ToolTargetRequirements = FToolTargetTypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshCommitter::StaticClass(), UDynamicMeshProvider::StaticClass() });
125 Возвращает ToolTargetRequirements
```

<a id="sym-131170"></a>

## UDataflowEditorMode::Enter

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 128 · function

```
void UDataflowEditorMode::Enter()
```

AST · строки 128–167

```
130 Вызывает UBaseCharacterFXEditorMode::Enter()
132 Вызывает FViewport::ViewportResizedEvent.AddUObject(this, &UDataflowEditorMode::ViewportResized)
135 Вызывает UE::TransformGizmoUtil::RegisterTransformGizmoContextObject(GetInteractiveToolsContext())
136 Если (UInteractiveToolsContext* ToolsContext = GetInteractiveToolsContext())
142   Если (UEditorInteractiveGizmoManager* GizmoManager = Cast<UEditorInteractiveGizmoManager>(ToolsContext->ToolManager->GetPairedGizmoManager()))
144     Если (UEditorInteractiveGizmoSubsystem* GizmoSubsystem = GEditor->GetEditorSubsystem<UEditorInteractiveGizmoSubsystem>())
146       Вызывает GizmoManager->RegisterGizmoType(UEditorInteractiveGizmoManager::TransformBuilderIdentifier(), GizmoSubsystem->GetTransformGizmoBuilder())
150 Вызывает UE::SkeletalMeshGizmoUtils::RegisterTransformGizmoContextObject(GetInteractiveToolsContext())
151 Вызывает UE::SkeletalMeshEditorUtils::RegisterEditorContextObject(GetInteractiveToolsContext())
154 Записывает в ConstructionViewMode значение UE::Dataflow::FRenderingViewModeFactory::GetInstance().GetViewMode(UE::Dataflow::FDataflowConstruction3DViewMode::Name)
157 Если (FEngineAnalytics::IsAvailable())
159   Записывает в LastModeStartTimestamp значение FDateTime::UtcNow()
160   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
161   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Timestamp"), LastModeStartTimestamp.ToString()))
162   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.DataflowEditor.Enter"), EventAttributes)
166 Вызывает FirstTimeRefocusedViews.Reset()
```

<a id="sym-131171"></a>

## UDataflowEditorMode::SetDataflowEditor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 169 · function

```
void UDataflowEditorMode::SetDataflowEditor(UDataflowEditor * InDataflowEditor)
```

Выполняет присваивание DataflowEditor из InDataflowEditor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–172

```
171 Записывает в DataflowEditor значение InDataflowEditor
```

<a id="sym-131172"></a>

## UDataflowEditorMode::AddToolTargetFactories

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 174 · function

```
void UDataflowEditorMode::AddToolTargetFactories()
```

AST · строки 174–183

```
176 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UDynamicMeshComponentToolTargetFactory>(GetToolManager()))
177 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UStaticMeshComponentToolTargetFactory>(GetToolManager()))
178 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UStaticMeshToolTargetFactory>(GetToolManager()))
179 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<USkeletalMeshComponentToolTargetFactory>(GetToolManager()))
180 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<USkeletalMeshToolTargetFactory>(GetToolManager()))
181 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UDataflowComponentToolTargetFactory>(GetToolManager()))
182 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UDataflowToolTargetFactory>(GetToolManager()))
```

<a id="sym-131173"></a>

## UDataflowEditorMode::RegisterDataflowTool

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 185 · function

```
void UDataflowEditorMode::RegisterDataflowTool(TSharedPtr<FUICommandInfo> UICommand,FString ToolIdentifier,UInteractiveToolBuilder * Builder,UEditorInteractiveToolsContext * const ToolsContext,EToolsContextScope ToolScope)
```

AST · строки 185–296

```
191 Если (!Toolkit.IsValid())
193   Завершает вызов без значения
196 Если (!ToolsContext)
198   Завершает вызов без значения
201 Если (ToolScope == EToolsContextScope::Default)
203   Записывает в ToolScope значение GetDefaultToolScope()
205 Вызывает ensure(ToolScope != EToolsContextScope::Editor)
207 Вызывает ToolsContext->ToolManager->RegisterToolType(ToolIdentifier, Builder)
209 Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
211 Вызывает CommandList->MapAction(UICommand, FExecuteAction::CreateWeakLambda(ToolsContext, [this, ToolsContext, ToolIdentifier, Builder]() { UDataflowContextObject* ContextObject = ToolsContext->ContextObjectStore->FindContext<UDataflowContextObject>(); check(ContextObject); if (const IDataflowEditorToolBuilder* const DataflowToolBuilder = Cast<IDataflowEditorToolBuilder>(Builder)) { // Check if we need to switch view modes before starting the tool TArray<const UE::Dataflow::IDataflowConstructionViewMode*> SupportedModes; DataflowToolBuilder->GetSupportedConstructionViewModes(*ContextObject, SupportedModes); if (SupportedModes.Num() > 0 && !SupportedModes.Contains(GetConstructionViewMode())) { if (!bShouldRestoreSavedConstructionViewMode) { // remember the current view mode so we can restore it later SavedConstructionViewMode = GetConstructionViewMode()->GetName(); bShouldRestoreSavedConstructionViewMode = true; } const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin(); bool bHadSingleSelectedMesh = false; if (const USelection* const SelectedComponents = ConstructionScenePtr ? ConstructionScenePtr->GetSelectedComponents() : nullptr) { bHadSingleSelectedMesh = (SelectedComponents->Num() == 1); } // switch to the preferred view mode for the tool that's about to start
					SetConstructionViewMode(SupportedModes[0]->GetName());

					if (bHadSingleSelectedMesh)
					{
						// If there is a single dynamic mesh component in the scene, select it so the tool can start
						const TArray<TObjectPtr<UDynamicMeshComponent>> DynamicMeshComponents = ConstructionScenePtr ? ConstructionScenePtr->GetDynamicMeshComponents() : TArray<TObjectPtr<UDynamicMeshComponent>>();
						if (DynamicMeshComponents.Num() == 1)
						{
							if (USelection* const SelectedComponents = ConstructionScenePtr->GetSelectedComponents())
							{
								SelectedComponents->Select(DynamicMeshComponents[0]);
							}
						}
					}
				}
			}

			// Make sure the ContextObject's selected Collection is the from the Input side of the selected node (so that the tool gets the Collection as it appears before node execution) if (TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = ContextObject->GetDataflowContext()) { if (UDataflowEdNode* const SelectedNode = ContextObject->GetSelectedNode()) { if (const TSharedPtr<FDataflowNode> DataflowNode = SelectedNode->GetDataflowNode()) { for (const FDataflowInput* const Input : DataflowNode->GetInputs()) { if (Input->GetType() == FName("FManagedArrayCollection")) { const FManagedArrayCollection DefaultValue; TSharedRef<FManagedArrayCollection> Collection = MakeShared<FManagedArrayCollection>(Input->GetValue<FManagedArrayCollection>(*DataflowContext, DefaultValue)); constexpr bool bCollectionIsInput = true; ContextObject->SetSelectedCollection(Collection, bCollectionIsInput); // If we have multiple input Collections, this will just take the first one. This is what the Cloth Editor does as well (but there it also checks to see if it's a ClothCollection) break; } } } } } ActiveToolsContext = ToolsContext; ToolsContext->StartTool(ToolIdentifier); }), FCanExecuteAction::CreateWeakLambda(ToolsContext, [this, ToolIdentifier, ToolsContext]() { return ShouldToolStartBeAllowed(ToolIdentifier) && ToolsContext->ToolManager->CanActivateTool(EToolSide::Mouse, ToolIdentifier); }), FIsActionChecked::CreateUObject(ToolsContext, &UEdModeInteractiveToolsContext::IsToolActive, EToolSide::Mouse, ToolIdentifier), EUIActionRepeatMode::RepeatDisabled )
```

<a id="sym-131174"></a>

## UDataflowEditorMode::RegisterDataflowTool::__anon3cc4cd390102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 213 · function

```
UDataflowEditorMode::RegisterDataflowTool::__anon3cc4cd390102()
```

Лямбда AST · строки 213–287

```
212 Захват лямбды — [this, ToolsContext, ToolIdentifier, Builder]
214 Объявляет — UDataflowContextObject* ContextObject = ToolsContext->ContextObjectStore->FindContext<UDataflowContextObject>();
215 Вызывает check(ContextObject)
217 Если (const IDataflowEditorToolBuilder* const DataflowToolBuilder = Cast<IDataflowEditorToolBuilder>(Builder))
220   Объявляет — TArray<const UE::Dataflow::IDataflowConstructionViewMode*> SupportedModes;
222   Вызывает DataflowToolBuilder->GetSupportedConstructionViewModes(*ContextObject, SupportedModes)
224   Если (SupportedModes.Num() > 0 && !SupportedModes.Contains(GetConstructionViewMode()))
226     Если (!bShouldRestoreSavedConstructionViewMode)
229       Записывает в SavedConstructionViewMode значение GetConstructionViewMode()->GetName()
230       Записывает в bShouldRestoreSavedConstructionViewMode значение true
233     Объявляет — const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin();
235     Объявляет — bool bHadSingleSelectedMesh = false;
236     Если (const USelection* const SelectedComponents = ConstructionScenePtr ? ConstructionScenePtr->GetSelectedComponents() : nullptr)
238       Записывает в bHadSingleSelectedMesh значение (SelectedComponents->Num() == 1)
242     Вызывает SetConstructionViewMode(SupportedModes[0]->GetName())
244     Если (bHadSingleSelectedMesh)
247       Объявляет — const TArray<TObjectPtr<UDynamicMeshComponent>> DynamicMeshComponents = ConstructionScenePtr ? ConstructionScenePtr->GetDynamicMeshComponents() : TArray<TObjectPtr<UDynamicMeshComponent>>();
248       Если (DynamicMeshComponents.Num() == 1)
250         Если (USelection* const SelectedComponents = ConstructionScenePtr->GetSelectedComponents())
252           Вызывает SelectedComponents->Select(DynamicMeshComponents[0])
261 Если (TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = ContextObject->GetDataflowContext())
263   Если (UDataflowEdNode* const SelectedNode = ContextObject->GetSelectedNode())
265     Если (const TSharedPtr<FDataflowNode> DataflowNode = SelectedNode->GetDataflowNode())
267       Перебор — for (const FDataflowInput* const Input : DataflowNode->GetInputs())
269         Если (Input->GetType() == FName("FManagedArrayCollection"))
271           Объявляет — const FManagedArrayCollection DefaultValue;
272           Объявляет — TSharedRef<FManagedArrayCollection> Collection = MakeShared<FManagedArrayCollection>(Input->GetValue<FManagedArrayCollection>(*DataflowContext, DefaultValue));
274           Объявляет — constexpr bool bCollectionIsInput = true;
275           Вызывает ContextObject->SetSelectedCollection(Collection, bCollectionIsInput)
278           Выходит из ближайшего цикла или switch — break;
285 Записывает в ActiveToolsContext значение ToolsContext
286 Вызывает ToolsContext->StartTool(ToolIdentifier)
```

<a id="sym-131175"></a>

## UDataflowEditorMode::RegisterDataflowTool::__anon3cc4cd390202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 289 · function

```
UDataflowEditorMode::RegisterDataflowTool::__anon3cc4cd390202()
```

Лямбда AST · строки 289–292

```
288 Захват лямбды — [this, ToolIdentifier, ToolsContext]
290 Возвращает ShouldToolStartBeAllowed(ToolIdentifier) && ToolsContext->ToolManager->CanActivateTool(EToolSide::Mouse, ToolIdentifier)
```

<a id="sym-131176"></a>

## UDataflowEditorMode::CanUseTools

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 298 · function

```
bool UDataflowEditorMode::CanUseTools() const
```

Возвращает результат IsDataflowEditable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает IsDataflowEditable()
```

<a id="sym-131177"></a>

## UDataflowEditorMode::GetSelectedNodeToolCommand

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 303 · function

```
TSharedPtr<const FUICommandInfo> UDataflowEditorMode::GetSelectedNodeToolCommand() const
```

AST · строки 303–316

```
305 Если (CanUseTools())
307   Объявляет — const FName NodeTypeName = GetSelectedNodeTypeName();
308   Если (!NodeTypeName.IsNone())
310     Объявляет — const TSharedRef<FUICommandList> CommandList = Toolkit->GetToolkitCommands();
311     Объявляет — const FDataflowEditorCommandsImpl& CommandInfos = FDataflowEditorCommandsImpl::Get();
312     Возвращает NodeTypeToToolCommandMap.FindRef(NodeTypeName, {})
315 Возвращает {}
```

<a id="sym-131178"></a>

## UDataflowEditorMode::CanSelectedNodeLaunchTool

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 318 · function

```
bool UDataflowEditorMode::CanSelectedNodeLaunchTool() const
```

AST · строки 318–329

```
320 Если (CanUseTools())
322   Объявляет — const bool bIsToolActive = GetToolManager()->HasActiveTool(EToolSide::Left);
323   Если (!bIsToolActive && !bPendingNodeSelectionChanged)
325     Возвращает (UDataflowEditorMode::GetSelectedNodeToolCommand() != nullptr)
328 Возвращает false
```

<a id="sym-131179"></a>

## UDataflowEditorMode::IsSelectedNodeUpToDate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 331 · function

```
bool UDataflowEditorMode::IsSelectedNodeUpToDate(UE::Dataflow::FContext & Context) const
```

AST · строки 331–348

```
333 Если (TObjectPtr<UDataflowEdNode> SelectedNode = GetSelectedNode())
335   Если (TSharedPtr<FDataflowNode> DataflowNode = SelectedNode->GetDataflowNode())
337     Объявляет — TArray<FDataflowOutput*> Outputs = DataflowNode->GetOutputs();
338     Перебор — for (const FDataflowOutput* Output : Outputs)
340       Если (Output && Context.HasData(Output->CacheKey(), DataflowNode->GetTimestamp()))
342         Возвращает true
347 Возвращает false
```

<a id="sym-131180"></a>

## UDataflowEditorMode::IsDataflowEditable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 350 · function

```
bool UDataflowEditorMode::IsDataflowEditable() const
```

AST · строки 350–357

```
352 Если (TSharedPtr<SDataflowGraphEditor> GraphEditor = DataflowGraphEditor.Pin())
354   Возвращает GraphEditor->IsEditable()
356 Возвращает false
```

<a id="sym-131181"></a>

## UDataflowEditorMode::AddNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 359 · function

```
void UDataflowEditorMode::AddNode(FName NewNodeType)
```

AST · строки 359–377

```
361 Объявляет — const UE::Dataflow::FDataflowToolRegistry& ToolRegistry = UE::Dataflow::FDataflowToolRegistry::Get();
363 Объявляет — const FName ConnectionType = ToolRegistry.HasToolInfoForNodeType(NewNodeType) ? ToolRegistry.GetAddNodeConnectionType(NewNodeType) : FManagedArrayCollection::StaticType();
364 Объявляет — const FName ConnectionName = ToolRegistry.HasToolInfoForNodeType(NewNodeType) ? ToolRegistry.GetAddNodeConnectionName(NewNodeType) : FName("Collection");
366 Объявляет — UEdGraphNode* const CurrentlySelectedNode = GetSingleSelectedNodeWithOutputType(ConnectionType);
367 Вызывает checkf(CurrentlySelectedNode, TEXT("No node with FManagedArrayCollection output is currently selected in the Dataflow graph"))
369 Объявляет — const UEdGraphNode* const NewNode = CreateAndConnectNewNode(NewNodeType, *CurrentlySelectedNode, ConnectionType, ConnectionName);
370 Вызывает verifyf(NewNode, TEXT("Failed to create a new node: %s"), *NewNodeType.ToString())
373 Записывает в bPendingNodeSelectionChanged значение true
376 Вызывает StartToolForSelectedNode(NewNode)
```

<a id="sym-131182"></a>

## UDataflowEditorMode::CanAddNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 379 · function

```
bool UDataflowEditorMode::CanAddNode(FName NewNodeType) const
```

AST · строки 379–394

```
381 Если (IsDataflowEditable())
383   Объявляет — const UE::Dataflow::FDataflowToolRegistry& ToolRegistry = UE::Dataflow::FDataflowToolRegistry::Get();
384   Объявляет — const FName ConnectionType = ToolRegistry.HasToolInfoForNodeType(NewNodeType) ? ToolRegistry.GetAddNodeConnectionType(NewNodeType) : FManagedArrayCollection::StaticType();
386   Объявляет — const UEdGraphNode* const CurrentlySelectedNode = GetSingleSelectedNodeWithOutputType(ConnectionType);
387   Если (CurrentlySelectedNode && GetToolManager())
389     Объявляет — const bool bToolActive = GetToolManager()->HasActiveTool(EToolSide::Left);
390     Возвращает !bToolActive
393 Возвращает false
```

<a id="sym-131183"></a>

## UDataflowEditorMode::GetToolCategories

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 396 · function

```
const TArray<FName> & UDataflowEditorMode::GetToolCategories()
```

Границы Ctags · строки 396–417

```
398 Объявляет — const UDataflowEditor* LocalEditor = DataflowEditor;
399 Если (!LocalEditor)
401   Если (const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin())
403     Записывает в LocalEditor значение ConstructionScenePtr->GetDataflowEditor()
405   Иначе
405     Если (FAssetEditorModeManager* ModeManager = StaticCast<FAssetEditorModeManager*>(Owner))
409       Если (FDataflowConstructionScene* ManagerScene = StaticCast<FDataflowConstructionScene*>(ModeManager->GetPreviewScene()))
411         Записывает в LocalEditor значение ManagerScene->GetDataflowEditor()
415 Объявляет — static TArray<FName> EmptyToolCategories;
416 Возвращает LocalEditor ? LocalEditor->GetToolCategories() : EmptyToolCategories
```

<a id="sym-131184"></a>

## UDataflowEditorMode::RegisterTools

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 420 · function

```
void UDataflowEditorMode::RegisterTools()
```

AST · строки 420–456

```
422 Объявляет — const FDataflowEditorCommandsImpl& CommandInfos = FDataflowEditorCommands::Get();
424 Объявляет — UEditorInteractiveToolsContext* const ConstructionViewportToolsContext = GetInteractiveToolsContext();
426 Объявляет — UE::Dataflow::FDataflowToolRegistry& ToolRegistry = UE::Dataflow::FDataflowToolRegistry::Get();
427 Объявляет — const TArray<FName> NodeNames = ToolRegistry.GetNodeNames();
428 Объявляет — const TArray<FName> ToolCategories = GetToolCategories();
430 Перебор — for (const FName& RegisteredNodeName : NodeNames)
432   Если (ToolCategories.IsEmpty() || ToolCategories.Contains(ToolRegistry.GetToolCategoryForNode(RegisteredNodeName)))
434     Объявляет — const TSharedPtr<FUICommandInfo> CommandInfo = ToolRegistry.GetToolCommandForNode(RegisteredNodeName);
435     Объявляет — UInteractiveToolBuilder* const Builder = ToolRegistry.GetToolBuilderForNode(RegisteredNodeName);
438     Если (UDataflowEditorWeightMapPaintToolBuilder* WeightMapPaintToolBuilder = Cast<UDataflowEditorWeightMapPaintToolBuilder>(Builder))
440       Вызывает WeightMapPaintToolBuilder->SetEditorMode(this)
442     Иначе
442       Если (UDataflowEditorVertexAttributePaintToolBuilder* VertexAttributePaintToolBuilder = Cast<UDataflowEditorVertexAttributePaintToolBuilder>(Builder))
444         Вызывает VertexAttributePaintToolBuilder->SetEditorMode(this)
447     Вызывает RegisterDataflowTool(CommandInfo, RegisteredNodeName.ToString() + FString(TEXT("Tool")), Builder, ConstructionViewportToolsContext)
449     Вызывает NodeTypeToToolCommandMap.Add(RegisteredNodeName, CommandInfo)
452     Вызывает NodeTypeToAddNodeCommandMap.Add(RegisteredNodeName, ToolRegistry.GetAddNodeCommandForNode(RegisteredNodeName))
```

<a id="sym-131185"></a>

## UDataflowEditorMode::ShouldToolStartBeAllowed

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 458 · function

```
bool UDataflowEditorMode::ShouldToolStartBeAllowed(const FString & ToolIdentifier) const
```

AST · строки 458–484

```
461 Если (GetInteractiveToolsContext()->CanAcceptActiveTool())
463   Возвращает false
466 Объявляет — const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin();
467 Если (ConstructionScenePtr && ConstructionScenePtr->GetDataflowModeManager() && ConstructionScenePtr->GetDataflowModeManager()->GetInteractiveToolsContext())
469   Если (ConstructionScenePtr->GetDataflowModeManager()->GetInteractiveToolsContext()->HasActiveTool())
471     Возвращает false
475 Если (UE::Dataflow::Private::bDataflowEditorEnableToolsInPIE)
478   Возвращает true
480 Иначе
482   Возвращает UBaseCharacterFXEditorMode::ShouldToolStartBeAllowed(ToolIdentifier)
```

<a id="sym-131186"></a>

## UDataflowEditorMode::CreateToolkit

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 486 · function

```
void UDataflowEditorMode::CreateToolkit()
```

AST · строки 486–489

```
488 Записывает в Toolkit значение MakeShared<FDataflowEditorModeToolkit>()
```

<a id="sym-131187"></a>

## UDataflowEditorMode::SetWireframeRenderToggleEnabled

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 492 · function

```
void UDataflowEditorMode::SetWireframeRenderToggleEnabled(bool bEnable)
```

AST · строки 492–508

```
494 Объявляет — const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin();
495 Если (const TObjectPtr<UDataflowBaseContent> EditorContent = ConstructionScenePtr ? ConstructionScenePtr->GetEditorContent() : nullptr)
497   Если (const TObjectPtr<UDataflow> DataflowGraph = EditorContent->GetDataflowAsset())
499     Перебор — for (UEdGraphNode* const EdGraphNode : DataflowGraph->Nodes)
501       Если (UDataflowEdNode* const DataflowEdNode = Cast<UDataflowEdNode>(EdGraphNode))
503         Вызывает DataflowEdNode->SetCanEnableWireframeRenderNode(bEnable)
```

<a id="sym-131188"></a>

## UDataflowEditorMode::OnToolStarted

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 510 · function

```
void UDataflowEditorMode::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 510–522

```
512 Вызывает FDataflowEditorCommandsImpl::UpdateToolCommandBinding(Tool, ToolCommandList, false)
515 Вызывает SetWireframeRenderToggleEnabled(false)
518 Если (const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin())
520   Вызывает ConstructionScenePtr->SetDirtyFlag()
```

<a id="sym-131189"></a>

## UDataflowEditorMode::OnToolEnded

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 524 · function

```
void UDataflowEditorMode::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 524–551

```
526 Вызывает FDataflowEditorCommandsImpl::UpdateToolCommandBinding(Tool, ToolCommandList, true)
528 Если (bShouldRestoreConstructionViewWireframe)
530   Записывает в bConstructionViewWireframe значение true
531   Записывает в bShouldRestoreConstructionViewWireframe значение false
534 Если (bShouldRestoreSavedConstructionViewMode)
536   Вызывает SetConstructionViewMode(SavedConstructionViewMode)
537   Записывает в bShouldRestoreSavedConstructionViewMode значение false
539 Иначе
539   Если (const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin())
541     Вызывает ConstructionScenePtr->ResetConstructionScene()
544 Если (TSharedPtr<SDataflowGraphEditor> GraphEditor = DataflowGraphEditor.Pin())
546   Вызывает GraphEditor->SetEnabled(true)
550 Вызывает SetWireframeRenderToggleEnabled(true)
```

<a id="sym-131190"></a>

## UDataflowEditorMode::BindCommands

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 553 · function

```
void UDataflowEditorMode::BindCommands()
```

AST · строки 553–578

```
555 Объявляет — const FDataflowEditorCommandsImpl& CommandInfos = FDataflowEditorCommands::Get();
556 Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
559 Вызывает CommandList->MapAction( CommandInfos.AcceptOrCompleteActiveTool, FExecuteAction::CreateLambda([this](){ AcceptActiveToolActionOrTool();}), FCanExecuteAction::CreateLambda([this]() { return GetInteractiveToolsContext()->CanAcceptActiveTool() || GetInteractiveToolsContext()->CanCompleteActiveTool(); }), FGetActionCheckState(), FIsActionButtonVisible(), EUIActionRepeatMode::RepeatDisabled)
569 Вызывает CommandList->MapAction( CommandInfos.CancelOrCompleteActiveTool, FExecuteAction::CreateLambda([this]() { CancelActiveToolActionOrTool(); }), FCanExecuteAction::CreateLambda([this]() { return GetInteractiveToolsContext()->CanCompleteActiveTool() || GetInteractiveToolsContext()->CanCancelActiveTool(); }), FGetActionCheckState(), FIsActionButtonVisible(), EUIActionRepeatMode::RepeatDisabled)
```

<a id="sym-131191"></a>

## UDataflowEditorMode::BindCommands::__anon3cc4cd390302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 561 · function

```
UDataflowEditorMode::BindCommands::__anon3cc4cd390302()
```

Лямбда AST · строки 561–561

```
561 Захват лямбды — [this]
561 Вызывает AcceptActiveToolActionOrTool()
```

<a id="sym-131192"></a>

## UDataflowEditorMode::BindCommands::__anon3cc4cd390402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 562 · function

```
UDataflowEditorMode::BindCommands::__anon3cc4cd390402()
```

Лямбда AST · строки 562–564

```
562 Захват лямбды — [this]
563 Возвращает GetInteractiveToolsContext()->CanAcceptActiveTool() || GetInteractiveToolsContext()->CanCompleteActiveTool()
```

<a id="sym-131193"></a>

## UDataflowEditorMode::BindCommands::__anon3cc4cd390502

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 571 · function

```
UDataflowEditorMode::BindCommands::__anon3cc4cd390502()
```

Лямбда AST · строки 571–571

```
571 Захват лямбды — [this]
571 Вызывает CancelActiveToolActionOrTool()
```

<a id="sym-131194"></a>

## UDataflowEditorMode::BindCommands::__anon3cc4cd390602

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 572 · function

```
UDataflowEditorMode::BindCommands::__anon3cc4cd390602()
```

Лямбда AST · строки 572–574

```
572 Захват лямбды — [this]
573 Возвращает GetInteractiveToolsContext()->CanCompleteActiveTool() || GetInteractiveToolsContext()->CanCancelActiveTool()
```

<a id="sym-131195"></a>

## UDataflowEditorMode::Exit

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 580 · function

```
void UDataflowEditorMode::Exit()
```

AST · строки 580–615

```
582 Если (UInteractiveToolsContext* ToolsContext = GetInteractiveToolsContext())
584   Если (UInteractiveGizmoManager* GizmoManager = ToolsContext->ToolManager->GetPairedGizmoManager())
586     Вызывает GizmoManager->DeregisterGizmoType(UEditorInteractiveGizmoManager::TransformBuilderIdentifier())
590 Вызывает UActorComponent::MarkRenderStateDirtyEvent.RemoveAll(this)
592 Если (const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin())
594   Вызывает ConstructionScenePtr->ResetConstructionScene()
597 Если (const TSharedPtr<FDataflowSimulationScene> SimulationScenePtr = SimulationScene.Pin())
599   Вызывает SimulationScenePtr->ResetSimulationScene()
603 Если (FEngineAnalytics::IsAvailable())
605   Объявляет — const FTimespan ModeUsageDuration = FDateTime::UtcNow() - LastModeStartTimestamp;
607   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
608   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Timestamp"), FDateTime::UtcNow().ToString()))
609   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Duration.Seconds"), static_cast<float>(ModeUsageDuration.GetTotalSeconds())))
611   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.DataflowEditor.Exit"))
614 Вызывает Super::Exit()
```

<a id="sym-131196"></a>

## UDataflowEditorMode::SetDataflowConstructionScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 617 · function

```
void UDataflowEditorMode::SetDataflowConstructionScene(TWeakPtr<FDataflowConstructionScene> InConstructionScene)
```

AST · строки 617–648

```
620 Если (const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin())
622   Вызывает ConstructionScenePtr->OnConstructionSceneUpdated.RemoveAll(this)
625 Записывает в ConstructionScene значение InConstructionScene
627 Если (const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin())
629   Объявляет — UEditorInteractiveToolsContext* const PreviewToolsContext = ConstructionScenePtr->GetDataflowModeManager()->GetInteractiveToolsContext();
630   Объявляет — UInteractiveToolManager* const PreviewToolManager = PreviewToolsContext->ToolManager;
635   Вызывает PreviewToolManager->OnToolStarted.AddUObject(this, &UDataflowEditorMode::OnToolStarted)
636   Вызывает PreviewToolManager->OnToolEnded.AddUObject(this, &UDataflowEditorMode::OnToolEnded)
638   Вызывает check(Toolkit.IsValid())
641   Объявляет — FDataflowEditorModeToolkit* const DataflowModeToolkit = static_cast<FDataflowEditorModeToolkit*>(Toolkit.Get());
643   Вызывает PreviewToolManager->OnToolStarted.AddSP(DataflowModeToolkit, &FDataflowEditorModeToolkit::OnToolStarted)
644   Вызывает PreviewToolManager->OnToolEnded.AddSP(DataflowModeToolkit, &FDataflowEditorModeToolkit::OnToolEnded)
646   Вызывает ConstructionScenePtr->OnConstructionSceneUpdated.AddUObject(this, &UDataflowEditorMode::OnConstructionSceneUpdated)
```

<a id="sym-131197"></a>

## UDataflowEditorMode::OnConstructionSceneUpdated

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 650 · function

```
void UDataflowEditorMode::OnConstructionSceneUpdated()
```

AST · строки 650–660

```
652 Если (FDataflowEditorModeToolkit* const DataflowModeToolkit = static_cast<FDataflowEditorModeToolkit*>(Toolkit.Get()))
654   Если (const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin())
656     Объявляет — TArray<UDataflowRenderableTypeSettings*> RenderSettings = ConstructionScenePtr->GetRenderableTypeSettings();
657     Вызывает DataflowModeToolkit->OnRenderSettingsUpdated(RenderSettings)
```

<a id="sym-131198"></a>

## UDataflowEditorMode::CreateToolTargets

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 662 · function

```
void UDataflowEditorMode::CreateToolTargets(const TArray<TObjectPtr<UObject>> & AssetsIn)
```

AST · строки 662–675

```
664 Вызывает ToolTargets.Reset()
665 Если (const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin())
667   Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = ConstructionScenePtr->GetEditorContent())
669     Если (UToolTarget* const Target = GetInteractiveToolsContext()->TargetManager->BuildTarget(EditorContent, GetToolTargetRequirements()))
671       Вызывает ToolTargets.Add(Target)
```

<a id="sym-131199"></a>

## UDataflowEditorMode::IsComponentSelected

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 677 · function

```
bool UDataflowEditorMode::IsComponentSelected(const UPrimitiveComponent * InComponent)
```

AST · строки 677–693

```
679 Объявляет — const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin();
680 Если (ConstructionScenePtr&& ConstructionScenePtr->GetDataflowModeManager())
682   Если (const UTypedElementSelectionSet* const TypedElementSelectionSet = ConstructionScenePtr->GetDataflowModeManager()->GetEditorSelectionSet())
684     Если (const FTypedElementHandle ComponentElement = UEngineElementsLibrary::AcquireEditorComponentElementHandle(InComponent))
686       Объявляет — const bool bElementSelected = TypedElementSelectionSet->IsElementSelected(ComponentElement, FTypedElementIsSelectedOptions());
687       Возвращает bElementSelected
692 Возвращает false
```

<a id="sym-131200"></a>

## UDataflowEditorMode::RefocusConstructionViewportClient

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 695 · function

```
void UDataflowEditorMode::RefocusConstructionViewportClient()
```

AST · строки 695–715

```
697 Объявляет — TSharedPtr<FDataflowConstructionViewportClient, ESPMode::ThreadSafe> PinnedVC = ConstructionViewportClient.Pin();
698 Если (PinnedVC.IsValid())
701   Вызывает PinnedVC->ToggleOrbitCamera(false)
703   Объявляет — const bool bPerspectiveView = (ConstructionViewMode && ConstructionViewMode->IsPerspective());
704   Объявляет — const FVector ViewportPosition = bPerspectiveView ? FVector(0, 150, 200) : FVector(0, 0, -100);
705   Объявляет — const FRotator ViewportOrientation = ConstructionViewMode ? ConstructionViewMode->GetViewportOrientation() : FRotator::ZeroRotator;
706   Вызывает PinnedVC->SetInitialViewTransform(ELevelViewportType::LVT_Perspective, ViewportPosition, ViewportOrientation, DEFAULT_ORTHOZOOM)
708   Объявляет — const FBox SceneBounds = SceneBoundingBox();
709   Объявляет — constexpr bool bInstant = true;
710   Вызывает PinnedVC->FocusViewportOnBox(SceneBounds, bInstant)
713   Вызывает PinnedVC->SetConstructionViewMode(ConstructionViewMode)
```

<a id="sym-131201"></a>

## UDataflowEditorMode::RefocusSimulationViewportClient

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 717 · function

```
void UDataflowEditorMode::RefocusSimulationViewportClient()
```

AST · строки 717–735

```
719 Если (const TSharedPtr<FDataflowSimulationScene> SimulationScenePtr = SimulationScene.Pin())
721   Если (const TSharedPtr<FDataflowSimulationViewportClient> PinnedVC = SimulationViewportClient.Pin())
724     Вызывает PinnedVC->ToggleOrbitCamera(false)
726     Объявляет — const FBox SceneBounds = SimulationScenePtr->GetBoundingBox();
729     Вызывает PinnedVC->SetInitialViewTransform(ELevelViewportType::LVT_Perspective, FVector(0.0, 0.0, 0.0), FRotator(-15.0, -40.0, 0.0), DEFAULT_ORTHOZOOM)
731     Объявляет — constexpr bool bInstant = true;
732     Вызывает PinnedVC->FocusViewportOnBox(SceneBounds, bInstant)
```

<a id="sym-131202"></a>

## UDataflowEditorMode::FirstTimeFocusConstructionViewport

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 737 · function

```
void UDataflowEditorMode::FirstTimeFocusConstructionViewport()
```

AST · строки 737–750

```
740 Объявляет — const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin();
741 Если (ConstructionScenePtr && ConstructionScenePtr->HasRenderableGeometry())
743   Объявляет — const FName ViewModeName = ConstructionViewMode? ConstructionViewMode->GetName(): NAME_None;
744   Если (!FirstTimeRefocusedViews.Contains(ViewModeName))
746     Вызывает FirstTimeRefocusedViews.Add(ViewModeName)
747     Вызывает RefocusConstructionViewportClient()
```

<a id="sym-131203"></a>

## UDataflowEditorMode::SetInputFocusOnConstructionViewport

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 752 · function

```
void UDataflowEditorMode::SetInputFocusOnConstructionViewport()
```

AST · строки 752–767

```
754 Если (TSharedPtr<FDataflowConstructionViewportClient> PinnedConstructionViewportClient = ConstructionViewportClient.Pin())
756   Если (PinnedConstructionViewportClient->Viewport)
758     Если (FSceneViewport* SceneViewport = PinnedConstructionViewportClient->Viewport->AsSceneViewport())
760       Если (TSharedPtr<SWidget> ViewportWidget = SceneViewport->GetViewportWidget().Pin())
762         Вызывает FSlateApplication::Get().SetUserFocus(FSlateApplication::Get().GetUserIndexForKeyboard(), ViewportWidget, EFocusCause::SetDirectly)
```

<a id="sym-131204"></a>

## UDataflowEditorMode::FirstTimeFocusSimulationViewport

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 769 · function

```
void UDataflowEditorMode::FirstTimeFocusSimulationViewport()
```

AST · строки 769–777

```
772 Объявляет — const TSharedPtr<FDataflowSimulationScene> SimulationScenePtr = SimulationScene.Pin();
773 Если (SimulationScenePtr && SimulationScenePtr->HasRenderableGeometry())
775   Вызывает RefocusSimulationViewportClient()
```

<a id="sym-131205"></a>

## UDataflowEditorMode::InitializeTargets

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 779 · function

```
void UDataflowEditorMode::InitializeTargets(const TArray<TObjectPtr<UObject>> & ObjectsToEdit)
```

AST · строки 779–796

```
781 Вызывает UBaseCharacterFXEditorMode::InitializeTargets(ObjectsToEdit)
792 Если (const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin())
794   Вызывает ConstructionScenePtr->UpdateConstructionScene()
```

<a id="sym-131206"></a>

## UDataflowEditorMode::GetDataflowEditorContent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 798 · function

```
TObjectPtr<UDataflowBaseContent> UDataflowEditorMode::GetDataflowEditorContent() const
```

AST · строки 798–805

```
800 Если (const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin())
802   Возвращает ConstructionScenePtr ? ConstructionScenePtr->GetEditorContent().Get() : nullptr
804 Возвращает nullptr
```

<a id="sym-131207"></a>

## UDataflowEditorMode::ModeTick

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 807 · function

```
void UDataflowEditorMode::ModeTick(float DeltaTime)
```

AST · строки 807–915

```
809 Вызывает Super::ModeTick(DeltaTime)
811 Если (TSharedPtr<SDataflowGraphEditor> GraphEditor = DataflowGraphEditor.Pin())
815   Если (GetInteractiveToolsContext()->CanAcceptActiveTool())
817     Вызывает GraphEditor->SetEnabled(false)
819   Иначе
821     Вызывает GraphEditor->SetEnabled(true)
825 Объявляет — const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin();
826 Объявляет — const UDataflowBaseContent* const EditorContent = ConstructionScenePtr ? ConstructionScenePtr->GetEditorContent().Get() : nullptr;
827 Если (EditorContent && EditorContent->IsConstructionDirty())
829   Вызывает ConstructionScenePtr->UpdateConstructionScene()
830   Вызывает FirstTimeFocusConstructionViewport()
833 Объявляет — TSharedPtr<UE::Dataflow::FContext> DataflowContext;
834 Если (const UEditorInteractiveToolsContext* const ConstructionToolsContext = GetInteractiveToolsContext())
836   Если (UDataflowContextObject* ContextObject = ConstructionToolsContext->ContextObjectStore->FindContext<UDataflowContextObject>())
838     Записывает в DataflowContext значение ContextObject->GetDataflowContext()
842 Объявляет — TObjectPtr<UDataflowEdNode> SelectedNode = GetSelectedNode();
845 Если (CanSelectedNodeLaunchTool())
847   Если (TSharedPtr<const FUICommandInfo> Command = UDataflowEditorMode::GetSelectedNodeToolCommand())
849     Если (DataflowContext && !IsSelectedNodeUpToDate(*DataflowContext))
851       Записывает в UserMessage значение FText::Format(LOCTEXT("OutOfDateNode", "{0} tool cannot launch because the node is out of date and need evaluation (Evaluation mode may be set to Manual)"), Command->GetLabel())
853     Иначе
855       Объявляет — const bool bLaunchedTool = Toolkit->GetToolkitCommands()->TryExecuteAction(Command.ToSharedRef());
856       Если (!bLaunchedTool)
858         Объявляет — const USelection* Selection = ConstructionScenePtr ? ConstructionScenePtr->GetSelectedComponents() : nullptr;
859         Если (Selection && Selection->Num() == 0)
862           Если (!ConstructionScenePtr->HasRenderableGeometry())
864             Записывает в UserMessage значение FText::Format(LOCTEXT("NoComponentAvailable", "{0} tool cannot launch because there's no component in the construction view - check the node settings"), Command->GetLabel())
866           Иначе
868             Записывает в UserMessage значение FText::Format(LOCTEXT("ToolNeedOneComponent", "You must select a component to launch the {0} tool"), Command->GetLabel())
871         Иначе
873           Записывает в UserMessage значение FText::Format(LOCTEXT("ToolFailedToLaunch", "Failed to launch {0} tool - Check Editor logs"), Command->GetLabel())
876       Иначе
878         Записывает в UserMessage значение FText::GetEmpty()
883 Иначе
885   Записывает в UserMessage значение FText::GetEmpty()
888 Если (bShouldRestartToolNextTick)
891   Если (EditorContent && !EditorContent->IsConstructionDirty())
894     Если (bHadSingleSelectionBeforeToolShutdown)
896       Объявляет — const TArray<TObjectPtr<UDynamicMeshComponent>> DynamicMeshComponents = ConstructionScenePtr ? ConstructionScenePtr->GetDynamicMeshComponents() : TArray<TObjectPtr<UDynamicMeshComponent>>();
897       Если (DynamicMeshComponents.Num() == 1)
899         Если (USelection* const SelectedComponents = ConstructionScenePtr->GetSelectedComponents())
901           Вызывает SelectedComponents->Select(DynamicMeshComponents[0])
907     Если (SelectedNode)
909       Вызывает StartToolForSelectedNode(SelectedNode)
912     Записывает в bShouldRestartToolNextTick значение false
```

<a id="sym-131208"></a>

## UDataflowEditorMode::ViewportResized

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 917 · function

```
void UDataflowEditorMode::ViewportResized(FViewport * Viewport,uint32)
```

AST · строки 917–950

```
924 Если (TSharedPtr<FDataflowConstructionViewportClient> PinnedConstructionViewportClient = ConstructionViewportClient.Pin())
926   Если (PinnedConstructionViewportClient->Viewport == Viewport)
928     Если (bShouldFocusConstructionView && Viewport->GetSizeXY().X > 0 && Viewport->GetSizeXY().Y > 0)
930       Вызывает RefocusConstructionViewportClient()
931       Записывает в bShouldFocusConstructionView значение false
932       Завершает вызов без значения
939 Если (TSharedPtr<FDataflowSimulationViewportClient> PinnedSimulationViewportClient = SimulationViewportClient.Pin())
941   Если (PinnedSimulationViewportClient->Viewport == Viewport)
943     Если (bShouldFocusSimulationView && Viewport->GetSizeXY().X > 0 && Viewport->GetSizeXY().Y > 0)
945       Вызывает RefocusSimulationViewportClient()
946       Записывает в bShouldFocusSimulationView значение false
```

<a id="sym-131209"></a>

## UDataflowEditorMode::SceneBoundingBox

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 953 · function

```
FBox UDataflowEditorMode::SceneBoundingBox() const
```

AST · строки 953–966

```
955 Объявляет — const FBox DefaultFocusBox(FVector(-50, -50, 0), FVector(+50, +50, +100));
957 Объявляет — const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin();
958 Объявляет — FBox BoxToReturn = ConstructionScenePtr ? ConstructionScenePtr->GetBoundingBox() : DefaultFocusBox;
961 Если (!BoxToReturn.IsValid)
963   Записывает в BoxToReturn значение DefaultFocusBox
965 Возвращает BoxToReturn
```

<a id="sym-131210"></a>

## UDataflowEditorMode::SelectionBoundingBox

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 968 · function

```
FBox UDataflowEditorMode::SelectionBoundingBox() const
```

AST · строки 968–984

```
971 Если (GetToolManager()->HasAnyActiveTool())
973   Объявляет — UInteractiveTool* const Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse);
974   Объявляет — IInteractiveToolCameraFocusAPI* const FocusAPI = Cast<IInteractiveToolCameraFocusAPI>(Tool);
975   Если (FocusAPI && FocusAPI->SupportsWorldSpaceFocusBox())
977     Возвращает FocusAPI->GetWorldSpaceFocusBox()
983 Возвращает SceneBoundingBox()
```

<a id="sym-131211"></a>

## UDataflowEditorMode::SetConstructionViewMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 986 · function

```
void UDataflowEditorMode::SetConstructionViewMode(const FName & NewViewModeName)
```

AST · строки 986–1121

```
988 Если (NewViewModeName == ConstructionViewMode->GetName())
990   Завершает вызов без значения
993 Объявляет — const TObjectPtr<UInteractiveToolManager> ToolManager = GetInteractiveToolsContext()->ToolManager;
994 Вызывает checkf(ToolManager, TEXT("No valid ToolManager found for UDataflowEditorMode"))
996 Объявляет — const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin();
999 Записывает в bHadSingleSelectionBeforeToolShutdown значение false
1002 Объявляет — bool bToolWasShutDown = false;
1004 Если (UInteractiveTool* const ActiveTool = ToolManager->GetActiveTool(EToolSide::Left))
1006   Если (const USelection* const SelectedComponents = ConstructionScenePtr ? ConstructionScenePtr->GetSelectedComponents() : nullptr)
1008     Если (SelectedComponents->Num() == 1)
1010       Если (const UDynamicMeshComponent* const SelectedDynamicMeshComponent = Cast<UDynamicMeshComponent>(SelectedComponents->GetSelectedObject(0)))
1012         Если (ConstructionScenePtr->GetDynamicMeshComponents().Contains(SelectedDynamicMeshComponent))
1014           Записывает в bHadSingleSelectionBeforeToolShutdown значение true
1020   Объявляет — const UInteractiveToolBuilder* const ActiveToolBuilder = ToolManager->GetActiveToolBuilder(EToolSide::Left);
1021   Вызывает checkf(ActiveToolBuilder, TEXT("Found active tool with no active tool builder"))
1023   Объявляет — bool bToolCanHandleStateChange = false;
1025   Если (const IDataflowEditorToolBuilder* const DataflowToolBuilder = Cast<IDataflowEditorToolBuilder>(ActiveToolBuilder))
1027     Объявляет — FToolBuilderState SceneState;
1028     Вызывает ToolManager->GetContextQueriesAPI()->GetCurrentSelectionState(SceneState)
1029     Записывает в bToolCanHandleStateChange значение DataflowToolBuilder->CanSceneStateChange(ActiveTool, SceneState)
1032   Если (!bToolCanHandleStateChange)
1034     Вызывает ToolManager->PostActiveToolShutdownRequest(ActiveTool, EToolShutdownType::Accept)
1035     Записывает в bToolWasShutDown значение true
1039 Объявляет — const UE::Dataflow::FRenderingViewModeFactory& ViewModes = UE::Dataflow::FRenderingViewModeFactory::GetInstance();
1040 Объявляет — const UE::Dataflow::IDataflowConstructionViewMode* const NewMode = ViewModes.GetViewMode(NewViewModeName);
1041 Если (!NewMode)
1043   Вызывает UE_LOGF(LogChaos, Warning, "Warning : Unknown rendering view mode: %ls", *NewViewModeName.ToString())
1044   Завершает вызов без значения
1049 Записывает в ConstructionViewMode значение NewMode
1050 Если (ConstructionScenePtr)
1052   Вызывает ConstructionScenePtr->GetEditorContent()->SetConstructionViewMode(ConstructionViewMode)
1053   Вызывает ConstructionScenePtr->UpdateConstructionScene()
1056 Объявляет — const TSharedPtr<FDataflowConstructionViewportClient> VC = ConstructionViewportClient.Pin();
1057 Если (VC.IsValid())
1059   Вызывает VC->SetConstructionViewMode(ConstructionViewMode)
1063 Вызывает FirstTimeFocusConstructionViewport()
1066 Если (bToolWasShutDown)
1069   Записывает в bShouldRestartToolNextTick значение true
1071 Иначе
1071   Если (UInteractiveTool* const ActiveTool = ToolManager->GetActiveTool(EToolSide::Left))
1078     Если (bHadSingleSelectionBeforeToolShutdown)
1080       Объявляет — const TArray<TObjectPtr<UDynamicMeshComponent>> DynamicMeshComponents = ConstructionScenePtr ? ConstructionScenePtr->GetDynamicMeshComponents() : TArray<TObjectPtr<UDynamicMeshComponent>>();
1081       Если (DynamicMeshComponents.Num() == 1)
1083         Если (USelection* const SelectedComponents = ConstructionScenePtr->GetSelectedComponents())
1085           Вызывает SelectedComponents->Select(DynamicMeshComponents[0])
1091     Объявляет — UInteractiveToolBuilder* const ActiveToolBuilder = ToolManager->GetActiveToolBuilder(EToolSide::Left);
1092     Вызывает checkf(ActiveToolBuilder, TEXT("Found active tool with no active tool builder"))
1094     Если (IDataflowEditorToolBuilder* const DataflowToolBuilder = Cast<IDataflowEditorToolBuilder>(ActiveToolBuilder))
1096       Объявляет — FToolBuilderState SceneState;
1097       Вызывает ToolManager->GetContextQueriesAPI()->GetCurrentSelectionState(SceneState)
1098       Вызывает DataflowToolBuilder->SceneStateChanged(ActiveTool, SceneState)
1102 Если (const TObjectPtr<const UDataflowEdNode> SelectedDataflowEdNode = GetSelectedNode())
1104   Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetDataflowEditorContent())
1106     Объявляет — TArray<FName> ViewModesForNode;
1107     Вызывает UE::Dataflow::GetViewModesForNode(*SelectedDataflowEdNode, *EditorContent, ViewModesForNode)
1109     Если (ViewModesForNode.Contains(NewViewModeName))
1111       Вызывает ViewModesForNode.Sort([](const FName& A, const FName& B) { return A.FastLess(B); })
1116       Записывает в NodeViewModeHistory.FindOrAdd(ViewModesForNode) значение NewViewModeName
```

<a id="sym-131212"></a>

## UDataflowEditorMode::SetConstructionViewMode::__anon3cc4cd390702

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1112 · function

```
UDataflowEditorMode::SetConstructionViewMode::__anon3cc4cd390702(const FName& A, const FName& B)
```

Лямбда AST · строки 1112–1114

```
1111 Захват лямбды — []
1113 Возвращает A.FastLess(B)
```

<a id="sym-131213"></a>

## UDataflowEditorMode::SetConstructionViewModeForNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1123 · function

```
void UDataflowEditorMode::SetConstructionViewModeForNode(const UDataflowEdNode * Node)
```

AST · строки 1123–1180

```
1125 Объявляет — const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin();
1126 Объявляет — const TObjectPtr<UDataflowBaseContent> EditorContent = ConstructionScenePtr ? ConstructionScenePtr->GetEditorContent() : nullptr;
1127 Если (Node && EditorContent)
1130   Объявляет — auto FindRecentViewMode = [this, &Node, &EditorContent](FName& OutViewModeName) -> bool { TArray<FName> ViewModesForNode; UE::Dataflow::GetViewModesForNode(*Node, *EditorContent, ViewModesForNode); if (const FName* const FoundViewMode = FindRecentlyUsedViewMode(ViewModesForNode)) { OutViewModeName = *FoundViewMode; return true; } return false; };
1145   Объявляет — auto FindAnyValidViewMode = [this, &Node, &EditorContent](FName& OutViewModeName) -> bool { for (const TPair<FName, TUniquePtr<UE::Dataflow::IDataflowConstructionViewMode>>& ViewMode : UE::Dataflow::FRenderingViewModeFactory::GetInstance().GetViewModes()) { check(ViewMode.Value.IsValid()); const bool bCanRender = UE::Dataflow::IsViewModeSupported(*Node, *EditorContent, *ViewMode.Value); if (bCanRender) { OutViewModeName = ViewMode.Key; return true; } } return false; };
1161   Объявляет — FName NewViewMode;
1162   Если (FindRecentViewMode(NewViewMode))
1164     Вызывает SetConstructionViewMode(NewViewMode)
1166   Иначе
1166     Если (UE::Dataflow::IsViewModeSupported(*Node, *EditorContent, *GetConstructionViewMode()))
1170     Иначе
1170       Если (FindAnyValidViewMode(NewViewMode))
1172         Вызывает SetConstructionViewMode(NewViewMode)
1174       Иначе
1177         Вызывает SetConstructionViewMode(UE::Dataflow::FDataflowConstruction3DViewMode::Name)
```

<a id="sym-131214"></a>

## UDataflowEditorMode::SetConstructionViewModeForNode::__anon3cc4cd390802

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1132 · function

```
bool UDataflowEditorMode::SetConstructionViewModeForNode::__anon3cc4cd390802(FName& OutViewModeName)
```

Лямбда AST · строки 1132–1142

```
1131 Захват лямбды — [this, &Node, &EditorContent]
1133 Объявляет — TArray<FName> ViewModesForNode;
1134 Вызывает UE::Dataflow::GetViewModesForNode(*Node, *EditorContent, ViewModesForNode)
1136 Если (const FName* const FoundViewMode = FindRecentlyUsedViewMode(ViewModesForNode))
1138   Записывает в OutViewModeName значение *FoundViewMode
1139   Возвращает true
1141 Возвращает false
```

<a id="sym-131215"></a>

## UDataflowEditorMode::SetConstructionViewModeForNode::__anon3cc4cd390902

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1147 · function

```
bool UDataflowEditorMode::SetConstructionViewModeForNode::__anon3cc4cd390902(FName& OutViewModeName)
```

Лямбда AST · строки 1147–1159

```
1146 Захват лямбды — [this, &Node, &EditorContent]
1148 Перебор — for (const TPair<FName, TUniquePtr<UE::Dataflow::IDataflowConstructionViewMode>>& ViewMode : UE::Dataflow::FRenderingViewModeFactory::GetInstance().GetViewModes())
1150   Вызывает check(ViewMode.Value.IsValid())
1151   Объявляет — const bool bCanRender = UE::Dataflow::IsViewModeSupported(*Node, *EditorContent, *ViewMode.Value);
1152   Если (bCanRender)
1154     Записывает в OutViewModeName значение ViewMode.Key
1155     Возвращает true
1158 Возвращает false
```

<a id="sym-131216"></a>

## UDataflowEditorMode::GetConstructionViewMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1183 · function

```
const UE::Dataflow::IDataflowConstructionViewMode * UDataflowEditorMode::GetConstructionViewMode() const
```

AST · строки 1183–1186

```
1185 Возвращает ConstructionViewMode
```

<a id="sym-131217"></a>

## UDataflowEditorMode::CanChangeConstructionViewModeTo

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1188 · function

```
bool UDataflowEditorMode::CanChangeConstructionViewModeTo(const FName & NewViewModeName) const
```

AST · строки 1188–1234

```
1190 Если (!GetToolManager()->HasActiveTool(EToolSide::Left))
1192   Если (const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin())
1194     Если (const TObjectPtr<UDataflowBaseContent> EditorContent = GetDataflowEditorContent())
1196       Если (const TObjectPtr<UDataflowEdNode> SelectedDataflowEdNode = EditorContent->GetSelectedNode())
1198         Если (const UE::Dataflow::IDataflowConstructionViewMode* const ViewMode = UE::Dataflow::FRenderingViewModeFactory::GetInstance().GetViewMode(NewViewModeName))
1200           Если (UE::Dataflow::IsViewModeSupported(*SelectedDataflowEdNode, *EditorContent, *ViewMode))
1202             Возвращает true
1208   Возвращает false
1213 Объявляет — const UInteractiveToolBuilder* const ActiveToolBuilder = GetToolManager()->GetActiveToolBuilder(EToolSide::Left);
1214 Вызывает checkf(ActiveToolBuilder, TEXT("No Active Tool Builder found despite having an Active Tool"))
1216 Если (const IDataflowEditorToolBuilder* const DataflowToolBuilder = Cast<const IDataflowEditorToolBuilder>(ActiveToolBuilder))
1218   Объявляет — const UEditorInteractiveToolsContext* const ConstructionToolsContext = GetInteractiveToolsContext();
1219   Вызывает checkf(ConstructionToolsContext, TEXT("No Tools Context found in Dataflow Editor"))
1221   Объявляет — const UDataflowContextObject* const DataflowContextObject = ConstructionToolsContext->ContextObjectStore->FindContext<UDataflowContextObject>();
1222   Вызывает checkf(DataflowContextObject, TEXT("No Dataflow Context Object found in ContextObjectStore, despite having an Active Tool. This should have been created by the time a tool is activated"))
1224   Объявляет — TArray<const UE::Dataflow::IDataflowConstructionViewMode*> SupportedViewModes;
1225   Вызывает DataflowToolBuilder->GetSupportedConstructionViewModes(*DataflowContextObject, SupportedViewModes)
1227   Если (const UE::Dataflow::IDataflowConstructionViewMode* const NewViewMode = UE::Dataflow::FRenderingViewModeFactory::GetInstance().GetViewMode(NewViewModeName))
1229     Возвращает SupportedViewModes.Contains(NewViewMode)
1233 Возвращает false
```

<a id="sym-131218"></a>

## UDataflowEditorMode::ToggleConstructionViewWireframe

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1237 · function

```
void UDataflowEditorMode::ToggleConstructionViewWireframe()
```

AST · строки 1237–1245

```
1239 Вызывает check(false)
1240 Записывает в bConstructionViewWireframe значение !bConstructionViewWireframe
1241 Если (const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin())
1243   Вызывает ConstructionScenePtr->UpdateConstructionScene()
```

<a id="sym-131219"></a>

## UDataflowEditorMode::CanSetConstructionViewWireframeActive

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1247 · function

```
bool UDataflowEditorMode::CanSetConstructionViewWireframeActive() const
```

AST · строки 1247–1260

```
1249 Если (!GetToolManager()->HasActiveTool(EToolSide::Left))
1251   Возвращает true
1254 Объявляет — const UInteractiveToolBuilder* const ActiveToolBuilder = GetToolManager()->GetActiveToolBuilder(EToolSide::Left);
1255 Вызывает checkf(ActiveToolBuilder, TEXT("No Active Tool Builder found despite having an Active Tool"))
1257 Объявляет — const IDataflowEditorToolBuilder* const DataflowToolBuilder = Cast<const IDataflowEditorToolBuilder>(ActiveToolBuilder);
1258 Вызывает checkf(DataflowToolBuilder, TEXT("Cloth Editor has an active Tool Builder that does not implement IDataflowEditorToolBuilder"))
1259 Возвращает DataflowToolBuilder->CanSetConstructionViewWireframeActive()
```

<a id="sym-131220"></a>

## UDataflowEditorMode::SetConstructionViewportClient

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1262 · function

```
void UDataflowEditorMode::SetConstructionViewportClient(TWeakPtr<FDataflowConstructionViewportClient,ESPMode::ThreadSafe> InViewportClient)
```

AST · строки 1262–1272

```
1264 Записывает в ConstructionViewportClient значение InViewportClient
1266 Объявляет — TSharedPtr<FDataflowConstructionViewportClient> VC = ConstructionViewportClient.Pin();
1267 Если (VC.IsValid())
1269   Вызывает VC->SetConstructionViewMode(ConstructionViewMode)
1270   Вызывает VC->SetToolCommandList(ToolCommandList)
```

<a id="sym-131221"></a>

## UDataflowEditorMode::SetSimulationViewportClient

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1274 · function

```
void UDataflowEditorMode::SetSimulationViewportClient(TWeakPtr<FDataflowSimulationViewportClient,ESPMode::ThreadSafe> InViewportClient)
```

Выполняет присваивание SimulationViewportClient из InViewportClient. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1274–1277

```
1276 Записывает в SimulationViewportClient значение InViewportClient
```

<a id="sym-131222"></a>

## UDataflowEditorMode::InitializeContextObject

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1279 · function

```
void UDataflowEditorMode::InitializeContextObject()
```

AST · строки 1279–1296

```
1281 Объявляет — const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin();
1282 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = ConstructionScenePtr ? ConstructionScenePtr->GetEditorContent() : nullptr)
1284   Объявляет — const UEditorInteractiveToolsContext* const ConstructionToolsContext = GetInteractiveToolsContext();
1286   Объявляет — UDataflowContextObject* ContextObject = ConstructionToolsContext->ContextObjectStore->FindContext<UDataflowContextObject>();
1287   Если (!ContextObject)
1289     Записывает в ContextObject значение EditorContent
1290     Вызывает ConstructionToolsContext->ContextObjectStore->AddContextObject(ContextObject)
1293   Вызывает check(ContextObject)
1294   Вызывает ContextObject->SetConstructionViewMode(ConstructionViewMode)
```

<a id="sym-131223"></a>

## UDataflowEditorMode::DeleteContextObject

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1298 · function

```
void UDataflowEditorMode::DeleteContextObject()
```

AST · строки 1298–1305

```
1300 Объявляет — UEditorInteractiveToolsContext* const ConstructionToolsContext = GetInteractiveToolsContext();
1301 Если (UDataflowContextObject* ContextObject = ConstructionToolsContext->ContextObjectStore->FindContext<UDataflowContextObject>())
1303   Вызывает ConstructionToolsContext->ContextObjectStore->RemoveContextObject(ContextObject)
```

<a id="sym-131224"></a>

## UDataflowEditorMode::SetDataflowGraphEditor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1307 · function

```
void UDataflowEditorMode::SetDataflowGraphEditor(TSharedPtr<SDataflowGraphEditor> InGraphEditor)
```

AST · строки 1307–1318

```
1309 Если (InGraphEditor)
1311   Записывает в DataflowGraphEditor значение InGraphEditor
1312   Вызывает InitializeContextObject()
1314 Иначе
1316   Вызывает DeleteContextObject()
```

<a id="sym-131225"></a>

## UDataflowEditorMode::GetSelectedNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1320 · function

```
TObjectPtr<UDataflowEdNode> UDataflowEditorMode::GetSelectedNode() const
```

AST · строки 1320–1327

```
1322 Если (TObjectPtr<UDataflowBaseContent> EditorContent = GetDataflowEditorContent())
1324   Возвращает EditorContent->GetSelectedNode()
1326 Возвращает nullptr
```

<a id="sym-131226"></a>

## UDataflowEditorMode::GetSelectedNodeTypeName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1329 · function

```
FName UDataflowEditorMode::GetSelectedNodeTypeName() const
```

AST · строки 1329–1339

```
1331 Если (TObjectPtr<UDataflowEdNode> SelectedNode = GetSelectedNode())
1333   Если (const TSharedPtr<const FDataflowNode> DataflowNode = SelectedNode->GetDataflowNode())
1335     Возвращает DataflowNode->GetType()
1338 Возвращает NAME_None
```

<a id="sym-131227"></a>

## UDataflowEditorMode::StartToolForSelectedNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1341 · function

```
void UDataflowEditorMode::StartToolForSelectedNode(const UObject * SelectedNode)
```

AST · строки 1341–1351

```
1343 Если (const UDataflowEdNode* const EdNode = Cast<UDataflowEdNode>(SelectedNode))
1345   Если (const TSharedPtr<const FDataflowNode> DataflowNode = EdNode->GetDataflowNode())
1347     Объявляет — const FName DataflowNodeType = DataflowNode->GetType();
1348     Записывает в NodeTypeForPendingToolStart значение DataflowNodeType
```

<a id="sym-131228"></a>

## UDataflowEditorMode::ShutdownActiveToolIfNeeded

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1353 · function

```
void UDataflowEditorMode::ShutdownActiveToolIfNeeded(EToolShutdownType ShutdownType)
```

AST · строки 1353–1370

```
1355 Объявляет — UEditorInteractiveToolsContext* const ToolsContext = GetInteractiveToolsContext();
1356 Вызывает checkf(ToolsContext, TEXT("No valid ToolsContext found for UDataflowEditorMode"))
1358 Объявляет — UInteractiveToolManager* const ToolManager = ToolsContext->ToolManager;
1359 Вызывает checkf(ToolManager, TEXT("ToolsContext doesn't have a valid ToolManager"))
1361 Если (UInteractiveTool* const ActiveTool = ToolManager->GetActiveTool(EToolSide::Left))
1364   Если (ShutdownType == EToolShutdownType::Accept && !ToolsContext->CanAcceptActiveTool())
1366     Записывает в ShutdownType значение EToolShutdownType::Completed
1368   Вызывает ToolManager->PostActiveToolShutdownRequest(ActiveTool, ShutdownType)
```

<a id="sym-131229"></a>

## UDataflowEditorMode::OnDataflowNodeDeleted

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1372 · function

```
void UDataflowEditorMode::OnDataflowNodeDeleted(const TSet<UObject * > & DeletedNodes)
```

AST · строки 1372–1378

```
1374 Объявляет — UEditorInteractiveToolsContext* const ToolsContext = GetInteractiveToolsContext();
1375 Вызывает checkf(ToolsContext, TEXT("No valid ToolsContext found for UDataflowEditorMode"))
1376 Объявляет — const bool bCanCancel = ToolsContext->CanCancelActiveTool();
1377 Вызывает ToolsContext->EndTool(bCanCancel ? EToolShutdownType::Cancel : EToolShutdownType::Completed)
```

<a id="sym-131230"></a>

## UDataflowEditorMode::IsAnyNodeSelected

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1380 · function

```
bool UDataflowEditorMode::IsAnyNodeSelected() const
```

AST · строки 1380–1383

```
1382 Возвращает (GetSelectedNode() != nullptr)
```

<a id="sym-131231"></a>

## UDataflowEditorMode::GetSingleSelectedNodeWithOutputType

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1385 · function

```
UEdGraphNode * UDataflowEditorMode::GetSingleSelectedNodeWithOutputType(const FName & SelectedNodeOutputTypeName) const
```

AST · строки 1385–1401

```
1387 Если (TObjectPtr<UDataflowEdNode> SelectedDataflowEdNode = GetSelectedNode())
1389   Если (TSharedPtr<const FDataflowNode> SelectedDataflowNode = SelectedDataflowEdNode->GetDataflowNode())
1391     Перебор — for (const FDataflowOutput* const Output : SelectedDataflowNode->GetOutputs())
1393       Если (Output->GetType() == SelectedNodeOutputTypeName)
1395         Возвращает SelectedDataflowEdNode
1400 Возвращает nullptr
```

<a id="sym-131232"></a>

## UDataflowEditorMode::CreateNewNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1403 · function

```
UEdGraphNode * UDataflowEditorMode::CreateNewNode(const FName & NewNodeTypeName)
```

AST · строки 1403–1423

```
1405 Если (const TObjectPtr<UDataflowBaseContent> EditorContent = GetDataflowEditorContent())
1407   Если (TObjectPtr<const UDataflowEdNode> SelectedNode = EditorContent->GetSelectedNode())
1409     Если (const TObjectPtr<UDataflow>& DataflowGraph = EditorContent->GetDataflowAsset())
1411       Объявляет — const TSharedPtr<FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode> NodeAction = FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::CreateAction(DataflowGraph, NewNodeTypeName);
1413       Объявляет — constexpr UEdGraphPin* FromPin = nullptr;
1414       Объявляет — constexpr bool bSelectNewNode = true;
1416       Объявляет — const FVector2f Location = SelectedNode->GetPosition() + FVector2f(250, 0);
1418       Возвращает NodeAction->PerformAction(DataflowGraph, FromPin, Location, bSelectNewNode)
1422 Возвращает nullptr
```

<a id="sym-131233"></a>

## UDataflowEditorMode::CreateAndConnectNewNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1426 · function

```
UEdGraphNode * UDataflowEditorMode::CreateAndConnectNewNode(const FName & NewNodeTypeName,UEdGraphNode & UpstreamNode,const FName & ConnectionTypeName,const FName & NewNodeConnectionName)
```

AST · строки 1426–1500

```
1428 Объявляет — const TSharedPtr<FDataflowConstructionScene> ConstructionScenePtr = ConstructionScene.Pin();
1429 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = ConstructionScenePtr ? ConstructionScenePtr->GetEditorContent() : nullptr)
1431   Если (const TObjectPtr<UDataflow>& DataflowGraph = EditorContent->GetDataflowAsset())
1435     Объявляет — UEdGraphPin* UpstreamNodeOutputPin = nullptr;
1436     Объявляет — TArray<UEdGraphPin*> ExistingNodeInputPins;
1438     Объявляет — const UDataflowEdNode* const UpstreamDataflowEdNode = CastChecked<UDataflowEdNode>(&UpstreamNode);
1439     Объявляет — const TSharedPtr<const FDataflowNode> UpstreamDataflowNode = UpstreamDataflowEdNode->GetDataflowNode();
1441     Перебор — for (const FDataflowOutput* const Output : UpstreamDataflowNode->GetOutputs())
1443       Если (Output->GetType() == ConnectionTypeName)
1445         Записывает в UpstreamNodeOutputPin значение UpstreamDataflowEdNode->FindPin(*Output->GetName().ToString(), EGPD_Output)
1446         Записывает в ExistingNodeInputPins значение UpstreamNodeOutputPin->LinkedTo
1447         Выходит из ближайшего цикла или switch — break;
1453     Объявляет — UEdGraphNode* const NewEdNode = CreateNewNode(NewNodeTypeName);
1454     Вызывает checkf(NewEdNode, TEXT("Failed to create a new node in the DataflowGraph"))
1456     Объявляет — UDataflowEdNode* const NewDataflowEdNode = CastChecked<UDataflowEdNode>(NewEdNode);
1457     Объявляет — const TSharedPtr<FDataflowNode> NewDataflowNode = NewDataflowEdNode->GetDataflowNode();
1461     Если (UpstreamNodeOutputPin)
1463       Объявляет — UEdGraphPin* NewNodeInputPin = nullptr;
1464       Перебор — for (const FDataflowInput* const NewNodeInput : NewDataflowNode->GetInputs())
1466         Если (NewNodeInput->GetType() == ConnectionTypeName && NewNodeInput->GetName() == NewNodeConnectionName)
1468           Записывает в NewNodeInputPin значение NewDataflowEdNode->FindPin(*NewNodeInput->GetName().ToString(), EGPD_Input)
1472       Объявляет — UEdGraphPin* NewNodeOutputPin = nullptr;
1473       Перебор — for (const FDataflowOutput* const NewNodeOutput : NewDataflowNode->GetOutputs())
1475         Если (NewNodeOutput->GetType() == ConnectionTypeName && NewNodeOutput->GetName() == NewNodeConnectionName)
1477           Записывает в NewNodeOutputPin значение NewDataflowEdNode->FindPin(*NewNodeOutput->GetName().ToString(), EGPD_Output)
1478           Выходит из ближайшего цикла или switch — break;
1482       Вызывает check(NewNodeInputPin)
1483       Вызывает check(NewNodeOutputPin)
1485       Вызывает DataflowGraph->GetSchema()->TryCreateConnection(UpstreamNodeOutputPin, NewNodeInputPin)
1487       Перебор — for (UEdGraphPin* DownstreamInputPin : ExistingNodeInputPins)
1489         Вызывает DataflowGraph->GetSchema()->TryCreateConnection(NewNodeOutputPin, DownstreamInputPin)
1493     Вызывает DataflowGraph->NotifyGraphChanged()
1495     Возвращает NewEdNode
1499 Возвращает nullptr
```

<a id="sym-131234"></a>

## UDataflowEditorMode::FindRecentlyUsedViewMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1502 · function

```
const FName * UDataflowEditorMode::FindRecentlyUsedViewMode(const TArray<FName> & AvailableViewModes) const
```

AST · строки 1502–1510

```
1504 Объявляет — TArray<FName> Key = AvailableViewModes;
1505 Вызывает Key.Sort([](const FName& A, const FName& B) { return A.FastLess(B); })
1509 Возвращает NodeViewModeHistory.Find(Key)
```

<a id="sym-131235"></a>

## UDataflowEditorMode::FindRecentlyUsedViewMode::__anon3cc4cd390a02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.cpp, строка 1506 · function

```
UDataflowEditorMode::FindRecentlyUsedViewMode::__anon3cc4cd390a02(const FName& A, const FName& B)
```

Лямбда AST · строки 1506–1508

```
1505 Захват лямбды — []
1507 Возвращает A.FastLess(B)
```

<a id="sym-131236"></a>

## UE::Dataflow::RegisterModeForToolManager

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 33 · prototype

```
void UE::Dataflow::RegisterModeForToolManager(FToolBuilderModeMap & InOutMap,UDataflowEditorMode * InMode)
```

[Разбор связанной реализации](symbols-0132.md#sym-131166)

Комментарий исходника

```
Insert InMode keyed by its tool manager, pruning any entries whose mode or tool manager have been GC'd.
```

<a id="sym-131237"></a>

## UE::Dataflow::FindModeForToolManager

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 36 · prototype

```
UDataflowEditorMode * UE::Dataflow::FindModeForToolManager(const FToolBuilderModeMap & InMap,const UInteractiveToolManager * ToolManager)
```

[Разбор связанной реализации](symbols-0132.md#sym-131167)

Комментарий исходника

```
Look up the mode bound to ToolManager, or nullptr if absent / stale.
```

<a id="sym-131238"></a>

## UDataflowEditorMode::UDataflowEditorMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 54 · prototype

```
UE_API UDataflowEditorMode::UDataflowEditorMode()
```

[Разбор связанной реализации](symbols-0132.md#sym-131168)

<a id="sym-131239"></a>

## UDataflowEditorMode::SetDataflowEditor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 56 · prototype

```
UE_API void UDataflowEditorMode::SetDataflowEditor(UDataflowEditor * InDataflowEditor)
```

[Разбор связанной реализации](symbols-0132.md#sym-131171)

<a id="sym-131240"></a>

## UDataflowEditorMode::GetConstructionViewportClient

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 57 · function

```
TWeakPtr<FDataflowConstructionViewportClient,ESPMode::ThreadSafe> UDataflowEditorMode::GetConstructionViewportClient()
```

AST · строки 57–57

```
57 Возвращает ConstructionViewportClient
```

<a id="sym-131241"></a>

## UDataflowEditorMode::SceneBoundingBox

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 62 · prototype

```
UE_API FBox UDataflowEditorMode::SceneBoundingBox() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131209)

Комментарий исходника

```
Gets the scene bounding box
```

<a id="sym-131242"></a>

## UDataflowEditorMode::SelectionBoundingBox

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 65 · prototype

```
UE_API FBox UDataflowEditorMode::SelectionBoundingBox() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131210)

Комментарий исходника

```
Bounding box for selected rest space mesh components
```

<a id="sym-131243"></a>

## UDataflowEditorMode::GetToolTargetRequirements

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 70 · prototype

```
UE_API const FToolTargetTypeRequirements & UDataflowEditorMode::GetToolTargetRequirements()
```

[Разбор связанной реализации](symbols-0132.md#sym-131169)

Комментарий исходника

```
Gets the tool target requirements for the mode.
```

<a id="sym-131244"></a>

## UDataflowEditorMode::SetConstructionViewMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 75 · prototype

```
UE_API void UDataflowEditorMode::SetConstructionViewMode(const FName & NewViewModeName)
```

[Разбор связанной реализации](symbols-0132.md#sym-131211)

Комментарий исходника

```
Construction View Mode
```

<a id="sym-131245"></a>

## UDataflowEditorMode::SetConstructionViewModeForNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 76 · prototype

```
UE_API void UDataflowEditorMode::SetConstructionViewModeForNode(const UDataflowEdNode * Node)
```

[Разбор связанной реализации](symbols-0132.md#sym-131213)

<a id="sym-131246"></a>

## UDataflowEditorMode::GetConstructionViewMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 78 · prototype

```
UE_API const UE::Dataflow::IDataflowConstructionViewMode * UDataflowEditorMode::GetConstructionViewMode() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131216)

<a id="sym-131247"></a>

## UDataflowEditorMode::CanChangeConstructionViewModeTo

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 79 · prototype

```
UE_API bool UDataflowEditorMode::CanChangeConstructionViewModeTo(const FName & NewViewModeName) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131217)

<a id="sym-131248"></a>

## UDataflowEditorMode::ToggleConstructionViewWireframe

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 81 · prototype

```
UE_API void UDataflowEditorMode::ToggleConstructionViewWireframe()
```

[Разбор связанной реализации](symbols-0132.md#sym-131218)

<a id="sym-131249"></a>

## UDataflowEditorMode::CanSetConstructionViewWireframeActive

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 82 · prototype

```
UE_API bool UDataflowEditorMode::CanSetConstructionViewWireframeActive() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131219)

<a id="sym-131250"></a>

## UDataflowEditorMode::IsConstructionViewWireframeActive

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 83 · function

```
bool UDataflowEditorMode::IsConstructionViewWireframeActive() const
```

AST · строки 83–86

```
85 Возвращает bConstructionViewWireframe
```

<a id="sym-131251"></a>

## UDataflowEditorMode::SetDataflowConstructionScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 89 · prototype

```
UE_API void UDataflowEditorMode::SetDataflowConstructionScene(TWeakPtr<FDataflowConstructionScene> InConstructionScene)
```

[Разбор связанной реализации](symbols-0132.md#sym-131196)

Комментарий исходника

```
Set the construction scene to store the dynamic meshes generated by the tools
```

<a id="sym-131252"></a>

## UDataflowEditorMode::GetDataflowConstructionScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 90 · function

```
const TWeakPtr<FDataflowConstructionScene> & UDataflowEditorMode::GetDataflowConstructionScene()
```

Границы Ctags · строки 90–90

```
90 Возвращает ConstructionScene
```

<a id="sym-131253"></a>

## UDataflowEditorMode::GetDataflowConstructionScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 91 · function

```
TWeakPtr<const FDataflowConstructionScene> UDataflowEditorMode::GetDataflowConstructionScene() const
```

AST · строки 91–91

```
91 Возвращает ConstructionScene
```

<a id="sym-131254"></a>

## UDataflowEditorMode::SetDataflowSimlationScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 94 · function

```
void UDataflowEditorMode::SetDataflowSimlationScene(TWeakPtr<FDataflowSimulationScene> InSimulationScene)
```

Выполняет присваивание SimulationScene из InSimulationScene. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–94

```
94 Записывает в SimulationScene значение InSimulationScene
```

<a id="sym-131255"></a>

## UDataflowEditorMode::GetDataflowSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 95 · function

```
const TWeakPtr<FDataflowSimulationScene> & UDataflowEditorMode::GetDataflowSimulationScene()
```

Границы Ctags · строки 95–95

```
95 Возвращает SimulationScene
```

<a id="sym-131256"></a>

## UDataflowEditorMode::GetDataflowSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 96 · function

```
TWeakPtr<const FDataflowSimulationScene> UDataflowEditorMode::GetDataflowSimulationScene() const
```

AST · строки 96–96

```
96 Возвращает SimulationScene
```

<a id="sym-131257"></a>

## UDataflowEditorMode::SetDataflowGraphEditor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 99 · prototype

```
UE_API void UDataflowEditorMode::SetDataflowGraphEditor(TSharedPtr<SDataflowGraphEditor> DataflowGraphEditor)
```

[Разбор связанной реализации](symbols-0132.md#sym-131224)

Комментарий исходника

```
Set the data flow graph editor to create nodes once the tools have ended
```

<a id="sym-131258"></a>

## UDataflowEditorMode::GetActiveToolsContext

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 101 · function

```
TObjectPtr<UEditorInteractiveToolsContext> UDataflowEditorMode::GetActiveToolsContext()
```

AST · строки 101–104

```
103 Возвращает ActiveToolsContext
```

<a id="sym-131259"></a>

## UDataflowEditorMode::StartToolForSelectedNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 106 · prototype

```
UE_API void UDataflowEditorMode::StartToolForSelectedNode(const UObject * SelectedNode)
```

[Разбор связанной реализации](symbols-0132.md#sym-131227)

<a id="sym-131260"></a>

## UDataflowEditorMode::ShutdownActiveToolIfNeeded

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 107 · prototype

```
UE_API void UDataflowEditorMode::ShutdownActiveToolIfNeeded(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0132.md#sym-131228)

<a id="sym-131261"></a>

## UDataflowEditorMode::SetInputFocusOnConstructionViewport

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 109 · prototype

```
UE_API void UDataflowEditorMode::SetInputFocusOnConstructionViewport()
```

[Разбор связанной реализации](symbols-0132.md#sym-131203)

<a id="sym-131262"></a>

## UDataflowEditorMode::FindRecentlyUsedViewMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 115 · prototype

```
UE_API const FName * UDataflowEditorMode::FindRecentlyUsedViewMode(const TArray<FName> & AvailableViewModes) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131234)

Комментарий исходника

```
Each node has a set of view modes it can use. For each distinct set of available view modes, we store the last mode that the user has chosen.
 Use this function to find the most recently used view mode for nodes having the same set of available modes. 
Returns nullptr if there is nothing stored for the input set of modes
```

<a id="sym-131263"></a>

## UDataflowEditorMode::IsAnyNodeSelected

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 117 · prototype

```
UE_API bool UDataflowEditorMode::IsAnyNodeSelected() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131230)

<a id="sym-131264"></a>

## UDataflowEditorMode::GetSelectedNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 118 · prototype

```
UE_API TObjectPtr<UDataflowEdNode> UDataflowEditorMode::GetSelectedNode() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131225)

<a id="sym-131265"></a>

## UDataflowEditorMode::GetSelectedNodeTypeName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 119 · prototype

```
UE_API FName UDataflowEditorMode::GetSelectedNodeTypeName() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131226)

<a id="sym-131266"></a>

## UDataflowEditorMode::GetUserMessage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 121 · function

```
UE_API FText UDataflowEditorMode::GetUserMessage() const
```

AST · строки 121–121

```
121 Возвращает UserMessage
```

<a id="sym-131267"></a>

## UDataflowEditorMode::HasUserMessage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 122 · function

```
UE_API bool UDataflowEditorMode::HasUserMessage() const
```

AST · строки 122–122

```
122 Возвращает !UserMessage.IsEmpty()
```

<a id="sym-131268"></a>

## UDataflowEditorMode::Enter

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 129 · prototype

```
UE_API void UDataflowEditorMode::Enter()
```

[Разбор связанной реализации](symbols-0132.md#sym-131170)

Комментарий исходника

```
UEdMode
```

<a id="sym-131269"></a>

## UDataflowEditorMode::Exit

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 130 · prototype

```
UE_API void UDataflowEditorMode::Exit()
```

[Разбор связанной реализации](symbols-0132.md#sym-131195)

<a id="sym-131270"></a>

## UDataflowEditorMode::ModeTick

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 131 · prototype

```
UE_API void UDataflowEditorMode::ModeTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0132.md#sym-131207)

<a id="sym-131271"></a>

## UDataflowEditorMode::ShouldToolStartBeAllowed

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 132 · prototype

```
UE_API bool UDataflowEditorMode::ShouldToolStartBeAllowed(const FString & ToolIdentifier) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131185)

<a id="sym-131272"></a>

## UDataflowEditorMode::OnToolStarted

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 133 · prototype

```
UE_API void UDataflowEditorMode::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0132.md#sym-131188)

<a id="sym-131273"></a>

## UDataflowEditorMode::OnToolEnded

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 134 · prototype

```
UE_API void UDataflowEditorMode::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0132.md#sym-131189)

<a id="sym-131274"></a>

## UDataflowEditorMode::CreateToolkit

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 135 · prototype

```
UE_API void UDataflowEditorMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-0132.md#sym-131186)

<a id="sym-131275"></a>

## UDataflowEditorMode::BindCommands

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 136 · prototype

```
UE_API void UDataflowEditorMode::BindCommands()
```

[Разбор связанной реализации](symbols-0132.md#sym-131190)

<a id="sym-131276"></a>

## UDataflowEditorMode::AddToolTargetFactories

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 140 · prototype

```
UE_API void UDataflowEditorMode::AddToolTargetFactories()
```

[Разбор связанной реализации](symbols-0132.md#sym-131172)

Комментарий исходника

```
UBaseCharacterFXEditorMode
```

<a id="sym-131277"></a>

## UDataflowEditorMode::RegisterTools

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 141 · prototype

```
UE_API void UDataflowEditorMode::RegisterTools()
```

[Разбор связанной реализации](symbols-0132.md#sym-131184)

<a id="sym-131278"></a>

## UDataflowEditorMode::CreateToolTargets

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 142 · prototype

```
UE_API void UDataflowEditorMode::CreateToolTargets(const TArray<TObjectPtr<UObject>> & AssetsIn)
```

[Разбор связанной реализации](symbols-0132.md#sym-131198)

<a id="sym-131279"></a>

## UDataflowEditorMode::InitializeTargets

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 143 · prototype

```
UE_API void UDataflowEditorMode::InitializeTargets(const TArray<TObjectPtr<UObject>> & AssetsIn)
```

[Разбор связанной реализации](symbols-0132.md#sym-131205)

<a id="sym-131280"></a>

## UDataflowEditorMode::RegisterDataflowTool

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 146 · prototype

```
UE_API void UDataflowEditorMode::RegisterDataflowTool(TSharedPtr<FUICommandInfo> UICommand,FString ToolIdentifier,UInteractiveToolBuilder * Builder,UEditorInteractiveToolsContext * const ToolsContext,EToolsContextScope ToolScope=EToolsContextScope::Default)
```

[Разбор связанной реализации](symbols-0132.md#sym-131173)

Комментарий исходника

```
Use this function to register tools rather than UEdMode::RegisterTool() because we need to specify the ToolsContext
```

<a id="sym-131281"></a>

## UDataflowEditorMode::AddNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 153 · prototype

```
UE_API void UDataflowEditorMode::AddNode(FName NewNodeType)
```

[Разбор связанной реализации](symbols-0132.md#sym-131181)

Комментарий исходника

```
Functions for quickly adding a node to the graph, e.g. when triggered by a toolbar button
```

<a id="sym-131282"></a>

## UDataflowEditorMode::CanAddNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 154 · prototype

```
UE_API bool UDataflowEditorMode::CanAddNode(FName NewNodeType) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131182)

<a id="sym-131283"></a>

## UDataflowEditorMode::SetSimulationViewportClient

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 156 · prototype

```
UE_API void UDataflowEditorMode::SetSimulationViewportClient(TWeakPtr<FDataflowSimulationViewportClient,ESPMode::ThreadSafe>)
```

[Разбор связанной реализации](symbols-0132.md#sym-131221)

<a id="sym-131284"></a>

## UDataflowEditorMode::RefocusSimulationViewportClient

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 157 · prototype

```
UE_API void UDataflowEditorMode::RefocusSimulationViewportClient()
```

[Разбор связанной реализации](symbols-0132.md#sym-131201)

<a id="sym-131285"></a>

## UDataflowEditorMode::FirstTimeFocusSimulationViewport

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 158 · prototype

```
UE_API void UDataflowEditorMode::FirstTimeFocusSimulationViewport()
```

[Разбор связанной реализации](symbols-0132.md#sym-131204)

<a id="sym-131286"></a>

## UDataflowEditorMode::SetConstructionViewportClient

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 160 · prototype

```
UE_API void UDataflowEditorMode::SetConstructionViewportClient(TWeakPtr<FDataflowConstructionViewportClient,ESPMode::ThreadSafe>)
```

[Разбор связанной реализации](symbols-0132.md#sym-131220)

<a id="sym-131287"></a>

## UDataflowEditorMode::RefocusConstructionViewportClient

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 161 · prototype

```
UE_API void UDataflowEditorMode::RefocusConstructionViewportClient()
```

[Разбор связанной реализации](symbols-0132.md#sym-131200)

<a id="sym-131288"></a>

## UDataflowEditorMode::FirstTimeFocusConstructionViewport

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 162 · prototype

```
UE_API void UDataflowEditorMode::FirstTimeFocusConstructionViewport()
```

[Разбор связанной реализации](symbols-0132.md#sym-131202)

<a id="sym-131289"></a>

## UDataflowEditorMode::IsComponentSelected

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 163 · prototype

```
UE_API bool UDataflowEditorMode::IsComponentSelected(const UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-0132.md#sym-131199)

<a id="sym-131290"></a>

## UDataflowEditorMode::OnDataflowNodeDeleted

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 164 · prototype

```
UE_API void UDataflowEditorMode::OnDataflowNodeDeleted(const TSet<UObject * > & DeletedNodes)
```

[Разбор связанной реализации](symbols-0132.md#sym-131229)

<a id="sym-131291"></a>

## UDataflowEditorMode::GetSingleSelectedNodeWithOutputType

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 170 · prototype

```
UE_API UEdGraphNode * UDataflowEditorMode::GetSingleSelectedNodeWithOutputType(const FName & SelectedNodeOutputTypeName) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131231)

Комментарий исходника

```
Return the single selected node in the Dataflow Graph Editor only if it has an output of the specified type
If there is not a single node selected, or if it does not have the specified output, return null
```

<a id="sym-131292"></a>

## UDataflowEditorMode::CreateNewNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 175 · prototype

```
UE_API UEdGraphNode * UDataflowEditorMode::CreateNewNode(const FName & NewNodeTypeName)
```

[Разбор связанной реализации](symbols-0132.md#sym-131232)

Комментарий исходника

```
Create a node with the specified type in the graph
```

<a id="sym-131293"></a>

## UDataflowEditorMode::CreateAndConnectNewNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 195 · prototype

```
UE_API UEdGraphNode * UDataflowEditorMode::CreateAndConnectNewNode(const FName & NewNodeTypeName,UEdGraphNode & UpstreamNode,const FName & ConnectionTypeName,const FName & NewNodeConnectionName)
```

[Разбор связанной реализации](symbols-0132.md#sym-131233)

Комментарий исходника

```
Create a node with the specified type, then connect it to the output of the specified UpstreamNode.
If the specified output of the upstream node is already connected to another node downstream, we first break
that connecttion, then insert the new node along the previous connection.
We want to turn this:

[UpstreamNode] ----> [DownstreamNode(s)]

to this:

[UpstreamNode] ----> [NewNode] ----> [DownstreamNode(s)]


@param NewNodeTypeName The type of node to create, by name
@param UpstreamNode Node to connect the new node to
@param ConnectionTypeName The type of output of the upstream node to connect our new node to
@param NewNodeConnectionName The name of the input/output connection on our new node that will be connected
@return The newly-created node
```

<a id="sym-131294"></a>

## UDataflowEditorMode::SetWireframeRenderToggleEnabled

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 198 · prototype

```
UE_API void UDataflowEditorMode::SetWireframeRenderToggleEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-0132.md#sym-131187)

Комментарий исходника

```
On all nodes in the graph, set whether the wireframe rendering toggle button is enabled
```

<a id="sym-131295"></a>

## UDataflowEditorMode::InitializeContextObject

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 200 · prototype

```
UE_API void UDataflowEditorMode::InitializeContextObject()
```

[Разбор связанной реализации](symbols-0132.md#sym-131222)

<a id="sym-131296"></a>

## UDataflowEditorMode::DeleteContextObject

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 201 · prototype

```
UE_API void UDataflowEditorMode::DeleteContextObject()
```

[Разбор связанной реализации](symbols-0132.md#sym-131223)

<a id="sym-131297"></a>

## UDataflowEditorMode::SetPendingNodeSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 203 · function

```
void UDataflowEditorMode::SetPendingNodeSelectionChanged(bool bIsPending)
```

Выполняет присваивание bPendingNodeSelectionChanged из bIsPending. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–206

```
205 Записывает в bPendingNodeSelectionChanged значение bIsPending
```

<a id="sym-131298"></a>

## UDataflowEditorMode::GetToolCategories

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 209 · prototype

```
UE_API const TArray<FName> & UDataflowEditorMode::GetToolCategories()
```

[Разбор связанной реализации](symbols-0132.md#sym-131183)

Комментарий исходника

```
Get the tool categories from the construction scene
```

<a id="sym-131299"></a>

## UDataflowEditorMode::CanUseTools

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 211 · prototype

```
bool UDataflowEditorMode::CanUseTools() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131176)

<a id="sym-131300"></a>

## UDataflowEditorMode::CanSelectedNodeLaunchTool

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 212 · prototype

```
bool UDataflowEditorMode::CanSelectedNodeLaunchTool() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131178)

<a id="sym-131301"></a>

## UDataflowEditorMode::IsSelectedNodeUpToDate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 213 · prototype

```
bool UDataflowEditorMode::IsSelectedNodeUpToDate(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131179)

<a id="sym-131302"></a>

## UDataflowEditorMode::GetSelectedNodeToolCommand

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 214 · prototype

```
TSharedPtr<const FUICommandInfo> UDataflowEditorMode::GetSelectedNodeToolCommand() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131177)

<a id="sym-131303"></a>

## UDataflowEditorMode::IsDataflowEditable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 215 · prototype

```
bool UDataflowEditorMode::IsDataflowEditable() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131180)

<a id="sym-131304"></a>

## UDataflowEditorMode::GetDataflowEditorContent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 217 · prototype

```
TObjectPtr<UDataflowBaseContent> UDataflowEditorMode::GetDataflowEditorContent() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131206)

<a id="sym-131305"></a>

## UDataflowEditorMode::OnConstructionSceneUpdated

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 252 · prototype

```
void UDataflowEditorMode::OnConstructionSceneUpdated()
```

[Разбор связанной реализации](symbols-0132.md#sym-131197)

<a id="sym-131306"></a>

## UDataflowEditorMode::ViewportResized

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorMode.h, строка 261 · prototype

```
UE_API void UDataflowEditorMode::ViewportResized(FViewport * Viewport,uint32 Unused)
```

[Разбор связанной реализации](symbols-0132.md#sym-131208)

<a id="sym-131307"></a>

## FDataflowEditorModeToolkit::GetToolkitFName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 27 · function

```
FName FDataflowEditorModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "DataflowEditorMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает FName("DataflowEditorMode")
```

<a id="sym-131308"></a>

## FDataflowEditorModeToolkit::GetBaseToolkitName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 32 · function

```
FText FDataflowEditorModeToolkit::GetBaseToolkitName() const
```

Возвращает результат NSLOCTEXT с аргументами "DataflowEditorModeToolkit", "DisplayName", "DataflowEditorMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает NSLOCTEXT("DataflowEditorModeToolkit", "DisplayName", "DataflowEditorMode")
```

<a id="sym-131309"></a>

## FDataflowEditorModeToolkit::BindCommands

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 37 · function

```
void FDataflowEditorModeToolkit::BindCommands()
```

AST · строки 37–54

```
39 Если (GetScriptableEditorMode().IsValid())
41   Объявляет — UDataflowEditorMode* EditorMode = Cast<UDataflowEditorMode>(GetScriptableEditorMode());
42   Объявляет — const TArray<FName> ToolCategories = EditorMode->GetToolCategories();
44   Объявляет — UE::Dataflow::FDataflowToolRegistry& ToolRegistry = UE::Dataflow::FDataflowToolRegistry::Get();
45   Объявляет — TArray<FName> NodeNames = ToolRegistry.GetNodeNames();
47   Перебор — for (const FName& NodeName : NodeNames)
49     Вызывает ToolkitCommands->MapAction(ToolRegistry.GetAddNodeCommandForNode(NodeName), FExecuteAction::CreateUObject(EditorMode, &UDataflowEditorMode::AddNode, NodeName), FCanExecuteAction::CreateUObject(EditorMode, &UDataflowEditorMode::CanAddNode, NodeName))
```

<a id="sym-131310"></a>

## FDataflowEditorModeToolkit::Init

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 56 · function

```
void FDataflowEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

AST · строки 56–115

```
58 Записывает в bUsesToolkitBuilder значение true
60 Вызывает FModeToolkit::Init(InitToolkitHost, InOwningMode)
62 Вызывает BindCommands()
64 Записывает в ModeToolPallete.ModeWarningArea значение SNew(STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.15f, 0.15f)))
68 Вызывает ModeToolPallete.ModeWarningArea->SetText(FText::GetEmpty())
69 Вызывает ModeToolPallete.ModeWarningArea->SetVisibility(EVisibility::Collapsed)
71 Записывает в ModeToolPallete.ModeHeaderArea значение SNew(STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 12))
74 Вызывает ModeToolPallete.ModeHeaderArea->SetText(LOCTEXT("SelectToolLabel", "Select a Tool from the Toolbar"))
75 Вызывает ModeToolPallete.ModeHeaderArea->SetJustification(ETextJustify::Center)
77 Записывает в ToolWarningArea значение SNew(STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.15f, 0.15f)))
81 Вызывает ToolWarningArea->SetText(FText::GetEmpty())
84 Вызывает RegisterPalettes()
85 Вызывает ClearNotification()
86 Вызывает ClearWarning()
90 Записывает в ToolkitSections->ModeWarningArea значение ModeToolPallete.ModeWarningArea
91 Записывает в ToolkitSections->DetailsView значение ModeDetailsView
92 Записывает в ToolkitSections->ToolWarningArea значение ToolWarningArea
94 Операция — SAssignNew(ToolkitWidget, SBorder) .HAlign(HAlign_Fill) .Padding(0) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ ToolkitBuilder->GenerateWidget()->AsShared() ]
103 Записывает в ActiveToolName значение FText::GetEmpty()
105 Если (UEditorInteractiveToolsContext* Context = GetScriptableEditorMode()->GetInteractiveToolsContext())
107   Вызывает Context->OnToolNotificationMessage.AddSP(this, &FBaseCharacterFXEditorModeToolkit::PostNotification)
108   Вызывает Context->OnToolWarningMessage.AddSP(this, &FBaseCharacterFXEditorModeToolkit::PostWarning)
111 Вызывает ModeDetailsView->OnFinishedChangingProperties().AddSP(this, &FDataflowEditorModeToolkit::OnSettingsPropertiesChanged)
114 Вызывает MakeToolAcceptCancelWidget()
```

<a id="sym-131311"></a>

## FDataflowEditorModeToolkit::OnSettingsPropertiesChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 117 · function

```
void FDataflowEditorModeToolkit::OnSettingsPropertiesChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 117–123

```
119 Если (ActiveToolName.IsEmpty())
121   Вызывает RefreshConstructionScene()
```

<a id="sym-131312"></a>

## FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 125 · function

```
void FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget()
```

AST · строки 125–211

```
127 Операция — SAssignNew(ViewportOverlayWidget, SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .Padding(FMargin(0.0f, 0.0f, 0.f, 15.f)) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("EditorViewport.OverlayBrush")) .Padding(8.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SImage) .Image_Lambda([this] () { return ActiveToolIcon; }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(STextBlock) .Text(this, &FBaseCharacterFXEditorModeToolkit::GetActiveToolDisplayName) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0, 0.f, 2.f, 0.f)) [ SNew(SPrimaryButton) .Text(LOCTEXT("OverlayAccept", "Accept")) .ToolTipText(LOCTEXT("OverlayAcceptTooltip", "Accept/Commit the results of the active Tool [Enter]")) .OnClicked_Lambda([this]() { GetCurrentToolsContext()->EndTool(EToolShutdownType::Accept); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return GetCurrentToolsContext()->CanAcceptActiveTool(); }) .Visibility_Lambda([this]() { return GetCurrentToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed; }) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0, 0.f, 0.f, 0.f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .Text(LOCTEXT("OverlayCancel", "Cancel")) .ToolTipText(LOCTEXT("OverlayCancelTooltip", "Cancel the active Tool [Esc]")) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { GetCurrentToolsContext()->EndTool(EToolShutdownType::Cancel); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return GetCurrentToolsContext()->CanCancelActiveTool(); }) .Visibility_Lambda([this]() { return GetCurrentToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0, 0.f, 0.f, 0.f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("OverlayComplete", "Complete")) .ToolTipText(LOCTEXT("OverlayCompleteTooltip", "Exit the active Tool [Enter]")) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { GetCurrentToolsContext()->EndTool(EToolShutdownType::Completed); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return GetCurrentToolsContext()->CanCompleteActiveTool(); }) .Visibility_Lambda([this]() { return GetCurrentToolsContext()->CanCompleteActiveTool() ? EVisibility::Visible : EVisibility::Collapsed; }) ] ] ]
```

<a id="sym-131313"></a>

## FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 145 · function

```
FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0102()
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — [this]
145 Возвращает ActiveToolIcon
```

<a id="sym-131314"></a>

## FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 164 · function

```
FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0202()
```

Лямбда AST · строки 164–167

```
164 Захват лямбды — [this]
165 Вызывает GetCurrentToolsContext()->EndTool(EToolShutdownType::Accept)
166 Возвращает FReply::Handled()
```

<a id="sym-131315"></a>

## FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 168 · function

```
FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0302()
```

Лямбда AST · строки 168–168

```
168 Захват лямбды — [this]
168 Возвращает GetCurrentToolsContext()->CanAcceptActiveTool()
```

<a id="sym-131316"></a>

## FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 169 · function

```
FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0402()
```

Лямбда AST · строки 169–169

```
169 Захват лямбды — [this]
169 Возвращает GetCurrentToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-131317"></a>

## FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0502

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 182 · function

```
FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0502()
```

Лямбда AST · строки 182–185

```
182 Захват лямбды — [this]
183 Вызывает GetCurrentToolsContext()->EndTool(EToolShutdownType::Cancel)
184 Возвращает FReply::Handled()
```

<a id="sym-131318"></a>

## FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0602

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 186 · function

```
FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0602()
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — [this]
186 Возвращает GetCurrentToolsContext()->CanCancelActiveTool()
```

<a id="sym-131319"></a>

## FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0702

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 187 · function

```
FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0702()
```

Лямбда AST · строки 187–187

```
187 Захват лямбды — [this]
187 Возвращает GetCurrentToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-131320"></a>

## FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0802

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 200 · function

```
FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0802()
```

Лямбда AST · строки 200–203

```
200 Захват лямбды — [this]
201 Вызывает GetCurrentToolsContext()->EndTool(EToolShutdownType::Completed)
202 Возвращает FReply::Handled()
```

<a id="sym-131321"></a>

## FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0902

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 204 · function

```
FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0902()
```

Лямбда AST · строки 204–206

```
204 Захват лямбды — [this]
205 Возвращает GetCurrentToolsContext()->CanCompleteActiveTool()
```

<a id="sym-131322"></a>

## FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0a02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 207 · function

```
FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget::__anon0af59a5f0a02()
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — [this]
207 Возвращает GetCurrentToolsContext()->CanCompleteActiveTool() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-131323"></a>

## FDataflowEditorModeToolkit::RegisterPalettes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 213 · function

```
void FDataflowEditorModeToolkit::RegisterPalettes()
```

AST · строки 213–290

```
215 Объявляет — FDataflowEditorCommandsImpl& Commands = FDataflowEditorCommandsImpl::Get();
216 Объявляет — const TSharedPtr<FUICommandList> CommandList = GetToolkitCommands();
218 Записывает в ToolkitSections значение MakeShared<FToolkitSections>()
220 Объявляет — FToolkitBuilderArgs ToolkitBuilderArgs(GetScriptableEditorMode()->GetModeInfo().ToolbarCustomizationName);
221 Записывает в ToolkitBuilderArgs.ToolkitCommandList значение GetToolkitCommands()
222 Записывает в ToolkitBuilderArgs.ToolkitSections значение ToolkitSections
223 Записывает в ToolkitBuilderArgs.SelectedCategoryTitleVisibility значение EVisibility::Collapsed
224 Записывает в ToolkitBuilder значение MakeShared<FToolkitBuilder>(ToolkitBuilderArgs)
226 Если (GetScriptableEditorMode().IsValid())
228   Объявляет — UDataflowEditorMode* EditorMode = Cast<UDataflowEditorMode>(GetScriptableEditorMode());
229   Объявляет — const TArray<FName> ToolCategories = EditorMode->GetToolCategories();
231   Объявляет — UE::Dataflow::FDataflowToolRegistry& ToolRegistry = UE::Dataflow::FDataflowToolRegistry::Get();
232   Объявляет — TArray<FName> NodeNames = ToolRegistry.GetNodeNames();
234   Перебор — for(const FName& CategoryName : ToolCategories)
237     Объявляет — TArray<TSharedPtr<FUICommandInfo>> CategoryCommands;
238     Перебор — for (const FName& NodeName : NodeNames)
240       Если (ToolRegistry.GetToolCategoryForNode(NodeName) == CategoryName)
242         Объявляет — const TSharedPtr<FUICommandInfo> CommandInfo = ToolRegistry.GetAddNodeCommandForNode(NodeName);
243         Вызывает CategoryCommands.Add(CommandInfo)
247     Если (const TSharedPtr<FUICommandInfo>* CommandInfo = Commands.ToolPaletteCommands.Find(CategoryName))
249       Вызывает ToolkitBuilder->AddPalette(MakeShareable(new FToolPalette((*CommandInfo).ToSharedRef(), CategoryCommands)))
251     Иначе
253       Объявляет — TSharedPtr<FUICommandInfo> NewCommandInfo;
254       Объявляет — const FText Description = FText::Format(LOCTEXT("DataflowToolCategoryDescription", "Tool category {0} used to register dataflow tools."), FText::FromName(CategoryName));
256       Вызывает FUICommandInfo::MakeCommandInfo( Commands.AsShared(), NewCommandInfo, CategoryName, FText::FromName(CategoryName), Description, FSlateIcon(), EUserInterfaceActionType::RadioButton, FInputChord() )
263       Вызывает Commands.ToolPaletteCommands.Add(CategoryName, NewCommandInfo)
265       Вызывает ToolkitBuilder->AddPalette(MakeShareable(new FToolPalette(NewCommandInfo.ToSharedRef(), CategoryCommands)))
270   Если (ToolCategories.Num() > 0)
272     Если (const TSharedPtr<FUICommandInfo>* CommandInfo = Commands.ToolPaletteCommands.Find(ToolCategories[0]))
274       Если (CommandInfo->IsValid())
276         Вызывает ToolkitBuilder->SetActivePaletteOnLoad((*CommandInfo).Get())
283 Вызывает ToolkitBuilder->UpdateWidget()
286 Записывает в ModeToolPallete.ActivePaletteChangedHandle значение ToolkitBuilder->OnActivePaletteChanged.AddLambda([this]() { ToolkitBuilder->SetActivePaletteCommandsVisibility(EVisibility::Visible); })
```

<a id="sym-131324"></a>

## FDataflowEditorModeToolkit::RegisterPalettes::__anon0af59a5f0b02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 287 · function

```
FDataflowEditorModeToolkit::RegisterPalettes::__anon0af59a5f0b02()
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [this]
288 Вызывает ToolkitBuilder->SetActivePaletteCommandsVisibility(EVisibility::Visible)
```

<a id="sym-131325"></a>

## FDataflowEditorModeToolkit::GetActiveToolIcon

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 292 · function

```
const FSlateBrush * FDataflowEditorModeToolkit::GetActiveToolIcon(const FString & ActiveToolIdentifier) const
```

AST · строки 292–296

```
294 Объявляет — FName ActiveToolIconName = ISlateStyle::Join(FDataflowEditorCommandsImpl::Get().GetContextName(), TCHAR_TO_ANSI(*ActiveToolIdentifier));
295 Возвращает FDataflowEditorStyle::Get().GetOptionalBrush(ActiveToolIconName)
```

<a id="sym-131326"></a>

## FDataflowEditorModeToolkit::GetViewportWidgetForManager

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 298 · function

```
SBaseCharacterFXEditorViewport * FDataflowEditorModeToolkit::GetViewportWidgetForManager(UInteractiveToolManager * Manager)
```

AST · строки 298–333

```
300 Если (OwningEditorMode.IsValid(false))
302   Объявляет — const UEdMode* const Mode = OwningEditorMode.Get();
304   Если (const UDataflowEditorMode* const DataflowEdMode = Cast<UDataflowEditorMode>(Mode))
306     Если (const TSharedPtr<const FDataflowPreviewSceneBase> PreviewScene = DataflowEdMode->GetDataflowConstructionScene().Pin())
308       Если (const UEditorInteractiveToolsContext* const PreviewToolsContext = PreviewScene->GetDataflowModeManager()->GetInteractiveToolsContext())
310         Объявляет — const UInteractiveToolManager* const PreviewToolManager = PreviewToolsContext->ToolManager;
322         Если (const TSharedPtr<SDataflowConstructionViewport> Widget = ConstructionViewportWidget.Pin())
324           Возвращает Widget.Get()
332 Возвращает nullptr
```

<a id="sym-131327"></a>

## FDataflowEditorModeToolkit::GetCurrentToolsContext

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 335 · function

```
UEditorInteractiveToolsContext * FDataflowEditorModeToolkit::GetCurrentToolsContext()
```

AST · строки 335–348

```
337 Если (OwningEditorMode.IsValid(/*bEvenIfPendingKill*/ false))
339   Объявляет — UEdMode* const Mode = OwningEditorMode.Get();
340   Если (UDataflowEditorMode* const DataflowEdMode = Cast<UDataflowEditorMode>(Mode))
342     Возвращает DataflowEdMode->GetActiveToolsContext()
347 Возвращает GetEditorModeManager().GetInteractiveToolsContext()
```

<a id="sym-131328"></a>

## FDataflowEditorModeToolkit::OnToolStarted

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 350 · function

```
void FDataflowEditorModeToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 350–376

```
352 Вызывает ensure(Tool == Manager->GetActiveTool(EToolSide::Left))
354 Если (Tool)
356   Вызывает UpdateActiveToolProperties(Tool)
358   Вызывает Tool->OnPropertySetsModified.AddSP(this, &FDataflowEditorModeToolkit::UpdateActiveToolProperties, Tool)
359   Вызывает Tool->OnPropertyModifiedDirectlyByTool.AddSP(this, &FDataflowEditorModeToolkit::InvalidateCachedDetailPanelState)
361   Вызывает ModeToolPallete.ModeHeaderArea->SetVisibility(EVisibility::Collapsed)
362   Записывает в ActiveToolName значение Tool->GetToolInfo().ToolDisplayName
364   Объявляет — FString ActiveToolIdentifier = Manager->GetActiveToolName(EToolSide::Mouse);
365   Вызывает ActiveToolIdentifier.InsertAt(0, ".")
366   Записывает в ActiveToolIcon значение GetActiveToolIcon(ActiveToolIdentifier)
368   Если (SBaseCharacterFXEditorViewport* Widget = GetViewportWidgetForManager(Manager))
370     Вызывает Widget->AddOverlayWidget(ViewportOverlayWidget.ToSharedRef())
373     Вызывает FSlateApplication::Get().SetUserFocus(FSlateApplication::Get().GetUserIndexForKeyboard(), Widget->AsShared(), EFocusCause::SetDirectly)
```

<a id="sym-131329"></a>

## FDataflowEditorModeToolkit::OnToolEnded

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 378 · function

```
void FDataflowEditorModeToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 378–398

```
380 Вызывает ModeToolPallete.ModeHeaderArea->SetVisibility(EVisibility::Visible)
381 Вызывает UpdateModeDetailsView()
382 Записывает в ActiveToolName значение FText::GetEmpty()
383 Вызывает ClearNotification()
384 Вызывает ClearWarning()
386 Если (SBaseCharacterFXEditorViewport* const Widget = GetViewportWidgetForManager(Manager))
388   Вызывает Widget->RemoveOverlayWidget(ViewportOverlayWidget.ToSharedRef())
391 Если (UInteractiveTool* const CurTool = Manager->GetActiveTool(EToolSide::Left))
393   Вызывает CurTool->OnPropertySetsModified.RemoveAll(this)
394   Вызывает CurTool->OnPropertyModifiedDirectlyByTool.RemoveAll(this)
397 Вызывает RefreshConstructionScene()
```

<a id="sym-131330"></a>

## FDataflowEditorModeToolkit::CustomizeModeDetailsViewArgs

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 400 · function

```
void FDataflowEditorModeToolkit::CustomizeModeDetailsViewArgs(FDetailsViewArgs & ArgsInOut)
```

AST · строки 400–405

```
402 Вызывает FBaseCharacterFXEditorModeToolkit::CustomizeModeDetailsViewArgs(ArgsInOut)
403 Записывает в ArgsInOut.bAllowSearch значение true
404 Записывает в ArgsInOut.bAllowFavoriteSystem значение true
```

<a id="sym-131331"></a>

## FDataflowEditorModeToolkit::RefreshConstructionScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 407 · function

```
void FDataflowEditorModeToolkit::RefreshConstructionScene()
```

AST · строки 407–430

```
409 Объявляет — auto GetConstructionScene = [this]() -> TWeakPtr<FDataflowConstructionScene> { constexpr bool bEvenIfPendingKill = false; if (OwningEditorMode.IsValid(bEvenIfPendingKill)) { UEdMode* const Mode = OwningEditorMode.Get(); if (UDataflowEditorMode* const DataflowEdMode = Cast<UDataflowEditorMode>(Mode)) { return DataflowEdMode->GetDataflowConstructionScene(); } } return nullptr; };
423 Если (const TSharedPtr<FDataflowConstructionScene> ConstructionScene = GetConstructionScene().Pin())
425   Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = ConstructionScene->GetEditorContent())
427     Вызывает EditorContent->SetConstructionDirty(true)
```

<a id="sym-131332"></a>

## FDataflowEditorModeToolkit::RefreshConstructionScene::__anon0af59a5f0c02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 410 · function

```
TWeakPtr<FDataflowConstructionScene> FDataflowEditorModeToolkit::RefreshConstructionScene::__anon0af59a5f0c02()
```

Лямбда AST · строки 410–421

```
409 Захват лямбды — [this]
411 Объявляет — constexpr bool bEvenIfPendingKill = false;
412 Если (OwningEditorMode.IsValid(bEvenIfPendingKill))
414   Объявляет — UEdMode* const Mode = OwningEditorMode.Get();
415   Если (UDataflowEditorMode* const DataflowEdMode = Cast<UDataflowEditorMode>(Mode))
417     Возвращает DataflowEdMode->GetDataflowConstructionScene()
420 Возвращает nullptr
```

<a id="sym-131333"></a>

## FDataflowEditorModeToolkit::SetConstructionViewportWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 432 · function

```
void FDataflowEditorModeToolkit::SetConstructionViewportWidget(TWeakPtr<SDataflowConstructionViewport> InConstructionViewportWidget)
```

Выполняет присваивание ConstructionViewportWidget из InConstructionViewportWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 432–435

```
434 Записывает в ConstructionViewportWidget значение InConstructionViewportWidget
```

<a id="sym-131334"></a>

## FDataflowEditorModeToolkit::SetSimulationViewportWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 437 · function

```
void FDataflowEditorModeToolkit::SetSimulationViewportWidget(TWeakPtr<SDataflowSimulationViewport> InSimulationViewportWidget)
```

Выполняет присваивание SimulationViewportWidget из InSimulationViewportWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 437–440

```
439 Записывает в SimulationViewportWidget значение InSimulationViewportWidget
```

<a id="sym-131335"></a>

## FDataflowEditorModeToolkit::OnRenderSettingsUpdated

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 442 · function

```
void FDataflowEditorModeToolkit::OnRenderSettingsUpdated(const TArray<UDataflowRenderableTypeSettings * > & InRenderSettings)
```

AST · строки 442–446

```
444 Записывает в RenderSettings значение InRenderSettings
445 Вызывает UpdateModeDetailsView()
```

<a id="sym-131336"></a>

## FDataflowEditorModeToolkit::UpdateModeDetailsView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 448 · function

```
void FDataflowEditorModeToolkit::UpdateModeDetailsView()
```

AST · строки 448–465

```
450 Если (ModeDetailsView)
452   Объявляет — TArray<UObject*> ObjectsToSet;
453   Если (UInteractiveTool* CurTool = GetScriptableEditorMode()->GetToolManager(EToolsContextScope::EdMode)->GetActiveTool(EToolSide::Left))
455     Вызывает ObjectsToSet.Append(CurTool->GetToolProperties(true))
457   Иначе
460     Вызывает ObjectsToSet.Append(RenderSettings)
463   Вызывает ModeDetailsView->SetObjects(ObjectsToSet)
```

<a id="sym-131337"></a>

## FDataflowEditorModeToolkit::UpdateActiveToolProperties

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 467 · function

```
void FDataflowEditorModeToolkit::UpdateActiveToolProperties(UInteractiveTool * Tool)
```

Передаёт управление UpdateModeDetailsView без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 467–470

```
469 Вызывает UpdateModeDetailsView()
```

<a id="sym-131338"></a>

## FDataflowEditorModeToolkit::InvalidateCachedDetailPanelState

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.cpp, строка 472 · function

```
void FDataflowEditorModeToolkit::InvalidateCachedDetailPanelState(UObject * ChangedObject)
```

Передаёт управление ModeDetailsView->InvalidateCachedState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 472–475

```
474 Вызывает ModeDetailsView->InvalidateCachedState()
```

<a id="sym-131339"></a>

## FDataflowEditorModeToolkit::Init

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 41 · prototype

```
UE_API void FDataflowEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

[Разбор связанной реализации](symbols-0132.md#sym-131310)

<a id="sym-131340"></a>

## FDataflowEditorModeToolkit::GetActiveToolIcon

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 44 · prototype

```
UE_API const FSlateBrush * FDataflowEditorModeToolkit::GetActiveToolIcon(const FString & Identifier) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131325)

Комментарий исходника

```
~ Begin FBaseCharacterFXEditorModeToolkit interface
```

<a id="sym-131341"></a>

## FDataflowEditorModeToolkit::OnToolStarted

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 48 · prototype

```
UE_API void FDataflowEditorModeToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0132.md#sym-131328)

Комментарий исходника

```
~ Begin FModeToolkit interface
```

<a id="sym-131342"></a>

## FDataflowEditorModeToolkit::OnToolEnded

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 49 · prototype

```
UE_API void FDataflowEditorModeToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0132.md#sym-131329)

<a id="sym-131343"></a>

## FDataflowEditorModeToolkit::CustomizeModeDetailsViewArgs

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 50 · prototype

```
UE_API void FDataflowEditorModeToolkit::CustomizeModeDetailsViewArgs(FDetailsViewArgs & ArgsInOut)
```

[Разбор связанной реализации](symbols-0132.md#sym-131330)

<a id="sym-131344"></a>

## FDataflowEditorModeToolkit::GetToolkitFName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 54 · prototype

```
UE_API FName FDataflowEditorModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131307)

Комментарий исходника

```
~ Begin IToolkit interface
```

<a id="sym-131345"></a>

## FDataflowEditorModeToolkit::GetBaseToolkitName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 55 · prototype

```
UE_API FText FDataflowEditorModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131308)

<a id="sym-131346"></a>

## FDataflowEditorModeToolkit::SetConstructionViewportWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 58 · prototype

```
UE_API void FDataflowEditorModeToolkit::SetConstructionViewportWidget(TWeakPtr<SDataflowConstructionViewport>)
```

[Разбор связанной реализации](symbols-0132.md#sym-131333)

<a id="sym-131347"></a>

## FDataflowEditorModeToolkit::SetSimulationViewportWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 59 · prototype

```
UE_API void FDataflowEditorModeToolkit::SetSimulationViewportWidget(TWeakPtr<SDataflowSimulationViewport>)
```

[Разбор связанной реализации](symbols-0132.md#sym-131334)

<a id="sym-131348"></a>

## FDataflowEditorModeToolkit::OnRenderSettingsUpdated

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 61 · prototype

```
void FDataflowEditorModeToolkit::OnRenderSettingsUpdated(const TArray<UDataflowRenderableTypeSettings * > & RenderSettings)
```

[Разбор связанной реализации](symbols-0132.md#sym-131335)

<a id="sym-131349"></a>

## FDataflowEditorModeToolkit::RegisterPalettes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 66 · prototype

```
void FDataflowEditorModeToolkit::RegisterPalettes()
```

[Разбор связанной реализации](symbols-0132.md#sym-131323)

Комментарий исходника

```
Register the toolkit builder palettes
```

<a id="sym-131350"></a>

## FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 69 · prototype

```
void FDataflowEditorModeToolkit::MakeToolAcceptCancelWidget()
```

[Разбор связанной реализации](symbols-0132.md#sym-131312)

Комментарий исходника

```
Make the accept/cancel overlay widget
```

<a id="sym-131351"></a>

## FDataflowEditorModeToolkit::UpdateActiveToolProperties

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 72 · prototype

```
void FDataflowEditorModeToolkit::UpdateActiveToolProperties(UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0132.md#sym-131337)

Комментарий исходника

```
Update the active tool properties
```

<a id="sym-131352"></a>

## FDataflowEditorModeToolkit::UpdateModeDetailsView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 74 · prototype

```
void FDataflowEditorModeToolkit::UpdateModeDetailsView()
```

[Разбор связанной реализации](symbols-0132.md#sym-131336)

<a id="sym-131353"></a>

## FDataflowEditorModeToolkit::InvalidateCachedDetailPanelState

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 77 · prototype

```
void FDataflowEditorModeToolkit::InvalidateCachedDetailPanelState(UObject * ChangedObject)
```

[Разбор связанной реализации](symbols-0132.md#sym-131338)

Комментарий исходника

```
Invalidate the cache state
```

<a id="sym-131354"></a>

## FDataflowEditorModeToolkit::BindCommands

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 80 · prototype

```
void FDataflowEditorModeToolkit::BindCommands()
```

[Разбор связанной реализации](symbols-0132.md#sym-131309)

Комментарий исходника

```
Bind all the tools commands
```

<a id="sym-131355"></a>

## FDataflowEditorModeToolkit::GetViewportWidgetForManager

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 84 · prototype

```
UE_API SBaseCharacterFXEditorViewport * FDataflowEditorModeToolkit::GetViewportWidgetForManager(UInteractiveToolManager * Manager)
```

[Разбор связанной реализации](symbols-0132.md#sym-131326)

Комментарий исходника

```
Get the viewport widget associated with the given manager
TODO: This should not be necessary any more as we do not run tools in the Simulation Viewport (JIRA UE-201248)
```

<a id="sym-131356"></a>

## FDataflowEditorModeToolkit::GetCurrentToolsContext

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 87 · prototype

```
UE_API UEditorInteractiveToolsContext * FDataflowEditorModeToolkit::GetCurrentToolsContext()
```

[Разбор связанной реализации](symbols-0132.md#sym-131327)

Комментарий исходника

```
Current tool context used to create nodes
```

<a id="sym-131357"></a>

## FDataflowEditorModeToolkit::OnSettingsPropertiesChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 89 · prototype

```
void FDataflowEditorModeToolkit::OnSettingsPropertiesChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0132.md#sym-131311)

<a id="sym-131358"></a>

## FDataflowEditorModeToolkit::RefreshConstructionScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeToolkit.h, строка 91 · prototype

```
void FDataflowEditorModeToolkit::RefreshConstructionScene()
```

[Разбор связанной реализации](symbols-0132.md#sym-131331)

<a id="sym-131359"></a>

## UDataflowEditorUISubsystem::Initialize

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeUILayer.cpp, строка 15 · function

```
void UDataflowEditorUISubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 15–19

```
17 Объявляет — FDataflowEditorModule& DataflowEditorModule = FModuleManager::GetModuleChecked<FDataflowEditorModule>("DataflowEditor");
18 Вызывает DataflowEditorModule.OnRegisterLayoutExtensions().AddUObject(this, &UDataflowEditorUISubsystem::RegisterLayoutExtensions)
```

<a id="sym-131360"></a>

## UDataflowEditorUISubsystem::Deinitialize

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeUILayer.cpp, строка 21 · function

```
void UDataflowEditorUISubsystem::Deinitialize()
```

AST · строки 21–25

```
23 Объявляет — FDataflowEditorModule& DataflowEditorModule = FModuleManager::GetModuleChecked<FDataflowEditorModule>("DataflowEditor");
24 Вызывает DataflowEditorModule.OnRegisterLayoutExtensions().RemoveAll(this)
```

<a id="sym-131361"></a>

## UDataflowEditorUISubsystem::RegisterLayoutExtensions

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModeUILayer.cpp, строка 27 · function

```
void UDataflowEditorUISubsystem::RegisterLayoutExtensions(FLayoutExtender & Extender)
```

AST · строки 27–31

```
29 Объявляет — FTabManager::FTab NewTab(FTabId(UAssetEditorUISubsystem::TopLeftTabID), ETabState::ClosedTab);
30 Вызывает Extender.ExtendStack(UDataflowEditorUISubsystem::EditorSidePanelAreaName, ELayoutExtensionPosition::After, NewTab)
```

<a id="sym-131362"></a>

## UE::Dataflow::Private::FDataflowEditorWeightMapPaintToolActionCommands::FDataflowEditorWeightMapPaintToolActionCommands

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModule.cpp, строка 81 · function

```
UE::Dataflow::Private::FDataflowEditorWeightMapPaintToolActionCommands::FDataflowEditorWeightMapPaintToolActionCommands()
```

AST · строки 81–87

```
81 Инициализирует — : TInteractiveToolCommands<FDataflowEditorWeightMapPaintToolActionCommands>( TEXT("DataflowEditorWeightMapPaintToolContext"), LOCTEXT("DataflowEditorWeightMapPaintToolContext", "Dataflow Weight Map Paint Tool Context"), NAME_None, FAppStyle::GetAppStyleSetName())
87 Пустое тело функции.
```

<a id="sym-131363"></a>

## UE::Dataflow::Private::FDataflowEditorWeightMapPaintToolActionCommands::GetToolDefaultObjectList

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModule.cpp, строка 89 · function

```
void UE::Dataflow::Private::FDataflowEditorWeightMapPaintToolActionCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

AST · строки 89–92

```
91 Вызывает ToolCDOs.Add(GetMutableDefault<UDataflowEditorWeightMapPaintTool>())
```

<a id="sym-131364"></a>

## UE::Dataflow::Private::FDataflowEditorSkinWeightPaintToolActionCommands::FDataflowEditorSkinWeightPaintToolActionCommands

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModule.cpp, строка 98 · function

```
UE::Dataflow::Private::FDataflowEditorSkinWeightPaintToolActionCommands::FDataflowEditorSkinWeightPaintToolActionCommands()
```

AST · строки 98–104

```
98 Инициализирует — : TInteractiveToolCommands<FDataflowEditorSkinWeightPaintToolActionCommands>( TEXT("DataflowEditorSkinWeightPaintToolContext"), LOCTEXT("DataflowEditorSkinWeightPaintToolContext", "Dataflow Skin weight Paint Tool Context"), NAME_None, FAppStyle::GetAppStyleSetName())
104 Пустое тело функции.
```

<a id="sym-131365"></a>

## UE::Dataflow::Private::FDataflowEditorSkinWeightPaintToolActionCommands::GetToolDefaultObjectList

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModule.cpp, строка 106 · function

```
void UE::Dataflow::Private::FDataflowEditorSkinWeightPaintToolActionCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

AST · строки 106–109

```
108 Вызывает ToolCDOs.Add(GetMutableDefault<UDataflowEditorSkinWeightsPaintTool>())
```

<a id="sym-131366"></a>

## UE::Dataflow::Private::FDataflowEditorEditSkeletonBonesToolActionCommands::FDataflowEditorEditSkeletonBonesToolActionCommands

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModule.cpp, строка 115 · function

```
UE::Dataflow::Private::FDataflowEditorEditSkeletonBonesToolActionCommands::FDataflowEditorEditSkeletonBonesToolActionCommands()
```

AST · строки 115–121

```
115 Инициализирует — : TInteractiveToolCommands<FDataflowEditorEditSkeletonBonesToolActionCommands>( TEXT("DataflowEditorEditSkeletonBonesToolContext"), LOCTEXT("DataflowEditorEditSkeletonBonesToolContext", "Dataflow skeleton edit Tool Context"), NAME_None, FAppStyle::GetAppStyleSetName())
121 Пустое тело функции.
```

<a id="sym-131367"></a>

## UE::Dataflow::Private::FDataflowEditorEditSkeletonBonesToolActionCommands::GetToolDefaultObjectList

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModule.cpp, строка 123 · function

```
void UE::Dataflow::Private::FDataflowEditorEditSkeletonBonesToolActionCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

AST · строки 123–126

```
125 Вызывает ToolCDOs.Add(GetMutableDefault<UDataflowEditorEditSkeletonBonesTool>())
```

<a id="sym-131368"></a>

## UE::Dataflow::Private::FDataflowEditorVertexAttributePaintToolActionCommands::FDataflowEditorVertexAttributePaintToolActionCommands

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModule.cpp, строка 132 · function

```
UE::Dataflow::Private::FDataflowEditorVertexAttributePaintToolActionCommands::FDataflowEditorVertexAttributePaintToolActionCommands()
```

AST · строки 132–138

```
132 Инициализирует — : TInteractiveToolCommands<FDataflowEditorVertexAttributePaintToolActionCommands>( TEXT("DataflowEditorVertexAttributePaintTooContext"), LOCTEXT("DataflowEditorVertexAttributePaintTooContext", "Dataflow Vertex Attribute Paint Tool Context"), NAME_None, FAppStyle::GetAppStyleSetName())
138 Пустое тело функции.
```

<a id="sym-131369"></a>

## UE::Dataflow::Private::FDataflowEditorVertexAttributePaintToolActionCommands::GetToolDefaultObjectList

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModule.cpp, строка 140 · function

```
void UE::Dataflow::Private::FDataflowEditorVertexAttributePaintToolActionCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

AST · строки 140–143

```
142 Вызывает ToolCDOs.Add(GetMutableDefault<UDataflowEditorVertexAttributePaintTool>())
```

<a id="sym-131370"></a>

## UE::Dataflow::Private::FDataflowToolActionCommandBindings::FDataflowToolActionCommandBindings

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModule.cpp, строка 149 · function

```
UE::Dataflow::Private::FDataflowToolActionCommandBindings::FDataflowToolActionCommandBindings()
```

AST · строки 149–155

```
151 Вызывает FDataflowEditorWeightMapPaintToolActionCommands::Register()
152 Вызывает FDataflowEditorSkinWeightPaintToolActionCommands::Register()
153 Вызывает FDataflowEditorEditSkeletonBonesToolActionCommands::Register()
154 Вызывает FDataflowEditorVertexAttributePaintToolActionCommands::Register()
```

<a id="sym-131371"></a>

## UE::Dataflow::Private::FDataflowToolActionCommandBindings::UnbindActiveCommands

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModule.cpp, строка 157 · function

```
void UE::Dataflow::Private::FDataflowToolActionCommandBindings::UnbindActiveCommands(const TSharedPtr<FUICommandList> & UICommandList) const
```

AST · строки 157–170

```
159 Вызывает checkf(FDataflowEditorWeightMapPaintToolActionCommands::IsRegistered(), TEXT("Expected WeightMapPaintTool actions to have been registered"))
160 Вызывает FDataflowEditorWeightMapPaintToolActionCommands::Get().UnbindActiveCommands(UICommandList)
162 Вызывает checkf(FDataflowEditorSkinWeightPaintToolActionCommands::IsRegistered(), TEXT("Expected SkinWeightPaintTool actions to have been registered"))
163 Вызывает FDataflowEditorSkinWeightPaintToolActionCommands::Get().UnbindActiveCommands(UICommandList)
165 Вызывает checkf(FDataflowEditorEditSkeletonBonesToolActionCommands::IsRegistered(), TEXT("Expected SkeletonEditTool actions to have been registered"))
166 Вызывает FDataflowEditorEditSkeletonBonesToolActionCommands::Get().UnbindActiveCommands(UICommandList)
168 Вызывает checkf(FDataflowEditorVertexAttributePaintToolActionCommands::IsRegistered(), TEXT("Expected VertexAttributePaintTool actions to have been registered"))
169 Вызывает FDataflowEditorVertexAttributePaintToolActionCommands::Get().UnbindActiveCommands(UICommandList)
```

<a id="sym-131372"></a>

## UE::Dataflow::Private::FDataflowToolActionCommandBindings::BindCommandsForCurrentTool

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModule.cpp, строка 172 · function

```
void UE::Dataflow::Private::FDataflowToolActionCommandBindings::BindCommandsForCurrentTool(const TSharedPtr<FUICommandList> & UICommandList,UInteractiveTool * Tool) const
```

AST · строки 172–194

```
174 Если (ExactCast<UDataflowEditorWeightMapPaintTool>(Tool))
176   Вызывает checkf(FDataflowEditorWeightMapPaintToolActionCommands::IsRegistered(), TEXT("Expected WeightMapPaintTool actions to have been registered"))
177   Вызывает FDataflowEditorWeightMapPaintToolActionCommands::Get().BindCommandsForCurrentTool(UICommandList, Tool)
179 Если (ExactCast<UDataflowEditorSkinWeightsPaintTool>(Tool))
181   Вызывает checkf(FDataflowEditorSkinWeightPaintToolActionCommands::IsRegistered(), TEXT("Expected SkinWeightPaintTool actions to have been registered"))
182   Вызывает FDataflowEditorSkinWeightPaintToolActionCommands::Get().BindCommandsForCurrentTool(UICommandList, Tool)
184 Если (ExactCast<UDataflowEditorEditSkeletonBonesTool>(Tool))
186   Вызывает checkf(FDataflowEditorEditSkeletonBonesToolActionCommands::IsRegistered(), TEXT("Expected SkeletonEditTool actions to have been registered"))
187   Вызывает FDataflowEditorEditSkeletonBonesToolActionCommands::Get().BindCommandsForCurrentTool(UICommandList, Tool)
189 Если (ExactCast<UDataflowEditorVertexAttributePaintTool>(Tool))
191   Вызывает checkf(FDataflowEditorVertexAttributePaintToolActionCommands::IsRegistered(), TEXT("Expected VertexAttributePaintTool actions to have been registered"))
192   Вызывает FDataflowEditorVertexAttributePaintToolActionCommands::Get().BindCommandsForCurrentTool(UICommandList, Tool)
```

<a id="sym-131373"></a>

## UE::Dataflow::Private::OnGenerateDataflowAssetBindingIcons

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModule.cpp, строка 197 · function

```
TSharedRef<SWidget> UE::Dataflow::Private::OnGenerateDataflowAssetBindingIcons(const FAssetData & AssetData)
```

AST · строки 197–256

```
199 Объявляет — bool bHasDataflowAsset = false;
200 Вызывает AssetData.GetTagValue(HasDataflowRegistryTag, bHasDataflowAsset)
201 Объявляет — bool bIsDataflowEmbedded = false;
202 Вызывает AssetData.GetTagValue(IsDataflowEmbeddedRegistryTag, bIsDataflowEmbedded)
204 Если (bHasDataflowAsset)
206   Объявляет — const FSlateBrush* DataflowAssetIconBrush = FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x").GetIcon();
209   Объявляет — constexpr float Padding = 4.f;
210   Объявляет — constexpr float OuterBoxSize = 16.f;
211   Объявляет — TSharedRef<SWidget> BorderWidget = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("AssetThumbnail", ".AssetThumbnailStatusBar")) [ SNew(SBox) .WidthOverride(OuterBoxSize) .HeightOverride(OuterBoxSize) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(DataflowAssetIconBrush) .ColorAndOpacity(bIsDataflowEmbedded ? FSlateColor(FLinearColor::White) : FSlateColor(FLinearColor::Yellow) ) ] ];
231   Объявляет — auto VisibilityBasedOnSizeLambda = [BorderWidget]() -> EVisibility { TSharedPtr<SWidget> Parent = BorderWidget->GetParentWidget(); while (Parent) { if (Parent->GetType() == SAssetListViewRow::StaticWidgetClass().GetWidgetType()) { if (Parent->GetDesiredSize().Y < OuterBoxSize * 3.f) { return EVisibility::Collapsed; } } Parent = Parent->GetParentWidget(); } return EVisibility::Visible; };
248   Возвращает SNew(SBox) .Padding(Padding, Padding, Padding, Padding) .Visibility_Lambda(MoveTemp(VisibilityBasedOnSizeLambda)) [ BorderWidget ]
255 Возвращает SNullWidget::NullWidget
```

<a id="sym-131374"></a>

## UE::Dataflow::Private::OnGenerateDataflowAssetBindingIcons::__anone1707a1a0102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModule.cpp, строка 232 · function

```
EVisibility UE::Dataflow::Private::OnGenerateDataflowAssetBindingIcons::__anone1707a1a0102()
```

Лямбда AST · строки 232–246

```
231 Захват лямбды — [BorderWidget]
233 Объявляет — TSharedPtr<SWidget> Parent = BorderWidget->GetParentWidget();
234 Цикл с условием — while (Parent)
236   Если (Parent->GetType() == SAssetListViewRow::StaticWidgetClass().GetWidgetType())
238     Если (Parent->GetDesiredSize().Y < OuterBoxSize * 3.f)
240       Возвращает EVisibility::Collapsed
243   Записывает в Parent значение Parent->GetParentWidget()
245 Возвращает EVisibility::Visible
```

<a id="sym-131375"></a>

## UE::Dataflow::Private::OnGenerateDataflowAssetBindingTooltip

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModule.cpp, строка 258 · function

```
TSharedRef<SWidget> UE::Dataflow::Private::OnGenerateDataflowAssetBindingTooltip(const FAssetData & AssetData)
```

AST · строки 258–288

```
260 Объявляет — bool bHasDataflowAsset = false;
261 Вызывает AssetData.GetTagValue(HasDataflowRegistryTag, bHasDataflowAsset)
263 Объявляет — bool bIsDataflowEmbedded = false;
264 Вызывает AssetData.GetTagValue(IsDataflowEmbeddedRegistryTag, bIsDataflowEmbedded)
266 Если (bHasDataflowAsset)
268   Объявляет — FText TooltipText;
269   Если (bIsDataflowEmbedded)
271     Записывает в TooltipText значение LOCTEXT("DataflowIndicatorTooltip_EmbeddedText", "Embedded Dataflow Graph")
273   Иначе
276     Объявляет — const FText DataflowAssetPathName = FText::FromString(AssetData.GetObjectPathString());
277     Записывает в TooltipText значение FText::Format(LOCTEXT("DataflowIndicatorTooltip_Format", "Shared Dataflow Asset : {0}"), DataflowAssetPathName)
280   Объявляет — const float Padding = 8.f;
281   Объявляет — const float OuterBoxSize = 16.f;
282   Возвращает SNew(STextBlock) .Text(TooltipText) .Font(FAppStyle::GetFontStyle("ContentBrowser.Tooltip.EntryFont"))
287 Возвращает SNullWidget::NullWidget
```

<a id="sym-131376"></a>

## FDataflowEditorModule::StartupModule

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModule.cpp, строка 293 · function

```
void FDataflowEditorModule::StartupModule()
```

AST · строки 293–426

```
295 Объявляет — using namespace UE::Dataflow::Private;
297 Ветка препроцессора — #if WITH_EDITOR
299   Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
301     Вызывает SettingsModule->RegisterSettings("Editor", "ContentEditors", "DataflowEditor", LOCTEXT("DataflowEditorLabel", "Dataflow Editor"), LOCTEXT("DataflowEditorDesc", "Dataflow Editor Settings"), GetMutableDefault<UDataflowEditorUserSettings>() )
310 Вызывает FDataflowEditorStyle::Get()
313 Если (FPropertyEditorModule* const PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
315   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(ScalarVertexPropertyGroupName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&UE::Dataflow::FScalarVertexPropertyGroupCustomization::MakeInstance))
316   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(DataflowFunctionPropertyName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&UE::Dataflow::FFunctionPropertyCustomization::MakeInstance))
317   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(DataflowVariableOverridesName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDataflowVariableOverridesDetails::MakeInstance))
318   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(DataflowFreezeActionsName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&UE::Dataflow::FFreezeActionsCustomization::MakeInstance))
320   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(DataflowColorRampName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&UE::Dataflow::FDataflowColorRampCustomization::MakeInstance))
321   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(DataflowLinearColorRampName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&UE::Dataflow::FDataflowLinearColorRampCustomization::MakeInstance))
323   Вызывает UE::Dataflow::RegisterAnyTypeCustomizations(*PropertyModule)
326 Вызывает UE::Dataflow::RenderingCallbacks()
328 Объявляет — UE::Dataflow::FDataflowToolRegistry& ToolRegistry = UE::Dataflow::FDataflowToolRegistry::Get();
329 Объявляет — TSharedRef<const FDataflowToolActionCommandBindings> Actions = MakeShared<FDataflowToolActionCommandBindings>();
331 Вызывает ToolRegistry.AddNodeToToolMapping(FDataflowCollectionAddScalarVertexPropertyNode::StaticType(), NewObject<UDataflowEditorVertexAttributePaintToolBuilder>(), Actions, FSlateIcon(FName("DataflowEditorStyle"), FName("Dataflow.PaintWeightMap")), LOCTEXT("AddWeightMapNodeButtonText", "Paint Weight Map"))
335 Вызывает ToolRegistry.AddNodeToToolMapping(FDataflowCollectionEditSkinWeightsNode::StaticType(), NewObject<UDataflowEditorSkinWeightsPaintToolBuilder>(), Actions, FSlateIcon(FName("DataflowEditorStyle"), FName("Dataflow.EditSkinWeights")), LOCTEXT("AddSkinWeightNodeButtonText", "Edit Skin Weights"))
339 Вызывает ToolRegistry.AddNodeToToolMapping(FDataflowCollectionEditSkeletonBonesNode::StaticType(), NewObject<UDataflowEditorEditSkeletonBonesToolBuilder>(), Actions, FSlateIcon(FName("DataflowEditorStyle"), FName("Dataflow.EditSkeletonBones")), LOCTEXT("AddSkeletonEditNodeButtonText", "Edit Skeleton Bones"))
343 Вызывает ToolRegistry.AddNodeToToolMapping(FDataflowSelectionToolNode::StaticType(), NewObject<UDataflowMeshSelectionToolBuilder>(), Actions, FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.StrictBoxSelect"), LOCTEXT("AddSelectionNodeButtonText", "Selection"))
347 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowCorrectSkinWeightsNode)
348 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowGetSkinningSelectionNode)
349 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSetSkinningSelectionNode)
351 Объявляет — UE::Dataflow::FDataflowConstructionVisualizationRegistry& ConstructionVisualizationRegistry = UE::Dataflow::FDataflowConstructionVisualizationRegistry::GetInstance();
352 Вызывает ConstructionVisualizationRegistry.RegisterVisualization(MakeUnique<UE::Dataflow::FMeshStatsConstructionVisualization>())
353 Вызывает ConstructionVisualizationRegistry.RegisterVisualization(MakeUnique<UE::Dataflow::FDebugDrawText3dVisualization>())
355 Вызывает FDataflowEditorCommands::Register()
358 Вызывает UE::Dataflow::Private::RegisterStaticMeshRenderableTypes()
359 Вызывает UE::Dataflow::Private::RegisterSkeletalMeshRenderableTypes()
360 Вызывает UE::Dataflow::Private::RegisterDynamicMeshRenderableTypes()
361 Вызывает UE::Dataflow::Private::RegisterGeometryCollectionRenderableTypes()
362 Вызывает UE::Dataflow::Private::RegisterGeometryCollectionProximityRenderableTypes()
363 Вызывает UE::Dataflow::Private::RegisterPointRenderableTypes()
364 Вызывает UE::Dataflow::Private::RegisterPointArrayRenderableTypes()
365 Вызывает UE::Dataflow::Private::RegisterBoxRenderableTypes()
366 Вызывает UE::Dataflow::Private::RegisterSphereRenderableTypes()
367 Вызывает UE::Dataflow::Private::RegisterMaterialRenderableTypes()
368 Вызывает UE::Dataflow::Private::RegisterTextureRenderableTypes()
369 Вызывает UE::Dataflow::Private::RegisterSamplerRenderableTypes()
370 Вызывает UE::Dataflow::Private::RegisterPlaneRenderableTypes()
371 Вызывает UE::Dataflow::Private::RegisterPhysicsAssetRenderableTypes()
374 Если (FContentBrowserModule* ContentBrowserModule = FModuleManager::Get().GetModulePtr<FContentBrowserModule>(TEXT("ContentBrowser")))
376   Записывает в AssetViewExtraStateGeneratorHandle значение ContentBrowserModule->AddAssetViewExtraStateGenerator(FAssetViewExtraStateGenerator( FOnGenerateAssetViewExtraStateIndicators::CreateStatic(&UE::Dataflow::Private::OnGenerateDataflowAssetBindingIcons), FOnGenerateAssetViewExtraStateIndicators::CreateStatic(&UE::Dataflow::Private::OnGenerateDataflowAssetBindingTooltip) ))
382 Вызывает FDataflowAttachmentFactory::Get().Register(USkeletalMesh::StaticClass()->GetFName(), [](UObject* Owner) { return NewObject<UDataflowSkeletalMeshAttachment>(Owner); })
383 Записывает в SkeletalMeshDataflowMenusHandle значение UE::DataflowAssetDefinitionHelpers::RegisterDataflowAssetMenus(USkeletalMesh::StaticClass())
385 Объявляет — const FSlateIcon SkeletalMeshIcon(FAppStyle::GetAppStyleSetName(), "Icons.SkeletalMesh");
388 Вызывает FDataflowTemplateRegistry::Get().RegisterTemplateAsset( USkeletalMesh::StaticClass(), { .AssetPath = FSoftObjectPath(TEXT("/Dataflow/Templates/SKM/DF_SKM_FromMesh_Template.DF_SKM_FromMesh_Template")), .DisplayName = LOCTEXT("Dataflow_SkeletalMesh_FromMesh_Template_Label", "Skeletonizer Template"), .Tooltip = LOCTEXT("Dataflow_SkeletalMesh_FromMesh_Template_Tooltip", "Dataflow graph that procedurally generates a skeleton mesh and associated skeleton from a static mesh using medial skeleton nodes"), .Icon = SkeletalMeshIcon })
398 Вызывает FDataflowTemplateRegistry::Get().RegisterTemplateAsset( USkeletalMesh::StaticClass(), { .AssetPath = FSoftObjectPath(TEXT("/Dataflow/Templates/SKM/DF_SKM_SubD_Template.DF_SKM_SubD_Template")), .DisplayName = LOCTEXT("Dataflow_SkeletalMesh_Subd_Template_Label", "Subdivision Template"), .Tooltip = LOCTEXT("Dataflow_SkeletalMesh_Subd_Template_Tooltip", "Dataflow graph that subdivides a base skeletal mesh into a high resolution one. It is recommended to set this Dataflow on a copy of the base skeletal mesh you are trying to subdivide"), .Icon = SkeletalMeshIcon })
408 Вызывает FDataflowTemplateRegistry::Get().RegisterTemplateAsset( USkeletalMesh::StaticClass(), { .AssetPath = FSoftObjectPath(TEXT("/Dataflow/Templates/SKM/DF_SKM_MeshSplit_Template.DF_SKM_MeshSplit_Template")), .DisplayName = LOCTEXT("Dataflow_SkeletalMesh_MeshSplit_Template_Label", "Mesh Split Template"), .Tooltip = LOCTEXT("Dataflow_SkeletalMesh_MeshSplit_Template_Tooltip", "Dataflow graph that takes a static mesh, split it by mesh island and create a skeletal mesh and skeleton out of it, where each part of the mesh is a assigned a unique bone"), .Icon = SkeletalMeshIcon })
418 Вызывает FDataflowTemplateRegistry::Get().RegisterTemplateAsset( USkeletalMesh::StaticClass(), { .AssetPath = FSoftObjectPath(TEXT("/Dataflow/Templates/SKM/DF_SKM_ReimportFromMesh_Template.DF_SKM_ReimportFromMesh_Template")), .DisplayName = LOCTEXT("Dataflow_SkeletalMesh_ReimportMesh_Template_Label", "Re-Import From Static Mesh Template"), .Tooltip = LOCTEXT("Dataflow_SkeletalMesh_ReimportMesh_Template_Tooltip", "Dataflow graph that update the topology of a skeletal mesh from a static mesh ( attributes and materials are transfered over ) \n IMPORTANT : once the dataflow is assigned and configured, use the 'Asset context menu > Scripted Asset Actions > Reimport from mesh' to update the skeletal mesh"), .Icon = SkeletalMeshIcon })
```

<a id="sym-131377"></a>

## FDataflowEditorModule::StartupModule::__anone1707a1a0202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModule.cpp, строка 382 · function

```
FDataflowEditorModule::StartupModule::__anone1707a1a0202(UObject* Owner)
```

Лямбда AST · строки 382–382

```
382 Захват лямбды — []
382 Возвращает NewObject<UDataflowSkeletalMeshAttachment>(Owner)
```

<a id="sym-131378"></a>

## FDataflowEditorModule::ShutdownModule

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorModule.cpp, строка 428 · function

```
void FDataflowEditorModule::ShutdownModule()
```

AST · строки 428–473

```
430 Объявляет — using namespace UE::Dataflow::Private;
432 Вызывает UE::DataflowAssetDefinitionHelpers::UnregisterDataflowAssetMenus(SkeletalMeshDataflowMenusHandle)
434 Если (FContentBrowserModule* ContentBrowserModule = FModuleManager::Get().GetModulePtr<FContentBrowserModule>(TEXT("ContentBrowser")))
436   Если (AssetViewExtraStateGeneratorHandle.IsValid())
438     Вызывает ContentBrowserModule->RemoveAssetViewExtraStateGenerator(AssetViewExtraStateGeneratorHandle)
442 Вызывает FEditorModeRegistry::Get().UnregisterMode(UDataflowEditorMode::EM_DataflowEditorModeId)
445 Если (FPropertyEditorModule* const PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
447   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(ScalarVertexPropertyGroupName)
448   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(DataflowFunctionPropertyName)
449   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(DataflowVariableOverridesName)
450   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(DataflowFreezeActionsName)
451   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(DataflowColorRampName)
452   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(DataflowLinearColorRampName)
454   Вызывает UE::Dataflow::UnregisterAnyTypeCustomizations(*PropertyModule)
457 Вызывает FDataflowEditorCommands::Unregister()
459 Объявляет — UE::Dataflow::FDataflowToolRegistry& ToolRegistry = UE::Dataflow::FDataflowToolRegistry::Get();
460 Вызывает ToolRegistry.RemoveNodeToToolMapping(FDataflowCollectionAddScalarVertexPropertyNode::StaticType())
461 Вызывает ToolRegistry.RemoveNodeToToolMapping(FDataflowCollectionEditSkinWeightsNode::StaticType())
462 Вызывает ToolRegistry.RemoveNodeToToolMapping(FDataflowCollectionEditSkeletonBonesNode::StaticType())
463 Вызывает ToolRegistry.RemoveNodeToToolMapping(FDataflowSelectionToolNode::StaticType())
465 Объявляет — UE::Dataflow::FDataflowConstructionVisualizationRegistry& ConstructionVisualizationRegistry = UE::Dataflow::FDataflowConstructionVisualizationRegistry::GetInstance();
466 Вызывает ConstructionVisualizationRegistry.DeregisterVisualization(UE::Dataflow::FMeshStatsConstructionVisualization::Name)
467 Вызывает ConstructionVisualizationRegistry.DeregisterVisualization(UE::Dataflow::FDebugDrawText3dVisualization::Name)
469 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
471   Вызывает SettingsModule->UnregisterSettings("Editor", "ContentEditors", "DataflowEditor")
```

<a id="sym-131379"></a>

## UDataflowEditorOptions::UDataflowEditorOptions

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorOptions.cpp, строка 8 · function

```
UDataflowEditorOptions::UDataflowEditorOptions(class FObjectInitializer const & ObjectInitializer)
```

AST · строки 8–20

```
11 Записывает в ConstructionViewFOV значение 75.0f
13 Записывает в bConstructionViewFixedExposure значение true
14 Записывает в ConstructionProfileName значение UDefaultEditorProfiles::EditingProfileName.ToString()
17 Записывает в SimulationViewFOV значение 75.0f
18 Записывает в bSimulationViewFixedExposure значение false
19 Записывает в SimulationProfileName значение UDefaultEditorProfiles::GreyAmbientProfileName.ToString()
```

<a id="sym-131380"></a>

## UDataflowEditorOptions::GetCategoryName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorOptions.cpp, строка 22 · function

```
FName UDataflowEditorOptions::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает TEXT("Plugins")
```

<a id="sym-131381"></a>

## UDataflowEditorOptions::GetSectionText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorOptions.cpp, строка 29 · function

```
FText UDataflowEditorOptions::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "DataflowEditorPlugin", "DataflowEditorSettingsSection", "Dataflow Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает NSLOCTEXT("DataflowEditorPlugin", "DataflowEditorSettingsSection", "Dataflow Editor")
```

<a id="sym-131382"></a>

## UDataflowEditorOptions::GetCategoryName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorOptions.h, строка 78 · prototype

```
FName UDataflowEditorOptions::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131380)

Комментарий исходника

```
UDeveloperSettings overrides
```

<a id="sym-131383"></a>

## UDataflowEditorOptions::GetSectionText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorOptions.h, строка 81 · prototype

```
FText UDataflowEditorOptions::GetSectionText() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131381)

<a id="sym-131384"></a>

## UE::Dataflow::Private::AddObjectColumns

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 28 · function

```
void UE::Dataflow::Private::AddObjectColumns(UE::Editor::DataStorage::ICoreProvider * DataStorage,const UE::Editor::DataStorage::RowHandle & Row,const bool bIsConstruction)
```

AST · строки 28–44

```
30 Если (bIsConstruction)
32   Вызывает DataStorage->AddColumn<FDataflowConstructionObjectTag>(Row)
34 Иначе
36   Вызывает DataStorage->AddColumn<FDataflowSimulationObjectTag>(Row)
38 Вызывает DataStorage->AddColumn<FTypedElementSyncFromWorldTag>(Row)
39 Вызывает DataStorage->AddColumn<FTypedElementLabelColumn>(Row)
40 Вызывает DataStorage->AddColumn<FTypedElementLabelHashColumn>(Row)
41 Вызывает DataStorage->AddColumn<FVisibleInEditorColumn>(Row)
42 Вызывает DataStorage->AddColumn<FTableRowParentColumn>(Row)
43 Вызывает DataStorage->AddColumn<FDataflowSceneTypeColumn>(Row)
```

<a id="sym-131385"></a>

## FDataflowPreviewSceneBase::FDataflowPreviewSceneBase

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 53 · function

```
FDataflowPreviewSceneBase::FDataflowPreviewSceneBase(FPreviewScene::ConstructionValues ConstructionValues,UDataflowEditor * InEditor,const FName & InActorName)
```

AST · строки 53–69

```
54 Инициализирует — : FAdvancedPreviewScene(ConstructionValues) , DataflowEditor(InEditor)
58 Вызывает DefaultSettings->OnAssetViewerSettingsChanged().Remove(RefreshDelegate)
59 Записывает в RefreshDelegate значение DefaultSettings->OnAssetViewerSettingsChanged().AddRaw(this, &FDataflowPreviewSceneBase::OnAssetViewerSettingsRefresh)
61 Объявляет — FActorSpawnParameters SpawnParameters;
62 Записывает в SpawnParameters.Name значение InActorName
63 Записывает в RootSceneActor значение GetWorld()->SpawnActor<AActor>(AActor::StaticClass(), SpawnParameters)
65 Вызывает check(DataflowEditor)
67 Вызывает SetFloorVisibility(bDataflowShowFloorDefault, false)
68 Вызывает SetEnvironmentVisibility(bDataflowShowEnvironmentDefault, false)
```

<a id="sym-131386"></a>

## FDataflowPreviewSceneBase::~FDataflowPreviewSceneBase

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 71 · function

```
FDataflowPreviewSceneBase::~FDataflowPreviewSceneBase()
```

AST · строки 71–75

```
73 Вызывает UnregisterSceneElements()
74 Вызывает ModifySceneElements().Reset()
```

<a id="sym-131387"></a>

## FDataflowPreviewSceneBase::GetEditorContent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 77 · function

```
TObjectPtr<UDataflowBaseContent> & FDataflowPreviewSceneBase::GetEditorContent()
```

Возвращает результат DataflowEditor->GetEditorContent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 77–80

```
79 Возвращает DataflowEditor->GetEditorContent()
```

<a id="sym-131388"></a>

## FDataflowPreviewSceneBase::GetEditorContent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 82 · function

```
const TObjectPtr<UDataflowBaseContent> & FDataflowPreviewSceneBase::GetEditorContent() const
```

Возвращает результат DataflowEditor->GetEditorContent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–85

```
84 Возвращает DataflowEditor->GetEditorContent()
```

<a id="sym-131389"></a>

## FDataflowPreviewSceneBase::GetTerminalContents

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 87 · function

```
TArray<TObjectPtr<UDataflowBaseContent>> & FDataflowPreviewSceneBase::GetTerminalContents()
```

Возвращает результат DataflowEditor->GetTerminalContents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87–90

```
89 Возвращает DataflowEditor->GetTerminalContents()
```

<a id="sym-131390"></a>

## FDataflowPreviewSceneBase::GetTerminalContents

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 92 · function

```
const TArray<TObjectPtr<UDataflowBaseContent>> & FDataflowPreviewSceneBase::GetTerminalContents() const
```

Возвращает результат DataflowEditor->GetTerminalContents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 92–95

```
94 Возвращает DataflowEditor->GetTerminalContents()
```

<a id="sym-131391"></a>

## FDataflowPreviewSceneBase::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 97 · function

```
void FDataflowPreviewSceneBase::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 97–104

```
99 Вызывает FAdvancedPreviewScene::AddReferencedObjects(Collector)
100 Если (const TObjectPtr<UDataflowBaseContent> EditorContent = GetEditorContent())
102   Вызывает EditorContent->AddContentObjects(Collector)
```

<a id="sym-131392"></a>

## FDataflowPreviewSceneBase::IsComponentSelected

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 106 · function

```
bool FDataflowPreviewSceneBase::IsComponentSelected(const UPrimitiveComponent * InComponent) const
```

AST · строки 106–120

```
108 Если (DataflowModeManager.IsValid())
110   Если (const UTypedElementSelectionSet* const TypedElementSelectionSet = DataflowModeManager->GetEditorSelectionSet())
112     Если (const FTypedElementHandle ComponentElement = UEngineElementsLibrary::AcquireEditorComponentElementHandle(InComponent))
114       Объявляет — const bool bElementSelected = TypedElementSelectionSet->IsElementSelected(ComponentElement, FTypedElementIsSelectedOptions());
115       Возвращает bElementSelected
119 Возвращает false
```

<a id="sym-131393"></a>

## FDataflowPreviewSceneBase::GetBoundingBox

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 122 · function

```
FBox FDataflowPreviewSceneBase::GetBoundingBox() const
```

AST · строки 122–164

```
124 Объявляет — FBox SceneBounds(ForceInitToZero);
125 Если (DataflowModeManager.IsValid())
127   Объявляет — USelection* const SelectedComponents = DataflowModeManager->GetSelectedComponents();
129   Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
130   Объявляет — const int32 NumSelected = SelectedComponents ? SelectedComponents->GetSelectedObjects(SelectedObjects): 0;
132   Если (NumSelected > 0)
134     Перебор — for(const TWeakObjectPtr<UObject> SelectedObject : SelectedObjects)
136       Если (const UPrimitiveComponent* SelectedComponent = Cast<UPrimitiveComponent>(SelectedObject))
138         Обновляет SceneBounds операцией += с SelectedComponent->Bounds.GetBox()
142   Иначе
144     Перебор — for(const IDataflowDebugDrawInterface::FDataflowElementsType::ElementType& SceneElement : GetSceneElements())
146       Если (SceneElement.IsValid() && SceneElement->bIsSelected)
148         Обновляет SceneBounds операцией += с SceneElement->BoundingBox
151     Если (!SceneBounds.IsValid)
153       Вызывает RootSceneActor->ForEachComponent<UPrimitiveComponent>(false, [&](const UPrimitiveComponent* InPrimComp) { if (InPrimComp->IsRegistered() && InPrimComp != Cast<UPrimitiveComponent>(DebugDrawComponent.Get())) { SceneBounds += InPrimComp->Bounds.GetBox(); } })
163 Возвращает SceneBounds
```

<a id="sym-131394"></a>

## FDataflowPreviewSceneBase::GetBoundingBox::__anon8b85b37f0102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 154 · function

```
FDataflowPreviewSceneBase::GetBoundingBox::__anon8b85b37f0102(const UPrimitiveComponent* InPrimComp)
```

Лямбда AST · строки 154–159

```
153 Захват лямбды — [&]
155 Если (InPrimComp->IsRegistered() && InPrimComp != Cast<UPrimitiveComponent>(DebugDrawComponent.Get()))
157   Обновляет SceneBounds операцией += с InPrimComp->Bounds.GetBox()
```

<a id="sym-131395"></a>

## FDataflowPreviewSceneBase::OnAssetViewerSettingsRefresh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 167 · function

```
void FDataflowPreviewSceneBase::OnAssetViewerSettingsRefresh(const FName & InPropertyName)
```

AST · строки 167–192

```
170 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, ProfileName))
172   Записывает в CurrentProfileIndex значение DefaultSettings->Profiles.IsValidIndex(CurrentProfileIndex) ? CurrentProfileIndex : 0
173   Записывает в PreviousRotation значение DefaultSettings->Profiles[CurrentProfileIndex].LightingRigRotation
174   Записывает в UILightingRigRotationDelta значение 0.0f
176   Вызывает UpdateScene(DefaultSettings->Profiles[CurrentProfileIndex])
178 Иначе
178   Если (DefaultSettings->Profiles.IsValidIndex(CurrentProfileIndex))
180     Объявляет — const bool bNameNone = InPropertyName == NAME_None;
182     Объявляет — const bool bUpdateEnvironment = (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, EnvironmentCubeMap)) || (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, LightingRigRotation) || (InPropertyName == GET_MEMBER_NAME_CHECKED(UAssetViewerSettings, Profiles)));
183     Объявляет — const bool bUpdateSkyLight = bUpdateEnvironment || (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, SkyLightIntensity) || InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, bUseSkyLighting) || (InPropertyName == GET_MEMBER_NAME_CHECKED(UAssetViewerSettings, Profiles)));
184     Объявляет — const bool bUpdateDirectionalLight = (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, DirectionalLightIntensity)) || (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, DirectionalLightColor));
185     Объявляет — const bool bUpdatePostProcessing = (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, PostProcessingSettings)) || (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, bPostProcessingEnabled));
187     Обновляет UILightingRigRotationDelta операцией += с PreviousRotation - DefaultSettings->Profiles[CurrentProfileIndex].LightingRigRotation
188     Записывает в PreviousRotation значение DefaultSettings->Profiles[CurrentProfileIndex].LightingRigRotation
190     Вызывает UpdateScene(DefaultSettings->Profiles[CurrentProfileIndex], bUpdateSkyLight || bNameNone, bUpdateEnvironment || bNameNone, bUpdatePostProcessing || bNameNone, bUpdateDirectionalLight || bNameNone)
```

<a id="sym-131396"></a>

## FDataflowPreviewSceneBase::SetCurrentProfileIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 194 · function

```
void FDataflowPreviewSceneBase::SetCurrentProfileIndex(int32 NewProfileIndex)
```

Выполняет присваивание CurrentProfileIndex из NewProfileIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 194–197

```
196 Записывает в CurrentProfileIndex значение NewProfileIndex
```

<a id="sym-131397"></a>

## FDataflowPreviewSceneBase::AddSceneObject

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 199 · function

```
void FDataflowPreviewSceneBase::AddSceneObject(UObject * SceneObject,const bool bIsConstruction) const
```

AST · строки 199–217

```
201 Объявляет — using namespace UE::Editor::DataStorage;
202 Если (ICompatibilityProvider* Compatibility = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
204   Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
206     Объявляет — RowHandle Row = Compatibility->FindRowWithCompatibleObject(SceneObject);
208     Если (Row == InvalidRowHandle)
210       Записывает в Row значение Compatibility->AddCompatibleObjectExplicit(SceneObject)
213     Вызывает UE::Dataflow::Private::AddObjectColumns(DataStorage, Row, bIsConstruction)
214     Вызывает DataStorage->AddColumn<FDataflowSceneObjectTag>(Row, GetEditorContent()->GetDataflowOwner()->GetFName())
```

<a id="sym-131398"></a>

## FDataflowPreviewSceneBase::AddSceneStruct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 219 · function

```
void FDataflowPreviewSceneBase::AddSceneStruct(void * SceneStruct,const TWeakObjectPtr<const UScriptStruct> TypeInfo,bool bIsConstruction) const
```

AST · строки 219–237

```
221 Объявляет — using namespace UE::Editor::DataStorage;
222 Если (ICompatibilityProvider* Compatibility = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
224   Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
226     Объявляет — RowHandle Row = Compatibility->FindRowWithCompatibleObjectExplicit(SceneStruct);
228     Если (Row == InvalidRowHandle)
230       Записывает в Row значение Compatibility->AddCompatibleObjectExplicit(SceneStruct, TypeInfo)
233     Вызывает UE::Dataflow::Private::AddObjectColumns(DataStorage, Row, bIsConstruction)
234     Вызывает DataStorage->AddColumn<FDataflowSceneStructTag>(Row, GetEditorContent()->GetDataflowOwner()->GetFName())
```

<a id="sym-131399"></a>

## FDataflowPreviewSceneBase::RemoveSceneObject

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 239 · function

```
void FDataflowPreviewSceneBase::RemoveSceneObject(UObject * SceneObject) const
```

AST · строки 239–247

```
241 Объявляет — using namespace UE::Editor::DataStorage;
243 Если (ICompatibilityProvider* Compatibility = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
245   Вызывает Compatibility->RemoveCompatibleObject(SceneObject)
```

<a id="sym-131400"></a>

## FDataflowPreviewSceneBase::RemoveSceneStruct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 249 · function

```
void FDataflowPreviewSceneBase::RemoveSceneStruct(void * SceneStruct) const
```

AST · строки 249–257

```
251 Объявляет — using namespace UE::Editor::DataStorage;
253 Если (ICompatibilityProvider* Compatibility = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
255   Вызывает Compatibility->RemoveCompatibleObject(SceneStruct)
```

<a id="sym-131401"></a>

## FDataflowPreviewSceneBase::UnregisterSceneElements

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 259 · function

```
void FDataflowPreviewSceneBase::UnregisterSceneElements()
```

AST · строки 259–268

```
261 Перебор — for(IDataflowDebugDrawInterface::FDataflowElementsType::ElementType& SceneElement : ModifySceneElements())
263   Если (SceneElement.IsValid())
265     Вызывает RemoveSceneStruct(SceneElement.Get())
```

<a id="sym-131402"></a>

## FDataflowPreviewSceneBase::RegisterSceneElements

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 270 · function

```
void FDataflowPreviewSceneBase::RegisterSceneElements(const bool bIsConstruction)
```

AST · строки 270–279

```
272 Перебор — for(IDataflowDebugDrawInterface::FDataflowElementsType::ElementType& SceneElement : ModifySceneElements())
274   Если (SceneElement.IsValid())
276     Вызывает AddSceneStruct(SceneElement.Get(), FDataflowBaseElement::StaticStruct(), bIsConstruction)
```

<a id="sym-131403"></a>

## FDataflowPreviewSceneBase::GetSelectedComponents

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorPreviewSceneBase.cpp, строка 281 · function

```
USelection * FDataflowPreviewSceneBase::GetSelectedComponents() const
```

AST · строки 281–284

```
283 Возвращает DataflowModeManager ? DataflowModeManager->GetSelectedComponents() : nullptr
```

<a id="sym-131404"></a>

## FDataflowEditorStyle::FDataflowEditorStyle

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorStyle.h, строка 16 · function

```
FDataflowEditorStyle::FDataflowEditorStyle()
```

AST · строки 16–61

```
16 Инициализирует — : FSlateStyleSet("DataflowEditorStyle")
18 Объявляет — const FVector2D Icon16x16(16.f, 16.f);
19 Объявляет — const FVector2D Icon28x14(28.f, 14.f);
20 Объявляет — const FVector2D Icon20x20(20.f, 20.f);
21 Объявляет — const FVector2D Icon24x24(24.f, 24.f);
22 Объявляет — const FVector2D Icon40x40(40.f, 40.f);
23 Объявляет — const FVector2D Icon64x64(64.f, 64.f);
25 Объявляет — const FVector2D ToolbarIconSize = Icon20x20;
27 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
28 Вызывает SetContentRoot(IPluginManager::Get().FindPlugin("Dataflow")->GetBaseDir() / TEXT("Resources"))
30 Вызывает Set("ClassIcon.Dataflow", new IMAGE_BRUSH_SVG("DataflowAsset_16", Icon16x16))
31 Вызывает Set("ClassThumbnail.Dataflow", new IMAGE_BRUSH_SVG("DataflowAsset_64", Icon64x64))
33 Вызывает Set("Dataflow.Render.Unknown", new IMAGE_BRUSH("Slate/Switch_Undetermined_56x_28x", Icon28x14))
34 Вызывает Set("Dataflow.Render.Disabled", new IMAGE_BRUSH("Slate/Switch_OFF_56x_28x", Icon28x14))
35 Вызывает Set("Dataflow.Render.Enabled", new IMAGE_BRUSH("Slate/Switch_ON_56x_28x", Icon28x14))
37 Вызывает Set("Dataflow.Cached.False", new IMAGE_BRUSH("Slate/status_grey", Icon16x16))
38 Вызывает Set("Dataflow.Cached.True", new IMAGE_BRUSH("Slate/status_green", Icon16x16))
40 Вызывает Set("Dataflow.SelectObject", new IMAGE_BRUSH("Slate/Dataflow_SelectObject_40x", Icon40x40))
41 Вызывает Set("Dataflow.SelectFace", new IMAGE_BRUSH("Slate/Dataflow_SelectFace_40x", Icon40x40))
42 Вызывает Set("Dataflow.SelectVertex", new IMAGE_BRUSH("Slate/Dataflow_SelectVertex_40x", Icon40x40))
44 Вызывает Set("Dataflow.FreezeNode", new IMAGE_BRUSH("Slate/Dataflow_FreezeNode_24x", Icon24x24))
47 Вызывает Set("Dataflow.PaintWeightMap", new IMAGE_BRUSH_SVG("Slate/Dataflow_WeightMap", Icon20x20))
48 Вызывает Set("Dataflow.EditSkinWeights", new IMAGE_BRUSH_SVG("Slate/Dataflow_SkinWeight", Icon20x20))
49 Вызывает Set("Dataflow.EditSkeletonBones", new IMAGE_BRUSH_SVG("Slate/Dataflow_EditSkeleton", Icon20x20))
52 Вызывает Set("Dataflow.ResetSimulation", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Undo", Icon20x20))
53 Вызывает Set("Dataflow.LockSimulation", new CORE_IMAGE_BRUSH_SVG("Starship/Common/lock", Icon20x20))
54 Вызывает Set("Dataflow.UnlockSimulation", new CORE_IMAGE_BRUSH_SVG("Starship/Common/lock-unlocked", Icon20x20))
56 Записывает в DefaultMaterial значение Cast<UMaterial>(StaticLoadObject(UMaterial::StaticClass(), NULL, TEXT("/Engine/BasicShapes/BasicShapeMaterial")))
57 Записывает в VertexMaterial значение Cast<UMaterial>(StaticLoadObject(UMaterial::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/Dataflow/DataflowVertexMaterial")))
58 Записывает в DefaultTwoSidedMaterial значение Cast<UMaterial>(StaticLoadObject(UMaterial::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/Dataflow/DataflowTwoSidedVertexMaterial")))
60 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-131405"></a>

## FDataflowEditorStyle::~FDataflowEditorStyle

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorStyle.h, строка 63 · function

```
FDataflowEditorStyle::~FDataflowEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-131406"></a>

## FDataflowEditorStyle::Get

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorStyle.h, строка 77 · function

```
FDataflowEditorStyle & FDataflowEditorStyle::Get()
```

Границы Ctags · строки 77–81

```
79 Объявляет — static FDataflowEditorStyle Inst;
80 Возвращает Inst
```

<a id="sym-131407"></a>

## FDataflowEditorSubGraphTabSummoner::FDataflowEditorSubGraphTabSummoner

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.cpp, строка 11 · function

```
FDataflowEditorSubGraphTabSummoner::FDataflowEditorSubGraphTabSummoner(TSharedPtr<FDataflowEditorToolkit> InEditorToolkitPtr,FOnCreateGraphEditorWidget CreateGraphEditorWidgetCallback)
```

AST · строки 11–16

```
12 Инициализирует — : FDocumentTabFactoryForObjects<UDataflowSubGraph>("DataflowEditor_SubGraphTab", InEditorToolkitPtr) , EditorToolkitWeakPtr(InEditorToolkitPtr) , OnCreateGraphEditorWidget(CreateGraphEditorWidgetCallback)
15 Пустое тело функции.
```

<a id="sym-131408"></a>

## FDataflowEditorSubGraphTabSummoner::ConstructTabNameForObject

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.cpp, строка 18 · function

```
TAttribute<FText> FDataflowEditorSubGraphTabSummoner::ConstructTabNameForObject(UDataflowSubGraph * DocumentID) const
```

AST · строки 18–21

```
20 Возвращает TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&FDataflowEditorSubGraphTabSummoner::GetGraphDisplayName, (const UEdGraph*)DocumentID))
```

<a id="sym-131409"></a>

## FDataflowEditorSubGraphTabSummoner::GetGraphDisplayName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.cpp, строка 23 · function

```
FText FDataflowEditorSubGraphTabSummoner::GetGraphDisplayName(const UEdGraph * Graph)
```

AST · строки 23–26

```
25 Возвращает FText::FromString(Graph->GetFName().ToString())
```

<a id="sym-131410"></a>

## FDataflowEditorSubGraphTabSummoner::GetDataflowEditorFromTab

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.cpp, строка 28 · function

```
TSharedPtr<SDataflowGraphEditor> FDataflowEditorSubGraphTabSummoner::GetDataflowEditorFromTab(TSharedPtr<SDockTab> Tab) const
```

AST · строки 28–32

```
30 Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(Tab->GetContent());
31 Возвращает StaticCastSharedPtr<SDataflowGraphEditor>(GraphEditor.ToSharedPtr())
```

<a id="sym-131411"></a>

## FDataflowEditorSubGraphTabSummoner::OnTabActivated

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.cpp, строка 34 · function

```
void FDataflowEditorSubGraphTabSummoner::OnTabActivated(TSharedPtr<SDockTab> Tab) const
```

AST · строки 34–43

```
36 Если (TSharedPtr<SDataflowGraphEditor> DataflowEditor = GetDataflowEditorFromTab(Tab))
38   Если (TSharedPtr<FDataflowEditorToolkit> Toolkit = EditorToolkitWeakPtr.Pin())
40     Вызывает Toolkit->SetSubGraphTabActiveState(DataflowEditor, true)
```

<a id="sym-131412"></a>

## FDataflowEditorSubGraphTabSummoner::OnTabForegrounded

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.cpp, строка 46 · function

```
void FDataflowEditorSubGraphTabSummoner::OnTabForegrounded(TSharedPtr<SDockTab> Tab) const
```

AST · строки 46–55

```
48 Если (TSharedPtr<SDataflowGraphEditor> DataflowEditor = GetDataflowEditorFromTab(Tab))
50   Если (TSharedPtr<FDataflowEditorToolkit> Toolkit = EditorToolkitWeakPtr.Pin())
52     Вызывает Toolkit->SetSubGraphTabActiveState(DataflowEditor, true)
```

<a id="sym-131413"></a>

## FDataflowEditorSubGraphTabSummoner::OnTabBackgrounded

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.cpp, строка 57 · function

```
void FDataflowEditorSubGraphTabSummoner::OnTabBackgrounded(TSharedPtr<SDockTab> Tab) const
```

AST · строки 57–67

```
59 Если (TSharedPtr<SDataflowGraphEditor> DataflowEditor = GetDataflowEditorFromTab(Tab))
61   Если (TSharedPtr<FDataflowEditorToolkit> Toolkit = EditorToolkitWeakPtr.Pin())
63     Вызывает Toolkit->SetSubGraphTabActiveState(DataflowEditor, false)
```

<a id="sym-131414"></a>

## FDataflowEditorSubGraphTabSummoner::OnTabRefreshed

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.cpp, строка 69 · function

```
void FDataflowEditorSubGraphTabSummoner::OnTabRefreshed(TSharedPtr<SDockTab> Tab) const
```

AST · строки 69–75

```
71 Если (TSharedPtr<SDataflowGraphEditor> DataflowEditor = GetDataflowEditorFromTab(Tab))
73   Вызывает DataflowEditor->NotifyGraphChanged()
```

<a id="sym-131415"></a>

## FDataflowEditorSubGraphTabSummoner::SaveState

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.cpp, строка 77 · function

```
void FDataflowEditorSubGraphTabSummoner::SaveState(TSharedPtr<SDockTab> Tab,TSharedPtr<FTabPayload> Payload) const
```

AST · строки 77–80

```
78 Пустое тело функции.
```

<a id="sym-131416"></a>

## FDataflowEditorSubGraphTabSummoner::CreateTabBodyForObject

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.cpp, строка 82 · function

```
TSharedRef<SWidget> FDataflowEditorSubGraphTabSummoner::CreateTabBodyForObject(const FWorkflowTabSpawnInfo & Info,UDataflowSubGraph * DocumentID) const
```

AST · строки 82–86

```
84 Вызывает check(Info.TabInfo.IsValid())
85 Возвращает OnCreateGraphEditorWidget.Execute(Info.TabInfo.ToSharedRef(), DocumentID)
```

<a id="sym-131417"></a>

## FDataflowEditorSubGraphTabSummoner::GetTabIconForObject

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.cpp, строка 88 · function

```
const FSlateBrush * FDataflowEditorSubGraphTabSummoner::GetTabIconForObject(const FWorkflowTabSpawnInfo & Info,UDataflowSubGraph * DocumentID) const
```

AST · строки 88–92

```
90 Объявляет — const FSlateBrush* ReturnValue = FAppStyle::GetBrush(TEXT("GraphEditor.Function_16x"));
91 Возвращает ReturnValue
```

<a id="sym-131418"></a>

## FDataflowEditorSubGraphTabSummoner::CreateTabHistoryNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.cpp, строка 94 · function

```
TSharedRef<FGenericTabHistory> FDataflowEditorSubGraphTabSummoner::CreateTabHistoryNode(TSharedPtr<FTabPayload> Payload)
```

AST · строки 94–97

```
96 Возвращает MakeShareable(new FGenericTabHistory(SharedThis(this), Payload))
```

<a id="sym-131419"></a>

## FDataflowEditorSubGraphTabSummoner::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.h, строка 17 · prototype

```
FDataflowEditorSubGraphTabSummoner::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<SGraphEditor>,FOnCreateGraphEditorWidget,TSharedRef<FTabInfo>,UDataflowSubGraph *)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SGraphEditor>,FOnCreateGraphEditorWidget,TSharedRef<FTabInfo>,UDataflowSubGraph *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-131420"></a>

## FDataflowEditorSubGraphTabSummoner::FDataflowEditorSubGraphTabSummoner

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.h, строка 20 · prototype

```
FDataflowEditorSubGraphTabSummoner::FDataflowEditorSubGraphTabSummoner(TSharedPtr<FDataflowEditorToolkit> InEditorToolkitPtr,FOnCreateGraphEditorWidget CreateGraphEditorWidgetCallback)
```

[Разбор связанной реализации](symbols-0132.md#sym-131407)

<a id="sym-131421"></a>

## FDataflowEditorSubGraphTabSummoner::OnTabActivated

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.h, строка 22 · prototype

```
void FDataflowEditorSubGraphTabSummoner::OnTabActivated(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131411)

<a id="sym-131422"></a>

## FDataflowEditorSubGraphTabSummoner::OnTabForegrounded

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.h, строка 24 · prototype

```
void FDataflowEditorSubGraphTabSummoner::OnTabForegrounded(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131412)

<a id="sym-131423"></a>

## FDataflowEditorSubGraphTabSummoner::OnTabBackgrounded

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.h, строка 26 · prototype

```
void FDataflowEditorSubGraphTabSummoner::OnTabBackgrounded(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131413)

<a id="sym-131424"></a>

## FDataflowEditorSubGraphTabSummoner::OnTabRefreshed

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.h, строка 28 · prototype

```
void FDataflowEditorSubGraphTabSummoner::OnTabRefreshed(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131414)

<a id="sym-131425"></a>

## FDataflowEditorSubGraphTabSummoner::SaveState

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.h, строка 30 · prototype

```
void FDataflowEditorSubGraphTabSummoner::SaveState(TSharedPtr<SDockTab> Tab,TSharedPtr<FTabPayload> Payload) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131415)

<a id="sym-131426"></a>

## FDataflowEditorSubGraphTabSummoner::GetGraphDisplayName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.h, строка 33 · prototype

```
FText FDataflowEditorSubGraphTabSummoner::GetGraphDisplayName(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-0132.md#sym-131409)

<a id="sym-131427"></a>

## FDataflowEditorSubGraphTabSummoner::ConstructTabNameForObject

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.h, строка 35 · prototype

```
TAttribute<FText> FDataflowEditorSubGraphTabSummoner::ConstructTabNameForObject(UDataflowSubGraph * DocumentID) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131408)

<a id="sym-131428"></a>

## FDataflowEditorSubGraphTabSummoner::CreateTabBodyForObject

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.h, строка 37 · prototype

```
TSharedRef<SWidget> FDataflowEditorSubGraphTabSummoner::CreateTabBodyForObject(const FWorkflowTabSpawnInfo & Info,UDataflowSubGraph * DocumentID) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131416)

<a id="sym-131429"></a>

## FDataflowEditorSubGraphTabSummoner::GetTabIconForObject

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.h, строка 39 · prototype

```
const FSlateBrush * FDataflowEditorSubGraphTabSummoner::GetTabIconForObject(const FWorkflowTabSpawnInfo & Info,UDataflowSubGraph * DocumentID) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131417)

<a id="sym-131430"></a>

## FDataflowEditorSubGraphTabSummoner::CreateTabHistoryNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.h, строка 41 · prototype

```
TSharedRef<FGenericTabHistory> FDataflowEditorSubGraphTabSummoner::CreateTabHistoryNode(TSharedPtr<FTabPayload> Payload)
```

[Разбор связанной реализации](symbols-0132.md#sym-131418)

<a id="sym-131431"></a>

## FDataflowEditorSubGraphTabSummoner::GetDataflowEditorFromTab

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorSubGraphTabSummoner.h, строка 43 · prototype

```
TSharedPtr<SDataflowGraphEditor> FDataflowEditorSubGraphTabSummoner::GetDataflowEditorFromTab(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131410)

<a id="sym-131432"></a>

## UE::Dataflow::Private::CreateDebugDrawComponent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 123 · function

```
TUniquePtr<IDataflowDebugDrawInterface> UE::Dataflow::Private::CreateDebugDrawComponent(TSharedPtr<FDataflowPreviewSceneBase> & DataflowScene,TObjectPtr<class UDataflowDebugDrawComponent> & DebugDrawComponent)
```

AST · строки 123–149

```
127 Если (DataflowScene && !DebugDrawComponent)
129   Если (TObjectPtr<AActor> RootActor = DataflowScene->GetRootActor())
131     Если (UDataflowDebugDrawComponent* Component = Cast<UDataflowDebugDrawComponent>(RootActor->FindComponentByClass<UDataflowDebugDrawComponent>()))
133       Записывает в DebugDrawComponent значение Cast<UDataflowDebugDrawComponent>(Component)
135     Иначе
137       Записывает в DebugDrawComponent значение NewObject<UDataflowDebugDrawComponent>(RootActor, FName(LOCTEXT("DataflowDebugDrawComponent", "Dataflow Debug Draw Component").ToString()), RF_Transient)
138       Вызывает DebugDrawComponent->RegisterComponentWithWorld(DataflowScene->GetWorld())
143 Вызывает checkf(DebugDrawComponent, TEXT("Could not create or find a DebugDrawComponentComponent"))
145 Объявляет — FDataflowDebugRenderSceneProxy* SceneProxy = static_cast<FDataflowDebugRenderSceneProxy*>(DebugDrawComponent->GetSceneProxy());
146 Вызывает checkf(SceneProxy, TEXT("Could not find a FDataflowDebugRenderSceneProxy on the DebugDrawComponent"))
148 Возвращает MakeUnique<FDataflowDebugDraw>(SceneProxy, DataflowScene->ModifySceneElements())
```

<a id="sym-131433"></a>

## UE::Dataflow::Private::UpdateDebugDrawComponent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 153 · function

```
void UE::Dataflow::Private::UpdateDebugDrawComponent(const TObjectPtr<UDataflowBaseContent> & EditorContent,const FString & RootName,TSharedPtr<FDataflowPreviewSceneBase> DataflowScene,const bool bIsConstruction,FString & DebugDrawOverlay,const TSharedPtr<FEditorModeTools> EditorModeManager)
```

AST · строки 153–232

```
157 Если (!DataflowScene || !EditorContent)
159   Завершает вызов без значения
161 Вызывает DataflowScene->UnregisterSceneElements()
162 Вызывает DataflowScene->ModifySceneElements().Reset()
164 Объявляет — TObjectPtr<UDataflowDebugDrawComponent>& DebugDrawComponent = DataflowScene->ModifyDebugDrawComponent();
165 Объявляет — const TUniquePtr<IDataflowDebugDrawInterface> DebugDrawObject = CreateDebugDrawComponent(DataflowScene, DebugDrawComponent);
168 Объявляет — TSharedPtr<FDataflowBaseElement> RootSceneElement = MakeShared<FDataflowBaseElement>(RootName, nullptr, FBox(ForceInitToZero), bIsConstruction);
169 Вызывает DataflowScene->ModifySceneElements().Add(RootSceneElement)
171 Объявляет — FName CurrentViewMode;
172 Если (UDataflowEditorMode* const DataflowMode = Cast<UDataflowEditorMode>(EditorModeManager->GetActiveScriptableMode(UDataflowEditorMode::EM_DataflowEditorModeId)))
174   Если (const UE::Dataflow::IDataflowConstructionViewMode* const ConstructionViewMode = DataflowMode->GetConstructionViewMode())
176     Записывает в CurrentViewMode значение ConstructionViewMode->GetName()
180 Если (const TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = EditorContent->GetDataflowContext())
182   Если (const UDataflowEdNode* const SelectedNode = EditorContent->GetSelectedNode())
184     Если (const TSharedPtr<const FDataflowNode> SelectedDataflowNode = SelectedNode->GetDataflowNode())
186       Если (SelectedDataflowNode->IsA(NodeType::StaticType()))
188         Если (SelectedDataflowNode->CanDebugDrawViewMode(CurrentViewMode))
190           Вызывает DebugDrawObject->ResetAllState()
192           Объявляет — FDataflowNode::FDebugDrawParameters DebugDrawParameters;
193           Записывает в DebugDrawParameters.bNodeIsSelected значение true
194           Записывает в DebugDrawParameters.bNodeIsPinned значение false
195           Записывает в DebugDrawParameters.CurrentViewMode значение CurrentViewMode
196           Вызывает SelectedDataflowNode->DebugDraw(*DataflowContext, *DebugDrawObject, DebugDrawParameters)
202   Если (EditorContent->GetDataflowAsset())
204     Перебор — for (const UDataflowEdNode* const PinnedNode : EditorContent->GetDataflowAsset()->GetWireframeRenderTargets())
206       Если (const TSharedPtr<const FDataflowNode> PinnedDataflowNode = PinnedNode->GetDataflowNode())
208         Если (PinnedDataflowNode->IsA(NodeType::StaticType()))
210           Если (PinnedDataflowNode->CanDebugDrawViewMode(CurrentViewMode))
212             Вызывает DebugDrawObject->ResetAllState()
214             Объявляет — FDataflowNode::FDebugDrawParameters DebugDrawParameters;
215             Записывает в DebugDrawParameters.bNodeIsSelected значение false
216             Записывает в DebugDrawParameters.bNodeIsPinned значение true
217             Записывает в DebugDrawParameters.CurrentViewMode значение CurrentViewMode
218             Вызывает PinnedDataflowNode->DebugDraw(*DataflowContext, *DebugDrawObject, DebugDrawParameters)
226 Вызывает DataflowScene->RegisterSceneElements(bIsConstruction)
228 Вызывает DebugDrawComponent->UpdateBounds()
229 Вызывает DebugDrawComponent->MarkRenderTransformDirty()
231 Записывает в DebugDrawOverlay значение DebugDrawObject->GetOverlayText()
```

<a id="sym-131434"></a>

## UE::Dataflow::Private::GetAssetEditorToolkitFromMenuContext

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 234 · function

```
TSharedPtr<FDataflowEditorToolkit> UE::Dataflow::Private::GetAssetEditorToolkitFromMenuContext(UAssetEditorToolkitMenuContext * Context)
```

AST · строки 234–247

```
236 Если (Context)
238   Если (const TSharedPtr<FAssetEditorToolkit> Toolkit = Context->Toolkit.Pin())
240     Если (Toolkit->GetToolkitFName() == DataflowEditorToolkitName)
242       Возвращает StaticCastSharedPtr<FDataflowEditorToolkit>(Toolkit)
246 Возвращает nullptr
```

<a id="sym-131435"></a>

## UE::Dataflow::Private::FLogMessageStorage::GetMessage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 251 · function

```
void UE::Dataflow::Private::FLogMessageStorage::GetMessage(int32 Index,UE::Dataflow::FContext::FLogMessage & OutMessage) const
```

AST · строки 251–262

```
253 Если (Entries.IsValidIndex(Index))
255   Записывает в OutMessage значение Entries[Index].Message
257 Иначе
259   Записывает в OutMessage значение UE::Dataflow::FContext::FLogMessage()
```

<a id="sym-131436"></a>

## UE::Dataflow::Private::FLogMessageStorage::Add

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 264 · function

```
void UE::Dataflow::Private::FLogMessageStorage::Add(const UE::Dataflow::FContext::FLogMessage & Message)
```

AST · строки 264–276

```
266 Объявляет — FTimestamp Timestamp = FTimestamp::Invalid;
267 Если (TSharedPtr<const FDataflowNode> Node = Message.Node.Pin())
269   Записывает в Timestamp значение Node->GetTimestamp()
271 Вызывает Entries.Emplace(FEntry { .Timestamp = Timestamp, .Message = Message, })
```

<a id="sym-131437"></a>

## UE::Dataflow::Private::FLogMessageStorage::GetMessageForNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 278 · function

```
void UE::Dataflow::Private::FLogMessageStorage::GetMessageForNode(const FDataflowNode & Node,TArray<UE::Dataflow::FContext::FLogMessage> & OutMessages) const
```

AST · строки 278–287

```
280 Перебор — for (const FEntry& Entry : Entries)
282   Если (Entry.Message.Node == Node.AsWeak())
284     Вызывает OutMessages.Add(Entry.Message)
```

<a id="sym-131438"></a>

## UE::Dataflow::Private::FLogMessageStorage::GetMaxSeverityForNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 289 · function

```
EMessageSeverity::Type UE::Dataflow::Private::FLogMessageStorage::GetMaxSeverityForNode(const FDataflowNode & Node) const
```

AST · строки 289–303

```
291 Объявляет — EMessageSeverity::Type OutSeverity = EMessageSeverity::Info;
292 Перебор — for (const FEntry& Entry : Entries)
294   Если (Entry.Message.Node == Node.AsWeak())
296     Если (Entry.Message.Severity < OutSeverity)
298       Записывает в OutSeverity значение Entry.Message.Severity
302 Возвращает OutSeverity
```

<a id="sym-131439"></a>

## UE::Dataflow::Private::FLogMessageStorage::RemoveForNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 305 · function

```
void UE::Dataflow::Private::FLogMessageStorage::RemoveForNode(const FDataflowNode & Node,const FTimestamp & Timestamp)
```

AST · строки 305–331

```
307 Объявляет — TArray<FEntry> NewEntries;
308 Вызывает NewEntries.Reserve(Entries.Num())
310 Перебор — for (const FEntry& Entry : Entries)
312   Объявляет — bool bKeep = true;
313   Если (Entry.Message.Node == Node.AsWeak())
315     Если (Timestamp == FTimestamp::Invalid || Entry.Timestamp < Timestamp)
317       Записывает в bKeep значение false
320   Иначе
323     Записывает в bKeep значение false
325   Если (bKeep)
327     Вызывает NewEntries.Emplace(Entry)
330 Записывает в Entries значение MoveTemp(NewEntries)
```

<a id="sym-131440"></a>

## UE::Dataflow::Private::FLogMessageStorage::GetMaxSeverity

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 333 · function

```
EMessageSeverity::Type UE::Dataflow::Private::FLogMessageStorage::GetMaxSeverity()
```

AST · строки 333–344

```
335 Объявляет — EMessageSeverity::Type OutSeverity = EMessageSeverity::Info;
336 Перебор — for (const FEntry& Entry : Entries)
338   Если (Entry.Message.Severity < OutSeverity)
340     Записывает в OutSeverity значение Entry.Message.Severity
343 Возвращает OutSeverity
```

<a id="sym-131441"></a>

## FDataflowEditorToolkit::FDataflowEditorToolkit

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 348 · function

```
FDataflowEditorToolkit::FDataflowEditorToolkit(UAssetEditor * InOwningAssetEditor)
```

AST · строки 348–600

```
349 Инициализирует — : FBaseCharacterFXEditorToolkit(InOwningAssetEditor, UE::Dataflow::Private::DataflowEditorToolkitName) , DataflowEditor(Cast< UDataflowEditor>(InOwningAssetEditor)) , bDataflowEnableGraphEval(true) , LogMessages(MakeShared<UE::Dataflow::Private::FLogMessageStorage>())
354 Записывает в EvaluationMode значение EDataflowEditorEvaluationMode::Automatic
357 Записывает в bCheckDirtyOnAssetSave значение true
359 Записывает в bAllowEvaluationInPIE значение false
360 Если (const UDataflowEvaluationSettings* EvaluationSettings = DataflowEditor->FindEditorSettings<UDataflowEvaluationSettings>())
362   Записывает в bAllowEvaluationInPIE значение EvaluationSettings->bAllowEvaluationInPIE
365 Вызывает check(DataflowEditor)
367 Записывает в ConstructionDefaultLayout значение FTabManager::NewLayout(FName("DataflowConstructionLayout12")) ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.50f) // Relative height of (Tools Panel, Construction Viewport, Preview Viewport) vs (Dataflow Graph Editor, Outliner) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.15f) // Relative width of (Tools Panel) vs (Construction Viewport, Preview Viewport) ->SetExtensionId(UDataflowEditorUISubsystem::EditorSidePanelAreaName) ->SetHideTabWell(false) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.7f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.9f) // Relative width of (Construction Viewport) vs (Tools Panel, Preview Viewport) ->AddTab(ViewportTabID, ETabState::OpenedTab) ->AddTab(SimulationViewportTabId, ETabState::OpenedTab) ->SetExtensionId("ViewportArea") ->SetHideTabWell(true) ->SetForegroundTab(ViewportTabID) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.1f) // Relative width of (simulation timeline) vs (Preview Viewport, Construction Viewport) ->SetMinSize(UE::Dataflow::Private::DataflowLayoutTimelineMaxHeight) ->AddTab(SimulationTimelineTabId, ETabState::OpenedTab) ->SetExtensionId("TimelineArea") ->SetHideTabWell(true) ) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.15f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) // Relative width of (Tools Panel) vs (Construction Viewport, Preview Viewport) ->AddTab(OutlinerViewTabId, ETabState::OpenedTab) ->SetExtensionId("OutlinerArea") ->SetHideTabWell(false) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(DetailsTabID, ETabState::OpenedTab) ->AddTab(PreviewSceneTabId, ETabState::OpenedTab) ->SetExtensionId("DetailsArea") ->SetHideTabWell(false) ->SetForegroundTab(DetailsTabID) ) ) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.50f) // Relative height of (Dataflow Node Details) vs (Asset Details, Preview Scene Details) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.15f) ->AddTab(MembersWidgetTabId, ETabState::OpenedTab) ->SetExtensionId("MembersArea") ->SetHideTabWell(false) ->SetForegroundTab(MembersWidgetTabId) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) // Relative height of (Tools Panel, Construction Viewport, Preview Viewport, Dataflow Graph Editor, Outliner) vs (Asset Details, Preview Scene Details, Dataflow Node Details) ->AddTab(GraphCanvasTabId, ETabState::OpenedTab) ->AddTab(SubGraphCanvasTabId, ETabState::ClosedTab) ->AddTab(CollectionSpreadSheetTabId_1, ETabState::OpenedTab) ->AddTab(OutputLogTabId, ETabState::OpenedTab) ->SetExtensionId("GraphArea") ->SetHideTabWell(false) ->SetForegroundTab(GraphCanvasTabId) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.15f) // Relative height of (Dataflow Node Details) vs (Asset Details, Preview Scene Details) ->AddTab(NodeDetailsTabId, ETabState::OpenedTab) ->SetExtensionId("NodeArea") ->SetHideTabWell(false) ) ) )
466 Записывает в SimulationDefaultLayout значение FTabManager::NewLayout(FName("DataflowSimulationLayout4")) ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.50f) // Relative height of (Tools Panel, Construction Viewport, Preview Viewport) vs (Dataflow Graph Editor, Outliner) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.85f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.9f) // Relative width of (Construction Viewport) vs (Tools Panel, Preview Viewport) ->AddTab(SimulationViewportTabId, ETabState::OpenedTab) ->SetExtensionId("ViewportArea") ->SetHideTabWell(true) ->SetForegroundTab(ViewportTabID) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.1f) // Relative width of (simulation timeline) vs (Preview Viewport, Construction Viewport) ->SetMinSize(UE::Dataflow::Private::DataflowLayoutTimelineMaxHeight) ->AddTab(SimulationTimelineTabId, ETabState::OpenedTab) ->SetExtensionId("TimelineArea") ->SetHideTabWell(true) ) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.15f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) // Relative width of (Tools Panel) vs (Construction Viewport, Preview Viewport) ->AddTab(OutlinerViewTabId, ETabState::OpenedTab) ->SetExtensionId("OutlinerArea") ->SetHideTabWell(false) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(DetailsTabID, ETabState::OpenedTab) ->AddTab(PreviewSceneTabId, ETabState::OpenedTab) ->SetExtensionId("DetailsArea") ->SetHideTabWell(false) ->SetForegroundTab(DetailsTabID) ) ) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.50f) // Relative height of (Dataflow Node Details) vs (Asset Details, Preview Scene Details) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.15f) ->AddTab(MembersWidgetTabId, ETabState::OpenedTab) ->SetExtensionId("MembersArea") ->SetHideTabWell(false) ->SetForegroundTab(MembersWidgetTabId) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) // Relative height of (Tools Panel, Construction Viewport, Preview Viewport, Dataflow Graph Editor, Outliner) vs (Asset Details, Preview Scene Details, Dataflow Node Details) ->AddTab(GraphCanvasTabId, ETabState::OpenedTab) ->AddTab(SubGraphCanvasTabId, ETabState::ClosedTab) ->AddTab(CollectionSpreadSheetTabId_1, ETabState::OpenedTab) ->AddTab(OutputLogTabId, ETabState::OpenedTab) ->SetExtensionId("GraphArea") ->SetHideTabWell(false) ->SetForegroundTab(GraphCanvasTabId) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.15f) // Relative height of (Dataflow Node Details) vs (Asset Details, Preview Scene Details) ->AddTab(NodeDetailsTabId, ETabState::OpenedTab) ->SetExtensionId("NodeArea") ->SetHideTabWell(false) ) ) )
557 Если (TObjectPtr<UDataflowBaseContent>& EditorContent = DataflowEditor->GetEditorContent())
559   Если (EditorContent->GetDataflowAsset() && EditorContent->GetDataflowAsset()->Type == EDataflowType::Simulation)
561     Записывает в StandaloneDefaultLayout значение SimulationDefaultLayout
562     Записывает в bForceViewportTab значение false
564   Иначе
566     Записывает в StandaloneDefaultLayout значение ConstructionDefaultLayout
567     Записывает в bForceViewportTab значение true
574 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
575 Объявляет — FDataflowEditorModule* Module = &FModuleManager::LoadModuleChecked<FDataflowEditorModule>("DataflowEditor");
576 Вызывает Module->OnRegisterLayoutExtensions().Broadcast(*LayoutExtender)
577 Вызывает StandaloneDefaultLayout->ProcessExtensions(*LayoutExtender)
579 Объявляет — FAdvancedPreviewScene::ConstructionValues PreviewSceneArgs;
580 Записывает в PreviewSceneArgs.bShouldSimulatePhysics значение 1
581 Записывает в PreviewSceneArgs.bCreatePhysicsScene значение 1
583 Записывает в ConstructionScene значение MakeShared<FDataflowConstructionScene>(PreviewSceneArgs, DataflowEditor)
584 Записывает в ObjectScene значение ConstructionScene
586 Записывает в SimulationScene значение MakeShared<FDataflowSimulationScene>(PreviewSceneArgs, DataflowEditor)
588 Записывает в SimulationSceneProfileIndexStorage значение MakeShared<FDataflowSimulationSceneProfileIndexStorage>(SimulationScene)
590 Объявляет — IConsoleVariable* const ConsoleVar = IConsoleManager::Get().FindConsoleVariable(TEXT("p.Dataflow.EnableGraphEval"));
591 Записывает в bDataflowEnableGraphEval значение ConsoleVar ? ConsoleVar->GetBool() : true
593 Если (ConsoleVar)
595   Записывает в GraphEvalCVarChangedDelegateHandle значение ConsoleVar->OnChangedDelegate().AddLambda([this](IConsoleVariable* Var) { bDataflowEnableGraphEval = Var->GetBool(); })
```

<a id="sym-131442"></a>

## FDataflowEditorToolkit::FDataflowEditorToolkit::__anon2940e35a0102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 596 · function

```
FDataflowEditorToolkit::FDataflowEditorToolkit::__anon2940e35a0102(IConsoleVariable* Var)
```

Лямбда AST · строки 596–598

```
595 Захват лямбды — [this]
597 Записывает в bDataflowEnableGraphEval значение Var->GetBool()
```

<a id="sym-131443"></a>

## FDataflowEditorToolkit::~FDataflowEditorToolkit

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 602 · function

```
FDataflowEditorToolkit::~FDataflowEditorToolkit()
```

AST · строки 602–651

```
604 Если (ConstructionScene && ConstructionScene->ModifyDebugDrawComponent())
606   Вызывает ConstructionScene->ModifyDebugDrawComponent()->UnregisterComponent()
608 Если (SimulationScene && SimulationScene->ModifyDebugDrawComponent())
610   Вызывает SimulationScene->ModifyDebugDrawComponent()->UnregisterComponent()
613 Если (IConsoleVariable* const ConsoleVar = IConsoleManager::Get().FindConsoleVariable(TEXT("p.Dataflow.EnableGraphEval")))
615   Вызывает ConsoleVar->OnChangedDelegate().Remove(GraphEvalCVarChangedDelegateHandle)
618 Если (SimulationScene && SimulationScene->GetPreviewSceneDescription())
620   Вызывает SimulationScene->GetPreviewSceneDescription()->DataflowSimulationSceneDescriptionChanged.Remove(OnSimulationSceneChangedDelegateHandle)
623 Если (GraphEditor)
625   Вызывает GraphEditor->OnSelectionChangedMulticast.Remove(OnSelectionChangedMulticastDelegateHandle)
626   Вызывает GraphEditor->OnNodeDeletedMulticast.Remove(OnNodeDeletedMulticastDelegateHandle)
629 Вызывает UnregisterContextHandlers()
631 Если (NodeDetailsEditor)
633   Вызывает NodeDetailsEditor->GetOnFinishedChangingPropertiesDelegate().Remove(OnFinishedChangingPropertiesDelegateHandle)
636 Если (AssetDetailsEditor)
638   Вызывает AssetDetailsEditor->OnFinishedChangingProperties().Remove(OnFinishedChangingAssetPropertiesDelegateHandle)
641 Если (DataflowOutputLog)
643   Вызывает DataflowOutputLog->GetOnOutputLogMessageTokenClickedDelegate().Remove(OnOutputLogMessageTokenClickedDelegateHandle)
649 Вызывает EditorModeManager->DestroyMode(UDataflowEditorMode::EM_DataflowEditorModeId)
650 Вызывает SimulationModeManager->DestroyMode(UDataflowEditorMode::EM_DataflowEditorModeId)
```

<a id="sym-131444"></a>

## FDataflowEditorToolkit::RegisterContextHandlers

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 653 · function

```
void FDataflowEditorToolkit::RegisterContextHandlers()
```

AST · строки 653–686

```
655 Объявляет — const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent();
656 Вызывает check(EditorContent)
658 Если (TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = EditorContent->GetDataflowContext())
660   Записывает в OnNodeBeginEvaluateMulticastDelegateHandle значение DataflowContext->OnNodeBeginEvaluateMulticast.AddSP(this, &FDataflowEditorToolkit::OnNodeBeginEvaluate)
661   Записывает в OnNodeFinishEvaluateMulticastDelegateHandle значение DataflowContext->OnNodeFinishEvaluateMulticast.AddSP(this, &FDataflowEditorToolkit::OnNodeFinishEvaluate)
663   Записывает в OnContextLogDelegateHandle значение DataflowContext->GetOnContextLogMulticast().AddSP(this, &FDataflowEditorToolkit::OnContextLog)
666 Вызывает FDataflowAssetDelegates::OnNodeInvalidated.AddSP(this, &FDataflowEditorToolkit::OnNodeInvalidated)
667 Вызывает FDataflowAssetDelegates::OnDataflowPostEditUndo.AddSPLambda(this, [this, EditorContent](UDataflow& DataflowAsset) { // An undo/redo may have changed which Dataflow the owning asset references // (e.g. undoing the creation of a new embedded Dataflow on a Groom). If the // panel is no longer in sync with the owner, rebind the graph editor. if (EditorContent->GetDataflowAsset() != GetDataflowAsset(EditorContent->GetDataflowOwner())) { ResetEditor(); } if (NodeDetailsEditor.IsValid() && IsValid(&DataflowAsset)) { // Bug in SStructureDetailsView (UE-349909) causes the UI to get out of sync and requires the view to be recreated TSet<TObjectPtr<UObject>> SelectionSet; Algo::Transform(SelectedDataflowNodes, SelectionSet, [](const TObjectPtr<UDataflowEdNode>& EdNode) { return Cast<UObject>(EdNode); }); FDataflowEditorCommands::OnSelectedNodesChanged(NodeDetailsEditor, &DataflowAsset, &DataflowAsset, SelectionSet); } })
```

<a id="sym-131445"></a>

## FDataflowEditorToolkit::RegisterContextHandlers::__anon2940e35a0202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 668 · function

```
FDataflowEditorToolkit::RegisterContextHandlers::__anon2940e35a0202(UDataflow& DataflowAsset)
```

Лямбда AST · строки 668–685

```
667 Захват лямбды — [this, EditorContent]
672 Если (EditorContent->GetDataflowAsset() != GetDataflowAsset(EditorContent->GetDataflowOwner()))
674   Вызывает ResetEditor()
678 Если (NodeDetailsEditor.IsValid() && IsValid(&DataflowAsset))
681   Объявляет — TSet<TObjectPtr<UObject>> SelectionSet;
682   Вызывает Algo::Transform(SelectedDataflowNodes, SelectionSet, [](const TObjectPtr<UDataflowEdNode>& EdNode) { return Cast<UObject>(EdNode); })
683   Вызывает FDataflowEditorCommands::OnSelectedNodesChanged(NodeDetailsEditor, &DataflowAsset, &DataflowAsset, SelectionSet)
```

<a id="sym-131446"></a>

## FDataflowEditorToolkit::RegisterContextHandlers::__anon2940e35a0202::__anon2940e35a0302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 682 · function

```
FDataflowEditorToolkit::RegisterContextHandlers::__anon2940e35a0202::__anon2940e35a0302(const TObjectPtr<UDataflowEdNode>& EdNode)
```

Лямбда AST · строки 682–682

```
682 Захват лямбды — []
682 Возвращает Cast<UObject>(EdNode)
```

<a id="sym-131447"></a>

## FDataflowEditorToolkit::UnregisterContextHandlers

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 688 · function

```
void FDataflowEditorToolkit::UnregisterContextHandlers()
```

AST · строки 688–703

```
690 Объявляет — const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent();
691 Вызывает check(EditorContent)
693 Если (TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = EditorContent->GetDataflowContext())
695   Вызывает DataflowContext->OnNodeBeginEvaluateMulticast.Remove(OnNodeBeginEvaluateMulticastDelegateHandle)
696   Вызывает DataflowContext->OnNodeFinishEvaluateMulticast.Remove(OnNodeFinishEvaluateMulticastDelegateHandle)
698   Вызывает DataflowContext->GetOnContextLogMulticast().Remove(OnContextLogDelegateHandle)
701 Вызывает FDataflowAssetDelegates::OnNodeInvalidated.RemoveAll(this)
702 Вызывает FDataflowAssetDelegates::OnDataflowPostEditUndo.RemoveAll(this)
```

<a id="sym-131448"></a>

## FDataflowEditorToolkit::CreateEditorModeManager

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 705 · function

```
void FDataflowEditorToolkit::CreateEditorModeManager()
```

AST · строки 705–738

```
707 Объявляет — auto SetSelectionName = [](const USelection* SelectionObject) { if(SelectionObject) { if(UTypedElementSelectionSet* SelectionSet = SelectionObject->GetElementSelectionSet()) { const FName SelectionSetName(FString::Printf(TEXT("DataflowSelectionSet%p"), SelectionSet)); SelectionSet->SetNameForTedsIntegration(SelectionSetName); } } };
720 Вызывает FBaseCharacterFXEditorToolkit::CreateEditorModeManager()
721 Записывает в static_cast<FDataflowPreviewSceneBase*>(ObjectScene.Get())->GetDataflowModeManager() значение StaticCastSharedPtr<FAssetEditorModeManager>(EditorModeManager)
724 Вызывает SetSelectionName(EditorModeManager->GetSelectedActors())
725 Вызывает SetSelectionName(EditorModeManager->GetSelectedComponents())
726 Вызывает SetSelectionName(EditorModeManager->GetSelectedObjects())
729 Записывает в SimulationModeManager значение MakeShared<FAssetEditorModeManager>()
730 Вызывает StaticCastSharedPtr<FAssetEditorModeManager>(SimulationModeManager)->SetPreviewScene( SimulationScene.Get())
732 Записывает в static_cast<FDataflowPreviewSceneBase*>(SimulationScene.Get())->GetDataflowModeManager() значение StaticCastSharedPtr<FAssetEditorModeManager>(SimulationModeManager)
735 Вызывает SetSelectionName(SimulationModeManager->GetSelectedActors())
736 Вызывает SetSelectionName(SimulationModeManager->GetSelectedComponents())
737 Вызывает SetSelectionName(SimulationModeManager->GetSelectedObjects())
```

<a id="sym-131449"></a>

## FDataflowEditorToolkit::CreateEditorModeManager::__anon2940e35a0402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 708 · function

```
FDataflowEditorToolkit::CreateEditorModeManager::__anon2940e35a0402(const USelection* SelectionObject)
```

Лямбда AST · строки 708–717

```
707 Захват лямбды — []
709 Если (SelectionObject)
711   Если (UTypedElementSelectionSet* SelectionSet = SelectionObject->GetElementSelectionSet())
713     Объявляет — const FName SelectionSetName(FString::Printf(TEXT("DataflowSelectionSet%p"), SelectionSet));
714     Вызывает SelectionSet->SetNameForTedsIntegration(SelectionSetName)
```

<a id="sym-131450"></a>

## FDataflowEditorToolkit::NotifyPreChange

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 740 · function

```
void FDataflowEditorToolkit::NotifyPreChange(FEditPropertyChain * PropertyAboutToChange)
```

AST · строки 740–750

```
742 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
744   Вызывает ensure(EditorContent)
745   Если (UDataflow* DataflowAsset = EditorContent->GetDataflowAsset())
747     Вызывает FDataflowEditorCommands::OnNotifyPropertyPreChange(NodeDetailsEditor, DataflowAsset, PropertyAboutToChange)
```

<a id="sym-131451"></a>

## FDataflowEditorToolkit::CanOpenDataflowEditor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 752 · function

```
bool FDataflowEditorToolkit::CanOpenDataflowEditor(UObject * ObjectToEdit)
```

Возвращает результат UE::Dataflow::InstanceUtils::HasValidDataflowAsset с аргументами ObjectToEdit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 752–755

```
754 Возвращает UE::Dataflow::InstanceUtils::HasValidDataflowAsset(ObjectToEdit)
```

<a id="sym-131452"></a>

## FDataflowEditorToolkit::HasDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 757 · function

```
bool FDataflowEditorToolkit::HasDataflowAsset(UObject * ObjectToEdit)
```

AST · строки 757–760

```
759 Возвращает (GetDataflowAsset(ObjectToEdit) != nullptr)
```

<a id="sym-131453"></a>

## FDataflowEditorToolkit::GetDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 762 · function

```
UDataflow * FDataflowEditorToolkit::GetDataflowAsset(UObject * ObjectToEdit)
```

Возвращает результат UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject с аргументами ObjectToEdit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 762–765

```
764 Возвращает UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject(ObjectToEdit)
```

<a id="sym-131454"></a>

## FDataflowEditorToolkit::GetDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 767 · function

```
const UDataflow * FDataflowEditorToolkit::GetDataflowAsset(const UObject * ObjectToEdit)
```

Возвращает результат UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject с аргументами ObjectToEdit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–770

```
769 Возвращает UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject(ObjectToEdit)
```

<a id="sym-131455"></a>

## FDataflowEditorToolkit::IsSimulationDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 772 · function

```
bool FDataflowEditorToolkit::IsSimulationDataflowAsset() const
```

AST · строки 772–779

```
774 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
776   Возвращает (EditorContent->GetDataflowAsset() && EditorContent->GetDataflowAsset()->Type == EDataflowType::Simulation)
778 Возвращает false
```

<a id="sym-131456"></a>

## FDataflowEditorToolkit::GetGraphLogName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 781 · function

```
FName FDataflowEditorToolkit::GetGraphLogName() const
```

AST · строки 781–792

```
783 Объявляет — static FName CSimulationGraphName = TEXT("Simulation");
784 Объявляет — static FName CConstructionGraphName = TEXT("Construction");
786 Если (IsSimulationDataflowAsset())
788   Возвращает CSimulationGraphName
791 Возвращает CConstructionGraphName
```

<a id="sym-131457"></a>

## FDataflowEditorToolkit::GetEditorModeId

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 796 · function

```
FEditorModeID FDataflowEditorToolkit::GetEditorModeId() const
```

AST · строки 796–799

```
798 Возвращает UDataflowEditorMode::EM_DataflowEditorModeId
```

<a id="sym-131458"></a>

## FDataflowEditorToolkit::GetEditorContent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 801 · function

```
TObjectPtr<UDataflowBaseContent> & FDataflowEditorToolkit::GetEditorContent()
```

Возвращает результат DataflowEditor->GetEditorContent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 801–804

```
803 Возвращает DataflowEditor->GetEditorContent()
```

<a id="sym-131459"></a>

## FDataflowEditorToolkit::GetEditorContent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 806 · function

```
const TObjectPtr<UDataflowBaseContent> & FDataflowEditorToolkit::GetEditorContent() const
```

Возвращает результат DataflowEditor->GetEditorContent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 806–809

```
808 Возвращает DataflowEditor->GetEditorContent()
```

<a id="sym-131460"></a>

## FDataflowEditorToolkit::GetTerminalContents

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 811 · function

```
TArray<TObjectPtr<UDataflowBaseContent>> & FDataflowEditorToolkit::GetTerminalContents()
```

Возвращает результат DataflowEditor->GetTerminalContents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 811–814

```
813 Возвращает DataflowEditor->GetTerminalContents()
```

<a id="sym-131461"></a>

## FDataflowEditorToolkit::GetTerminalContents

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 816 · function

```
const TArray<TObjectPtr<UDataflowBaseContent>> & FDataflowEditorToolkit::GetTerminalContents() const
```

Возвращает результат DataflowEditor->GetTerminalContents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 816–819

```
818 Возвращает DataflowEditor->GetTerminalContents()
```

<a id="sym-131462"></a>

## FDataflowEditorToolkit::OnRequestClose

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 821 · function

```
bool FDataflowEditorToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

AST · строки 821–836

```
828 Объявляет — UDataflowEditorMode* DataflowEdMode = Cast<UDataflowEditorMode>(EditorModeManager->GetActiveScriptableMode(UDataflowEditorMode::EM_DataflowEditorModeId));
829 Если (!DataflowEdMode)
832   Возвращает true
835 Возвращает FAssetEditorToolkit::OnRequestClose(InCloseReason)
```

<a id="sym-131463"></a>

## FDataflowEditorToolkit::OnClose

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 839 · function

```
void FDataflowEditorToolkit::OnClose()
```

AST · строки 839–857

```
842 Если (PropertyGizmoManager && PropertyGizmoManager->HasActiveGizmos())
844   Если (UDataflowEditorMode* const DataflowMode = Cast<UDataflowEditorMode>(EditorModeManager->GetActiveScriptableMode(UDataflowEditorMode::EM_DataflowEditorModeId)))
846     Вызывает PropertyGizmoManager->Teardown(DataflowMode->GetInteractiveToolsContext()->ToolManager)
854 Вызывает GetEditorModeManager().ActivateDefaultMode()
856 Вызывает FBaseCharacterFXEditorToolkit::OnClose()
```

<a id="sym-131464"></a>

## FDataflowEditorToolkit::PostInitAssetEditor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 859 · function

```
void FDataflowEditorToolkit::PostInitAssetEditor()
```

AST · строки 859–933

```
861 Вызывает FBaseCharacterFXEditorToolkit::PostInitAssetEditor()
863 Записывает в PropertyGizmoManager значение NewObject<UDataflowPropertyGizmoManager>()
865 Объявляет — auto SetCommonViewportClientOptions = [](FEditorViewportClient* Client) { // Normally the bIsRealtime flag is determined by whether the connection is remote, but our // tools require always being ticked. Client->SetRealtime(true); // Disable motion blur effects that cause our renders to "fade in" as things are moved Client->EngineShowFlags.SetTemporalAA(false); Client->EngineShowFlags.SetAntiAliasing(true); Client->EngineShowFlags.SetMotionBlur(false); // Enable the dithering of occluded selection and portions of gizmos. Client->EngineShowFlags.SetOpaqueCompositeEditorPrimitives(false); // Disable hardware occlusion queries, which make it harder to use vertex shaders to pull materials // toward camera for z ordering because non-translucent materials start occluding themselves (once // the component bounds are behind the displaced geometry). Client->EngineShowFlags.SetDisableOcclusionQueries(true); // Ortho has too many problems with rendering things, unfortunately, so we should use perspective. Client->SetViewportType(ELevelViewportType::LVT_Perspective); // Lit gives us the most options in terms of the materials we can use. Client->SetViewMode(EViewModeIndex::VMI_Lit); // We need the viewport client to start out focused, or else it won't get ticked until // we click inside it. if(Client->Viewport) { Client->ReceivedFocus(Client->Viewport); } };
897 Вызывает SetCommonViewportClientOptions(ViewportClient.Get())
898 Вызывает SetCommonViewportClientOptions(SimulationViewportClient.Get())
901 Объявляет — UDataflowEditorMode* const DataflowMode = CastChecked<UDataflowEditorMode>(EditorModeManager->GetActiveScriptableMode(UDataflowEditorMode::EM_DataflowEditorModeId));
902 Объявляет — const TWeakPtr<FViewportClient> WeakConstructionViewportClient(ViewportClient);
903 Вызывает DataflowMode->SetConstructionViewportClient(StaticCastWeakPtr<FDataflowConstructionViewportClient>(WeakConstructionViewportClient))
904 Объявляет — const TWeakPtr<FViewportClient> WeakSimulationViewportClient(SimulationViewportClient);
905 Вызывает DataflowMode->SetSimulationViewportClient(StaticCastWeakPtr<FDataflowSimulationViewportClient>(WeakSimulationViewportClient))
907 Объявляет — FDataflowConstructionViewportClient* ConstructionViewportClient = static_cast<FDataflowConstructionViewportClient*>(ViewportClient.Get());
908 Записывает в OnConstructionSelectionChangedDelegateHandle значение ConstructionViewportClient->OnSelectionChangedMulticast.AddSP(this, &FDataflowEditorToolkit::OnConstructionViewSelectionChanged)
909 Записывает в OnSimulationSelectionChangedDelegateHandle значение SimulationViewportClient->OnSelectionChangedMulticast.AddSP(this, &FDataflowEditorToolkit::OnSimulationViewSelectionChanged)
913 Объявляет — FName ParentToolbarName;
914 Объявляет — const FName ToolBarName = GetToolMenuToolbarName(ParentToolbarName);
915 Объявляет — UToolMenu* const AssetToolbar = UToolMenus::Get()->ExtendMenu(ToolBarName);
916 Объявляет — FToolMenuSection& Section = AssetToolbar->FindOrAddSection("DataflowTools");
918 Вызывает AddEvaluationWidget(Section)
919 Вызывает AddDataflowActionWidget(Section)
922 Вызывает UAssetViewerSettings::Get()->OnAssetViewerSettingsChanged().Broadcast(NAME_None)
926 Если (TSharedPtr<SDockTab> TimelineTab = TabManager->FindExistingLiveTab(SimulationTimelineTabId))
928   Если (TSharedPtr<SDockingTabStack> TimelineStack = TimelineTab->GetParentDockTabStack())
930     Вызывает TimelineStack->SetNodeMinSize(UE::Dataflow::Private::DataflowLayoutTimelineMaxHeight)
```

<a id="sym-131465"></a>

## FDataflowEditorToolkit::PostInitAssetEditor::__anon2940e35a0502

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 866 · function

```
FDataflowEditorToolkit::PostInitAssetEditor::__anon2940e35a0502(FEditorViewportClient* Client)
```

Лямбда AST · строки 866–896

```
865 Захват лямбды — []
869 Вызывает Client->SetRealtime(true)
872 Вызывает Client->EngineShowFlags.SetTemporalAA(false)
873 Вызывает Client->EngineShowFlags.SetAntiAliasing(true)
874 Вызывает Client->EngineShowFlags.SetMotionBlur(false)
877 Вызывает Client->EngineShowFlags.SetOpaqueCompositeEditorPrimitives(false)
882 Вызывает Client->EngineShowFlags.SetDisableOcclusionQueries(true)
885 Вызывает Client->SetViewportType(ELevelViewportType::LVT_Perspective)
888 Вызывает Client->SetViewMode(EViewModeIndex::VMI_Lit)
892 Если (Client->Viewport)
894   Вызывает Client->ReceivedFocus(Client->Viewport)
```

<a id="sym-131466"></a>

## FDataflowEditorToolkit::SetEvaluateGraphMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 935 · function

```
void FDataflowEditorToolkit::SetEvaluateGraphMode(EDataflowEditorEvaluationMode Mode)
```

AST · строки 935–950

```
937 Если (Mode != EvaluationMode)
939   Записывает в EvaluationMode значение Mode
940   Если (UDataflowEditorOptions* const Options = UDataflowEditorOptions::StaticClass()->GetDefaultObject<UDataflowEditorOptions>())
942     Записывает в Options->EditorEvaluationMode значение EvaluationMode
945   Если (EvaluationMode == EDataflowEditorEvaluationMode::Automatic)
947     Вызывает EvaluateGraph()
```

<a id="sym-131467"></a>

## FDataflowEditorToolkit::TogglePerfData

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 952 · function

```
void FDataflowEditorToolkit::TogglePerfData()
```

AST · строки 952–960

```
954 Если (UDataflowEditorUserSettings* Settings = GetMutableDefault<UDataflowEditorUserSettings>())
956   Записывает в Settings->bShowPerformanceData значение !Settings->bShowPerformanceData
957   Вызывает Settings->PostEditChange()
958   Вызывает Settings->SaveConfig()
```

<a id="sym-131468"></a>

## FDataflowEditorToolkit::IsPerfDataEnabled

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 962 · function

```
bool FDataflowEditorToolkit::IsPerfDataEnabled() const
```

AST · строки 962–969

```
964 Если (UDataflowEditorUserSettings* Settings = GetMutableDefault<UDataflowEditorUserSettings>())
966   Возвращает Settings->bShowPerformanceData
968 Возвращает false
```

<a id="sym-131469"></a>

## FDataflowEditorToolkit::ToggleAsyncEvaluation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 971 · function

```
void FDataflowEditorToolkit::ToggleAsyncEvaluation()
```

AST · строки 971–979

```
973 Если (UDataflowEditorUserSettings* Settings = GetMutableDefault<UDataflowEditorUserSettings>())
975   Записывает в Settings->bUseAsyncEvaluation значение !Settings->bUseAsyncEvaluation
976   Вызывает Settings->PostEditChange()
977   Вызывает Settings->SaveConfig()
```

<a id="sym-131470"></a>

## FDataflowEditorToolkit::IsAsyncEvaluationEnabled

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 981 · function

```
bool FDataflowEditorToolkit::IsAsyncEvaluationEnabled() const
```

AST · строки 981–988

```
983 Если (UDataflowEditorUserSettings* Settings = GetMutableDefault<UDataflowEditorUserSettings>())
985   Возвращает Settings->bUseAsyncEvaluation
987 Возвращает false
```

<a id="sym-131471"></a>

## FDataflowEditorToolkit::ClearGraphCache

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 990 · function

```
void FDataflowEditorToolkit::ClearGraphCache()
```

AST · строки 990–1000

```
992 Если (TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
994   Если (TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = EditorContent->GetDataflowContext())
996     Вызывает DataflowContext->ClearAllData()
997     Вызывает DataflowContext->ClearAllPerfData()
```

<a id="sym-131472"></a>

## FDataflowEditorToolkit::CanClearGraphCache

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1002 · function

```
bool FDataflowEditorToolkit::CanClearGraphCache() const
```

AST · строки 1002–1012

```
1004 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
1006   Если (TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = EditorContent->GetDataflowContext())
1008     Возвращает !DataflowContext->IsEmpty()
1011 Возвращает false
```

<a id="sym-131473"></a>

## FDataflowEditorToolkit::GetEvaluationStatusImage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1014 · function

```
FSlateIcon FDataflowEditorToolkit::GetEvaluationStatusImage() const
```

AST · строки 1014–1046

```
1016 Объявляет — static const FName CompileStatusBackground("Blueprint.CompileStatus.Background");
1017 Объявляет — static const FName CompileStatusUnknown("Blueprint.CompileStatus.Overlay.Unknown");
1018 Объявляет — static const FName CompileStatusGood("Blueprint.CompileStatus.Overlay.Good");
1019 Объявляет — static const FName CompileStatusWarning("Blueprint.CompileStatus.Overlay.Warning");
1020 Объявляет — static const FName CompileStatusError("Blueprint.CompileStatus.Overlay.Error");
1022 Объявляет — FName OverlayIcon;
1023 Если (IsGraphDirty())
1025   Записывает в OverlayIcon значение CompileStatusUnknown
1027 Иначе
1029   Объявляет — const EMessageSeverity::Type Severity = LogMessages->GetMaxSeverity();
1030   Выбор ветви — switch (Severity)
1032     Ветка EMessageSeverity::Error
1033       Записывает в OverlayIcon значение CompileStatusError
1034       Выходит из ближайшего цикла или switch — break;
1035     Ветка EMessageSeverity::PerformanceWarning
1036     Ветка EMessageSeverity::Warning
1037       Записывает в OverlayIcon значение CompileStatusWarning
1038       Выходит из ближайшего цикла или switch — break;
1039     Ветка EMessageSeverity::Info
1040     Ветка default
1041       Записывает в OverlayIcon значение CompileStatusGood
1042       Выходит из ближайшего цикла или switch — break;
1045 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, OverlayIcon)
```

<a id="sym-131474"></a>

## FDataflowEditorToolkit::AddEvaluationWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1048 · function

```
void FDataflowEditorToolkit::AddEvaluationWidget(FToolMenuSection & InSection)
```

AST · строки 1048–1182

```
1050 Вызывает ToolkitCommands->MapAction(FDataflowEditorCommands::Get().EvaluateGraph, FExecuteAction::CreateSP(this, &FDataflowEditorToolkit::EvaluateGraph), FCanExecuteAction::CreateSP(this, &FDataflowEditorToolkit::IsEvaluateButtonEnabled) )
1054 Вызывает ToolkitCommands->MapAction(FDataflowEditorCommands::Get().EvaluateGraphAutomatic, FExecuteAction::CreateSP(this, &FDataflowEditorToolkit::SetEvaluateGraphMode, EDataflowEditorEvaluationMode::Automatic), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return EvaluationMode == EDataflowEditorEvaluationMode::Automatic; }) )
1059 Вызывает ToolkitCommands->MapAction(FDataflowEditorCommands::Get().EvaluateGraphManual, FExecuteAction::CreateSP(this, &FDataflowEditorToolkit::SetEvaluateGraphMode, EDataflowEditorEvaluationMode::Manual), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return EvaluationMode == EDataflowEditorEvaluationMode::Manual; }) )
1064 Вызывает ToolkitCommands->MapAction(FDataflowEditorCommands::Get().ClearGraphCache, // TODO: Rename ClearGraphCache to ForceGraphEvaluation in 5.7 FExecuteAction::CreateLambda([this]() { ClearGraphCache(); EvaluateGraph(); }), // Note: This action used to only clear the cache, but has been changed to force a re evaluation FCanExecuteAction() )
1068 Вызывает ToolkitCommands->MapAction(FDataflowEditorCommands::Get().TogglePerfData, FExecuteAction::CreateSP(this, &FDataflowEditorToolkit::TogglePerfData), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FDataflowEditorToolkit::IsPerfDataEnabled) )
1073 Вызывает ToolkitCommands->MapAction(FDataflowEditorCommands::Get().ToggleAsyncEvaluation, FExecuteAction::CreateSP(this, &FDataflowEditorToolkit::ToggleAsyncEvaluation), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FDataflowEditorToolkit::IsAsyncEvaluationEnabled) )
1078 Вызывает ToolkitCommands->MapAction(FDataflowEditorCommands::Get().ToggleSimulation, FExecuteAction::CreateSP(this, &FDataflowEditorToolkit::ToggleDataflowSimulation), FCanExecuteAction::CreateSP(this, &FDataflowEditorToolkit::HasSimulationManager), FIsActionChecked::CreateSP(this, &FDataflowEditorToolkit::IsSimulationEnabled) )
1083 Вызывает ToolkitCommands->MapAction(FDataflowEditorCommands::Get().ResetSimulation, FExecuteAction::CreateSP(this, &FDataflowEditorToolkit::ResetDataflowSimulation), FCanExecuteAction::CreateSP(this, &FDataflowEditorToolkit::HasSimulationManager), FIsActionChecked() )
1088 Вызывает ToolkitCommands->MapAction(FDataflowEditorCommands::Get().StartSimulation, FExecuteAction::CreateSP(this, &FDataflowEditorToolkit::StartDataflowSimulation), FCanExecuteAction::CreateSP(this, &FDataflowEditorToolkit::IsSimulationDisabled), FIsActionChecked() )
1093 Вызывает ToolkitCommands->MapAction(FDataflowEditorCommands::Get().StopSimulation, FExecuteAction::CreateSP(this, &FDataflowEditorToolkit::StopDataflowSimulation), FCanExecuteAction::CreateSP(this, &FDataflowEditorToolkit::IsSimulationEnabled), FIsActionChecked() )
1098 Вызывает ToolkitCommands->MapAction(FDataflowEditorCommands::Get().StepSimulation, FExecuteAction::CreateSP(this, &FDataflowEditorToolkit::StepDataflowSimulation), FCanExecuteAction::CreateSP(this, &FDataflowEditorToolkit::IsSimulationDisabled), FIsActionChecked() )
1104 Вызывает InSection.AddDynamicEntry("DataflowEvaluateGraphDynamic", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& DynamicSection) { using namespace UE::Dataflow::Private; if (const TSharedPtr<FDataflowEditorToolkit> Toolkit = GetAssetEditorToolkitFromMenuContext(DynamicSection.FindContext<UAssetEditorToolkitMenuContext>())) { DynamicSection.AddEntry(FToolMenuEntry::InitToolBarButton( FDataflowEditorCommands::Get().EvaluateGraph, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(Toolkit.ToSharedRef(), &FDataflowEditorToolkit::GetEvaluationStatusImage) )); } }))
1118 Вызывает InSection.AddDynamicEntry("DataflowEvaluationOptionsDynamic", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& DynamicSection) { using namespace UE::Dataflow::Private; if (const TSharedPtr<FDataflowEditorToolkit> Toolkit = GetAssetEditorToolkitFromMenuContext(DynamicSection.FindContext<UAssetEditorToolkitMenuContext>())) { FToolMenuEntry EvaluationOptions = FToolMenuEntry::InitComboButton( "DataflowEvaluationOptions", FUIAction(), FOnGetContent::CreateSP(Toolkit.ToSharedRef(), &FDataflowEditorToolkit::GenerateEvaluationOptionsMenu), LOCTEXT("DataflowEvaluationOptions", "Options"), LOCTEXT("DataflowEvaluationOptions_ToolbarTooltip", "Options to customize how the Dataflow Graph evaluates"), TAttribute<FSlateIcon>(), true ); EvaluationOptions.StyleNameOverride = "SlimToolBar"; DynamicSection.AddEntry(EvaluationOptions); } }))
1137 Объявляет — FToolMenuEntry PlayEntry = FToolMenuEntry::InitToolBarButton( FDataflowEditorCommands::Get().StartSimulation, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlayWorld.PlayInViewport"));
1143 Записывает в PlayEntry.StyleNameOverride значение FName("Toolbar.BackplateLeftPlay")
1145 Вызывает InSection.AddEntry(PlayEntry)
1147 Объявляет — FToolMenuEntry StepEntry = FToolMenuEntry::InitToolBarButton( FDataflowEditorCommands::Get().StepSimulation, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlayWorld.SingleFrameAdvance.Small"));
1153 Записывает в StepEntry.StyleNameOverride значение FName("Toolbar.BackplateCenter")
1155 Вызывает InSection.AddEntry(StepEntry)
1157 Объявляет — FToolMenuEntry StopEntry = FToolMenuEntry::InitToolBarButton( FDataflowEditorCommands::Get().StopSimulation, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlayWorld.StopPlaySession.Small"));
1163 Записывает в StopEntry.StyleNameOverride значение FName("Toolbar.BackplateCenterStop")
1165 Вызывает InSection.AddEntry(StopEntry)
1167 Объявляет — FToolMenuEntry ResetEntry = FToolMenuEntry::InitToolBarButton( FDataflowEditorCommands::Get().ResetSimulation, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDataflowEditorStyle::Get().GetStyleSetName(),"Dataflow.ResetSimulation"));
1173 Записывает в ResetEntry.StyleNameOverride значение FName("Toolbar.BackplateRight")
1175 Вызывает InSection.AddEntry(ResetEntry)
1178 Если (UDataflowEditorOptions* const Options = UDataflowEditorOptions::StaticClass()->GetDefaultObject<UDataflowEditorOptions>())
1180   Записывает в EvaluationMode значение Options->EditorEvaluationMode
```

<a id="sym-131475"></a>

## FDataflowEditorToolkit::AddEvaluationWidget::__anon2940e35a0602

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1057 · function

```
FDataflowEditorToolkit::AddEvaluationWidget::__anon2940e35a0602()
```

Лямбда AST · строки 1057–1057

```
1057 Захват лямбды — [this]
1057 Возвращает EvaluationMode == EDataflowEditorEvaluationMode::Automatic
```

<a id="sym-131476"></a>

## FDataflowEditorToolkit::AddEvaluationWidget::__anon2940e35a0702

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1062 · function

```
FDataflowEditorToolkit::AddEvaluationWidget::__anon2940e35a0702()
```

Лямбда AST · строки 1062–1062

```
1062 Захват лямбды — [this]
1062 Возвращает EvaluationMode == EDataflowEditorEvaluationMode::Manual
```

<a id="sym-131477"></a>

## FDataflowEditorToolkit::AddEvaluationWidget::__anon2940e35a0802

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1065 · function

```
FDataflowEditorToolkit::AddEvaluationWidget::__anon2940e35a0802()
```

Лямбда AST · строки 1065–1065

```
1065 Захват лямбды — [this]
1065 Вызывает ClearGraphCache()
1065 Вызывает EvaluateGraph()
```

<a id="sym-131478"></a>

## FDataflowEditorToolkit::AddEvaluationWidget::__anon2940e35a0902

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1105 · function

```
FDataflowEditorToolkit::AddEvaluationWidget::__anon2940e35a0902(FToolMenuSection& DynamicSection)
```

Лямбда AST · строки 1105–1116

```
1104 Захват лямбды — []
1106 Объявляет — using namespace UE::Dataflow::Private;
1107 Если (const TSharedPtr<FDataflowEditorToolkit> Toolkit = GetAssetEditorToolkitFromMenuContext(DynamicSection.FindContext<UAssetEditorToolkitMenuContext>()))
1109   Вызывает DynamicSection.AddEntry(FToolMenuEntry::InitToolBarButton( FDataflowEditorCommands::Get().EvaluateGraph, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(Toolkit.ToSharedRef(), &FDataflowEditorToolkit::GetEvaluationStatusImage) ))
```

<a id="sym-131479"></a>

## FDataflowEditorToolkit::AddEvaluationWidget::__anon2940e35a0a02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1119 · function

```
FDataflowEditorToolkit::AddEvaluationWidget::__anon2940e35a0a02(FToolMenuSection& DynamicSection)
```

Лямбда AST · строки 1119–1135

```
1118 Захват лямбды — []
1120 Объявляет — using namespace UE::Dataflow::Private;
1121 Если (const TSharedPtr<FDataflowEditorToolkit> Toolkit = GetAssetEditorToolkitFromMenuContext(DynamicSection.FindContext<UAssetEditorToolkitMenuContext>()))
1123   Объявляет — FToolMenuEntry EvaluationOptions = FToolMenuEntry::InitComboButton( "DataflowEvaluationOptions", FUIAction(), FOnGetContent::CreateSP(Toolkit.ToSharedRef(), &FDataflowEditorToolkit::GenerateEvaluationOptionsMenu), LOCTEXT("DataflowEvaluationOptions", "Options"), LOCTEXT("DataflowEvaluationOptions_ToolbarTooltip", "Options to customize how the Dataflow Graph evaluates"), TAttribute<FSlateIcon>(), true );
1132   Записывает в EvaluationOptions.StyleNameOverride значение "SlimToolBar"
1133   Вызывает DynamicSection.AddEntry(EvaluationOptions)
```

<a id="sym-131480"></a>

## FDataflowEditorToolkit::GenerateEvaluationOptionsMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1184 · function

```
TSharedRef<SWidget> FDataflowEditorToolkit::GenerateEvaluationOptionsMenu()
```

AST · строки 1184–1197

```
1186 Объявляет — FMenuBuilder MenuBuilder(true, GetToolkitCommands());
1187 Вызывает MenuBuilder.BeginSection(TEXT("Section"))
1188 Вызывает MenuBuilder.AddMenuEntry(FDataflowEditorCommands::Get().EvaluateGraphAutomatic)
1189 Вызывает MenuBuilder.AddMenuEntry(FDataflowEditorCommands::Get().EvaluateGraphManual)
1190 Вызывает MenuBuilder.AddSeparator()
1191 Вызывает MenuBuilder.AddMenuEntry(FDataflowEditorCommands::Get().ClearGraphCache)
1192 Вызывает MenuBuilder.AddSeparator()
1193 Вызывает MenuBuilder.AddMenuEntry(FDataflowEditorCommands::Get().TogglePerfData)
1194 Вызывает MenuBuilder.AddMenuEntry(FDataflowEditorCommands::Get().ToggleAsyncEvaluation)
1195 Вызывает MenuBuilder.EndSection()
1196 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-131481"></a>

## FDataflowEditorToolkit::IsEvaluateButtonEnabled

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1199 · function

```
bool FDataflowEditorToolkit::IsEvaluateButtonEnabled() const
```

AST · строки 1199–1203

```
1202 Возвращает (EvaluationMode == EDataflowEditorEvaluationMode::Manual || IsGraphDirty())
```

<a id="sym-131482"></a>

## FDataflowEditorToolkit::AddDataflowActionWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1205 · function

```
void FDataflowEditorToolkit::AddDataflowActionWidget(FToolMenuSection & InSection)
```

AST · строки 1205–1334

```
1207 Вызывает InSection.AddSeparator(TEXT("Dataflow Actions"))
1210 Вызывает ToolkitCommands->MapAction(FDataflowEditorCommands::Get().ConvertToEmbeddedDataflow, FExecuteAction::CreateSP(this, &FDataflowEditorToolkit::ConvertToEmbeddedDataflow), FCanExecuteAction::CreateSP(this, &FDataflowEditorToolkit::IsExternalDataflow), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FDataflowEditorToolkit::IsExternalDataflow) )
1217 Вызывает InSection.AddDynamicEntry("DataflowActionConvertToEmbed", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& DynamicSection) { DynamicSection.AddEntry(FToolMenuEntry::InitToolBarButton( FDataflowEditorCommands::Get().ConvertToEmbeddedDataflow, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon() )); }))
1228 Вызывает ToolkitCommands->MapAction(FDataflowEditorCommands::Get().ConvertToExternalDataflow, FExecuteAction::CreateSP(this, &FDataflowEditorToolkit::ConvertToExternalDataflow), FCanExecuteAction::CreateSP(this, &FDataflowEditorToolkit::IsEmbeddedDataflow), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FDataflowEditorToolkit::IsEmbeddedDataflow) )
1235 Вызывает InSection.AddDynamicEntry("DataflowActionConvertToExternal", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& DynamicSection) { DynamicSection.AddEntry(FToolMenuEntry::InitToolBarButton( FDataflowEditorCommands::Get().ConvertToExternalDataflow, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon() )); }))
1246 Вызывает ToolkitCommands->MapAction(FDataflowEditorCommands::Get().ToggleDataflowEditingLock, FExecuteAction::CreateSP(this, &FDataflowEditorToolkit::ToggleDataflowEditingLock), FCanExecuteAction::CreateSP(this, &FDataflowEditorToolkit::IsExternalDataflow), FIsActionChecked::CreateSP(this, &FDataflowEditorToolkit::IsEditable), FIsActionButtonVisible::CreateSP(this, &FDataflowEditorToolkit::IsEditingLockButtonVisible) )
1253 Вызывает InSection.AddDynamicEntry("DataflowActionLockUnlockGraph", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& DynamicSection) { using namespace UE::Dataflow::Private; if (const TSharedPtr<FDataflowEditorToolkit> Toolkit = GetAssetEditorToolkitFromMenuContext(DynamicSection.FindContext<UAssetEditorToolkitMenuContext>())) { const FSlateIcon UnlockedIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Unlock"); const FSlateIcon LockedIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Lock"); const FText UnlockedText = LOCTEXT("LockEditing_Text", "Lock Editing"); const FText UnlockedTooltip = LOCTEXT("lockEditing_Tooltip", "Lock Editing for this external Dataflow asset so that other assets using will not be affected by any potential changes (Default behavior)"); const FText LockedText = LOCTEXT("UnlockEditing_Text", "Unlock Editing"); const FText LockedTooltip = LOCTEXT("UnlockEditing_Tooltip", "Unlock Editing for this external Dataflow asset\nWarning : this asset may be used by other asset and changes made will affect them"); TWeakPtr<FDataflowEditorToolkit> WeakToolkit = Toolkit; DynamicSection.AddEntry(FToolMenuEntry::InitToolBarButton( FDataflowEditorCommands::Get().ToggleDataflowEditingLock, TAttribute<FText>::CreateLambda([WeakToolkit, UnlockedText, LockedText]() { if (TSharedPtr<FDataflowEditorToolkit> ToolkitPtr = WeakToolkit.Pin()) { return ToolkitPtr->AllowExternalDataflowEditing() ? UnlockedText : LockedText; } return UnlockedText; }), TAttribute<FText>::CreateLambda([WeakToolkit, UnlockedTooltip, LockedTooltip]() { if (TSharedPtr<FDataflowEditorToolkit> ToolkitPtr = WeakToolkit.Pin()) { return ToolkitPtr->AllowExternalDataflowEditing() ? UnlockedTooltip : LockedTooltip; } return UnlockedTooltip; }), TAttribute<FSlateIcon>::CreateLambda([WeakToolkit, UnlockedIcon, LockedIcon]() { if (TSharedPtr<FDataflowEditorToolkit> ToolkitPtr = WeakToolkit.Pin()) { return ToolkitPtr->AllowExternalDataflowEditing() ? UnlockedIcon : LockedIcon; } return UnlockedIcon; }) )); } }))
1297 Вызывает InSection.AddDynamicEntry("DataflowActionOpenReferenceAsset", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& DynamicSection) { using namespace UE::Dataflow::Private; if (const TSharedPtr<FDataflowEditorToolkit> Toolkit = GetAssetEditorToolkitFromMenuContext(DynamicSection.FindContext<UAssetEditorToolkitMenuContext>())) { TWeakPtr<FDataflowEditorToolkit> WeakToolkit = Toolkit; DynamicSection.AddEntry(FToolMenuEntry::InitToolBarButton( TEXT("DataflowOpenReferenceAsset"), FUIAction( FExecuteAction::CreateLambda([WeakToolkit]() { if (TSharedPtr<FDataflowEditorToolkit> ToolkitPtr = WeakToolkit.Pin()) { if (UObject* ReferenceAsset = ToolkitPtr->GetReferenceAsset()) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ReferenceAsset); } } } ), FCanExecuteAction::CreateLambda([WeakToolkit]() { if (TSharedPtr<FDataflowEditorToolkit> ToolkitPtr = WeakToolkit.Pin()) { return !ToolkitPtr->IsReferenceAssetNullOrSameAsBoundAsset(); } return false; } ) ), TAttribute<FText>(LOCTEXT("OpenReferenceAssetLabel", "Open Reference Asset")), LOCTEXT("OpenReferenceAssetTooltip", "Open reference asset in an editor"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x") )); } }))
```

<a id="sym-131483"></a>

## FDataflowEditorToolkit::AddDataflowActionWidget::__anon2940e35a0b02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1218 · function

```
FDataflowEditorToolkit::AddDataflowActionWidget::__anon2940e35a0b02(FToolMenuSection& DynamicSection)
```

Лямбда AST · строки 1218–1225

```
1217 Захват лямбды — []
1219 Вызывает DynamicSection.AddEntry(FToolMenuEntry::InitToolBarButton( FDataflowEditorCommands::Get().ConvertToEmbeddedDataflow, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon() ))
```

<a id="sym-131484"></a>

## FDataflowEditorToolkit::AddDataflowActionWidget::__anon2940e35a0c02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1236 · function

```
FDataflowEditorToolkit::AddDataflowActionWidget::__anon2940e35a0c02(FToolMenuSection& DynamicSection)
```

Лямбда AST · строки 1236–1243

```
1235 Захват лямбды — []
1237 Вызывает DynamicSection.AddEntry(FToolMenuEntry::InitToolBarButton( FDataflowEditorCommands::Get().ConvertToExternalDataflow, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon() ))
```

<a id="sym-131485"></a>

## FDataflowEditorToolkit::AddDataflowActionWidget::__anon2940e35a0d02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1254 · function

```
FDataflowEditorToolkit::AddDataflowActionWidget::__anon2940e35a0d02(FToolMenuSection& DynamicSection)
```

Лямбда AST · строки 1254–1294

```
1253 Захват лямбды — []
1255 Объявляет — using namespace UE::Dataflow::Private;
1256 Если (const TSharedPtr<FDataflowEditorToolkit> Toolkit = GetAssetEditorToolkitFromMenuContext(DynamicSection.FindContext<UAssetEditorToolkitMenuContext>()))
1258   Объявляет — const FSlateIcon UnlockedIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Unlock");
1259   Объявляет — const FSlateIcon LockedIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Lock");
1260   Объявляет — const FText UnlockedText = LOCTEXT("LockEditing_Text", "Lock Editing");
1261   Объявляет — const FText UnlockedTooltip = LOCTEXT("lockEditing_Tooltip", "Lock Editing for this external Dataflow asset so that other assets using will not be affected by any potential changes (Default behavior)");
1262   Объявляет — const FText LockedText = LOCTEXT("UnlockEditing_Text", "Unlock Editing");
1263   Объявляет — const FText LockedTooltip = LOCTEXT("UnlockEditing_Tooltip", "Unlock Editing for this external Dataflow asset\nWarning : this asset may be used by other asset and changes made will affect them");
1265   Объявляет — TWeakPtr<FDataflowEditorToolkit> WeakToolkit = Toolkit;
1266   Вызывает DynamicSection.AddEntry(FToolMenuEntry::InitToolBarButton( FDataflowEditorCommands::Get().ToggleDataflowEditingLock, TAttribute<FText>::CreateLambda([WeakToolkit, UnlockedText, LockedText]() { if (TSharedPtr<FDataflowEditorToolkit> ToolkitPtr = WeakToolkit.Pin()) { return ToolkitPtr->AllowExternalDataflowEditing() ? UnlockedText : LockedText; } return UnlockedText; }), TAttribute<FText>::CreateLambda([WeakToolkit, UnlockedTooltip, LockedTooltip]() { if (TSharedPtr<FDataflowEditorToolkit> ToolkitPtr = WeakToolkit.Pin()) { return ToolkitPtr->AllowExternalDataflowEditing() ? UnlockedTooltip : LockedTooltip; } return UnlockedTooltip; }), TAttribute<FSlateIcon>::CreateLambda([WeakToolkit, UnlockedIcon, LockedIcon]() { if (TSharedPtr<FDataflowEditorToolkit> ToolkitPtr = WeakToolkit.Pin()) { return ToolkitPtr->AllowExternalDataflowEditing() ? UnlockedIcon : LockedIcon; } return UnlockedIcon; }) ))
```

<a id="sym-131486"></a>

## FDataflowEditorToolkit::AddDataflowActionWidget::__anon2940e35a0d02::__anon2940e35a0e02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1269 · function

```
FDataflowEditorToolkit::AddDataflowActionWidget::__anon2940e35a0d02::__anon2940e35a0e02()
```

Лямбда AST · строки 1269–1275

```
1268 Захват лямбды — [WeakToolkit, UnlockedText, LockedText]
1270 Если (TSharedPtr<FDataflowEditorToolkit> ToolkitPtr = WeakToolkit.Pin())
1272   Возвращает ToolkitPtr->AllowExternalDataflowEditing() ? UnlockedText : LockedText
1274 Возвращает UnlockedText
```

<a id="sym-131487"></a>

## FDataflowEditorToolkit::AddDataflowActionWidget::__anon2940e35a0d02::__anon2940e35a0f02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1277 · function

```
FDataflowEditorToolkit::AddDataflowActionWidget::__anon2940e35a0d02::__anon2940e35a0f02()
```

Лямбда AST · строки 1277–1283

```
1276 Захват лямбды — [WeakToolkit, UnlockedTooltip, LockedTooltip]
1278 Если (TSharedPtr<FDataflowEditorToolkit> ToolkitPtr = WeakToolkit.Pin())
1280   Возвращает ToolkitPtr->AllowExternalDataflowEditing() ? UnlockedTooltip : LockedTooltip
1282 Возвращает UnlockedTooltip
```

<a id="sym-131488"></a>

## FDataflowEditorToolkit::AddDataflowActionWidget::__anon2940e35a0d02::__anon2940e35a1002

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1285 · function

```
FDataflowEditorToolkit::AddDataflowActionWidget::__anon2940e35a0d02::__anon2940e35a1002()
```

Лямбда AST · строки 1285–1291

```
1284 Захват лямбды — [WeakToolkit, UnlockedIcon, LockedIcon]
1286 Если (TSharedPtr<FDataflowEditorToolkit> ToolkitPtr = WeakToolkit.Pin())
1288   Возвращает ToolkitPtr->AllowExternalDataflowEditing() ? UnlockedIcon : LockedIcon
1290 Возвращает UnlockedIcon
```

<a id="sym-131489"></a>

## FDataflowEditorToolkit::AddDataflowActionWidget::__anon2940e35a1102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1298 · function

```
FDataflowEditorToolkit::AddDataflowActionWidget::__anon2940e35a1102(FToolMenuSection& DynamicSection)
```

Лямбда AST · строки 1298–1333

```
1297 Захват лямбды — []
1299 Объявляет — using namespace UE::Dataflow::Private;
1300 Если (const TSharedPtr<FDataflowEditorToolkit> Toolkit = GetAssetEditorToolkitFromMenuContext(DynamicSection.FindContext<UAssetEditorToolkitMenuContext>()))
1302   Объявляет — TWeakPtr<FDataflowEditorToolkit> WeakToolkit = Toolkit;
1304   Вызывает DynamicSection.AddEntry(FToolMenuEntry::InitToolBarButton( TEXT("DataflowOpenReferenceAsset"), FUIAction( FExecuteAction::CreateLambda([WeakToolkit]() { if (TSharedPtr<FDataflowEditorToolkit> ToolkitPtr = WeakToolkit.Pin()) { if (UObject* ReferenceAsset = ToolkitPtr->GetReferenceAsset()) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ReferenceAsset); } } } ), FCanExecuteAction::CreateLambda([WeakToolkit]() { if (TSharedPtr<FDataflowEditorToolkit> ToolkitPtr = WeakToolkit.Pin()) { return !ToolkitPtr->IsReferenceAssetNullOrSameAsBoundAsset(); } return false; } ) ), TAttribute<FText>(LOCTEXT("OpenReferenceAssetLabel", "Open Reference Asset")), LOCTEXT("OpenReferenceAssetTooltip", "Open reference asset in an editor"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x") ))
```

<a id="sym-131490"></a>

## FDataflowEditorToolkit::AddDataflowActionWidget::__anon2940e35a1102::__anon2940e35a1202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1308 · function

```
FDataflowEditorToolkit::AddDataflowActionWidget::__anon2940e35a1102::__anon2940e35a1202()
```

Лямбда AST · строки 1308–1316

```
1307 Захват лямбды — [WeakToolkit]
1309 Если (TSharedPtr<FDataflowEditorToolkit> ToolkitPtr = WeakToolkit.Pin())
1311   Если (UObject* ReferenceAsset = ToolkitPtr->GetReferenceAsset())
1313     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ReferenceAsset)
```

<a id="sym-131491"></a>

## FDataflowEditorToolkit::AddDataflowActionWidget::__anon2940e35a1102::__anon2940e35a1302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1319 · function

```
FDataflowEditorToolkit::AddDataflowActionWidget::__anon2940e35a1102::__anon2940e35a1302()
```

Лямбда AST · строки 1319–1325

```
1318 Захват лямбды — [WeakToolkit]
1320 Если (TSharedPtr<FDataflowEditorToolkit> ToolkitPtr = WeakToolkit.Pin())
1322   Возвращает !ToolkitPtr->IsReferenceAssetNullOrSameAsBoundAsset()
1324 Возвращает false
```

<a id="sym-131492"></a>

## FDataflowEditorToolkit::IsEmbeddedDataflow

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1336 · function

```
bool FDataflowEditorToolkit::IsEmbeddedDataflow() const
```

AST · строки 1336–1346

```
1338 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
1340   Если (const UDataflow* DataflowAsset = EditorContent->GetDataflowAsset())
1342     Возвращает !DataflowAsset->IsAsset()
1345 Возвращает false
```

<a id="sym-131493"></a>

## FDataflowEditorToolkit::IsExternalDataflow

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1348 · function

```
bool FDataflowEditorToolkit::IsExternalDataflow() const
```

AST · строки 1348–1351

```
1350 Возвращает !IsEmbeddedDataflow()
```

<a id="sym-131494"></a>

## FDataflowEditorToolkit::GetReferenceAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1353 · function

```
UObject * FDataflowEditorToolkit::GetReferenceAsset() const
```

AST · строки 1353–1363

```
1355 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
1357   Если (const UDataflow* DataflowAsset = EditorContent->GetDataflowAsset())
1359     Возвращает DataflowAsset->ReferenceAsset
1362 Возвращает nullptr
```

<a id="sym-131495"></a>

## FDataflowEditorToolkit::IsReferenceAssetNullOrSameAsBoundAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1365 · function

```
bool FDataflowEditorToolkit::IsReferenceAssetNullOrSameAsBoundAsset() const
```

AST · строки 1365–1379

```
1367 Объявляет — UObject* ReferenceAsset = nullptr;
1368 Объявляет — bool bIsReferenceAssetNullOrSameAsBoundAsset = true;
1369 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
1371   Если (const UDataflow* DataflowAsset = EditorContent->GetDataflowAsset())
1373     Записывает в ReferenceAsset значение DataflowAsset->ReferenceAsset
1375   Объявляет — TObjectPtr<UObject> BoundAsset = EditorContent->GetDataflowOwner();
1376   Записывает в bIsReferenceAssetNullOrSameAsBoundAsset значение (ReferenceAsset == nullptr) || (BoundAsset == ReferenceAsset)
1378 Возвращает bIsReferenceAssetNullOrSameAsBoundAsset
```

<a id="sym-131496"></a>

## FDataflowEditorToolkit::AllowExternalDataflowEditing

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1381 · function

```
bool FDataflowEditorToolkit::AllowExternalDataflowEditing() const
```

AST · строки 1381–1384

```
1383 Возвращает IsExternalDataflow() && bAllowExternalDataflowEditing && IsReferenceAssetNullOrSameAsBoundAsset()
```

<a id="sym-131497"></a>

## FDataflowEditorToolkit::IsEditable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1386 · function

```
bool FDataflowEditorToolkit::IsEditable() const
```

AST · строки 1386–1389

```
1388 Возвращает (IsEmbeddedDataflow() || AllowExternalDataflowEditing() || bDataflowForceGraphEditable)
```

<a id="sym-131498"></a>

## FDataflowEditorToolkit::IsEditingLockButtonVisible

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1391 · function

```
bool FDataflowEditorToolkit::IsEditingLockButtonVisible() const
```

AST · строки 1391–1394

```
1393 Возвращает IsExternalDataflow() && IsReferenceAssetNullOrSameAsBoundAsset() && !bDataflowForceGraphEditable
```

<a id="sym-131499"></a>

## FDataflowEditorToolkit::ConvertToEmbeddedDataflow

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1396 · function

```
void FDataflowEditorToolkit::ConvertToEmbeddedDataflow()
```

AST · строки 1396–1421

```
1398 Вызывает ensure(IsExternalDataflow())
1400 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
1402   Если (TObjectPtr<UObject> BoundAsset = EditorContent->GetDataflowOwner())
1404     Объявляет — const TObjectPtr<UDataflow> PreviousDataflowAsset = EditorContent->GetDataflowAsset();
1406     Объявляет — UDataflow* NewDataflowAsset = nullptr;
1407     Если (UE::DataflowAssetDefinitionHelpers::EmbedDataflowAsset(BoundAsset, NewDataflowAsset))
1409       Вызывает BoundAsset->Modify()
1412       Если (PreviousDataflowAsset)
1414         Вызывает RemoveEditingObject(PreviousDataflowAsset)
1417       Вызывает ResetEditor()
```

<a id="sym-131500"></a>

## FDataflowEditorToolkit::ConvertToExternalDataflow

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1423 · function

```
void FDataflowEditorToolkit::ConvertToExternalDataflow()
```

AST · строки 1423–1445

```
1425 Вызывает ensure(IsEmbeddedDataflow())
1426 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
1428   Если (TObjectPtr<UObject> BoundAsset = EditorContent->GetDataflowOwner())
1430     Объявляет — const TObjectPtr<UDataflow> PreviousDataflowAsset = EditorContent->GetDataflowAsset();
1432     Объявляет — UDataflow* NewDataflowAsset = nullptr;
1433     Если (UE::DataflowAssetDefinitionHelpers::MakeShareableDataflowAsset(BoundAsset, NewDataflowAsset))
1436       Если (PreviousDataflowAsset)
1438         Вызывает RemoveEditingObject(PreviousDataflowAsset)
1441       Вызывает ResetEditor()
```

<a id="sym-131501"></a>

## FDataflowEditorToolkit::ToggleDataflowEditingLock

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1447 · function

```
void FDataflowEditorToolkit::ToggleDataflowEditingLock()
```

AST · строки 1447–1453

```
1449 Если (IsExternalDataflow() && IsReferenceAssetNullOrSameAsBoundAsset())
1451   Записывает в bAllowExternalDataflowEditing значение !bAllowExternalDataflowEditing
```

<a id="sym-131502"></a>

## FDataflowEditorToolkit::InitializeEdMode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1455 · function

```
void FDataflowEditorToolkit::InitializeEdMode(UBaseCharacterFXEditorMode * EdMode)
```

AST · строки 1455–1483

```
1457 Объявляет — UDataflowEditorMode* DataflowMode = Cast<UDataflowEditorMode>(EdMode);
1458 Вызывает check(DataflowMode)
1459 Вызывает DataflowMode->SetDataflowEditor(DataflowEditor)
1463 Вызывает DataflowMode->SetDataflowConstructionScene(ConstructionScene)
1465 Вызывает checkf(SimulationScene, TEXT("Expected SimulationScene to have been created in FDataflowEditorToolkit constructor"))
1466 Вызывает DataflowMode->SetDataflowSimlationScene(SimulationScene)
1469 Вызывает DataflowMode->SetDataflowGraphEditor(GraphEditor)
1470 Объявляет — TArray<TObjectPtr<UObject>> ObjectsToEdit;
1471 Вызывает OwningAssetEditor->GetObjectsToEdit(MutableView(ObjectsToEdit))
1472 Вызывает DataflowMode->InitializeTargets(ObjectsToEdit)
1474 Если (TSharedPtr<FModeToolkit> ModeToolkit = DataflowMode->GetToolkit().Pin())
1476   Объявляет — FDataflowEditorModeToolkit* DataflowModeToolkit = static_cast<FDataflowEditorModeToolkit*>(ModeToolkit.Get());
1477   Вызывает DataflowModeToolkit->SetConstructionViewportWidget(DataflowConstructionViewport)
1478   Вызывает DataflowModeToolkit->SetSimulationViewportWidget(DataflowSimulationViewport)
1482 Вызывает FBaseCharacterFXEditorToolkit::InitializeEdMode(EdMode)
```

<a id="sym-131503"></a>

## FDataflowEditorToolkit::CreateEditorModeUILayer

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1485 · function

```
void FDataflowEditorToolkit::CreateEditorModeUILayer()
```

Передаёт управление FBaseCharacterFXEditorToolkit::CreateEditorModeUILayer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1485–1488

```
1487 Вызывает FBaseCharacterFXEditorToolkit::CreateEditorModeUILayer()
```

<a id="sym-131504"></a>

## FDataflowEditorToolkit::GetSaveableObjects

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1490 · function

```
void FDataflowEditorToolkit::GetSaveableObjects(TArray<UObject * > & OutObjects) const
```

AST · строки 1490–1512

```
1492 Вызывает FBaseCharacterFXEditorToolkit::GetSaveableObjects(OutObjects)
1494 Если (ensure(GetEditorContent()))
1496   Если (UDataflow* DataflowAsset = GetEditorContent()->GetDataflowAsset())
1498     Если (DataflowAsset->IsAsset())
1500       Вызывает OutObjects.AddUnique(DataflowAsset)
1502     Если (DataflowAsset->PreviewCacheAsset.IsValid())
1504       Вызывает OutObjects.AddUnique(DataflowAsset->PreviewCacheAsset.Get())
1506     Если (DataflowAsset->PreviewGeometryCacheAsset.IsValid())
1508       Вызывает OutObjects.AddUnique(DataflowAsset->PreviewGeometryCacheAsset.Get())
```

<a id="sym-131505"></a>

## FDataflowEditorToolkit::OnAssetsSavedAs

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1514 · function

```
void FDataflowEditorToolkit::OnAssetsSavedAs(const TArray<UObject * > & SavedObjects)
```

AST · строки 1514–1571

```
1517 Объявляет — UDataflow* NewDataflowAsset = nullptr;
1518 Объявляет — UObject* NewAssetWithInterface = nullptr;
1519 Объявляет — IDataflowInstanceInterface* NewDataflowInterface = nullptr;
1520 Объявляет — UChaosCacheCollection* NewChaosCache = nullptr;
1521 Объявляет — UGeometryCache* NewGeomCache = nullptr;
1522 Перебор — for (UObject* const SavedObj : SavedObjects)
1524   Если (SavedObj->IsA<UDataflow>())
1526     Записывает в NewDataflowAsset значение Cast<UDataflow>(SavedObj)
1528   Иначе
1528     Если (IDataflowInstanceInterface* Interface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(SavedObj))
1530       Записывает в NewAssetWithInterface значение SavedObj
1531       Записывает в NewDataflowInterface значение Interface
1533     Иначе
1533       Если (SavedObj->IsA<UChaosCacheCollection>())
1535         Записывает в NewChaosCache значение Cast<UChaosCacheCollection>(SavedObj)
1537       Иначе
1537         Если (SavedObj->IsA<UGeometryCache>())
1539           Записывает в NewGeomCache значение Cast<UGeometryCache>(SavedObj)
1543 Объявляет — TArray<UPackage*> PackagesToSave;
1544 Если (NewDataflowAsset && (NewChaosCache || NewGeomCache))
1546   Записывает в NewDataflowAsset->PreviewCacheAsset значение NewChaosCache
1547   Записывает в NewDataflowAsset->PreviewGeometryCacheAsset значение NewGeomCache
1550   Вызывает NewDataflowAsset->MarkPackageDirty()
1551   Вызывает PackagesToSave.AddUnique(NewDataflowAsset->GetOutermost())
1553 Если (NewDataflowAsset && NewDataflowInterface && NewAssetWithInterface)
1555   Вызывает NewDataflowInterface->GetDataflowInstance().SetDataflowAsset(NewDataflowAsset)
1558   Вызывает NewAssetWithInterface->MarkPackageDirty()
1559   Вызывает PackagesToSave.Add(NewAssetWithInterface->GetOutermost())
1562 Если (!PackagesToSave.IsEmpty())
1564   Объявляет — constexpr bool bPromptToSave = false;
1565   Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, bCheckDirtyOnAssetSave, bPromptToSave)
1569   Вызывает UPackageTools::ReloadPackages(PackagesToSave)
```

<a id="sym-131506"></a>

## FDataflowEditorToolkit::ShouldReopenEditorForSavedAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1573 · function

```
bool FDataflowEditorToolkit::ShouldReopenEditorForSavedAsset(const UObject * Asset) const
```

AST · строки 1573–1589

```
1576 Если (Asset->IsA<UDataflow>())
1578   Возвращает UE::DataflowAssetDefinitionHelpers::CanOpenDataflowAssetInEditor(Asset)
1580 Если (Asset->IsA<UChaosCacheCollection>())
1582   Возвращает false
1584 Если (Asset->IsA<UGeometryCache>())
1586   Возвращает false
1588 Возвращает true
```

<a id="sym-131507"></a>

## FDataflowPreviewSceneDescriptionCustomization::FDataflowPreviewSceneDescriptionCustomization

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1596 · prototype

```
FDataflowPreviewSceneDescriptionCustomization::FDataflowPreviewSceneDescriptionCustomization(const TArray<UDataflowBaseContent * > & DataflowContents)
```

[Разбор связанной реализации](symbols-0132.md#sym-131510)

<a id="sym-131508"></a>

## FDataflowPreviewSceneDescriptionCustomization::~FDataflowPreviewSceneDescriptionCustomization

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1598 · function

```
FDataflowPreviewSceneDescriptionCustomization::~FDataflowPreviewSceneDescriptionCustomization()
```

AST · строки 1598–1598

```
1598 Пустое тело функции.
```

<a id="sym-131509"></a>

## FDataflowPreviewSceneDescriptionCustomization::CustomizeDetails

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1602 · prototype

```
void FDataflowPreviewSceneDescriptionCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0132.md#sym-131511)

Комментарий исходника

```
Customize details for the description
```

<a id="sym-131510"></a>

## FDataflowPreviewSceneDescriptionCustomization::FDataflowPreviewSceneDescriptionCustomization

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1609 · function

```
FDataflowPreviewSceneDescriptionCustomization::FDataflowPreviewSceneDescriptionCustomization(const TArray<UDataflowBaseContent * > & DataflowContents)
```

AST · строки 1609–1621

```
1609 Инициализирует — : IDetailCustomization(), ContentTypesObjects()
1612 Объявляет — static const FString PreviewCategory = TEXT("Preview");
1613 Объявляет — TArray<UObject*>& PreviewObjects = ContentTypesObjects.FindOrAdd(PreviewCategory);
1614 Перебор — for(UDataflowBaseContent* DataflowContent : DataflowContents)
1616   Если (DataflowContent)
1618     Вызывает PreviewObjects.Add(DataflowContent)
```

<a id="sym-131511"></a>

## FDataflowPreviewSceneDescriptionCustomization::CustomizeDetails

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1623 · function

```
void FDataflowPreviewSceneDescriptionCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 1623–1633

```
1625 Объявляет — FAddPropertyParams PropertyParams;
1626 Вызывает PropertyParams.AllowChildren(true)
1627 Вызывает PropertyParams.CreateCategoryNodes(false)
1628 Вызывает PropertyParams.HideRootObjectNode(true)
1629 Перебор — for(TPair<FString, TArray<UObject*>>& ContentTypeObjects : ContentTypesObjects)
1631   Вызывает DetailBuilder.EditCategory(*ContentTypeObjects.Key).AddExternalObjects(ContentTypeObjects.Value, EPropertyLocation::Common, PropertyParams)
```

<a id="sym-131512"></a>

## FDataflowEditorToolkit::CustomizePreviewSceneDescription

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1635 · function

```
TSharedRef<class IDetailCustomization> FDataflowEditorToolkit::CustomizePreviewSceneDescription() const
```

AST · строки 1635–1639

```
1637 Объявляет — const TArray<UDataflowBaseContent*> SimulationContents = TArray<UDataflowBaseContent*>{SimulationScene->GetEditorContent()};
1638 Возвращает MakeShareable(new FDataflowPreviewSceneDescriptionCustomization(SimulationContents))
```

<a id="sym-131513"></a>

## FDataflowEditorToolkit::CustomizeAssetViewer

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1641 · function

```
TSharedRef<class IDetailCustomization> FDataflowEditorToolkit::CustomizeAssetViewer() const
```

AST · строки 1641–1644

```
1643 Возвращает MakeShareable(new FDataflowAssetViewerSettingsCustomization(SimulationSceneProfileIndexStorage))
```

<a id="sym-131514"></a>

## FDataflowEditorToolkit::CreateWidgets

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1649 · function

```
void FDataflowEditorToolkit::CreateWidgets()
```

AST · строки 1649–1691

```
1651 Вызывает FBaseCharacterFXEditorToolkit::CreateWidgets()
1653 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
1655   Если (UDataflow* DataflowAsset = EditorContent->GetDataflowAsset())
1657     Записывает в NodeDetailsEditor значение CreateNodeDetailsEditorWidget(EditorContent->GetDataflowAsset())
1658     Если (EditorContent->GetDataflowOwner() != EditorContent->GetDataflowAsset())
1660       Записывает в AssetDetailsEditor значение CreateAssetDetailsEditorWidget({EditorContent->GetDataflowOwner(),EditorContent->GetDataflowAsset()})
1662     Иначе
1664       Записывает в AssetDetailsEditor значение CreateAssetDetailsEditorWidget({EditorContent->GetDataflowAsset()})
1666     Записывает в GraphEditor значение CreateGraphEditorWidget(DataflowAsset, NodeDetailsEditor)
1669     Объявляет — UDataflowEdNode* const InitialSelectedNode = Cast<UDataflowEdNode>(GraphEditor->GetSingleSelectedNode());
1670     Вызывает EditorContent->SetSelectedNode(InitialSelectedNode)
1672     Вызывает CreateSimulationViewportClient()
1674     Объявляет — TArray<FAdvancedPreviewSceneModule::FDetailCustomizationInfo> DetailsCustomizations;
1676     Вызывает DetailsCustomizations.Add({ UDataflowSimulationSceneDescription::StaticClass(), FOnGetDetailCustomizationInstance::CreateSP(const_cast<FDataflowEditorToolkit*>(this), &FDataflowEditorToolkit::CustomizePreviewSceneDescription) })
1679     Вызывает DetailsCustomizations.Add({ UAssetViewerSettings::StaticClass(), FOnGetDetailCustomizationInstance::CreateSP(const_cast<FDataflowEditorToolkit*>(this), &FDataflowEditorToolkit::CustomizeAssetViewer) })
1682     Записывает в AdvancedPreviewSettingsWidget значение SNew(SDataflowAdvancedPreviewDetailsTab, SimulationScene.ToSharedRef()) .AdditionalSettings(SimulationScene->GetPreviewSceneDescription()) .ProfileIndexStorage(SimulationSceneProfileIndexStorage) .DetailCustomizations(DetailsCustomizations) .PropertyTypeCustomizations(TArray<FAdvancedPreviewSceneModule::FPropertyTypeCustomizationInfo>()) .Delegates(TArray<FAdvancedPreviewSceneModule::FDetailDelegates>())
```

<a id="sym-131515"></a>

## FDataflowEditorToolkit::GetViewportDelegate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1695 · function

```
AssetEditorViewportFactoryFunction FDataflowEditorToolkit::GetViewportDelegate()
```

AST · строки 1695–1716

```
1697 Объявляет — AssetEditorViewportFactoryFunction TempViewportDelegate = [this](FAssetEditorViewportConstructionArgs InArgs) { TSharedRef<SDataflowConstructionViewport> Viewport = SAssignNew(DataflowConstructionViewport, SDataflowConstructionViewport, InArgs) .ViewportClient(StaticCastSharedPtr<FDataflowConstructionViewportClient>(ViewportClient)); if (UDataflowEditorMode* const DataflowMode = Cast<UDataflowEditorMode>(EditorModeManager->GetActiveScriptableMode(UDataflowEditorMode::EM_DataflowEditorModeId))) { if (TSharedPtr<FModeToolkit> ModeToolkit = DataflowMode->GetToolkit().Pin()) { if (FDataflowEditorModeToolkit* DataflowModeToolkit = static_cast<FDataflowEditorModeToolkit*>(ModeToolkit.Get())) { DataflowModeToolkit->SetConstructionViewportWidget(DataflowConstructionViewport); } } } return Viewport; };
1715 Возвращает TempViewportDelegate
```

<a id="sym-131516"></a>

## FDataflowEditorToolkit::GetViewportDelegate::__anon2940e35a1402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1698 · function

```
FDataflowEditorToolkit::GetViewportDelegate::__anon2940e35a1402(FAssetEditorViewportConstructionArgs InArgs)
```

Лямбда AST · строки 1698–1713

```
1697 Захват лямбды — [this]
1699 Объявляет — TSharedRef<SDataflowConstructionViewport> Viewport = SAssignNew(DataflowConstructionViewport, SDataflowConstructionViewport, InArgs) .ViewportClient(StaticCastSharedPtr<FDataflowConstructionViewportClient>(ViewportClient));
1702 Если (UDataflowEditorMode* const DataflowMode = Cast<UDataflowEditorMode>(EditorModeManager->GetActiveScriptableMode(UDataflowEditorMode::EM_DataflowEditorModeId)))
1704   Если (TSharedPtr<FModeToolkit> ModeToolkit = DataflowMode->GetToolkit().Pin())
1706     Если (FDataflowEditorModeToolkit* DataflowModeToolkit = static_cast<FDataflowEditorModeToolkit*>(ModeToolkit.Get()))
1708       Вызывает DataflowModeToolkit->SetConstructionViewportWidget(DataflowConstructionViewport)
1712 Возвращает Viewport
```

<a id="sym-131517"></a>

## FDataflowEditorToolkit::CreateEditorViewportClient

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1720 · function

```
TSharedPtr<FEditorViewportClient> FDataflowEditorToolkit::CreateEditorViewportClient() const
```

AST · строки 1720–1734

```
1727 Вызывает check(EditorModeManager.IsValid())
1728 Объявляет — TSharedPtr<FDataflowConstructionViewportClient> LocalConstructionClient = MakeShared<FDataflowConstructionViewportClient>( EditorModeManager.Get(), ConstructionScene, true);
1730 Вызывает LocalConstructionClient->SetDataflowEditorToolkit(StaticCastSharedRef<FDataflowEditorToolkit>( const_cast<FDataflowEditorToolkit*>(this)->AsShared()))
1733 Возвращает LocalConstructionClient
```

<a id="sym-131518"></a>

## FDataflowEditorToolkit::CreateSimulationViewportClient

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1736 · function

```
void FDataflowEditorToolkit::CreateSimulationViewportClient()
```

AST · строки 1736–1762

```
1738 Записывает в SimulationTabContent значение MakeShareable(new FEditorViewportTabContent())
1739 Записывает в SimulationViewportClient значение MakeShared<FDataflowSimulationViewportClient>(SimulationModeManager.Get(), SimulationScene, false)
1742 Вызывает SimulationViewportClient->SetDataflowEditorToolkit(StaticCastSharedRef<FDataflowEditorToolkit>(this->AsShared()))
1744 Записывает в SimulationViewportDelegate значение [this](FAssetEditorViewportConstructionArgs InArgs) { TSharedRef<SDataflowSimulationViewport> Viewport = SAssignNew(DataflowSimulationViewport, SDataflowSimulationViewport, InArgs) .ViewportClient(StaticCastSharedPtr<FDataflowSimulationViewportClient>(SimulationViewportClient)) .CommandList(GetToolkitCommands().ToSharedPtr());; if (UDataflowEditorMode* const DataflowMode = Cast<UDataflowEditorMode>(EditorModeManager->GetActiveScriptableMode(UDataflowEditorMode::EM_DataflowEditorModeId))) { if (TSharedPtr<FModeToolkit> ModeToolkit = DataflowMode->GetToolkit().Pin()) { if (FDataflowEditorModeToolkit* DataflowModeToolkit = static_cast<FDataflowEditorModeToolkit*>(ModeToolkit.Get())) { DataflowModeToolkit->SetSimulationViewportWidget(DataflowSimulationViewport); } } } return Viewport; }
```

<a id="sym-131519"></a>

## FDataflowEditorToolkit::CreateSimulationViewportClient::__anon2940e35a1502

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1745 · function

```
FDataflowEditorToolkit::CreateSimulationViewportClient::__anon2940e35a1502(FAssetEditorViewportConstructionArgs InArgs)
```

Лямбда AST · строки 1745–1761

```
1744 Захват лямбды — [this]
1746 Объявляет — TSharedRef<SDataflowSimulationViewport> Viewport = SAssignNew(DataflowSimulationViewport, SDataflowSimulationViewport, InArgs) .ViewportClient(StaticCastSharedPtr<FDataflowSimulationViewportClient>(SimulationViewportClient)) .CommandList(GetToolkitCommands().ToSharedPtr());
1748 Операция — ;
1750 Если (UDataflowEditorMode* const DataflowMode = Cast<UDataflowEditorMode>(EditorModeManager->GetActiveScriptableMode(UDataflowEditorMode::EM_DataflowEditorModeId)))
1752   Если (TSharedPtr<FModeToolkit> ModeToolkit = DataflowMode->GetToolkit().Pin())
1754     Если (FDataflowEditorModeToolkit* DataflowModeToolkit = static_cast<FDataflowEditorModeToolkit*>(ModeToolkit.Get()))
1756       Вызывает DataflowModeToolkit->SetSimulationViewportWidget(DataflowSimulationViewport)
1760 Возвращает Viewport
```

<a id="sym-131520"></a>

## FDataflowEditorToolkit::UpdateDebugDraw

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1766 · function

```
void FDataflowEditorToolkit::UpdateDebugDraw()
```

AST · строки 1766–1783

```
1768 Если (TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
1770   Если (EditorContent->GetDataflowAsset() && EditorContent->GetDataflowAsset()->Type == EDataflowType::Construction)
1772     Объявляет — static const FString RootElementsName = "Construction Elements";
1773     Вызывает UE::Dataflow::Private::UpdateDebugDrawComponent<FDataflowNode>( EditorContent, RootElementsName, ConstructionScene, true, DebugDrawOverlayString, EditorModeManager)
1776   Иначе
1778     Объявляет — static const FString RootElementsName = "Simulation Elements";
1779     Вызывает UE::Dataflow::Private::UpdateDebugDrawComponent<FDataflowSimulationNode>( EditorContent, RootElementsName, SimulationScene, false, DebugDrawOverlayString, SimulationModeManager)
```

<a id="sym-131521"></a>

## UE::Dataflow::Private::ShowNotificationMessage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1787 · function

```
void UE::Dataflow::Private::ShowNotificationMessage(const FText & Message,const SNotificationItem::ECompletionState CompletionState)
```

AST · строки 1787–1799

```
1789 Объявляет — FNotificationInfo Info(Message);
1790 Записывает в Info.ExpireDuration значение 5.0f
1791 Записывает в Info.bUseLargeFont значение false
1792 Записывает в Info.bUseThrobber значение false
1793 Записывает в Info.bUseSuccessFailIcons значение false
1794 Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
1795 Если (Notification.IsValid())
1797   Вызывает Notification->SetCompletionState(CompletionState)
```

<a id="sym-131522"></a>

## FDataflowEditorToolkit::OnPropertyValueChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1802 · function

```
void FDataflowEditorToolkit::OnPropertyValueChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1802–1829

```
1804 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
1806   Вызывает ensure(EditorContent)
1807   Если (UDataflow* DataflowAsset = EditorContent->GetDataflowAsset())
1809     Объявляет — TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = EditorContent->GetDataflowContext();
1810     Объявляет — UE::Dataflow::FTimestamp LastNodeTimestamp = EditorContent->GetLastModifiedTimestamp();
1812     Вызывает FDataflowEditorCommands::OnPropertyValueChanged(DataflowAsset, DataflowContext, LastNodeTimestamp, PropertyChangedEvent, SelectedDataflowNodes)
1814     Если (!SelectedComments.IsEmpty())
1816       Вызывает FDataflowEditorCommands::OnCommentPropertyValueChanged(PropertyChangedEvent, SelectedComments)
1820     Вызывает GraphEditor->NotifyGraphChanged()
1825 Если (PropertyGizmoManager)
1827   Вызывает UpdateGizmos()
```

<a id="sym-131523"></a>

## FDataflowEditorToolkit::OnDataflowAssetChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1831 · function

```
void FDataflowEditorToolkit::OnDataflowAssetChanged()
```

Передаёт управление ResetEditor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1831–1834

```
1833 Вызывает ResetEditor()
```

<a id="sym-131524"></a>

## FDataflowEditorToolkit::ResetEditor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1836 · function

```
void FDataflowEditorToolkit::ResetEditor()
```

AST · строки 1836–1901

```
1838 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
1840   Если (EditorContent)
1842     Если (IDataflowInstanceInterface* DataflowInstanceInterface = UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(EditorContent->GetDataflowOwner()))
1845       Объявляет — const TArray<TSharedPtr<SDockTab>> Tabs = DocumentManager->GetAllDocumentTabs();
1846       Перебор — for (TSharedPtr<SDockTab> Tab : Tabs)
1848         Если (Tab)
1850           Вызывает Tab->RequestCloseTab()
1853       Если (GraphEditor)
1855         Вызывает GraphEditor->ClearSelectionSet()
1857       Записывает в bViewsNeedRefresh значение true
1860       Если (UDataflow* NewDataflowAsset = DataflowInstanceInterface->GetDataflowInstance().GetDataflowAsset())
1862         Записывает в NewDataflowAsset->Schema значение UDataflowSchema::StaticClass()
1863         Вызывает EditorContent->SetDataflowAsset(NewDataflowAsset)
1864         Записывает в GraphEditor значение CreateGraphEditorWidget(NewDataflowAsset, NodeDetailsEditor)
1865         Если (GraphEditorTab)
1867           Если (GraphEditor)
1869             Вызывает GraphEditorTab->SetContent(GraphEditor.ToSharedRef())
1871           Иначе
1873             Вызывает GraphEditorTab->SetContent(SNew(SSpacer))
1877       Иначе
1881         Вызывает GraphEditor.Reset()
1882         Если (GraphEditorTab)
1884           Вызывает GraphEditorTab->SetContent(SNew(SSpacer))
1887       Если (EditorModeManager)
1889         Если (UDataflowEditorMode* const DataflowMode = Cast<UDataflowEditorMode>(EditorModeManager->GetActiveScriptableMode(UDataflowEditorMode::EM_DataflowEditorModeId)))
1892           Вызывает DataflowMode->SetDataflowGraphEditor(GraphEditor)
1900 Записывает в bAllowExternalDataflowEditing значение false
```

<a id="sym-131525"></a>

## FDataflowEditorToolkit::OnAssetPropertyValueChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1903 · function

```
void FDataflowEditorToolkit::OnAssetPropertyValueChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1903–1916

```
1905 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
1907   Если (PropertyChangedEvent.GetPropertyName()== FDataflowInstance::GetDataflowAssetPropertyName())
1909     Вызывает ResetEditor()
1911   Если (ensure(EditorContent))
1913     Вызывает FDataflowEditorCommands::OnAssetPropertyValueChanged(EditorContent, PropertyChangedEvent)
```

<a id="sym-131526"></a>

## FDataflowEditorToolkit::OnNodeVerifyTitleCommit

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1918 · function

```
bool FDataflowEditorToolkit::OnNodeVerifyTitleCommit(const FText & NewText,UEdGraphNode * GraphNode,FText & OutErrorMessage)
```

Возвращает результат FDataflowEditorCommands::OnNodeVerifyTitleCommit с аргументами NewText, GraphNode, OutErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1918–1921

```
1920 Возвращает FDataflowEditorCommands::OnNodeVerifyTitleCommit(NewText, GraphNode, OutErrorMessage)
```

<a id="sym-131527"></a>

## FDataflowEditorToolkit::OnNodeTitleCommitted

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1923 · function

```
void FDataflowEditorToolkit::OnNodeTitleCommitted(const FText & InNewText,ETextCommit::Type InCommitType,UEdGraphNode * GraphNode)
```

Передаёт управление FDataflowEditorCommands::OnNodeTitleCommitted с аргументами InNewText, InCommitType, GraphNode. Сам вызов записан как отдельная инструкция.

AST · строки 1923–1926

```
1925 Вызывает FDataflowEditorCommands::OnNodeTitleCommitted(InNewText, InCommitType, GraphNode)
```

<a id="sym-131528"></a>

## FDataflowEditorToolkit::OnNodeDoubleClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1928 · function

```
void FDataflowEditorToolkit::OnNodeDoubleClicked(UEdGraphNode * ClickedNode)
```

AST · строки 1928–1944

```
1931 Если (UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(ClickedNode))
1933   Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowEdNode->GetDataflowNode())
1935     Если (FDataflowCallSubGraphNode* CallSubGraphNode = DataflowNode->AsType<FDataflowCallSubGraphNode>())
1937       Если (UDataflowSubGraph* Subgraph = GetSubGraph(CallSubGraphNode->GetSubGraphGuid()))
1939         Вызывает OpenSubGraphTab(Subgraph)
```

<a id="sym-131529"></a>

## FDataflowEditorToolkit::FilterDataflowEdNodesFromSet

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1946 · function

```
TSet<TObjectPtr<UDataflowEdNode>> FDataflowEditorToolkit::FilterDataflowEdNodesFromSet(const TSet<UObject * > & Set)
```

AST · строки 1946–1957

```
1948 Объявляет — TSet<TObjectPtr<UDataflowEdNode>> DataflowEdNodes;
1949 Перебор — for (UObject* ObjectPtr : Set)
1951   Если (UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(ObjectPtr))
1953     Вызывает DataflowEdNodes.Add(DataflowEdNode)
1956 Возвращает DataflowEdNodes
```

<a id="sym-131530"></a>

## FDataflowEditorToolkit::GetOnlyFromSet

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1959 · function

```
const TObjectPtr<UDataflowEdNode> FDataflowEditorToolkit::GetOnlyFromSet(const TSet<TObjectPtr<UDataflowEdNode>> & Set)
```

AST · строки 1959–1966

```
1961 Если (Set.Num() == 1)
1963   Возвращает *Set.CreateConstIterator()
1965 Возвращает nullptr
```

<a id="sym-131531"></a>

## FDataflowEditorToolkit::OnNodeSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1968 · function

```
void FDataflowEditorToolkit::OnNodeSelectionChanged(const TSet<UObject * > & InNewSelection)
```

AST · строки 1968–2050

```
1971 Объявляет — TSet<TObjectPtr<UDataflowEdNode>> PreviouslySelectedNodes = SelectedDataflowNodes;
1972 Записывает в SelectedDataflowNodes значение FilterDataflowEdNodesFromSet(InNewSelection)
1974 Вызывает SelectedComments.Reset()
1975 Объявляет — auto IsACommentNode = [](UObject* Obj) { return Cast<UEdGraphNode_Comment>(Obj) != nullptr; };
1976 Объявляет — auto CastToCommentNode = [](UObject* Obj) { return Cast<UEdGraphNode_Comment>(Obj); };
1977 Вызывает Algo::TransformIf(InNewSelection, SelectedComments, IsACommentNode, CastToCommentNode)
1980 Объявляет — TSet<TObjectPtr<UDataflowEdNode>> DeselectedNodes = PreviouslySelectedNodes.Difference(SelectedDataflowNodes);
1981 Объявляет — TSet<TObjectPtr<UDataflowEdNode>> StillSelectedNodes = PreviouslySelectedNodes.Intersect(SelectedDataflowNodes);
1982 Объявляет — TSet<TObjectPtr<UDataflowEdNode>> NewlySelectedNodes = SelectedDataflowNodes.Difference(PreviouslySelectedNodes);
1985 Объявляет — auto SetShouldRenderNodeFlag = [](const TSet<TObjectPtr<UDataflowEdNode>>& Nodes, bool bValue) { for (UDataflowEdNode* const Node : Nodes) { if (Node) { Node->SetShouldRenderNode(bValue); } } };
1996 Объявляет — const TObjectPtr<UDataflowEdNode> PrevSelectedNode = GetOnlyFromSet(PreviouslySelectedNodes);
1997 Объявляет — const TObjectPtr<UDataflowEdNode> NewSelectedNode = GetOnlyFromSet(SelectedDataflowNodes);
1998 Объявляет — const bool bSingleSelectionChanged = (PrevSelectedNode != NewSelectedNode);
2000 Вызывает SetShouldRenderNodeFlag(DeselectedNodes, false)
2001 Вызывает SetShouldRenderNodeFlag({ NewSelectedNode }, true)
2004 Объявляет — UDataflowEditorMode* const DataflowMode = Cast<UDataflowEditorMode>(EditorModeManager->GetActiveScriptableMode(UDataflowEditorMode::EM_DataflowEditorModeId));
2008 Если (DataflowMode && bSingleSelectionChanged)
2010   Вызывает DataflowMode->ShutdownActiveToolIfNeeded(EToolShutdownType::Accept)
2013 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent(); EditorContent->GetDataflowAsset())
2015   Вызывает EditorContent->SetSelectedNode(NewSelectedNode)
2016   Вызывает EditorContent->SetSelectedCollection(nullptr, /*bCollectionIsInput=*/ false)
2018   Если (bSingleSelectionChanged)
2021     Если (GetDataflowGraphEditor()->IsAltDown())
2023       Если (ConstructionScene)
2025         Вызывает ConstructionScene->SelectNodeComponents(NewSelectedNode)
2032 Вызывает UpdateViewsFromNode(NewSelectedNode)
2036 Если (DataflowMode)
2038   Вызывает DataflowMode->SetConstructionViewModeForNode(NewSelectedNode)
2039   Вызывает DataflowMode->SetPendingNodeSelectionChanged(false)
2042   Если (bSingleSelectionChanged && SelectedDataflowNodes.Num() == 1)
2045     Вызывает DataflowMode->StartToolForSelectedNode(NewSelectedNode)
2049 Вызывает UpdateGizmos()
```

<a id="sym-131532"></a>

## FDataflowEditorToolkit::OnNodeSelectionChanged::__anon2940e35a1602

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1975 · function

```
FDataflowEditorToolkit::OnNodeSelectionChanged::__anon2940e35a1602(UObject* Obj)
```

Лямбда AST · строки 1975–1975

```
1975 Захват лямбды — []
1975 Возвращает Cast<UEdGraphNode_Comment>(Obj) != nullptr
```

<a id="sym-131533"></a>

## FDataflowEditorToolkit::OnNodeSelectionChanged::__anon2940e35a1702

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1976 · function

```
FDataflowEditorToolkit::OnNodeSelectionChanged::__anon2940e35a1702(UObject* Obj)
```

Лямбда AST · строки 1976–1976

```
1976 Захват лямбды — []
1976 Возвращает Cast<UEdGraphNode_Comment>(Obj)
```

<a id="sym-131534"></a>

## FDataflowEditorToolkit::OnNodeSelectionChanged::__anon2940e35a1802

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 1986 · function

```
FDataflowEditorToolkit::OnNodeSelectionChanged::__anon2940e35a1802(const TSet<TObjectPtr<UDataflowEdNode>>& Nodes, bool bValue)
```

Лямбда AST · строки 1986–1994

```
1985 Захват лямбды — []
1987 Перебор — for (UDataflowEdNode* const Node : Nodes)
1989   Если (Node)
1991     Вызывает Node->SetShouldRenderNode(bValue)
```

<a id="sym-131535"></a>

## FDataflowEditorToolkit::IsGraphDirty

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2052 · function

```
bool FDataflowEditorToolkit::IsGraphDirty() const
```

AST · строки 2052–2085

```
2054 Объявляет — using namespace UE::Dataflow;
2057 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
2059   Объявляет — const FTimestamp LastModifiedTimestamp = EditorContent->GetLastModifiedTimestamp();
2060   Объявляет — const FName TerminalNodeName(EditorContent->GetDataflowTerminal());
2062   Если (UDataflow* DataflowAsset = EditorContent->GetDataflowAsset())
2064     Если (TSharedPtr<FGraph> DataflowGraph = DataflowAsset->GetDataflow())
2066       Если (FGraph::FConstNodeSharedPtr Node = DataflowGraph->FindBaseNode(TerminalNodeName))
2068         Если (const FDataflowTerminalNode* TerminalNode = Node->AsType<FDataflowTerminalNode>())
2070           Если (LastModifiedTimestamp < TerminalNode->GetTimestamp())
2072             Возвращает true
2075         Иначе
2078           Возвращает true
2084 Возвращает false
```

<a id="sym-131536"></a>

## FDataflowEditorToolkit::ResetDataflowSimulation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2087 · function

```
void FDataflowEditorToolkit::ResetDataflowSimulation() const
```

AST · строки 2087–2095

```
2089 Если (SimulationScene)
2091   Объявляет — const bool bSimulationWasEnabled = SimulationScene->IsSimulationEnabled();
2092   Вызывает SimulationScene->RebuildSimulationScene()
2093   Вызывает SimulationScene->SetSimulationEnabled(bSimulationWasEnabled)
```

<a id="sym-131537"></a>

## FDataflowEditorToolkit::ToggleDataflowSimulation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2097 · function

```
void FDataflowEditorToolkit::ToggleDataflowSimulation() const
```

AST · строки 2097–2106

```
2099 Если (HasSimulationManager())
2101   Объявляет — UDataflowSimulationManager* SimulationManager = SimulationScene->GetWorld()->GetSubsystem<UDataflowSimulationManager>();
2103   Объявляет — const bool SimulationFlag = SimulationManager->GetSimulationEnabled();
2104   Вызывает SimulationManager->SetSimulationEnabled(!SimulationFlag)
```

<a id="sym-131538"></a>

## FDataflowEditorToolkit::StartDataflowSimulation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2108 · function

```
void FDataflowEditorToolkit::StartDataflowSimulation() const
```

AST · строки 2108–2116

```
2110 Если (HasSimulationManager())
2112   Объявляет — UDataflowSimulationManager* SimulationManager = SimulationScene->GetWorld()->GetSubsystem<UDataflowSimulationManager>();
2114   Вызывает SimulationManager->SetSimulationEnabled(true)
```

<a id="sym-131539"></a>

## FDataflowEditorToolkit::StepDataflowSimulation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2118 · function

```
void FDataflowEditorToolkit::StepDataflowSimulation() const
```

AST · строки 2118–2127

```
2120 Если (HasSimulationManager())
2122   Объявляет — UDataflowSimulationManager* SimulationManager = SimulationScene->GetWorld()->GetSubsystem<UDataflowSimulationManager>();
2124   Вызывает SimulationManager->SetSimulationEnabled(true)
2125   Вызывает SimulationManager->SetSimulationStepping(true)
```

<a id="sym-131540"></a>

## FDataflowEditorToolkit::PauseDataflowSimulation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2129 · function

```
void FDataflowEditorToolkit::PauseDataflowSimulation() const
```

AST · строки 2129–2137

```
2131 Если (HasSimulationManager())
2133   Объявляет — UDataflowSimulationManager* SimulationManager = SimulationScene->GetWorld()->GetSubsystem<UDataflowSimulationManager>();
2135   Вызывает SimulationManager->SetSimulationEnabled(false)
```

<a id="sym-131541"></a>

## FDataflowEditorToolkit::StopDataflowSimulation

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2139 · function

```
void FDataflowEditorToolkit::StopDataflowSimulation() const
```

AST · строки 2139–2147

```
2141 Если (HasSimulationManager())
2143   Объявляет — UDataflowSimulationManager* SimulationManager = SimulationScene->GetWorld()->GetSubsystem<UDataflowSimulationManager>();
2145   Вызывает SimulationManager->SetSimulationEnabled(false)
```

<a id="sym-131542"></a>

## FDataflowEditorToolkit::IsSimulationEnabled

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2149 · function

```
bool FDataflowEditorToolkit::IsSimulationEnabled() const
```

AST · строки 2149–2157

```
2151 Если (HasSimulationManager())
2153   Объявляет — UDataflowSimulationManager* SimulationManager = SimulationScene->GetWorld()->GetSubsystem<UDataflowSimulationManager>();
2154   Возвращает SimulationManager->GetSimulationEnabled()
2156 Возвращает false
```

<a id="sym-131543"></a>

## FDataflowEditorToolkit::IsSimulationDisabled

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2159 · function

```
bool FDataflowEditorToolkit::IsSimulationDisabled() const
```

AST · строки 2159–2162

```
2161 Возвращает !IsSimulationEnabled()
```

<a id="sym-131544"></a>

## FDataflowEditorToolkit::HasSimulationManager

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2164 · function

```
bool FDataflowEditorToolkit::HasSimulationManager() const
```

AST · строки 2164–2167

```
2166 Возвращает SimulationScene && SimulationScene->GetWorld() && SimulationScene->GetWorld()->GetSubsystem<UDataflowSimulationManager>()
```

<a id="sym-131545"></a>

## FDataflowEditorToolkit::EvaluateGraph

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2169 · function

```
void FDataflowEditorToolkit::EvaluateGraph()
```

AST · строки 2169–2187

```
2171 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
2173   Если (UDataflow* DataflowAsset = EditorContent->GetDataflowAsset())
2175     Если (TSharedPtr<UE::Dataflow::FGraph> DataflowGraph = DataflowAsset->GetDataflow())
2177       Перебор — for (const TSharedPtr<FDataflowNode>& DataflowNode : DataflowGraph->GetFilteredNodes(FDataflowTerminalNode::StaticType()))
2179         Если (const FDataflowTerminalNode* TerminalNode = DataflowNode ? DataflowNode->AsType<FDataflowTerminalNode>() : nullptr)
2181           Вызывает NodesToEvaluateOnTick.Add(TerminalNode->GetGuid())
```

<a id="sym-131546"></a>

## FDataflowEditorToolkit::OnNodeInvalidated

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2189 · function

```
void FDataflowEditorToolkit::OnNodeInvalidated(UDataflow & DataflowAsset,FDataflowNode & Node)
```

AST · строки 2189–2224

```
2191 Если (EvaluationMode == EDataflowEditorEvaluationMode::Automatic)
2193   Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
2195     Если (EditorContent->GetDataflowAsset() == &DataflowAsset)
2198       Если (FDataflowTerminalNode* TerminalNode = Node.AsType<FDataflowTerminalNode>())
2200         Вызывает NodesToEvaluateOnTick.Add(TerminalNode->GetGuid())
2202       Иначе
2205         Объявляет — bool bHasOutputConnection = false;
2206         Вызывает Node.ForEachConnection([&bHasOutputConnection](const FDataflowConnection* Connection) { if (Connection->GetDirection() == UE::Dataflow::FPin::EDirection::OUTPUT) { bHasOutputConnection |= Connection->IsConnected(); } return !bHasOutputConnection; })
2214         Если (!bHasOutputConnection)
2216           Вызывает NodesToEvaluateOnTick.Add(Node.GetGuid())
2223 Вызывает LogMessages->RemoveForNode(Node, Node.GetTimestamp())
```

<a id="sym-131547"></a>

## FDataflowEditorToolkit::OnNodeInvalidated::__anon2940e35a1902

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2207 · function

```
FDataflowEditorToolkit::OnNodeInvalidated::__anon2940e35a1902(const FDataflowConnection* Connection)
```

Лямбда AST · строки 2207–2213

```
2206 Захват лямбды — [&bHasOutputConnection]
2208 Если (Connection->GetDirection() == UE::Dataflow::FPin::EDirection::OUTPUT)
2210   Обновляет bHasOutputConnection операцией |= с Connection->IsConnected()
2212 Возвращает !bHasOutputConnection
```

<a id="sym-131548"></a>

## FDataflowEditorToolkit::OnNodeDeleted

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2226 · function

```
void FDataflowEditorToolkit::OnNodeDeleted(const TSet<UObject * > & NewSelection)
```

AST · строки 2226–2253

```
2228 Объявляет — const TSet<TObjectPtr<UDataflowEdNode>> DeletedNodes = FilterDataflowEdNodesFromSet(NewSelection);
2230 Объявляет — FGraphPanelSelectionSet DeletedNodesSet;
2231 Перебор — for (UDataflowEdNode* Node : DeletedNodes)
2233   Если (SelectedDataflowNodes.Contains(Node))
2235     Вызывает SelectedDataflowNodes.Remove(Node)
2237   Вызывает DeletedNodesSet.Add(Node)
2241 Перебор — for (UDataflowEdNode* Node : DeletedNodes)
2243   Если (TSharedPtr<const FDataflowNode> DataflowNode = Node->GetDataflowNode())
2245     Вызывает LogMessages->RemoveForNode(*DataflowNode)
2249 Если (UDataflowEditorMode* DataflowEdMode = Cast<UDataflowEditorMode>(EditorModeManager->GetActiveScriptableMode(UDataflowEditorMode::EM_DataflowEditorModeId)))
2251   Вызывает DataflowEdMode->OnDataflowNodeDeleted(DeletedNodesSet)
```

<a id="sym-131549"></a>

## FDataflowEditorToolkit::OnConstructionViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2255 · function

```
void FDataflowEditorToolkit::OnConstructionViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

AST · строки 2255–2261

```
2257 Перебор — for(IDataflowViewListener* Listener : ViewListeners)
2259   Вызывает Listener->OnConstructionViewSelectionChanged(SelectedComponents, SelectedElements)
```

<a id="sym-131550"></a>

## FDataflowEditorToolkit::OnSimulationViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2263 · function

```
void FDataflowEditorToolkit::OnSimulationViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

AST · строки 2263–2269

```
2265 Перебор — for(IDataflowViewListener* Listener : ViewListeners)
2267   Вызывает Listener->OnSimulationViewSelectionChanged(SelectedComponents, SelectedElements)
```

<a id="sym-131551"></a>

## FDataflowEditorToolkit::OnNodeBeginEvaluate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2271 · function

```
void FDataflowEditorToolkit::OnNodeBeginEvaluate(const FDataflowNode * Node,const FDataflowOutput * Output)
```

AST · строки 2271–2284

```
2273 Если (bDataflowLogNodeEvaluation)
2275   Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
2277     Вызывает ensure(EditorContent)
2278     Если (TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = EditorContent->GetDataflowContext())
2280       Вызывает DataflowContext->Info(TEXT("Begin Evaluate"), Node, Output)
```

<a id="sym-131552"></a>

## FDataflowEditorToolkit::OnNodeFinishEvaluate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2286 · function

```
void FDataflowEditorToolkit::OnNodeFinishEvaluate(const FDataflowNode * Node,const FDataflowOutput * Output)
```

AST · строки 2286–2299

```
2288 Если (bDataflowLogNodeEvaluation)
2290   Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
2292     Вызывает ensure(EditorContent)
2293     Если (TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = EditorContent->GetDataflowContext())
2295       Вызывает DataflowContext->Info(TEXT("End Evaluate"), Node, Output)
```

<a id="sym-131553"></a>

## FDataflowEditorToolkit::SetDataflowPathFromNodeAndOutput

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2301 · function

```
void FDataflowEditorToolkit::SetDataflowPathFromNodeAndOutput(const FDataflowNode * Node,const FDataflowOutput * Output,FDataflowPath & OutPath) const
```

AST · строки 2301–2323

```
2303 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
2305   Если (const TObjectPtr<UDataflow> DataflowAsset = EditorContent->GetDataflowAsset())
2307     Объявляет — FName GraphName = GetGraphLogName();
2308     Если (Node)
2310       Если (const UDataflowEdNode* EdNode = DataflowAsset->FindEdNodeByDataflowNodeGuid(Node->GetGuid()))
2312         Если (const UDataflowSubGraph* SubGraph = Cast<UDataflowSubGraph>(EdNode->GetGraph()))
2314           Записывает в GraphName значение SubGraph->GetFName()
2318     Вызывает OutPath.SetGraph(GraphName.ToString())
2319     Вызывает OutPath.SetNode(Node ? Node->GetName().ToString() : FString())
2320     Вызывает OutPath.SetOutput(Output ? Output->GetName().ToString() : FString())
```

<a id="sym-131554"></a>

## FDataflowEditorToolkit::LogMessage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2325 · function

```
void FDataflowEditorToolkit::LogMessage(const EMessageSeverity::Type Severity,const FDataflowNode * Node,const FDataflowOutput * Output,const FString & Message) const
```

AST · строки 2325–2329

```
2327 Объявляет — FText TextMessage = FText::FromString(Message);
2328 Вызывает LogMessage(Severity, Node, Output, TextMessage)
```

<a id="sym-131555"></a>

## FDataflowEditorToolkit::LogMessage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2331 · function

```
void FDataflowEditorToolkit::LogMessage(const EMessageSeverity::Type Severity,const FDataflowNode * Node,const FDataflowOutput * Output,const FText & Message) const
```

AST · строки 2331–2339

```
2333 Если (DataflowOutputLog)
2335   Объявляет — FDataflowPath Path;
2336   Вызывает SetDataflowPathFromNodeAndOutput(Node, Output, Path)
2337   Вызывает DataflowOutputLog->AddMessage(Severity, Message, Path)
```

<a id="sym-131556"></a>

## FDataflowEditorToolkit::RefreshLogMessageView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2341 · function

```
void FDataflowEditorToolkit::RefreshLogMessageView()
```

AST · строки 2341–2357

```
2343 Если (DataflowOutputLog)
2345   Вызывает DataflowOutputLog->ClearMessageLog()
2347   Объявляет — UE::Dataflow::FContext::FLogMessage Message;
2348   Объявляет — const int32 NumMessages = LogMessages->Num();
2349   Цикл — for (int32 Index = 0; Index < NumMessages; ++Index)
2351     Вызывает LogMessages->GetMessage(Index, Message)
2352     Объявляет — TSharedPtr<const FDataflowNode> Node = Message.Node.Pin();
2353     Объявляет — const FDataflowOutput* Output = Node ? Node->FindOutput(Message.OutputGuid) : nullptr;
2354     Вызывает LogMessage(Message.Severity, Node.Get(), Output, Message.Text)
```

<a id="sym-131557"></a>

## FDataflowEditorToolkit::OnContextLog

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2359 · function

```
void FDataflowEditorToolkit::OnContextLog(const UE::Dataflow::FContext::FLogMessage & InLogMessage)
```

Передаёт управление LogMessages->Add с аргументами InLogMessage. Сам вызов записан как отдельная инструкция.

AST · строки 2359–2362

```
2361 Вызывает LogMessages->Add(InLogMessage)
```

<a id="sym-131558"></a>

## UE::Dataflow::Private::GetMilliseconds

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2366 · function

```
int32 UE::Dataflow::Private::GetMilliseconds(const FTimespan & InTimespan)
```

AST · строки 2366–2370

```
2368 Объявляет — const int64 Ticks = InTimespan.GetTicks();
2369 Возвращает (int32)((Ticks / ETimespan::TicksPerMillisecond) % 1000)
```

<a id="sym-131559"></a>

## UE::Dataflow::Private::GetElapsedTimeString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2372 · function

```
FString UE::Dataflow::Private::GetElapsedTimeString(const FDateTime & InGraphEvaluationFinished,const FDateTime & InGraphEvaluationBegin)
```

AST · строки 2372–2378

```
2374 Объявляет — const FTimespan ElapsedTimespan = InGraphEvaluationFinished - InGraphEvaluationBegin;
2375 Объявляет — const FString ElapsedTimeString = FString::Printf(TEXT("%02dm %02ds %02dms"), ElapsedTimespan.GetMinutes(), ElapsedTimespan.GetSeconds(), GetMilliseconds(ElapsedTimespan));
2377 Возвращает ElapsedTimeString
```

<a id="sym-131560"></a>

## FDataflowEditorToolkit::OnOutputLogMessageTokenClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2381 · function

```
void FDataflowEditorToolkit::OnOutputLogMessageTokenClicked(const FString TokenString)
```

AST · строки 2381–2428

```
2383 Объявляет — FDataflowPath Path;
2384 Вызывает Path.DecodePath(TokenString)
2385 Объявляет — const FString NodeName = Path.GetNode();
2387 Объявляет — FString Output;
2388 Если (!NodeName.IsEmpty() && Path.PathHasOutput())
2390   Записывает в Output значение Path.GetOutput()
2393 Объявляет — TSharedPtr<SDataflowGraphEditor> ActiveGraphEditor = GraphEditor;
2397 Если (UDataflow* DataflowAsset = GetEditorContent()->GetDataflowAsset())
2399   Объявляет — const FName GraphName(Path.GetGraph());
2400   Если (UDataflowSubGraph* SubGraph = DataflowAsset->FindSubGraphByName(GraphName))
2402     Вызывает OpenSubGraphTab(GraphName)
2403     Записывает в ActiveGraphEditor значение ActiveSubGraphEditorWeakPtr.Pin()
2405   Иначе
2407     Если (GraphEditorTab)
2409       Вызывает GraphEditorTab->DrawAttention()
2414   Вызывает ActiveGraphEditor->ClearSelectionSet()
2417   Если (TSharedPtr<UE::Dataflow::FGraph> DataflowGraph = DataflowAsset->GetDataflow())
2419     Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowGraph->FindBaseNode(FName(*NodeName)))
2421       Если (TObjectPtr<UDataflowEdNode> DataflowUEdNode = DataflowAsset->FindEdNodeByDataflowNodeGuid(DataflowNode->GetGuid()))
2423         Вызывает ActiveGraphEditor->JumpToNode(DataflowUEdNode)
```

<a id="sym-131561"></a>

## FDataflowEditorToolkit::Tick

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2430 · function

```
void FDataflowEditorToolkit::Tick(float DeltaTime)
```

AST · строки 2430–2475

```
2432 Если (const TObjectPtr<UDataflowBaseContent> EditorContent = GetEditorContent())
2434   Если (EditorContent->GetDataflowAsset())
2436     Объявляет — UE::Dataflow::FTimestamp InitTimeStamp = EditorContent->GetLastModifiedTimestamp();
2437     Если (!EditorContent->GetDataflowContext())
2439       Вызывает EditorContent->SetDataflowContext(MakeShared<UE::Dataflow::FEngineContext>(EditorContent->GetDataflowOwner()))
2440       Записывает в InitTimeStamp значение UE::Dataflow::FTimestamp::Invalid
2443     Если (UDataflowEditorUserSettings* Settings = GetMutableDefault<UDataflowEditorUserSettings>())
2445       Если (TSharedPtr<UE::Dataflow::FEngineContext> Context = EditorContent->GetDataflowContext())
2447         Вызывает Context->EnablePerfData(Settings->bShowPerformanceData)
2452     Вызывает DataflowEditor->UpdateTerminalContents(InitTimeStamp)
2455     Объявляет — const TSet<FGuid, DefaultKeyFuncs<FGuid>, TInlineSetAllocator<4>> NodesToEvaluateThisTick(NodesToEvaluateOnTick);
2456     Вызывает NodesToEvaluateOnTick.Reset()
2457     Перебор — for (const FGuid& NodeToEvaluateGuid : NodesToEvaluateThisTick)
2459       Если (UDataflow* DataflowAsset = EditorContent->GetDataflowAsset())
2461         Если (TSharedPtr<UE::Dataflow::FGraph> DataflowGraph = DataflowAsset->GetDataflow())
2463           Если (TSharedPtr<const FDataflowNode> Node = DataflowGraph->FindBaseNode(NodeToEvaluateGuid))
2465             Объявляет — UE::Dataflow::FTimestamp DummyNodeTimeStamp = UE::Dataflow::FTimestamp::Invalid;
2466             Вызывает EvaluateNode(Node.Get(), nullptr, DummyNodeTimeStamp)
2467             Записывает в bViewsNeedRefresh значение true
2474 Вызывает RefreshViewsIfNeeded()
```

<a id="sym-131562"></a>

## FDataflowEditorToolkit::GetStatId

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2477 · function

```
TStatId FDataflowEditorToolkit::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FDataflowEditorToolkit, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 2477–2480

```
2479 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FDataflowEditorToolkit, STATGROUP_Tickables)
```

<a id="sym-131563"></a>

## FDataflowEditorToolkit::EvaluateTerminalNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2482 · function

```
void FDataflowEditorToolkit::EvaluateTerminalNode(const FDataflowTerminalNode & TerminalNode)
```

AST · строки 2482–2493

```
2484 Объявляет — using namespace UE::Dataflow;
2486 Вызывает UE_LOGF(LogChaosDataflow, VeryVerbose, "FDataflowEditorToolkit::EvaluateTerminalNode(): Node [%ls]", *TerminalNode.GetName().ToString())
2488 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
2490   Объявляет — FTimestamp TerminalNodeTimeStamp = FTimestamp::Invalid;
2491   Вызывает EvaluateNode(&TerminalNode, nullptr, TerminalNodeTimeStamp)
```

<a id="sym-131564"></a>

## FDataflowEditorToolkit::EvaluateNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2495 · function

```
void FDataflowEditorToolkit::EvaluateNode(const FDataflowNode * Node,const FDataflowOutput * Output,UE::Dataflow::FTimestamp & InOutTimestamp)
```

AST · строки 2495–2572

```
2497 Вызывает UE_LOGF(LogChaosDataflow, VeryVerbose, "FDataflowEditorToolkit::EvaluateNode(): Node [%ls], Output [%ls]", Node ? *Node->GetName().ToString() : TEXT("nullptr"), Output ? *Output->GetName().ToString() : TEXT("nullptr"))
2499 Если (!Node)
2501   Вызывает UE_LOGF(LogChaosDataflow, VeryVerbose, "FDataflowEditorToolkit::EvaluateNode(): Node is null, skipping evaluation")
2502   Завершает вызов без значения
2506 Если (!Node->IsActive())
2508   Вызывает UE_LOGF(LogChaosDataflow, VeryVerbose, "FDataflowEditorToolkit::EvaluateNode(): Node [%ls] is inactive skipping evaluation", *Node->GetName().ToString())
2509   Завершает вызов без значения
2512 Если (bDataflowEnableGraphEval)
2514   Объявляет — const bool bIsInPIEOrSimulate = GEditor->PlayWorld || GEditor->bIsSimulatingInEditor;
2515   Объявляет — const bool bCanEvaluate = bAllowEvaluationInPIE || !bIsInPIEOrSimulate;
2516   Если (bCanEvaluate)
2518     Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
2520       Объявляет — const FDateTime StartEvaluationTime = FDateTime::Now();
2523       Объявляет — TWeakObjectPtr<UDataflowBaseContent> WeakEditorContent = EditorContent;
2524       Объявляет — TWeakPtr<FDataflowEditorToolkit> WeakToolkit = SharedThis(this);
2525       Объявляет — TWeakPtr<const FDataflowNode> WeakNode = Node->AsWeak();
2526       Объявляет — auto OnEvaluationCompleted = [WeakEditorContent, WeakToolkit, WeakNode, StartEvaluationTime](UE::Dataflow::FContext& Context) { check(IsInGameThread()); const FDateTime EndEvaluationTime = FDateTime::Now(); // refresh views if (TSharedPtr<FDataflowEditorToolkit> ToolKit = WeakToolkit.Pin()) { ToolKit->bViewsNeedRefresh = true; ToolKit->GraphEditor->NotifyGraphChanged(); } if (TSharedPtr<const FDataflowNode> Node = WeakNode.Pin()) { const FText ElapsedTimeText = FText::FromString(UE::Dataflow::Private::GetElapsedTimeString(EndEvaluationTime, StartEvaluationTime)); const FText NodeNameText = FText::FromName(Node->GetName()); const FText MessageText = FText::Format(LOCTEXT("EvalElapsedLog", "Graph evaluation from node [{0}] time : {1}"), NodeNameText, ElapsedTimeText); Context.Info(MessageText, Node.Get()); if (TStrongObjectPtr<UDataflowBaseContent> EditorContent = WeakEditorContent.Pin()) { if (Node->GetName().ToString() == EditorContent->GetDataflowTerminal()) { EditorContent->SetLastModifiedTimestamp(Node->GetTimestamp()); } EditorContent->SetConstructionDirty(true); } } };
2554       Объявляет — bool bUseAsyncEvaluation = false;
2555       Если (UDataflowEditorUserSettings* Settings = GetMutableDefault<UDataflowEditorUserSettings>())
2557         Записывает в bUseAsyncEvaluation значение Settings->bUseAsyncEvaluation
2559       Если (bUseAsyncEvaluation)
2562         Вызывает EditorContent->EvaluateGraph(OnEvaluationCompleted)
2564       Иначе
2567         Вызывает FDataflowEditorCommands::EvaluateNode(*EditorContent->GetDataflowContext().Get(), *Node, Output, EditorContent->GetTerminalAsset(), InOutTimestamp, OnEvaluationCompleted)
```

<a id="sym-131565"></a>

## FDataflowEditorToolkit::EvaluateNode::__anon2940e35a1a02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2527 · function

```
FDataflowEditorToolkit::EvaluateNode::__anon2940e35a1a02(UE::Dataflow::FContext& Context)
```

Лямбда AST · строки 2527–2553

```
2526 Захват лямбды — [WeakEditorContent, WeakToolkit, WeakNode, StartEvaluationTime]
2528 Вызывает check(IsInGameThread())
2530 Объявляет — const FDateTime EndEvaluationTime = FDateTime::Now();
2532 Если (TSharedPtr<FDataflowEditorToolkit> ToolKit = WeakToolkit.Pin())
2534   Записывает в ToolKit->bViewsNeedRefresh значение true
2535   Вызывает ToolKit->GraphEditor->NotifyGraphChanged()
2537 Если (TSharedPtr<const FDataflowNode> Node = WeakNode.Pin())
2539   Объявляет — const FText ElapsedTimeText = FText::FromString(UE::Dataflow::Private::GetElapsedTimeString(EndEvaluationTime, StartEvaluationTime));
2540   Объявляет — const FText NodeNameText = FText::FromName(Node->GetName());
2541   Объявляет — const FText MessageText = FText::Format(LOCTEXT("EvalElapsedLog", "Graph evaluation from node [{0}] time : {1}"), NodeNameText, ElapsedTimeText);
2542   Вызывает Context.Info(MessageText, Node.Get())
2544   Если (TStrongObjectPtr<UDataflowBaseContent> EditorContent = WeakEditorContent.Pin())
2546     Если (Node->GetName().ToString() == EditorContent->GetDataflowTerminal())
2548       Вызывает EditorContent->SetLastModifiedTimestamp(Node->GetTimestamp())
2550     Вызывает EditorContent->SetConstructionDirty(true)
```

<a id="sym-131566"></a>

## FDataflowEditorToolkit::RefreshViewsIfNeeded

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2574 · function

```
void FDataflowEditorToolkit::RefreshViewsIfNeeded(bool bForce)
```

AST · строки 2574–2601

```
2576 Если (ConstructionScene->IsSceneDirty() || SimulationScene->IsSceneDirty())
2578   Записывает в bViewsNeedRefresh значение true
2581 Если (bForce || bViewsNeedRefresh)
2583   Перебор — for (IDataflowViewListener* Listener : ViewListeners)
2585     Вызывает Listener->RefreshView()
2588   Вызывает UpdateDebugDraw()
2589   Вызывает RefreshLogMessageView()
2591   Записывает в bViewsNeedRefresh значение false
2595 Если (ConstructionScene->IsSceneDirty() || SimulationScene->IsSceneDirty())
2597   Вызывает ConstructionScene->ResetDirtyFlag()
2598   Вызывает SimulationScene->ResetDirtyFlag()
```

<a id="sym-131567"></a>

## FDataflowEditorToolkit::UpdateViewsFromNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2603 · function

```
void FDataflowEditorToolkit::UpdateViewsFromNode(UDataflowEdNode * Node)
```

AST · строки 2603–2616

```
2605 Перебор — for (IDataflowViewListener* Listener : ViewListeners)
2607   Вызывает Listener->OnSelectedNodeChanged(Node)
2610 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
2612   Вызывает EditorContent->SetConstructionDirty(true)
2615 Вызывает UpdateDebugDraw()
```

<a id="sym-131568"></a>

## FDataflowEditorToolkit::CreateGraphEditorWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2618 · function

```
TSharedRef<SDataflowGraphEditor> FDataflowEditorToolkit::CreateGraphEditorWidget(UEdGraph * GraphToEdit,TSharedPtr<IStructureDetailsView> InNodeDetailsEditor)
```

AST · строки 2618–2670

```
2620 Вызывает ensure(GraphToEdit)
2621 Объявляет — using namespace UE::Dataflow;
2623 Объявляет — const SDataflowGraphEditor::FGraphEvaluationCallback Evaluate = [this](const FDataflowNode* Node, const FDataflowOutput* Output) { // This method is called when a node is explicily called to be evaluated form the UI // Evaluate may already have happen when the node was invalidated in the graph editor code if the node is part of a branch that // ends with a terminal node and evaluation mode is automatic ( see OnNodeInvalidated ) // So to avoid double evaluation, we only evaluate if the node is not terminal or if we are in manual evaluation mode // todo(dataflow) We should refactor this post 5.6 to make this simpler and less dependent on other method logic const bool bIsTerminalNode = (Node && Node->AsType<FDataflowTerminalNode>()); if (!bIsTerminalNode || EvaluationMode == EDataflowEditorEvaluationMode::Manual) { if (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent()) { FTimestamp NodeTimeStamp = FTimestamp::Invalid; EvaluateNode(Node, Output, NodeTimeStamp); } } };
2642 Вызывает DataflowEditor->UpdateTerminalContents(FTimestamp::Invalid)
2644 Объявляет — SGraphEditor::FGraphEditorEvents InEvents;
2645 Записывает в InEvents.OnVerifyTextCommit значение FOnNodeVerifyTextCommit::CreateSP(this, &FDataflowEditorToolkit::OnNodeVerifyTitleCommit)
2646 Записывает в InEvents.OnTextCommitted значение FOnNodeTextCommitted::CreateSP(this, &FDataflowEditorToolkit::OnNodeTitleCommitted)
2647 Записывает в InEvents.OnNodeDoubleClicked значение FSingleNodeEvent::CreateSP(this, &FDataflowEditorToolkit::OnNodeDoubleClicked)
2650 Объявляет — UDataflow* DataflowAsset = UDataflow::GetDataflowAssetFromEdGraph(GraphToEdit);
2651 Вызывает check(DataflowAsset)
2653 Объявляет — TSharedRef<SDataflowGraphEditor> NewGraphEditor = SNew(SDataflowGraphEditor, DataflowAsset) .GraphToEdit(GraphToEdit) .GraphEvents(InEvents) .DetailsView(InNodeDetailsEditor) .EvaluateGraph(Evaluate) .IsEditable([this]() { return IsEditable(); }) .DataflowEditor(DataflowEditor);
2661 Записывает в OnSelectionChangedMulticastDelegateHandle значение NewGraphEditor->OnSelectionChangedMulticast.AddSP(this, &FDataflowEditorToolkit::OnNodeSelectionChanged)
2662 Записывает в OnNodeDeletedMulticastDelegateHandle значение NewGraphEditor->OnNodeDeletedMulticast.AddSP(this, &FDataflowEditorToolkit::OnNodeDeleted)
2664 Вызывает NewGraphEditor->SetLogMessageStorage(LogMessages)
2666 Вызывает UnregisterContextHandlers()
2667 Вызывает RegisterContextHandlers()
2669 Возвращает NewGraphEditor
```

<a id="sym-131569"></a>

## FDataflowEditorToolkit::CreateGraphEditorWidget::__anon2940e35a1b02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2625 · function

```
FDataflowEditorToolkit::CreateGraphEditorWidget::__anon2940e35a1b02(const FDataflowNode* Node, const FDataflowOutput* Output)
```

Лямбда AST · строки 2625–2640

```
2624 Захват лямбды — [this]
2631 Объявляет — const bool bIsTerminalNode = (Node && Node->AsType<FDataflowTerminalNode>());
2632 Если (!bIsTerminalNode || EvaluationMode == EDataflowEditorEvaluationMode::Manual)
2634   Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
2636     Объявляет — FTimestamp NodeTimeStamp = FTimestamp::Invalid;
2637     Вызывает EvaluateNode(Node, Output, NodeTimeStamp)
```

<a id="sym-131570"></a>

## FDataflowEditorToolkit::CreateGraphEditorWidget::__anon2940e35a1c02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2658 · function

```
FDataflowEditorToolkit::CreateGraphEditorWidget::__anon2940e35a1c02()
```

Лямбда AST · строки 2658–2658

```
2658 Захват лямбды — [this]
2658 Возвращает IsEditable()
```

<a id="sym-131571"></a>

## FDataflowEditorToolkit::CreateNodeDetailsEditorWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2672 · function

```
TSharedPtr<IStructureDetailsView> FDataflowEditorToolkit::CreateNodeDetailsEditorWidget(UObject * ObjectToEdit)
```

AST · строки 2672–2707

```
2674 Вызывает ensure(ObjectToEdit)
2675 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
2677 Объявляет — FDetailsViewArgs DetailsViewArgs;
2679 Записывает в DetailsViewArgs.bAllowSearch значение false
2680 Записывает в DetailsViewArgs.bHideSelectionTip значение true
2681 Записывает в DetailsViewArgs.bLockable значение false
2682 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
2683 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
2684 Записывает в DetailsViewArgs.NotifyHook значение this
2685 Записывает в DetailsViewArgs.bShowOptions значение true
2686 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
2687 Записывает в DetailsViewArgs.bShowScrollBar значение false
2690 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
2692 Записывает в StructureViewArgs.bShowObjects значение true
2693 Записывает в StructureViewArgs.bShowAssets значение true
2694 Записывает в StructureViewArgs.bShowClasses значение true
2695 Записывает в StructureViewArgs.bShowInterfaces значение true
2697 Объявляет — TSharedPtr<IStructureDetailsView> LocalDetailsView = PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, nullptr);
2698 Вызывает LocalDetailsView->GetDetailsView()->SetObject(ObjectToEdit)
2699 Записывает в OnFinishedChangingPropertiesDelegateHandle значение LocalDetailsView->GetOnFinishedChangingPropertiesDelegate().AddSP(this, &FDataflowEditorToolkit::OnPropertyValueChanged)
2701 Вызывает LocalDetailsView->GetDetailsView()->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateRaw(this, &FDataflowEditorToolkit::IsEditable))
2703 Записывает в NodeDetailsExtensionHandler значение MakeShared<UE::Dataflow::FDataflowNodeDetailExtensionHandler>()
2704 Вызывает LocalDetailsView->GetDetailsView()->SetExtensionHandler(NodeDetailsExtensionHandler)
2706 Возвращает LocalDetailsView
```

<a id="sym-131572"></a>

## FDataflowEditorToolkit::CreateAssetDetailsEditorWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2709 · function

```
TSharedPtr<IDetailsView> FDataflowEditorToolkit::CreateAssetDetailsEditorWidget(const TArray<UObject * > & ObjectsToEdit)
```

AST · строки 2709–2731

```
2711 Вызывает ensure(ObjectsToEdit.Num() > 0)
2712 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
2714 Объявляет — FDetailsViewArgs DetailsViewArgs;
2716 Записывает в DetailsViewArgs.bAllowSearch значение true
2717 Записывает в DetailsViewArgs.bLockable значение false
2718 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
2719 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
2720 Записывает в DetailsViewArgs.NotifyHook значение this
2721 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
2724 Объявляет — TSharedPtr<IDetailsView> LocalDetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
2725 Вызывает LocalDetailsView->SetObjects(ObjectsToEdit, true)
2727 Записывает в OnFinishedChangingAssetPropertiesDelegateHandle значение LocalDetailsView->OnFinishedChangingProperties().AddSP(this, &FDataflowEditorToolkit::OnAssetPropertyValueChanged)
2729 Возвращает LocalDetailsView
```

<a id="sym-131573"></a>

## FDataflowEditorToolkit::CreateDataflowMembersWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2733 · function

```
TSharedPtr<SDataflowMembersWidget> FDataflowEditorToolkit::CreateDataflowMembersWidget()
```

AST · строки 2733–2741

```
2735 Объявляет — using namespace UE::Dataflow;
2737 Объявляет — TSharedRef<SDataflowMembersWidget> NewMembersWidget = SNew(SDataflowMembersWidget, SharedThis(this));
2739 Возвращает NewMembersWidget
```

<a id="sym-131574"></a>

## FDataflowEditorToolkit::SpawnTab_AssetDetails

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2743 · function

```
TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_AssetDetails(const FSpawnTabArgs & Args)
```

AST · строки 2743–2752

```
2745 Вызывает check(Args.GetTabId() == DetailsTabID)
2747 Возвращает SNew(SDockTab) .Label(LOCTEXT("DataflowEditor_AssetDetails_TabTitle", "Asset Details")) [ AssetDetailsEditor->AsShared() ]
```

<a id="sym-131575"></a>

## FDataflowEditorToolkit::SpawnTab_SimulationViewport

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2754 · function

```
TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_SimulationViewport(const FSpawnTabArgs & Args)
```

AST · строки 2754–2762

```
2756 Объявляет — TSharedRef<SDockTab> DockableTab = SNew(SDockTab);
2757 Если (SimulationTabContent)
2759   Вызывает SimulationTabContent->Initialize(SimulationViewportDelegate, DockableTab, SimulationViewportTabId.ToString())
2761 Возвращает DockableTab
```

<a id="sym-131576"></a>

## FDataflowEditorToolkit::SpawnTab_PreviewScene

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2764 · function

```
TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_PreviewScene(const FSpawnTabArgs & Args)
```

AST · строки 2764–2773

```
2766 Вызывает check(Args.GetTabId() == PreviewSceneTabId)
2768 Возвращает SNew(SDockTab) .Label(LOCTEXT("DataflowEditor_PreviewScene_TabTitle", "Preview Scene")) [ AdvancedPreviewSettingsWidget->AsShared() ]
```

<a id="sym-131577"></a>

## FDataflowEditorToolkit::SpawnTab_GraphCanvas

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2775 · function

```
TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_GraphCanvas(const FSpawnTabArgs & Args)
```

AST · строки 2775–2788

```
2777 Вызывает check(Args.GetTabId() == GraphCanvasTabId)
2779 Вызывает SAssignNew(GraphEditorTab, SDockTab) .Label(LOCTEXT("DataflowEditor_DataflowGraph_TabTitle", "Dataflow Graph"))
2782 Если (GraphEditor)
2784   Вызывает GraphEditorTab.Get()->SetContent(GraphEditor.ToSharedRef())
2787 Возвращает GraphEditorTab.ToSharedRef()
```

<a id="sym-131578"></a>

## FDataflowEditorToolkit::SpawnTab_SubGraphTab

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2790 · function

```
TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_SubGraphTab(const FSpawnTabArgs & Args)
```

AST · строки 2790–2809

```
2792 Вызывает check(Args.GetTabId() == SubGraphCanvasTabId)
2794 Объявляет — TSharedPtr<SWidget> SubgraphEditor = SNullWidget::NullWidget;
2795 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
2797   Если (UDataflow* DataflowAsset = EditorContent->GetDataflowAsset())
2799     Записывает в SubgraphEditor значение CreateGraphEditorWidget(DataflowAsset, NodeDetailsEditor)
2802 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("DataflowEditor_DataflowSubgraph_TabTitle", "Dataflow Subgraph")) [ SubgraphEditor.ToSharedRef() ];
2808 Возвращает SpawnedTab
```

<a id="sym-131579"></a>

## FDataflowEditorToolkit::SpawnTab_NodeDetails

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2811 · function

```
TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_NodeDetails(const FSpawnTabArgs & Args)
```

AST · строки 2811–2820

```
2813 Вызывает check(Args.GetTabId() == NodeDetailsTabId)
2815 Возвращает SNew(SDockTab) .Label(LOCTEXT("DataflowEditor_NodeDetails_TabTitle", "Node Details")) [ NodeDetailsEditor->GetWidget()->AsShared() ]
```

<a id="sym-131580"></a>

## FDataflowEditorToolkit::SpawnTab_SkeletonView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2822 · function

```
TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_SkeletonView(const FSpawnTabArgs & Args)
```

AST · строки 2822–2851

```
2824 Вызывает check(Args.GetTabId() == SkeletonViewTabId)
2825 Вызывает check(DataflowEditor)
2826 Вызывает check(DataflowEditor->GetEditorContent())
2828 Записывает в SkeletonEditorView значение MakeShared<FDataflowSkeletonView>(DataflowEditor->GetEditorContent())
2829 Вызывает ViewListeners.Add(SkeletonEditorView.Get())
2831 Объявляет — FSkeletonTreeArgs SkeletonTreeArgs;
2832 Записывает в SkeletonTreeArgs.bShowBlendProfiles значение false
2833 Записывает в SkeletonTreeArgs.bShowFilterMenu значение true
2834 Записывает в SkeletonTreeArgs.bShowDebugVisualizationOptions значение false
2835 Записывает в SkeletonTreeArgs.bAllowMeshOperations значение false
2836 Записывает в SkeletonTreeArgs.bAllowSkeletonOperations значение false
2837 Записывает в SkeletonTreeArgs.bHideBonesByDefault значение false
2838 Записывает в SkeletonTreeArgs.OnSelectionChanged значение FOnSkeletonTreeSelectionChanged::CreateSP(SkeletonEditorView.ToSharedRef(), &FDataflowSkeletonView::SkeletonViewSelectionChanged)
2839 Записывает в SkeletonTreeArgs.ContextName значение GetToolkitFName()
2841 Объявляет — TSharedPtr<ISkeletonTree> SkeletonEditor = SkeletonEditorView->CreateEditor(SkeletonTreeArgs);
2842 Объявляет — TSharedRef<SDockTab> DockableTab = SNew(SDockTab) .Label(LOCTEXT("DataflowEditor_SkeletonTree_TabTitle", "Skeleton Tree")) [ SkeletonEditor.ToSharedRef() ];
2848 Вызывает DockableTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FDataflowEditorToolkit::OnTabClosed))
2850 Возвращает DockableTab
```

<a id="sym-131581"></a>

## FDataflowEditorToolkit::SpawnTab_OutlinerView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2853 · function

```
TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_OutlinerView(const FSpawnTabArgs & Args)
```

AST · строки 2853–2874

```
2855 Вызывает check(Args.GetTabId() == OutlinerViewTabId)
2856 Вызывает check(DataflowEditor)
2857 Вызывает check(DataflowEditor->GetEditorContent())
2859 Записывает в DataflowOutlinerView значение MakeShared<FDataflowOutlinerView>(ConstructionScene, SimulationScene, DataflowEditor->GetEditorContent())
2860 Вызывает ViewListeners.Add(DataflowOutlinerView.Get())
2862 Объявляет — TSharedPtr<ISceneOutliner> DataflowOutliner = DataflowOutlinerView->CreateWidget();
2864 Объявляет — TSharedRef<SDockTab> DockableTab = SNew(SDockTab) .Label(LOCTEXT("DataflowEditor_SceneOutliner_TabTitle", "Scene Outliner")) [ DataflowOutliner.ToSharedRef() ];
2871 Вызывает DockableTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FDataflowEditorToolkit::OnTabClosed))
2873 Возвращает DockableTab
```

<a id="sym-131582"></a>

## FDataflowEditorToolkit::SpawnTab_SelectionView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2876 · function

```
TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_SelectionView(const FSpawnTabArgs & Args)
```

AST · строки 2876–2948

```
2879 Вызывает check(DataflowEditor)
2880 Вызывает check(DataflowEditor->GetEditorContent())
2882 Если (Args.GetTabId() == SelectionViewTabId_1)
2884   Записывает в DataflowSelectionView_1 значение MakeShared<FDataflowSelectionView>(DataflowEditor->GetEditorContent())
2885   Если (DataflowSelectionView_1.IsValid())
2887     Вызывает ViewListeners.Add(DataflowSelectionView_1.Get())
2890 Иначе
2890   Если (Args.GetTabId() == SelectionViewTabId_2)
2892     Записывает в DataflowSelectionView_2 значение MakeShared<FDataflowSelectionView>(DataflowEditor->GetEditorContent())
2893     Если (DataflowSelectionView_2.IsValid())
2895       Вызывает ViewListeners.Add(DataflowSelectionView_2.Get())
2898   Иначе
2898     Если (Args.GetTabId() == SelectionViewTabId_3)
2900       Записывает в DataflowSelectionView_3 значение MakeShared<FDataflowSelectionView>(DataflowEditor->GetEditorContent())
2901       Если (DataflowSelectionView_3.IsValid())
2903         Вызывает ViewListeners.Add(DataflowSelectionView_3.Get())
2906     Иначе
2906       Если (Args.GetTabId() == SelectionViewTabId_4)
2908         Записывает в DataflowSelectionView_4 значение MakeShared<FDataflowSelectionView>(DataflowEditor->GetEditorContent())
2909         Если (DataflowSelectionView_4.IsValid())
2911           Вызывает ViewListeners.Add(DataflowSelectionView_4.Get())
2915 Объявляет — TSharedPtr<SSelectionViewWidget> SelectionViewWidget;
2917 Объявляет — TSharedRef<SDockTab> DockableTab = SNew(SDockTab) [ SAssignNew(SelectionViewWidget, SSelectionViewWidget) ];
2922 Если (SelectionViewWidget)
2924   Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
2926     Если (Args.GetTabId() == SelectionViewTabId_1)
2928       Вызывает DataflowSelectionView_1->SetSelectionView(SelectionViewWidget)
2930     Иначе
2930       Если (Args.GetTabId() == SelectionViewTabId_2)
2932         Вызывает DataflowSelectionView_2->SetSelectionView(SelectionViewWidget)
2934       Иначе
2934         Если (Args.GetTabId() == SelectionViewTabId_3)
2936           Вызывает DataflowSelectionView_3->SetSelectionView(SelectionViewWidget)
2938         Иначе
2938           Если (Args.GetTabId() == SelectionViewTabId_4)
2940             Вызывает DataflowSelectionView_4->SetSelectionView(SelectionViewWidget)
2945 Вызывает DockableTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FDataflowEditorToolkit::OnTabClosed))
2947 Возвращает DockableTab
```

<a id="sym-131583"></a>

## FDataflowEditorToolkit::SpawnTab_CollectionSpreadSheet

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 2950 · function

```
TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_CollectionSpreadSheet(const FSpawnTabArgs & Args)
```

AST · строки 2950–3021

```
2952 Вызывает check(DataflowEditor)
2953 Вызывает check(DataflowEditor->GetEditorContent())
2955 Если (Args.GetTabId() == CollectionSpreadSheetTabId_1)
2957   Записывает в DataflowCollectionSpreadSheet_1 значение MakeShared<FDataflowCollectionSpreadSheet>(DataflowEditor->GetEditorContent())
2958   Если (DataflowCollectionSpreadSheet_1.IsValid())
2960     Вызывает ViewListeners.Add(DataflowCollectionSpreadSheet_1.Get())
2963 Иначе
2963   Если (Args.GetTabId() == CollectionSpreadSheetTabId_2)
2965     Записывает в DataflowCollectionSpreadSheet_2 значение MakeShared<FDataflowCollectionSpreadSheet>(DataflowEditor->GetEditorContent())
2966     Если (DataflowCollectionSpreadSheet_2.IsValid())
2968       Вызывает ViewListeners.Add(DataflowCollectionSpreadSheet_2.Get())
2971   Иначе
2971     Если (Args.GetTabId() == CollectionSpreadSheetTabId_3)
2973       Записывает в DataflowCollectionSpreadSheet_3 значение MakeShared<FDataflowCollectionSpreadSheet>(DataflowEditor->GetEditorContent())
2974       Если (DataflowCollectionSpreadSheet_3.IsValid())
2976         Вызывает ViewListeners.Add(DataflowCollectionSpreadSheet_3.Get())
2979     Иначе
2979       Если (Args.GetTabId() == CollectionSpreadSheetTabId_4)
2981         Записывает в DataflowCollectionSpreadSheet_4 значение MakeShared<FDataflowCollectionSpreadSheet>(DataflowEditor->GetEditorContent())
2982         Если (DataflowCollectionSpreadSheet_4.IsValid())
2984           Вызывает ViewListeners.Add(DataflowCollectionSpreadSheet_4.Get())
2988 Объявляет — TSharedPtr<SCollectionSpreadSheetWidget> CollectionSpreadSheetWidget;
2990 Объявляет — TSharedRef<SDockTab> DockableTab = SNew(SDockTab) [ SAssignNew(CollectionSpreadSheetWidget, SCollectionSpreadSheetWidget) ];
2995 Если (CollectionSpreadSheetWidget)
2997   Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
2999     Если (Args.GetTabId() == CollectionSpreadSheetTabId_1)
3001       Вызывает DataflowCollectionSpreadSheet_1->SetCollectionSpreadSheet(CollectionSpreadSheetWidget)
3003     Иначе
3003       Если (Args.GetTabId() == CollectionSpreadSheetTabId_2)
3005         Вызывает DataflowCollectionSpreadSheet_2->SetCollectionSpreadSheet(CollectionSpreadSheetWidget)
3007       Иначе
3007         Если (Args.GetTabId() == CollectionSpreadSheetTabId_3)
3009           Вызывает DataflowCollectionSpreadSheet_3->SetCollectionSpreadSheet(CollectionSpreadSheetWidget)
3011         Иначе
3011           Если (Args.GetTabId() == CollectionSpreadSheetTabId_4)
3013             Вызывает DataflowCollectionSpreadSheet_4->SetCollectionSpreadSheet(CollectionSpreadSheetWidget)
3018 Вызывает DockableTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FDataflowEditorToolkit::OnTabClosed))
3020 Возвращает DockableTab
```

<a id="sym-131584"></a>

## FDataflowEditorToolkit::CreateSimulationVisualizationWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3023 · function

```
TSharedPtr<SWidget> FDataflowEditorToolkit::CreateSimulationVisualizationWidget()
```

AST · строки 3023–3033

```
3025 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
3027 Объявляет — using namespace UE::Dataflow;
3028 Перебор — for (const TPair<FName, TUniquePtr<IDataflowSimulationVisualization>>& Visualization : FDataflowSimulationVisualizationRegistry::GetInstance().GetVisualizations())
3030   Вызывает Visualization.Value->ExtendSimulationVisualizationMenu(SimulationViewportClient, MenuBuilder)
3032 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-131585"></a>

## FDataflowEditorToolkit::SpawnTab_SimulationTimeline

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3035 · function

```
TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_SimulationTimeline(const FSpawnTabArgs & Args)
```

AST · строки 3035–3045

```
3037 Объявляет — TSharedRef<SDockTab> SimulationTimelineTab = SNew(SDockTab) .Label(LOCTEXT("DataflowEditor_SimulationTimeline_TabTitle", "Simulation Timeline"));
3040 Записывает в SimulationBinding значение MakeShared<FDataflowSimulationBinding>(SimulationScene)
3041 Записывает в SimulationTimelineWidget значение SNew(SDataflowSimulationTimeline, SimulationBinding.ToSharedRef())
3042 Вызывает SimulationTimelineTab->SetContent(SimulationTimelineWidget.ToSharedRef())
3044 Возвращает SimulationTimelineTab
```

<a id="sym-131586"></a>

## FDataflowEditorToolkit::SpawnTab_SimulationVisualization

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3047 · function

```
TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_SimulationVisualization(const FSpawnTabArgs & Args)
```

AST · строки 3047–3063

```
3049 Объявляет — TSharedRef<SDockTab> SimulationVisualizationTab = SNew(SDockTab) .Label(LOCTEXT("DataflowEditor_SimulationVisualisation_TabTitle", "Simulation Visualization"));
3052 Записывает в SimulationVisualizationWidget значение CreateSimulationVisualizationWidget()
3053 Вызывает SimulationVisualizationTab->SetContent(SimulationVisualizationWidget.ToSharedRef())
3056 Записывает в OnSimulationSceneChangedDelegateHandle значение SimulationScene->GetPreviewSceneDescription()->DataflowSimulationSceneDescriptionChanged.AddLambda([this, SimulationVisualizationTab]() { SimulationVisualizationWidget = CreateSimulationVisualizationWidget(); SimulationVisualizationTab->SetContent(SimulationVisualizationWidget.ToSharedRef()); })
3062 Возвращает SimulationVisualizationTab
```

<a id="sym-131587"></a>

## FDataflowEditorToolkit::SpawnTab_SimulationVisualization::__anon2940e35a1d02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3057 · function

```
FDataflowEditorToolkit::SpawnTab_SimulationVisualization::__anon2940e35a1d02()
```

Лямбда AST · строки 3057–3060

```
3056 Захват лямбды — [this, SimulationVisualizationTab]
3058 Записывает в SimulationVisualizationWidget значение CreateSimulationVisualizationWidget()
3059 Вызывает SimulationVisualizationTab->SetContent(SimulationVisualizationWidget.ToSharedRef())
```

<a id="sym-131588"></a>

## FDataflowEditorToolkit::SpawnTab_MembersWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3066 · function

```
TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_MembersWidget(const FSpawnTabArgs & Args)
```

AST · строки 3066–3075

```
3068 Объявляет — TSharedRef<SDockTab> DataflowMembersTab = SNew(SDockTab) .Label(LOCTEXT("DataflowEditor_DataflowMembers_TabTitle", "Dataflow Members"));
3071 Записывает в MembersWidget значение CreateDataflowMembersWidget()
3072 Вызывает DataflowMembersTab->SetContent(MembersWidget.ToSharedRef())
3074 Возвращает DataflowMembersTab
```

<a id="sym-131589"></a>

## FDataflowEditorToolkit::SpawnTab_OutputLog

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3077 · function

```
TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_OutputLog(const FSpawnTabArgs & Args)
```

AST · строки 3077–3104

```
3079 Вызывает check(DataflowEditor)
3080 Вызывает check(DataflowEditor->GetEditorContent())
3082 Если (Args.GetTabId() == OutputLogTabId)
3084   Записывает в DataflowOutputLog значение MakeShared<FDataflowOutputLog>(DataflowEditor->GetEditorContent())
3087 Объявляет — using namespace UE::Dataflow;
3089 Объявляет — TSharedRef<SDockTab> DockableTab = SNew(SDockTab) [ DataflowOutputLog->GetOutputLogWidget().ToSharedRef() ];
3094 Если (DataflowOutputLog->GetOutputLogWidget())
3096   Записывает в OnOutputLogMessageTokenClickedDelegateHandle значение DataflowOutputLog->GetOnOutputLogMessageTokenClickedDelegate().AddRaw(this, &FDataflowEditorToolkit::OnOutputLogMessageTokenClicked)
3099 Вызывает DockableTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FDataflowEditorToolkit::OnTabClosed))
3101 Записывает в WeakOutputLogDockTab значение DockableTab
3103 Возвращает DockableTab
```

<a id="sym-131590"></a>

## FDataflowEditorToolkit::RegisterTabSpawners

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3106 · function

```
void FDataflowEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 3106–3229

```
3108 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
3110 Записывает в EditorMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_DataflowEditor", "Dataflow Editor"))
3111 Объявляет — const TSharedRef<FWorkspaceItem> SelectionViewWorkspaceMenuCategoryRef = EditorMenuCategory->AddGroup(LOCTEXT("WorkspaceMenu_SelectionView", "Selection View"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"));
3112 Объявляет — const TSharedRef<FWorkspaceItem> CollectionSpreadSheetWorkspaceMenuCategoryRef = EditorMenuCategory->AddGroup(LOCTEXT("WorkspaceMenu_CollectionSpreadSheet", "Collection SpreadSheet"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"));
3114 Вызывает InTabManager->RegisterTabSpawner(ViewportTabID, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_Viewport)) .SetDisplayName(LOCTEXT("ConstructionViewportTab", "Construction Viewport")) .SetGroup(EditorMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
3119 Вызывает InTabManager->RegisterTabSpawner(SimulationViewportTabId, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_SimulationViewport)) .SetDisplayName(LOCTEXT("SimulationViewportTab", "Simulation Viewport")) .SetGroup(EditorMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
3124 Вызывает InTabManager->RegisterTabSpawner(DetailsTabID, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_AssetDetails)) .SetDisplayName(LOCTEXT("AssetDetailsTab", "Asset Details")) .SetGroup(EditorMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
3129 Вызывает InTabManager->RegisterTabSpawner(PreviewSceneTabId, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_PreviewScene)) .SetDisplayName(LOCTEXT("PreviewSceneTab", "Preview Scene")) .SetGroup(EditorMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
3134 Вызывает InTabManager->RegisterTabSpawner(GraphCanvasTabId, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_GraphCanvas)) .SetDisplayName(LOCTEXT("DataflowGraphTab", "Dataflow Graph")) .SetGroup(EditorMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x"))
3139 Вызывает InTabManager->RegisterTabSpawner(SubGraphCanvasTabId, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_SubGraphTab)) .SetDisplayName(LOCTEXT("DataflowSubgraphTab", "Dataflow Subgraph")) .SetGroup(EditorMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x")) .SetMenuType(ETabSpawnerMenuType::Hidden)
3145 Вызывает InTabManager->RegisterTabSpawner(NodeDetailsTabId, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_NodeDetails)) .SetDisplayName(LOCTEXT("NodeDetailsTab", "Node Details")) .SetGroup(EditorMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
3150 Если (bDataflowEnableSkeletonView)
3152   Вызывает InTabManager->RegisterTabSpawner(SkeletonViewTabId, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_SkeletonView)) .SetDisplayName(LOCTEXT("SkeletonTreeTab", "Skeleton Tree")) .SetGroup(EditorMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"))
3158 Вызывает InTabManager->RegisterTabSpawner(OutlinerViewTabId, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_OutlinerView)) .SetDisplayName(LOCTEXT("SceneOutlinerTab", "Scene Outliner")) .SetGroup(EditorMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"))
3163 Вызывает InTabManager->RegisterTabSpawner(SelectionViewTabId_1, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_SelectionView)) .SetDisplayName(LOCTEXT("SelectionViewTab1", "Selection View 1")) .SetGroup(SelectionViewWorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"))
3168 Вызывает InTabManager->RegisterTabSpawner(SelectionViewTabId_2, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_SelectionView)) .SetDisplayName(LOCTEXT("SelectionViewTab2", "Selection View 2")) .SetGroup(SelectionViewWorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"))
3173 Вызывает InTabManager->RegisterTabSpawner(SelectionViewTabId_3, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_SelectionView)) .SetDisplayName(LOCTEXT("SelectionViewTab3", "Selection View 3")) .SetGroup(SelectionViewWorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"))
3178 Вызывает InTabManager->RegisterTabSpawner(SelectionViewTabId_4, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_SelectionView)) .SetDisplayName(LOCTEXT("SelectionViewTab4", "Selection View 4")) .SetGroup(SelectionViewWorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"))
3183 Вызывает InTabManager->RegisterTabSpawner(CollectionSpreadSheetTabId_1, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_CollectionSpreadSheet)) .SetDisplayName(LOCTEXT("CollectionSpreadSheetTab1", "Collection SpreadSheet 1")) .SetGroup(CollectionSpreadSheetWorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"))
3188 Вызывает InTabManager->RegisterTabSpawner(CollectionSpreadSheetTabId_2, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_CollectionSpreadSheet)) .SetDisplayName(LOCTEXT("CollectionSpreadSheetTab2", "Collection SpreadSheet 2")) .SetGroup(CollectionSpreadSheetWorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"))
3193 Вызывает InTabManager->RegisterTabSpawner(CollectionSpreadSheetTabId_3, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_CollectionSpreadSheet)) .SetDisplayName(LOCTEXT("CollectionSpreadSheetTab3", "Collection SpreadSheet 3")) .SetGroup(CollectionSpreadSheetWorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"))
3198 Вызывает InTabManager->RegisterTabSpawner(CollectionSpreadSheetTabId_4, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_CollectionSpreadSheet)) .SetDisplayName(LOCTEXT("CollectionSpreadSheetTab4", "Collection SpreadSheet 4")) .SetGroup(CollectionSpreadSheetWorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"))
3203 Вызывает InTabManager->RegisterTabSpawner(SimulationTimelineTabId, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_SimulationTimeline)) .SetDisplayName(LOCTEXT("SimulationTimelineTab", "Simulation Timeline")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"))
3208 Вызывает InTabManager->RegisterTabSpawner(MembersWidgetTabId, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_MembersWidget)) .SetDisplayName(LOCTEXT("DataflowMembersTab", "Dataflow Members")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner"))
3214 Записывает в DocumentManager значение MakeShareable(new FDocumentTracker(SubGraphCanvasTabId))
3215 Вызывает DocumentManager->Initialize(SharedThis(this))
3216 Вызывает DocumentManager->SetTabManager(InTabManager)
3218 Объявляет — TSharedPtr<FDataflowEditorSubGraphTabSummoner> SubGraphTabSummoner = MakeShareable( new FDataflowEditorSubGraphTabSummoner( SharedThis(this), FDataflowEditorSubGraphTabSummoner::FOnCreateGraphEditorWidget::CreateSP(this, &FDataflowEditorToolkit::CreateSubGraphEditorWidget) ));
3223 Вызывает DocumentManager->RegisterDocumentFactory(SubGraphTabSummoner)
3225 Вызывает InTabManager->RegisterTabSpawner(OutputLogTabId, FOnSpawnTab::CreateSP(this, &FDataflowEditorToolkit::SpawnTab_OutputLog)) .SetDisplayName(LOCTEXT("OutputLogTab", "Output Log")) .SetGroup(EditorMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Log.TabIcon"))
```

<a id="sym-131591"></a>

## FDataflowEditorToolkit::UnregisterTabSpawners

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3231 · function

```
void FDataflowEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 3231–3255

```
3233 Вызывает FBaseAssetToolkit::UnregisterTabSpawners(InTabManager)
3235 Вызывает InTabManager->UnregisterTabSpawner(ViewportTabID)
3236 Вызывает InTabManager->UnregisterTabSpawner(SimulationViewportTabId)
3237 Вызывает InTabManager->UnregisterTabSpawner(DetailsTabID)
3238 Вызывает InTabManager->UnregisterTabSpawner(PreviewSceneTabId)
3239 Вызывает InTabManager->UnregisterTabSpawner(GraphCanvasTabId)
3240 Вызывает InTabManager->UnregisterTabSpawner(SubGraphCanvasTabId)
3241 Вызывает InTabManager->UnregisterTabSpawner(NodeDetailsTabId)
3242 Вызывает InTabManager->UnregisterTabSpawner(SkeletonViewTabId)
3243 Вызывает InTabManager->UnregisterTabSpawner(OutlinerViewTabId)
3244 Вызывает InTabManager->UnregisterTabSpawner(SelectionViewTabId_1)
3245 Вызывает InTabManager->UnregisterTabSpawner(SelectionViewTabId_2)
3246 Вызывает InTabManager->UnregisterTabSpawner(SelectionViewTabId_3)
3247 Вызывает InTabManager->UnregisterTabSpawner(SelectionViewTabId_4)
3248 Вызывает InTabManager->UnregisterTabSpawner(CollectionSpreadSheetTabId_1)
3249 Вызывает InTabManager->UnregisterTabSpawner(CollectionSpreadSheetTabId_2)
3250 Вызывает InTabManager->UnregisterTabSpawner(CollectionSpreadSheetTabId_3)
3251 Вызывает InTabManager->UnregisterTabSpawner(CollectionSpreadSheetTabId_4)
3252 Вызывает InTabManager->UnregisterTabSpawner(SimulationTimelineTabId)
3253 Вызывает InTabManager->UnregisterTabSpawner(MembersWidgetTabId)
3254 Вызывает InTabManager->UnregisterTabSpawner(OutputLogTabId)
```

<a id="sym-131592"></a>

## FDataflowEditorToolkit::OnTabClosed

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3257 · function

```
void FDataflowEditorToolkit::OnTabClosed(TSharedRef<SDockTab> Tab)
```

AST · строки 3257–3299

```
3259 Если (Tab->GetTabLabel().EqualTo(FText::FromString("Selection View 1")))
3261   Вызывает ViewListeners.Remove(DataflowSelectionView_1.Get())
3263 Иначе
3263   Если (Tab->GetTabLabel().EqualTo(FText::FromString("Selection View 2")))
3265     Вызывает ViewListeners.Remove(DataflowSelectionView_2.Get())
3267   Иначе
3267     Если (Tab->GetTabLabel().EqualTo(FText::FromString("Selection View 3")))
3269       Вызывает ViewListeners.Remove(DataflowSelectionView_3.Get())
3271     Иначе
3271       Если (Tab->GetTabLabel().EqualTo(FText::FromString("Selection View 4")))
3273         Вызывает ViewListeners.Remove(DataflowSelectionView_4.Get())
3275       Иначе
3275         Если (Tab->GetTabLabel().EqualTo(FText::FromString("Collection SpreadSheet 1")))
3277           Вызывает ViewListeners.Remove(DataflowCollectionSpreadSheet_1.Get())
3279         Иначе
3279           Если (Tab->GetTabLabel().EqualTo(FText::FromString("Collection SpreadSheet 2")))
3281             Вызывает ViewListeners.Remove(DataflowCollectionSpreadSheet_2.Get())
3283           Иначе
3283             Если (Tab->GetTabLabel().EqualTo(FText::FromString("Collection SpreadSheet 3")))
3285               Вызывает ViewListeners.Remove(DataflowCollectionSpreadSheet_3.Get())
3287             Иначе
3287               Если (Tab->GetTabLabel().EqualTo(FText::FromString("Collection SpreadSheet 4")))
3289                 Вызывает ViewListeners.Remove(DataflowCollectionSpreadSheet_4.Get())
3291               Иначе
3291                 Если (Tab->GetTabLabel().EqualTo(FText::FromString("Skeleton Tree")))
3293                   Вызывает ViewListeners.Remove(SkeletonEditorView.Get())
3295                 Иначе
3295                   Если (Tab->GetTabLabel().EqualTo(FText::FromString("Scene Outliner")))
3297                     Вызывает ViewListeners.Remove(DataflowOutlinerView.Get())
```

<a id="sym-131593"></a>

## FDataflowEditorToolkit::SetSubGraphTabActiveState

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3301 · function

```
void FDataflowEditorToolkit::SetSubGraphTabActiveState(TSharedPtr<SDataflowGraphEditor> SubGraphEditor,bool bActive)
```

AST · строки 3301–3315

```
3303 Если (bActive)
3305   Записывает в ActiveSubGraphEditorWeakPtr значение SubGraphEditor
3307 Иначе
3310   Если (ActiveSubGraphEditorWeakPtr == SubGraphEditor)
3312     Вызывает ActiveSubGraphEditorWeakPtr.Reset()
```

<a id="sym-131594"></a>

## FDataflowEditorToolkit::GetSubGraph

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3317 · function

```
UDataflowSubGraph * FDataflowEditorToolkit::GetSubGraph(FName SubGraphName) const
```

AST · строки 3317–3328

```
3319 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
3321   Вызывает ensure(EditorContent)
3322   Если (UDataflow* DataflowAsset = EditorContent->GetDataflowAsset())
3324     Возвращает DataflowAsset->FindSubGraphByName(SubGraphName)
3327 Возвращает nullptr
```

<a id="sym-131595"></a>

## FDataflowEditorToolkit::GetSubGraph

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3330 · function

```
UDataflowSubGraph * FDataflowEditorToolkit::GetSubGraph(const FGuid & SubGraphGuid) const
```

AST · строки 3330–3341

```
3332 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
3334   Вызывает ensure(EditorContent)
3335   Если (UDataflow* DataflowAsset = EditorContent->GetDataflowAsset())
3337     Возвращает DataflowAsset->FindSubGraphByGuid(SubGraphGuid)
3340 Возвращает nullptr
```

<a id="sym-131596"></a>

## FDataflowEditorToolkit::OpenSubGraphTab

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3343 · function

```
void FDataflowEditorToolkit::OpenSubGraphTab(FName SubGraphName)
```

AST · строки 3343–3346

```
3345 Вызывает OpenSubGraphTab(GetSubGraph(SubGraphName))
```

<a id="sym-131597"></a>

## FDataflowEditorToolkit::OpenSubGraphTab

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3348 · function

```
void FDataflowEditorToolkit::OpenSubGraphTab(const UDataflowSubGraph * SubGraph)
```

AST · строки 3348–3355

```
3350 Если (SubGraph)
3352   Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(SubGraph);
3353   Вызывает DocumentManager->OpenDocument(Payload, FDocumentTracker::EOpenDocumentCause::OpenNewDocument)
```

<a id="sym-131598"></a>

## FDataflowEditorToolkit::CloseSubGraphTab

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3357 · function

```
void FDataflowEditorToolkit::CloseSubGraphTab(const UDataflowSubGraph * SubGraph)
```

AST · строки 3357–3364

```
3359 Если (SubGraph)
3361   Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(SubGraph);
3362   Вызывает DocumentManager->CloseTab(Payload)
```

<a id="sym-131599"></a>

## FDataflowEditorToolkit::ReOpenSubGraphTab

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3366 · function

```
void FDataflowEditorToolkit::ReOpenSubGraphTab(const UDataflowSubGraph * SubGraph)
```

AST · строки 3366–3370

```
3368 Вызывает CloseSubGraphTab(SubGraph)
3369 Вызывает OpenSubGraphTab(SubGraph)
```

<a id="sym-131600"></a>

## FDataflowEditorToolkit::CreateSubGraphEditorWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3372 · function

```
TSharedRef<SGraphEditor> FDataflowEditorToolkit::CreateSubGraphEditorWidget(TSharedRef<FTabInfo> InTabInfo,UDataflowSubGraph * InGraph)
```

AST · строки 3372–3379

```
3374 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
3376   Возвращает CreateGraphEditorWidget(InGraph, NodeDetailsEditor)
3378 Возвращает SNew(SGraphEditor)
```

<a id="sym-131601"></a>

## FDataflowEditorToolkit::FindAllVariableNodeInGraph

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3381 · function

```
void FDataflowEditorToolkit::FindAllVariableNodeInGraph(UEdGraph * EdGraph,FName VariableName,TArray<UDataflowEdNode * > & OutEdNodes)
```

AST · строки 3381–3399

```
3383 Перебор — for (UEdGraphNode* EdNode : EdGraph->Nodes)
3385   Если (UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(EdNode))
3387     Если (TSharedPtr<FDataflowNode> DataflowNode = DataflowEdNode->GetDataflowNode())
3389       Если (FGetDataflowVariableNode* VariableNode = DataflowNode->AsType<FGetDataflowVariableNode>())
3391         Если (VariableNode->GetVariableName() == VariableName)
3393           Вызывает OutEdNodes.Add(DataflowEdNode)
```

<a id="sym-131602"></a>

## FDataflowEditorToolkit::FocusOnNextVariableNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3401 · function

```
FGuid FDataflowEditorToolkit::FocusOnNextVariableNode(FName VariableName,const FGuid & LastTimeNodeGuid)
```

AST · строки 3401–3458

```
3403 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
3405   Если (UDataflow* DataflowAsset = EditorContent->GetDataflowAsset())
3408     Объявляет — TArray<UDataflowEdNode*> EdNodes;
3409     Вызывает FindAllVariableNodeInGraph(DataflowAsset, VariableName, EdNodes)
3410     Перебор — for (TObjectPtr<UDataflowSubGraph> SubGraphs : DataflowAsset->GetSubGraphs())
3412       Вызывает FindAllVariableNodeInGraph(SubGraphs, VariableName, EdNodes)
3415     Объявляет — const int32 LastTimeIndex = EdNodes.IndexOfByPredicate( [&LastTimeNodeGuid](const UDataflowEdNode* EdNode) { return (EdNode && EdNode->GetDataflowNodeGuid() == LastTimeNodeGuid); });
3421     Объявляет — int32 IndexToUse = 0;
3422     Если (LastTimeIndex != INDEX_NONE && EdNodes.Num() > 0)
3424       Записывает в IndexToUse значение (LastTimeIndex + 1) % EdNodes.Num()
3427     Если (EdNodes.IsValidIndex(IndexToUse))
3429       Если (UDataflowEdNode* NextVariableNode = EdNodes[IndexToUse])
3431         Объявляет — TSharedPtr<SDataflowGraphEditor> ActiveEditor = GraphEditor;
3432         Если (UDataflowSubGraph* SubGraph = Cast<UDataflowSubGraph>(NextVariableNode->GetGraph()))
3434           Вызывает OpenSubGraphTab(SubGraph)
3435           Записывает в ActiveEditor значение ActiveSubGraphEditorWeakPtr.Pin()
3437         Иначе
3439           Если (GraphEditorTab)
3441             Вызывает GraphEditorTab->DrawAttention()
3444         Если (ActiveEditor)
3447           Вызывает ActiveEditor->ClearSelectionSet()
3450           Вызывает ActiveEditor->JumpToNode(NextVariableNode)
3452         Возвращает NextVariableNode->GetDataflowNodeGuid()
3457 Возвращает FGuid()
```

<a id="sym-131603"></a>

## FDataflowEditorToolkit::FocusOnNextVariableNode::__anon2940e35a1e02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3417 · function

```
FDataflowEditorToolkit::FocusOnNextVariableNode::__anon2940e35a1e02(const UDataflowEdNode* EdNode)
```

Лямбда AST · строки 3417–3419

```
3416 Захват лямбды — [&LastTimeNodeGuid]
3418 Возвращает (EdNode && EdNode->GetDataflowNodeGuid() == LastTimeNodeGuid)
```

<a id="sym-131604"></a>

## FDataflowEditorToolkit::GetToolkitFName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3460 · function

```
FName FDataflowEditorToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "DataflowEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3460–3463

```
3462 Возвращает FName("DataflowEditor")
```

<a id="sym-131605"></a>

## FDataflowEditorToolkit::GetToolkitName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3465 · function

```
FText FDataflowEditorToolkit::GetToolkitName() const
```

AST · строки 3465–3488

```
3467 Если (const TObjectPtr<UDataflowBaseContent>& EditorContent = GetEditorContent())
3469   Если (EditorContent->GetDataflowOwner())
3474     Объявляет — const UAssetUserData* AsUserData = Cast<UAssetUserData>(EditorContent->GetDataflowOwner());
3476     Если (!AsUserData || !EditorContent->GetDataflowAsset())
3478       Возвращает GetLabelForObject(EditorContent->GetDataflowOwner())
3482   Если (EditorContent->GetDataflowAsset())
3484     Возвращает GetLabelForObject(EditorContent->GetDataflowAsset())
3487 Возвращает LOCTEXT("ToolkitName", "Empty Dataflow Editor")
```

<a id="sym-131606"></a>

## FDataflowEditorToolkit::GetBaseToolkitName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3490 · function

```
FText FDataflowEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Dataflow Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3490–3493

```
3492 Возвращает LOCTEXT("AppLabel", "Dataflow Editor")
```

<a id="sym-131607"></a>

## FDataflowEditorToolkit::GetToolkitToolTipText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3495 · function

```
FText FDataflowEditorToolkit::GetToolkitToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "ToolkitToolTipText", "Dataflow Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3495–3498

```
3497 Возвращает LOCTEXT("ToolkitToolTipText", "Dataflow Editor")
```

<a id="sym-131608"></a>

## FDataflowEditorToolkit::GetWorldCentricTabPrefix

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3500 · function

```
FString FDataflowEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 3500–3503

```
3502 Возвращает LOCTEXT("WorldCentricTabPrefix", "Dataflow").ToString()
```

<a id="sym-131609"></a>

## FDataflowEditorToolkit::GetWorldCentricTabColorScale

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3505 · function

```
FLinearColor FDataflowEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3505–3508

```
3507 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-131610"></a>

## FDataflowEditorToolkit::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3510 · function

```
void FDataflowEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 3510–3523

```
3512 Вызывает Collector.AddReferencedObjects(SelectedDataflowNodes)
3513 Вызывает Collector.AddReferencedObject(PropertyGizmoManager)
3515 Если (ConstructionScene)
3517   Вызывает Collector.AddReferencedObject(ConstructionScene->ModifyDebugDrawComponent())
3519 Если (SimulationScene)
3521   Вызывает Collector.AddReferencedObject(SimulationScene->ModifyDebugDrawComponent())
```

<a id="sym-131611"></a>

## FDataflowEditorToolkit::GetDebugDrawOverlayString

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3525 · function

```
const FString & FDataflowEditorToolkit::GetDebugDrawOverlayString() const
```

Границы Ctags · строки 3525–3528

```
3527 Возвращает DebugDrawOverlayString
```

<a id="sym-131612"></a>

## FDataflowEditorToolkit::DrawPropertyGizmoLabels

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3530 · function

```
void FDataflowEditorToolkit::DrawPropertyGizmoLabels(FCanvas * Canvas,const FSceneView * SceneView) const
```

AST · строки 3530–3536

```
3532 Если (PropertyGizmoManager)
3534   Вызывает PropertyGizmoManager->DrawPropertyLabels(Canvas, SceneView)
```

<a id="sym-131613"></a>

## FDataflowEditorToolkit::OnConstructionViewModeChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3538 · function

```
void FDataflowEditorToolkit::OnConstructionViewModeChanged(const UE::Dataflow::IDataflowConstructionViewMode * NewConstructionViewMode)
```

Передаёт управление UpdateGizmos без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3538–3541

```
3540 Вызывает UpdateGizmos()
```

<a id="sym-131614"></a>

## FDataflowEditorToolkit::UpdateGizmos

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorToolkit.cpp, строка 3543 · function

```
void FDataflowEditorToolkit::UpdateGizmos()
```

AST · строки 3543–3567

```
3546 Если (PropertyGizmoManager)
3548   Объявляет — bool bCanDisplayGizmo = false;
3549   Если (UDataflowEditorMode* const DataflowMode = Cast<UDataflowEditorMode>(EditorModeManager->GetActiveScriptableMode(UDataflowEditorMode::EM_DataflowEditorModeId)))
3551     Если (const UE::Dataflow::IDataflowConstructionViewMode* const ConstructionViewMode = DataflowMode->GetConstructionViewMode())
3553       Записывает в bCanDisplayGizmo значение ConstructionViewMode->CanDisplayGizmo()
3556     Объявляет — UInteractiveToolManager* ToolManager = DataflowMode->GetInteractiveToolsContext()->ToolManager;
3557     Вызывает PropertyGizmoManager->Teardown(ToolManager)
3558     Если (bCanDisplayGizmo)
3560       Если (SelectedDataflowNodes.Num() == 1)
3562         Вызывает PropertyGizmoManager->Setup(ToolManager, *SelectedDataflowNodes.begin())
```

<a id="sym-131615"></a>

## UE::Dataflow::Private::HasSkeletalMesh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.cpp, строка 32 · function

```
bool UE::Dataflow::Private::HasSkeletalMesh(UObject * InObject)
```

AST · строки 32–40

```
34 Если (UClass* Class = InObject->GetClass())
36   Возвращает Class->FindPropertyByName(FName("SkeletalMesh")) && Class->FindPropertyByName(FName("Skeleton"))
39 Возвращает false
```

<a id="sym-131616"></a>

## UE::Dataflow::Private::HasDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.cpp, строка 42 · function

```
bool UE::Dataflow::Private::HasDataflowAsset(UObject * InObject)
```

Возвращает результат UE::Dataflow::InstanceUtils::HasValidDataflowAsset с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает UE::Dataflow::InstanceUtils::HasValidDataflowAsset(InObject)
```

<a id="sym-131617"></a>

## UE::Dataflow::Private::GetDataflowAssetFrom

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.cpp, строка 47 · function

```
UDataflow * UE::Dataflow::Private::GetDataflowAssetFrom(UObject * InObject)
```

Возвращает результат UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает UE::Dataflow::InstanceUtils::GetDataflowAssetFromObject(InObject)
```

<a id="sym-131618"></a>

## UE::Dataflow::Private::GetSkeletalMeshFrom

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.cpp, строка 52 · function

```
USkeletalMesh * UE::Dataflow::Private::GetSkeletalMeshFrom(UObject * InObject)
```

AST · строки 52–62

```
54 Если (UClass* Class = InObject->GetClass())
56   Если (FProperty* Property = Class->FindPropertyByName(FName("SkeletalMesh")))
58     Возвращает *Property->ContainerPtrToValuePtr<USkeletalMesh*>(InObject)
61 Возвращает nullptr
```

<a id="sym-131619"></a>

## UE::Dataflow::Private::GetSkeletonFrom

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.cpp, строка 64 · function

```
USkeleton * UE::Dataflow::Private::GetSkeletonFrom(UObject * InObject)
```

AST · строки 64–74

```
66 Если (UClass* Class = InObject->GetClass())
68   Если (FProperty* Property = Class->FindPropertyByName(FName("Skeleton")))
70     Возвращает *Property->ContainerPtrToValuePtr<USkeleton*>(InObject)
73 Возвращает nullptr
```

<a id="sym-131620"></a>

## UE::Dataflow::Private::GetAnimationAssetFrom

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.cpp, строка 76 · function

```
UAnimationAsset * UE::Dataflow::Private::GetAnimationAssetFrom(UObject * InObject)
```

AST · строки 76–86

```
78 Если (UClass* Class = InObject->GetClass())
80   Если (FProperty* Property = Class->FindPropertyByName(FName("AnimationAsset")))
82     Возвращает *Property->ContainerPtrToValuePtr<UAnimationAsset*>(InObject)
85 Возвращает nullptr
```

<a id="sym-131621"></a>

## UE::Dataflow::Private::GetDataflowTerminalFrom

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.cpp, строка 88 · function

```
FString UE::Dataflow::Private::GetDataflowTerminalFrom(UObject * InObject)
```

AST · строки 88–91

```
90 Возвращает UE::Dataflow::InstanceUtils::GetTerminalNodeNameFromObject(InObject).ToString()
```

<a id="sym-131622"></a>

## UE::Material::LoadMaterialFromPath

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.cpp, строка 99 · function

```
UMaterial * UE::Material::LoadMaterialFromPath(const FName & InPath,UObject * Outer)
```

AST · строки 99–104

```
101 Если (InPath == NAME_None)
101   Возвращает nullptr
103 Возвращает Cast<UMaterial>(StaticLoadObject(UMaterial::StaticClass(), Outer, *InPath.ToString()))
```

<a id="sym-131623"></a>

## UE::Dataflow::GetContext

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.cpp, строка 111 · function

```
TSharedPtr<FEngineContext> UE::Dataflow::GetContext(TObjectPtr<UDataflowBaseContent> Content)
```

AST · строки 111–124

```
113 Если (Content)
115   Если (!Content->GetDataflowContext())
117     Вызывает Content->SetDataflowContext(MakeShared<FEngineContext>(Content->GetDataflowOwner()))
119   Возвращает Content->GetDataflowContext()
122 Вызывает ensure(false)
123 Возвращает MakeShared<FEngineContext>(nullptr)
```

<a id="sym-131624"></a>

## UE::Dataflow::IsViewModeSupported

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.cpp, строка 126 · function

```
bool UE::Dataflow::IsViewModeSupported(const UDataflowEdNode & EdNode,const UDataflowBaseContent & EditorContent,const IDataflowConstructionViewMode & ViewMode,bool bCheckDebugDraw)
```

AST · строки 126–160

```
128 Если (const TSharedPtr<FEngineContext> Context = EditorContent.GetDataflowContext())
130   Если (TSharedPtr<const FDataflowNode> DataflowNode = EdNode.GetDataflowNode())
133     Если (const FRenderingFactory* const Factory = FRenderingFactory::GetInstance())
135       Перебор — for (const FRenderingParameter& Parameter : EdNode.GetRenderParameters())
137         Если (Factory->CanRenderNodeOutput(FGraphRenderingState{ EdNode.GetDataflowNodeGuid(), DataflowNode.Get(), Parameter, *Context, ViewMode }))
139           Возвращает true
145     Если (bCheckDebugDraw && DataflowNode->CanDebugDrawViewMode(ViewMode.GetName()))
147       Возвращает true
151     Объявляет — TArray<FRenderableTypeInstance> RenderableInstances;
152     Вызывает FRenderableTypeInstance::GetRenderableInstancesForNode(*Context, ViewMode, *DataflowNode, /*bEvaluateOutputs*/false, RenderableInstances)
153     Если (RenderableInstances.Num() > 0)
155       Возвращает true
159 Возвращает false
```

<a id="sym-131625"></a>

## UE::Dataflow::CanRenderNodeOutput

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.cpp, строка 162 · function

```
bool UE::Dataflow::CanRenderNodeOutput(const UDataflowEdNode & EdNode,const UDataflowBaseContent & EditorContent,const IDataflowConstructionViewMode & ViewMode,bool bCheckDebugDraw)
```

AST · строки 162–186

```
164 Если (const TSharedPtr<FEngineContext> Context = EditorContent.GetDataflowContext())
166   Если (TSharedPtr<const FDataflowNode> NodeTarget = EdNode.GetDataflowGraph()->FindBaseNode(FName(EdNode.GetName())))
168     Если (const FRenderingFactory* const Factory = FRenderingFactory::GetInstance())
170       Перебор — for (const FRenderingParameter& Parameter : EdNode.GetRenderParameters())
172         Если (Factory->CanRenderNodeOutput(FGraphRenderingState{ EdNode.GetDataflowNodeGuid(), NodeTarget.Get(), Parameter, *Context.Get(), ViewMode }))
174           Возвращает true
178     Если (bCheckDebugDraw && NodeTarget->CanDebugDrawViewMode(ViewMode.GetName()))
180       Возвращает true
185 Возвращает false
```

<a id="sym-131626"></a>

## UE::Dataflow::RenderNodeOutput

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.cpp, строка 188 · function

```
bool UE::Dataflow::RenderNodeOutput(GeometryCollection::Facades::FRenderingFacade & RenderingFacade,const UDataflowEdNode & Node,const UDataflowBaseContent & EditorContent,const bool bEvaluateOutputs)
```

AST · строки 188–213

```
190 Объявляет — const TObjectPtr<UDataflow>& DataflowAsset = EditorContent.GetDataflowAsset();
191 Объявляет — const IDataflowConstructionViewMode* ConstructionViewMode = EditorContent.GetConstructionViewMode();
192 Объявляет — const TSharedPtr<FEngineContext>& DataflowContext = EditorContent.GetDataflowContext();
194 Объявляет — bool bHasRenderCollectionPrimitives = false;
195 Если (DataflowAsset && DataflowContext && ConstructionViewMode)
197   Если (FRenderingFactory* const Factory = FRenderingFactory::GetInstance())
199     Перебор — for (const FRenderingParameter& Parameter : Node.GetRenderParameters())
201       Если (const TSharedPtr<FGraph> Graph = DataflowAsset->GetDataflow())
203         Если (TSharedPtr<const FDataflowNode> NodeTarget = Graph->FindBaseNode(FName(Node.GetName())))
205           Вызывает Factory->RenderNodeOutput(RenderingFacade, FGraphRenderingState{ Node.GetDataflowNodeGuid(), NodeTarget.Get(), Parameter, *DataflowContext, *ConstructionViewMode, bEvaluateOutputs })
206           Записывает в bHasRenderCollectionPrimitives значение bHasRenderCollectionPrimitives || NodeTarget->HasRenderCollectionPrimitives()
212 Возвращает bHasRenderCollectionPrimitives
```

<a id="sym-131627"></a>

## UE::Dataflow::GetViewModesForNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.cpp, строка 216 · function

```
void UE::Dataflow::GetViewModesForNode(const UDataflowEdNode & EdNode,const UDataflowBaseContent & EditorContent,TArray<FName> & OutValidViewModeNames)
```

AST · строки 216–231

```
218 Объявляет — TArray<FName> AllViewModeNames;
219 Вызывает FRenderingViewModeFactory::GetInstance().GetViewModes().GetKeys(AllViewModeNames)
221 Перебор — for (const FName& ViewModeName : AllViewModeNames)
223   Если (const IDataflowConstructionViewMode* const ViewMode = FRenderingViewModeFactory::GetInstance().GetViewMode(ViewModeName))
225     Если (IsViewModeSupported(EdNode, EditorContent, *ViewMode))
227       Вызывает OutValidViewModeNames.Add(ViewModeName)
```

<a id="sym-131628"></a>

## UE::Dataflow::FScopedProgressNotification::FScopedProgressNotification

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.cpp, строка 233 · function

```
UE::Dataflow::FScopedProgressNotification::FScopedProgressNotification(const FText & Title,int32 InMaxProgress,float DelayInSeconds)
```

AST · строки 233–249

```
234 Инициализирует — : MaxProgress(InMaxProgress)
236 Если (Private::bUseSlowTaskForProgressNotification)
238   Записывает в SlowTask значение MakeUnique<FSlowTask>(static_cast<float>(MaxProgress), Title)
239   Вызывает SlowTask->Initialize()
240   Если (DelayInSeconds != 0)
242     Вызывает SlowTask->MakeDialogDelayed(DelayInSeconds)
244   Иначе
246     Вызывает SlowTask->MakeDialog(false)
```

<a id="sym-131629"></a>

## UE::Dataflow::FScopedProgressNotification::~FScopedProgressNotification

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.cpp, строка 251 · function

```
UE::Dataflow::FScopedProgressNotification::~FScopedProgressNotification()
```

AST · строки 251–257

```
253 Если (SlowTask)
255   Вызывает SlowTask->Destroy()
```

<a id="sym-131630"></a>

## UE::Dataflow::FScopedProgressNotification::SetProgress

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.cpp, строка 259 · function

```
void UE::Dataflow::FScopedProgressNotification::SetProgress(float InProgress,const FText & Message)
```

AST · строки 259–274

```
261 Объявляет — const float ClampedProgress = FMath::Clamp(InProgress, 0.f, MaxProgress);
263 Объявляет — const float DeltaProgressSinceLastUpdate = FMath::Max(0, (ClampedProgress - LastUpdateProgress));
264 Если (UpdateSteps <= 0 || DeltaProgressSinceLastUpdate > UpdateSteps)
266   Объявляет — const float DeltaProgress = FMath::Max(0, InProgress - CurrentProgress);
267   Если (SlowTask)
269     Вызывает SlowTask->EnterProgressFrame(DeltaProgress, Message)
271   Записывает в LastUpdateProgress значение ClampedProgress
273 Записывает в CurrentProgress значение ClampedProgress
```

<a id="sym-131631"></a>

## UE::Dataflow::FScopedProgressNotification::AddProgress

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.cpp, строка 276 · function

```
void UE::Dataflow::FScopedProgressNotification::AddProgress(float InDeltaProgress,const FText & Message)
```

AST · строки 276–279

```
278 Вызывает SetProgress((CurrentProgress + InDeltaProgress), Message)
```

<a id="sym-131632"></a>

## UE::Dataflow::FScopedProgressNotification::SetUpdateSteps

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.cpp, строка 281 · function

```
void UE::Dataflow::FScopedProgressNotification::SetUpdateSteps(float InUpdateSteps)
```

Выполняет присваивание UpdateSteps из InUpdateSteps. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 281–284

```
283 Записывает в UpdateSteps значение InUpdateSteps
```

<a id="sym-131633"></a>

## UE::Dataflow::Private::HasSkeletalMesh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.h, строка 30 · prototype

```
bool UE::Dataflow::Private::HasSkeletalMesh(UObject * InObject)
```

[Разбор связанной реализации](symbols-0132.md#sym-131615)

<a id="sym-131634"></a>

## UE::Dataflow::Private::HasDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.h, строка 32 · prototype

```
bool UE::Dataflow::Private::HasDataflowAsset(UObject * InObject)
```

[Разбор связанной реализации](symbols-0132.md#sym-131616)

<a id="sym-131635"></a>

## UE::Dataflow::Private::GetDataflowAssetFrom

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.h, строка 34 · prototype

```
UDataflow * UE::Dataflow::Private::GetDataflowAssetFrom(UObject * InObject)
```

[Разбор связанной реализации](symbols-0132.md#sym-131617)

<a id="sym-131636"></a>

## UE::Dataflow::Private::GetSkeletalMeshFrom

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.h, строка 36 · prototype

```
USkeletalMesh * UE::Dataflow::Private::GetSkeletalMeshFrom(UObject * InObject)
```

[Разбор связанной реализации](symbols-0132.md#sym-131618)

<a id="sym-131637"></a>

## UE::Dataflow::Private::GetSkeletonFrom

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.h, строка 38 · prototype

```
USkeleton * UE::Dataflow::Private::GetSkeletonFrom(UObject * InObject)
```

[Разбор связанной реализации](symbols-0132.md#sym-131619)

<a id="sym-131638"></a>

## UE::Dataflow::Private::GetAnimationAssetFrom

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.h, строка 40 · prototype

```
UAnimationAsset * UE::Dataflow::Private::GetAnimationAssetFrom(UObject * InObject)
```

[Разбор связанной реализации](symbols-0132.md#sym-131620)

<a id="sym-131639"></a>

## UE::Dataflow::Private::GetDataflowTerminalFrom

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.h, строка 42 · prototype

```
FString UE::Dataflow::Private::GetDataflowTerminalFrom(UObject * InObject)
```

[Разбор связанной реализации](symbols-0132.md#sym-131621)

<a id="sym-131640"></a>

## UE::Material::LoadMaterialFromPath

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.h, строка 49 · prototype

```
UMaterial * UE::Material::LoadMaterialFromPath(const FName & Path,UObject * Outer)
```

[Разбор связанной реализации](symbols-0132.md#sym-131622)

<a id="sym-131641"></a>

## UE::Dataflow::GetContext

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.h, строка 55 · prototype

```
TSharedPtr<UE::Dataflow::FEngineContext> UE::Dataflow::GetContext(TObjectPtr<UDataflowBaseContent> Content)
```

Реализация для этой записи пока не установлена.

<a id="sym-131642"></a>

## UE::Dataflow::IsViewModeSupported

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.h, строка 57 · prototype

```
bool UE::Dataflow::IsViewModeSupported(const UDataflowEdNode & EdNode,const UDataflowBaseContent & EditorContent,const IDataflowConstructionViewMode & ViewMode,bool bCheckDebugDraw=true)
```

[Разбор связанной реализации](symbols-0132.md#sym-131624)

<a id="sym-131643"></a>

## UE::Dataflow::CanRenderNodeOutput

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.h, строка 59 · prototype

```
bool UE::Dataflow::CanRenderNodeOutput(const UDataflowEdNode & EdNode,const UDataflowBaseContent & EditorContent,const UE::Dataflow::IDataflowConstructionViewMode & ViewMode,bool bCheckDebugDraw=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-131644"></a>

## UE::Dataflow::RenderNodeOutput

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.h, строка 63 · prototype

```
bool UE::Dataflow::RenderNodeOutput(GeometryCollection::Facades::FRenderingFacade & RenderingFacade,const UDataflowEdNode & Node,const UDataflowBaseContent & EditorContent,const bool bEvaluateOutputs)
```

[Разбор связанной реализации](symbols-0132.md#sym-131626)

Комментарий исходника

```
This function fills the managed array collection linked to the rendering facade from the callbacks.
Returns true if the resulting collection should be directly rendered of false if the collection will be used to generate a primitive component
```

<a id="sym-131645"></a>

## UE::Dataflow::GetViewModesForNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.h, строка 64 · prototype

```
void UE::Dataflow::GetViewModesForNode(const UDataflowEdNode & EdNode,const UDataflowBaseContent & EditorContent,TArray<FName> & OutValidViewModeNames)
```

[Разбор связанной реализации](symbols-0132.md#sym-131627)

<a id="sym-131646"></a>

## UE::Dataflow::FScopedProgressNotification::FScopedProgressNotification

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.h, строка 70 · prototype

```
UE::Dataflow::FScopedProgressNotification::FScopedProgressNotification(const FText & Title,int32 InMaxProgress=1.0f,float DelayInSeconds=0.1f)
```

[Разбор связанной реализации](symbols-0132.md#sym-131628)

<a id="sym-131647"></a>

## UE::Dataflow::FScopedProgressNotification::~FScopedProgressNotification

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.h, строка 71 · prototype

```
UE::Dataflow::FScopedProgressNotification::~FScopedProgressNotification()
```

[Разбор связанной реализации](symbols-0132.md#sym-131629)

<a id="sym-131648"></a>

## UE::Dataflow::FScopedProgressNotification::SetUpdateSteps

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.h, строка 73 · prototype

```
void UE::Dataflow::FScopedProgressNotification::SetUpdateSteps(float InUpdateSteps)
```

[Разбор связанной реализации](symbols-0132.md#sym-131632)

<a id="sym-131649"></a>

## UE::Dataflow::FScopedProgressNotification::SetProgress

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.h, строка 75 · prototype

```
void UE::Dataflow::FScopedProgressNotification::SetProgress(float InProgress,const FText & Message=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0132.md#sym-131630)

<a id="sym-131650"></a>

## UE::Dataflow::FScopedProgressNotification::AddProgress

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorUtil.h, строка 76 · prototype

```
void UE::Dataflow::FScopedProgressNotification::AddProgress(float InDeltaProgress,const FText & Message=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0132.md#sym-131631)

<a id="sym-131651"></a>

## FDataflowEditorViewportClientBase::FDataflowEditorViewportClientBase

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorViewportClientBase.cpp, строка 14 · function

```
FDataflowEditorViewportClientBase::FDataflowEditorViewportClientBase(FEditorModeTools * InModeTools,const TWeakPtr<FDataflowPreviewSceneBase> InPreviewScene,const bool bCouldTickScene,const TWeakPtr<SEditorViewport> InEditorViewportWidget)
```

AST · строки 14–52

```
17 Инициализирует — : FEditorViewportClient(InModeTools, InPreviewScene.Pin().Get(), InEditorViewportWidget) , DataflowPreviewScene(InPreviewScene)
20 Записывает в BehaviorSet значение NewObject<UInputBehaviorSet>()
23 Объявляет — const TObjectPtr<ULocalClickDragInputBehavior> ClickDragBehavior = NewObject<ULocalClickDragInputBehavior>();
24 Вызывает ClickDragBehavior->Initialize()
27 Объявляет — constexpr int ViewportBehaviorPriority = FMath::Max(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY, FInputCapturePriority::DEFAULT_TOOL_PRIORITY) + 1;
28 Вызывает ClickDragBehavior->SetDefaultPriority(ViewportBehaviorPriority)
30 Записывает в ClickDragBehavior->ModifierCheckFunc значение [](const FInputDeviceState& InputState) { return !FInputDeviceState::IsAltKeyDown(InputState); }
35 Записывает в ClickDragBehavior->CanBeginClickDragFunc значение [](const FInputDeviceRay& InputDeviceRay) { return FInputRayHit(TNumericLimits<float>::Max()); // bHit is true. Depth is max to lose the standard tiebreaker. }
40 Записывает в ClickDragBehavior->OnClickPressFunc значение [this](const FInputDeviceRay& ClickPos) { HHitProxy* const HitProxy = Viewport->GetHitProxy(ClickPos.ScreenPosition[0], ClickPos.ScreenPosition[1]); OnViewportClicked(HitProxy); }
46 Вызывает BaseBehaviors.Add(ClickDragBehavior)
47 Вызывает BehaviorSet->Add(ClickDragBehavior)
49 Вызывает ModeTools->GetInteractiveToolsContext()->InputRouter->RegisterSource(this)
51 Вызывает RegisterDelegates()
```

<a id="sym-131652"></a>

## FDataflowEditorViewportClientBase::FDataflowEditorViewportClientBase::__anon73c8bb4e0102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorViewportClientBase.cpp, строка 31 · function

```
FDataflowEditorViewportClientBase::FDataflowEditorViewportClientBase::__anon73c8bb4e0102(const FInputDeviceState& InputState)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — []
32 Возвращает !FInputDeviceState::IsAltKeyDown(InputState)
```

<a id="sym-131653"></a>

## FDataflowEditorViewportClientBase::FDataflowEditorViewportClientBase::__anon73c8bb4e0202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorViewportClientBase.cpp, строка 36 · function

```
FDataflowEditorViewportClientBase::FDataflowEditorViewportClientBase::__anon73c8bb4e0202(const FInputDeviceRay& InputDeviceRay)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — []
37 Возвращает FInputRayHit(TNumericLimits<float>::Max())
```

<a id="sym-131654"></a>

## FDataflowEditorViewportClientBase::FDataflowEditorViewportClientBase::__anon73c8bb4e0302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorViewportClientBase.cpp, строка 41 · function

```
FDataflowEditorViewportClientBase::FDataflowEditorViewportClientBase::__anon73c8bb4e0302(const FInputDeviceRay& ClickPos)
```

Лямбда AST · строки 41–44

```
40 Захват лямбды — [this]
42 Объявляет — HHitProxy* const HitProxy = Viewport->GetHitProxy(ClickPos.ScreenPosition[0], ClickPos.ScreenPosition[1]);
43 Вызывает OnViewportClicked(HitProxy)
```

<a id="sym-131655"></a>

## FDataflowEditorViewportClientBase::~FDataflowEditorViewportClientBase

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorViewportClientBase.cpp, строка 54 · function

```
FDataflowEditorViewportClientBase::~FDataflowEditorViewportClientBase()
```

Передаёт управление DeregisterDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает DeregisterDelegates()
```

<a id="sym-131656"></a>

## FDataflowEditorViewportClientBase::GetInputBehaviors

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorViewportClientBase.cpp, строка 59 · function

```
const UInputBehaviorSet * FDataflowEditorViewportClientBase::GetInputBehaviors() const
```

AST · строки 59–62

```
61 Возвращает BehaviorSet
```

<a id="sym-131657"></a>

## FDataflowEditorViewportClientBase::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorViewportClientBase.cpp, строка 64 · function

```
void FDataflowEditorViewportClientBase::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 64–69

```
66 Вызывает Super::AddReferencedObjects(Collector)
67 Вызывает Collector.AddReferencedObjects(BaseBehaviors)
68 Вызывает Collector.AddReferencedObject(BehaviorSet)
```

<a id="sym-131658"></a>

## FDataflowEditorViewportClientBase::RegisterDelegates

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorViewportClientBase.cpp, строка 71 · function

```
void FDataflowEditorViewportClientBase::RegisterDelegates()
```

AST · строки 71–118

```
74 Вызывает UAssetViewerSettings::Get()->OnAssetViewerSettingsChanged().Remove(OnAssetViewerSettingsChangedDelegateHandle)
76 Объявляет — auto SyncEngineShowFlags = [this]() { const TSharedPtr<FDataflowPreviewSceneBase> DataflowPreviewScenePtr = DataflowPreviewScene.Pin(); if (ensureMsgf(DataflowPreviewScenePtr, TEXT("Expected valid DataflowPreviewScene pointer"))) { const int32 CurrentProfileIndex = DataflowPreviewScenePtr->GetCurrentProfileIndex(); const UAssetViewerSettings* const DefaultSettings = UAssetViewerSettings::Get(); checkf(DefaultSettings && DefaultSettings->Profiles.IsValidIndex(CurrentProfileIndex), TEXT("Invalid default settings pointer or current profile index")); const FPreviewSceneProfile& Profile = DefaultSettings->Profiles[CurrentProfileIndex]; DrawHelper.bDrawGrid = EngineShowFlags.Grid; if (Profile.bPostProcessingEnabled) { EngineShowFlags.EnableAdvancedFeatures(); } else { EngineShowFlags.DisableAdvancedFeatures(); } } };
103 Вызывает SyncEngineShowFlags()
105 Записывает в OnAssetViewerSettingsChangedDelegateHandle значение UAssetViewerSettings::Get()->OnAssetViewerSettingsChanged().AddLambda([this, SyncEngineShowFlags](const FName& InPropertyName) { if ((InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, bPostProcessingEnabled)) || (InPropertyName == NAME_None)) // NAME_None is passed in when the current profile changes { SyncEngineShowFlags(); } })
114 Если (const TSharedPtr<FDataflowPreviewSceneBase> DataflowPreviewScenePtr = DataflowPreviewScene.Pin())
116   Записывает в OnFocusRequestDelegateHandle значение DataflowPreviewScenePtr->OnFocusRequest().AddRaw(this, &FDataflowEditorViewportClientBase::HandleFocusRequest)
```

<a id="sym-131659"></a>

## FDataflowEditorViewportClientBase::RegisterDelegates::__anon73c8bb4e0402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorViewportClientBase.cpp, строка 77 · function

```
FDataflowEditorViewportClientBase::RegisterDelegates::__anon73c8bb4e0402()
```

Лямбда AST · строки 77–100

```
76 Захват лямбды — [this]
78 Объявляет — const TSharedPtr<FDataflowPreviewSceneBase> DataflowPreviewScenePtr = DataflowPreviewScene.Pin();
80 Если (ensureMsgf(DataflowPreviewScenePtr, TEXT("Expected valid DataflowPreviewScene pointer")))
82   Объявляет — const int32 CurrentProfileIndex = DataflowPreviewScenePtr->GetCurrentProfileIndex();
84   Объявляет — const UAssetViewerSettings* const DefaultSettings = UAssetViewerSettings::Get();
86   Вызывает checkf(DefaultSettings && DefaultSettings->Profiles.IsValidIndex(CurrentProfileIndex), TEXT("Invalid default settings pointer or current profile index"))
88   Объявляет — const FPreviewSceneProfile& Profile = DefaultSettings->Profiles[CurrentProfileIndex];
89   Записывает в DrawHelper.bDrawGrid значение EngineShowFlags.Grid
91   Если (Profile.bPostProcessingEnabled)
93     Вызывает EngineShowFlags.EnableAdvancedFeatures()
95   Иначе
97     Вызывает EngineShowFlags.DisableAdvancedFeatures()
```

<a id="sym-131660"></a>

## FDataflowEditorViewportClientBase::RegisterDelegates::__anon73c8bb4e0502

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorViewportClientBase.cpp, строка 106 · function

```
FDataflowEditorViewportClientBase::RegisterDelegates::__anon73c8bb4e0502(const FName& InPropertyName)
```

Лямбда AST · строки 106–112

```
105 Захват лямбды — [this, SyncEngineShowFlags]
107 Если ((InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, bPostProcessingEnabled)) || (InPropertyName == NAME_None))
110   Вызывает SyncEngineShowFlags()
```

<a id="sym-131661"></a>

## FDataflowEditorViewportClientBase::DeregisterDelegates

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorViewportClientBase.cpp, строка 120 · function

```
void FDataflowEditorViewportClientBase::DeregisterDelegates()
```

AST · строки 120–128

```
122 Вызывает UAssetViewerSettings::Get()->OnAssetViewerSettingsChanged().Remove(OnAssetViewerSettingsChangedDelegateHandle)
124 Если (const TSharedPtr<FDataflowPreviewSceneBase> DataflowPreviewScenePtr = DataflowPreviewScene.Pin())
126   Вызывает DataflowPreviewScenePtr->OnFocusRequest().Remove(OnFocusRequestDelegateHandle)
```

<a id="sym-131662"></a>

## FDataflowEditorViewportClientBase::HandleFocusRequest

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorViewportClientBase.cpp, строка 130 · function

```
void FDataflowEditorViewportClientBase::HandleFocusRequest(const FBox & BoundingBox)
```

Передаёт управление FocusViewportOnBox с аргументами BoundingBox. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает FocusViewportOnBox(BoundingBox)
```

<a id="sym-131663"></a>

## FDataflowEditorViewportClientBase::Draw

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorViewportClientBase.cpp, строка 135 · function

```
void FDataflowEditorViewportClientBase::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

Передаёт управление Super::Draw с аргументами View, PDI. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает Super::Draw(View, PDI)
```

<a id="sym-131664"></a>

## FDataflowEditorViewportClientBase::GetSelectedElements

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEditorViewportClientBase.cpp, строка 140 · function

```
void FDataflowEditorViewportClientBase::GetSelectedElements(HHitProxy * HitProxy,TArray<FDataflowBaseElement * > & SelectedElements) const
```

AST · строки 140–169

```
142 Объявляет — TArray<FDataflowBaseElement*> DataflowElements;
143 Если (const TSharedPtr<FDataflowPreviewSceneBase> DataflowPreviewScenePtr = DataflowPreviewScene.Pin())
145   Перебор — for(IDataflowDebugDrawInterface::FDataflowElementsType::ElementType& DataflowElement : DataflowPreviewScenePtr->ModifySceneElements())
147     Если (DataflowElement.IsValid())
149       Записывает в DataflowElement->bIsSelected значение false
152   Если (HitProxy && HitProxy->IsA(HDataflowElementHitProxy::StaticGetType()))
154     Если (const HDataflowElementHitProxy* DataflowElementProxy = static_cast<HDataflowElementHitProxy*>(HitProxy))
156       Если (DataflowElementProxy->ElementIndex < DataflowPreviewScenePtr->ModifySceneElements().Num())
158         Объявляет — IDataflowDebugDrawInterface::FDataflowElementsType::ElementType& DataflowElement = DataflowPreviewScenePtr->ModifySceneElements()[DataflowElementProxy->ElementIndex];
160         Если (DataflowElement.IsValid())
162           Записывает в DataflowElement->bIsSelected значение true
163           Вызывает SelectedElements.Add(DataflowElement.Get())
```

<a id="sym-131665"></a>

## UE::Dataflow::Private::RenderDynamicMesh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 32 · function

```
void UE::Dataflow::Private::RenderDynamicMesh(GeometryCollection::Facades::FRenderingFacade & RenderCollection,const FString & GeometryGroupName,const UE::Geometry::FDynamicMesh3 & DynamicMesh,const TArray<TObjectPtr<UMaterialInterface>> & Materials)
```

AST · строки 32–187

```
37 Объявляет — const int32 NumVertices = DynamicMesh.VertexCount();
38 Объявляет — const int32 NumTriangles = DynamicMesh.TriangleCount();
40 Если (NumVertices > 0 && NumTriangles > 0)
43   Объявляет — TArray<FIntVector> Tris;
43   Вызывает Tris.Reserve(DynamicMesh.TriangleCount())
44   Объявляет — TArray<int32> MaterialIDs;
44   Вызывает MaterialIDs.Reserve(DynamicMesh.TriangleCount())
45   Объявляет — const UE::Geometry::FDynamicMeshMaterialAttribute* const MaterialAttribute = DynamicMesh.Attributes()->GetMaterialID();
48   Перебор — for (const int32 TriangleID : DynamicMesh.TriangleIndicesItr())
50     Объявляет — const UE::Geometry::FIndex3i Tri = DynamicMesh.GetTriangle(TriangleID);
51     Вызывает Tris.Add(FIntVector(Tri.A, Tri.B, Tri.C))
52     Если (MaterialAttribute)
54       Вызывает MaterialIDs.Add(MaterialAttribute->GetValue(TriangleID))
60   Объявляет — TArray<FVector3f> Vertices;
60   Вызывает Vertices.AddZeroed(DynamicMesh.MaxVertexID())
63   Перебор — for (int32 VertexID : DynamicMesh.VertexIndicesItr())
65     Записывает в Vertices[VertexID] значение (FVector3f)DynamicMesh.GetVertex(VertexID)
68   Объявляет — TArray<FVector3f> VertexNormals;
69   Вызывает VertexNormals.AddUninitialized(Vertices.Num())
70   Если (DynamicMesh.HasVertexNormals())
72     Перебор — for (int32 VertexID : DynamicMesh.VertexIndicesItr())
74       Записывает в VertexNormals[VertexID] значение DynamicMesh.GetVertexNormal(VertexID)
77   Иначе
77     Если (DynamicMesh.HasAttributes() && DynamicMesh.Attributes()->PrimaryNormals())
79       Объявляет — const UE::Geometry::FDynamicMeshNormalOverlay* const NormalOverlay = DynamicMesh.Attributes()->PrimaryNormals();
80       Перебор — for (int32 VertexID : DynamicMesh.VertexIndicesItr())
82         Объявляет — TArray<int> OverlayElements;
83         Вызывает NormalOverlay->GetVertexElements(VertexID, OverlayElements)
85         Объявляет — FVector3f AvgNormal(0.0f, 0.0f, 0.0f);
86         Если (OverlayElements.Num() > 0)
88           Перебор — for (int32 ElementID : OverlayElements)
90             Обновляет AvgNormal операцией += с NormalOverlay->GetElement(ElementID)
92           Обновляет AvgNormal операцией /= с (float)OverlayElements.Num()
95         Записывает в VertexNormals[VertexID] значение AvgNormal
98     Иначе
101       Объявляет — UE::Geometry::FMeshNormals MeshNormals(&DynamicMesh);
102       Вызывает MeshNormals.ComputeVertexNormals()
103       Объявляет — const TArray<FVector3d>& ComputedNormals = MeshNormals.GetNormals();
104       Вызывает check(ComputedNormals.Num() == Vertices.Num())
106       Цикл — for (int32 VertexIndex = 0; VertexIndex < Vertices.Num(); ++VertexIndex)
108         Записывает в VertexNormals[VertexIndex] значение (FVector3f)ComputedNormals[VertexIndex]
113   Объявляет — TArray<FLinearColor> VertexColors;
113   Вызывает VertexColors.AddUninitialized(Vertices.Num())
115   Если (DynamicMesh.HasVertexColors())
117     Перебор — for (int32 VertexID : DynamicMesh.VertexIndicesItr())
119       Записывает в VertexColors[VertexID] значение DynamicMesh.GetVertexColor(VertexID)
122   Иначе
124     Цикл — for (int32 VertexIdx = 0; VertexIdx < VertexNormals.Num(); ++VertexIdx)
126       Записывает в VertexColors[VertexIdx] значение FLinearColor(FDataflowEditorModule::SurfaceColor)
129   Объявляет — const int32 NumUVLayers = DynamicMesh.Attributes()->NumUVLayers();
131   Объявляет — const int32 GeometryIndex = RenderCollection.StartGeometryGroup(GeometryGroupName);
133   Если (MaterialIDs.Num() != Tris.Num() || Materials.IsEmpty() || NumUVLayers == 0)
136     Вызывает RenderCollection.AddSurface(MoveTemp(Vertices), MoveTemp(Tris), MoveTemp(VertexNormals), MoveTemp(VertexColors))
138   Иначе
143     Объявляет — TArray<const UE::Geometry::FDynamicMeshUVOverlay*> UVLayers;
144     Вызывает UVLayers.SetNumUninitialized(NumUVLayers)
145     Цикл — for (int32 Layer = 0; Layer < NumUVLayers; ++Layer)
147       Записывает в UVLayers[Layer] значение DynamicMesh.Attributes()->GetUVLayer(Layer)
150     Объявляет — TArray<FVector2f> DefaultUVs;
151     Вызывает DefaultUVs.SetNumZeroed(NumUVLayers)
153     Объявляет — TArray<TArray<FVector2f>> UVs;
154     Вызывает UVs.Init(DefaultUVs, Vertices.Num())
156     Перебор — for (const int32 TriangleIndex : DynamicMesh.TriangleIndicesItr())
158       Объявляет — const UE::Geometry::FIndex3i Tri = DynamicMesh.GetTriangle(TriangleIndex);
160       Цикл — for (int32 TriangleVertexIndex = 0; TriangleVertexIndex < 3; ++TriangleVertexIndex)
162         Объявляет — const int32 VertexIndex = Tri[TriangleVertexIndex];
164         Цикл — for (int32 Layer = 0; Layer < NumUVLayers; ++Layer)
166           Если (UVLayers[Layer])
168             Записывает в UVs[VertexIndex][Layer] значение UVLayers[Layer]->GetElementAtVertex(TriangleIndex, VertexIndex)
174     Объявляет — TArray<FString> MaterialPaths;
175     Вызывает MaterialPaths.Reserve(Materials.Num())
176     Перебор — for (const TObjectPtr<UMaterialInterface>& Material : Materials)
178       Вызывает MaterialPaths.Add(Material ? Material->GetPathName() : "")
181     Вызывает RenderCollection.AddSurface(MoveTemp(Vertices), MoveTemp(Tris), MoveTemp(VertexNormals), MoveTemp(VertexColors), MoveTemp(UVs), MoveTemp(MaterialIDs), MoveTemp(MaterialPaths))
185   Вызывает RenderCollection.EndGeometryGroup(GeometryIndex)
```

<a id="sym-131666"></a>

## UE::Dataflow::Private::RenderDynamicMeshUV

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 190 · function

```
void UE::Dataflow::Private::RenderDynamicMeshUV(GeometryCollection::Facades::FRenderingFacade & RenderCollection,const FString & GeometryGroupName,const UE::Geometry::FDynamicMesh3 & DynamicMesh,int32 UVChannel)
```

AST · строки 190–232

```
195 Объявляет — using namespace UE::Geometry;
197 Объявляет — const int32 NumVertices = DynamicMesh.VertexCount();
198 Объявляет — const int32 NumTriangles = DynamicMesh.TriangleCount();
199 Объявляет — const int32 NumUVLayers = DynamicMesh.Attributes()->NumUVLayers();
201 Если (NumVertices > 0 && NumTriangles > 0 && NumUVLayers > UVChannel)
203   Объявляет — const FDynamicMeshUVOverlay* const UVOverlay = DynamicMesh.Attributes()->GetUVLayer(UVChannel);
205   Объявляет — TArray<FIntVector> Tris;
206   Вызывает Tris.Reserve(DynamicMesh.TriangleCount())
207   Перебор — for (const int32 TriangleID : DynamicMesh.TriangleIndicesItr())
209     Объявляет — const FIndex3i UVTriangle = UVOverlay->GetTriangle(TriangleID);
210     Вызывает Tris.Add(FIntVector(UVTriangle.A, UVTriangle.B, UVTriangle.C))
213   Объявляет — TArray<FVector3f> UVVertices;
214   Вызывает UVVertices.AddZeroed(UVOverlay->ElementCount())
215   Перебор — for (int32 ElementID : UVOverlay->ElementIndicesItr())
217     Записывает в UVVertices[ElementID] значение FVector3f(UVOverlay->GetElement(ElementID)[0], UVOverlay->GetElement(ElementID)[1], 0.0f)
220   Объявляет — TArray<FVector3f> VertexNormals;
221   Вызывает VertexNormals.Init(FVector3f(0.0, 0.0, 1.0), UVVertices.Num())
223   Объявляет — TArray<FLinearColor> VertexColors;
224   Вызывает VertexColors.Init(FLinearColor(0,0,0,0), UVVertices.Num())
226   Объявляет — const int32 GeometryIndex = RenderCollection.StartGeometryGroup(GeometryGroupName);
228   Вызывает RenderCollection.AddSurface(MoveTemp(UVVertices), MoveTemp(Tris), MoveTemp(VertexNormals), MoveTemp(VertexColors))
230   Вызывает RenderCollection.EndGeometryGroup(GeometryIndex)
```

<a id="sym-131667"></a>

## UE::Dataflow::RenderBasicGeometryCollection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 236 · function

```
void UE::Dataflow::RenderBasicGeometryCollection(GeometryCollection::Facades::FRenderingFacade & RenderCollection,const UE::Dataflow::FGraphRenderingState & State,TArray<FLinearColor> * VertexColorOverride=nullptr)
```

AST · строки 236–338

```
238 Объявляет — FManagedArrayCollection Default;
239 Объявляет — FName PrimaryOutput = State.GetRenderOutputs()[0];
240 Объявляет — const FManagedArrayCollection& Collection = State.GetValue<FManagedArrayCollection>(PrimaryOutput, Default);
242 Объявляет — const TManagedArray<int32>& BoneIndex = Collection.GetAttribute<int32>("BoneMap", FGeometryCollection::VerticesGroup);
243 Объявляет — const TManagedArray<int32>& Parents = Collection.GetAttribute<int32>(FTransformCollection::ParentAttribute, FTransformCollection::TransformGroup);
244 Объявляет — const TManagedArray<FTransform3f>& Transforms = Collection.GetAttribute<FTransform3f>(FTransformCollection::TransformAttribute, FTransformCollection::TransformGroup);
246 Объявляет — TArray<FTransform> M;
247 Вызывает GeometryCollectionAlgo::GlobalMatrices(Transforms, Parents, M)
250 Объявляет — GeometryCollection::Facades::FCollectionExplodedVectorFacade ExplodedViewFacade(Collection);
251 Вызывает ExplodedViewFacade.UpdateGlobalMatricesWithExplodedVectors(M)
253 Объявляет — auto ToD = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
254 Объявляет — auto ToF = [](FVector3d V) { return FVector3f(V.X, V.Y, V.Z); };
257 Объявляет — const TManagedArray<FVector3f>& Vertex = Collection.GetAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup);
258 Объявляет — const TManagedArray<FIntVector>& Faces = Collection.GetAttribute<FIntVector>("Indices", FGeometryCollection::FacesGroup);
259 Объявляет — const TManagedArray<bool>* FaceVisible = Collection.FindAttribute<bool>("Visible", FGeometryCollection::FacesGroup);
261 Объявляет — TArray<FVector3f> Vertices;
261 Вызывает Vertices.AddUninitialized(Vertex.Num())
262 Объявляет — TArray<FIntVector> Tris;
262 Вызывает Tris.AddUninitialized(Faces.Num())
263 Объявляет — TArray<bool> Visited;
263 Вызывает Visited.Init(false, Vertices.Num())
265 Объявляет — int32 Tdx = 0;
266 Цикл — for (int32 FaceIdx = 0; FaceIdx < Faces.Num(); ++FaceIdx)
268   Если (FaceVisible && !(*FaceVisible)[FaceIdx])
268     Переходит к следующей итерации — continue;
270   Объявляет — const FIntVector& Face = Faces[FaceIdx];
272   Объявляет — FIntVector Tri = FIntVector(Face[0], Face[1], Face[2]);
273   Объявляет — FTransform Ms[3] = { M[BoneIndex[Tri[0]]], M[BoneIndex[Tri[1]]], M[BoneIndex[Tri[2]]] };
275   Записывает в Tris[Tdx++] значение Tri
276   Если (!Visited[Tri[0]])
276     Записывает в Vertices[Tri[0]] значение ToF(Ms[0].TransformPosition(ToD(Vertex[Tri[0]])))
277   Если (!Visited[Tri[1]])
277     Записывает в Vertices[Tri[1]] значение ToF(Ms[1].TransformPosition(ToD(Vertex[Tri[1]])))
278   Если (!Visited[Tri[2]])
278     Записывает в Vertices[Tri[2]] значение ToF(Ms[2].TransformPosition(ToD(Vertex[Tri[2]])))
280   Записывает в Visited[Tri[0]] значение true
280   Записывает в Visited[Tri[1]] значение true
280   Записывает в Visited[Tri[2]] значение true
283 Вызывает Tris.SetNum(Tdx)
286 Цикл — for (int i = 0; i < Visited.Num(); i++)
286   Если (!Visited[i])
286     Записывает в Vertices[i] значение FVector3f(0)
289 Объявляет — TArray<FVector3f> VertexNormals;
289 Вызывает VertexNormals.AddUninitialized(Vertex.Num())
290 Если (const TManagedArray<FVector3f>* VertexNormal = Collection.FindAttribute<FVector3f>("Normal", FGeometryCollection::VerticesGroup))
292   Цикл — for (int32 VertexIdx = 0; VertexIdx < VertexNormals.Num(); ++VertexIdx)
294     Записывает в VertexNormals[VertexIdx] значение (*VertexNormal)[VertexIdx]
297 Иначе
299   Цикл — for (int32 VertexIdx = 0; VertexIdx < VertexNormals.Num(); ++VertexIdx)
302     Записывает в VertexNormals[VertexIdx] значение FVector3f(0.f)
307 Объявляет — TArray<FLinearColor> VertexColors;
307 Вызывает VertexColors.AddUninitialized(Vertex.Num())
308 Если (VertexColorOverride && VertexColorOverride->Num() == Vertex.Num())
310   Цикл — for (int32 VertexIdx = 0; VertexIdx < VertexColors.Num(); ++VertexIdx)
312     Записывает в VertexColors[VertexIdx] значение (*VertexColorOverride)[VertexIdx]
315 Иначе
317   Если (const TManagedArray<FLinearColor>* VertexColorManagedArray = Collection.FindAttribute<FLinearColor>("Color", FGeometryCollection::VerticesGroup))
319     Цикл — for (int32 VertexIdx = 0; VertexIdx < VertexColors.Num(); ++VertexIdx)
321       Записывает в VertexColors[VertexIdx] значение (*VertexColorManagedArray)[VertexIdx]
324   Иначе
326     Цикл — for (int32 VertexIdx = 0; VertexIdx < VertexColors.Num(); ++VertexIdx)
328       Записывает в VertexColors[VertexIdx] значение FLinearColor(FDataflowEditorModule::SurfaceColor)
334 Объявляет — int32 GeometryIndex = RenderCollection.StartGeometryGroup(State.GetGuid().ToString());
335 Вызывает RenderCollection.AddSurface(MoveTemp(Vertices), MoveTemp(Tris), MoveTemp(VertexNormals), MoveTemp(VertexColors))
336 Вызывает RenderCollection.EndGeometryGroup(GeometryIndex)
```

<a id="sym-131668"></a>

## UE::Dataflow::RenderBasicGeometryCollection::__anon24802ae10102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 253 · function

```
UE::Dataflow::RenderBasicGeometryCollection::__anon24802ae10102(FVector3f V)
```

Лямбда AST · строки 253–253

```
253 Захват лямбды — []
253 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-131669"></a>

## UE::Dataflow::RenderBasicGeometryCollection::__anon24802ae10202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 254 · function

```
UE::Dataflow::RenderBasicGeometryCollection::__anon24802ae10202(FVector3d V)
```

Лямбда AST · строки 254–254

```
254 Захват лямбды — []
254 Возвращает FVector3f(V.X, V.Y, V.Z)
```

<a id="sym-131670"></a>

## UE::Dataflow::RenderMeshIndexedGeometryCollection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 340 · function

```
void UE::Dataflow::RenderMeshIndexedGeometryCollection(GeometryCollection::Facades::FRenderingFacade & RenderCollection,const UE::Dataflow::FGraphRenderingState & State,TArray<FLinearColor> * VertexColorOverride=nullptr)
```

AST · строки 340–491

```
342 Объявляет — auto ToD = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
343 Объявляет — auto ToF = [](FVector3d V) { return FVector3f(V.X, V.Y, V.Z); };
345 Объявляет — FManagedArrayCollection Default;
346 Объявляет — FName PrimaryOutput = State.GetRenderOutputs()[0];
347 Объявляет — const FManagedArrayCollection& Collection = State.GetValue<FManagedArrayCollection>(PrimaryOutput, Default);
349 Объявляет — const TManagedArray<int32>& BoneIndex = Collection.GetAttribute<int32>("BoneMap", FGeometryCollection::VerticesGroup);
350 Объявляет — const TManagedArray<int32>& Parents = Collection.GetAttribute<int32>(FTransformCollection::ParentAttribute, FTransformCollection::TransformGroup);
351 Объявляет — const TManagedArray<FTransform3f>& Transforms = Collection.GetAttribute<FTransform3f>(FTransformCollection::TransformAttribute, FTransformCollection::TransformGroup);
352 Объявляет — const TManagedArray<FString>& BoneNames = Collection.GetAttribute<FString>("BoneName", FGeometryCollection::TransformGroup);
353 Объявляет — const TManagedArray<FVector3f>& Vertex = Collection.GetAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup);
354 Объявляет — const TManagedArray<FIntVector>& Faces = Collection.GetAttribute<FIntVector>("Indices", FGeometryCollection::FacesGroup);
355 Объявляет — const TManagedArray<bool>* FaceVisible = Collection.FindAttribute<bool>("Visible", FGeometryCollection::FacesGroup);
357 Объявляет — const TManagedArray<int32>& VertexStart = Collection.GetAttribute<int32>("VertexStart", FGeometryCollection::GeometryGroup);
358 Объявляет — const TManagedArray<int32>& VertexCount = Collection.GetAttribute<int32>("VertexCount", FGeometryCollection::GeometryGroup);
359 Объявляет — const TManagedArray<int32>& FacesStart = Collection.GetAttribute<int32>("FaceStart", FGeometryCollection::GeometryGroup);
360 Объявляет — const TManagedArray<int32>& FacesCount = Collection.GetAttribute<int32>("FaceCount", FGeometryCollection::GeometryGroup);
361 Объявляет — int32 TotalVertices = Collection.NumElements(FGeometryCollection::VerticesGroup);
363 Объявляет — TArray<FTransform> M;
364 Вызывает GeometryCollectionAlgo::GlobalMatrices(Transforms, Parents, M)
365 Объявляет — GeometryCollection::Facades::FCollectionExplodedVectorFacade ExplodedViewFacade(Collection);
366 Вызывает ExplodedViewFacade.UpdateGlobalMatricesWithExplodedVectors(M)
368 Цикл — for (int Gdx = 0; Gdx < Collection.NumElements(FGeometryCollection::GeometryGroup); Gdx++)
370   Объявляет — TArray<FVector3f> Vertices;
370   Вызывает Vertices.AddUninitialized(VertexCount[Gdx])
371   Объявляет — TArray<FIntVector> Tris;
371   Вызывает Tris.AddUninitialized(FacesCount[Gdx])
372   Объявляет — TArray<bool> Visited;
372   Вызывает Visited.Init(false, VertexCount[Gdx])
374   Объявляет — int32 Tdx = 0;
375   Объявляет — int32 LastFaceIndex = FacesStart[Gdx] + FacesCount[Gdx];
376   Цикл — for (int32 FaceIdx = FacesStart[Gdx]; FaceIdx < LastFaceIndex; ++FaceIdx)
378     Если (FaceVisible && !(*FaceVisible)[FaceIdx])
378       Переходит к следующей итерации — continue;
380     Объявляет — const FIntVector& Face = Faces[FaceIdx];
382     Объявляет — FIntVector Tri = FIntVector(Face[0], Face[1], Face[2]);
383     Объявляет — FTransform Ms[3] = { M[BoneIndex[Tri[0]]], M[BoneIndex[Tri[1]]], M[BoneIndex[Tri[2]]] };
384     Объявляет — FIntVector MovedTri = FIntVector(Face[0] - VertexStart[Gdx], Face[1] - VertexStart[Gdx], Face[2] - VertexStart[Gdx]);
386     Записывает в Tris[Tdx++] значение MovedTri
387     Если (!Visited[MovedTri[0]])
387       Записывает в Vertices[Tri[0] - VertexStart[Gdx]] значение ToF(Ms[0].TransformPosition(ToD(Vertex[Tri[0]])))
388     Если (!Visited[MovedTri[1]])
388       Записывает в Vertices[Tri[1] - VertexStart[Gdx]] значение ToF(Ms[1].TransformPosition(ToD(Vertex[Tri[1]])))
389     Если (!Visited[MovedTri[2]])
389       Записывает в Vertices[Tri[2] - VertexStart[Gdx]] значение ToF(Ms[2].TransformPosition(ToD(Vertex[Tri[2]])))
391     Записывает в Visited[MovedTri[0]] значение true
391     Записывает в Visited[MovedTri[1]] значение true
391     Записывает в Visited[MovedTri[2]] значение true
394   Вызывает Tris.SetNum(Tdx)
397   Цикл — for (int i = 0; i < Visited.Num(); i++)
399     Если (!Visited[i])
401       Записывает в Vertices[i] значение ToF(M[BoneIndex[i + VertexStart[Gdx]]].TransformPosition(ToD(Vertex[i + VertexStart[Gdx]])))
406   Вызывает ensure(VertexCount[Gdx] == Vertices.Num())
407   Объявляет — TArray<FVector3f> VertexNormals;
407   Вызывает VertexNormals.AddUninitialized(Vertices.Num())
408   Если (const TManagedArray<FVector3f>* VertexNormal = Collection.FindAttribute<FVector3f>("Normal", FGeometryCollection::VerticesGroup))
410     Объявляет — int32 LastVertIndex = VertexStart[Gdx] + VertexCount[Gdx];
411     Цикл — for (int32 VertexIdx = VertexStart[Gdx], SrcVertexIdx = 0; VertexIdx < LastVertIndex; ++VertexIdx, ++SrcVertexIdx)
413       Записывает в VertexNormals[SrcVertexIdx] значение (*VertexNormal)[VertexIdx]
416   Иначе
418     Цикл — for (int32 VertexIdx = 0; VertexIdx < Vertices.Num(); ++VertexIdx)
421       Записывает в VertexNormals[VertexIdx] значение FVector3f(0.f)
426   Объявляет — TArray<FLinearColor> VertexColors;
426   Вызывает VertexColors.AddUninitialized(Vertices.Num())
427   Если (VertexColorOverride && VertexColorOverride->Num() == TotalVertices)
429     Объявляет — int32 LastVertIndex = VertexStart[Gdx] + VertexCount[Gdx];
430     Цикл — for (int32 VertexIdx = VertexStart[Gdx], SrcVertexIdx = 0; VertexIdx < LastVertIndex; ++VertexIdx, ++SrcVertexIdx)
432       Записывает в VertexColors[SrcVertexIdx] значение (*VertexColorOverride)[VertexIdx]
435   Иначе
437     Если (const TManagedArray<FLinearColor>* VertexColorManagedArray = Collection.FindAttribute<FLinearColor>("Color", FGeometryCollection::VerticesGroup))
439       Объявляет — int32 LastVertIndex = VertexStart[Gdx] + VertexCount[Gdx];
440       Цикл — for (int32 VertexIdx = VertexStart[Gdx], SrcVertexIdx = 0; VertexIdx < LastVertIndex; ++VertexIdx, ++SrcVertexIdx)
442         Записывает в VertexColors[SrcVertexIdx] значение (*VertexColorManagedArray)[VertexIdx]
445     Иначе
447       Цикл — for (int32 VertexIdx = 0; VertexIdx < VertexColors.Num(); ++VertexIdx)
449         Записывает в VertexColors[VertexIdx] значение FLinearColor(FDataflowEditorModule::SurfaceColor)
454   Объявляет — TArray<TArray<float>> RenderBoneWeights;
455   Объявляет — TArray<TArray<int32>> RenderBoneIndices;
457   Операция — using FVertexBoneWeightsFacade = GeometryCollection::Facades::FVertexBoneWeightsFacade;
459   Объявляет — const TManagedArray<TArray<float>>* BoneWeights = Collection.FindAttributeTyped<TArray<float>>(FVertexBoneWeightsFacade::BoneWeightsAttributeName, FGeometryCollection::VerticesGroup);
460   Объявляет — const TManagedArray<TArray<int32>>* BoneIndices = Collection.FindAttributeTyped<TArray<int32>>(FVertexBoneWeightsFacade::BoneIndicesAttributeName, FGeometryCollection::VerticesGroup);
461   Если (BoneWeights && BoneIndices)
463     Вызывает RenderBoneWeights.SetNum(Vertices.Num())
464     Вызывает RenderBoneIndices.SetNum(Vertices.Num())
466     Объявляет — int32 LastVertIndex = VertexStart[Gdx] + VertexCount[Gdx];
467     Цикл — for (int32 VertexIdx = VertexStart[Gdx], SrcVertexIdx = 0; VertexIdx < LastVertIndex; ++VertexIdx, ++SrcVertexIdx)
469       Записывает в RenderBoneWeights[SrcVertexIdx] значение (*BoneWeights)[VertexIdx]
470       Записывает в RenderBoneIndices[SrcVertexIdx] значение (*BoneIndices)[VertexIdx]
475   Если (Vertices.Num() && Tris.Num())
477     Объявляет — FString GeometryName = State.GetGuid().ToString();
477     Вызывает GeometryName.AppendChar('.').AppendInt(Gdx)
478     Если (BoneIndex[VertexStart[Gdx]] != INDEX_NONE)
480       Записывает в GeometryName значение BoneNames[BoneIndex[VertexStart[Gdx]]]
482     Объявляет — int32 GeometryIndex = RenderCollection.StartGeometryGroup(GeometryName);
483     Вызывает RenderCollection.AddSurface(MoveTemp(Vertices), MoveTemp(Tris), MoveTemp(VertexNormals), MoveTemp(VertexColors))
484     Если (BoneWeights && BoneIndices)
486       Вызывает RenderCollection.AddSurfaceBoneWeightsAndIndices(MoveTemp(RenderBoneWeights), MoveTemp(RenderBoneIndices))
488     Вызывает RenderCollection.EndGeometryGroup(GeometryIndex)
```

<a id="sym-131671"></a>

## UE::Dataflow::RenderMeshIndexedGeometryCollection::__anon24802ae10302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 342 · function

```
UE::Dataflow::RenderMeshIndexedGeometryCollection::__anon24802ae10302(FVector3f V)
```

Лямбда AST · строки 342–342

```
342 Захват лямбды — []
342 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-131672"></a>

## UE::Dataflow::RenderMeshIndexedGeometryCollection::__anon24802ae10402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 343 · function

```
UE::Dataflow::RenderMeshIndexedGeometryCollection::__anon24802ae10402(FVector3d V)
```

Лямбда AST · строки 343–343

```
343 Захват лямбды — []
343 Возвращает FVector3f(V.X, V.Y, V.Z)
```

<a id="sym-131673"></a>

## UE::Dataflow::RenderGeometryCollectionUV

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 493 · function

```
void UE::Dataflow::RenderGeometryCollectionUV(GeometryCollection::Facades::FRenderingFacade & RenderCollection,const UE::Dataflow::FGraphRenderingState & State,TArray<FLinearColor> * VertexColorOverride=nullptr)
```

AST · строки 493–554

```
495 Объявляет — const TArray<FName>& RenderOutputs = State.GetRenderOutputs();
496 Если (RenderOutputs.Num() == 0)
498   Завершает вызов без значения
500 Объявляет — const FName PrimaryOutput = RenderOutputs[0];
501 Объявляет — const FName UVChannelOutput = (RenderOutputs.Num() > 1)? RenderOutputs[1]: NAME_None;
503 Объявляет — const FManagedArrayCollection Default;
504 Объявляет — const FManagedArrayCollection& Collection = State.GetValue<FManagedArrayCollection>(PrimaryOutput, Default);
506 Объявляет — const int32 DefaultUVChannel = 0;
507 Объявляет — int32 UVChannel = (UVChannelOutput.IsNone())? DefaultUVChannel: State.GetValue<int32>(UVChannelOutput, DefaultUVChannel);
509 Объявляет — const GeometryCollection::Facades::FCollectionUVFacade UVFacade(Collection);
510 Если (!UVFacade.IsValid())
512   Завершает вызов без значения
514 Если (UVFacade.FindUVLayer(UVChannel) == nullptr)
516   Записывает в UVChannel значение 0
519 Объявляет — const GeometryCollection::Facades::FCollectionMeshFacade MeshFacade(Collection);
520 Если (!MeshFacade.IndicesAttribute.IsValid())
522   Завершает вызов без значения
525 Объявляет — TArray<FIntVector> Triangles;
526 Вызывает Triangles.Reserve(MeshFacade.IndicesAttribute.Num())
527 Цикл — for (int32 TriangleIdx = 0; TriangleIdx < MeshFacade.IndicesAttribute.Num(); ++TriangleIdx)
529   Объявляет — const bool IsVisible = (MeshFacade.VisibleAttribute.IsValid()) ? MeshFacade.VisibleAttribute.Get()[TriangleIdx] : true;
530   Если (IsVisible)
532     Вызывает Triangles.Add(MeshFacade.IndicesAttribute[TriangleIdx])
536 Объявляет — const TManagedArray<FVector2f>& UVs = UVFacade.GetUVLayer(UVChannel);
537 Объявляет — TArray<FVector3f> UVVertices;
538 Вызывает UVVertices.Reserve(UVs.Num())
539 Цикл — for (int32 UvIdx = 0; UvIdx < UVs.Num(); ++UvIdx)
541   Объявляет — const FVector2f& Uv = UVs[UvIdx];
542   Вызывает UVVertices.Add(FVector3f(Uv.X, Uv.Y, 0.f))
545 Объявляет — TArray<FVector3f> VertexNormals;
546 Вызывает VertexNormals.Init(FVector3f(0.0, 0.0, 1.0), UVVertices.Num())
548 Объявляет — TArray<FLinearColor> VertexColors;
549 Вызывает VertexColors.Init(FLinearColor(0, 0, 0, 0), UVVertices.Num())
551 Объявляет — const int32 GeometryIndex = RenderCollection.StartGeometryGroup(FGeometryCollection::GeometryGroup.ToString());
552 Вызывает RenderCollection.AddSurface(MoveTemp(UVVertices), MoveTemp(Triangles), MoveTemp(VertexNormals), MoveTemp(VertexColors))
553 Вызывает RenderCollection.EndGeometryGroup(GeometryIndex)
```

<a id="sym-131674"></a>

## UE::Dataflow::FGeometryCollectionSurfaceRenderCallbacks::GetRenderKey

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 558 · function

```
UE::Dataflow::FRenderKey UE::Dataflow::FGeometryCollectionSurfaceRenderCallbacks::GetRenderKey() const
```

AST · строки 558–561

```
560 Возвращает { "SurfaceRender", FGeometryCollection::StaticType() }
```

<a id="sym-131675"></a>

## UE::Dataflow::FGeometryCollectionSurfaceRenderCallbacks::CanRender

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 563 · function

```
bool UE::Dataflow::FGeometryCollectionSurfaceRenderCallbacks::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

AST · строки 563–566

```
565 Возвращает (ViewMode.GetName() == FDataflowConstruction3DViewMode::Name || ViewMode.GetName() == FDataflowConstructionUVViewMode::Name)
```

<a id="sym-131676"></a>

## UE::Dataflow::FGeometryCollectionSurfaceRenderCallbacks::Render

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 568 · function

```
void UE::Dataflow::FGeometryCollectionSurfaceRenderCallbacks::Render(GeometryCollection::Facades::FRenderingFacade & RenderCollection,const FGraphRenderingState & State)
```

AST · строки 568–607

```
570 Если (State.GetRenderOutputs().Num())
572   Объявляет — FManagedArrayCollection Default;
573   Объявляет — FName PrimaryOutput = State.GetRenderOutputs()[0];
574   Объявляет — const FManagedArrayCollection& Collection = State.GetValue<FManagedArrayCollection>(PrimaryOutput, Default);
576   Объявляет — const bool bFoundIndices = Collection.FindAttributeTyped<FIntVector>("Indices", FGeometryCollection::FacesGroup) != nullptr;
577   Объявляет — const bool bFoundVertices = Collection.FindAttributeTyped<FVector3f>("Vertex", FGeometryCollection::VerticesGroup) != nullptr;
578   Объявляет — const bool bFoundTransforms = Collection.FindAttributeTyped<FTransform3f>(FTransformCollection::TransformAttribute, FTransformCollection::TransformGroup) != nullptr;
579   Объявляет — const bool bFoundBoneMap = Collection.FindAttributeTyped<int32>("BoneMap", FGeometryCollection::VerticesGroup) != nullptr;
580   Объявляет — const bool bFoundParents = Collection.FindAttributeTyped<int32>(FTransformCollection::ParentAttribute, FTransformCollection::TransformGroup) != nullptr;
581   Объявляет — bool bFoundRenderData = bFoundIndices && bFoundVertices && bFoundTransforms && bFoundBoneMap && bFoundParents && Collection.NumElements(FTransformCollection::TransformGroup) > 0;
584   Объявляет — const bool bFoundVertexStart = Collection.FindAttributeTyped<int32>("VertexStart", FGeometryCollection::GeometryGroup) != nullptr;
585   Объявляет — const bool bFoundVertexCount = Collection.FindAttributeTyped<int32>("VertexCount", FGeometryCollection::GeometryGroup) != nullptr;
586   Объявляет — const bool bFoundFaceStart = Collection.FindAttributeTyped<int32>("FaceStart", FGeometryCollection::GeometryGroup) != nullptr;
587   Объявляет — const bool bFoundFaceCount = Collection.FindAttributeTyped<int32>("FaceCount", FGeometryCollection::GeometryGroup) != nullptr;
588   Объявляет — bool bFoundGeometryAttributes = bFoundVertexStart && bFoundVertexCount && bFoundFaceStart && bFoundFaceCount && Collection.NumElements(FGeometryCollection::GeometryGroup) > 0;
591   Если (State.GetViewMode().GetName() == Dataflow::FDataflowConstruction3DViewMode::Name)
593     Если (bFoundRenderData && bFoundGeometryAttributes)
595       Вызывает RenderMeshIndexedGeometryCollection(RenderCollection, State)
597     Иначе
597       Если (bFoundRenderData)
599         Вызывает RenderBasicGeometryCollection(RenderCollection, State)
602   Иначе
602     Если (State.GetViewMode().GetName() == Dataflow::FDataflowConstructionUVViewMode::Name)
604       Вызывает RenderGeometryCollectionUV(RenderCollection, State)
```

<a id="sym-131677"></a>

## UE::Dataflow::FGeometryCollectionSurfaceWeightsRenderCallbacks::GetRenderKey

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 613 · function

```
UE::Dataflow::FRenderKey UE::Dataflow::FGeometryCollectionSurfaceWeightsRenderCallbacks::GetRenderKey() const
```

AST · строки 613–616

```
615 Возвращает { "SurfaceWeightsRender", FGeometryCollection::StaticType() }
```

<a id="sym-131678"></a>

## UE::Dataflow::FGeometryCollectionSurfaceWeightsRenderCallbacks::CanRender

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 618 · function

```
bool UE::Dataflow::FGeometryCollectionSurfaceWeightsRenderCallbacks::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

AST · строки 618–621

```
620 Возвращает (ViewMode.GetName() == FDataflowConstruction3DViewMode::Name)
```

<a id="sym-131679"></a>

## UE::Dataflow::FGeometryCollectionSurfaceWeightsRenderCallbacks::Render

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 623 · function

```
void UE::Dataflow::FGeometryCollectionSurfaceWeightsRenderCallbacks::Render(GeometryCollection::Facades::FRenderingFacade & RenderCollection,const FGraphRenderingState & State)
```

AST · строки 623–707

```
625 Если (State.GetRenderOutputs().Num() >= 2)
627   Объявляет — FManagedArrayCollection Default;
628   Объявляет — FName PrimaryOutput = State.GetRenderOutputs()[0];
629   Объявляет — const FManagedArrayCollection& Collection = State.GetValue<FManagedArrayCollection>(PrimaryOutput, Default);
631   Объявляет — const bool bFoundIndices = Collection.FindAttributeTyped<FIntVector>("Indices", FGeometryCollection::FacesGroup) != nullptr;
632   Объявляет — const bool bFoundVertices = Collection.FindAttributeTyped<FVector3f>("Vertex", FGeometryCollection::VerticesGroup) != nullptr;
633   Объявляет — const bool bFoundTransforms = Collection.FindAttributeTyped<FTransform3f>(FTransformCollection::TransformAttribute, FTransformCollection::TransformGroup) != nullptr;
634   Объявляет — const bool bFoundBoneMap = Collection.FindAttributeTyped<int32>("BoneMap", FGeometryCollection::VerticesGroup) != nullptr;
635   Объявляет — const bool bFoundParents = Collection.FindAttributeTyped<int32>(FTransformCollection::ParentAttribute, FTransformCollection::TransformGroup) != nullptr;
636   Объявляет — bool bFoundRenderData = bFoundIndices && bFoundVertices && bFoundTransforms && bFoundBoneMap && bFoundParents && Collection.NumElements(FTransformCollection::TransformGroup) > 0;
639   Объявляет — const bool bFoundVertexStart = Collection.FindAttributeTyped<int32>("VertexStart", FGeometryCollection::GeometryGroup) != nullptr;
640   Объявляет — const bool bFoundVertexCount = Collection.FindAttributeTyped<int32>("VertexCount", FGeometryCollection::GeometryGroup) != nullptr;
641   Объявляет — const bool bFoundFaceStart = Collection.FindAttributeTyped<int32>("FaceStart", FGeometryCollection::GeometryGroup) != nullptr;
642   Объявляет — const bool bFoundFaceCount = Collection.FindAttributeTyped<int32>("FaceCount", FGeometryCollection::GeometryGroup) != nullptr;
643   Объявляет — bool bFoundGeometryAttributes = bFoundVertexStart && bFoundVertexCount && bFoundFaceStart && bFoundFaceCount && Collection.NumElements(FGeometryCollection::GeometryGroup) > 0;
646   Объявляет — FCollectionAttributeKey DefaultKey;
647   Объявляет — FName SecondaryOutput = State.GetRenderOutputs()[1];
648   Объявляет — const FCollectionAttributeKey& AttributeKey = State.GetValue<FCollectionAttributeKey>(SecondaryOutput, DefaultKey);
650   Объявляет — const bool bFoundVertexColor = Collection.FindAttributeTyped<FLinearColor>("Color", FGeometryCollection::VerticesGroup) != nullptr;
651   Объявляет — const bool bFoundFloatScalar = Collection.FindAttributeTyped<float>(FName(AttributeKey.Attribute), FName(AttributeKey.Group)) != nullptr;
652   Объявляет — bool bFoundVertexScalarAndColors = bFoundVertexColor && bFoundFloatScalar && AttributeKey.Group.Equals(FGeometryCollection::VerticesGroup.ToString());
654   Объявляет — TArray<FLinearColor>* Colors = nullptr;
655   Если (bFoundVertexScalarAndColors)
657     Объявляет — auto RangeValue = [](const TManagedArray<float>* FloatArray) { float Min = FLT_MAX; float Max = -FLT_MAX; for (int i = 0; i < FloatArray->Num(); i++) { Min = FMath::Min(Min, (*FloatArray)[i]); Max = FMath::Max(Max, (*FloatArray)[i]); } return TPair<float, float>(Min, Max); };
668     Объявляет — const TManagedArray<float>* FloatArray = Collection.FindAttributeTyped<float>(FName(AttributeKey.Attribute), FName(AttributeKey.Group));
669     Если (FloatArray && FloatArray->Num())
671       Записывает в Colors значение new TArray<FLinearColor>()
672       Вызывает Colors->AddUninitialized(FloatArray->Num())
674       Объявляет — TPair<float, float> Range = RangeValue(FloatArray);
675       Объявляет — float Delta = FMath::Abs(Range.Get<1>() - Range.Get<0>());
676       Если (Delta > FLT_EPSILON)
678         Цикл — for (int32 VertexIdx = 0; VertexIdx < FloatArray->Num(); ++VertexIdx)
680           Записывает в (*Colors)[VertexIdx] значение FLinearColor::White * ((*FloatArray)[VertexIdx] - Range.Get<0>()) / Delta
683       Иначе
685         Цикл — for (int32 VertexIdx = 0; VertexIdx < FloatArray->Num(); ++VertexIdx)
687           Записывает в (*Colors)[VertexIdx] значение FLinearColor::Black
693   Если (bFoundRenderData && bFoundGeometryAttributes)
695     Вызывает RenderMeshIndexedGeometryCollection(RenderCollection, State, Colors)
697   Иначе
697     Если (bFoundRenderData)
699       Вызывает RenderBasicGeometryCollection(RenderCollection, State, Colors)
702   Если (Colors)
704     Операция — delete Colors
```

<a id="sym-131680"></a>

## UE::Dataflow::FGeometryCollectionSurfaceWeightsRenderCallbacks::Render::__anon24802ae10502

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 658 · function

```
UE::Dataflow::FGeometryCollectionSurfaceWeightsRenderCallbacks::Render::__anon24802ae10502(const TManagedArray<float>* FloatArray)
```

Лямбда AST · строки 658–666

```
657 Захват лямбды — []
659 Объявляет — float Min = FLT_MAX;
660 Объявляет — float Max = -FLT_MAX;
661 Цикл — for (int i = 0; i < FloatArray->Num(); i++)
662   Записывает в Min значение FMath::Min(Min, (*FloatArray)[i])
663   Записывает в Max значение FMath::Max(Max, (*FloatArray)[i])
665 Возвращает TPair<float, float>(Min, Max)
```

<a id="sym-131681"></a>

## UE::Dataflow::FDynamicMesh3SurfaceRenderCallbacks::GetRenderKey

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 712 · function

```
UE::Dataflow::FRenderKey UE::Dataflow::FDynamicMesh3SurfaceRenderCallbacks::GetRenderKey() const
```

AST · строки 712–715

```
714 Возвращает { "SurfaceRender", FName("FDynamicMesh3") }
```

<a id="sym-131682"></a>

## UE::Dataflow::FDynamicMesh3SurfaceRenderCallbacks::CanRender

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 717 · function

```
bool UE::Dataflow::FDynamicMesh3SurfaceRenderCallbacks::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

AST · строки 717–720

```
719 Возвращает (ViewMode.GetName() == FDataflowConstruction3DViewMode::Name)
```

<a id="sym-131683"></a>

## UE::Dataflow::FDynamicMesh3SurfaceRenderCallbacks::Render

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 722 · function

```
void UE::Dataflow::FDynamicMesh3SurfaceRenderCallbacks::Render(GeometryCollection::Facades::FRenderingFacade & RenderCollection,const FGraphRenderingState & State)
```

AST · строки 722–743

```
724 Если (State.GetRenderOutputs().Num())
726   Объявляет — FName PrimaryOutput = State.GetRenderOutputs()[0];
728   Объявляет — TObjectPtr<UDynamicMesh> Default;
729   Если (const TObjectPtr<UDynamicMesh> Mesh = State.GetValue<TObjectPtr<UDynamicMesh>>(PrimaryOutput, Default))
731     Объявляет — const UE::Geometry::FDynamicMesh3& DynamicMesh = Mesh->GetMeshRef();
733     Объявляет — TArray<TObjectPtr<UMaterialInterface>> Materials;
734     Если (State.GetRenderOutputs().IsValidIndex(1))
736       Объявляет — TArray<TObjectPtr<UMaterialInterface>> MaterialsDefault;
737       Записывает в Materials значение State.GetValue<TArray<TObjectPtr<UMaterialInterface>>>(State.GetRenderOutputs()[1], MaterialsDefault)
740     Вызывает Private::RenderDynamicMesh(RenderCollection, State.GetGuid().ToString(), DynamicMesh, Materials)
```

<a id="sym-131684"></a>

## UE::Dataflow::FDataflowMeshSurfaceRenderCallbacks::GetRenderKey

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 749 · function

```
UE::Dataflow::FRenderKey UE::Dataflow::FDataflowMeshSurfaceRenderCallbacks::GetRenderKey() const
```

AST · строки 749–752

```
751 Возвращает { "SurfaceRender", FName("UDataflowMesh") }
```

<a id="sym-131685"></a>

## UE::Dataflow::FDataflowMeshSurfaceRenderCallbacks::CanRender

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 754 · function

```
bool UE::Dataflow::FDataflowMeshSurfaceRenderCallbacks::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

AST · строки 754–757

```
756 Возвращает (ViewMode.GetName() == FDataflowConstruction3DViewMode::Name || ViewMode.GetName() == FDataflowConstructionUVViewMode::Name)
```

<a id="sym-131686"></a>

## UE::Dataflow::FDataflowMeshSurfaceRenderCallbacks::Render

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 759 · function

```
void UE::Dataflow::FDataflowMeshSurfaceRenderCallbacks::Render(GeometryCollection::Facades::FRenderingFacade & RenderCollection,const FGraphRenderingState & State)
```

AST · строки 759–796

```
761 Если (State.GetRenderOutputs().Num())
763   Объявляет — const TArray<FName>& RenderOutputs = State.GetRenderOutputs();
764   Если (RenderOutputs.Num() == 0)
766     Завершает вызов без значения
768   Объявляет — FName PrimaryOutput = State.GetRenderOutputs()[0];
770   Объявляет — TObjectPtr<UDataflowMesh> Default;
771   Если (const TObjectPtr<UDataflowMesh> Mesh = State.GetValue(PrimaryOutput, Default))
773     Если (const UE::Geometry::FDynamicMesh3* const DynamicMesh = Mesh->GetDynamicMesh())
775       Если (State.GetViewMode().GetName() == Dataflow::FDataflowConstruction3DViewMode::Name)
777         Вызывает Private::RenderDynamicMesh(RenderCollection, State.GetGuid().ToString(), *DynamicMesh, Mesh->GetMaterials())
779       Иначе
779         Если (State.GetViewMode().GetName() == Dataflow::FDataflowConstructionUVViewMode::Name)
781           Если (DynamicMesh->HasAttributes())
783             Объявляет — const FName UVChannelOutput = (RenderOutputs.Num() > 1) ? RenderOutputs[1] : NAME_None;
784             Объявляет — const int32 DefaultUVChannel = 0;
785             Объявляет — const int32 UVChannel = (UVChannelOutput.IsNone()) ? DefaultUVChannel : State.GetValue<int32>(UVChannelOutput, DefaultUVChannel);
787             Если (DynamicMesh->Attributes()->NumUVLayers() > UVChannel)
789               Вызывает Private::RenderDynamicMeshUV(RenderCollection, State.GetGuid().ToString(), *DynamicMesh, UVChannel)
```

<a id="sym-131687"></a>

## UE::Dataflow::FBoxSurfaceRenderCallbacks::GetRenderKey

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 801 · function

```
UE::Dataflow::FRenderKey UE::Dataflow::FBoxSurfaceRenderCallbacks::GetRenderKey() const
```

AST · строки 801–804

```
803 Возвращает { "SurfaceRender", FName("FBox") }
```

<a id="sym-131688"></a>

## UE::Dataflow::FBoxSurfaceRenderCallbacks::CanRender

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 806 · function

```
bool UE::Dataflow::FBoxSurfaceRenderCallbacks::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

AST · строки 806–809

```
808 Возвращает (ViewMode.GetName() == FDataflowConstruction3DViewMode::Name)
```

<a id="sym-131689"></a>

## UE::Dataflow::FBoxSurfaceRenderCallbacks::Render

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 811 · function

```
void UE::Dataflow::FBoxSurfaceRenderCallbacks::Render(GeometryCollection::Facades::FRenderingFacade & RenderCollection,const FGraphRenderingState & State)
```

AST · строки 811–824

```
813 Если (State.GetRenderOutputs().Num())
815   Объявляет — FName PrimaryOutput = State.GetRenderOutputs()[0];
817   Объявляет — FBox Default(ForceInit);
818   Объявляет — const FBox& Box = State.GetValue<FBox>(PrimaryOutput, Default);
820   Объявляет — int32 GeometryIndex = RenderCollection.StartGeometryGroup(State.GetGuid().ToString());
821   Вызывает RenderCollection.AddBox(FVector3f(Box.Min), FVector3f(Box.Max))
822   Вызывает RenderCollection.EndGeometryGroup(GeometryIndex)
```

<a id="sym-131690"></a>

## UE::Dataflow::FBoxesSurfaceRenderCallbacks::GetRenderKey

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 829 · function

```
UE::Dataflow::FRenderKey UE::Dataflow::FBoxesSurfaceRenderCallbacks::GetRenderKey() const
```

AST · строки 829–832

```
831 Возвращает { "BoxesRender", FName("TArray<FBox>") }
```

<a id="sym-131691"></a>

## UE::Dataflow::FBoxesSurfaceRenderCallbacks::CanRender

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 834 · function

```
bool UE::Dataflow::FBoxesSurfaceRenderCallbacks::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

AST · строки 834–837

```
836 Возвращает (ViewMode.GetName() == FDataflowConstruction3DViewMode::Name)
```

<a id="sym-131692"></a>

## UE::Dataflow::FBoxesSurfaceRenderCallbacks::Render

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 839 · function

```
void UE::Dataflow::FBoxesSurfaceRenderCallbacks::Render(GeometryCollection::Facades::FRenderingFacade & RenderCollection,const FGraphRenderingState & State)
```

AST · строки 839–852

```
841 Если (State.GetRenderOutputs().Num())
843   Объявляет — FName PrimaryOutput = State.GetRenderOutputs()[0];
845   Объявляет — TArray<FBox> Default;
846   Объявляет — const TArray<FBox>& Boxes = State.GetValue<TArray<FBox>>(PrimaryOutput, Default);
848   Объявляет — int32 GeometryIndex = RenderCollection.StartGeometryGroup(State.GetGuid().ToString());
849   Вызывает RenderCollection.AddBoxes(Boxes)
850   Вызывает RenderCollection.EndGeometryGroup(GeometryIndex)
```

<a id="sym-131693"></a>

## UE::Dataflow::FSphereSurfaceRenderCallbacks::GetRenderKey

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 857 · function

```
UE::Dataflow::FRenderKey UE::Dataflow::FSphereSurfaceRenderCallbacks::GetRenderKey() const
```

AST · строки 857–860

```
859 Возвращает { "SurfaceRender", FName("FSphere") }
```

<a id="sym-131694"></a>

## UE::Dataflow::FSphereSurfaceRenderCallbacks::CanRender

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 862 · function

```
bool UE::Dataflow::FSphereSurfaceRenderCallbacks::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

AST · строки 862–865

```
864 Возвращает (ViewMode.GetName() == FDataflowConstruction3DViewMode::Name)
```

<a id="sym-131695"></a>

## UE::Dataflow::FSphereSurfaceRenderCallbacks::Render

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 867 · function

```
void UE::Dataflow::FSphereSurfaceRenderCallbacks::Render(GeometryCollection::Facades::FRenderingFacade & RenderCollection,const FGraphRenderingState & State)
```

AST · строки 867–880

```
869 Если (State.GetRenderOutputs().Num())
871   Объявляет — FName PrimaryOutput = State.GetRenderOutputs()[0];
873   Объявляет — FSphere Default(ForceInit);
874   Объявляет — const FSphere& Sphere = State.GetValue<FSphere>(PrimaryOutput, Default);
876   Объявляет — int32 GeometryIndex = RenderCollection.StartGeometryGroup(State.GetGuid().ToString());
877   Вызывает RenderCollection.AddSphere(FVector3f(Sphere.Center), float(Sphere.W), FLinearColor(FDataflowEditorModule::SurfaceColor))
878   Вызывает RenderCollection.EndGeometryGroup(GeometryIndex)
```

<a id="sym-131696"></a>

## UE::Dataflow::FSpheresSurfaceRenderCallbacks::GetRenderKey

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 885 · function

```
UE::Dataflow::FRenderKey UE::Dataflow::FSpheresSurfaceRenderCallbacks::GetRenderKey() const
```

AST · строки 885–888

```
887 Возвращает { "SpheresRender", FName("TArray<FSphere>") }
```

<a id="sym-131697"></a>

## UE::Dataflow::FSpheresSurfaceRenderCallbacks::CanRender

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 890 · function

```
bool UE::Dataflow::FSpheresSurfaceRenderCallbacks::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

AST · строки 890–893

```
892 Возвращает (ViewMode.GetName() == FDataflowConstruction3DViewMode::Name)
```

<a id="sym-131698"></a>

## UE::Dataflow::FSpheresSurfaceRenderCallbacks::Render

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 895 · function

```
void UE::Dataflow::FSpheresSurfaceRenderCallbacks::Render(GeometryCollection::Facades::FRenderingFacade & RenderCollection,const FGraphRenderingState & State)
```

AST · строки 895–908

```
897 Если (State.GetRenderOutputs().Num())
899   Объявляет — FName PrimaryOutput = State.GetRenderOutputs()[0];
901   Объявляет — TArray<FSphere> Default;
902   Объявляет — const TArray<FSphere>& Spheres = State.GetValue<TArray<FSphere>>(PrimaryOutput, Default);
904   Объявляет — int32 GeometryIndex = RenderCollection.StartGeometryGroup(State.GetGuid().ToString());
905   Вызывает RenderCollection.AddSpheres(Spheres, FLinearColor(FDataflowEditorModule::SurfaceColor))
906   Вызывает RenderCollection.EndGeometryGroup(GeometryIndex)
```

<a id="sym-131699"></a>

## UE::Dataflow::FPointRenderCallbacks::GetRenderKey

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 913 · function

```
UE::Dataflow::FRenderKey UE::Dataflow::FPointRenderCallbacks::GetRenderKey() const
```

AST · строки 913–916

```
915 Возвращает { "PointRender", FName("FVector") }
```

<a id="sym-131700"></a>

## UE::Dataflow::FPointRenderCallbacks::CanRender

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 918 · function

```
bool UE::Dataflow::FPointRenderCallbacks::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

AST · строки 918–921

```
920 Возвращает (ViewMode.GetName() == FDataflowConstruction3DViewMode::Name)
```

<a id="sym-131701"></a>

## UE::Dataflow::FPointRenderCallbacks::Render

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 923 · function

```
void UE::Dataflow::FPointRenderCallbacks::Render(GeometryCollection::Facades::FRenderingFacade & RenderCollection,const FGraphRenderingState & State)
```

AST · строки 923–938

```
925 Если (State.GetRenderOutputs().Num())
927   Объявляет — FName PrimaryOutput = State.GetRenderOutputs()[0];
929   Объявляет — FVector Default;
930   Объявляет — const FVector& Point = State.GetValue<FVector>(PrimaryOutput, Default);
934   Объявляет — int32 GeometryIndex = RenderCollection.StartGeometryGroup(State.GetGuid().ToString());
935   Вызывает RenderCollection.AddPoint(FVector3f(Point))
936   Вызывает RenderCollection.EndGeometryGroup(GeometryIndex)
```

<a id="sym-131702"></a>

## UE::Dataflow::FPointsRenderCallbacks::GetRenderKey

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 943 · function

```
UE::Dataflow::FRenderKey UE::Dataflow::FPointsRenderCallbacks::GetRenderKey() const
```

AST · строки 943–946

```
945 Возвращает { "PointsRender", FName("TArray<FVector>") }
```

<a id="sym-131703"></a>

## UE::Dataflow::FPointsRenderCallbacks::CanRender

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 948 · function

```
bool UE::Dataflow::FPointsRenderCallbacks::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

AST · строки 948–951

```
950 Возвращает (ViewMode.GetName() == FDataflowConstruction3DViewMode::Name)
```

<a id="sym-131704"></a>

## UE::Dataflow::FPointsRenderCallbacks::Render

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 953 · function

```
void UE::Dataflow::FPointsRenderCallbacks::Render(GeometryCollection::Facades::FRenderingFacade & RenderCollection,const FGraphRenderingState & State)
```

AST · строки 953–980

```
955 Если (State.GetRenderOutputs().Num())
957   Объявляет — FName PrimaryOutput = State.GetRenderOutputs()[0];
959   Объявляет — TArray<FVector> Default;
960   Объявляет — const TArray<FVector>& Points = State.GetValue<TArray<FVector>>(PrimaryOutput, Default);
962   Объявляет — int32 NumPointsToRender = Points.Num();
963   Если (UE::Dataflow::Private::DataflowPointRenderLimit > -1 && NumPointsToRender > UE::Dataflow::Private::DataflowPointRenderLimit)
965     Вызывает UE_LOGF(LogChaosDataflow, Warning, "Limited the number of points rendered from %d to %d; to see all points, adjust CVAR: p.Dataflow.PointRenderLimit", NumPointsToRender, UE::Dataflow::Private::DataflowPointRenderLimit)
967     Записывает в NumPointsToRender значение UE::Dataflow::Private::DataflowPointRenderLimit
970   Объявляет — TArray<FVector3f> PointsArr;
970   Вызывает PointsArr.AddUninitialized(NumPointsToRender)
971   Цикл — for (int32 Idx = 0; Idx < NumPointsToRender; ++Idx)
973     Записывает в PointsArr[Idx] значение (FVector3f)Points[Idx]
976   Объявляет — int32 GeometryIndex = RenderCollection.StartGeometryGroup(State.GetGuid().ToString());
977   Вызывает RenderCollection.AddPoints(MoveTemp(PointsArr))
978   Вызывает RenderCollection.EndGeometryGroup(GeometryIndex)
```

<a id="sym-131705"></a>

## UE::Dataflow::RenderTetrahedronGeometryCollection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 983 · function

```
void UE::Dataflow::RenderTetrahedronGeometryCollection(GeometryCollection::Facades::FRenderingFacade & RenderCollection,const UE::Dataflow::FGraphRenderingState & State,TArray<FLinearColor> * VertexColorOverride=nullptr)
```

AST · строки 983–1049

```
985 Объявляет — auto ToD = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
986 Объявляет — auto ToF = [](FVector3d V) { return FVector3f(V.X, V.Y, V.Z); };
988 Объявляет — FManagedArrayCollection Default;
989 Объявляет — FName PrimaryOutput = State.GetRenderOutputs()[0];
990 Объявляет — const FManagedArrayCollection& Collection = State.GetValue<FManagedArrayCollection>(PrimaryOutput, Default);
992 Объявляет — const TManagedArray<int32>& BoneIndex = Collection.GetAttribute<int32>("BoneMap", FGeometryCollection::VerticesGroup);
993 Объявляет — const TManagedArray<int32>& Parents = Collection.GetAttribute<int32>(FTransformCollection::ParentAttribute, FTransformCollection::TransformGroup);
994 Объявляет — const TManagedArray<FTransform3f>& Transforms = Collection.GetAttribute<FTransform3f>(FTransformCollection::TransformAttribute, FTransformCollection::TransformGroup);
995 Объявляет — const TManagedArray<FString>& BoneNames = Collection.GetAttribute<FString>("BoneName", FGeometryCollection::TransformGroup);
996 Объявляет — const TManagedArray<FVector3f>& Vertex = Collection.GetAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup);
997 Объявляет — const TManagedArray<int32>& VertexStart = Collection.GetAttribute<int32>("VertexStart", FGeometryCollection::GeometryGroup);
998 Объявляет — const TManagedArray<int32>& VertexCount = Collection.GetAttribute<int32>("VertexCount", FGeometryCollection::GeometryGroup);
999 Объявляет — const TManagedArray<int32>& TetrahedronStart = Collection.GetAttribute<int32>("TetrahedronStart", FGeometryCollection::GeometryGroup);
1000 Объявляет — const TManagedArray<int32>& TetrahedronCount = Collection.GetAttribute<int32>("TetrahedronCount", FGeometryCollection::GeometryGroup);
1001 Объявляет — const TManagedArray<FIntVector4>& Tetrahedrons = Collection.GetAttribute<FIntVector4>("Tetrahedron", "Tetrahedral");
1002 Объявляет — const TManagedArray<int32>& GeometryToTransformIndex = Collection.GetAttribute<int32>("TransformIndex", FGeometryCollection::GeometryGroup);
1004 Объявляет — TArray<FTransform> RootSpaceTransforms;
1005 Вызывает GeometryCollectionAlgo::GlobalMatrices(Transforms, Parents, RootSpaceTransforms)
1007 Цикл — for (int GeometryIdx = 0; GeometryIdx < Collection.NumElements(FGeometryCollection::GeometryGroup); GeometryIdx++)
1009   Объявляет — TArray<FVector3f> VerticesInCollectionSpace;
1009   Вызывает VerticesInCollectionSpace.AddUninitialized(VertexCount[GeometryIdx])
1010   Объявляет — TArray<FVector3f> SplitVertices;
1012   Объявляет — const int32 TransformIndex = GeometryToTransformIndex[GeometryIdx];
1015   Объявляет — const int32 GlobalVertexOffset = VertexStart[GeometryIdx];
1016   Цикл — for (int32 LocalVertexIdx = 0; LocalVertexIdx < VertexCount[GeometryIdx]; ++LocalVertexIdx)
1018     Записывает в VerticesInCollectionSpace[LocalVertexIdx] значение ToF(RootSpaceTransforms[TransformIndex].TransformPosition(ToD(Vertex[GlobalVertexOffset + LocalVertexIdx])))
1021   Объявляет — TArray<FIntVector4> Tetras;
1021   Вызывает Tetras.AddUninitialized(TetrahedronCount[GeometryIdx])
1023   Объявляет — const int32 GlobalTetrahedronOffset = TetrahedronStart[GeometryIdx];
1024   Цикл — for (int32 LocalTetrahedronIdx = 0; LocalTetrahedronIdx < TetrahedronCount[GeometryIdx]; ++LocalTetrahedronIdx)
1026     Объявляет — const FIntVector4& Tetra = Tetrahedrons[GlobalTetrahedronOffset + LocalTetrahedronIdx];
1027     Объявляет — const int32 VtxStart = SplitVertices.Num();
1029     Вызывает SplitVertices.Add(VerticesInCollectionSpace[Tetra[0] - GlobalVertexOffset])
1030     Вызывает SplitVertices.Add(VerticesInCollectionSpace[Tetra[1] - GlobalVertexOffset])
1031     Вызывает SplitVertices.Add(VerticesInCollectionSpace[Tetra[2] - GlobalVertexOffset])
1032     Вызывает SplitVertices.Add(VerticesInCollectionSpace[Tetra[3] - GlobalVertexOffset])
1034     Записывает в Tetras[LocalTetrahedronIdx] значение { VtxStart, VtxStart + 1, VtxStart + 2, VtxStart + 3 }
1037   Если (SplitVertices.Num() && Tetras.Num())
1039     Объявляет — FString GeometryName = State.GetGuid().ToString();
1039     Вызывает GeometryName.AppendChar('.').AppendInt(GeometryIdx)
1040     Если (BoneIndex[VertexStart[GeometryIdx]] != INDEX_NONE)
1042       Записывает в GeometryName значение BoneNames[BoneIndex[VertexStart[GeometryIdx]]]
1044     Объявляет — int32 GeometryIndex = RenderCollection.StartGeometryGroup(GeometryName);
1045     Вызывает RenderCollection.AddTetrahedrons(MoveTemp(SplitVertices), MoveTemp(Tetras))
1046     Вызывает RenderCollection.EndGeometryGroup(GeometryIndex)
```

<a id="sym-131706"></a>

## UE::Dataflow::RenderTetrahedronGeometryCollection::__anon24802ae10602

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 985 · function

```
UE::Dataflow::RenderTetrahedronGeometryCollection::__anon24802ae10602(FVector3f V)
```

Лямбда AST · строки 985–985

```
985 Захват лямбды — []
985 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-131707"></a>

## UE::Dataflow::RenderTetrahedronGeometryCollection::__anon24802ae10702

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 986 · function

```
UE::Dataflow::RenderTetrahedronGeometryCollection::__anon24802ae10702(FVector3d V)
```

Лямбда AST · строки 986–986

```
986 Захват лямбды — []
986 Возвращает FVector3f(V.X, V.Y, V.Z)
```

<a id="sym-131708"></a>

## UE::Dataflow::FGeometryCollectionTetrahedronRenderCallbacks::GetRenderKey

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 1053 · function

```
UE::Dataflow::FRenderKey UE::Dataflow::FGeometryCollectionTetrahedronRenderCallbacks::GetRenderKey() const
```

AST · строки 1053–1056

```
1055 Возвращает { "TetrahedronRender", FGeometryCollection::StaticType() }
```

<a id="sym-131709"></a>

## UE::Dataflow::FGeometryCollectionTetrahedronRenderCallbacks::CanRender

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 1058 · function

```
bool UE::Dataflow::FGeometryCollectionTetrahedronRenderCallbacks::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

AST · строки 1058–1061

```
1060 Возвращает (ViewMode.GetName() == FDataflowConstruction3DViewMode::Name)
```

<a id="sym-131710"></a>

## UE::Dataflow::FGeometryCollectionTetrahedronRenderCallbacks::Render

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 1063 · function

```
void UE::Dataflow::FGeometryCollectionTetrahedronRenderCallbacks::Render(GeometryCollection::Facades::FRenderingFacade & RenderCollection,const FGraphRenderingState & State)
```

AST · строки 1063–1093

```
1065 Если (State.GetRenderOutputs().Num())
1067   Объявляет — FManagedArrayCollection Default;
1068   Объявляет — FName PrimaryOutput = State.GetRenderOutputs()[0];
1069   Объявляет — const FManagedArrayCollection& Collection = State.GetValue<FManagedArrayCollection>(PrimaryOutput, Default);
1071   Объявляет — const bool bFoundIndices = Collection.FindAttributeTyped<FIntVector>("Indices", FGeometryCollection::FacesGroup) != nullptr;
1072   Объявляет — const bool bFoundVertices = Collection.FindAttributeTyped<FVector3f>("Vertex", FGeometryCollection::VerticesGroup) != nullptr;
1073   Объявляет — const bool bFoundTransforms = Collection.FindAttributeTyped<FTransform3f>(FTransformCollection::TransformAttribute, FTransformCollection::TransformGroup) != nullptr;
1074   Объявляет — const bool bFoundBoneMap = Collection.FindAttributeTyped<int32>("BoneMap", FGeometryCollection::VerticesGroup) != nullptr;
1075   Объявляет — const bool bFoundBoneNames = Collection.FindAttributeTyped<FString>("BoneName", FGeometryCollection::TransformGroup) != nullptr;
1076   Объявляет — const bool bFoundParents = Collection.FindAttributeTyped<int32>(FTransformCollection::ParentAttribute, FTransformCollection::TransformGroup) != nullptr;
1077   Объявляет — bool bFoundRenderData = bFoundIndices && bFoundVertices && bFoundTransforms && bFoundBoneMap && bFoundBoneNames && bFoundParents && Collection.NumElements(FTransformCollection::TransformGroup) > 0;
1080   Объявляет — const bool bFoundVertexStart = Collection.FindAttributeTyped<int32>("VertexStart", FGeometryCollection::GeometryGroup) != nullptr;
1081   Объявляет — const bool bFoundVertexCount = Collection.FindAttributeTyped<int32>("VertexCount", FGeometryCollection::GeometryGroup) != nullptr;
1082   Объявляет — const bool bFoundTetrahedronStart = Collection.FindAttributeTyped<int32>("TetrahedronStart", FGeometryCollection::GeometryGroup) != nullptr;
1083   Объявляет — const bool bFoundTetrahedronCount = Collection.FindAttributeTyped<int32>("TetrahedronCount", FGeometryCollection::GeometryGroup) != nullptr;
1084   Объявляет — const bool bFoundTetrahedrons = Collection.FindAttributeTyped<FIntVector4>("Tetrahedron", "Tetrahedral") != nullptr;
1085   Объявляет — bool bFoundGeometryAttributes = bFoundVertexStart && bFoundVertexCount && bFoundTetrahedronStart && bFoundTetrahedronCount && bFoundTetrahedrons && Collection.NumElements(FGeometryCollection::GeometryGroup) > 0;
1088   Если (bFoundRenderData && bFoundGeometryAttributes)
1090     Вызывает RenderTetrahedronGeometryCollection(RenderCollection, State)
```

<a id="sym-131711"></a>

## UE::Dataflow::FFieldVolumeRenderCallbacks::GetRenderKey

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 1098 · function

```
UE::Dataflow::FRenderKey UE::Dataflow::FFieldVolumeRenderCallbacks::GetRenderKey() const
```

AST · строки 1098–1101

```
1100 Возвращает { "VolumeRender", FFieldCollection::StaticType() }
```

<a id="sym-131712"></a>

## UE::Dataflow::FFieldVolumeRenderCallbacks::CanRender

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 1103 · function

```
bool UE::Dataflow::FFieldVolumeRenderCallbacks::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

AST · строки 1103–1106

```
1105 Возвращает (ViewMode.GetName() == FDataflowConstruction3DViewMode::Name)
```

<a id="sym-131713"></a>

## UE::Dataflow::FFieldVolumeRenderCallbacks::Render

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 1108 · function

```
void UE::Dataflow::FFieldVolumeRenderCallbacks::Render(GeometryCollection::Facades::FRenderingFacade & RenderCollection,const FGraphRenderingState & State)
```

AST · строки 1108–1153

```
1110 Если (State.GetRenderOutputs().Num())
1112   Объявляет — FName PrimaryOutput = State.GetRenderOutputs()[0];
1113   Объявляет — FFieldCollection Default;
1114   Объявляет — const FFieldCollection& Collection = State.GetValue<FFieldCollection>(PrimaryOutput, Default);
1115   Объявляет — TArray<TPair<FVector3f, FVector3f>> VectorField = Collection.GetVectorField();
1116   Объявляет — TArray<FLinearColor> VertexColors = Collection.GetVectorColor();
1117   Объявляет — const int32 NumVertices = 3 * VectorField.Num();
1118   Объявляет — const int32 NumTriangles = VectorField.Num();
1120   Объявляет — TArray<FVector3f> Vertices;
1120   Вызывает Vertices.AddUninitialized(NumVertices)
1121   Объявляет — TArray<FIntVector> Tris;
1121   Вызывает Tris.AddUninitialized(NumTriangles)
1122   Объявляет — TArray<FVector3f> VertexNormals;
1122   Вызывает VertexNormals.AddUninitialized(NumVertices)
1124   Цикл — for (int32 i = 0; i < VectorField.Num(); i++)
1127     Объявляет — FVector3f Dir = VectorField[i].Value - VectorField[i].Key;
1128     Объявляет — FVector3f OrthogonalDir;
1129     Если (Dir[1] < UE_SMALL_NUMBER && Dir[2] < UE_SMALL_NUMBER && Dir[0] > UE_SMALL_NUMBER)
1131       Записывает в OrthogonalDir значение FVector3f(0, 0, 1)
1133     Иначе
1135       Объявляет — FVector3f DirAdd = Dir;
1136       Обновляет DirAdd.X операцией += с 1.f
1137       Записывает в OrthogonalDir значение (Dir ^ DirAdd).GetSafeNormal()
1139     Записывает в Tris[i] значение FIntVector(3*i, 3*i+1, 3*i+2)
1140     Записывает в Vertices[3*i] значение VectorField[i].Key
1141     Записывает в Vertices[3*i+1] значение VectorField[i].Value
1142     Записывает в Vertices[3*i+2] значение VectorField[i].Key + float(0.1) * Dir.Size() * OrthogonalDir
1143     Объявляет — FVector3f TriangleNormal = (OrthogonalDir ^ Dir).GetSafeNormal();
1144     Записывает в VertexNormals[3*i] значение TriangleNormal
1145     Записывает в VertexNormals[3*i+1] значение TriangleNormal
1146     Записывает в VertexNormals[3*i+2] значение TriangleNormal
1149   Объявляет — int32 GeometryIndex = RenderCollection.StartGeometryGroup(State.GetGuid().ToString());
1150   Вызывает RenderCollection.AddSurface(MoveTemp(Vertices), MoveTemp(Tris), MoveTemp(VertexNormals), MoveTemp(VertexColors))
1151   Вызывает RenderCollection.EndGeometryGroup(GeometryIndex)
```

<a id="sym-131714"></a>

## UE::Dataflow::RenderingCallbacks

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.cpp, строка 1156 · function

```
void UE::Dataflow::RenderingCallbacks()
```

AST · строки 1156–1172

```
1158 Объявляет — using namespace UE::Dataflow;
1160 Вызывает FRenderingFactory::GetInstance()->RegisterCallbacks(MakeUnique<FGeometryCollectionSurfaceRenderCallbacks>())
1161 Вызывает FRenderingFactory::GetInstance()->RegisterCallbacks(MakeUnique<FGeometryCollectionSurfaceWeightsRenderCallbacks>())
1162 Вызывает FRenderingFactory::GetInstance()->RegisterCallbacks(MakeUnique<FDynamicMesh3SurfaceRenderCallbacks>())
1163 Вызывает FRenderingFactory::GetInstance()->RegisterCallbacks(MakeUnique<FDataflowMeshSurfaceRenderCallbacks>())
1164 Вызывает FRenderingFactory::GetInstance()->RegisterCallbacks(MakeUnique<FBoxSurfaceRenderCallbacks>())
1165 Вызывает FRenderingFactory::GetInstance()->RegisterCallbacks(MakeUnique<FBoxesSurfaceRenderCallbacks>())
1166 Вызывает FRenderingFactory::GetInstance()->RegisterCallbacks(MakeUnique<FSphereSurfaceRenderCallbacks>())
1167 Вызывает FRenderingFactory::GetInstance()->RegisterCallbacks(MakeUnique<FSpheresSurfaceRenderCallbacks>())
1168 Вызывает FRenderingFactory::GetInstance()->RegisterCallbacks(MakeUnique<FPointRenderCallbacks>())
1169 Вызывает FRenderingFactory::GetInstance()->RegisterCallbacks(MakeUnique<FPointsRenderCallbacks>())
1170 Вызывает FRenderingFactory::GetInstance()->RegisterCallbacks(MakeUnique<FGeometryCollectionTetrahedronRenderCallbacks>())
1171 Вызывает FRenderingFactory::GetInstance()->RegisterCallbacks(MakeUnique<FFieldVolumeRenderCallbacks>())
```

<a id="sym-131715"></a>

## UE::Dataflow::RenderingCallbacks

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowEngineRendering.h, строка 13 · prototype

```
void UE::Dataflow::RenderingCallbacks()
```

[Разбор связанной реализации](symbols-0132.md#sym-131714)

Комментарий исходника

```
Rendering callbacks for the Dataflow Rendering Factory
```

<a id="sym-131716"></a>

## FGeometryCollectionFacesTreeItem::GenerateContextMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 19 · function

```
void FGeometryCollectionFacesTreeItem::GenerateContextMenu(UToolMenu * Menu,SFacesOutliner & Outliner)
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-131717"></a>

## FGeometryCollectionFacesTreeItemGeometry::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 25 · function

```
TSharedRef<ITableRow> FGeometryCollectionFacesTreeItemGeometry::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bNoExtraColumn)
```

AST · строки 25–65

```
27 Объявляет — FString NumVertsString = "";
28 Объявляет — FString NumFacesString = "";
29 Объявляет — FString TransformIdxStr = "";
30 Объявляет — FString GeometryIdxStr = "";
31 Объявляет — FString BoneNameStr = "";
33 Если (Collection.IsValid() && Collection->HasAttribute("TransformIndex", FGeometryCollection::GeometryGroup) && Collection->HasAttribute("TransformToGeometryIndex", FGeometryCollection::TransformGroup) && Collection->HasAttribute("VertexCount", FGeometryCollection::GeometryGroup) && Collection->HasAttribute("FaceCount", FGeometryCollection::GeometryGroup) && Collection->HasAttribute("BoneName", FGeometryCollection::TransformGroup))
40   Объявляет — const TManagedArray<int32>& TransformIndices = Collection->GetAttribute<int32>("TransformIndex", FGeometryCollection::GeometryGroup);
41   Объявляет — const TManagedArray<int32>& TransformToGeometryIndices = Collection->GetAttribute<int32>("TransformToGeometryIndex", FGeometryCollection::TransformGroup);
42   Объявляет — const TManagedArray<int32>& VertexCounts = Collection->GetAttribute<int32>("VertexCount", FGeometryCollection::GeometryGroup);
43   Объявляет — const TManagedArray<int32>& FaceCounts = Collection->GetAttribute<int32>("FaceCount", FGeometryCollection::GeometryGroup);
44   Объявляет — const TManagedArray<FString>& BoneNames = Collection->GetAttribute<FString>("BoneName", FGeometryCollection::TransformGroup);
46   Объявляет — const int32 TransformIdx = TransformIndices[GeometryIdx];
47   Записывает в TransformIdxStr значение FString::FormatAsNumber(TransformIdx)
49   Записывает в GeometryIdxStr значение FString::FormatAsNumber(GeometryIdx)
51   Объявляет — const int32 NumVerts = VertexCounts[GeometryIdx];
52   Записывает в NumVertsString значение FString::FormatAsNumber(NumVerts)
54   Объявляет — const int32 NumFaces = FaceCounts[GeometryIdx];
55   Записывает в NumFacesString значение FString::FormatAsNumber(NumFaces)
57   Записывает в BoneNameStr значение BoneNames[TransformIdx]
60 Возвращает SNew(STableRow<FGeometryCollectionFacesTreeItemPtr>, InOwnerTable) .Content() [ SNew(STextBlock).Text(FText::FromString("Geometry Idx: " + GeometryIdxStr + "     BoneName: " + BoneNameStr + "     Transform Idx: " + TransformIdxStr + "     Faces: " + NumFacesString + "     Verts: " + NumVertsString)) ]
```

<a id="sym-131718"></a>

## FGeometryCollectionFacesTreeItemGeometry::GetChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 67 · function

```
void FGeometryCollectionFacesTreeItemGeometry::GetChildren(FGeometryCollectionFacesTreeItemList & OutChildren)
```

Выполняет присваивание OutChildren из ChildItems. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в OutChildren значение ChildItems
```

<a id="sym-131719"></a>

## FGeometryCollectionFacesTreeItemGeometry::GetItemFromFaceIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 72 · function

```
FGeometryCollectionFacesTreeItemPtr FGeometryCollectionFacesTreeItemGeometry::GetItemFromFaceIndex(int32 InFaceIndex) const
```

Возвращает результат ItemsByFaceIndex.FindRef с аргументами InFaceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает ItemsByFaceIndex.FindRef(InFaceIndex)
```

<a id="sym-131720"></a>

## FGeometryCollectionFacesTreeItemGeometry::GetChildrenForFace

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 77 · function

```
void FGeometryCollectionFacesTreeItemGeometry::GetChildrenForFace(FGeometryCollectionFacesTreeItemFace & FaceItem,FGeometryCollectionFacesTreeItemList & OutChildren) const
```

AST · строки 77–83

```
79 Если (!Collection.IsValid())
81   Завершает вызов без значения
```

<a id="sym-131721"></a>

## FGeometryCollectionFacesTreeItemGeometry::HasChildrenForFace

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 85 · function

```
bool FGeometryCollectionFacesTreeItemGeometry::HasChildrenForFace(const FGeometryCollectionFacesTreeItemFace & FaceItem) const
```

AST · строки 85–93

```
87 Если (!Collection.IsValid())
89   Возвращает false
92 Возвращает false
```

<a id="sym-131722"></a>

## FGeometryCollectionFacesTreeItemGeometry::ExpandAll

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 95 · function

```
void FGeometryCollectionFacesTreeItemGeometry::ExpandAll()
```

AST · строки 95–103

```
97 Вызывает TreeView->SetItemExpansion(AsShared(), true)
99 Перебор — for (const auto& Elem : ItemsByFaceIndex)
101   Вызывает TreeView->SetItemExpansion(Elem.Value, true)
```

<a id="sym-131723"></a>

## FGeometryCollectionFacesTreeItemGeometry::RegenerateChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 105 · function

```
void FGeometryCollectionFacesTreeItemGeometry::RegenerateChildren()
```

AST · строки 105–139

```
107 Если (Collection.IsValid())
109   Вызывает ItemsByFaceIndex.Empty()
110   Вызывает ChildItems.Empty()
112   Если (Collection.IsValid() && Collection->HasAttribute("FaceStart", FGeometryCollection::GeometryGroup) && Collection->HasAttribute("FaceCount", FGeometryCollection::GeometryGroup))
116     Объявляет — const TManagedArray<int32>& FaceStarts = Collection->GetAttribute<int32>("FaceStart", FGeometryCollection::GeometryGroup);
117     Объявляет — const TManagedArray<int32>& FaceCounts = Collection->GetAttribute<int32>("FaceCount", FGeometryCollection::GeometryGroup);
119     Объявляет — const int32 FaceStart = FaceStarts[GeometryIdx];
120     Объявляет — const int32 FaceCount = FaceCounts[GeometryIdx];
122     Записывает в RootIndex значение FGeometryCollection::Invalid
124     Вызывает ItemsByFaceIndex.Reserve(FaceCount)
125     Вызывает ChildItems.Reserve(FaceCount)
128     Цикл — for (int32 Index = 0; Index < FaceCount; ++Index)
130       Объявляет — const int32 FaceIndex = FaceStart + Index;
132       Объявляет — TSharedRef<FGeometryCollectionFacesTreeItemFace> NewItem = MakeShared<FGeometryCollectionFacesTreeItemFace>(FaceIndex, this);
134       Вызывает ChildItems.Add(NewItem)
135       Вызывает ItemsByFaceIndex.Add(FaceIndex, NewItem)
```

<a id="sym-131724"></a>

## FGeometryCollectionFacesTreeItemGeometry::RequestTreeRefresh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 141 · function

```
void FGeometryCollectionFacesTreeItemGeometry::RequestTreeRefresh()
```

AST · строки 141–147

```
143 Если (TreeView.IsValid())
145   Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-131725"></a>

## FGeometryCollectionFacesTreeItemGeometry::FilterBoneIndex

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 149 · function

```
bool FGeometryCollectionFacesTreeItemGeometry::FilterBoneIndex(int32 BoneIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 149–152

```
151 Возвращает true
```

<a id="sym-131726"></a>

## FGeometryCollectionFacesTreeItemGeometry::IsValid

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 154 · function

```
bool FGeometryCollectionFacesTreeItemGeometry::IsValid() const
```

AST · строки 154–167

```
156 Если (bInvalidated)
158   Возвращает false
161 Если (Collection)
163   Возвращает true
166 Возвращает false
```

<a id="sym-131727"></a>

## FGeometryCollectionFacesTreeItemFace::GetCollection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 172 · function

```
TSharedPtr<const FManagedArrayCollection> FGeometryCollectionFacesTreeItemFace::GetCollection() const
```

AST · строки 172–176

```
174 Вызывает ensure(ParentCollectionItem)
175 Возвращает ParentCollectionItem->GetCollection()
```

<a id="sym-131728"></a>

## FGeometryCollectionFacesTreeItemFace::UpdateItemColorFromCollection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 178 · function

```
void FGeometryCollectionFacesTreeItemFace::UpdateItemColorFromCollection()
```

AST · строки 178–181

```
180 Записывает в ItemColor значение UE::Dataflow::CollectionSpreadSheetHelpers::UpdateItemColorFromCollection(GetCollection(), FGeometryCollection::FacesGroup, GetFaceIndex())
```

<a id="sym-131729"></a>

## FGeometryCollectionFacesTreeItemFace::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 183 · function

```
TSharedRef<ITableRow> FGeometryCollectionFacesTreeItemFace::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bIsPinned)
```

AST · строки 183–190

```
185 Вызывает UpdateItemColorFromCollection()
187 Объявляет — TSharedPtr<const FManagedArrayCollection> Collection = GetCollection();
189 Возвращает SNew(SFacesOutlinerRow, InOwnerTable, SharedThis(this))
```

<a id="sym-131730"></a>

## FGeometryCollectionFacesTreeItemFace::IsValidFace

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 192 · function

```
bool FGeometryCollectionFacesTreeItemFace::IsValidFace() const
```

AST · строки 192–202

```
194 Объявляет — TSharedPtr<const FManagedArrayCollection> Collection = GetCollection();
196 Если (ParentCollectionItem && ParentCollectionItem->IsValid())
198   Возвращает FaceIndex >= 0 && FaceIndex < Collection->NumElements(FGeometryCollection::FacesGroup)
201 Возвращает false
```

<a id="sym-131731"></a>

## FGeometryCollectionFacesTreeItemFace::MakeIndexColumnWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 204 · function

```
TSharedRef<SWidget> FGeometryCollectionFacesTreeItemFace::MakeIndexColumnWidget() const
```

AST · строки 204–214

```
206 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::AsNumber(FaceIndex)) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-131732"></a>

## FGeometryCollectionFacesTreeItemFace::MakeEmptyColumnWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 216 · function

```
TSharedRef<SWidget> FGeometryCollectionFacesTreeItemFace::MakeEmptyColumnWidget() const
```

AST · строки 216–225

```
218 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(12.f, 0.f) [ SNew(STextBlock) .ColorAndOpacity(ItemColor) ]
```

<a id="sym-131733"></a>

## FGeometryCollectionFacesTreeItemFace::GetChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 227 · function

```
void FGeometryCollectionFacesTreeItemFace::GetChildren(FGeometryCollectionFacesTreeItemList & OutChildren)
```

Передаёт управление ParentCollectionItem->GetChildrenForFace с аргументами *this, OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает ParentCollectionItem->GetChildrenForFace(*this, OutChildren)
```

<a id="sym-131734"></a>

## FGeometryCollectionFacesTreeItemFace::HasChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 232 · function

```
bool FGeometryCollectionFacesTreeItemFace::HasChildren() const
```

Возвращает результат ParentCollectionItem->HasChildrenForFace с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает ParentCollectionItem->HasChildrenForFace(*this)
```

<a id="sym-131735"></a>

## SFacesOutlinerRow::GenerateWidgetForColumn

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 239 · function

```
TSharedRef<SWidget> SFacesOutlinerRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 239–273

```
241 Объявляет — TSharedPtr<const FManagedArrayCollection> Collection = Item->GetCollection();
242 Объявляет — FName AttrType = UE::Dataflow::CollectionSpreadSheetHelpers::GetArrayTypeString(Collection->GetAttributeType(ColumnName, FGeometryCollection::FacesGroup));
245 Если (!Item->IsValidFace())
247   Возвращает Item->MakeEmptyColumnWidget()
250 Если (ColumnName == "Index")
252   Объявляет — const TSharedPtr<SWidget> NameWidget = Item->MakeIndexColumnWidget();
253   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) .ShouldDrawWires(true) ] + SHorizontalBox::Slot() [ NameWidget.ToSharedRef() ]
268 Возвращает UE::Dataflow::CollectionSpreadSheetHelpers::MakeColumnWidget(Collection, FGeometryCollection::FacesGroup, ColumnName, Item->GetFaceIndex(), Item->GetItemColor())
```

<a id="sym-131736"></a>

## SFacesOutliner::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 277 · function

```
void SFacesOutliner::Construct(const FArguments & InArgs)
```

AST · строки 277–312

```
279 Записывает в bPerformingSelection значение false
281 Записывает в HeaderRowWidget значение SNew(SHeaderRow) .Visibility(EVisibility::Visible)
285 Вызывает RegenerateHeader()
287 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 3.f)) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(TreeView, STreeView<FGeometryCollectionFacesTreeItemPtr>) .TreeItemsSource(reinterpret_cast<FGeometryCollectionFacesTreeItemList*>(&RootNodes)) .OnSelectionChanged(this, &SFacesOutliner::OnSelectionChanged) .OnGenerateRow(this, &SFacesOutliner::MakeTreeRowWidget) .OnGetChildren(this, &SFacesOutliner::OnGetChildren) .OnContextMenuOpening(this, &SFacesOutliner::OnOpenContextMenu) .AllowInvisibleItemSelection(true) .ShouldStackHierarchyHeaders(true) .OnGeneratePinnedRow(this, &SFacesOutliner::OnGeneratePinnedRowWidget, true) .HighlightParentNodesForSelection(true) .OnSetExpansionRecursive(this, &SFacesOutliner::ExpandRecursive) .HeaderRow(HeaderRowWidget) .ExternalScrollbar(InArgs._ExternalVerticalScrollBar) ] ] ]
```

<a id="sym-131737"></a>

## SFacesOutliner::RegenerateHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 314 · function

```
void SFacesOutliner::RegenerateHeader()
```

AST · строки 314–373

```
316 Объявляет — constexpr int32 CustomColumnWidth = 120;
317 Объявляет — constexpr int32 CWidthMult = 9;
319 Вызывает HeaderRowWidget->ClearColumns()
321 Если (!Collection.IsValid() || Collection->NumElements(FGeometryCollection::FacesGroup) == 0)
323   Завершает вызов без значения
326 Объявляет — TArray<UE::Dataflow::CollectionSpreadSheetHelpers::FAttrInfo> AttrInfo;
329 Вызывает AttrInfo.Add({ "Index", "int32" })
331 Перебор — for (FName Attr : Collection->AttributeNames(FGeometryCollection::FacesGroup))
333   Вызывает AttrInfo.Add({ Attr, UE::Dataflow::CollectionSpreadSheetHelpers::GetArrayTypeString(Collection->GetAttributeType(Attr, FGeometryCollection::FacesGroup)).ToString()})
336 Цикл — for (int32 Idx = 0; Idx < AttrInfo.Num(); ++Idx)
338   Объявляет — int32 ColumnWidth = CustomColumnWidth;
339   Объявляет — const FString ColumnNameStr = AttrInfo[Idx].Name.ToString();
341   Если (ColumnNameStr == "Index")
343     Записывает в ColumnWidth значение CustomColumnWidth
345     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(AttrInfo[Idx].Name) .DefaultLabel(FText::FromName(AttrInfo[Idx].Name)) .ManualWidth(ColumnWidth) .HAlignCell(HAlign_Left) .HAlignHeader(HAlign_Center) .VAlignCell(VAlign_Center))
353   Иначе
355     Объявляет — int32 ColumnNameStrLen = ColumnNameStr.Len() * CWidthMult;
357     Если (UE::Dataflow::CollectionSpreadSheetHelpers::AttrTypeWidthMap.Contains(AttrInfo[Idx].Type))
359       Записывает в ColumnWidth значение UE::Dataflow::CollectionSpreadSheetHelpers::AttrTypeWidthMap[AttrInfo[Idx].Type]
362     Записывает в ColumnWidth значение ColumnNameStrLen > ColumnWidth ? ColumnNameStrLen : ColumnWidth
364     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(AttrInfo[Idx].Name) .DefaultLabel(FText::FromName(AttrInfo[Idx].Name)) .ManualWidth(ColumnWidth) .HAlignCell(HAlign_Center) .HAlignHeader(HAlign_Center) .VAlignCell(VAlign_Center))
```

<a id="sym-131738"></a>

## SFacesOutliner::RegenerateItems

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 375 · function

```
void SFacesOutliner::RegenerateItems()
```

Передаёт управление TreeView->RebuildList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 375–378

```
377 Вызывает TreeView->RebuildList()
```

<a id="sym-131739"></a>

## SFacesOutliner::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 380 · function

```
TSharedRef<ITableRow> SFacesOutliner::MakeTreeRowWidget(FGeometryCollectionFacesTreeItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

Возвращает результат InItem->MakeTreeRowWidget с аргументами InOwnerTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает InItem->MakeTreeRowWidget(InOwnerTable)
```

<a id="sym-131740"></a>

## SFacesOutliner::OnGeneratePinnedRowWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 385 · function

```
TSharedRef<ITableRow> SFacesOutliner::OnGeneratePinnedRowWidget(FGeometryCollectionFacesTreeItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable,bool bPinned)
```

Возвращает результат InItem->MakeTreeRowWidget с аргументами InOwnerTable, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает InItem->MakeTreeRowWidget(InOwnerTable, true)
```

<a id="sym-131741"></a>

## SFacesOutliner::OnGetChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 390 · function

```
void SFacesOutliner::OnGetChildren(FGeometryCollectionFacesTreeItemPtr InItem,TArray<FGeometryCollectionFacesTreeItemPtr> & OutChildren)
```

Передаёт управление InItem->GetChildren с аргументами OutChildren. Сам вызов записан как отдельная инструкция.

AST · строки 390–393

```
392 Вызывает InItem->GetChildren(OutChildren)
```

<a id="sym-131742"></a>

## SFacesOutliner::OnOpenContextMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 395 · function

```
TSharedPtr<SWidget> SFacesOutliner::OnOpenContextMenu()
```

AST · строки 395–398

```
397 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-131743"></a>

## SFacesOutliner::UpdateGeometryCollection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 400 · function

```
void SFacesOutliner::UpdateGeometryCollection()
```

Передаёт управление TreeView->RequestTreeRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 400–404

```
402 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-131744"></a>

## SFacesOutliner::SetCollection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 406 · function

```
void SFacesOutliner::SetCollection(const TSharedPtr<const FManagedArrayCollection> & InCollection)
```

AST · строки 406–439

```
408 Если (Collection == InCollection)
410   Завершает вызов без значения
415 Объявляет — TGuardValue<bool> ExternalSelectionGuard(bPerformingSelection, true);
416 Вызывает TreeView->ClearSelection()
419 Перебор — for (TSharedPtr<FGeometryCollectionFacesTreeItemGeometry>& RootNode : RootNodes)
421   Если (RootNode)
423     Вызывает RootNode->Invalidate()
426 Вызывает RootNodes.Empty()
428 Объявляет — const int32 NumGeoms = InCollection->NumElements(FGeometryCollection::GeometryGroup);
430 Цикл — for (int32 Idx = 0; Idx < NumGeoms; ++Idx)
432   Вызывает RootNodes.Add(MakeShared<FGeometryCollectionFacesTreeItemGeometry>(InCollection, Idx, TreeView))
435 Вызывает TreeView->RequestTreeRefresh()
438 Записывает в Collection значение InCollection
```

<a id="sym-131745"></a>

## SFacesOutliner::ExpandAll

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 441 · function

```
void SFacesOutliner::ExpandAll()
```

AST · строки 441–447

```
443 Перебор — for (TSharedPtr<FGeometryCollectionFacesTreeItemGeometry> ItemPtr : RootNodes)
445   Вызывает ItemPtr->ExpandAll()
```

<a id="sym-131746"></a>

## SFacesOutliner::ExpandRecursive

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 449 · function

```
void SFacesOutliner::ExpandRecursive(TSharedPtr<FGeometryCollectionFacesTreeItem> ItemPtr,bool bInExpansionState) const
```

AST · строки 449–459

```
451 Вызывает TreeView->SetItemExpansion(ItemPtr, bInExpansionState)
453 Объявляет — FGeometryCollectionFacesTreeItemList ItemChildren;
454 Вызывает ItemPtr->GetChildren(ItemChildren)
455 Перебор — for (auto& Child : ItemChildren)
457   Вызывает ExpandRecursive(Child, bInExpansionState)
```

<a id="sym-131747"></a>

## SFacesOutliner::GetBoneSelectionCount

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 461 · function

```
int32 SFacesOutliner::GetBoneSelectionCount() const
```

AST · строки 461–464

```
463 Возвращает TreeView->GetSelectedItems().Num()
```

<a id="sym-131748"></a>

## SFacesOutliner::OnSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFacesOutlinerWidget.cpp, строка 466 · function

```
void SFacesOutliner::OnSelectionChanged(FGeometryCollectionFacesTreeItemPtr Item,ESelectInfo::Type SelectInfo)
```

AST · строки 466–468

```
467 Пустое тело функции.
```

<a id="sym-131749"></a>

## UE::Dataflow::Private::GetDataflowNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFreezeActionsCustomization.cpp, строка 21 · function

```
FDataflowNode * UE::Dataflow::Private::GetDataflowNode(TSharedRef<IPropertyHandle> StructPropertyHandle)
```

AST · строки 21–43

```
23 Если (const TSharedPtr<IPropertyHandle> ParentHandle = StructPropertyHandle->GetParentHandle())
25   Если (const TSharedPtr<IPropertyHandleStruct> ParentHandleStruct = ParentHandle->AsStruct())
27     Если (const TSharedPtr<FStructOnScope> StructOnScope = ParentHandleStruct->GetStructData())
29       Если (const UStruct* const Struct = StructOnScope->GetStruct())
31         Если (Struct->IsChildOf<FDataflowNode>())
33           Если (StructOnScope->GetStructMemory())
35             Возвращает reinterpret_cast<FDataflowNode*>(StructOnScope->GetStructMemory())
42 Возвращает nullptr
```

<a id="sym-131750"></a>

## UE::Dataflow::FFreezeActionsCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFreezeActionsCustomization.cpp, строка 46 · function

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FFreezeActionsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FFreezeActionsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает MakeShareable(new FFreezeActionsCustomization)
```

<a id="sym-131751"></a>

## UE::Dataflow::FFreezeActionsCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFreezeActionsCustomization.cpp, строка 51 · function

```
void UE::Dataflow::FFreezeActionsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 51–200

```
54 Объявляет — TWeakPtr<const SDataflowGraphEditor> DataflowGraphEditor = SDataflowGraphEditor::GetSelectedGraphEditor();
57 Объявляет — TSharedPtr<SWrapBox> WrapBox;
58 Операция — HeaderRow [ SAssignNew(WrapBox, SWrapBox) .PreferredSize(2000) // Copied from FObjectDetails::AddCallInEditorMethods() .UseAllottedSize(true) ]
66 Объявляет — TWeakPtr<FDataflowNode> WeakDataflowNode;
67 Если (FDataflowNode* DataflowNode = Private::GetDataflowNode(StructPropertyHandle))
69   Записывает в WeakDataflowNode значение DataflowNode->AsWeak()
73 Операция — WrapBox->AddSlot() .Padding(0.f, 0.f, 5.f, 3.f) [ SNew(SButton) .Text(LOCTEXT("Freeze", "Freeze")) .ToolTipText_Lambda([WeakDataflowNode]() -> FText { const TSharedPtr<const FDataflowNode> DataflowNode = WeakDataflowNode.Pin(); return DataflowNode && !DataflowNode->IsFrozen() ? LOCTEXT("FreezeToolTip", "Freeze all outputs, and disable evaluation for this node.") : LOCTEXT("UnfreezeToolTip", "UInfreeze all outputs, and re-enable evaluation for this node."); }) .OnClicked_Lambda( [WeakDataflowNode, DataflowGraphEditor]() -> FReply { if (const TSharedPtr<FDataflowNode> DataflowNode = WeakDataflowNode.Pin()) { // Retrieve context if any const TSharedPtr<const SDataflowGraphEditor> DataflowGraphEditorPtr = DataflowGraphEditor.Pin(); const TSharedPtr<UE::Dataflow::FContext> Context = DataflowGraphEditorPtr ? DataflowGraphEditorPtr->GetDataflowContext() : TSharedPtr<UE::Dataflow::FContext>(); if (DataflowNode->IsFrozen()) { DataflowNode->Unfreeze(*Context); } else { DataflowNode->Freeze(*Context); } } return FReply::Handled(); }) .ContentPadding(FMargin(0.f, 2.f)) // Too much horizontal padding otherwise (default is 4, 2) .Visibility_Lambda([WeakDataflowNode]() -> EVisibility { const TSharedPtr<const FDataflowNode> DataflowNode = WeakDataflowNode.Pin(); return DataflowNode && !DataflowNode->AsType<const FDataflowTerminalNode>() ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 2) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16, 16)) .Image(FDataflowEditorStyle::Get().GetBrush("Dataflow.FreezeNode")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 0.f) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([WeakDataflowNode]() -> FText { const TSharedPtr<const FDataflowNode> DataflowNode = WeakDataflowNode.Pin(); return DataflowNode && !DataflowNode->IsFrozen() ? LOCTEXT("Freeze", "Freeze") : LOCTEXT("Unfreeze", "Unfreeze"); }) ] ] ]
141 Операция — WrapBox->AddSlot() .Padding(0.f, 0.f, 5.f, 3.f) [ SNew(SButton) .Text(LOCTEXT("Refreeze", "Refreeze")) .ToolTipText(LOCTEXT("RefreezeToolTip", "Unfreeze all outputs, redo this node's evaluation, and freeze all updated outputs again.")) .OnClicked_Lambda( [WeakDataflowNode, DataflowGraphEditor]() -> FReply { if (const TSharedPtr<FDataflowNode> DataflowNode = WeakDataflowNode.Pin()) { if (DataflowNode->IsFrozen()) { // Retrieve context if any const TSharedPtr<const SDataflowGraphEditor> DataflowGraphEditorPtr = DataflowGraphEditor.Pin(); const TSharedPtr<UE::Dataflow::FContext> Context = DataflowGraphEditorPtr ? DataflowGraphEditorPtr->GetDataflowContext() : TSharedPtr<UE::Dataflow::FContext>(); // Refreeze DataflowNode->Unfreeze(*Context); Context->Evaluate(DataflowNode.Get(), nullptr); DataflowNode->Freeze(*Context); } } return FReply::Handled(); }) .ContentPadding(FMargin(0.f, 2.f)) // Too much horizontal padding otherwise (default is 4, 2) .IsEnabled_Lambda([WeakDataflowNode]() -> bool { const TSharedPtr<const FDataflowNode> DataflowNode = WeakDataflowNode.Pin(); return DataflowNode && DataflowNode->IsFrozen(); }) .Visibility_Lambda([WeakDataflowNode]() -> EVisibility { const TSharedPtr<const FDataflowNode> DataflowNode = WeakDataflowNode.Pin(); return DataflowNode && !DataflowNode->AsType<const FDataflowTerminalNode>() ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 2) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16, 16)) .Image(FAppStyle::GetBrush("Icons.Refresh")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 0.f) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Refreeze", "Refreeze")) ] ] ]
```

<a id="sym-131752"></a>

## UE::Dataflow::FFreezeActionsCustomization::CustomizeHeader::__anon14b447580102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFreezeActionsCustomization.cpp, строка 79 · function

```
FText UE::Dataflow::FFreezeActionsCustomization::CustomizeHeader::__anon14b447580102()
```

Лямбда AST · строки 79–84

```
78 Захват лямбды — [WeakDataflowNode]
80 Объявляет — const TSharedPtr<const FDataflowNode> DataflowNode = WeakDataflowNode.Pin();
81 Возвращает DataflowNode && !DataflowNode->IsFrozen() ? LOCTEXT("FreezeToolTip", "Freeze all outputs, and disable evaluation for this node.") : LOCTEXT("UnfreezeToolTip", "UInfreeze all outputs, and re-enable evaluation for this node.")
```

<a id="sym-131753"></a>

## UE::Dataflow::FFreezeActionsCustomization::CustomizeHeader::__anon14b447580202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFreezeActionsCustomization.cpp, строка 87 · function

```
FReply UE::Dataflow::FFreezeActionsCustomization::CustomizeHeader::__anon14b447580202()
```

Лямбда AST · строки 87–105

```
86 Захват лямбды — [WeakDataflowNode, DataflowGraphEditor]
88 Если (const TSharedPtr<FDataflowNode> DataflowNode = WeakDataflowNode.Pin())
91   Объявляет — const TSharedPtr<const SDataflowGraphEditor> DataflowGraphEditorPtr = DataflowGraphEditor.Pin();
92   Объявляет — const TSharedPtr<UE::Dataflow::FContext> Context = DataflowGraphEditorPtr ? DataflowGraphEditorPtr->GetDataflowContext() : TSharedPtr<UE::Dataflow::FContext>();
95   Если (DataflowNode->IsFrozen())
97     Вызывает DataflowNode->Unfreeze(*Context)
99   Иначе
101     Вызывает DataflowNode->Freeze(*Context)
104 Возвращает FReply::Handled()
```

<a id="sym-131754"></a>

## UE::Dataflow::FFreezeActionsCustomization::CustomizeHeader::__anon14b447580302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFreezeActionsCustomization.cpp, строка 108 · function

```
EVisibility UE::Dataflow::FFreezeActionsCustomization::CustomizeHeader::__anon14b447580302()
```

Лямбда AST · строки 108–111

```
107 Захват лямбды — [WeakDataflowNode]
109 Объявляет — const TSharedPtr<const FDataflowNode> DataflowNode = WeakDataflowNode.Pin();
110 Возвращает DataflowNode && !DataflowNode->AsType<const FDataflowTerminalNode>() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-131755"></a>

## UE::Dataflow::FFreezeActionsCustomization::CustomizeHeader::__anon14b447580402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFreezeActionsCustomization.cpp, строка 131 · function

```
FText UE::Dataflow::FFreezeActionsCustomization::CustomizeHeader::__anon14b447580402()
```

Лямбда AST · строки 131–136

```
130 Захват лямбды — [WeakDataflowNode]
132 Объявляет — const TSharedPtr<const FDataflowNode> DataflowNode = WeakDataflowNode.Pin();
133 Возвращает DataflowNode && !DataflowNode->IsFrozen() ? LOCTEXT("Freeze", "Freeze") : LOCTEXT("Unfreeze", "Unfreeze")
```

<a id="sym-131756"></a>

## UE::Dataflow::FFreezeActionsCustomization::CustomizeHeader::__anon14b447580502

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFreezeActionsCustomization.cpp, строка 149 · function

```
FReply UE::Dataflow::FFreezeActionsCustomization::CustomizeHeader::__anon14b447580502()
```

Лямбда AST · строки 149–166

```
148 Захват лямбды — [WeakDataflowNode, DataflowGraphEditor]
150 Если (const TSharedPtr<FDataflowNode> DataflowNode = WeakDataflowNode.Pin())
152   Если (DataflowNode->IsFrozen())
155     Объявляет — const TSharedPtr<const SDataflowGraphEditor> DataflowGraphEditorPtr = DataflowGraphEditor.Pin();
156     Объявляет — const TSharedPtr<UE::Dataflow::FContext> Context = DataflowGraphEditorPtr ? DataflowGraphEditorPtr->GetDataflowContext() : TSharedPtr<UE::Dataflow::FContext>();
160     Вызывает DataflowNode->Unfreeze(*Context)
161     Вызывает Context->Evaluate(DataflowNode.Get(), nullptr)
162     Вызывает DataflowNode->Freeze(*Context)
165 Возвращает FReply::Handled()
```

<a id="sym-131757"></a>

## UE::Dataflow::FFreezeActionsCustomization::CustomizeHeader::__anon14b447580602

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFreezeActionsCustomization.cpp, строка 169 · function

```
bool UE::Dataflow::FFreezeActionsCustomization::CustomizeHeader::__anon14b447580602()
```

Лямбда AST · строки 169–172

```
168 Захват лямбды — [WeakDataflowNode]
170 Объявляет — const TSharedPtr<const FDataflowNode> DataflowNode = WeakDataflowNode.Pin();
171 Возвращает DataflowNode && DataflowNode->IsFrozen()
```

<a id="sym-131758"></a>

## UE::Dataflow::FFreezeActionsCustomization::CustomizeHeader::__anon14b447580702

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFreezeActionsCustomization.cpp, строка 174 · function

```
EVisibility UE::Dataflow::FFreezeActionsCustomization::CustomizeHeader::__anon14b447580702()
```

Лямбда AST · строки 174–177

```
173 Захват лямбды — [WeakDataflowNode]
175 Объявляет — const TSharedPtr<const FDataflowNode> DataflowNode = WeakDataflowNode.Pin();
176 Возвращает DataflowNode && !DataflowNode->AsType<const FDataflowTerminalNode>() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-131759"></a>

## UE::Dataflow::FFreezeActionsCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFreezeActionsCustomization.h, строка 15 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FFreezeActionsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0132.md#sym-131750)

<a id="sym-131760"></a>

## UE::Dataflow::FFreezeActionsCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFreezeActionsCustomization.h, строка 19 · prototype

```
void UE::Dataflow::FFreezeActionsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & customizationutils)
```

[Разбор связанной реализации](symbols-0132.md#sym-131751)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization interface
```

<a id="sym-131761"></a>

## UE::Dataflow::FFreezeActionsCustomization::CustomizeChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFreezeActionsCustomization.h, строка 20 · function

```
void UE::Dataflow::FFreezeActionsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle>,IDetailChildrenBuilder &,IPropertyTypeCustomizationUtils &)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-131762"></a>

## UE::Dataflow::Private::GetFunctionProperty

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFunctionPropertyCustomization.cpp, строка 21 · function

```
const FDataflowFunctionProperty * UE::Dataflow::Private::GetFunctionProperty(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 21–39

```
23 Объявляет — const FDataflowFunctionProperty* FunctionProperty = nullptr;
24 Если (PropertyHandle)
26   Если (const FStructProperty* const StructProperty = CastField<FStructProperty>(PropertyHandle->GetProperty()))
28     Если (StructProperty->Struct && StructProperty->Struct->IsChildOf(FDataflowFunctionProperty::StaticStruct()))
30       Объявляет — void* Data;
31       Если (PropertyHandle->GetValueData(Data) == FPropertyAccess::Success)
33         Записывает в FunctionProperty значение reinterpret_cast<const FDataflowFunctionProperty*>(Data)
38 Возвращает FunctionProperty
```

<a id="sym-131763"></a>

## UE::Dataflow::FFunctionPropertyCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFunctionPropertyCustomization.cpp, строка 42 · function

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FFunctionPropertyCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FFunctionPropertyCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает MakeShareable(new FFunctionPropertyCustomization)
```

<a id="sym-131764"></a>

## UE::Dataflow::FFunctionPropertyCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFunctionPropertyCustomization.cpp, строка 47 · function

```
void UE::Dataflow::FFunctionPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 47–208

```
49 Записывает в StructProperty значение StructPropertyHandle
52 Записывает в DataflowGraphEditor значение SDataflowGraphEditor::GetSelectedGraphEditor()
55 Объявляет — const TSharedPtr<IPropertyUtilities> PropertyUtilities = CustomizationUtils.GetPropertyUtilities();
58 Объявляет — const FName CategoryName = StructProperty->GetDefaultCategoryName();
59 Объявляет — const TSharedPtr<IPropertyHandle> OwnerProperty = StructProperty->GetParentHandle();
61 Объявляет — uint32 NumChildren;
62 Объявляет — const FPropertyAccess::Result Result = OwnerProperty->GetNumChildren(NumChildren);
63 Вызывает check(Result == FPropertyAccess::Success)
65 Объявляет — TSharedPtr<SWrapBox> WrapBox;
66 Объявляет — bool bFirstFunction = true;
68 Цикл — for (uint32 Index = 0; Index < NumChildren; ++Index)
70   Объявляет — const TSharedPtr<IPropertyHandle> ChildProperty = OwnerProperty->GetChildHandle(Index);
72   Если (const FDataflowFunctionProperty* const FunctionProperty = Private::GetFunctionProperty(ChildProperty))
74     Если (ChildProperty->GetDefaultCategoryName() == CategoryName)
76       Если (bFirstFunction)
78         Если (ChildProperty->GetProperty() != StructProperty->GetProperty())
80           Завершает вызов без значения
82         Записывает в bFirstFunction значение false
85         Операция — HeaderRow .EditCondition(true, FOnBooleanValueChanged()) // Add a custom edit condition so that the first button doesn't affect the others [ SAssignNew(WrapBox, SWrapBox) .PreferredSize(2000) // Copied from FObjectDetails::AddCallInEditorMethods() .UseAllottedSize(true) ]
94       Объявляет — auto OnClicked = [this, ChildProperty, FunctionProperty, PropertyUtilities]() -> FReply { // Retrieve context if any const TSharedPtr<const SDataflowGraphEditor> DataflowGraphEditorPtr = DataflowGraphEditor.Pin(); const TSharedPtr<UE::Dataflow::FContext> Context = DataflowGraphEditorPtr ? DataflowGraphEditorPtr->GetDataflowContext() : TSharedPtr<UE::Dataflow::FContext>(); // Execute function UE::Dataflow::FContextThreaded EmptyContext; FunctionProperty->Execute(Context.IsValid() ? *Context : EmptyContext); // Triggers node invalidation ChildProperty->NotifyFinishedChangingProperties(); // Rebuild the details panel so EditConditionHides buttons gated on properties this function changed re-evaluate their visibility if (PropertyUtilities) { PropertyUtilities->RequestForceRefresh(); } return FReply::Handled(); };
116       Объявляет — const FText Name = ChildProperty->HasMetaData("DisplayName") ? FText::FromString(ChildProperty->GetMetaData("DisplayName")) : ChildProperty->GetPropertyDisplayName();
119       Объявляет — const FText ToolTip = ChildProperty->GetToolTipText();
120       Объявляет — const FName ButtonImage = *ChildProperty->GetMetaData("ButtonImage");
122       Если (!ButtonImage.IsNone())
124         Если (Name.IsEmptyOrWhitespace())
127           Операция — WrapBox->AddSlot() .Padding(0.f, 0.f, 5.f, 3.f) [ SNew(SButton) .ToolTipText(ToolTip) .OnClicked_Lambda(MoveTemp(OnClicked)) .ContentPadding(FMargin(0.f, 4.f)) // Too much horizontal padding otherwise (default is 4, 2) .IsEnabled_Lambda([ChildProperty]() -> bool { return ChildProperty->IsEditable(); }) .Visibility_Lambda([ChildProperty]() -> EVisibility { return !ChildProperty->HasMetaData("EditConditionHides") || ChildProperty->IsEditable() ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16, 16)) .Image(FAppStyle::GetBrush(ButtonImage)) ] ]
146         Иначе
149           Операция — WrapBox->AddSlot() .Padding(0.f, 0.f, 5.f, 3.f) [ SNew(SButton) .Text(Name) .ToolTipText(ToolTip) .OnClicked_Lambda(MoveTemp(OnClicked)) .ContentPadding(FMargin(0.f, 2.f)) // Too much horizontal padding otherwise (default is 4, 2) .IsEnabled_Lambda([ChildProperty]() -> bool { return ChildProperty->IsEditable(); }) .Visibility_Lambda([ChildProperty]() -> EVisibility { return !ChildProperty->HasMetaData("EditConditionHides") || ChildProperty->IsEditable() ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 2) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16, 16)) .Image(FAppStyle::GetBrush(ButtonImage)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 0.f) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Name) ] ] ]
186       Иначе
189         Операция — WrapBox->AddSlot() .Padding(0.f, 0.f, 5.f, 3.f) [ SNew(SButton) .Text(Name) .ToolTipText(ToolTip) .OnClicked_Lambda(MoveTemp(OnClicked)) .ContentPadding(FMargin(0.f, 2.f)) // Too much horizontal padding otherwise (default is 4, 2) .VAlign(VAlign_Center) // No Slot, so need vertical align .IsEnabled_Lambda([ChildProperty]() -> bool { return ChildProperty->IsEditable(); }) .Visibility_Lambda([ChildProperty]() -> EVisibility { return !ChildProperty->HasMetaData("EditConditionHides") || ChildProperty->IsEditable() ? EVisibility::Visible : EVisibility::Collapsed; }) ]
```

<a id="sym-131765"></a>

## UE::Dataflow::FFunctionPropertyCustomization::CustomizeHeader::__anon109d45910102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFunctionPropertyCustomization.cpp, строка 95 · function

```
FReply UE::Dataflow::FFunctionPropertyCustomization::CustomizeHeader::__anon109d45910102()
```

Лямбда AST · строки 95–114

```
94 Захват лямбды — [this, ChildProperty, FunctionProperty, PropertyUtilities]
97 Объявляет — const TSharedPtr<const SDataflowGraphEditor> DataflowGraphEditorPtr = DataflowGraphEditor.Pin();
98 Объявляет — const TSharedPtr<UE::Dataflow::FContext> Context = DataflowGraphEditorPtr ? DataflowGraphEditorPtr->GetDataflowContext() : TSharedPtr<UE::Dataflow::FContext>();
101 Объявляет — UE::Dataflow::FContextThreaded EmptyContext;
102 Вызывает FunctionProperty->Execute(Context.IsValid() ? *Context : EmptyContext)
105 Вызывает ChildProperty->NotifyFinishedChangingProperties()
108 Если (PropertyUtilities)
110   Вызывает PropertyUtilities->RequestForceRefresh()
113 Возвращает FReply::Handled()
```

<a id="sym-131766"></a>

## UE::Dataflow::FFunctionPropertyCustomization::CustomizeHeader::__anon109d45910202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFunctionPropertyCustomization.cpp, строка 134 · function

```
bool UE::Dataflow::FFunctionPropertyCustomization::CustomizeHeader::__anon109d45910202()
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — [ChildProperty]
134 Возвращает ChildProperty->IsEditable()
```

<a id="sym-131767"></a>

## UE::Dataflow::FFunctionPropertyCustomization::CustomizeHeader::__anon109d45910302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFunctionPropertyCustomization.cpp, строка 136 · function

```
EVisibility UE::Dataflow::FFunctionPropertyCustomization::CustomizeHeader::__anon109d45910302()
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [ChildProperty]
137 Возвращает !ChildProperty->HasMetaData("EditConditionHides") || ChildProperty->IsEditable() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-131768"></a>

## UE::Dataflow::FFunctionPropertyCustomization::CustomizeHeader::__anon109d45910402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFunctionPropertyCustomization.cpp, строка 157 · function

```
bool UE::Dataflow::FFunctionPropertyCustomization::CustomizeHeader::__anon109d45910402()
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [ChildProperty]
157 Возвращает ChildProperty->IsEditable()
```

<a id="sym-131769"></a>

## UE::Dataflow::FFunctionPropertyCustomization::CustomizeHeader::__anon109d45910502

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFunctionPropertyCustomization.cpp, строка 159 · function

```
EVisibility UE::Dataflow::FFunctionPropertyCustomization::CustomizeHeader::__anon109d45910502()
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [ChildProperty]
160 Возвращает !ChildProperty->HasMetaData("EditConditionHides") || ChildProperty->IsEditable() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-131770"></a>

## UE::Dataflow::FFunctionPropertyCustomization::CustomizeHeader::__anon109d45910602

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFunctionPropertyCustomization.cpp, строка 198 · function

```
bool UE::Dataflow::FFunctionPropertyCustomization::CustomizeHeader::__anon109d45910602()
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — [ChildProperty]
198 Возвращает ChildProperty->IsEditable()
```

<a id="sym-131771"></a>

## UE::Dataflow::FFunctionPropertyCustomization::CustomizeHeader::__anon109d45910702

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFunctionPropertyCustomization.cpp, строка 200 · function

```
EVisibility UE::Dataflow::FFunctionPropertyCustomization::CustomizeHeader::__anon109d45910702()
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — [ChildProperty]
201 Возвращает !ChildProperty->HasMetaData("EditConditionHides") || ChildProperty->IsEditable() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-131772"></a>

## UE::Dataflow::FFunctionPropertyCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFunctionPropertyCustomization.h, строка 17 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FFunctionPropertyCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0132.md#sym-131763)

<a id="sym-131773"></a>

## UE::Dataflow::FFunctionPropertyCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFunctionPropertyCustomization.h, строка 20 · prototype

```
void UE::Dataflow::FFunctionPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0132.md#sym-131764)

<a id="sym-131774"></a>

## UE::Dataflow::FFunctionPropertyCustomization::CustomizeChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowFunctionPropertyCustomization.h, строка 21 · function

```
void UE::Dataflow::FFunctionPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle>,IDetailChildrenBuilder &,IPropertyTypeCustomizationUtils &)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-131775"></a>

## DataflowGraphEditor::Private::FDataflowZoomLevelEntry::FDataflowZoomLevelEntry

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 38 · function

```
DataflowGraphEditor::Private::FDataflowZoomLevelEntry::FDataflowZoomLevelEntry(float InZoomAmount,const FText & InDisplayText,EGraphRenderingLOD::Type InLOD)
```

AST · строки 38–42

```
39 Инициализирует — : DisplayText(FText::Format(LOCTEXT("Zoom", "Zoom {0}"), InDisplayText)) , ZoomAmount(InZoomAmount) , LOD(InLOD)
42 Пустое тело функции.
```

<a id="sym-131776"></a>

## DataflowGraphEditor::Private::FDataflowZoomLevelsContainer::FDataflowZoomLevelsContainer

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 52 · function

```
DataflowGraphEditor::Private::FDataflowZoomLevelsContainer::FDataflowZoomLevelsContainer()
```

AST · строки 52–78

```
54 Вызывает ZoomLevels.Append({ FDataflowZoomLevelEntry(0.025f, FText::FromString(TEXT("-14")), EGraphRenderingLOD::LowestDetail), FDataflowZoomLevelEntry(0.070f, FText::FromString(TEXT("-13")), EGraphRenderingLOD::LowestDetail), FDataflowZoomLevelEntry(0.100f, FText::FromString(TEXT("-12")), EGraphRenderingLOD::LowestDetail), FDataflowZoomLevelEntry(0.125f, FText::FromString(TEXT("-11")), EGraphRenderingLOD::LowestDetail), FDataflowZoomLevelEntry(0.150f, FText::FromString(TEXT("-10")), EGraphRenderingLOD::LowestDetail), FDataflowZoomLevelEntry(0.175f, FText::FromString(TEXT("-9")), EGraphRenderingLOD::LowestDetail), FDataflowZoomLevelEntry(0.200f, FText::FromString(TEXT("-8")), EGraphRenderingLOD::LowestDetail), FDataflowZoomLevelEntry(0.225f, FText::FromString(TEXT("-7")), EGraphRenderingLOD::LowDetail), FDataflowZoomLevelEntry(0.250f, FText::FromString(TEXT("-6")), EGraphRenderingLOD::LowDetail), FDataflowZoomLevelEntry(0.375f, FText::FromString(TEXT("-5")), EGraphRenderingLOD::MediumDetail), FDataflowZoomLevelEntry(0.500f, FText::FromString(TEXT("-4")), EGraphRenderingLOD::MediumDetail), FDataflowZoomLevelEntry(0.675f, FText::FromString(TEXT("-3")), EGraphRenderingLOD::MediumDetail), FDataflowZoomLevelEntry(0.750f, FText::FromString(TEXT("-2")), EGraphRenderingLOD::DefaultDetail), FDataflowZoomLevelEntry(0.875f, FText::FromString(TEXT("-1")), EGraphRenderingLOD::DefaultDetail), FDataflowZoomLevelEntry(1.000f, FText::FromString(TEXT("1:1")), EGraphRenderingLOD::DefaultDetail), // default #14 FDataflowZoomLevelEntry(1.250f, FText::FromString(TEXT("+1")), EGraphRenderingLOD::DefaultDetail), FDataflowZoomLevelEntry(1.375f, FText::FromString(TEXT("+2")), EGraphRenderingLOD::DefaultDetail), FDataflowZoomLevelEntry(1.500f, FText::FromString(TEXT("+3")), EGraphRenderingLOD::FullyZoomedIn), FDataflowZoomLevelEntry(1.675f, FText::FromString(TEXT("+4")), EGraphRenderingLOD::FullyZoomedIn), FDataflowZoomLevelEntry(1.750f, FText::FromString(TEXT("+5")), EGraphRenderingLOD::FullyZoomedIn), FDataflowZoomLevelEntry(1.875f, FText::FromString(TEXT("+6")), EGraphRenderingLOD::FullyZoomedIn), FDataflowZoomLevelEntry(2.000f, FText::FromString(TEXT("+7")), EGraphRenderingLOD::FullyZoomedIn), })
```

<a id="sym-131777"></a>

## DataflowGraphEditor::Private::FDataflowZoomLevelsContainer::GetZoomAmount

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 80 · function

```
float DataflowGraphEditor::Private::FDataflowZoomLevelsContainer::GetZoomAmount(int32 InZoomLevel) const
```

AST · строки 80–84

```
82 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
83 Возвращает ZoomLevels[InZoomLevel].ZoomAmount
```

<a id="sym-131778"></a>

## DataflowGraphEditor::Private::FDataflowZoomLevelsContainer::GetNearestZoomLevel

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 86 · function

```
int32 DataflowGraphEditor::Private::FDataflowZoomLevelsContainer::GetNearestZoomLevel(float InZoomAmount) const
```

AST · строки 86–97

```
88 Цикл — for (int32 ZoomLevelIndex = 0; ZoomLevelIndex < GetNumZoomLevels(); ++ZoomLevelIndex)
90   Если (InZoomAmount <= GetZoomAmount(ZoomLevelIndex))
92     Возвращает ZoomLevelIndex
96 Возвращает GetDefaultZoomLevel()
```

<a id="sym-131779"></a>

## DataflowGraphEditor::Private::FDataflowZoomLevelsContainer::GetZoomText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 99 · function

```
FText DataflowGraphEditor::Private::FDataflowZoomLevelsContainer::GetZoomText(int32 InZoomLevel) const
```

AST · строки 99–103

```
101 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
102 Возвращает ZoomLevels[InZoomLevel].DisplayText
```

<a id="sym-131780"></a>

## DataflowGraphEditor::Private::FDataflowZoomLevelsContainer::GetNumZoomLevels

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 105 · function

```
int32 DataflowGraphEditor::Private::FDataflowZoomLevelsContainer::GetNumZoomLevels() const
```

Возвращает результат ZoomLevels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает ZoomLevels.Num()
```

<a id="sym-131781"></a>

## DataflowGraphEditor::Private::FDataflowZoomLevelsContainer::GetDefaultZoomLevel

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 110 · function

```
int32 DataflowGraphEditor::Private::FDataflowZoomLevelsContainer::GetDefaultZoomLevel() const
```

AST · строки 110–113

```
112 Возвращает 14
```

<a id="sym-131782"></a>

## DataflowGraphEditor::Private::FDataflowZoomLevelsContainer::GetLOD

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 115 · function

```
EGraphRenderingLOD::Type DataflowGraphEditor::Private::FDataflowZoomLevelsContainer::GetLOD(int32 InZoomLevel) const
```

AST · строки 115–119

```
117 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
118 Возвращает ZoomLevels[InZoomLevel].LOD
```

<a id="sym-131783"></a>

## SDataflowGraphEditor::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 129 · function

```
void SDataflowGraphEditor::Construct(const FArguments & InArgs,UObject * InAssetOwner)
```

AST · строки 129–354

```
131 Вызывает check(InArgs._GraphToEdit)
132 Записывает в AssetOwner значение InAssetOwner
133 Записывает в EdGraphWeakPtr значение InArgs._GraphToEdit
134 Записывает в DetailsView значение InArgs._DetailsView
135 Записывает в EvaluateGraphCallback значение InArgs._EvaluateGraph
136 Записывает в OnDragDropEventCallback значение InArgs._OnDragDropEvent
137 Записывает в IsEditableCallback значение InArgs._IsEditable
138 Записывает в DataflowEditor значение InArgs._DataflowEditor
140 Объявляет — FGraphAppearanceInfo AppearanceInfo;
141 Записывает в AppearanceInfo.CornerText значение FText::FromString("Dataflow")
143 Вызывает FGraphEditorCommands::Register()
144 Если (!GraphEditorCommands.IsValid())
146   Записывает в GraphEditorCommands значение MakeShareable(new FUICommandList)
148   Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().SelectAll, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::SelectAllNodes) )
152   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::DeleteNode), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable) )
157   Вызывает GraphEditorCommands->MapAction( FDataflowEditorCommands::Get().EvaluateNode, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::EvaluateNode) )
161   Вызывает GraphEditorCommands->MapAction( FDataflowEditorCommands::Get().FreezeNodes, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::FreezeNodes), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable) )
166   Вызывает GraphEditorCommands->MapAction( FDataflowEditorCommands::Get().UnfreezeNodes, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::UnfreezeNodes), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable) )
171   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().CreateComment, FExecuteAction::CreateRaw(this, &SDataflowGraphEditor::CreateComment), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable) )
176   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AlignNodesTop, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::AlignTop), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable) )
181   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AlignNodesMiddle, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::AlignMiddle), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable) )
186   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AlignNodesBottom, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::AlignBottom), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable) )
191   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AlignNodesLeft, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::AlignLeft), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable) )
196   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AlignNodesCenter, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::AlignCenter), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable) )
201   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AlignNodesRight, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::AlignRight), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable) )
206   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().StraightenConnections, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::StraightenConnections), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable) )
211   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().DistributeNodesHorizontally, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::DistributeHorizontally), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable) )
216   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().DistributeNodesVertically, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::DistributeVertically), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable) )
221   Вызывает GraphEditorCommands->MapAction( FDataflowEditorCommands::Get().ToggleEnabledState, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::ToggleEnabledState), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable) )
226   Вызывает GraphEditorCommands->MapAction( FDataflowEditorCommands::Get().AddOptionPin, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::OnAddOptionPin), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::CanAddOptionPin) )
231   Вызывает GraphEditorCommands->MapAction( FDataflowEditorCommands::Get().RemoveOptionPin, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::OnRemoveOptionPin), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::CanRemoveOptionPin) )
236   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::DuplicateSelectedNodes), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable) )
241   Вызывает GraphEditorCommands->MapAction( FDataflowEditorCommands::Get().ZoomToFitGraph, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::ZoomToFitGraph) )
245   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().ShowAllPins, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::SetPinVisibility, SGraphEditor::Pin_Show), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable), FIsActionChecked::CreateSP(this, &SDataflowGraphEditor::GetPinVisibility, SGraphEditor::Pin_Show) )
251   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().HideNoConnectionPins, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::SetPinVisibility, SGraphEditor::Pin_HideNoConnection), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable), FIsActionChecked::CreateSP(this, &SDataflowGraphEditor::GetPinVisibility, SGraphEditor::Pin_HideNoConnection) )
257   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().HideNoConnectionNoDefaultPins, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::SetPinVisibility, SGraphEditor::Pin_HideNoConnectionNoDefault), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable), FIsActionChecked::CreateSP(this, &SDataflowGraphEditor::GetPinVisibility, SGraphEditor::Pin_HideNoConnectionNoDefault) )
263   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::CopySelectedNodes) )
267   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::CutSelectedNodes), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable) )
272   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::PasteSelectedNodes), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable) )
277   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::RenameNode), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::CanRenameNode) )
282   Вызывает GraphEditorCommands->MapAction( FDataflowEditorCommands::Get().AddNewVariable, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::AddNewVariable), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable) )
287   Вызывает GraphEditorCommands->MapAction( FDataflowEditorCommands::Get().AddNewSubGraph, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::AddNewSubGraph), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::IsEditable) )
292   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().StartWatchingPin, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::OnStartWatchingPin), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::CanStartWatchingPin) )
297   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().StopWatchingPin, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::OnStopWatchingPin), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::CanStopWatchingPin) )
302   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().PromoteToVariable, FExecuteAction::CreateSP(this, &SDataflowGraphEditor::OnPromoteToVariable), FCanExecuteAction::CreateSP(this, &SDataflowGraphEditor::CanPromoteToVariable) )
310 Объявляет — SGraphEditor::FArguments Arguments;
311 Записывает в Arguments._AdditionalCommands значение GraphEditorCommands
312 Записывает в Arguments._Appearance значение AppearanceInfo
313 Записывает в Arguments._GraphToEdit значение InArgs._GraphToEdit
314 Записывает в Arguments._GraphEvents значение InArgs._GraphEvents
315 Вызывает Arguments.IsEditable_Lambda([this]()->bool { return IsEditable(); })
316 Вызывает Arguments.DisplayAsReadOnly_Lambda([this]()->bool { return !IsEditable(); })
318 Вызывает ensureMsgf(!Arguments._GraphEvents.OnSelectionChanged.IsBound(), TEXT("DataflowGraphEditor::OnSelectionChanged rebound during construction."))
319 Записывает в Arguments._GraphEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &SDataflowGraphEditor::OnSelectedNodesChanged)
321 Записывает в Arguments._GraphEvents.OnCreateActionMenuAtLocation значение SGraphEditor::FOnCreateActionMenuAtLocation::CreateSP(this, &SDataflowGraphEditor::OnCreateActionMenu)
324 Вызывает SGraphEditor::Construct(Arguments)
326 Вызывает SetNodeFactory( MakeShared<FDataflowGraphNodeFactory>(this) )
327 Вызывает GetGraphPanel()->SetZoomLevelsContainer<DataflowGraphEditor::Private::FDataflowZoomLevelsContainer>()
329 Вызывает InitGraphEditorMessageBar()
330 Вызывает InitEvaluationProgressBar()
333 Если (ChildSlot.Num() > 0)
335   Объявляет — TSharedRef<SWidget> ChildWidget = ChildSlot.GetChildAt(0);
337   Операция — this->ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ ChildWidget ] + SOverlay::Slot() [ MessageBar.ToSharedRef() ] + SOverlay::Slot() [ EvaluationProgressBar.ToSharedRef() ] ]
```

<a id="sym-131784"></a>

## SDataflowGraphEditor::Construct::__anon989205060102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 315 · function

```
bool SDataflowGraphEditor::Construct::__anon989205060102()
```

Лямбда AST · строки 315–315

```
315 Захват лямбды — [this]
315 Возвращает IsEditable()
```

<a id="sym-131785"></a>

## SDataflowGraphEditor::Construct::__anon989205060202

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 316 · function

```
bool SDataflowGraphEditor::Construct::__anon989205060202()
```

Лямбда AST · строки 316–316

```
316 Захват лямбды — [this]
316 Возвращает !IsEditable()
```

<a id="sym-131786"></a>

## SDataflowGraphEditor::~SDataflowGraphEditor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 356 · function

```
SDataflowGraphEditor::~SDataflowGraphEditor()
```

AST · строки 356–362

```
358 Если (IConsoleVariable* const ConsoleVar = IConsoleManager::Get().FindConsoleVariable(TEXT("p.Dataflow.EnableGraphEval")))
360   Вызывает ConsoleVar->OnChangedDelegate().Remove(CVarChangedDelegateHandle)
```

<a id="sym-131787"></a>

## SDataflowGraphEditor::SetLogMessageStorage

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 364 · function

```
void SDataflowGraphEditor::SetLogMessageStorage(TSharedPtr<UE::Dataflow::Private::FLogMessageStorage> InLogMessages)
```

Выполняет присваивание LogMessages из InLogMessages. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 364–367

```
366 Записывает в LogMessages значение InLogMessages
```

<a id="sym-131788"></a>

## SDataflowGraphEditor::IsEditable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 369 · function

```
bool SDataflowGraphEditor::IsEditable() const
```

AST · строки 369–372

```
371 Возвращает IsEditableCallback ? IsEditableCallback() : false
```

<a id="sym-131789"></a>

## SDataflowGraphEditor::OnCreateActionMenu

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 374 · function

```
FActionMenuContent SDataflowGraphEditor::OnCreateActionMenu(UEdGraph * Graph,const FVector2f & Position,const TArray<UEdGraphPin * > & DraggedPins,bool bAutoExpandActionMenu,SGraphEditor::FActionMenuClosed OnClosed)
```

AST · строки 374–427

```
376 Записывает в LastActionMenuGraphEditor значение StaticCastSharedRef<SDataflowGraphEditor>(AsShared()).ToWeakPtr()
378 Объявляет — TSharedRef<SGraphEditorActionMenu> ActionMenu = SNew(SGraphEditorActionMenu) .GraphObj(EdGraphObj) .NewNodePosition(FVector2f{ (float)Position.X, (float)Position.Y }) .DraggedFromPins(DraggedPins) .AutoExpandActionMenu(bAutoExpandActionMenu) .OnClosedCallback(OnClosed) .OnCreateWidgetForAction(SGraphActionMenu::FOnCreateWidgetForAction::CreateLambda( [](const FCreateWidgetForActionData* const Data) { return SNew(SDataflowGraphActionWidget, Data); }));
391 Объявляет — TSharedRef<SWidget> ActionMenuWithOptions = SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(2) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .AutoWidth() .Padding(2.f) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SDataflowGraphEditor::OnActionMenuFilterByAssetTypeChanged, ActionMenu.ToWeakPtr()) .IsChecked(this, &SDataflowGraphEditor::IsActionMenuFilterByAssetTypeChecked) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() .Padding(2.f) [ SNew(STextBlock) .Text(LOCTEXT("DataflowActionMenu_FilterByAssetType", "Filter by asset type")) ] ] + SVerticalBox::Slot() .Padding(2) .AutoHeight() [ ActionMenu ];
426 Возвращает FActionMenuContent(ActionMenuWithOptions, ActionMenu->GetFilterTextBox())
```

<a id="sym-131790"></a>

## SDataflowGraphEditor::OnCreateActionMenu::__anon989205060302

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 387 · function

```
SDataflowGraphEditor::OnCreateActionMenu::__anon989205060302(const FCreateWidgetForActionData* const Data)
```

Лямбда AST · строки 387–389

```
386 Захват лямбды — []
388 Возвращает SNew(SDataflowGraphActionWidget, Data)
```

<a id="sym-131791"></a>

## SDataflowGraphEditor::OnActionMenuFilterByAssetTypeChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 429 · function

```
void SDataflowGraphEditor::OnActionMenuFilterByAssetTypeChanged(ECheckBoxState NewState,const TWeakPtr<SGraphEditorActionMenu> WeakActionMenu)
```

AST · строки 429–437

```
431 Записывает в bFilterActionMenyByAssetType значение (NewState == ECheckBoxState::Checked)
433 Если (TSharedPtr<SGraphEditorActionMenu> ActionMenu = WeakActionMenu.Pin())
435   Вызывает ActionMenu->RefreshAllActions()
```

<a id="sym-131792"></a>

## SDataflowGraphEditor::IsActionMenuFilterByAssetTypeChecked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 439 · function

```
ECheckBoxState SDataflowGraphEditor::IsActionMenuFilterByAssetTypeChecked() const
```

Выбирает возвращаемое выражение по условию bFilterActionMenyByAssetType. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 439–442

```
441 Возвращает bFilterActionMenyByAssetType ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-131793"></a>

## SDataflowGraphEditor::GetDataflowContext

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 444 · function

```
TSharedPtr<UE::Dataflow::FContext> SDataflowGraphEditor::GetDataflowContext() const
```

AST · строки 444–454

```
446 Если (DataflowEditor)
448   Если (DataflowEditor->GetEditorContent())
450     Возвращает DataflowEditor->GetEditorContent()->GetDataflowContext()
453 Возвращает TSharedPtr<UE::Dataflow::FContext>()
```

<a id="sym-131794"></a>

## SDataflowGraphEditor::GetDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 456 · function

```
UDataflow * SDataflowGraphEditor::GetDataflowAsset() const
```

AST · строки 456–463

```
458 Если (TStrongObjectPtr<UEdGraph> EdGraph = EdGraphWeakPtr.Pin())
460   Возвращает UDataflow::GetDataflowAssetFromEdGraph(EdGraph.Get())
462 Возвращает nullptr
```

<a id="sym-131795"></a>

## SDataflowGraphEditor::OnRenderToggleChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 465 · function

```
void SDataflowGraphEditor::OnRenderToggleChanged(UDataflowEdNode * UpdatedEdNode) const
```

AST · строки 465–489

```
468 Если (UpdatedEdNode->ShouldWireframeRenderNode() && !IsControlDown())
470   Если (UEdGraph* EdGraph = GetCurrentGraph())
472     Перебор — for (UEdGraphNode* EdNode : EdGraph->Nodes)
474       Если (UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(EdNode))
476         Если (UpdatedEdNode != DataflowEdNode)
478           Вызывает DataflowEdNode->SetShouldWireframeRenderNode(false)
487 Объявляет — FGraphPanelSelectionSet SelectionSet = GetSelectedNodes();
488 Вызывает GetGraphPanel()->SelectionManager.SetSelectionSet(SelectionSet)
```

<a id="sym-131796"></a>

## SDataflowGraphEditor::GetMessageText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 491 · function

```
FText SDataflowGraphEditor::GetMessageText(const UDataflowEdNode & Node) const
```

AST · строки 491–509

```
493 Объявляет — FText MessageText;
494 Если (LogMessages)
496   Если (TSharedPtr<const FDataflowNode> DataflowNode = Node.GetDataflowNode())
498     Объявляет — using namespace UE::Dataflow;
499     Объявляет — TArray<FContext::FLogMessage> Messages;
500     Вызывает LogMessages->GetMessageForNode(*DataflowNode, Messages)
502     Перебор — for (const FContext::FLogMessage& Message : Messages)
504       Записывает в MessageText значение FText::Format(LOCTEXT("NodeLogMessageFormat", "{0}\n[{1}] - {2}"), MessageText, FTokenizedMessage::GetSeverityText(Message.Severity), Message.Text)
508 Возвращает MessageText
```

<a id="sym-131797"></a>

## SDataflowGraphEditor::GetMessageMaxSeverity

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 511 · function

```
EMessageSeverity::Type SDataflowGraphEditor::GetMessageMaxSeverity(const UDataflowEdNode & Node) const
```

AST · строки 511–522

```
513 Объявляет — EMessageSeverity::Type OutSeverity = EMessageSeverity::Info;
514 Если (LogMessages)
516   Если (TSharedPtr<const FDataflowNode> DataflowNode = Node.GetDataflowNode())
518     Записывает в OutSeverity значение LogMessages->GetMaxSeverityForNode(*DataflowNode)
521 Возвращает OutSeverity
```

<a id="sym-131798"></a>

## SDataflowGraphEditor::EvaluateNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 524 · function

```
void SDataflowGraphEditor::EvaluateNode()
```

AST · строки 524–561

```
526 Вызывает UE_LOGF(LogChaosDataflow, VeryVerbose, "SDataflowGraphEditor::EvaluateNode(): Nodes [%ls]", *FString::JoinBy(GetSelectedNodes().Array(), TEXT(", "), [](const UObject* SelectedNode) { return Cast<UDataflowEdNode>(SelectedNode) && Cast<UDataflowEdNode>(SelectedNode)->GetDataflowNode() ? Cast<UDataflowEdNode>(SelectedNode)->GetDataflowNode()->GetName().ToString() : FString(); }))
533 Объявляет — using namespace UE::Dataflow;
535 Перебор — for (UObject* Node : GetSelectedNodes())
537   Если (UDataflowEdNode* const EdNode = Cast<UDataflowEdNode>(Node))
539     Если (const TSharedPtr<FGraph> DataflowGraph = EdNode->GetDataflowGraph())
541       Если (const TSharedPtr<FDataflowNode> DataflowNode = DataflowGraph->FindBaseNode(EdNode->GetDataflowNodeGuid()))
543         Если (DataflowNode->IsActive())
545           Вызывает DataflowNode->Invalidate()
547           Если (EvaluateGraphCallback)
549             Вызывает EvaluateGraphCallback(DataflowNode.Get(), nullptr)
551           Иначе
553             Объявляет — FContextThreaded DefaultContext;
554             Вызывает DefaultContext.Evaluate(DataflowNode.Get(), nullptr)
```

<a id="sym-131799"></a>

## SDataflowGraphEditor::EvaluateNode::__anon989205060402

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 528 · function

```
SDataflowGraphEditor::EvaluateNode::__anon989205060402(const UObject* SelectedNode)
```

Лямбда AST · строки 528–531

```
527 Захват лямбды — []
529 Возвращает Cast<UDataflowEdNode>(SelectedNode) && Cast<UDataflowEdNode>(SelectedNode)->GetDataflowNode() ? Cast<UDataflowEdNode>(SelectedNode)->GetDataflowNode()->GetName().ToString() : FString()
```

<a id="sym-131800"></a>

## SDataflowGraphEditor::FreezeNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 563 · function

```
void SDataflowGraphEditor::FreezeNodes()
```

AST · строки 563–569

```
565 Если (UE::Dataflow::FContext* const DataflowContext = GetDataflowContext().Get())
567   Вызывает FDataflowEditorCommands::FreezeNodes(*DataflowContext, GetSelectedNodes())
```

<a id="sym-131801"></a>

## SDataflowGraphEditor::UnfreezeNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 571 · function

```
void SDataflowGraphEditor::UnfreezeNodes()
```

AST · строки 571–577

```
573 Если (UE::Dataflow::FContext* const DataflowContext = GetDataflowContext().Get())
575   Вызывает FDataflowEditorCommands::UnfreezeNodes(*DataflowContext, GetSelectedNodes())
```

<a id="sym-131802"></a>

## SDataflowGraphEditor::DeleteNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 579 · function

```
void SDataflowGraphEditor::DeleteNode()
```

AST · строки 579–595

```
581 Если (TStrongObjectPtr<UEdGraph> EdGraph = EdGraphWeakPtr.Pin())
583   Если (DetailsView)
585     Вызывает DetailsView->SetStructureData(nullptr)
588   Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetSelectedNodes();
589   Если (SelectedNodes.Num() > 0)
591     Вызывает FDataflowEditorCommands::DeleteNodes(EdGraph.Get(), SelectedNodes)
592     Вызывает OnNodeDeletedMulticast.Broadcast(SelectedNodes)
```

<a id="sym-131803"></a>

## SDataflowGraphEditor::RenameNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 597 · function

```
void SDataflowGraphEditor::RenameNode()
```

AST · строки 597–619

```
599 Если (TStrongObjectPtr<UEdGraph> EdGraph = EdGraphWeakPtr.Pin())
601   Объявляет — const TSharedPtr<SDataflowGraphEditor>& DataflowGraphEditor = SharedThis(this);
602   Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetSelectedNodes();
604   Если (SelectedNodes.Num() == 1)
606     Если (CanRenameNode())
608       Если (UDataflowEdNode* SelectedNode = Cast<UDataflowEdNode>(*SelectedNodes.CreateConstIterator()))
610         Вызывает FDataflowEditorCommands::RenameNode(DataflowGraphEditor, SelectedNode)
612       Иначе
612         Если (UEdGraphNode_Comment* SelectedCommentNode = Cast<UEdGraphNode_Comment>(*SelectedNodes.CreateConstIterator()))
614           Вызывает FDataflowEditorCommands::RenameNode(DataflowGraphEditor, SelectedCommentNode)
```

<a id="sym-131804"></a>

## SDataflowGraphEditor::CanRenameNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 621 · function

```
bool SDataflowGraphEditor::CanRenameNode() const
```

AST · строки 621–641

```
623 Если (!IsEditable())
625   Возвращает false
627 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
628 Если (SelectedNodes.Num() == 1)
630   Если (UDataflowEdNode* SelectedNode = Cast<UDataflowEdNode>(*SelectedNodes.CreateConstIterator()))
632     Возвращает SelectedNode->bCanRenameNode
634   Иначе
634     Если (UEdGraphNode_Comment* SelectedCommentNode = Cast<UEdGraphNode_Comment>(*SelectedNodes.CreateConstIterator()))
636       Возвращает SelectedCommentNode->bCanRenameNode
640 Возвращает false
```

<a id="sym-131805"></a>

## SDataflowGraphEditor::AddNewVariable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 643 · function

```
void SDataflowGraphEditor::AddNewVariable() const
```

AST · строки 643–649

```
645 Если (UDataflow* DataflowAsset = GetDataflowAsset())
647   Вызывает UE::Dataflow::FEditAssetUtils::AddNewVariable(DataflowAsset)
```

<a id="sym-131806"></a>

## SDataflowGraphEditor::AddNewSubGraph

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 651 · function

```
void SDataflowGraphEditor::AddNewSubGraph() const
```

AST · строки 651–667

```
653 Если (UDataflow* DataflowAsset = GetDataflowAsset())
655   Объявляет — const FName NewSubGraphName = UE::Dataflow::FEditAssetUtils::AddNewSubGraph(DataflowAsset);
656   Если (UDataflowSubGraph* SubGraph = DataflowAsset->FindSubGraphByName(NewSubGraphName))
658     Объявляет — static const FName InputNodeName = "Input";
659     Объявляет — static const FVector2D InputNodePos { -100, 0 };
660     Вызывает UE::Dataflow::FEditAssetUtils::AddNewNode(SubGraph, InputNodePos, InputNodeName, FDataflowSubGraphInputNode::StaticType(), nullptr)
662     Объявляет — static const FName OutputNodeName = "Output";
663     Объявляет — static const FVector2D OutputNodePos{ +100, 0 };
664     Вызывает UE::Dataflow::FEditAssetUtils::AddNewNode(SubGraph, OutputNodePos, OutputNodeName, FDataflowSubGraphOutputNode::StaticType(), nullptr)
```

<a id="sym-131807"></a>

## SDataflowGraphEditor::OnSelectedNodesChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 669 · function

```
void SDataflowGraphEditor::OnSelectedNodesChanged(const TSet<UObject * > & NewSelection)
```

AST · строки 669–692

```
672 Вызывает ensureMsgf(!SelectedGraphEditor.IsValid(), TEXT("Two different editors cannot have their selection changed at once."))
673 Записывает в SelectedGraphEditor значение StaticCastSharedRef<SDataflowGraphEditor>(AsShared()).ToWeakPtr()
675 Вызывает OnSelectionChangedMulticast.Broadcast(NewSelection)
677 Если (DetailsView)
679   Если (UDataflow* DataflowAsset = GetDataflowAsset())
681     Объявляет — auto AsObjectPointers = [](const TSet<UObject*>& Set) { TSet<TObjectPtr<UObject> > Objs; for (UObject* Elem : Set) Objs.Add(Elem); return Objs; };
686     Вызывает FDataflowEditorCommands::OnSelectedNodesChanged(DetailsView, AssetOwner.Get(), DataflowAsset, AsObjectPointers(NewSelection))
691 Вызывает SelectedGraphEditor.Reset()
```

<a id="sym-131808"></a>

## SDataflowGraphEditor::OnSelectedNodesChanged::__anon989205060502

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 681 · function

```
SDataflowGraphEditor::OnSelectedNodesChanged::__anon989205060502(const TSet<UObject*>& Set)
```

Лямбда AST · строки 681–684

```
681 Захват лямбды — []
682 Объявляет — TSet<TObjectPtr<UObject> > Objs;
682 Перебор — for (UObject* Elem : Set)
682   Вызывает Objs.Add(Elem)
683 Возвращает Objs
```

<a id="sym-131809"></a>

## SDataflowGraphEditor::OnKeyDown

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 694 · function

```
FReply SDataflowGraphEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 694–717

```
696 Если (InKeyEvent.GetKey() == EKeys::LeftControl)
698   Записывает в LeftControlKeyDown значение true
700 Если (InKeyEvent.GetKey() == EKeys::RightControl)
702   Записывает в RightControlKeyDown значение true
704 Если (InKeyEvent.GetKey() == EKeys::LeftAlt)
706   Записывает в LeftAltKeyDown значение true
708 Если (InKeyEvent.GetKey() == EKeys::RightAlt)
710   Записывает в RightAltKeyDown значение true
712 Если (InKeyEvent.GetKey() == EKeys::V)
714   Записывает в VKeyDown значение true
716 Возвращает SGraphEditor::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-131810"></a>

## SDataflowGraphEditor::IsControlDown

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 719 · function

```
bool SDataflowGraphEditor::IsControlDown() const
```

AST · строки 719–722

```
721 Возвращает LeftControlKeyDown || RightControlKeyDown
```

<a id="sym-131811"></a>

## SDataflowGraphEditor::IsAltDown

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 724 · function

```
bool SDataflowGraphEditor::IsAltDown() const
```

AST · строки 724–727

```
726 Возвращает LeftAltKeyDown || RightAltKeyDown
```

<a id="sym-131812"></a>

## SDataflowGraphEditor::OnKeyUp

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 732 · function

```
FReply SDataflowGraphEditor::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 732–759

```
734 Если (InKeyEvent.GetKey() == EKeys::LeftControl)
736   Записывает в LeftControlKeyDown значение false
738 Если (InKeyEvent.GetKey() == EKeys::RightControl)
740   Записывает в RightControlKeyDown значение false
742 Если (InKeyEvent.GetKey() == EKeys::LeftAlt)
744   Записывает в LeftAltKeyDown значение false
746 Если (InKeyEvent.GetKey() == EKeys::RightAlt)
748   Записывает в RightAltKeyDown значение false
750 Если (InKeyEvent.GetKey() == EKeys::V)
752   Записывает в VKeyDown значение false
754 Если (InKeyEvent.GetKey() == EKeys::LeftControl)
756   Возвращает FReply::Unhandled()
758 Возвращает SGraphEditor::OnKeyUp(MyGeometry, InKeyEvent)
```

<a id="sym-131813"></a>

## SDataflowGraphEditor::OnDragOver

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 762 · function

```
FReply SDataflowGraphEditor::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 762–769

```
764 Если (TSharedPtr<FBoneDragDropOp> SchemeDragDropOp = DragDropEvent.GetOperationAs<FBoneDragDropOp>())
766   Возвращает FReply::Handled()
768 Возвращает FReply::Unhandled()
```

<a id="sym-131814"></a>

## SDataflowGraphEditor::OnDrop

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 772 · function

```
FReply SDataflowGraphEditor::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 772–782

```
774 Если (TSharedPtr<FBoneDragDropOp> SchemeDragDropOp = DragDropEvent.GetOperationAs<FBoneDragDropOp>())
776   Если (OnDragDropEventCallback)
778     Вызывает OnDragDropEventCallback(MyGeometry,DragDropEvent)
781 Возвращает SGraphEditor::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-131815"></a>

## SDataflowGraphEditor::CreateComment

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 809 · function

```
void SDataflowGraphEditor::CreateComment()
```

AST · строки 809–818

```
811 Если (TStrongObjectPtr<UEdGraph> EdGraph = EdGraphWeakPtr.Pin())
813   Объявляет — const TSharedPtr<SGraphEditor>& InGraphEditor = SharedThis(GetGraphEditor());
815   Объявляет — TSharedPtr<FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode> CommentAction = FAssetSchemaAction_Dataflow_CreateCommentNode_DataflowEdNode::CreateAction(EdGraph.Get(), InGraphEditor);
816   Вызывает CommentAction->PerformAction(EdGraph.Get(), nullptr, GetGraphEditor()->GetPasteLocation2f(), false)
```

<a id="sym-131816"></a>

## SDataflowGraphEditor::AlignTop

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 820 · function

```
void SDataflowGraphEditor::AlignTop()
```

AST · строки 820–823

```
822 Вызывает GetGraphEditor()->OnAlignTop()
```

<a id="sym-131817"></a>

## SDataflowGraphEditor::AlignMiddle

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 825 · function

```
void SDataflowGraphEditor::AlignMiddle()
```

AST · строки 825–828

```
827 Вызывает GetGraphEditor()->OnAlignMiddle()
```

<a id="sym-131818"></a>

## SDataflowGraphEditor::AlignBottom

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 830 · function

```
void SDataflowGraphEditor::AlignBottom()
```

AST · строки 830–833

```
832 Вызывает GetGraphEditor()->OnAlignBottom()
```

<a id="sym-131819"></a>

## SDataflowGraphEditor::AlignLeft

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 835 · function

```
void SDataflowGraphEditor::AlignLeft()
```

AST · строки 835–838

```
837 Вызывает GetGraphEditor()->OnAlignLeft()
```

<a id="sym-131820"></a>

## SDataflowGraphEditor::AlignCenter

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 840 · function

```
void SDataflowGraphEditor::AlignCenter()
```

AST · строки 840–843

```
842 Вызывает GetGraphEditor()->OnAlignCenter()
```

<a id="sym-131821"></a>

## SDataflowGraphEditor::AlignRight

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 845 · function

```
void SDataflowGraphEditor::AlignRight()
```

AST · строки 845–848

```
847 Вызывает GetGraphEditor()->OnAlignRight()
```

<a id="sym-131822"></a>

## SDataflowGraphEditor::StraightenConnections

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 850 · function

```
void SDataflowGraphEditor::StraightenConnections()
```

AST · строки 850–858

```
854 Если (IsEditable())
856   Вызывает GetGraphEditor()->OnStraightenConnections()
```

<a id="sym-131823"></a>

## SDataflowGraphEditor::DistributeHorizontally

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 860 · function

```
void SDataflowGraphEditor::DistributeHorizontally()
```

AST · строки 860–863

```
862 Вызывает GetGraphEditor()->OnDistributeNodesH()
```

<a id="sym-131824"></a>

## SDataflowGraphEditor::DistributeVertically

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 865 · function

```
void SDataflowGraphEditor::DistributeVertically()
```

AST · строки 865–868

```
867 Вызывает GetGraphEditor()->OnDistributeNodesV()
```

<a id="sym-131825"></a>

## SDataflowGraphEditor::ToggleEnabledState

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 870 · function

```
void SDataflowGraphEditor::ToggleEnabledState()
```

AST · строки 870–876

```
872 Если (UDataflow* DataflowAsset = GetDataflowAsset())
874   Вызывает FDataflowEditorCommands::ToggleEnabledState(DataflowAsset)
```

<a id="sym-131826"></a>

## SDataflowGraphEditor::OnAddOptionPin

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 878 · function

```
void SDataflowGraphEditor::OnAddOptionPin()
```

AST · строки 878–913

```
880 Если (TStrongObjectPtr<UEdGraph> EdGraph = EdGraphWeakPtr.Pin())
882   Если (UDataflow* DataflowAsset = UDataflow::GetDataflowAssetFromEdGraph(EdGraph.Get()))
884     Объявляет — FDataflowAssetEdit Edit = DataflowAsset->EditDataflow();
885     Если (UE::Dataflow::FGraph* const DataflowGraph = Edit.GetGraph())
887       Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetSelectedNodes();
890       Цикл — for (FGraphPanelSelectionSet::TConstIterator It(SelectedNodes); It; ++It)
892         Объявляет — UDataflowEdNode* const EdNode = CastChecked<UDataflowEdNode>(*It);
894         Если (const TSharedPtr<FDataflowNode> Node = DataflowGraph->FindBaseNode(EdNode->DataflowNodeGuid))
896           Если (Node->CanAddPin())
898             Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddOptionPin", "Add Option Pin"));
899             Вызывает DataflowAsset->Modify()
900             Вызывает EdGraph->Modify()
901             Вызывает EdNode->Modify()
903             Вызывает EdNode->AddOptionPin()
905             Объявляет — const UDataflowSchema* const Schema = CastChecked<UDataflowSchema>(EdGraph->GetSchema());
906             Вызывает Schema->ReconstructNode(*EdNode)
```

<a id="sym-131827"></a>

## SDataflowGraphEditor::CanAddOptionPin

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 915 · function

```
bool SDataflowGraphEditor::CanAddOptionPin() const
```

AST · строки 915–952

```
917 Объявляет — bool bCanAddOptionPin = false;
919 Если (TStrongObjectPtr<UEdGraph> EdGraph = EdGraphWeakPtr.Pin())
921   Если (UDataflow* DataflowAsset = UDataflow::GetDataflowAssetFromEdGraph(EdGraph.Get()))
923     Если (const UE::Dataflow::FGraph* const DataflowGraph = DataflowAsset->GetDataflow().Get())
925       Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetSelectedNodes();
928       Цикл — for (FGraphPanelSelectionSet::TConstIterator It(SelectedNodes); It; ++It)
930         Если (const UDataflowEdNode* const EdNode = Cast<UDataflowEdNode>(*It))
932           Если (const TSharedPtr<const FDataflowNode> Node = DataflowGraph->FindBaseNode(EdNode->DataflowNodeGuid))
934             Записывает в bCanAddOptionPin значение Node->CanAddPin()
936           Иначе
938             Записывает в bCanAddOptionPin значение false
941           Если (!bCanAddOptionPin)
943             Выходит из ближайшего цикла или switch — break;
951 Возвращает bCanAddOptionPin && IsEditable()
```

<a id="sym-131828"></a>

## SDataflowGraphEditor::OnRemoveOptionPin

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 954 · function

```
void SDataflowGraphEditor::OnRemoveOptionPin()
```

AST · строки 954–989

```
956 Если (TStrongObjectPtr<UEdGraph> EdGraph = EdGraphWeakPtr.Pin())
958   Если (UDataflow* DataflowAsset = UDataflow::GetDataflowAssetFromEdGraph(EdGraph.Get()))
960     Объявляет — FDataflowAssetEdit Edit = DataflowAsset->EditDataflow();
961     Если (UE::Dataflow::FGraph* const DataflowGraph = Edit.GetGraph())
963       Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetSelectedNodes();
966       Цикл — for (FGraphPanelSelectionSet::TConstIterator It(SelectedNodes); It; ++It)
968         Объявляет — UDataflowEdNode* const EdNode = CastChecked<UDataflowEdNode>(*It);
970         Если (const TSharedPtr<FDataflowNode> Node = DataflowGraph->FindBaseNode(EdNode->DataflowNodeGuid))
972           Если (Node->CanRemovePin())
974             Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveOptionPin", "Remove Option Pin"));
975             Вызывает DataflowAsset->Modify()
976             Вызывает EdGraph->Modify()
977             Вызывает EdNode->Modify()
979             Вызывает EdNode->RemoveOptionPin()
981             Объявляет — const UDataflowSchema* const Schema = CastChecked<UDataflowSchema>(EdGraph->GetSchema());
982             Вызывает Schema->ReconstructNode(*EdNode)
```

<a id="sym-131829"></a>

## SDataflowGraphEditor::CanRemoveOptionPin

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 991 · function

```
bool SDataflowGraphEditor::CanRemoveOptionPin() const
```

AST · строки 991–1028

```
993 Объявляет — bool bCanRemoveOptionPin = false;
995 Если (TStrongObjectPtr<UEdGraph> EdGraph = EdGraphWeakPtr.Pin())
997   Если (UDataflow* DataflowAsset = UDataflow::GetDataflowAssetFromEdGraph(EdGraph.Get()))
999     Если (const UE::Dataflow::FGraph* const DataflowGraph = DataflowAsset->GetDataflow().Get())
1001       Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetSelectedNodes();
1004       Цикл — for (FGraphPanelSelectionSet::TConstIterator It(SelectedNodes); It; ++It)
1006         Если (const UDataflowEdNode* const EdNode = Cast<UDataflowEdNode>(*It))
1008           Если (const TSharedPtr<const FDataflowNode> Node = DataflowGraph->FindBaseNode(EdNode->DataflowNodeGuid))
1010             Записывает в bCanRemoveOptionPin значение Node->CanRemovePin()
1012           Иначе
1014             Записывает в bCanRemoveOptionPin значение false
1017           Если (!bCanRemoveOptionPin)
1019             Выходит из ближайшего цикла или switch — break;
1027 Возвращает bCanRemoveOptionPin && IsEditable()
```

<a id="sym-131830"></a>

## SDataflowGraphEditor::DuplicateSelectedNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1030 · function

```
void SDataflowGraphEditor::DuplicateSelectedNodes()
```

AST · строки 1030–1042

```
1032 Если (TStrongObjectPtr<UEdGraph> EdGraph = EdGraphWeakPtr.Pin())
1034   Объявляет — const TSharedPtr<SDataflowGraphEditor>& DataflowGraphEditor = SharedThis(this);
1035   Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetSelectedNodes();
1037   Если (SelectedNodes.Num() > 0)
1039     Вызывает FDataflowEditorCommands::DuplicateNodes(EdGraph.Get(), DataflowGraphEditor, SelectedNodes)
```

<a id="sym-131831"></a>

## SDataflowGraphEditor::ZoomToFitGraph

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1044 · function

```
void SDataflowGraphEditor::ZoomToFitGraph()
```

AST · строки 1044–1048

```
1046 Объявляет — constexpr bool bOnlySelection = true;
1047 Вызывает ZoomToFit(bOnlySelection)
```

<a id="sym-131832"></a>

## SDataflowGraphEditor::GetPinVisibility

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1050 · function

```
bool SDataflowGraphEditor::GetPinVisibility(SGraphEditor::EPinVisibility PinVisibility) const
```

AST · строки 1050–1057

```
1052 Если (const SGraphPanel* GraphPanel = GetGraphPanel())
1054   Возвращает GraphPanel->GetPinVisibility() == PinVisibility
1056 Возвращает false
```

<a id="sym-131833"></a>

## SDataflowGraphEditor::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1059 · function

```
void SDataflowGraphEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1059–1063

```
1061 Вызывает Collector.AddReferencedObject(EdGraphWeakPtr)
1062 Вызывает Collector.AddReferencedObject(AssetOwner)
```

<a id="sym-131834"></a>

## SDataflowGraphEditor::CopySelectedNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1065 · function

```
void SDataflowGraphEditor::CopySelectedNodes()
```

AST · строки 1065–1077

```
1067 Если (TStrongObjectPtr<UEdGraph> EdGraph = EdGraphWeakPtr.Pin())
1069   Объявляет — const TSharedPtr<SDataflowGraphEditor>& DataflowGraphEditor = SharedThis(this);
1070   Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetSelectedNodes();
1072   Если (SelectedNodes.Num() > 0)
1074     Вызывает FDataflowEditorCommands::CopyNodes(EdGraph.Get(), DataflowGraphEditor, SelectedNodes)
```

<a id="sym-131835"></a>

## SDataflowGraphEditor::CutSelectedNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1079 · function

```
void SDataflowGraphEditor::CutSelectedNodes()
```

AST · строки 1079–1093

```
1081 Если (TStrongObjectPtr<UEdGraph> EdGraph = EdGraphWeakPtr.Pin())
1083   Объявляет — const TSharedPtr<SDataflowGraphEditor>& DataflowGraphEditor = SharedThis(this);
1084   Объявляет — const FGraphPanelSelectionSet& SelectedNodes = GetSelectedNodes();
1086   Если (SelectedNodes.Num() > 0)
1088     Вызывает FDataflowEditorCommands::CopyNodes(EdGraph.Get(), DataflowGraphEditor, SelectedNodes)
1090     Вызывает FDataflowEditorCommands::DeleteNodes(EdGraph.Get(), SelectedNodes)
```

<a id="sym-131836"></a>

## SDataflowGraphEditor::PasteSelectedNodes

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1095 · function

```
void SDataflowGraphEditor::PasteSelectedNodes()
```

AST · строки 1095–1103

```
1097 Если (TStrongObjectPtr<UEdGraph> EdGraph = EdGraphWeakPtr.Pin())
1099   Объявляет — const TSharedPtr<SDataflowGraphEditor>& DataflowGraphEditor = SharedThis(this);
1101   Вызывает FDataflowEditorCommands::PasteNodes(EdGraph.Get(), DataflowGraphEditor)
```

<a id="sym-131837"></a>

## SDataflowGraphEditor::OnStartWatchingPin

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1105 · function

```
void SDataflowGraphEditor::OnStartWatchingPin()
```

AST · строки 1105–1114

```
1107 Если (const UEdGraphPin* Pin = GetGraphPinForMenu())
1109   Если (UDataflowEdNode* EdNode = Cast<UDataflowEdNode>(Pin->GetOwningNode()))
1111     Вызывает EdNode->WatchPin(Pin, true)
```

<a id="sym-131838"></a>

## SDataflowGraphEditor::CanStartWatchingPin

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1116 · function

```
bool SDataflowGraphEditor::CanStartWatchingPin() const
```

AST · строки 1116–1119

```
1118 Возвращает !CanStopWatchingPin()
```

<a id="sym-131839"></a>

## SDataflowGraphEditor::OnStopWatchingPin

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1121 · function

```
void SDataflowGraphEditor::OnStopWatchingPin()
```

AST · строки 1121–1130

```
1123 Если (const UEdGraphPin* Pin = GetGraphPinForMenu())
1125   Если (UDataflowEdNode* EdNode = Cast<UDataflowEdNode>(Pin->GetOwningNode()))
1127     Вызывает EdNode->WatchPin(Pin, false)
```

<a id="sym-131840"></a>

## SDataflowGraphEditor::CanStopWatchingPin

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1132 · function

```
bool SDataflowGraphEditor::CanStopWatchingPin() const
```

AST · строки 1132–1142

```
1134 Если (UEdGraphPin* Pin = const_cast<SDataflowGraphEditor*>(this)->GetGraphPinForMenu())
1136   Если (const UDataflowEdNode* EdNode = Cast<UDataflowEdNode>(Pin->GetOwningNode()))
1138     Возвращает EdNode->IsPinWatched(Pin)
1141 Возвращает false
```

<a id="sym-131841"></a>

## SDataflowGraphEditor::OnPromoteToVariable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1144 · function

```
void SDataflowGraphEditor::OnPromoteToVariable()
```

AST · строки 1144–1196

```
1146 Если (UEdGraphPin* Pin = GetGraphPinForMenu())
1148   Если (UDataflowEdNode* EdNode = Cast<UDataflowEdNode>(Pin->GetOwningNode()))
1150     Если (UDataflow* DataflowAsset = GetDataflowAsset())
1152       Объявляет — FDataflowInput* DataflowInput = nullptr;
1153       Если (TSharedPtr<FDataflowNode> DataflowNode = EdNode->GetDataflowNode())
1155         Записывает в DataflowInput значение DataflowNode->FindInput(Pin->PinName)
1157       Если (DataflowInput)
1160         Объявляет — using namespace UE::Dataflow::Type;
1161         Объявляет — const FPropertyBagPropertyDesc TemplateDesc = GetPropertyBagPropertyDescFromDataflowConnection(*DataflowInput);
1162         Объявляет — const FName NewVariableName = UE::Dataflow::FEditAssetUtils::AddNewVariable(DataflowAsset, Pin->PinName, TemplateDesc);
1165         Если (UEdGraph* ParentGraph = EdNode->GetGraph())
1167           Если (TSharedPtr<FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode> VariableNodeAction = FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::CreateAction(ParentGraph, "FGetDataflowVariableNode", NewVariableName))
1169             Объявляет — const FVector2f Location = EdNode->GetPosition() - FVector2f(200, 0);
1170             Объявляет — UDataflowEdNode* VariableEdNode = Cast<UDataflowEdNode>(VariableNodeAction->PerformAction(ParentGraph, nullptr, Location, false));
1171             Если (VariableEdNode)
1173               Если (TSharedPtr<FGetDataflowVariableNode> VariableNode = StaticCastSharedPtr<FGetDataflowVariableNode>(VariableEdNode->GetDataflowNode()))
1175                 Вызывает VariableNode->SetVariable(DataflowAsset, NewVariableName)
1176                 Вызывает VariableEdNode->UpdatePinsFromDataflowNode()
1177                 Вызывает ParentGraph->NotifyNodeChanged(VariableEdNode)
1182               Если (UEdGraphPin* VariableNodePin = VariableEdNode->GetPinAt(0))
1184                 Вызывает ParentGraph->GetSchema()->TryCreateConnection(VariableNodePin, Pin)
1187               Вызывает ParentGraph->NotifyGraphChanged()
```

<a id="sym-131842"></a>

## SDataflowGraphEditor::CanPromoteToVariable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1198 · function

```
bool SDataflowGraphEditor::CanPromoteToVariable() const
```

AST · строки 1198–1205

```
1200 Если (UEdGraphPin* Pin = const_cast<SDataflowGraphEditor*>(this)->GetGraphPinForMenu())
1202   Возвращает !(Pin->HasAnyConnections()) && IsEditable()
1204 Возвращает false
```

<a id="sym-131843"></a>

## SDataflowGraphEditor::InitGraphEditorMessageBar

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1207 · function

```
void SDataflowGraphEditor::InitGraphEditorMessageBar()
```

AST · строки 1207–1263

```
1209 Операция — SAssignNew(MessageBar, SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .FillWidth(1.0f) .Padding(FMargin(0.0f, 0.0f, 0.f, 15.f)) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush(TEXT("BlackBrush"))) .BorderBackgroundColor(FLinearColor::Red) .Padding(FMargin(20.f, 5.0f, 20.f, 5.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 0.f, 0.f)) .FillWidth(1.0f) [ SNew(STextBlock) .Text(this, &SDataflowGraphEditor::GetGraphEditorOverlayText) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 14)) ] ] ]
1234 Объявляет — auto UpdateGraphForEvalEnabled = [this](bool bGraphEvalEnabled) { if (EdGraphObj) { for (UEdGraphNode* const Node : EdGraphObj->Nodes) { Node->SetForceDisplayAsDisabled(!bGraphEvalEnabled); } } if (MessageBar) { MessageBar->SetVisibility(bGraphEvalEnabled ? EVisibility::Collapsed : EVisibility::SelfHitTestInvisible); } MessageBarText = bGraphEvalEnabled ? FText() : LOCTEXT("DataflowGraphEditorOverlayTextPaused", "GRAPH EVALUATION PAUSED"); };
1251 Объявляет — IConsoleVariable* const ConsoleVar = IConsoleManager::Get().FindConsoleVariable(TEXT("p.Dataflow.EnableGraphEval"));
1252 Объявляет — const bool bDataflowEnableGraphEval = ConsoleVar ? ConsoleVar->GetBool() : true;
1253 Вызывает UpdateGraphForEvalEnabled(bDataflowEnableGraphEval)
1255 Если (ConsoleVar)
1257   Записывает в CVarChangedDelegateHandle значение ConsoleVar->OnChangedDelegate().AddLambda([this, UpdateGraphForEvalEnabled](IConsoleVariable* Var) { const bool bEvalEnabled = Var->GetBool(); UpdateGraphForEvalEnabled(bEvalEnabled); })
```

<a id="sym-131844"></a>

## SDataflowGraphEditor::InitGraphEditorMessageBar::__anon989205060602

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1235 · function

```
SDataflowGraphEditor::InitGraphEditorMessageBar::__anon989205060602(bool bGraphEvalEnabled)
```

Лямбда AST · строки 1235–1249

```
1234 Захват лямбды — [this]
1236 Если (EdGraphObj)
1238   Перебор — for (UEdGraphNode* const Node : EdGraphObj->Nodes)
1240     Вызывает Node->SetForceDisplayAsDisabled(!bGraphEvalEnabled)
1244 Если (MessageBar)
1246   Вызывает MessageBar->SetVisibility(bGraphEvalEnabled ? EVisibility::Collapsed : EVisibility::SelfHitTestInvisible)
1248 Записывает в MessageBarText значение bGraphEvalEnabled ? FText() : LOCTEXT("DataflowGraphEditorOverlayTextPaused", "GRAPH EVALUATION PAUSED")
```

<a id="sym-131845"></a>

## SDataflowGraphEditor::InitGraphEditorMessageBar::__anon989205060702

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1258 · function

```
SDataflowGraphEditor::InitGraphEditorMessageBar::__anon989205060702(IConsoleVariable* Var)
```

Лямбда AST · строки 1258–1261

```
1257 Захват лямбды — [this, UpdateGraphForEvalEnabled]
1259 Объявляет — const bool bEvalEnabled = Var->GetBool();
1260 Вызывает UpdateGraphForEvalEnabled(bEvalEnabled)
```

<a id="sym-131846"></a>

## SDataflowGraphEditor::InitEvaluationProgressBar

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1265 · function

```
void SDataflowGraphEditor::InitEvaluationProgressBar()
```

AST · строки 1265–1412

```
1267 Объявляет — const FSlateBrush* OverlayBrush = FAppStyle::Get().GetBrush("EditorViewport.OverlayBrush");
1269 Объявляет — auto GetBarVisibility = [this]() ->EVisibility { bool bVisible = false; if (TSharedPtr<UE::Dataflow::FContext> Context = GetDataflowContext()) { bVisible = Context->IsAsyncEvaluating(); } if (bVisible == false && DataflowEditor) { if (TObjectPtr<UDataflowBaseContent> EditorContent = DataflowEditor->GetEditorContent()) { if (TSharedPtr<UE::Dataflow::IDataflowEvaluator> Evaluator = EditorContent->GetDataflowEvalutor()) { bVisible = Evaluator->IsRunning(); } } } return bVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; };
1289 Объявляет — auto GetProgressText = [this]() -> FText { FText ProgressText; if (TSharedPtr<UE::Dataflow::FContext> Context = GetDataflowContext()) { int32 NumPendingTasks = 0; int32 NumRunningTasks = 0; int32 NumCompletedTasks = 0; Context->GetAsyncEvaluationStats(NumPendingTasks, NumRunningTasks, NumCompletedTasks); ProgressText = FText::Format( LOCTEXT("DataflowGraphEditor_ProgressText", "Pending: {0} | Running: {1} | Completed: {2}"), NumPendingTasks, NumRunningTasks, NumCompletedTasks ); if (NumPendingTasks == 0) { if (TObjectPtr<UDataflowBaseContent> EditorContent = DataflowEditor->GetEditorContent()) { if (TSharedPtr<UE::Dataflow::IDataflowEvaluator> Evaluator = EditorContent->GetDataflowEvalutor()) { ProgressText = Evaluator->GetProgressMessage(); } } } } return ProgressText; };
1319 Объявляет — auto GetProgressPercent = [this]() -> float { float Percent = 0.f; if (TSharedPtr<UE::Dataflow::FContext> Context = GetDataflowContext()) { int32 NumPendingTasks = 0; int32 NumRunningTasks = 0; int32 NumCompletedTasks = 0; Context->GetAsyncEvaluationStats(NumPendingTasks, NumRunningTasks, NumCompletedTasks); const int32 TotalTasks = (NumPendingTasks + NumRunningTasks + NumCompletedTasks); if (TotalTasks > 0) { Percent = static_cast<float>(NumCompletedTasks) / static_cast<float>(TotalTasks); } if (NumPendingTasks == 0) { if (TObjectPtr<UDataflowBaseContent> EditorContent = DataflowEditor->GetEditorContent()) { if (TSharedPtr<UE::Dataflow::IDataflowEvaluator> Evaluator = EditorContent->GetDataflowEvalutor()) { Percent = Evaluator->GetProgress(); } } } } return Percent; };
1349 Объявляет — auto OnCancel = [this]() -> FReply { if (TSharedPtr<UE::Dataflow::FContext> Context = GetDataflowContext()) { Context->CancelAsyncEvaluation(); } return FReply::Handled(); };
1358 Операция — SAssignNew(EvaluationProgressBar, SHorizontalBox) .Visibility_Lambda(GetBarVisibility) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .FillWidth(1.0) .Padding(FMargin(0.0f, 0.0f, 0.f, 15.f)) [ SNew(SBorder) .BorderImage(OverlayBrush) [ SNew(SHorizontalBox) // Text + progress bar + SHorizontalBox::Slot() .AutoWidth() .Padding(8) [ SNew(SVerticalBox) // Progress text + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(4) [ SNew(STextBlock) .Text_Lambda(GetProgressText) ] // Progress bar + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(4) [ SNew(SProgressBar) .Percent_Lambda(GetProgressPercent) ] ] // Cancel button + SHorizontalBox::Slot() .AutoWidth() .Padding(8) [ SNew(SButton) .Text(LOCTEXT("DataflowGraphEditor_CancelText", "Cancel")) .ToolTipText(LOCTEXT("DataflowGraphEditor_CancelTooltip", "Cancel current evaluation")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda(OnCancel) ] ] ]
```

<a id="sym-131847"></a>

## SDataflowGraphEditor::InitEvaluationProgressBar::__anon989205060802

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1270 · function

```
EVisibility SDataflowGraphEditor::InitEvaluationProgressBar::__anon989205060802()
```

Лямбда AST · строки 1270–1287

```
1269 Захват лямбды — [this]
1271 Объявляет — bool bVisible = false;
1272 Если (TSharedPtr<UE::Dataflow::FContext> Context = GetDataflowContext())
1274   Записывает в bVisible значение Context->IsAsyncEvaluating()
1276 Если (bVisible == false && DataflowEditor)
1278   Если (TObjectPtr<UDataflowBaseContent> EditorContent = DataflowEditor->GetEditorContent())
1280     Если (TSharedPtr<UE::Dataflow::IDataflowEvaluator> Evaluator = EditorContent->GetDataflowEvalutor())
1282       Записывает в bVisible значение Evaluator->IsRunning()
1286 Возвращает bVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-131848"></a>

## SDataflowGraphEditor::InitEvaluationProgressBar::__anon989205060902

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1290 · function

```
FText SDataflowGraphEditor::InitEvaluationProgressBar::__anon989205060902()
```

Лямбда AST · строки 1290–1317

```
1289 Захват лямбды — [this]
1291 Объявляет — FText ProgressText;
1292 Если (TSharedPtr<UE::Dataflow::FContext> Context = GetDataflowContext())
1294   Объявляет — int32 NumPendingTasks = 0;
1295   Объявляет — int32 NumRunningTasks = 0;
1296   Объявляет — int32 NumCompletedTasks = 0;
1297   Вызывает Context->GetAsyncEvaluationStats(NumPendingTasks, NumRunningTasks, NumCompletedTasks)
1299   Записывает в ProgressText значение FText::Format( LOCTEXT("DataflowGraphEditor_ProgressText", "Pending: {0} | Running: {1} | Completed: {2}"), NumPendingTasks, NumRunningTasks, NumCompletedTasks )
1305   Если (NumPendingTasks == 0)
1307     Если (TObjectPtr<UDataflowBaseContent> EditorContent = DataflowEditor->GetEditorContent())
1309       Если (TSharedPtr<UE::Dataflow::IDataflowEvaluator> Evaluator = EditorContent->GetDataflowEvalutor())
1311         Записывает в ProgressText значение Evaluator->GetProgressMessage()
1316 Возвращает ProgressText
```

<a id="sym-131849"></a>

## SDataflowGraphEditor::InitEvaluationProgressBar::__anon989205060a02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1320 · function

```
float SDataflowGraphEditor::InitEvaluationProgressBar::__anon989205060a02()
```

Лямбда AST · строки 1320–1347

```
1319 Захват лямбды — [this]
1321 Объявляет — float Percent = 0.f;
1322 Если (TSharedPtr<UE::Dataflow::FContext> Context = GetDataflowContext())
1324   Объявляет — int32 NumPendingTasks = 0;
1325   Объявляет — int32 NumRunningTasks = 0;
1326   Объявляет — int32 NumCompletedTasks = 0;
1327   Вызывает Context->GetAsyncEvaluationStats(NumPendingTasks, NumRunningTasks, NumCompletedTasks)
1329   Объявляет — const int32 TotalTasks = (NumPendingTasks + NumRunningTasks + NumCompletedTasks);
1330   Если (TotalTasks > 0)
1332     Записывает в Percent значение static_cast<float>(NumCompletedTasks) / static_cast<float>(TotalTasks)
1335   Если (NumPendingTasks == 0)
1337     Если (TObjectPtr<UDataflowBaseContent> EditorContent = DataflowEditor->GetEditorContent())
1339       Если (TSharedPtr<UE::Dataflow::IDataflowEvaluator> Evaluator = EditorContent->GetDataflowEvalutor())
1341         Записывает в Percent значение Evaluator->GetProgress()
1346 Возвращает Percent
```

<a id="sym-131850"></a>

## SDataflowGraphEditor::InitEvaluationProgressBar::__anon989205060b02

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1350 · function

```
FReply SDataflowGraphEditor::InitEvaluationProgressBar::__anon989205060b02()
```

Лямбда AST · строки 1350–1356

```
1349 Захват лямбды — [this]
1351 Если (TSharedPtr<UE::Dataflow::FContext> Context = GetDataflowContext())
1353   Вызывает Context->CancelAsyncEvaluation()
1355 Возвращает FReply::Handled()
```

<a id="sym-131851"></a>

## SDataflowGraphEditor::GetGraphEditorOverlayText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphEditor.cpp, строка 1414 · function

```
FText SDataflowGraphEditor::GetGraphEditorOverlayText() const
```

AST · строки 1414–1417

```
1416 Возвращает MessageBarText
```

<a id="sym-131852"></a>

## FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::CreateAction

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 24 · function

```
TSharedPtr<FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode> FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::CreateAction(const UEdGraph * ParentGraph,const FName & InNodeTypeName,const FName & InOverrideNodeName)
```

AST · строки 24–61

```
26 Если (const UDataflow* Dataflow = UDataflow::GetDataflowAssetFromEdGraph(ParentGraph))
28   Если (UE::Dataflow::FNodeFactory* Factory = UE::Dataflow::FNodeFactory::GetInstance())
30     Объявляет — const UE::Dataflow::FFactoryParameters& Param = Factory->GetParameters(InNodeTypeName);
31     Если (Param.IsValid())
33       Объявляет — const bool bIsSimulationNode = Param.Tags.Contains(UDataflow::SimulationTag);
34       Объявляет — const bool bIsSimulationGraph = (Dataflow->Type == EDataflowType::Simulation);
36       Если ((bIsSimulationGraph && bIsSimulationNode) || (!bIsSimulationGraph && !bIsSimulationNode))
38         Объявляет — const FText ToolTip = FText::FromString(Param.ToolTip.IsEmpty() ? FString("Add a Dataflow node.") : Param.ToolTip);
39         Объявляет — const FName NodeName = !InOverrideNodeName.IsNone() ? InOverrideNodeName : Param.DisplayName;
40         Объявляет — const FText MenuDesc = Param.bIsExperimental ? FText::FromString(NodeName.ToString() + TEXT(" (Experimental)")) : FText::FromName(NodeName);
44         Объявляет — const FText Category = FText::FromString(Param.Category.ToString().IsEmpty() ? FString("Dataflow") : Param.Category.ToString());
45         Объявляет — const FText Tags = FText::FromString(Param.Tags);
47         Объявляет — FSlateIcon Icon;
48         Если (Param.DefaultNodeObject)
50           Записывает в Icon значение UDataflowEdNode::GetIconFromNode(*Param.DefaultNodeObject)
53         Объявляет — TSharedPtr<FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode> NewNodeAction( new FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode(NodeName, InNodeTypeName, Category, MenuDesc, ToolTip, Tags, Icon));
55         Возвращает NewNodeAction
60 Возвращает TSharedPtr<FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode>(nullptr)
```

<a id="sym-131853"></a>

## FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 63 · function

```
FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode(const FName & InName,const FName & InType,FText InNodeCategory,FText InMenuDesc,FText InToolTip,FText InKeywords,FName InIconName)
```

AST · строки 63–69

```
64 Инициализирует — : FEdGraphSchemaAction(InNodeCategory, InMenuDesc, InToolTip, 0, InKeywords) , NodeName(InName) , NodeTypeName(InType)
68 Записывает в Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), InIconName)
```

<a id="sym-131854"></a>

## FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 71 · function

```
FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode(const FName & InName,const FName & InType,FText InNodeCategory,FText InMenuDesc,FText InToolTip,FText InKeywords,const FSlateIcon & InIcon)
```

AST · строки 71–77

```
72 Инициализирует — : FEdGraphSchemaAction(InNodeCategory, InMenuDesc, InToolTip, 0, InKeywords) , NodeName(InName) , NodeTypeName(InType) , Icon(InIcon)
76 Пустое тело функции.
```

<a id="sym-131855"></a>

## FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::PerformAction

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 79 · function

```
UEdGraphNode * FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 79–89

```
82 Объявляет — UEdGraphNode* NewNode = UE::Dataflow::FEditAssetUtils::AddNewNode(ParentGraph, FDeprecateSlateVector2D(Location), NodeName, NodeTypeName, FromPin);
84 Если (NewNode && bSelectNewNode)
86   Вызывает ParentGraph->SelectNodeSet({ NewNode }, /*bFromUI*/true)
88 Возвращает NewNode
```

<a id="sym-131856"></a>

## FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::GetPaletteIcon

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 91 · function

```
FSlateBrush const * FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::GetPaletteIcon() const
```

Возвращает результат Icon.GetIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает Icon.GetIcon()
```

<a id="sym-131857"></a>

## FEdGraphSchemaAction_DataflowVariable::FEdGraphSchemaAction_DataflowVariable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 98 · function

```
FEdGraphSchemaAction_DataflowVariable::FEdGraphSchemaAction_DataflowVariable()
```

AST · строки 98–100

```
99 Инициализирует — : FEdGraphSchemaAction()
100 Пустое тело функции.
```

<a id="sym-131858"></a>

## FEdGraphSchemaAction_DataflowVariable::FEdGraphSchemaAction_DataflowVariable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 102 · function

```
FEdGraphSchemaAction_DataflowVariable::FEdGraphSchemaAction_DataflowVariable(UDataflow * InDataflowAsset,const FPropertyBagPropertyDesc & PropertyDesc)
```

AST · строки 102–116

```
103 Инициализирует — : FEdGraphSchemaAction( FText::FromString(CategoryFromFullName(PropertyDesc.Name)), FText::Format(LOCTEXT("DataflowVariableActionDescription", "Variable {0}"), FText::FromName(PropertyDesc.Name)), FText::Format(LOCTEXT("DataflowVariableActionTooltip", "Variable {0}"), FText::FromName(PropertyDesc.Name)), /*InGrouping*/0, /*Keywords*/FText::GetEmpty(), (int32)UE::Dataflow::ESchemaActionSectionID::VARIABLES) , FullVariableName(PropertyDesc.Name) , VariableName(NameFromFullName(PropertyDesc.Name)) , VariableCategory(CategoryFromFullName(PropertyDesc.Name)) , VariableType(UE::StructUtils::GetPropertyDescAsPin(PropertyDesc)) , DataflowAssetWeakPtr(InDataflowAsset)
115 Пустое тело функции.
```

<a id="sym-131859"></a>

## FEdGraphSchemaAction_DataflowVariable::CategoryFromFullName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 118 · function

```
FString FEdGraphSchemaAction_DataflowVariable::CategoryFromFullName(FName FullName)
```

AST · строки 118–127

```
120 Объявляет — const FString StrFullName(FullName.ToString());
121 Объявляет — int32 DotIndex = 0;
122 Если (StrFullName.FindChar('|', DotIndex))
124   Возвращает StrFullName.Left(DotIndex)
126 Возвращает {}
```

<a id="sym-131860"></a>

## FEdGraphSchemaAction_DataflowVariable::NameFromFullName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 129 · function

```
FString FEdGraphSchemaAction_DataflowVariable::NameFromFullName(FName FullName)
```

AST · строки 129–138

```
131 Объявляет — const FString StrFullName(FullName.ToString());
132 Объявляет — int32 DotIndex = 0;
133 Если (StrFullName.FindChar('|', DotIndex))
135   Возвращает StrFullName.Right(StrFullName.Len() - DotIndex + 1)
137 Возвращает StrFullName
```

<a id="sym-131861"></a>

## FEdGraphSchemaAction_DataflowVariable::CanRenameItem

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 140 · function

```
bool FEdGraphSchemaAction_DataflowVariable::CanRenameItem(FText NewName) const
```

AST · строки 140–158

```
142 Если (TStrongObjectPtr<const UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
144   Если (VariableName == NewName.ToString())
146     Возвращает true
148   Объявляет — const FName NewVariableName(NewName.ToString());
149   Объявляет — const FName SanitizedName = FInstancedPropertyBag::SanitizePropertyName(NewVariableName);
150   Если (SanitizedName != NewVariableName)
152     Возвращает false
154   Объявляет — const bool bVariableAlreadyExists = (nullptr != DataflowAsset->Variables.FindPropertyDescByName(NewVariableName));
155   Возвращает !bVariableAlreadyExists
157 Возвращает false
```

<a id="sym-131862"></a>

## FEdGraphSchemaAction_DataflowVariable::RenameItem

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 160 · function

```
void FEdGraphSchemaAction_DataflowVariable::RenameItem(FText NewName)
```

AST · строки 160–175

```
162 Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
164   Объявляет — FName NewVariableName;
165   Если (VariableCategory.IsEmpty())
167     Записывает в NewVariableName значение FName(NewName.ToString())
169   Иначе
171     Записывает в NewVariableName значение FName(FString::Format(TEXT("{0}|{1}"), { VariableCategory, NewName.ToString() }))
173   Вызывает UE::Dataflow::FEditAssetUtils::RenameVariable(DataflowAsset.Get(), FullVariableName, NewVariableName)
```

<a id="sym-131863"></a>

## FEdGraphSchemaAction_DataflowVariable::CopyItemToClipboard

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 177 · function

```
void FEdGraphSchemaAction_DataflowVariable::CopyItemToClipboard()
```

AST · строки 177–183

```
179 Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
181   Вызывает UE::Dataflow::FEditAssetUtils::CopyVariableToClipboard(DataflowAsset.Get(), GetFullVariableName())
```

<a id="sym-131864"></a>

## FEdGraphSchemaAction_DataflowVariable::PasteItemFromClipboard

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 185 · function

```
void FEdGraphSchemaAction_DataflowVariable::PasteItemFromClipboard()
```

AST · строки 185–191

```
187 Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
189   Вызывает UE::Dataflow::FEditAssetUtils::PasteVariableFromClipboard(DataflowAsset.Get())
```

<a id="sym-131865"></a>

## FEdGraphSchemaAction_DataflowVariable::SetVariableType

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 193 · function

```
void FEdGraphSchemaAction_DataflowVariable::SetVariableType(const FEdGraphPinType & PinType)
```

AST · строки 193–199

```
195 Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
197   Вызывает UE::Dataflow::FEditAssetUtils::SetVariableType(DataflowAsset.Get(), FullVariableName, PinType)
```

<a id="sym-131866"></a>

## FEdGraphSchemaAction_DataflowVariable::DeleteItem

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 201 · function

```
void FEdGraphSchemaAction_DataflowVariable::DeleteItem()
```

AST · строки 201–207

```
203 Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
205   Вызывает UE::Dataflow::FEditAssetUtils::DeleteVariable(DataflowAsset.Get(), GetFullVariableName())
```

<a id="sym-131867"></a>

## FEdGraphSchemaAction_DataflowVariable::DuplicateItem

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 209 · function

```
void FEdGraphSchemaAction_DataflowVariable::DuplicateItem()
```

AST · строки 209–215

```
211 Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
213   Вызывает UE::Dataflow::FEditAssetUtils::DuplicateVariable(DataflowAsset.Get(), GetFullVariableName())
```

<a id="sym-131868"></a>

## FEdGraphSchemaAction_DataflowVariable::PerformAction

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 218 · function

```
UEdGraphNode * FEdGraphSchemaAction_DataflowVariable::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 218–241

```
221 Объявляет — UEdGraphNode* NewEdNode = nullptr;
222 Если (TSharedPtr<FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode> VariableNodeAction = FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::CreateAction(ParentGraph, "FGetDataflowVariableNode", FullVariableName))
224   Объявляет — UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(VariableNodeAction->PerformAction(ParentGraph, nullptr, Location, false));
225   Записывает в NewEdNode значение DataflowEdNode
227   Если (DataflowEdNode)
229     Если (TSharedPtr<FGetDataflowVariableNode> VariableNode = StaticCastSharedPtr<FGetDataflowVariableNode>(DataflowEdNode->GetDataflowNode()))
231       Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
233         Вызывает VariableNode->SetVariable(DataflowAsset.Get(), FullVariableName)
234         Вызывает DataflowEdNode->UpdatePinsFromDataflowNode()
235         Вызывает ParentGraph->NotifyNodeChanged(DataflowEdNode)
240 Возвращает NewEdNode
```

<a id="sym-131869"></a>

## FGraphSchemaActionDragDropAction_DataflowVariable::FGraphSchemaActionDragDropAction_DataflowVariable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 243 · function

```
FGraphSchemaActionDragDropAction_DataflowVariable::FGraphSchemaActionDragDropAction_DataflowVariable()
```

AST · строки 243–245

```
244 Инициализирует — : FGraphSchemaActionDragDropAction()
245 Пустое тело функции.
```

<a id="sym-131870"></a>

## FGraphSchemaActionDragDropAction_DataflowVariable::New

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 247 · function

```
TSharedRef<FGraphSchemaActionDragDropAction_DataflowVariable> FGraphSchemaActionDragDropAction_DataflowVariable::New(TSharedPtr<FEdGraphSchemaAction_DataflowVariable> & InAction)
```

AST · строки 247–254

```
249 Объявляет — TSharedRef<FGraphSchemaActionDragDropAction_DataflowVariable> Operation = MakeShareable(new FGraphSchemaActionDragDropAction_DataflowVariable);
250 Записывает в Operation->VariableAction значение InAction
251 Записывает в Operation->SourceAction значение InAction
252 Вызывает Operation->Construct()
253 Возвращает Operation
```

<a id="sym-131871"></a>

## FEdGraphSchemaAction_DataflowSubGraph::FEdGraphSchemaAction_DataflowSubGraph

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 258 · function

```
FEdGraphSchemaAction_DataflowSubGraph::FEdGraphSchemaAction_DataflowSubGraph()
```

AST · строки 258–261

```
259 Инициализирует — : FEdGraphSchemaAction()
260 Пустое тело функции.
```

<a id="sym-131872"></a>

## FEdGraphSchemaAction_DataflowSubGraph::FEdGraphSchemaAction_DataflowSubGraph

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 263 · function

```
FEdGraphSchemaAction_DataflowSubGraph::FEdGraphSchemaAction_DataflowSubGraph(UDataflow * InDataflowAsset,const FGuid & InSubGraphGuid)
```

AST · строки 263–283

```
264 Инициализирует — : FEdGraphSchemaAction( FText::GetEmpty(), // menu Category : defined in the ctor body FText::GetEmpty(), // menu description : defined in the ctor body FText::GetEmpty(), // menu tooltip : defined in the ctor body /*InGrouping*/0, /*Keywords*/FText::GetEmpty(), (int32)UE::Dataflow::ESchemaActionSectionID::SUBGRAPHS) , SubGraphGuid(InSubGraphGuid) , DataflowAssetWeakPtr(InDataflowAsset)
274 Если (TStrongObjectPtr<const UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
276   Если (const UDataflowSubGraph* SubGraph = DataflowAsset->FindSubGraphByGuid(SubGraphGuid))
278     Объявляет — const FText NewMenuDescription = FText::Format(LOCTEXT("DataflowSubGraphActionDescription", "Function {0}"), FText::FromName(SubGraph->GetFName()));
279     Объявляет — const FText NewToolTipDescription = FText::Format(LOCTEXT("DataflowSubGraphActionTooltip", "Function {0}"), FText::FromName(SubGraph->GetFName()));
280     Вызывает UpdateSearchData(NewMenuDescription, NewToolTipDescription, /*NewCategory*/FText::GetEmpty(), /*NewKeywords*/FText::GetEmpty())
```

<a id="sym-131873"></a>

## FEdGraphSchemaAction_DataflowSubGraph::GetSubGraphName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 285 · function

```
const FName FEdGraphSchemaAction_DataflowSubGraph::GetSubGraphName() const
```

AST · строки 285–295

```
287 Если (TStrongObjectPtr<const UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
289   Если (const UDataflowSubGraph* SubGraph = DataflowAsset->FindSubGraphByGuid(SubGraphGuid))
291     Возвращает SubGraph->GetFName()
294 Возвращает {}
```

<a id="sym-131874"></a>

## FEdGraphSchemaAction_DataflowSubGraph::IsForEachSubGraph

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 297 · function

```
bool FEdGraphSchemaAction_DataflowSubGraph::IsForEachSubGraph() const
```

AST · строки 297–307

```
299 Если (TStrongObjectPtr<const UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
301   Если (const UDataflowSubGraph* SubGraph = DataflowAsset->FindSubGraphByGuid(SubGraphGuid))
303     Возвращает SubGraph->IsForEachSubGraph()
306 Возвращает false
```

<a id="sym-131875"></a>

## FEdGraphSchemaAction_DataflowSubGraph::SetForEachSubGraph

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 309 · function

```
void FEdGraphSchemaAction_DataflowSubGraph::SetForEachSubGraph(bool bValue)
```

AST · строки 309–318

```
311 Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
313   Если (UDataflowSubGraph* SubGraph = DataflowAsset->FindSubGraphByGuid(SubGraphGuid))
315     Возвращает SubGraph->SetForEachSubGraph(bValue)
```

<a id="sym-131876"></a>

## FEdGraphSchemaAction_DataflowSubGraph::PerformAction

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 320 · function

```
UEdGraphNode * FEdGraphSchemaAction_DataflowSubGraph::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 320–342

```
322 Объявляет — UEdGraphNode* NewEdNode = nullptr;
323 Если (TSharedPtr<FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode> SubGraphNodeAction = FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::CreateAction(ParentGraph, FDataflowCallSubGraphNode::StaticType(), GetSubGraphName()))
325   Объявляет — UDataflowEdNode* DataflowEdNode = Cast<UDataflowEdNode>(SubGraphNodeAction->PerformAction(ParentGraph, nullptr, Location, false));
326   Записывает в NewEdNode значение DataflowEdNode
328   Если (DataflowEdNode)
330     Если (TSharedPtr<FDataflowCallSubGraphNode> SubGraphCallNode = StaticCastSharedPtr<FDataflowCallSubGraphNode>(DataflowEdNode->GetDataflowNode()))
332       Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
334         Вызывает SubGraphCallNode->SetSubGraphGuid(SubGraphGuid)
335         Вызывает DataflowEdNode->UpdatePinsFromDataflowNode()
336         Вызывает ParentGraph->NotifyNodeChanged(DataflowEdNode)
341 Возвращает NewEdNode
```

<a id="sym-131877"></a>

## FEdGraphSchemaAction_DataflowSubGraph::CanRenameItem

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 344 · function

```
bool FEdGraphSchemaAction_DataflowSubGraph::CanRenameItem(FText NewNameAsText) const
```

AST · строки 344–356

```
346 Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
348   Объявляет — const FName NewName(NewNameAsText.ToString());
349   Если (NewName == GetSubGraphName())
351     Возвращает true
353   Возвращает UE::Dataflow::FEditAssetUtils::IsUniqueDataflowSubObjectName(DataflowAsset.Get(), NewName)
355 Возвращает false
```

<a id="sym-131878"></a>

## FEdGraphSchemaAction_DataflowSubGraph::RenameItem

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 358 · function

```
void FEdGraphSchemaAction_DataflowSubGraph::RenameItem(FText NewNameAsText)
```

AST · строки 358–367

```
360 Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
362   Объявляет — const FName NewSubGraphName(NewNameAsText.ToString());
363   Вызывает UE::Dataflow::FEditAssetUtils::RenameSubGraph(DataflowAsset.Get(), GetSubGraphName(), NewSubGraphName)
```

<a id="sym-131879"></a>

## FEdGraphSchemaAction_DataflowSubGraph::CopyItemToClipboard

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 369 · function

```
void FEdGraphSchemaAction_DataflowSubGraph::CopyItemToClipboard()
```

AST · строки 369–372

```
370 Пустое тело функции.
```

<a id="sym-131880"></a>

## FEdGraphSchemaAction_DataflowSubGraph::PasteItemFromClipboard

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 374 · function

```
void FEdGraphSchemaAction_DataflowSubGraph::PasteItemFromClipboard()
```

AST · строки 374–377

```
375 Пустое тело функции.
```

<a id="sym-131881"></a>

## FEdGraphSchemaAction_DataflowSubGraph::DeleteItem

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 379 · function

```
void FEdGraphSchemaAction_DataflowSubGraph::DeleteItem()
```

AST · строки 379–385

```
381 Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
383   Вызывает UE::Dataflow::FEditAssetUtils::DeleteSubGraph(DataflowAsset.Get(), SubGraphGuid)
```

<a id="sym-131882"></a>

## FEdGraphSchemaAction_DataflowSubGraph::DuplicateItem

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 387 · function

```
void FEdGraphSchemaAction_DataflowSubGraph::DuplicateItem()
```

AST · строки 387–390

```
388 Пустое тело функции.
```

<a id="sym-131883"></a>

## FGraphSchemaActionDragDropAction_DataflowSubGraph::FGraphSchemaActionDragDropAction_DataflowSubGraph

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 393 · function

```
FGraphSchemaActionDragDropAction_DataflowSubGraph::FGraphSchemaActionDragDropAction_DataflowSubGraph()
```

AST · строки 393–395

```
394 Инициализирует — : FGraphSchemaActionDragDropAction()
395 Пустое тело функции.
```

<a id="sym-131884"></a>

## FGraphSchemaActionDragDropAction_DataflowSubGraph::New

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowGraphSchemaAction.cpp, строка 397 · function

```
TSharedRef<FGraphSchemaActionDragDropAction_DataflowSubGraph> FGraphSchemaActionDragDropAction_DataflowSubGraph::New(TSharedPtr<FEdGraphSchemaAction_DataflowSubGraph> & InAction)
```

AST · строки 397–404

```
399 Объявляет — TSharedRef<FGraphSchemaActionDragDropAction_DataflowSubGraph> Operation = MakeShareable(new FGraphSchemaActionDragDropAction_DataflowSubGraph);
400 Записывает в Operation->SubGraphAction значение InAction
401 Записывает в Operation->SourceAction значение InAction
402 Вызывает Operation->Construct()
403 Возвращает Operation
```

<a id="sym-131885"></a>

## UE::Dataflow::Private::FVariablesOverridesDetails::FVariablesOverridesDetails

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowInstanceDetails.cpp, строка 26 · function

```
UE::Dataflow::Private::FVariablesOverridesDetails::FVariablesOverridesDetails(const TSharedPtr<IPropertyHandle> InDataflowInstanceStructProperty,const TSharedPtr<IPropertyHandle> InVariableStructProperty,const TSharedPtr<IPropertyUtilities> & InPropUtils)
```

AST · строки 26–30

```
27 Инициализирует — : FPropertyBagInstanceDataDetails(InVariableStructProperty, InPropUtils, /*bInFixedLayout*/ true) , DataflowInstanceStructProperty(InDataflowInstanceStructProperty)
29 Пустое тело функции.
```

<a id="sym-131886"></a>

## UE::Dataflow::Private::FVariablesOverridesDetails::FVariablesOverridesProvider::FVariablesOverridesProvider

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowInstanceDetails.cpp, строка 35 · function

```
UE::Dataflow::Private::FVariablesOverridesDetails::FVariablesOverridesProvider::FVariablesOverridesProvider(FDataflowVariableOverrides & InDataflowVariableOverride)
```

AST · строки 35–38

```
36 Инициализирует — : DataflowVariableOverride(InDataflowVariableOverride)
37 Пустое тело функции.
```

<a id="sym-131887"></a>

## UE::Dataflow::Private::FVariablesOverridesDetails::FVariablesOverridesProvider::IsPropertyOverridden

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowInstanceDetails.cpp, строка 40 · function

```
bool UE::Dataflow::Private::FVariablesOverridesDetails::FVariablesOverridesProvider::IsPropertyOverridden(const FGuid PropertyID) const
```

Возвращает результат DataflowVariableOverride.IsVariableOverridden с аргументами PropertyID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает DataflowVariableOverride.IsVariableOverridden(PropertyID)
```

<a id="sym-131888"></a>

## UE::Dataflow::Private::FVariablesOverridesDetails::FVariablesOverridesProvider::SetPropertyOverride

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowInstanceDetails.cpp, строка 45 · function

```
void UE::Dataflow::Private::FVariablesOverridesDetails::FVariablesOverridesProvider::SetPropertyOverride(const FGuid PropertyID,const bool bIsOverridden) const
```

Передаёт управление DataflowVariableOverride.SetVariableOverridden с аргументами PropertyID, bIsOverridden. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает DataflowVariableOverride.SetVariableOverridden(PropertyID, bIsOverridden)
```

<a id="sym-131889"></a>

## UE::Dataflow::Private::FVariablesOverridesDetails::HasPropertyOverrides

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowInstanceDetails.cpp, строка 54 · function

```
bool UE::Dataflow::Private::FVariablesOverridesDetails::HasPropertyOverrides() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–57

```
56 Возвращает true
```

<a id="sym-131890"></a>

## UE::Dataflow::Private::FVariablesOverridesDetails::PreChangeOverrides

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowInstanceDetails.cpp, строка 59 · function

```
void UE::Dataflow::Private::FVariablesOverridesDetails::PreChangeOverrides()
```

AST · строки 59–63

```
61 Вызывает check(DataflowInstanceStructProperty)
62 Вызывает DataflowInstanceStructProperty->NotifyPreChange()
```

<a id="sym-131891"></a>

## UE::Dataflow::Private::FVariablesOverridesDetails::PostChangeOverrides

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowInstanceDetails.cpp, строка 65 · function

```
void UE::Dataflow::Private::FVariablesOverridesDetails::PostChangeOverrides()
```

AST · строки 65–70

```
67 Вызывает check(DataflowInstanceStructProperty)
68 Вызывает DataflowInstanceStructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
69 Вызывает DataflowInstanceStructProperty->NotifyFinishedChangingProperties()
```

<a id="sym-131892"></a>

## UE::Dataflow::Private::FVariablesOverridesDetails::EnumeratePropertyBags

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowInstanceDetails.cpp, строка 72 · function

```
void UE::Dataflow::Private::FVariablesOverridesDetails::EnumeratePropertyBags(TSharedPtr<IPropertyHandle> PropertyBagHandle,const EnumeratePropertyBagFuncRef & Func) const
```

AST · строки 72–92

```
74 Вызывает check(DataflowInstanceStructProperty)
75 Вызывает DataflowInstanceStructProperty->EnumerateRawData([Func](void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (FDataflowVariableOverrides* DataflowVariableOverrides = static_cast<FDataflowVariableOverrides*>(RawData)) { if (const FInstancedPropertyBag* DefaultVariables = DataflowVariableOverrides->GetDefaultVariablesFromAsset()) { FInstancedPropertyBag& OVerridenVariables = DataflowVariableOverrides->GetOverridenVariables(); FVariablesOverridesProvider OverridesProvider(*DataflowVariableOverrides); if (!Func(*DefaultVariables, OVerridenVariables, OverridesProvider)) { return false; } } } return true; })
```

<a id="sym-131893"></a>

## UE::Dataflow::Private::FVariablesOverridesDetails::EnumeratePropertyBags::__anona24937680102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowInstanceDetails.cpp, строка 76 · function

```
UE::Dataflow::Private::FVariablesOverridesDetails::EnumeratePropertyBags::__anona24937680102(void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 76–91

```
75 Захват лямбды — [Func]
77 Если (FDataflowVariableOverrides* DataflowVariableOverrides = static_cast<FDataflowVariableOverrides*>(RawData))
80   Если (const FInstancedPropertyBag* DefaultVariables = DataflowVariableOverrides->GetDefaultVariablesFromAsset())
82     Объявляет — FInstancedPropertyBag& OVerridenVariables = DataflowVariableOverrides->GetOverridenVariables();
83     Объявляет — FVariablesOverridesProvider OverridesProvider(*DataflowVariableOverrides);
84     Если (!Func(*DefaultVariables, OVerridenVariables, OverridesProvider))
86       Возвращает false
90 Возвращает true
```

<a id="sym-131894"></a>

## FDataflowVariableOverridesDetails::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowInstanceDetails.cpp, строка 106 · function

```
TSharedRef<IPropertyTypeCustomization> FDataflowVariableOverridesDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FDataflowVariableOverridesDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает MakeShareable(new FDataflowVariableOverridesDetails)
```

<a id="sym-131895"></a>

## FDataflowVariableOverridesDetails::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowInstanceDetails.cpp, строка 111 · function

```
void FDataflowVariableOverridesDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 111–119

```
114 Операция — InHeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-131896"></a>

## FDataflowVariableOverridesDetails::CustomizeChildren

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowInstanceDetails.cpp, строка 121 · function

```
void FDataflowVariableOverridesDetails::CustomizeChildren(const TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InChildrenBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 121–146

```
123 Объявляет — const TSharedPtr<IPropertyHandle> VariablesPropertyHandle = InStructPropertyHandle->GetChildHandle(FDataflowVariableOverrides::GetVariablePropertyName());
124 Вызывает check(VariablesPropertyHandle)
126 Объявляет — uint32 NumChildren;
127 Если (InStructPropertyHandle->GetNumChildren(NumChildren) == FPropertyAccess::Success)
129   Цикл — for (uint32 Index = 0; Index < NumChildren; Index++)
131     Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = InStructPropertyHandle->GetChildHandle(Index);
132     Если (ChildProperty && ChildProperty->GetProperty() == VariablesPropertyHandle->GetProperty())
135       Объявляет — const TSharedRef<UE::Dataflow::Private::FVariablesOverridesDetails> VariablesDetails = MakeShareable(new UE::Dataflow::Private::FVariablesOverridesDetails(InStructPropertyHandle, VariablesPropertyHandle, InCustomizationUtils.GetPropertyUtilities()));
136       Вызывает InChildrenBuilder.AddCustomBuilder(VariablesDetails)
138     Иначе
141       Вызывает InChildrenBuilder.AddProperty(ChildProperty.ToSharedRef())
```

<a id="sym-131897"></a>

## FDataflowInstanceDetailCustomization::FDataflowInstanceDetailCustomization

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowInstanceDetails.cpp, строка 150 · function

```
FDataflowInstanceDetailCustomization::FDataflowInstanceDetailCustomization(bool bInOnlyShowVariableOverrides)
```

AST · строки 150–152

```
151 Инициализирует — : bOnlyShowVariableOverrides(bInOnlyShowVariableOverrides)
152 Пустое тело функции.
```

<a id="sym-131898"></a>

## FDataflowInstanceDetailCustomization::CustomizeDetails

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowInstanceDetails.cpp, строка 154 · function

```
void FDataflowInstanceDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 154–161

```
156 Если (bOnlyShowVariableOverrides)
158   Вызывает DetailBuilder.HideProperty(FDataflowInstance::GetDataflowAssetPropertyName())
159   Вызывает DetailBuilder.HideProperty(FDataflowInstance::GetDataflowTerminalPropertyName())
```

<a id="sym-131899"></a>

## UE::Dataflow::Private::CastActionTo

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 46 · function

```
TActionType * UE::Dataflow::Private::CastActionTo(FEdGraphSchemaAction & InAction)
```

AST · строки 46–54

```
48 Объявляет — TActionType* TypedAction = nullptr;
49 Если (InAction.GetTypeId() == TActionType::StaticGetTypeId())
51   Записывает в TypedAction значение static_cast<TActionType*>(&InAction)
53 Возвращает TypedAction
```

<a id="sym-131900"></a>

## UE::Dataflow::Private::FMemberSection::~FMemberSection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 59 · function

```
UE::Dataflow::Private::FMemberSection::~FMemberSection()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-131901"></a>

## UE::Dataflow::Private::FMemberSection::GetTitle

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 61 · function

```
const FText & UE::Dataflow::Private::FMemberSection::GetTitle() const
```

Границы Ctags · строки 61–61

```
61 Возвращает Title
```

<a id="sym-131902"></a>

## UE::Dataflow::Private::FMemberSection::GetAddButton

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 62 · function

```
const SDataflowMembersWidget::FButton * UE::Dataflow::Private::FMemberSection::GetAddButton() const
```

Применяет унарный оператор & к AddButton и возвращает результат.

AST · строки 62–62

```
62 Возвращает &AddButton
```

<a id="sym-131903"></a>

## UE::Dataflow::Private::FMemberSection::CanRequestRename

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 64 · function

```
bool UE::Dataflow::Private::FMemberSection::CanRequestRename() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-131904"></a>

## UE::Dataflow::Private::FMemberSection::CanCopy

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 67 · function

```
bool UE::Dataflow::Private::FMemberSection::CanCopy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-131905"></a>

## UE::Dataflow::Private::FMemberSection::CanPaste

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 68 · function

```
bool UE::Dataflow::Private::FMemberSection::CanPaste() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–68

```
68 Возвращает true
```

<a id="sym-131906"></a>

## UE::Dataflow::Private::FMemberSection::CanDuplicate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 69 · function

```
bool UE::Dataflow::Private::FMemberSection::CanDuplicate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-131907"></a>

## UE::Dataflow::Private::FMemberSection::CanDelete

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 70 · function

```
bool UE::Dataflow::Private::FMemberSection::CanDelete() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-131908"></a>

## UE::Dataflow::Private::FMemberSection::OnCopy

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 72 · function

```
void UE::Dataflow::Private::FMemberSection::OnCopy(FEdGraphSchemaAction & InAction) const
```

AST · строки 72–78

```
74 Если (TAction* TypedAction = AsTypedAction(InAction))
76   Вызывает TypedAction->CopyItemToClipboard()
```

<a id="sym-131909"></a>

## UE::Dataflow::Private::FMemberSection::OnPaste

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 79 · function

```
void UE::Dataflow::Private::FMemberSection::OnPaste(FEdGraphSchemaAction & InAction) const
```

AST · строки 79–85

```
81 Если (TAction* TypedAction = AsTypedAction(InAction))
83   Вызывает TypedAction->PasteItemFromClipboard()
```

<a id="sym-131910"></a>

## UE::Dataflow::Private::FMemberSection::OnDuplicate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 87 · function

```
void UE::Dataflow::Private::FMemberSection::OnDuplicate(FEdGraphSchemaAction & InAction) const
```

AST · строки 87–93

```
89 Если (TAction* TypedAction = AsTypedAction(InAction))
91   Вызывает TypedAction->DuplicateItem()
```

<a id="sym-131911"></a>

## UE::Dataflow::Private::FMemberSection::OnDelete

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 95 · function

```
void UE::Dataflow::Private::FMemberSection::OnDelete(FEdGraphSchemaAction & InAction) const
```

AST · строки 95–101

```
97 Если (TAction* TypedAction = AsTypedAction(InAction))
99   Вызывает TypedAction->DeleteItem()
```

<a id="sym-131912"></a>

## UE::Dataflow::Private::FMemberSection::AsTypedAction

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 103 · function

```
TAction * UE::Dataflow::Private::FMemberSection::AsTypedAction(FEdGraphSchemaAction & InAction)
```

AST · строки 103–106

```
105 Возвращает CastActionTo<TAction>(InAction)
```

<a id="sym-131913"></a>

## UE::Dataflow::Private::FSubGraphsSection::Make

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 117 · function

```
TSharedPtr<FSubGraphsSection> UE::Dataflow::Private::FSubGraphsSection::Make()
```

AST · строки 117–129

```
119 Объявляет — TSharedPtr<FSubGraphsSection> SubGraphsSection = MakeShared<FSubGraphsSection>();
121 Записывает в SubGraphsSection->Title значение LOCTEXT("SubGraphs", "SubGraphs")
122 Записывает в SubGraphsSection->AddButton значение { .Tooltip = LOCTEXT("AddNewSubGraph", "Add New Sub-Graph"), .MetadataTag = TEXT("AddNewSubGraph"), .Command = FDataflowEditorCommands::Get().AddNewSubGraph, }
128 Возвращает SubGraphsSection
```

<a id="sym-131914"></a>

## UE::Dataflow::Private::FSubGraphsSection::~FSubGraphsSection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 131 · function

```
UE::Dataflow::Private::FSubGraphsSection::~FSubGraphsSection()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-131915"></a>

## UE::Dataflow::Private::FSubGraphsSection::CreateWidgetForAction

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 133 · function

```
TSharedRef<SWidget> UE::Dataflow::Private::FSubGraphsSection::CreateWidgetForAction(FCreateWidgetForActionData * const InCreateData,TSharedPtr<SDataflowGraphEditor> Editor) const
```

Возвращает результат SNew с аргументами SDataflowSubGraphPaletteItem, InCreateData, Editor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает SNew(SDataflowSubGraphPaletteItem, InCreateData, Editor)
```

<a id="sym-131916"></a>

## UE::Dataflow::Private::FSubGraphsSection::CollectActions

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 138 · function

```
void UE::Dataflow::Private::FSubGraphsSection::CollectActions(UDataflow * DataflowAsset,TArray<TSharedPtr<FEdGraphSchemaAction>> & OutActions) const
```

AST · строки 138–152

```
140 Если (DataflowAsset)
142   Перебор — for (TObjectPtr<const UDataflowSubGraph> SubGraph : DataflowAsset->GetSubGraphs())
144     Если (ensure(SubGraph))
146       Объявляет — TSharedPtr<FEdGraphSchemaAction_DataflowSubGraph> NewSubGraphAction = MakeShareable(new FEdGraphSchemaAction_DataflowSubGraph(DataflowAsset, SubGraph->GetSubGraphGuid()));
148       Вызывает OutActions.Add(NewSubGraphAction)
```

<a id="sym-131917"></a>

## UE::Dataflow::Private::FSubGraphsSection::OnDoubleClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 154 · function

```
void UE::Dataflow::Private::FSubGraphsSection::OnDoubleClicked(FEdGraphSchemaAction & InAction,FDataflowEditorToolkit & InToolkit) const
```

AST · строки 154–160

```
156 Если (FEdGraphSchemaAction_DataflowSubGraph* TypedAction = AsTypedAction(InAction))
158   Вызывает InToolkit.OpenSubGraphTab(TypedAction->GetSubGraphName())
```

<a id="sym-131918"></a>

## UE::Dataflow::Private::FVariablesSection::Make

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 166 · function

```
TSharedPtr<FVariablesSection> UE::Dataflow::Private::FVariablesSection::Make()
```

AST · строки 166–178

```
168 Объявляет — TSharedPtr<FVariablesSection> VariablesSection = MakeShared<FVariablesSection>();
170 Записывает в VariablesSection->Title значение LOCTEXT("Variables", "Variables")
171 Записывает в VariablesSection->AddButton значение { .Tooltip = LOCTEXT("AddNewVariable", "Add New Variable"), .MetadataTag = TEXT("AddNewVariable"), .Command = FDataflowEditorCommands::Get().AddNewVariable, }
177 Возвращает VariablesSection
```

<a id="sym-131919"></a>

## UE::Dataflow::Private::FVariablesSection::~FVariablesSection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 180 · function

```
UE::Dataflow::Private::FVariablesSection::~FVariablesSection()
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-131920"></a>

## UE::Dataflow::Private::FVariablesSection::CreateWidgetForAction

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 182 · function

```
TSharedRef<SWidget> UE::Dataflow::Private::FVariablesSection::CreateWidgetForAction(FCreateWidgetForActionData * const InCreateData,TSharedPtr<SDataflowGraphEditor> Editor) const
```

Возвращает результат SNew с аргументами SDataflowVariablePaletteItem, InCreateData, Editor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает SNew(SDataflowVariablePaletteItem, InCreateData, Editor)
```

<a id="sym-131921"></a>

## UE::Dataflow::Private::FVariablesSection::CollectActions

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 187 · function

```
void UE::Dataflow::Private::FVariablesSection::CollectActions(UDataflow * DataflowAsset,TArray<TSharedPtr<FEdGraphSchemaAction>> & OutActions) const
```

AST · строки 187–201

```
189 Если (DataflowAsset)
191   Если (const UPropertyBag* PropertyBag = DataflowAsset->Variables.GetPropertyBagStruct())
193     Перебор — for (const FPropertyBagPropertyDesc& ConfigDesc : PropertyBag->GetPropertyDescs())
195       Объявляет — TSharedPtr<FEdGraphSchemaAction_DataflowVariable> NewVarAction = MakeShareable(new FEdGraphSchemaAction_DataflowVariable(DataflowAsset, ConfigDesc));
197       Вызывает OutActions.Add(NewVarAction)
```

<a id="sym-131922"></a>

## UE::Dataflow::Private::FVariablesSection::OnDoubleClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 203 · function

```
void UE::Dataflow::Private::FVariablesSection::OnDoubleClicked(FEdGraphSchemaAction & InAction,FDataflowEditorToolkit & InToolkit) const
```

AST · строки 203–209

```
205 Если (FEdGraphSchemaAction_DataflowVariable* TypedAction = AsTypedAction(InAction))
207   Записывает в LastFoundVariableNodeGuid значение InToolkit.FocusOnNextVariableNode(TypedAction->GetFullVariableName(), LastFoundVariableNodeGuid)
```

<a id="sym-131923"></a>

## SDataflowMembersWidget::Construct

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 217 · function

```
void SDataflowMembersWidget::Construct(const FArguments & InArgs,TSharedPtr<FDataflowEditorToolkit> InEditorToolkit)
```

AST · строки 217–329

```
219 Записывает в EditorToolkitWeakPtr значение InEditorToolkit
220 Вызывает CacheAssets()
222 Вызывает InitializeCommands()
223 Вызывает InitializeSections()
226 Вызывает SAssignNew(FilterBox, SSearchBox) .OnTextChanged(this, &SDataflowMembersWidget::OnFilterTextChanged)
230 Вызывает SAssignNew(GraphActionMenu, SGraphActionMenu, false) .OnGetFilterText(this, &SDataflowMembersWidget::GetFilterText) .OnCreateWidgetForAction(this, &SDataflowMembersWidget::OnCreateWidgetForAction) .OnCollectAllActions(this, &SDataflowMembersWidget::CollectAllActions) .OnCollectStaticSections(this, &SDataflowMembersWidget::CollectStaticSections) .OnActionDragged(this, &SDataflowMembersWidget::OnActionDragged) .OnActionDoubleClicked(this, &SDataflowMembersWidget::OnActionDoubleClicked) .OnContextMenuOpening(this, &SDataflowMembersWidget::OnContextMenuOpening) .OnCanRenameSelectedAction(this, &SDataflowMembersWidget::CanRequestRenameOnActionNode) .OnGetSectionTitle(this, &SDataflowMembersWidget::OnGetSectionTitle) .OnGetSectionWidget(this, &SDataflowMembersWidget::OnGetSectionWidget) .OnActionMatchesName(this, &SDataflowMembersWidget::HandleActionMatchesName) .DefaultRowExpanderBaseIndentLevel(1) .AlphaSortItems(false) .UseSectionStyling(true)
246 Вызывает CreateVariableOverrideDetailView()
248 Объявляет — FMenuBuilder ViewOptions(true, nullptr);
251 Операция — ChildSlot [ SNew(SVerticalBox) // top part // ( seach bar ) + ( view option menu ) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(4.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // search bar + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ FilterBox.ToSharedRef() ] // view option menu + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) [ SNew(SComboButton) .ContentPadding(0.0f) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .HasDownArrow(false) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ViewOptions"))) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] .MenuContent() [ ViewOptions.MakeWidget() ] ] ] ] ] // actions organized by section ( variables only for now ) + SVerticalBox::Slot() .AutoHeight() [ GraphActionMenu.ToSharedRef() ] + SVerticalBox::Slot() .FillHeight(1.0f) [ OverridesDetailsView->GetWidget().ToSharedRef() ] ]
319 Объявляет — TMap<int32, bool> ExpandedSections;
320 Перебор — for (const TPair<int32, TSharedPtr<ISection>>& Section : SectionMap)
322   Вызывает ExpandedSections.Add(Section.Key, true)
324 Вызывает GraphActionMenu->SetSectionExpansion(ExpandedSections)
326 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &SDataflowMembersWidget::OnObjectPropertyChanged)
327 Вызывает FDataflowAssetDelegates::OnSubGraphsChanged.AddRaw(this, &SDataflowMembersWidget::OnSubGraphsChanged)
328 Вызывает FDataflowAssetDelegates::OnVariablesOverrideStateChanged.AddRaw(this, &SDataflowMembersWidget::OnVariablesOverrideStateChanged)
```

<a id="sym-131924"></a>

## SDataflowMembersWidget::CreateVariableOverrideDetailView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 331 · function

```
void SDataflowMembersWidget::CreateVariableOverrideDetailView()
```

AST · строки 331–369

```
333 Объявляет — FDetailsViewArgs DetailsViewArgs;
335 Записывает в DetailsViewArgs.bAllowSearch значение false
336 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
337 Записывает в DetailsViewArgs.bHideSelectionTip значение true
338 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
339 Записывает в DetailsViewArgs.bShowOptions значение false
340 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
341 Записывает в DetailsViewArgs.bShowKeyablePropertiesOption значение false
342 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
343 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
344 Записывает в DetailsViewArgs.bShowAnimatedPropertiesOption значение false
347 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
349 Записывает в StructureViewArgs.bShowObjects значение true
350 Записывает в StructureViewArgs.bShowAssets значение true
351 Записывает в StructureViewArgs.bShowClasses значение true
352 Записывает в StructureViewArgs.bShowInterfaces значение true
355 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
356 Записывает в OverridesDetailsView значение PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, nullptr)
358 Объявляет — auto MakeDataflowInstanceDetailCustomizationLambda = []() { constexpr bool bOnlyShowVariableOverrides = true; return MakeShared<FDataflowInstanceDetailCustomization>(bOnlyShowVariableOverrides); };
363 Объявляет — FOnGetDetailCustomizationInstance DataflowInstanceDetailsCustomizationInstance = FOnGetDetailCustomizationInstance::CreateLambda(MakeDataflowInstanceDetailCustomizationLambda);
364 Вызывает OverridesDetailsView->GetDetailsView()->RegisterInstancedCustomPropertyLayout(FDataflowInstance::StaticStruct(), DataflowInstanceDetailsCustomizationInstance)
366 Вызывает OverridesDetailsView->GetOnFinishedChangingPropertiesDelegate().AddRaw(this, &SDataflowMembersWidget::OverridesDetailsViewFinishedChangingProperties)
368 Вызывает RefreshVariableOverrideDetailView()
```

<a id="sym-131925"></a>

## SDataflowMembersWidget::CreateVariableOverrideDetailView::__anon802dd91c0102

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 359 · function

```
SDataflowMembersWidget::CreateVariableOverrideDetailView::__anon802dd91c0102()
```

Лямбда AST · строки 359–362

```
358 Захват лямбды — []
360 Объявляет — constexpr bool bOnlyShowVariableOverrides = true;
361 Возвращает MakeShared<FDataflowInstanceDetailCustomization>(bOnlyShowVariableOverrides)
```

<a id="sym-131926"></a>

## SDataflowMembersWidget::RefreshVariableOverrideDetailView

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 371 · function

```
void SDataflowMembersWidget::RefreshVariableOverrideDetailView()
```

AST · строки 371–380

```
374 Если (IDataflowInstanceInterface* Interface = GetDataflowInstanceInterface())
376   Вызывает OverridesDetailsView->GetDetailsView()->SetObject(EditedAssetWeakPtr.Get())
377   Объявляет — TSharedPtr<FStructOnScope> StructOnScope = Interface->GetDataflowInstance().MakeStructOnScope();
378   Вызывает OverridesDetailsView->SetStructureData(StructOnScope)
```

<a id="sym-131927"></a>

## SDataflowMembersWidget::~SDataflowMembersWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 382 · function

```
SDataflowMembersWidget::~SDataflowMembersWidget()
```

AST · строки 382–387

```
384 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
385 Вызывает FDataflowAssetDelegates::OnSubGraphsChanged.RemoveAll(this)
386 Вызывает FDataflowAssetDelegates::OnVariablesOverrideStateChanged.RemoveAll(this)
```

<a id="sym-131928"></a>

## SDataflowMembersWidget::GetGraphEditor

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 389 · function

```
const TSharedPtr<SDataflowGraphEditor> SDataflowMembersWidget::GetGraphEditor() const
```

AST · строки 389–396

```
391 Если (EditorToolkitWeakPtr.IsValid())
393   Возвращает EditorToolkitWeakPtr.Pin()->GetDataflowGraphEditor()
395 Возвращает {}
```

<a id="sym-131929"></a>

## SDataflowMembersWidget::IsDataflowAssetEditable

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 398 · function

```
bool SDataflowMembersWidget::IsDataflowAssetEditable() const
```

AST · строки 398–405

```
400 Если (TSharedPtr<SDataflowGraphEditor> GraphEditor = GetGraphEditor())
402   Возвращает GraphEditor->IsEditable()
404 Возвращает false
```

<a id="sym-131930"></a>

## SDataflowMembersWidget::InitializeCommands

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 407 · function

```
void SDataflowMembersWidget::InitializeCommands()
```

AST · строки 407–451

```
409 Объявляет — const TSharedPtr<SDataflowGraphEditor> GraphEditor = GetGraphEditor();
412 Записывает в CommandList значение MakeShareable(new FUICommandList)
413 Если (GraphEditor)
415   Вызывает CommandList->Append(GraphEditor->GetCommands().ToSharedRef())
417 Вызывает CommandList->MapAction(FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SDataflowMembersWidget::OnRequestRename), FCanExecuteAction::CreateSP(this, &SDataflowMembersWidget::CanRequestRename))
421 Вызывает CommandList->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SDataflowMembersWidget::OnCopy), FCanExecuteAction::CreateSP(this, &SDataflowMembersWidget::CanCopy))
425 Вызывает CommandList->MapAction(FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &SDataflowMembersWidget::OnCut), FCanExecuteAction::CreateSP(this, &SDataflowMembersWidget::CanCut))
429 Вызывает CommandList->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &SDataflowMembersWidget::OnPaste), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SDataflowMembersWidget::CanPaste))
434 Вызывает CommandList->MapAction(FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &SDataflowMembersWidget::OnDuplicate), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SDataflowMembersWidget::CanDuplicate))
439 Вызывает CommandList->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SDataflowMembersWidget::OnDelete), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SDataflowMembersWidget::CanDelete))
444 Вызывает CommandList->MapAction(FDataflowEditorCommands::Get().ConvertToBasicSubGraph, FExecuteAction::CreateSP(this, &SDataflowMembersWidget::SetForEachSubGraphOnSelection, false), FCanExecuteAction::CreateSP(this, &SDataflowMembersWidget::IsDataflowAssetEditable))
448 Вызывает CommandList->MapAction(FDataflowEditorCommands::Get().ConvertToForEachSubGraph, FExecuteAction::CreateSP(this, &SDataflowMembersWidget::SetForEachSubGraphOnSelection, true), FCanExecuteAction::CreateSP(this, &SDataflowMembersWidget::IsDataflowAssetEditable))
```

<a id="sym-131931"></a>

## SDataflowMembersWidget::InitializeSections

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 453 · function

```
void SDataflowMembersWidget::InitializeSections()
```

AST · строки 453–462

```
455 Объявляет — using namespace UE::Dataflow;
456 Вызывает SectionMap.Reset()
457 Если (UE::Dataflow::DataflowMembersWidget::Private::bEnableSubGraphs)
459   Вызывает SectionMap.Emplace((int32)ESchemaActionSectionID::SUBGRAPHS, Private::FSubGraphsSection::Make())
461 Вызывает SectionMap.Emplace((int32)ESchemaActionSectionID::VARIABLES, Private::FVariablesSection::Make())
```

<a id="sym-131932"></a>

## SDataflowMembersWidget::GetSectionById

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 464 · function

```
const TSharedPtr<SDataflowMembersWidget::ISection> SDataflowMembersWidget::GetSectionById(int32 SectionId) const
```

AST · строки 464–472

```
466 Если (const TSharedPtr<ISection>* Section = SectionMap.Find(SectionId))
468   Вызывает check(*Section)
469   Возвращает (*Section)
471 Возвращает nullptr
```

<a id="sym-131933"></a>

## SDataflowMembersWidget::OnKeyDown

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 474 · function

```
FReply SDataflowMembersWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 474–481

```
476 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
478   Возвращает FReply::Handled()
480 Возвращает FReply::Unhandled()
```

<a id="sym-131934"></a>

## SDataflowMembersWidget::CacheAssets

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 483 · function

```
void SDataflowMembersWidget::CacheAssets()
```

AST · строки 483–513

```
485 Если (EditorToolkitWeakPtr.IsValid())
487   Объявляет — TObjectPtr<UDataflowBaseContent> Content = EditorToolkitWeakPtr.Pin()->GetEditorContent();
488   Если (Content)
490     Записывает в DataflowAssetWeakPtr значение Content->GetDataflowAsset()
494 Объявляет — const TSharedPtr<SDataflowGraphEditor> GraphEditor = GetGraphEditor();
495 Если (!GraphEditor)
497   Завершает вызов без значения
500 Объявляет — TSharedPtr<UE::Dataflow::FContext> Context = GraphEditor->GetDataflowContext();
501 Если (!Context)
503   Завершает вызов без значения
506 Объявляет — const UE::Dataflow::FEngineContext* EngineContext = Context->AsType<UE::Dataflow::FEngineContext>();
507 Если (!EngineContext)
509   Завершает вызов без значения
512 Записывает в EditedAssetWeakPtr значение EngineContext->Owner
```

<a id="sym-131935"></a>

## SDataflowMembersWidget::GetDataflowInstanceInterface

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 515 · function

```
IDataflowInstanceInterface * SDataflowMembersWidget::GetDataflowInstanceInterface() const
```

AST · строки 515–522

```
517 Если (EditedAssetWeakPtr.IsValid())
519   Возвращает UE::Dataflow::InstanceUtils::GetDataflowInterfaceFromObject(EditedAssetWeakPtr.Get())
521 Возвращает nullptr
```

<a id="sym-131936"></a>

## DataflowMembersWidget::Private::ExtractVariableNameFromPropertyChangeEvent

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 526 · function

```
FName DataflowMembersWidget::Private::ExtractVariableNameFromPropertyChangeEvent(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 526–554

```
529 Объявляет — TMap<FString, int32> PropertyNameStack;
530 Вызывает InPropertyChangedEvent.GetArrayIndicesPerObject(0, PropertyNameStack)
532 Если (PropertyNameStack.Num() > 0)
534   Объявляет — TArray<FString> PropertyNames;
535   Вызывает PropertyNameStack.GetKeys(PropertyNames)
540   Объявляет — const bool bIsValid = (PropertyNames.Num() > 4) && (PropertyNames[PropertyNames.Num() - 1] == FDataflowInstance::GetVariableOverridesPropertyName()) && (PropertyNames[PropertyNames.Num() - 2] == FDataflowVariableOverrides::GetVariablePropertyName()) && (PropertyNames[PropertyNames.Num() - 3] == "Value") // no programmaic access to the name ;
546   Если (bIsValid)
549     Возвращает FName(PropertyNames[PropertyNames.Num() - 4])
553 Возвращает InPropertyChangedEvent.GetPropertyName()
```

<a id="sym-131937"></a>

## SDataflowMembersWidget::OnVariablesOverrideStateChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 557 · function

```
void SDataflowMembersWidget::OnVariablesOverrideStateChanged(const UDataflow * InDataflowAsset,FName InVariableName,bool bInNewOverrideState)
```

AST · строки 557–566

```
559 Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
561   Если (DataflowAsset.Get() == InDataflowAsset)
563     Вызывает InvalidateVariableNode(*DataflowAsset, InVariableName)
```

<a id="sym-131938"></a>

## SDataflowMembersWidget::OverridesDetailsViewFinishedChangingProperties

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 568 · function

```
void SDataflowMembersWidget::OverridesDetailsViewFinishedChangingProperties(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 568–583

```
570 Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
572   Если (IDataflowInstanceInterface* InstanceInterface = GetDataflowInstanceInterface())
574     Объявляет — const FDataflowInstance& DataflowInstance = InstanceInterface->GetDataflowInstance();
576     Объявляет — TMap<FString, int32> PropertyNameStack;
577     Вызывает InPropertyChangedEvent.GetArrayIndicesPerObject(0, PropertyNameStack)
579     Объявляет — const FName VariableName = DataflowMembersWidget::Private::ExtractVariableNameFromPropertyChangeEvent(InPropertyChangedEvent);
580     Вызывает InvalidateVariableNode(*DataflowAsset, VariableName)
```

<a id="sym-131939"></a>

## SDataflowMembersWidget::InvalidateVariableNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 585 · function

```
void SDataflowMembersWidget::InvalidateVariableNode(const UDataflow & InDataflowAsset,FName InVariableName)
```

AST · строки 585–601

```
587 Если (InDataflowAsset.Variables.FindPropertyDescByName(InVariableName))
590   Перебор — for (const TSharedPtr<FDataflowNode>& Node : InDataflowAsset.GetDataflow()->GetNodes())
592     Если (FGetDataflowVariableNode* VariableNode = Node->AsType<FGetDataflowVariableNode>())
594       Если (VariableNode->GetVariableName() == InVariableName)
596         Вызывает VariableNode->Invalidate()
```

<a id="sym-131940"></a>

## SDataflowMembersWidget::OnObjectPropertyChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 603 · function

```
void SDataflowMembersWidget::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 603–623

```
605 Объявляет — static const FName DataflowVariablesPropertyName = GET_MEMBER_NAME_CHECKED(UDataflow, Variables);
607 Если (InObject)
609   Если (InObject == DataflowAssetWeakPtr)
611     Если (InPropertyChangedEvent.GetMemberPropertyName() == DataflowVariablesPropertyName || InPropertyChangedEvent.GetPropertyName() == DataflowVariablesPropertyName)
614       Вызывает Refresh()
616     Вызывает RefreshVariableOverrideDetailView()
618   Иначе
618     Если (InObject == EditedAssetWeakPtr)
620       Вызывает RefreshVariableOverrideDetailView()
```

<a id="sym-131941"></a>

## SDataflowMembersWidget::OnSubGraphsChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 625 · function

```
void SDataflowMembersWidget::OnSubGraphsChanged(const UDataflow * InDataflowAsset,const FGuid & InSubGraphGuid,UE::Dataflow::ESubGraphChangedReason InReason)
```

AST · строки 625–664

```
628 Если (InDataflowAsset != DataflowAssetWeakPtr)
630   Завершает вызов без значения
633 Вызывает Refresh()
636 Если (TSharedPtr<FDataflowEditorToolkit> Toolkit = EditorToolkitWeakPtr.Pin())
638   Если (InDataflowAsset)
640     Если (const UDataflowSubGraph* SubGraph = InDataflowAsset->FindSubGraphByGuid(InSubGraphGuid))
642       Выбор ветви — switch (InReason)
644         Ветка UE::Dataflow::ESubGraphChangedReason::Created
645           Вызывает Toolkit->OpenSubGraphTab(SubGraph)
646           Выходит из ближайшего цикла или switch — break;
648         Ветка UE::Dataflow::ESubGraphChangedReason::Renamed
649           Вызывает Toolkit->ReOpenSubGraphTab(SubGraph)
650           Выходит из ближайшего цикла или switch — break;
652         Ветка UE::Dataflow::ESubGraphChangedReason::Deleting
653           Вызывает Toolkit->CloseSubGraphTab(SubGraph)
654           Выходит из ближайшего цикла или switch — break;
656         Ветка UE::Dataflow::ESubGraphChangedReason::Deleted
657         Ветка UE::Dataflow::ESubGraphChangedReason::ChangedType
659           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-131942"></a>

## SDataflowMembersWidget::Refresh

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 666 · function

```
void SDataflowMembersWidget::Refresh()
```

AST · строки 666–672

```
668 Если (GraphActionMenu)
670   Вызывает GraphActionMenu->RefreshAllActions(/*bPreserveExpansion=*/ true)
```

<a id="sym-131943"></a>

## SDataflowMembersWidget::OnFilterTextChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 674 · function

```
void SDataflowMembersWidget::OnFilterTextChanged(const FText & InFilterText)
```

Передаёт управление GraphActionMenu->GenerateFilteredItems с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 674–677

```
676 Вызывает GraphActionMenu->GenerateFilteredItems(false)
```

<a id="sym-131944"></a>

## SDataflowMembersWidget::GetFilterText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 679 · function

```
FText SDataflowMembersWidget::GetFilterText() const
```

Возвращает результат FilterBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–682

```
681 Возвращает FilterBox->GetText()
```

<a id="sym-131945"></a>

## SDataflowMembersWidget::OnCreateWidgetForAction

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 684 · function

```
TSharedRef<SWidget> SDataflowMembersWidget::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

AST · строки 684–697

```
686 Если (InCreateData && InCreateData->Action)
688   Если (const TSharedPtr<ISection> Section = GetSectionById(InCreateData->Action->SectionID))
690     Объявляет — TSharedRef<SWidget> Widget = Section->CreateWidgetForAction(InCreateData, GetGraphEditor());
691     Объявляет — TAttribute<bool> SetEnabledAttribute(this, &SDataflowMembersWidget::IsDataflowAssetEditable);
692     Вызывает Widget->SetEnabled(SetEnabledAttribute)
693     Возвращает Widget
696 Возвращает SNullWidget::NullWidget
```

<a id="sym-131946"></a>

## SDataflowMembersWidget::CollectAllActions

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 699 · function

```
void SDataflowMembersWidget::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 699–716

```
701 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> Actions;
702 Если (TStrongObjectPtr<UDataflow> DataflowAsset = DataflowAssetWeakPtr.Pin())
704   Перебор — for (const TPair<int32, TSharedPtr<ISection>>& SectionEntry : SectionMap)
706     Если (ensure(SectionEntry.Value))
708       Вызывает SectionEntry.Value->CollectActions(DataflowAsset.Get(), Actions)
712 Перебор — for (TSharedPtr<FEdGraphSchemaAction> Action : Actions)
714   Вызывает OutAllActions.AddAction(Action)
```

<a id="sym-131947"></a>

## SDataflowMembersWidget::CollectStaticSections

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 718 · function

```
void SDataflowMembersWidget::CollectStaticSections(TArray<int32> & StaticSectionIDs)
```

Передаёт управление SectionMap.GetKeys с аргументами StaticSectionIDs. Сам вызов записан как отдельная инструкция.

AST · строки 718–721

```
720 Вызывает SectionMap.GetKeys(StaticSectionIDs)
```

<a id="sym-131948"></a>

## SDataflowMembersWidget::OnActionDragged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 723 · function

```
FReply SDataflowMembersWidget::OnActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & MouseEvent)
```

AST · строки 723–745

```
725 Объявляет — TSharedPtr<FEdGraphSchemaAction> InAction(InActions.Num() > 0 ? InActions[0] : nullptr);
726 Если (!InAction.IsValid())
728   Возвращает FReply::Unhandled()
731 Если (InAction->GetTypeId() == FEdGraphSchemaAction_DataflowVariable::StaticGetTypeId())
733   Объявляет — TSharedPtr<FEdGraphSchemaAction_DataflowVariable> VariableAction = StaticCastSharedPtr<FEdGraphSchemaAction_DataflowVariable>(InAction);
734   Объявляет — TSharedRef<FGraphSchemaActionDragDropAction_DataflowVariable> DragOperation = FGraphSchemaActionDragDropAction_DataflowVariable::New(VariableAction);
735   Возвращает FReply::Handled().BeginDragDrop(DragOperation)
738 Если (InAction->GetTypeId() == FEdGraphSchemaAction_DataflowSubGraph::StaticGetTypeId())
740   Объявляет — TSharedPtr<FEdGraphSchemaAction_DataflowSubGraph> SubGraphAction = StaticCastSharedPtr<FEdGraphSchemaAction_DataflowSubGraph>(InAction);
741   Объявляет — TSharedRef<FGraphSchemaActionDragDropAction_DataflowSubGraph> DragOperation = FGraphSchemaActionDragDropAction_DataflowSubGraph::New(SubGraphAction);
742   Возвращает FReply::Handled().BeginDragDrop(DragOperation)
744 Возвращает FReply::Unhandled()
```

<a id="sym-131949"></a>

## SDataflowMembersWidget::OnActionDoubleClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 747 · function

```
void SDataflowMembersWidget::OnActionDoubleClicked(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions)
```

AST · строки 747–762

```
749 Если (TSharedPtr<FDataflowEditorToolkit> Toolkit = EditorToolkitWeakPtr.Pin())
751   Перебор — for (TSharedPtr<FEdGraphSchemaAction> Action : InActions)
753     Если (Action)
755       Если (const TSharedPtr<ISection> Section = GetSectionById(Action->GetSectionID()))
757         Вызывает Section->OnDoubleClicked(*Action, *Toolkit)
```

<a id="sym-131950"></a>

## SDataflowMembersWidget::OnContextMenuOpening

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 764 · function

```
TSharedPtr<SWidget> SDataflowMembersWidget::OnContextMenuOpening()
```

AST · строки 764–808

```
766 Объявляет — const TAttribute<FText> EmptyTextAttribute;
768 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
769 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
771 Если (IsAnyActionSelected())
773   Объявляет — const bool bSubGraphActions = IsOnlySubgraphActionsSelected();
775   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
776   Если (bSubGraphActions)
778     Вызывает MenuBuilder.AddMenuSeparator()
780     Если (IsSelectionForEachSubGraph())
782       Объявляет — const FSlateIcon FunctionIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Function_16x");
783       Вызывает MenuBuilder.AddMenuEntry(FDataflowEditorCommands::Get().ConvertToBasicSubGraph, NAME_None, EmptyTextAttribute, EmptyTextAttribute, FunctionIcon)
785     Иначе
787       Объявляет — const FSlateIcon LoopIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Macro.Loop_16x");
788       Вызывает MenuBuilder.AddMenuEntry(FDataflowEditorCommands::Get().ConvertToForEachSubGraph, NAME_None, EmptyTextAttribute, EmptyTextAttribute, LoopIcon)
791   Если (!bSubGraphActions)
793     Вызывает MenuBuilder.AddMenuSeparator()
794     Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
795     Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
796     Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
797     Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
799   Вызывает MenuBuilder.AddMenuSeparator()
800   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
802 Иначе
804   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
807 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-131951"></a>

## SDataflowMembersWidget::OnGetSectionTitle

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 810 · function

```
FText SDataflowMembersWidget::OnGetSectionTitle(int32 InSectionID)
```

AST · строки 810–817

```
812 Если (const TSharedPtr<ISection> Section = GetSectionById(InSectionID))
814   Возвращает Section->GetTitle()
816 Возвращает {}
```

<a id="sym-131952"></a>

## SDataflowMembersWidget::OnGetSectionWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 819 · function

```
TSharedRef<SWidget> SDataflowMembersWidget::OnGetSectionWidget(TSharedRef<SWidget> RowWidget,int32 InSectionID)
```

AST · строки 819–823

```
821 Объявляет — TWeakPtr<SWidget> WeakRowWidget = RowWidget;
822 Возвращает CreateAddToSectionButton(InSectionID, WeakRowWidget)
```

<a id="sym-131953"></a>

## SDataflowMembersWidget::CreateAddToSectionButton

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 825 · function

```
TSharedRef<SWidget> SDataflowMembersWidget::CreateAddToSectionButton(int32 InSectionID,TWeakPtr<SWidget> WeakRowWidget)
```

AST · строки 825–847

```
827 Если (const TSharedPtr<ISection> Section = GetSectionById(InSectionID))
829   Если (const FButton* AddButton = Section->GetAddButton())
831     Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SDataflowMembersWidget::OnAddButtonClickedOnSection, InSectionID) .IsEnabled(this, &SDataflowMembersWidget::CanAddNewElementToSection, InSectionID) .ContentPadding(FMargin(1, 0)) .AddMetaData<FTagMetaData>(FTagMetaData(AddButton->MetadataTag)) .ToolTipText(AddButton->Tooltip) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ]
846 Возвращает SNullWidget::NullWidget
```

<a id="sym-131954"></a>

## SDataflowMembersWidget::OnAddButtonClickedOnSection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 849 · function

```
FReply SDataflowMembersWidget::OnAddButtonClickedOnSection(int32 InSectionID)
```

AST · строки 849–859

```
851 Если (const TSharedPtr<ISection> Section = GetSectionById(InSectionID))
853   Если (const FButton* AddButton = Section->GetAddButton())
855     Вызывает CommandList->ExecuteAction(AddButton->Command.ToSharedRef())
858 Возвращает FReply::Handled()
```

<a id="sym-131955"></a>

## SDataflowMembersWidget::CanAddNewElementToSection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 861 · function

```
bool SDataflowMembersWidget::CanAddNewElementToSection(int32 InSectionID) const
```

Возвращает результат IsDataflowAssetEditable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 861–864

```
863 Возвращает IsDataflowAssetEditable()
```

<a id="sym-131956"></a>

## SDataflowMembersWidget::HandleActionMatchesName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 866 · function

```
bool SDataflowMembersWidget::HandleActionMatchesName(FEdGraphSchemaAction * InAction,const FName & InName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 866–870

```
869 Возвращает false
```

<a id="sym-131957"></a>

## SDataflowMembersWidget::SelectItemByName

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 872 · function

```
void SDataflowMembersWidget::SelectItemByName(const FName & ItemName,ESelectInfo::Type SelectInfo,int32 SectionId,bool bIsCategory)
```

AST · строки 872–892

```
875 Если (ItemName == NAME_None)
877   Вызывает GraphActionMenu->SelectItemByName(NAME_None)
879 Иначе
882   Объявляет — const bool bSucceededAtSelecting = GraphActionMenu->SelectItemByName(ItemName, SelectInfo, SectionId, bIsCategory);
883   Если (!bSucceededAtSelecting)
888     Вызывает FilterBox->SetText(FText::GetEmpty())
889     Вызывает GraphActionMenu->SelectItemByName(ItemName, SelectInfo, SectionId, bIsCategory)
```

<a id="sym-131958"></a>

## SDataflowMembersWidget::IsAnyActionSelected

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 894 · function

```
bool SDataflowMembersWidget::IsAnyActionSelected() const
```

AST · строки 894–899

```
896 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction> > SelectedActions;
897 Вызывает GraphActionMenu->GetSelectedActions(SelectedActions)
898 Возвращает (SelectedActions.Num() > 0)
```

<a id="sym-131959"></a>

## SDataflowMembersWidget::IsOnlySubgraphActionsSelected

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 901 · function

```
bool SDataflowMembersWidget::IsOnlySubgraphActionsSelected() const
```

AST · строки 901–917

```
903 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction> > SelectedActions;
904 Вызывает GraphActionMenu->GetSelectedActions(SelectedActions)
905 Если (SelectedActions.IsEmpty())
907   Возвращает false
909 Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : SelectedActions)
911   Если (Action->GetTypeId() != FEdGraphSchemaAction_DataflowSubGraph::StaticGetTypeId())
913     Возвращает false
916 Возвращает true
```

<a id="sym-131960"></a>

## SDataflowMembersWidget::GetFirstSelectedAction

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 919 · function

```
TSharedPtr<FEdGraphSchemaAction> SDataflowMembersWidget::GetFirstSelectedAction() const
```

AST · строки 919–924

```
921 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> SelectedActions;
922 Вызывает GraphActionMenu->GetSelectedActions(SelectedActions)
923 Возвращает (SelectedActions.Num()) ? SelectedActions[0] : nullptr
```

<a id="sym-131961"></a>

## SDataflowMembersWidget::OnRequestRename

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 926 · function

```
void SDataflowMembersWidget::OnRequestRename()
```

Передаёт управление GraphActionMenu->OnRequestRenameOnActionNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 926–930

```
929 Вызывает GraphActionMenu->OnRequestRenameOnActionNode()
```

<a id="sym-131962"></a>

## SDataflowMembersWidget::CanRequestRename

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 932 · function

```
bool SDataflowMembersWidget::CanRequestRename() const
```

AST · строки 932–936

```
934 Возвращает IsAnyActionSelected() && GraphActionMenu->CanRequestRenameOnActionNode()
```

<a id="sym-131963"></a>

## SDataflowMembersWidget::CanRequestRenameOnActionNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 938 · function

```
bool SDataflowMembersWidget::CanRequestRenameOnActionNode(TWeakPtr<FGraphActionNode> InSelectedNode) const
```

AST · строки 938–954

```
940 Если (IsDataflowAssetEditable())
942   Если (TSharedPtr<FGraphActionNode> ActionNode = InSelectedNode.Pin())
944     Если (TSharedPtr<FEdGraphSchemaAction> Action = ActionNode->Action)
946       Если (const TSharedPtr<ISection> Section = GetSectionById(Action->GetSectionID()))
948         Возвращает Section->CanRequestRename()
953 Возвращает false
```

<a id="sym-131964"></a>

## SDataflowMembersWidget::OnCopy

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 956 · function

```
void SDataflowMembersWidget::OnCopy()
```

AST · строки 956–965

```
958 Если (const TSharedPtr<FEdGraphSchemaAction> Action = GetFirstSelectedAction())
960   Если (const TSharedPtr<ISection> Section = GetSectionById(Action->GetSectionID()))
962     Вызывает Section->OnCopy(*Action)
```

<a id="sym-131965"></a>

## SDataflowMembersWidget::CanCopy

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 967 · function

```
bool SDataflowMembersWidget::CanCopy() const
```

AST · строки 967–977

```
969 Если (const TSharedPtr<FEdGraphSchemaAction> Action = GetFirstSelectedAction())
971   Если (const TSharedPtr<ISection> Section = GetSectionById(Action->GetSectionID()))
973     Возвращает Section->CanCopy()
976 Возвращает false
```

<a id="sym-131966"></a>

## SDataflowMembersWidget::OnCut

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 979 · function

```
void SDataflowMembersWidget::OnCut()
```

AST · строки 979–989

```
981 Если (const TSharedPtr<FEdGraphSchemaAction> Action = GetFirstSelectedAction())
983   Если (const TSharedPtr<ISection> Section = GetSectionById(Action->GetSectionID()))
985     Вызывает Section->OnCopy(*Action)
986     Вызывает Section->OnDelete(*Action)
```

<a id="sym-131967"></a>

## SDataflowMembersWidget::CanCut

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 991 · function

```
bool SDataflowMembersWidget::CanCut() const
```

AST · строки 991–1004

```
993 Если (IsDataflowAssetEditable())
995   Если (const TSharedPtr<FEdGraphSchemaAction> Action = GetFirstSelectedAction())
997     Если (const TSharedPtr<ISection> Section = GetSectionById(Action->GetSectionID()))
999       Возвращает Section->CanCopy() && Section->CanDelete()
1003 Возвращает false
```

<a id="sym-131968"></a>

## SDataflowMembersWidget::OnPaste

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 1006 · function

```
void SDataflowMembersWidget::OnPaste()
```

AST · строки 1006–1015

```
1008 Если (const TSharedPtr<FEdGraphSchemaAction> Action = GetFirstSelectedAction())
1010   Если (const TSharedPtr<ISection> Section = GetSectionById(Action->GetSectionID()))
1012     Вызывает Section->OnPaste(*Action)
```

<a id="sym-131969"></a>

## SDataflowMembersWidget::CanPaste

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 1017 · function

```
bool SDataflowMembersWidget::CanPaste() const
```

AST · строки 1017–1034

```
1019 Если (!IsDataflowAssetEditable())
1021   Возвращает false
1024 Если (const TSharedPtr<FEdGraphSchemaAction> Action = GetFirstSelectedAction())
1026   Если (const TSharedPtr<ISection> Section = GetSectionById(Action->GetSectionID()))
1028     Возвращает Section->CanPaste()
1033 Возвращает true
```

<a id="sym-131970"></a>

## SDataflowMembersWidget::OnDuplicate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 1036 · function

```
void SDataflowMembersWidget::OnDuplicate()
```

AST · строки 1036–1045

```
1038 Если (const TSharedPtr<FEdGraphSchemaAction> Action = GetFirstSelectedAction())
1040   Если (const TSharedPtr<ISection> Section = GetSectionById(Action->GetSectionID()))
1042     Вызывает Section->OnDuplicate(*Action)
```

<a id="sym-131971"></a>

## SDataflowMembersWidget::CanDuplicate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 1047 · function

```
bool SDataflowMembersWidget::CanDuplicate() const
```

AST · строки 1047–1060

```
1049 Если (IsDataflowAssetEditable())
1051   Если (const TSharedPtr<FEdGraphSchemaAction> Action = GetFirstSelectedAction())
1053     Если (const TSharedPtr<ISection> Section = GetSectionById(Action->GetSectionID()))
1055       Возвращает Section->CanDuplicate()
1059 Возвращает false
```

<a id="sym-131972"></a>

## SDataflowMembersWidget::OnDelete

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 1062 · function

```
void SDataflowMembersWidget::OnDelete()
```

AST · строки 1062–1071

```
1064 Если (const TSharedPtr<FEdGraphSchemaAction> Action = GetFirstSelectedAction())
1066   Если (const TSharedPtr<ISection> Section = GetSectionById(Action->GetSectionID()))
1068     Вызывает Section->OnDelete(*Action)
```

<a id="sym-131973"></a>

## SDataflowMembersWidget::CanDelete

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 1073 · function

```
bool SDataflowMembersWidget::CanDelete() const
```

AST · строки 1073–1086

```
1075 Если (IsDataflowAssetEditable())
1077   Если (const TSharedPtr<FEdGraphSchemaAction> Action = GetFirstSelectedAction())
1079     Если (const TSharedPtr<ISection> Section = GetSectionById(Action->GetSectionID()))
1081       Возвращает Section->CanDelete()
1085 Возвращает false
```

<a id="sym-131974"></a>

## SDataflowMembersWidget::SetForEachSubGraphOnSelection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 1089 · function

```
void SDataflowMembersWidget::SetForEachSubGraphOnSelection(bool bValue)
```

AST · строки 1089–1104

```
1091 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction> > SelectedActions;
1092 Вызывает GraphActionMenu->GetSelectedActions(SelectedActions)
1094 Перебор — for (TSharedPtr<FEdGraphSchemaAction>& Action : SelectedActions)
1096   Если (Action->GetTypeId() == FEdGraphSchemaAction_DataflowSubGraph::StaticGetTypeId())
1098     Если (FEdGraphSchemaAction_DataflowSubGraph* SubGraphAction = static_cast<FEdGraphSchemaAction_DataflowSubGraph*>(Action.Get()))
1100       Вызывает SubGraphAction->SetForEachSubGraph(bValue)
```

<a id="sym-131975"></a>

## SDataflowMembersWidget::IsSelectionForEachSubGraph

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.cpp, строка 1106 · function

```
bool SDataflowMembersWidget::IsSelectionForEachSubGraph() const
```

AST · строки 1106–1131

```
1108 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction> > SelectedActions;
1109 Вызывает GraphActionMenu->GetSelectedActions(SelectedActions)
1111 Если (SelectedActions.IsEmpty())
1113   Возвращает false
1116 Объявляет — int32 NumForEachSubGraph = 0;
1117 Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : SelectedActions)
1119   Если (Action->GetTypeId() == FEdGraphSchemaAction_DataflowSubGraph::StaticGetTypeId())
1121     Если (const FEdGraphSchemaAction_DataflowSubGraph* SubGraphAction = static_cast<FEdGraphSchemaAction_DataflowSubGraph*>(Action.Get()))
1123       Если (SubGraphAction->IsForEachSubGraph())
1125         Операция — ++NumForEachSubGraph
1130 Возвращает (NumForEachSubGraph > (SelectedActions.Num() / 2))
```

<a id="sym-131976"></a>

## SDataflowMembersWidget::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 38 · function

```
SDataflowMembersWidget::SLATE_BEGIN_ARGS(SDataflowMembersWidget)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-131977"></a>

## SDataflowMembersWidget::SLATE_END_ARGS

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 39 · prototype

```
SDataflowMembersWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-131978"></a>

## SDataflowMembersWidget::~SDataflowMembersWidget

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 42 · prototype

```
SDataflowMembersWidget::~SDataflowMembersWidget()
```

[Разбор связанной реализации](symbols-0132.md#sym-131927)

<a id="sym-131979"></a>

## SDataflowMembersWidget::ISection::~ISection

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 54 · prototype

```
SDataflowMembersWidget::ISection::~ISection()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-131980"></a>

## SDataflowMembersWidget::ISection::GetTitle

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 56 · prototype

```
const FText & SDataflowMembersWidget::ISection::GetTitle() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-131981"></a>

## SDataflowMembersWidget::ISection::GetAddButton

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 57 · prototype

```
const FButton * SDataflowMembersWidget::ISection::GetAddButton() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-131982"></a>

## SDataflowMembersWidget::ISection::CanRequestRename

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 59 · prototype

```
bool SDataflowMembersWidget::ISection::CanRequestRename() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-131983"></a>

## SDataflowMembersWidget::ISection::CanCopy

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 61 · prototype

```
bool SDataflowMembersWidget::ISection::CanCopy() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-131984"></a>

## SDataflowMembersWidget::ISection::CanPaste

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 62 · prototype

```
bool SDataflowMembersWidget::ISection::CanPaste() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-131985"></a>

## SDataflowMembersWidget::ISection::CanDuplicate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 63 · prototype

```
bool SDataflowMembersWidget::ISection::CanDuplicate() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-131986"></a>

## SDataflowMembersWidget::ISection::CanDelete

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 64 · prototype

```
bool SDataflowMembersWidget::ISection::CanDelete() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-131987"></a>

## SDataflowMembersWidget::ISection::OnCopy

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 66 · prototype

```
void SDataflowMembersWidget::ISection::OnCopy(FEdGraphSchemaAction &) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-131988"></a>

## SDataflowMembersWidget::ISection::OnPaste

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 67 · prototype

```
void SDataflowMembersWidget::ISection::OnPaste(FEdGraphSchemaAction &) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-131989"></a>

## SDataflowMembersWidget::ISection::OnDuplicate

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 68 · prototype

```
void SDataflowMembersWidget::ISection::OnDuplicate(FEdGraphSchemaAction &) const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-131990"></a>

## SDataflowMembersWidget::ISection::OnDelete

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 69 · prototype

```
void SDataflowMembersWidget::ISection::OnDelete(FEdGraphSchemaAction &) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-131991"></a>

## SDataflowMembersWidget::ISection::OnDoubleClicked

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 71 · prototype

```
void SDataflowMembersWidget::ISection::OnDoubleClicked(FEdGraphSchemaAction &,FDataflowEditorToolkit &) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-131992"></a>

## SDataflowMembersWidget::ISection::CollectActions

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 73 · prototype

```
void SDataflowMembersWidget::ISection::CollectActions(UDataflow * DataflowAsset,TArray<TSharedPtr<FEdGraphSchemaAction>> & OutActions) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-131993"></a>

## SDataflowMembersWidget::ISection::CreateWidgetForAction

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 74 · prototype

```
TSharedRef<SWidget> SDataflowMembersWidget::ISection::CreateWidgetForAction(FCreateWidgetForActionData * const InCreateData,TSharedPtr<SDataflowGraphEditor> Editor) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-131994"></a>

## SDataflowMembersWidget::OnKeyDown

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 79 · prototype

```
FReply SDataflowMembersWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0132.md#sym-131933)

Комментарий исходника

```
SWidget interface
```

<a id="sym-131995"></a>

## SDataflowMembersWidget::OnObjectPropertyChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 81 · prototype

```
void SDataflowMembersWidget::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0132.md#sym-131940)

<a id="sym-131996"></a>

## SDataflowMembersWidget::OnVariablesOverrideStateChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 82 · prototype

```
void SDataflowMembersWidget::OnVariablesOverrideStateChanged(const UDataflow * DataflowAsset,FName VariableName,bool bNewOverrideState)
```

[Разбор связанной реализации](symbols-0132.md#sym-131937)

<a id="sym-131997"></a>

## SDataflowMembersWidget::OnSubGraphsChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 83 · prototype

```
void SDataflowMembersWidget::OnSubGraphsChanged(const UDataflow * InDataflowAsset,const FGuid & InSubGraphGuid,UE::Dataflow::ESubGraphChangedReason InReason)
```

[Разбор связанной реализации](symbols-0132.md#sym-131941)

<a id="sym-131998"></a>

## SDataflowMembersWidget::InvalidateVariableNode

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 85 · prototype

```
void SDataflowMembersWidget::InvalidateVariableNode(const UDataflow & InDataflowAsset,FName VariableName)
```

[Разбор связанной реализации](symbols-0132.md#sym-131939)

<a id="sym-131999"></a>

## SDataflowMembersWidget::OnFilterTextChanged

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 87 · prototype

```
void SDataflowMembersWidget::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0132.md#sym-131943)

<a id="sym-132000"></a>

## SDataflowMembersWidget::GetFilterText

Plugins/Dataflow/Source/DataflowEditor/Private/Dataflow/DataflowMembersWidget.h, строка 88 · prototype

```
FText SDataflowMembersWidget::GetFilterText() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131944)

